//! 存储详情：磁盘基本信息 + ATA/SAT SMART（无数据时灰字降级）+ GEOM 分区。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{HardwareModel, StorageDevice, StorageSmart};

use super::detail_common::{clear, format_bytes, line, muted, opt, section, title};

/// 渲染存储详情；`index` 为 `model.storage` 的下标。
pub fn render(container: &gtk::Box, model: &HardwareModel, index: usize) {
    let Some(disk) = model.storage.get(index) else {
        clear(container);
        container.append(&title("存储设备不存在"));
        return;
    };
    clear(container);
    container.append(&title(&disk.name));
    container.append(&line("驱动", opt(&disk.driver)));
    container.append(&line(
        "容量",
        &disk
            .size_bytes
            .map(format_bytes)
            .unwrap_or_else(|| "-".to_owned()),
    ));
    container.append(&line("分区数", &format!("{}", disk.partitions.len())));

    container.append(&section("SMART"));
    match &disk.smart {
        Some(smart) => render_smart(container, smart),
        None => muted(
            container,
            disk.smart_note
                .as_deref()
                .unwrap_or("SMART 不支持或需要权限（root）"),
        ),
    }

    render_partitions(container, disk);
}

/// SMART 属性：只展示实际读到的项（`None` 表示该属性未读取）。
fn render_smart(container: &gtk::Box, smart: &StorageSmart) {
    if !smart.supported {
        muted(container, "SMART 不支持（控制器未报告 ATA SMART）");
        return;
    }
    if !smart.enabled {
        muted(container, "SMART 未启用（可能需要在 BIOS/控制器中开启）");
    }
    let fields: [(&str, Option<String>); 7] = [
        (
            "温度",
            smart.temperature_celsius.map(|value| format!("{value} °C")),
        ),
        (
            "通电小时",
            smart.power_on_hours.map(|value| format!("{value} 小时")),
        ),
        (
            "重映射",
            smart
                .reallocated_sectors
                .map(|value| format!("{value} 个扇区")),
        ),
        (
            "待定扇区",
            smart.pending_sectors.map(|value| format!("{value} 个")),
        ),
        (
            "不可纠正",
            smart
                .uncorrectable_sectors
                .map(|value| format!("{value} 个扇区")),
        ),
        ("CRC", smart.crc_errors.map(|value| format!("{value} 次"))),
        ("磨损", smart.wear_leveling.map(|value| format!("{value}"))),
    ];
    let mut shown = 0usize;
    for (name, value) in fields {
        if let Some(value) = value {
            container.append(&line(name, &value));
            shown += 1;
        }
    }
    if shown == 0 {
        muted(container, "SMART 已启用，但未读到任何属性");
    }
}

/// GEOM 分区列表：`nda0p1 · 260.0 MiB · gpt/efiboot0 · PART`。
fn render_partitions(container: &gtk::Box, disk: &StorageDevice) {
    container.append(&section(&format!("分区（{}）", disk.partitions.len())));
    if disk.partitions.is_empty() {
        muted(container, "无分区信息（可能不需要分区或 GEOM 不可读）");
        return;
    }
    for partition in &disk.partitions {
        let mut value = format_bytes(partition.size_bytes);
        if let Some(label) = &partition.label {
            value.push_str(" · ");
            value.push_str(label);
        }
        value.push_str(" · ");
        value.push_str(&partition.class_name);
        let row = line(&partition.name, &value);
        row.add_css_class("partition-row");
        container.append(&row);
    }
}
