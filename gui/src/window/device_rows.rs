//! 设备列表行数据与列构建：分类图标（emoji badge）、文本列、JSON 预计算。
//!
//! 拆自 `device_list.rs`，保持单文件 ≤250 行；行数据由 `device_list::RowsView`
//! 在 populate 时调用这里的构造函数。

use gtk::glib;
use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{DeviceClass, DeviceInfo, StorageDevice, UsbDevice};

use crate::widgets::detail_common::format_bytes;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    Device,
    Usb,
    Storage,
    CpuGroup,
}

/// ColumnView 中一行对应的数据（BoxedAnyObject 包装，无需 GObject 子类）。
#[derive(Debug, Clone)]
pub struct RowData {
    pub kind: RowKind,
    pub index: usize,
    pub name: String,
    pub class: String,
    pub subtitle: String,
    pub icon: String,
    /// 该行对应模型的 JSON（右键“复制 JSON”用）。
    pub json: String,
}

pub fn columns(view: &gtk::ColumnView) -> Vec<gtk::ColumnViewColumn> {
    vec![
        make_device_column(view),
        make_column("类型", |row| row.class.clone()),
        make_column("详情", |row| row.subtitle.clone()),
    ]
}

pub fn device_row(index: usize, device: &DeviceInfo) -> RowData {
    RowData {
        kind: RowKind::Device,
        index,
        name: device
            .name
            .clone()
            .unwrap_or_else(|| "(未命名设备)".to_owned()),
        class: device.class.as_str().to_owned(),
        subtitle: if device.class == DeviceClass::Cpu {
            "ACPI".to_owned()
        } else {
            device
                .desc
                .clone()
                .or_else(|| device.location.clone())
                .or_else(|| device.driver.clone())
                .unwrap_or_else(|| "-".to_owned())
        },
        icon: icon_for(
            device.class.as_str(),
            device.name.as_deref().unwrap_or_default(),
            device.desc.as_deref().unwrap_or_default(),
        )
        .to_owned(),
        json: serde_json::to_string_pretty(device).unwrap_or_default(),
    }
}

pub fn usb_row(index: usize, usb: &UsbDevice) -> RowData {
    RowData {
        kind: RowKind::Usb,
        index,
        name: usb.display_name(),
        class: "usb".to_owned(),
        subtitle: format!(
            "{} · {} · bus {}",
            usb.vendor_product(),
            usb.speed_name(),
            usb.bus
        ),
        icon: icon_for("usb", &usb.display_name(), "").to_owned(),
        json: serde_json::to_string_pretty(usb).unwrap_or_default(),
    }
}

pub fn storage_row(index: usize, disk: &StorageDevice) -> RowData {
    let size = disk
        .size_bytes
        .map(format_bytes)
        .unwrap_or_else(|| "-".to_owned());
    RowData {
        kind: RowKind::Storage,
        index,
        name: disk.name.clone(),
        class: "storage".to_owned(),
        subtitle: format!(
            "{size} · {} · {} 分区",
            disk.driver.as_deref().unwrap_or("-"),
            disk.partitions.len()
        ),
        icon: icon_for("storage", &disk.name, "").to_owned(),
        json: serde_json::to_string_pretty(disk).unwrap_or_default(),
    }
}

/// 分类图标（emoji badge；不依赖系统图标主题是否安装对应 symbolic icon）。
fn icon_for(class: &str, name: &str, desc: &str) -> &'static str {
    let text = format!("{name} {desc}").to_lowercase();
    match class {
        "pci" => {
            if text.contains("vga") || text.contains("display") || text.contains("3d") {
                "🖥"
            } else if text.contains("ethernet")
                || text.contains("network")
                || text.contains("wireless")
            {
                "🌐"
            } else if text.contains("nvm")
                || text.contains("sata")
                || text.contains("raid")
                || text.contains("sas")
            {
                "💾"
            } else if text.contains("audio") {
                "🔊"
            } else if text.contains("usb") {
                "🔌"
            } else {
                "🧩"
            }
        }
        "usb" => "🔌",
        "cpu" => "🧠",
        "storage" => "💾",
        _ => "🔧",
    }
}

fn make_device_column(view: &gtk::ColumnView) -> gtk::ColumnViewColumn {
    let factory = gtk::SignalListItemFactory::new();
    let view = view.clone();
    factory.connect_setup(move |_, item| {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        row.set_margin_start(8);
        row.set_margin_end(8);
        let icon = gtk::Label::new(None);
        icon.add_css_class("device-badge");
        let label = gtk::Label::new(None);
        label.set_xalign(0.0);
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        row.append(&icon);
        row.append(&label);
        if let Some(list_item) = item.downcast_ref::<gtk::ListItem>() {
            list_item.set_child(Some(&row));
            super::row_context::attach(&row, list_item, &view);
        }
    });
    factory.connect_bind(|_, item| {
        let Some(list_item) = item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let Some(object) = list_item.item() else {
            return;
        };
        let Some(boxed) = object.downcast_ref::<glib::BoxedAnyObject>() else {
            return;
        };
        let row = boxed.borrow::<RowData>();
        let Some(parent) = list_item.child() else {
            return;
        };
        let Ok(container) = parent.downcast::<gtk::Box>() else {
            return;
        };
        if let Some(icon) = container
            .first_child()
            .and_then(|child| child.downcast::<gtk::Label>().ok())
        {
            icon.set_text(&row.icon);
        }
        if let Some(label) = container
            .first_child()
            .and_then(|child| child.next_sibling())
            .and_then(|child| child.downcast::<gtk::Label>().ok())
        {
            label.set_text(&row.name);
        }
    });
    gtk::ColumnViewColumn::builder()
        .title("设备")
        .factory(&factory)
        .expand(true)
        .resizable(true)
        .build()
}

fn make_column(title: &str, get: fn(&RowData) -> String) -> gtk::ColumnViewColumn {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let label = gtk::Label::new(None);
        label.set_xalign(0.0);
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        label.set_margin_start(8);
        label.set_margin_end(8);
        if let Some(list_item) = item.downcast_ref::<gtk::ListItem>() {
            list_item.set_child(Some(&label));
        }
    });
    factory.connect_bind(move |_, item| {
        let Some(list_item) = item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let Some(object) = list_item.item() else {
            return;
        };
        let Some(boxed) = object.downcast_ref::<glib::BoxedAnyObject>() else {
            return;
        };
        let row = boxed.borrow::<RowData>();
        if let Some(label) = list_item
            .child()
            .and_then(|child| child.downcast::<gtk::Label>().ok())
        {
            label.set_text(&get(&row));
        }
    });
    gtk::ColumnViewColumn::builder()
        .title(title)
        .factory(&factory)
        .expand(true)
        .resizable(true)
        .build()
}
