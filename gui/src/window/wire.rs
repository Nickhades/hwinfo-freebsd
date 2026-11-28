//! 顶栏动作接线：主题切换 / 刷新 / 导出报告（从 mod.rs 拆出，控制文件行数）。

use std::rc::Rc;

use gtk::prelude::*;
use gtk4 as gtk;

use crate::diagnostic;
use crate::logger;
use crate::report;
use crate::theme::{self, Theme};

use super::config;
use super::header::Header;
use super::{load_model, timers, AppState};

pub fn connect_header(state: &Rc<AppState>, header: &Header, window: &gtk::ApplicationWindow) {
    // 主题切换
    {
        let state = state.clone();
        header.theme.connect_toggled(move |button| {
            let next = if button.is_active() {
                Theme::Dark
            } else {
                Theme::Light
            };
            *state.theme.borrow_mut() = next;
            theme::apply(&state.provider, next);
            button.set_label(if next == Theme::Dark {
                "浅色"
            } else {
                "暗色"
            });
        });
    }
    // 刷新
    {
        let state = state.clone();
        header
            .refresh
            .connect_clicked(move |_| load_model(state.clone()));
    }
    // 传感器刷新率：500ms / 1s / 2s / 暂停
    {
        let state = state.clone();
        header
            .refresh_rate
            .connect_selected_notify(move |dropdown| {
                let interval = match dropdown.selected() {
                    0 => 500,
                    2 => 2000,
                    3 => 0,
                    _ => 1000,
                };
                timers::restart_sensor_refresh(&state, interval);
            });
    }
    // 导出报告
    {
        let state = state.clone();
        let window = window.clone();
        header.export.connect_clicked(move |_| {
            report::choose(&window, &state.model.borrow());
        });
    }

    // 诊断 ZIP：弹层勾选是否包含原始序列号，导出在后台线程执行
    {
        let state = state.clone();
        let window = window.clone();
        let button = header.diagnostic.clone();
        header.diagnostic.connect_clicked(move |_| {
            let popover = gtk::Popover::new();
            popover.set_parent(&button);
            let panel = gtk::Box::new(gtk::Orientation::Vertical, 8);
            panel.set_margin_top(10);
            panel.set_margin_bottom(10);
            panel.set_margin_start(12);
            panel.set_margin_end(12);
            let include_serial = gtk::CheckButton::with_label("包含原始序列号（默认脱敏）");
            let export = gtk::Button::with_label("选择保存位置…");
            panel.append(&include_serial);
            panel.append(&export);
            popover.set_child(Some(&panel));
            popover.connect_closed(|popover| popover.unparent());

            let state = state.clone();
            let window = window.clone();
            let popover_for_export = popover.clone();
            let include_for_export = include_serial.clone();
            export.connect_clicked(move |_| {
                let include_serial_numbers = include_for_export.is_active();
                popover_for_export.popdown();
                let dialog = gtk::FileDialog::builder()
                    .title("保存诊断 ZIP")
                    .initial_name(diagnostic::suggested_name())
                    .modal(true)
                    .build();
                let filters = gtk::gio::ListStore::new::<gtk::FileFilter>();
                let filter = gtk::FileFilter::new();
                filter.set_name(Some("ZIP 诊断包"));
                filter.add_suffix("zip");
                filters.append(&filter);
                dialog.set_filters(Some(&filters));
                let state = state.clone();
                let window = window.clone();
                dialog.save(Some(&window), gtk::gio::Cancellable::NONE, move |result| {
                    let Ok(file) = result else {
                        return;
                    };
                    let Some(path) = file.path() else {
                        return;
                    };
                    let model = state.model.borrow().clone();
                    let history: Vec<_> = state.sensor_history.borrow().iter().cloned().collect();
                    let config_text = config::file_text().unwrap_or_default();
                    let (tx, rx) = async_channel::bounded::<Result<(), String>>(1);
                    let options = diagnostic::DiagnosticOptions {
                        include_serial_numbers,
                        sensor_history_seconds: 300,
                        generated_at: diagnostic::now_text(),
                    };
                    std::thread::spawn(move || {
                        let result =
                            diagnostic::write_zip(&path, &model, &config_text, &history, &options);
                        let _ = tx.send_blocking(result);
                    });
                    let status = state.status.summary.clone();
                    gtk::glib::spawn_future_local(async move {
                        match rx.recv().await {
                            Ok(Ok(())) => status.set_text("诊断 ZIP 已导出"),
                            Ok(Err(error)) => status.set_text(&format!("诊断 ZIP 失败：{error}")),
                            Err(_) => status.set_text("诊断 ZIP 线程中断"),
                        }
                    });
                });
            });
            popover.popup();
        });
    }

    // CSV 日志：选择路径后启动后台 writer；再次点击停止
    {
        let state = state.clone();
        let window = window.clone();
        let button = header.record.clone();
        let label = header.record_label.clone();
        header.record.connect_clicked(move |_| {
            if state.recorder.borrow().is_some() {
                stop_recording(&state, &button, &label);
                return;
            }
            let dialog = gtk::FileDialog::builder()
                .title("保存 CSV 日志")
                .initial_name(logger::suggested_name())
                .modal(true)
                .build();
            let filters = gtk::gio::ListStore::new::<gtk::FileFilter>();
            let filter = gtk::FileFilter::new();
            filter.set_name(Some("CSV 日志"));
            filter.add_suffix("csv");
            filters.append(&filter);
            dialog.set_filters(Some(&filters));

            let state = state.clone();
            let window = window.clone();
            let button = button.clone();
            let label = label.clone();
            dialog.save(Some(&window), gtk::gio::Cancellable::NONE, move |result| {
                let Ok(file) = result else {
                    button.set_active(false);
                    return;
                };
                let Some(path) = file.path() else {
                    button.set_active(false);
                    return;
                };
                match logger::CsvRecorder::start(&path) {
                    Ok(recorder) => {
                        let events = recorder.events();
                        let record_path = recorder.path().display().to_string();
                        *state.recorder.borrow_mut() = Some(recorder);
                        state.last_log.set(None);
                        button.set_active(true);
                        label.set_text("REC 00:00:00");
                        label.set_visible(true);
                        label.set_tooltip_text(Some(&record_path));
                        let state_for_events = state.clone();
                        let button_for_events = button.clone();
                        let label_for_events = label.clone();
                        gtk::glib::spawn_future_local(async move {
                            if let Ok(error) = events.recv().await {
                                if let Some(recorder) =
                                    state_for_events.recorder.borrow_mut().take()
                                {
                                    recorder.stop();
                                }
                                button_for_events.set_active(false);
                                label_for_events.set_visible(false);
                                state_for_events
                                    .status
                                    .summary
                                    .set_text(&format!("CSV 记录已停止：{error}"));
                            }
                        });
                    }
                    Err(error) => {
                        button.set_active(false);
                        label.set_visible(false);
                        state
                            .status
                            .summary
                            .set_text(&format!("CSV 记录启动失败：{error}"));
                    }
                }
            });
        });
    }
}

fn stop_recording(state: &Rc<AppState>, button: &gtk::ToggleButton, label: &gtk::Label) {
    if let Some(recorder) = state.recorder.borrow_mut().take() {
        recorder.stop();
    }
    state.last_log.set(None);
    button.set_active(false);
    label.set_visible(false);
}
