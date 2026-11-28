//! 摘要页 内存 / 存储 / 网络卡片。

use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::HardwareModel;

use super::detail_common::format_bytes;
use super::summary_cards::{card, field};

pub(super) fn memory_card(model: &HardwareModel) -> gtk::Frame {
    let (frame, grid) = card(tr("内存 / 插槽", "Memory / slots"));
    let Some(smbios) = &model.smbios else {
        field(
            &grid,
            0,
            tr("状态", "Status"),
            tr("SMBIOS 不可用", "SMBIOS unavailable"),
        );
        return frame;
    };
    let installed: Vec<_> = smbios
        .memory
        .iter()
        .filter(|module| module.installed)
        .collect();
    let total: u64 = installed.iter().map(|module| module.size_bytes).sum();
    field(&grid, 0, tr("总量", "Total"), &format_bytes(total));
    field(
        &grid,
        1,
        tr("已安装 / 插槽", "Installed / slots"),
        &format!("{} / {}", installed.len(), smbios.memory.len()),
    );
    for (index, module) in installed.iter().enumerate() {
        field(
            &grid,
            2 + index as i32,
            &format!("DIMM {index}"),
            &format!(
                "{} · {} · {} MT/s",
                module.manufacturer.as_deref().unwrap_or("-"),
                module.type_name(),
                module.speed_mts
            ),
        );
    }
    frame
}

pub(super) fn storage_card(model: &HardwareModel) -> gtk::Frame {
    let (frame, grid) = card(tr("存储", "Storage"));
    if model.storage.is_empty() {
        field(
            &grid,
            0,
            tr("状态", "Status"),
            tr("未检测到磁盘", "no disks"),
        );
        return frame;
    }
    for (index, disk) in model.storage.iter().enumerate() {
        let size = disk
            .size_bytes
            .map(format_bytes)
            .unwrap_or_else(|| "-".to_owned());
        let protocol = disk
            .interface
            .as_ref()
            .and_then(|iface| iface.protocol.as_deref())
            .unwrap_or("-");
        field(
            &grid,
            index as i32,
            &disk.name,
            &format!("{size} · {protocol}"),
        );
    }
    frame
}

pub(super) fn network_card(model: &HardwareModel) -> gtk::Frame {
    let (frame, grid) = card(tr("网络 / 电池", "Network / battery"));
    let up = model.networks.iter().filter(|net| net.up).count();
    field(
        &grid,
        0,
        tr("网络", "Network"),
        &format!("{up} UP / {} total", model.networks.len()),
    );
    for (index, net) in model.networks.iter().take(3).enumerate() {
        field(
            &grid,
            1 + index as i32,
            &net.name,
            &format!("{} · MTU {}", net.mac.as_deref().unwrap_or("-"), net.mtu),
        );
    }
    if let Some(battery) = &model.battery {
        field(
            &grid,
            4,
            tr("电池", "Battery"),
            &format!(
                "{:.1}% · {} cycles",
                battery.capacity_percent.unwrap_or(0.0),
                battery.cycle_count.unwrap_or(0)
            ),
        );
    }
    frame
}
