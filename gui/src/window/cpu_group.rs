//! UI 层 CPU 聚合行：把 16 个 `cpuN` devinfo 节点折叠成一行。
//!
//! 不修改 core-rs 的底层模型（SSOT：C 取数据、Rust 组装解释），仅在列表视图
//! 做展示聚合；展开后仍是原始 cpu0…cpuN 行，详情可逐核查看。

use core_rs::model::DeviceInfo;

use super::device_rows::{RowData, RowKind};

/// 构造聚合行；`cpus` 是原始 CPU 设备切片。
pub fn group_row(cpus: &[&DeviceInfo], brand: Option<&str>, expanded: bool) -> RowData {
    RowData {
        kind: RowKind::CpuGroup,
        index: 0,
        name: brand
            .map(|brand| brand.split(" with ").next().unwrap_or(brand).to_owned())
            .map(|brand| format!("{brand}（{} 核）", cpus.len()))
            .unwrap_or_else(|| format!("CPU 核心（{} 核）", cpus.len())),
        class: "cpu".to_owned(),
        subtitle: if expanded {
            "已展开 · 双击折叠".to_owned()
        } else {
            "双击展开 · 聚合详情".to_owned()
        },
        icon: "🧠".to_owned(),
        json: serde_json::to_string_pretty(cpus).unwrap_or_default(),
    }
}
