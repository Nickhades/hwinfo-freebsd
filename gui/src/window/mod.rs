//! GTK4 主窗口：Tab 仪表盘骨架 + 异步采集 + 深度懒加载 + 双主题。
//!
//! 结构：HeaderBar（品牌 / StackSwitcher / 刷新 / 主题）+ Stack（概览 / 传感器 /
//! 设备 / 存储）+ 状态栏。设备页内是虚拟化列表 + 按需详情；本文件只做装配，
//! 页面内容由 `state` 在模型到达后填充，定时刷新在 `timers`。

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::collector;
use core_rs::model::HardwareModel;
use core_rs::{DeviceDeep, DeviceTree};

use crate::theme::{self, Theme};
use crate::widgets::metric_card::MetricCard;
use crate::widgets::pinned_card::PinnedCard;
use crate::widgets::sensor_card::SensorCard;
use crate::widgets::sensor_page::SensorPage;
use crate::window::device_list::{DeviceFilter, RowsView};
use crate::window::tabs::Tabs;

mod config;
mod cpu_group;
mod detail_panel;
mod devd;
mod device_columns;
mod device_list;
mod device_rows;
mod header;
mod row_context;
mod state;
mod status_bar;
mod tabs;
mod timers;
pub(crate) mod tree_expand;
pub(crate) mod tree_model;
mod tree_query;
mod wire;

pub struct AppState {
    rows: RowsView,
    detail: gtk::Box,
    overview_box: gtk::Box,
    sensors_box: gtk::Box,
    storage_box: gtk::Box,
    window: gtk::ApplicationWindow,
    stack: gtk::Stack,
    show_all_switch: gtk::Switch,
    filter: gtk::DropDown,
    refresh_rate: gtk::DropDown,
    status: gtk::Label,
    provider: gtk::CssProvider,
    theme: RefCell<Theme>,
    model: RefCell<HardwareModel>,
    loading: RefCell<HashSet<usize>>,
    /// 设备页的实时传感器卡片（详情总览重建时整体替换）。
    sensor_cards: RefCell<Vec<(String, SensorCard)>>,
    /// 传感器页图表/长条/标签句柄（刷新率可调）。
    sensor_page: RefCell<Option<SensorPage>>,
    /// 当前传感器定时器 source（用于 500ms/1s/2s/暂停切换）。
    sensor_timer: RefCell<Option<gtk::glib::SourceId>>,
    /// 概览页温度卡（1s 刷新）。
    temp_card: RefCell<Option<MetricCard>>,
    pinned: Rc<RefCell<HashSet<String>>>,
    pinned_card: RefCell<Option<PinnedCard>>,
    loading_model: RefCell<bool>,
    device_count: Cell<usize>,
    deep_tx: async_channel::Sender<(usize, Result<DeviceDeep, String>)>,
}

pub fn build(app: &gtk::Application) {
    let initial_theme = theme::initial();
    let config = config::load();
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
    let status = status_bar::build();
    let Tabs {
        stack,
        switcher: _switcher,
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
    root.append(&status);
    window.set_child(Some(&root));
    window.present();

    let pinned = Rc::new(RefCell::new(config.pinned.clone()));
    let (deep_tx, deep_rx) = async_channel::unbounded::<(usize, Result<DeviceDeep, String>)>();
    let state = Rc::new(AppState {
        rows,
        detail,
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
        loading_model: RefCell::new(false),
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
            config::save(&state);
            gtk::glib::Propagation::Proceed
        });
    }
    timers::start_hotplug_watch(&state);
    load_model(state);
}

/// 后台采集硬件模型并回主线程（`collect_base` 只做首屏基础信息）。
pub(super) fn load_model(state: Rc<AppState>) {
    if *state.loading_model.borrow() {
        return;
    }
    *state.loading_model.borrow_mut() = true;
    state.status.set_text("正在采集设备树…");
    let (sender, receiver) = async_channel::bounded::<Result<HardwareModel, String>>(1);
    std::thread::spawn(move || {
        let result = DeviceTree::new()
            .and_then(|tree| collector::collect_base(&tree))
            .map_err(|err| err.to_string());
        let _ = sender.send_blocking(result);
    });
    gtk::glib::spawn_future_local(async move {
        match receiver.recv().await {
            Ok(Ok(model)) => state.apply_model(model),
            Ok(Err(err)) => {
                *state.loading_model.borrow_mut() = false;
                state.status.set_text(&format!("采集失败：{err}"));
            }
            Err(_) => {
                *state.loading_model.borrow_mut() = false;
                state.status.set_text("采集通道已关闭");
            }
        }
    });
}
