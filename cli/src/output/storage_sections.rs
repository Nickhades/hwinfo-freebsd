//! CLI 存储协议栈、USB 与深度信息。

use core_rs::i18n::{self, tr};
use core_rs::model::{HardwareModel, StorageDevice};

use super::style::{format_bytes, Style};

pub(super) fn storage(model: &HardwareModel, style: Style) {
    if model.storage.is_empty() {
        println!("  {}", style.dim(tr("未检测到磁盘", "no disks detected")));
        return;
    }
    for disk in &model.storage {
        storage_card(disk, style);
    }
}

fn storage_card(disk: &StorageDevice, style: Style) {
    let size = disk
        .size_bytes
        .map(format_bytes)
        .unwrap_or_else(|| "-".to_owned());
    println!(
        "  {} {} {}",
        style.bold(&disk.name),
        style.dim(&size),
        style.key(disk.driver.as_deref().unwrap_or("-"))
    );
    if let Some(interface) = &disk.interface {
        println!(
            "    {} {}  {} {}  {} {}{}",
            style.key(tr("物理", "physical")),
            i18n::text(interface.physical.as_deref().unwrap_or("-")),
            style.key(tr("通道", "transport")),
            i18n::text(interface.transport.as_deref().unwrap_or("-")),
            style.key(tr("协议", "protocol")),
            i18n::text(interface.protocol.as_deref().unwrap_or("-")),
            interface
                .source
                .as_deref()
                .map(|source| format!("  ({source})"))
                .unwrap_or_default()
        );
        if let Some(note) = &interface.note {
            println!("    {} {}", style.warn("⚠"), style.dim(&i18n::text(note)));
        }
    }
    match &disk.smart {
        Some(smart) => {
            println!(
                "    {} {:.1}°C · {} h · {} {} · {} {}",
                style.key(tr("SMART", "SMART")),
                smart.temperature_celsius.map(f64::from).unwrap_or(0.0),
                smart.power_on_hours.unwrap_or(0),
                style.key(tr("重映射", "realloc")),
                smart.reallocated_sectors.unwrap_or(0),
                style.key(tr("磨损", "wear")),
                smart.wear_leveling.unwrap_or(0)
            );
        }
        None => {
            if let Some(note) = &disk.smart_note {
                println!(
                    "    {} {}",
                    style.dim(tr("SMART:", "SMART:")),
                    style.dim(note)
                );
            }
        }
    }
    if !disk.partitions.is_empty() {
        println!(
            "    {} {}",
            style.key(tr("分区", "partitions")),
            style.dim(
                &disk
                    .partitions
                    .iter()
                    .map(|p| p.name.clone())
                    .collect::<Vec<_>>()
                    .join(" · ")
            )
        );
    }
}

pub(super) fn usb(model: &HardwareModel, style: Style) {
    if model.usb_devices.is_empty() {
        println!(
            "  {}",
            style.dim(tr(
                "未检测到 USB 设备（非 root 可能受限）",
                "no USB devices (root may be required)"
            ))
        );
        return;
    }
    for usb in &model.usb_devices {
        println!(
            "  {} {:<20} {} · {} · bus {}",
            style.good("⊙"),
            style.bold(&usb.display_name()),
            usb.vendor_product(),
            usb.speed_name(),
            usb.bus
        );
    }
}

pub(super) fn deep(model: &HardwareModel, style: Style) {
    let mut printed = false;
    for device in &model.devices {
        let name = device.name.as_deref().unwrap_or("-");
        if let Some(pci) = &device.pci {
            printed = true;
            let link = pci
                .link
                .map(|link| format!("{} x{}", link.generation(), link.width))
                .unwrap_or_else(|| "-".to_owned());
            println!(
                "  {} {:04x}:{:04x} {:<28} {:>6} {}",
                style.key(name),
                pci.vendor_id,
                pci.device_id,
                pci.class_name,
                link,
                style.dim(&format!(
                    "BDF {:04x}:{:02x}:{:02x}.{}",
                    pci.domain, pci.bus, pci.slot, pci.func
                ))
            );
        }
        if let Some(nvme) = &device.nvme {
            printed = true;
            println!(
                "  {} {} · {:.1}°C · {}% {}",
                style.key(name),
                nvme.controller.model,
                nvme.smart.temperature_celsius,
                nvme.smart.percentage_used,
                style.good(tr("健康", "healthy"))
            );
        }
        if let Some(note) = &device.depth_note {
            printed = true;
            println!("  {} {}", style.key(name), style.dim(note));
        }
    }
    if !printed {
        println!(
            "  {}",
            style.dim(tr(
                "无深度信息（需要 root）",
                "no deep data (root required)"
            ))
        );
    }
}
