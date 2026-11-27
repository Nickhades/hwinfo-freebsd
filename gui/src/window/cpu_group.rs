//! CPU 聚合行：树里的父节点，展开后显示原始 cpuN 节点。

use core_rs::model::DeviceInfo;

use super::device_rows::{group_row as make_group_row, RowKind};

pub fn group_row(cpus: &[&DeviceInfo], brand: Option<&str>) -> super::device_rows::RowData {
    let name = brand
        .map(|brand| brand.split(" with ").next().unwrap_or(brand).to_owned())
        .map(|brand| format!("{brand}（{} 核）", cpus.len()))
        .unwrap_or_else(|| format!("CPU 核心（{} 核）", cpus.len()));
    make_group_row(
        RowKind::CpuGroup,
        "cpu-group",
        name,
        "cpu",
        "展开查看逻辑核心 / 聚合详情".to_owned(),
        "cpu",
    )
}
