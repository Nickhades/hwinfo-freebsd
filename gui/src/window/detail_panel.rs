//! 右侧详情面板路由：总览登记实时刷新卡片，选中行按 `RowKind` 分发到各 widget。

use gtk4 as gtk;

use core_rs::model::HardwareModel;

use super::device_list::{RowData, RowKind};
use crate::widgets::detail_common::clear;
use crate::widgets::detail_cpu_group;
use crate::widgets::detail_device;
use crate::widgets::detail_group;
use crate::widgets::detail_overview;
use crate::widgets::detail_storage;
use crate::widgets::detail_usb;
use crate::widgets::sensor_card::SensorCard;

/// 未选中设备时的系统总览。
///
/// 返回值为主窗口登记的实时刷新卡片（传感器全名 → 卡片）。
pub fn overview(container: &gtk::Box, model: &HardwareModel) -> Vec<(String, SensorCard)> {
    detail_overview::overview(container, model)
}

/// 选中设备 / USB / 存储行后的详情。
pub fn render(container: &gtk::Box, model: &HardwareModel, row: &RowData) {
    clear(container);
    match row.kind {
        RowKind::Device => detail_device::render(container, model, row.index),
        RowKind::Usb => detail_usb::render(container, model, row.index),
        RowKind::Storage => detail_storage::render(container, model, row.index),
        RowKind::CpuGroup => detail_cpu_group::render(container, model),
        RowKind::UsbGroup => detail_group::usb(container, model),
        RowKind::StorageGroup => detail_group::storage(container, model),
    }
}
