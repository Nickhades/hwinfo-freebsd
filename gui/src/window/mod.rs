//! GTK4 主窗口：左侧虚拟化设备列表 + 右侧按需详情 + 双主题 + 刷新。

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::collector;
use core_rs::model::{DeviceClass, HardwareModel, SensorKind, SensorReading};
use core_rs::{DeviceDeep, DeviceTree};

use crate::icon;
use crate::theme::{self, Theme};
use crate::widgets::sensor_card::SensorCard;
use crate::window::tree_view::{RowData, RowKind, RowsView};

pub mod detail_panel;
pub mod tree_view;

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

    let header = gtk::HeaderBar::new();
    let title_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    title_box.append(&icon::brand_image());
    let title_text = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let title = gtk::Label::new(Some("FreeBSD HWINFO"));
    title.set_xalign(0.0);
    title.add_css_class("title");
    let subtitle = gtk::Label::new(Some("硬件信息矩阵"));
    subtitle.set_xalign(0.0);
    subtitle.add_css_class("subtitle");
    title_text.append(&title);
    title_text.append(&subtitle);
    title_box.append(&title_text);
    header.set_title_widget(Some(&title_box));

    let refresh = gtk::Button::from_icon_name("view-refresh-symbolic");
    refresh.set_tooltip_text(Some("重新采集"));
    let system_button = gtk::Button::with_label("系统");
    system_button.set_tooltip_text(Some("显示 SMBIOS / 传感器 / 网络总览"));
    let theme_button = gtk::ToggleButton::with_label(if initial_theme == Theme::Dark {
        "浅色"
    } else {
        "暗色"
    });
    theme_button.set_active(initial_theme == Theme::Dark);
    header.pack_end(&theme_button);
    header.pack_end(&refresh);
    header.pack_end(&system_button);
    window.set_titlebar(Some(&header));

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

    let status = gtk::Label::new(Some("正在采集设备树…"));
    status.set_xalign(0.0);
    status.add_css_class("status-bar");
    // 状态栏点击：弹出“以 root 运行”提示（非模态 Popover，相对状态栏定位）。
    {
        let status_for_hint = status.clone();
        let gesture = gtk::GestureClick::new();
        gesture.connect_released(move |_, _, _, _| show_root_hint(&status_for_hint));
        status.add_controller(gesture);
    }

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
        theme_button.connect_toggled(move |button| {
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
        refresh.connect_clicked(move |_| load_model(state.clone()));
    }
    // 系统总览
    {
        let state = state.clone();
        system_button.connect_clicked(move |_| state.rows.clear_selection());
    }
    // 深度采集结果回到主线程
    let state_for_deep = state.clone();
    glib::spawn_future_local(async move {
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

    // 传感器实时刷新：每 2 秒重采一次 sysctl 读数，按传感器全名更新总览卡片。
    {
        let state = state.clone();
        glib::timeout_add_seconds_local(2, move || {
            if let Ok(sensors) = collector::sensors::collect() {
                state.update_sensor_cards(&sensors);
            }
            glib::ControlFlow::Continue
        });
    }
    // 可选增强：每 5 秒轻量 walk 一次设备树计数，数量变化（如 kldload）则自动重采。
    {
        let state = state.clone();
        glib::timeout_add_seconds_local(5, move || {
            if *state.loading_model.borrow() {
                return glib::ControlFlow::Continue;
            }
            let Ok(tree) = DeviceTree::new() else {
                return glib::ControlFlow::Continue;
            };
            let mut count = 0usize;
            if tree
                .walk(|_| {
                    count += 1;
                    true
                })
                .is_err()
            {
                return glib::ControlFlow::Continue;
            }
            let previous = state.device_count.get();
            if previous != 0 && previous != count {
                load_model(state.clone());
            }
            glib::ControlFlow::Continue
        });
    }

    load_model(state);
}

impl AppState {
    fn apply_model(&self, model: HardwareModel) {
        self.rows.populate(&model);
        *self.sensor_cards.borrow_mut() = detail_panel::overview(&self.detail, &model);
        self.status.set_text(&summary_text(&model));
        self.device_count.set(model.len());
        *self.model.borrow_mut() = model;
        *self.loading_model.borrow_mut() = false;
    }

    fn on_selection_changed(&self) {
        let row = self.rows.selected_row();
        match row {
            Some(row) => {
                // 详情页会重建内容，丢弃总览卡片引用（避免对已销毁控件重复刷新）。
                self.sensor_cards.borrow_mut().clear();
                detail_panel::render(&self.detail, &self.model.borrow(), &row);
                self.maybe_load_deep(&row);
            }
            None => {
                let cards = detail_panel::overview(&self.detail, &self.model.borrow());
                *self.sensor_cards.borrow_mut() = cards;
            }
        }
    }

    /// 用最新传感器读数刷新总览卡片（按传感器全名匹配；缺失的保留旧值）。
    fn update_sensor_cards(&self, sensors: &[SensorReading]) {
        let cards = self.sensor_cards.borrow();
        for (name, card) in cards.iter() {
            if let Some(reading) = sensors
                .iter()
                .find(|sensor| sensor.name == *name && sensor.kind == SensorKind::Temperature)
            {
                card.set_value(reading.value);
            }
        }
    }

    fn maybe_load_deep(&self, row: &RowData) {
        if row.kind != RowKind::Device {
            return;
        }
        let index = row.index;
        let needs_deep = {
            let model = self.model.borrow();
            model
                .devices
                .get(index)
                .map(|device| {
                    device.class == DeviceClass::Pci
                        && device.pci.is_none()
                        && device.nvme.is_none()
                })
                .unwrap_or(false)
        };
        if !needs_deep || self.loading.borrow().contains(&index) {
            return;
        }
        self.loading.borrow_mut().insert(index);
        let name = row.name.clone();
        let sender = self.deep_tx.clone();
        std::thread::spawn(move || {
            let result = collector::collect_device_deep(&name).map_err(|err| err.to_string());
            let _ = sender.send_blocking((index, result));
        });
    }

    fn refresh_detail_if(&self, index: usize) {
        let selected = self.rows.selected_row();
        if let Some(row) = selected {
            if row.kind == RowKind::Device && row.index == index {
                detail_panel::render(&self.detail, &self.model.borrow(), &row);
            }
        }
    }
}

fn load_model(state: Rc<AppState>) {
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
    glib::spawn_future_local(async move {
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

/// 状态栏摘要：模式前缀（全量 / 受限）+ 关键计数。
fn summary_text(model: &HardwareModel) -> String {
    let smbios_full = model
        .smbios
        .as_ref()
        .is_some_and(|smbios| smbios.full_parsed);
    let usb_ready = !model.usb_devices.is_empty();
    let mode = if smbios_full && usb_ready {
        "全量模式".to_owned()
    } else {
        // 缺失统计：SMBIOS 非全表 + USB 为空 + 带降级说明的设备数（最多计 3 台）。
        let mut missing = 0usize;
        if !smbios_full {
            missing += 1;
        }
        if !usb_ready {
            missing += 1;
        }
        missing += model
            .devices
            .iter()
            .filter(|device| device.depth_note.is_some())
            .count()
            .min(3);
        format!("受限模式（缺失 {missing} 项）")
    };
    let smbios = model
        .smbios
        .as_ref()
        .map(|smbios| {
            format!(
                "{} {}",
                smbios.system.manufacturer.as_deref().unwrap_or("-"),
                smbios.system.product.as_deref().unwrap_or("-")
            )
        })
        .unwrap_or_else(|| "SMBIOS 不可用".to_owned());
    format!(
        "{mode} · {} 设备 · {} 传感器 · {} 网络接口 · {} USB · {smbios}",
        model.len(),
        model.sensors.len(),
        model.networks.len(),
        model.usb_devices.len(),
    )
}

/// 点击状态栏时在状态栏上方弹出的 root 运行提示（非模态 Popover）。
fn show_root_hint(parent: &gtk::Label) {
    let popover = gtk::Popover::new();
    popover.set_parent(parent);
    popover.set_position(gtk::PositionType::Top);
    popover.set_has_arrow(true);
    let label = gtk::Label::new(Some(
        "以 root 运行可获得完整深度信息：\nsudo target/debug/hwinfo-gui",
    ));
    label.set_xalign(0.0);
    label.set_margin_top(10);
    label.set_margin_bottom(10);
    label.set_margin_start(12);
    label.set_margin_end(12);
    popover.set_child(Some(&label));
    popover.connect_closed(|popover| popover.unparent());
    popover.popup();
}
