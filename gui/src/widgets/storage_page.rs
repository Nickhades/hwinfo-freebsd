//! 存储与健康页：磁盘卡片 + SMART 进度条 + NVMe 健康 + GEOM 分区。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{HardwareModel, StorageDevice, StorageSmart};

use super::detail_common::{clear, format_bytes, muted, opt};

pub fn build_page(container: &gtk::Box, model: &HardwareModel) {
    clear(container);
    let title = gtk::Label::new(Some("存储与健康"));
    title.set_xalign(0.0);
    title.add_css_class("title");
    container.append(&title);

    let hint = gtk::Label::new(Some(
        "SMART 健康：已用寿命 ≤5% 绿 / ≤20% 黄 / >20% 红；NVMe 数据需 root",
    ));
    hint.set_xalign(0.0);
    hint.add_css_class("subtitle");
    container.append(&hint);

    if model.storage.is_empty() {
        muted(container, "未发现磁盘（kern.disks 为空）");
    }
    for disk in &model.storage {
        container.append(&disk_card(disk));
    }

    let nvme: Vec<_> = model
        .devices
        .iter()
        .filter_map(|device| device.nvme.as_ref().map(|nvme| (&device.name, nvme)))
        .collect();
    if !nvme.is_empty() {
        let heading = gtk::Label::new(Some("NVMe 健康"));
        heading.set_xalign(0.0);
        heading.add_css_class("section-title");
        container.append(&heading);
        for (name, nvme) in nvme {
            container.append(&nvme_card(name.as_deref().unwrap_or("nvme"), nvme));
        }
    }
}

fn disk_card(disk: &StorageDevice) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 6);
    card.add_css_class("card");
    let header = gtk::Label::new(Some(&format!(
        "{}   {}   {}",
        disk.name,
        disk.size_bytes
            .map(format_bytes)
            .unwrap_or_else(|| "-".to_owned()),
        opt(&disk.driver)
    )));
    header.set_xalign(0.0);
    header.add_css_class("metric-value");
    header.add_css_class("storage-title");
    card.append(&header);

    match &disk.smart {
        Some(smart) => smart_block(&card, smart),
        None => muted(
            &card,
            disk.smart_note
                .as_deref()
                .unwrap_or("SMART 不支持或需要权限（root）"),
        ),
    }

    if !disk.partitions.is_empty() {
        let label = gtk::Label::new(Some("分区"));
        label.set_xalign(0.0);
        label.add_css_class("field-name");
        card.append(&label);
        for partition in &disk.partitions {
            let text = format!(
                "{} · {} · {}{}",
                partition.name,
                format_bytes(partition.size_bytes),
                partition.class_name,
                partition
                    .label
                    .as_deref()
                    .map(|label| format!(" · {label}"))
                    .unwrap_or_default()
            );
            let row = gtk::Label::new(Some(&text));
            row.set_xalign(0.0);
            row.set_selectable(true);
            row.add_css_class("partition-row");
            card.append(&row);
        }
    }
    card
}

fn smart_block(card: &gtk::Box, smart: &StorageSmart) {
    if !smart.supported {
        muted(card, "SMART 不支持（控制器未报告 ATA SMART）");
        return;
    }
    let temperature = smart
        .temperature_celsius
        .map(|value| format!("{value} °C"))
        .unwrap_or_else(|| "-".to_owned());
    let hours = smart
        .power_on_hours
        .map(|value| format!("{value} h"))
        .unwrap_or_else(|| "-".to_owned());
    let line = gtk::Label::new(Some(&format!("温度 {temperature} · 通电 {hours}")));
    line.set_xalign(0.0);
    line.add_css_class("field-value");
    card.append(&line);
}

fn nvme_card(name: &str, nvme: &core_rs::model::NvmeDevice) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 6);
    card.add_css_class("card");

    let header = gtk::Label::new(Some(&format!("{}   {}", name, nvme.controller.model)));
    header.set_xalign(0.0);
    header.add_css_class("storage-title");
    card.append(&header);

    let used = nvme.smart.percentage_used;
    let bar = gtk::ProgressBar::new();
    bar.set_fraction(f64::from(used) / 100.0);
    bar.set_tooltip_text(Some(&format!(
        "NVMe 已用寿命 {used}%：≤5% 绿 / ≤20% 黄 / >20% 红"
    )));
    bar.add_css_class(if used <= 5 {
        "bar-good"
    } else if used <= 20 {
        "bar-warn"
    } else {
        "bar-bad"
    });
    card.append(&bar);

    let health = if nvme.smart.critical_warning.any() {
        "告警"
    } else {
        "正常"
    };
    let status = gtk::Label::new(Some(&format!(
        "已用寿命 {used}% · 可用备用 {}% · 温度 {:.1} °C · 健康：{}",
        nvme.smart.available_spare, nvme.smart.temperature_celsius, health
    )));
    status.set_xalign(0.0);
    status.add_css_class("field-value");
    status.set_tooltip_text(Some(&format!(
        "NVMe SMART：数据单元读 {} / 写 {}；通电 {} h；媒体错误 {}",
        nvme.smart.data_units_read,
        nvme.smart.data_units_written,
        nvme.smart.power_on_hours,
        nvme.smart.media_errors
    )));
    card.append(&status);
    card
}
