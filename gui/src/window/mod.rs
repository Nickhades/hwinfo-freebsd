//! GTK4 主窗口：左侧虚拟化设备列表 + 右侧按需详情 + 双主题 + 刷新。

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::collector;
use core_rs::model::{DeviceClass, HardwareModel};
use core_rs::{DeviceDeep, DeviceTree};

use crate::icon;
use crate::theme::{self, Theme};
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

    load_model(state);
}

impl AppState {
    fn apply_model(&self, model: HardwareModel) {
        self.rows.populate(&model);
        detail_panel::overview(&self.detail, &model);
        self.status.set_text(&summary_text(&model));
        *self.model.borrow_mut() = model;
    }

    fn on_selection_changed(&self) {
        let row = self.rows.selected_row();
        match row {
            Some(row) => {
                detail_panel::render(&self.detail, &self.model.borrow(), &row);
                self.maybe_load_deep(&row);
            }
            None => detail_panel::overview(&self.detail, &self.model.borrow()),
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
    state.status.set_text("正在采集设备树…");
    let (sender, receiver) = async_channel::bounded::<Result<HardwareModel, String>>(1);
    std::thread::spawn(move || {
        let result = DeviceTree::new()
            .and_then(|tree| collector::collect_base(&tree))
            .map_err(|err| err.to_string());
        let _ = sender.send_blocking(result);
    });
    glib::spawn_future_local(async move {
        if let Ok(result) = receiver.recv().await {
            match result {
                Ok(model) => state.apply_model(model),
                Err(err) => state.status.set_text(&format!("采集失败：{err}")),
            }
        }
    });
}

fn summary_text(model: &HardwareModel) -> String {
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
    let deep_limited = model
        .smbios
        .as_ref()
        .is_some_and(|smbios| smbios.note.is_some());
    format!(
        "{} 设备 · {} 传感器 · {} 网络接口 · {} USB · {} · {}",
        model.len(),
        model.sensors.len(),
        model.networks.len(),
        model.usb_devices.len(),
        smbios,
        if deep_limited {
            "深度信息受限（需要 root）"
        } else {
            "深度信息就绪"
        },
    )
}
