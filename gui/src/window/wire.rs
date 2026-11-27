//! 顶栏动作接线：主题切换 / 刷新 / 导出报告（从 mod.rs 拆出，控制文件行数）。

use std::rc::Rc;

use gtk::prelude::*;
use gtk4 as gtk;

use crate::report;
use crate::theme::{self, Theme};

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
}
