//! 存储协议栈卡片：物理接口 → 总线 → 协议 → GEOM（v3.3）。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{HardwareModel, StorageDevice};

use super::nvme_health;

pub fn build(card: &gtk::Box, disk: &StorageDevice, model: &HardwareModel) {
    let Some(interface) = disk.interface.as_ref() else {
        return;
    };
    let stack = gtk::Box::new(gtk::Orientation::Vertical, 1);
    stack.add_css_class("protocol-stack");
    let source = match interface.source.as_deref() {
        Some("umass-serial") => "sysctl 串号匹配",
        Some("umass-single") => "sysctl（单 USB 盘）",
        Some("umass-ambiguous") => "推断（多 USB 盘匹配失败）",
        Some("name-rule") => "盘名推断",
        _ => "自动探测",
    };
    let heading = gtk::Label::new(Some(&format!("接口协议栈 · 来源：{source}")));
    heading.set_xalign(0.0);
    heading.add_css_class("field-name");
    stack.append(&heading);

    protocol_row(
        &stack,
        "物理接口",
        interface.physical.as_deref().unwrap_or("未知"),
    );
    arrow(&stack);

    let mut transport = interface
        .transport
        .clone()
        .unwrap_or_else(|| "未知".to_owned());
    let mut link_warning = None;
    if disk.name.starts_with("nda") {
        if let Some(controller) = nvme_health::controller(model, &disk.name) {
            if let Some(link) = controller.pci.as_ref().and_then(|pci| pci.link) {
                transport = format!("PCIe {} x{}", link.generation(), link.width);
                if link.width <= 1 || link.generation().contains("1") {
                    link_warning = Some("PCIe 链路为 x1/Gen1，可能受插槽共享或转接限制");
                }
            }
        }
    }
    protocol_row(&stack, "总线通道", &transport);
    arrow(&stack);

    let protocol = interface.protocol.as_deref().unwrap_or("未知");
    let protocol_label = protocol_row(&stack, "通信协议", protocol);
    if protocol == "BOT" {
        protocol_label.add_css_class("warn");
    } else if matches!(protocol, "UASP" | "NVMe") {
        protocol_label.add_css_class("good");
    }
    arrow(&stack);
    protocol_row(
        &stack,
        "GEOM 设备",
        &format!("{}（{}）", disk.name, storage_kind(disk)),
    );

    if let Some(note) = &interface.note {
        let text = if protocol == "BOT" {
            format!("⚠ {note}")
        } else {
            note.clone()
        };
        let hint = gtk::Label::new(Some(&text));
        hint.set_xalign(0.0);
        hint.set_wrap(true);
        hint.add_css_class(if protocol == "BOT" { "warn" } else { "muted" });
        stack.append(&hint);
    }
    if let Some(warning) = link_warning {
        let label = gtk::Label::new(Some(&format!("⚠ {warning}")));
        label.set_xalign(0.0);
        label.set_wrap(true);
        label.add_css_class("warn");
        stack.append(&label);
    }
    card.append(&stack);
}

fn arrow(parent: &gtk::Box) {
    let label = gtk::Label::new(Some("↓"));
    label.set_xalign(0.0);
    label.set_margin_start(30);
    label.add_css_class("protocol-arrow");
    parent.append(&label);
}

fn protocol_row(parent: &gtk::Box, key: &str, value: &str) -> gtk::Label {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let key_label = gtk::Label::new(Some(key));
    key_label.set_xalign(0.0);
    key_label.set_width_chars(10);
    key_label.add_css_class("field-name");
    let value_label = gtk::Label::new(Some(value));
    value_label.set_xalign(0.0);
    value_label.set_wrap(true);
    value_label.set_selectable(true);
    value_label.add_css_class("field-value");
    row.append(&key_label);
    row.append(&value_label);
    parent.append(&row);
    value_label
}

fn storage_kind(disk: &StorageDevice) -> &'static str {
    if disk.name.starts_with("nda") {
        "NVMe 命名空间"
    } else if disk.name.starts_with("ada") {
        "SATA 磁盘"
    } else if disk.name.starts_with("da") {
        "CAM/SCSI 磁盘"
    } else {
        "块设备"
    }
}
