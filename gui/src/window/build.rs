//! 主窗口装配（从 window/mod.rs 拆出，保持 mod.rs 精简）。

use std::cell::{Cell, RefCell};
use std::collections::{HashSet, VecDeque};
use std::rc::Rc;

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::{self, Lang};
use core_rs::model::HardwareModel;
use core_rs::DeviceDeep;

use crate::window::tabs::Tabs;

use super::config;
use super::device_list::DeviceFilter;
use super::header;
use super::load_model;
use super::status_bar;
use super::tabs;
use super::timers;
use super::wire;
use super::AppState;
use crate::theme;

pub fn build(app: &gtk::Application) {
    let initial_theme = theme::initial();
    let config = config::load();
    if std::env::var("HWINFO_LANG").is_err() {
        i18n::set_lang(if config.lang == "en" {
            Lang::En
        } else {
            Lang::Zh
        });
    }
    let provider = theme::install(initial_theme);
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("FreeBSD HWINFO")
        .default_width(config.width)
        .default_height(config.height)
        .build();

    let tabs = tabs::build();
    let header = header::build(initial_theme, &tabs.switcher);
    window.set_titlebar(Some(&header.bar));

    let refresh_rate = header.refresh_rate.clone();
    let record_label = header.record_label.clone();
    let status = status_bar::build();
    let Tabs {
        stack,
        switcher: _switcher,
        summary,
        overview,
        sensors,
        storage,
        rows,
        detail,
        show_all,
        filter,
        search,
    } = tabs;
    if let Ok(tab) = std::env::var("HWINFO_TAB") {
        stack.set_visible_child_name(&tab);
    }
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.append(&stack);
    root.append(&status.root);
    window.set_child(Some(&root));
    window.present();

    let pinned = Rc::new(RefCell::new(config.pinned.clone()));
    let (deep_tx, deep_rx) = async_channel::unbounded::<(usize, Result<DeviceDeep, String>)>();
    let state = Rc::new(AppState {
        rows,
        detail,
        summary_box: summary,
        overview_box: overview,
        sensors_box: sensors,
        storage_box: storage,
        window: window.clone(),
        stack: stack.clone(),
        show_all_switch: show_all.clone(),
        filter: filter.clone(),
        refresh_rate,
        status,
        provider,
        theme: RefCell::new(initial_theme),
        model: RefCell::new(HardwareModel::default()),
        loading: RefCell::new(HashSet::new()),
        sensor_cards: RefCell::new(Vec::new()),
        sensor_page: RefCell::new(None),
        sensor_timer: RefCell::new(None),
        temp_card: RefCell::new(None),
        pinned,
        pinned_card: RefCell::new(None),
        recorder: RefCell::new(None),
        last_log: Cell::new(None),
        record_label,
        sensor_history: RefCell::new(VecDeque::with_capacity(300)),
        core_group_expanded: Rc::new(Cell::new(config.core_group_expanded)),
        load_group_expanded: Rc::new(Cell::new(config.load_group_expanded)),
        loading_model: RefCell::new(false),
        closed: Cell::new(false),
        device_count: Cell::new(0),
        deep_tx,
    });

    wire::connect_header(&state, &header, &window);
    config::apply(&state, &config);

    // 设备页：选中详情 + 深度懒加载
    {
        let state = state.clone();
        let inner = state.clone();
        state
            .rows
            .selection
            .connect_selected_notify(move |_| inner.on_selection_changed());
    }
    // 设备页：显示/隐藏 unknown 内部设备
    {
        let state = state.clone();
        show_all.connect_state_set(move |_, active| {
            state.rows.set_show_all(active);
            state.rows.populate(&state.model.borrow());
            gtk::glib::Propagation::Proceed
        });
    }
    // 设备页：实时搜索（名称 / 描述 / 驱动 / PNP ID）
    {
        let state = state.clone();
        search.connect_search_changed(move |entry| {
            state.rows.set_search(&entry.text());
            state.rows.populate(&state.model.borrow());
        });
    }

    // 设备页：快捷过滤（全部 / 仅存储 / 仅网络）
    {
        let state = state.clone();
        filter.connect_selected_notify(move |dropdown| {
            let selected = match dropdown.selected() {
                1 => DeviceFilter::Storage,
                2 => DeviceFilter::Network,
                _ => DeviceFilter::All,
            };
            state.rows.set_filter(selected);
            state.rows.populate(&state.model.borrow());
        });
    }
    // 深度采集结果回到主线程
    let state_for_deep = state.clone();
    gtk::glib::spawn_future_local(async move {
        while let Ok((index, result)) = deep_rx.recv().await {
            if state_for_deep.closed.get() {
                break;
            }
            state_for_deep.loading.borrow_mut().remove(&index);
            match result {
                Ok(deep) => {
                    {
                        let mut model = state_for_deep.model.borrow_mut();
                        if let Some(device) = model.devices.get_mut(index) {
                            device.pci = deep.pci;
                            device.nvme = deep.nvme;
                            device.depth_note = deep.note;
                            device.depth = deep.depth;
                        }
                    }
                    state_for_deep.refresh_detail_if(index);
                }
                Err(err) => {
                    if let Some(device) = state_for_deep.model.borrow_mut().devices.get_mut(index) {
                        device.depth_note = Some(format!("深度采集失败：{err}"));
                    }
                    state_for_deep.refresh_detail_if(index);
                }
            }
        }
    });

    timers::restart_sensor_refresh(&state, config::interval_ms(config.refresh_index));
    {
        let state = state.clone();
        window.connect_close_request(move |_| {
            state.closed.set(true);
            config::save(&state);
            if let Some(source) = state.sensor_timer.borrow_mut().take() {
                source.remove();
            }
            if let Some(recorder) = state.recorder.borrow_mut().take() {
                recorder.stop();
            }
            gtk::glib::Propagation::Proceed
        });
    }
    timers::start_hotplug_watch(&state);
    load_model(state);
}
