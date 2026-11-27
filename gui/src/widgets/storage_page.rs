//! 存储与健康页：磁盘卡片 + SMART 进度条 + 内联 NVMe SMART + GEOM 分区。
//!
//! `ndaX` 无 ATA SMART 时按数字后缀关联 `nvmeX` 控制器；模型里已有深度数据
//! 就直接内联展示，没有则显示“自动读取中/需要 root”，不把用户赶去别的页。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::{HardwareModel, StorageDevice, StorageSmart};

use super::detail_common::{clear, format_bytes, muted, opt};
use super::nvme_health;
use super::storage_protocol;

pub fn build_page(container: &gtk::Box, model: &HardwareModel) {
    clear(container);
    let title = gtk::Label::new(Some(tr("存储与健康", "Storage & Health")));
    title.set_xalign(0.0);
    title.add_css_class("title");
    container.append(&title);

    let hint = gtk::Label::new(Some(tr(
        "SMART：已用寿命 ≤5% 绿 / ≤20% 黄 / >20% 红；NVMe 会自动读取并内联显示（需 root）",
        "SMART: wear ≤5% green / ≤20% yellow / >20% red; NVMe is read inline automatically (root required)",
    )));
    hint.set_xalign(0.0);
    hint.set_wrap(true);
    hint.add_css_class("subtitle");
    container.append(&hint);

    if model.storage.is_empty() {
        muted(
            container,
            tr(
                "未发现磁盘（kern.disks 为空）",
                "No disks found (kern.disks empty)",
            ),
        );
    }
    for disk in &model.storage {
        container.append(&disk_card(disk, model));
    }
}

fn disk_card(disk: &StorageDevice, model: &HardwareModel) -> gtk::Box {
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
    storage_protocol::build(&card, disk, model);

    match &disk.smart {
        Some(smart) => smart_block(&card, smart),
        None => match nvme_health::matching(model, &disk.name) {
            Some(nvme) => {
                let label = gtk::Label::new(Some(tr(
                    "NVMe 健康（与控制器同源）",
                    "NVMe health (same controller)",
                )));
                label.set_xalign(0.0);
                label.add_css_class("field-name");
                card.append(&label);
                nvme_health::inline_block(&card, nvme);
            }
            None => {
                let controller = nvme_health::controller(model, &disk.name);
                let text = match controller {
                    Some(device) => device.depth_note.clone().unwrap_or_else(|| {
                        tr(
                            "正在自动读取 NVMe SMART…（需要 root）",
                            "Reading NVMe SMART… (root required)",
                        )
                        .to_owned()
                    }),
                    None => disk.smart_note.clone().unwrap_or_else(|| {
                        tr(
                            "SMART 不支持或需要权限（root）",
                            "SMART unavailable or root required",
                        )
                        .to_owned()
                    }),
                };
                muted(&card, &text);
            }
        },
    }

    if !disk.partitions.is_empty() {
        let label = gtk::Label::new(Some(tr("分区", "Partitions")));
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
        muted(
            card,
            tr(
                "SMART 不支持（控制器未报告 ATA SMART）",
                "SMART unavailable (controller did not report ATA SMART)",
            ),
        );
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
    let line = gtk::Label::new(Some(&format!(
        "{} {temperature} · {} {hours}",
        tr("温度", "Temperature"),
        tr("通电", "Power-on")
    )));
    line.set_xalign(0.0);
    line.add_css_class("field-value");
    card.append(&line);
}
