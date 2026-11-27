//! GTK4 主窗口：左侧虚拟化设备列表 + 右侧按需详情 + 双主题 + 刷新。
//!
//! 本文件只做装配：窗口/布局、状态容器、信号连接、定时任务与后台采集入口；
//! 列表构建在 `device_list`，详情在 `detail_panel` + `widgets/detail_*`，
//! 状态栏在 `status_bar`，状态逻辑在 `state`，定时/热插拔在 `timers`，
//! 后台采集入口在本文件 `load_model`。

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::collector;
use core_rs::model::HardwareModel;
use core_rs::{DeviceDeep, DeviceTree};

use crate::theme::{self, Theme};
use crate::widgets::sensor_card::SensorCard;
use crate::window::device_list::RowsView;

mod detail_panel;
mod device_list;
mod header;
mod state;
mod status_bar;
mod timers;

pub struct AppState {
    rows: RowsView,
    detail: gtk::Box,
    status: gtk::Label,
    provider: gtk::CssProvider,
    theme: RefCell<Theme>,
    model: RefCell<HardwareModel>,
    loading: RefCell<HashSet<usize>>,
    /// 当前总览页登记的传感器卡片（传感器全名 → 卡片），重建时整体替换。
    sensor_cards: RefCell<Vec<(String, SensorCard)>>,
    /// 后台采集是否进行中（防止刷新按钮/定时器重复触发）。
    loading_model: RefCell<bool>,
    /// 上次采集到的设备数（每 5 秒与设备树 walk 计数比较，变化则重采）。
    device_count: Cell<usize>,
    deep_tx: async_channel::Sender<(usize, Result<DeviceDeep, String>)>,
}

pub fn build(app: &gtk::Application) {
    let initial_theme = theme::initial();
    let provider = theme::install(initial_theme);
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("FreeBSD HWINFO")
        .default_width(1100)
        .default_height(720)
        .build();

    let header = header::build(initial_theme);
    window.set_titlebar(Some(&header.bar));

    let rows = RowsView::new();
    let left_scroll = gtk::ScrolledWindow::builder()
        .child(&rows.view)
        .width_request(520)
        .vexpand(true)
        .build();
    let detail = gtk::Box::new(gtk::Orientation::Vertical, 6);
    detail.add_css_class("detail-panel");
    let right_scroll = gtk::ScrolledWindow::builder()
        .child(&detail)
        .hexpand(true)
        .vexpand(true)
        .build();
    let paned = gtk::Paned::new(gtk::Orientation::Horizontal);
    paned.set_start_child(Some(&left_scroll));
    paned.set_end_child(Some(&right_scroll));
    paned.set_position(520);
    paned.set_vexpand(true);
    let status = status_bar::build();
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.append(&paned);
    root.append(&status);
    window.set_child(Some(&root));
    window.present();

    let (deep_tx, deep_rx) = async_channel::unbounded::<(usize, Result<DeviceDeep, String>)>();
    let state = Rc::new(AppState {
        rows,
        detail,
        status,
        provider,
        theme: RefCell::new(initial_theme),
        model: RefCell::new(HardwareModel::default()),
        loading: RefCell::new(HashSet::new()),
        sensor_cards: RefCell::new(Vec::new()),
        loading_model: RefCell::new(false),
        device_count: Cell::new(0),
        deep_tx,
    });

    // 选中事件：渲染详情 + 触发该设备的深度懒加载
    {
        let state = state.clone();
        let inner = state.clone();
        state
            .rows
            .selection
            .connect_selected_notify(move |_| inner.on_selection_changed());
    }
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
    // 系统总览
    {
        let state = state.clone();
        header
            .system
            .connect_clicked(move |_| state.rows.clear_selection());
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

    timers::start_sensor_refresh(&state);
    timers::start_hotplug_watch(&state);
    load_model(state);
}

/// 后台采集硬件模型并回主线程（`collect_base` 只做首屏基础信息）。
pub(super) fn load_model(state: Rc<AppState>) {
    if *state.loading_model.borrow() {
        return; // 已有采集在进行，忽略重复触发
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
