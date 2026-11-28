//! HWiNFO 风格系统摘要：CPU / 平台 / GPU / 内存 / 存储 / 网络卡片矩阵。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::HardwareModel;

use super::detail_common::{clear, title};
use super::summary_cards::{cpu_card, gpu_card, platform_card};
use super::summary_extra::{health_card, sensor_card, usb_card};
use super::summary_inventory::{memory_card, network_card, storage_card};

pub fn build(container: &gtk::Box, model: &HardwareModel) {
    clear(container);
    container.append(&title(tr("系统摘要", "System summary")));
    let subtitle = gtk::Label::new(Some(tr(
        "CPU / 主板 / 内存 / GPU / 存储 一眼总览",
        "CPU / board / memory / GPU / storage at a glance",
    )));
    subtitle.set_xalign(0.0);
    subtitle.add_css_class("subtitle");
    container.append(&subtitle);

    let grid = gtk::Grid::builder()
        .column_spacing(10)
        .row_spacing(10)
        .column_homogeneous(true)
        .build();
    grid.add_css_class("summary-grid");
    grid.attach(&cpu_card(model), 0, 0, 1, 1);
    grid.attach(&platform_card(model), 1, 0, 1, 1);
    grid.attach(&gpu_card(model), 2, 0, 1, 1);
    grid.attach(&memory_card(model), 0, 1, 1, 1);
    grid.attach(&storage_card(model), 1, 1, 1, 1);
    grid.attach(&network_card(model), 2, 1, 1, 1);
    grid.attach(&usb_card(model), 0, 2, 1, 1);
    grid.attach(&sensor_card(model), 1, 2, 1, 1);
    grid.attach(&health_card(model), 2, 2, 1, 1);
    container.append(&grid);
}
