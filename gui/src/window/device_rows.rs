//! 设备行数据：设备树 / USB / 存储 / 分组行的展示模型。
//!
//! 真正的层级由 `tree_model.rs` 用 `DeviceInfo.parent` 重建；本文件只负责
//! 单行字段、图标和 JSON。列控件在 `device_columns.rs`。

use core_rs::model::{DeviceClass, DeviceInfo, StorageDevice, UsbDevice};

use crate::widgets::detail_common::format_bytes;

/// 顶栏快捷过滤。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceFilter {
    All,
    Storage,
    Network,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    Device,
    Usb,
    Storage,
    CpuGroup,
    UsbGroup,
    StorageGroup,
}

/// ColumnView/TreeListModel 中一行对应的数据。
#[derive(Debug, Clone)]
pub struct RowData {
    pub kind: RowKind,
    pub index: usize,
    /// TreeListModel 的稳定 id（父子映射用）。
    pub tree_id: String,
    pub name: String,
    pub class: String,
    pub subtitle: String,
    pub icon: String,
    /// 该行对应模型的 JSON（右键“复制 JSON”用；分组行为空）。
    pub json: String,
}

pub fn device_row(index: usize, device: &DeviceInfo) -> RowData {
    RowData {
        kind: RowKind::Device,
        index,
        tree_id: format!("dev:{index}"),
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
        tree_id: format!("usb:{index}"),
        name: usb.display_name(),
        class: "usb".to_owned(),
        subtitle: format!(
            "{} · {} · bus {}",
            usb.vendor_product(),
            usb.speed_name(),
            usb.bus
        ),
        icon: "usb".to_owned(),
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
        tree_id: format!("storage:{index}"),
        name: disk.name.clone(),
        class: "storage".to_owned(),
        subtitle: format!(
            "{size} · {} · {} 分区",
            disk.driver.as_deref().unwrap_or("-"),
            disk.partitions.len()
        ),
        icon: "storage".to_owned(),
        json: serde_json::to_string_pretty(disk).unwrap_or_default(),
    }
}

pub fn group_row(
    kind: RowKind,
    tree_id: &str,
    name: String,
    class: &str,
    subtitle: String,
    icon: &str,
) -> RowData {
    RowData {
        kind,
        index: 0,
        tree_id: tree_id.to_owned(),
        name,
        class: class.to_owned(),
        subtitle,
        icon: icon.to_owned(),
        json: String::new(),
    }
}

/// 分类图标：优先看名称前缀，其次 class/描述，避免 unknown 灰图标。
fn icon_for(class: &str, name: &str, desc: &str) -> &'static str {
    let text = format!("{name} {desc}").to_lowercase();
    if text.contains("xhci") || text.contains("ehci") || text.contains("uhub") {
        return "usb";
    }
    if text.contains("hostb") || text.contains("pcib") || text.contains("pci-pci") {
        return "bridge";
    }
    if text.contains("nvme") || text.contains("nda") {
        return "disk";
    }
    if text.contains("vga") || text.contains("display") || text.contains("3d") {
        return "display";
    }
    if text.contains("ethernet") || text.contains("network") || text.contains("wireless") {
        return "network";
    }
    if text.contains("audio") {
        return "audio";
    }
    match class {
        "pci" => "chip",
        "usb" => "usb",
        "cpu" => "cpu",
        "storage" => "storage",
        _ => "tool",
    }
}

/// 网络控制器：PCI class code base=0x02 或常见网络关键字（解释层，非硬编码型号）。
pub(crate) fn is_network(device: &core_rs::model::DeviceInfo) -> bool {
    if let Some(code) = device.pci_class_code {
        if code >> 16 == 0x02 {
            return true;
        }
    }
    let text = format!(
        "{} {}",
        device.name.as_deref().unwrap_or("").to_ascii_lowercase(),
        device.desc.as_deref().unwrap_or("").to_ascii_lowercase()
    );
    [
        "ethernet", "wireless", "wifi", "network", "wlan", "rtw", "re0",
    ]
    .iter()
    .any(|hint| text.contains(hint))
}
