//! 扁平 `DeviceInfo` → 真实总线树（v3.1）。
//!
//! 使用 C 侧遍历写入的 `DeviceInfo.parent`/`tree_depth`；被默认过滤掉的内核
//! 节点不会截断链路：它们的可见子设备会提升到最近的可见祖先。CPU 节点聚合
//! 成一个根节点，USB/libusb 与存储提供两个合成根节点。

use std::collections::{HashMap, HashSet};

use core_rs::model::{DeviceClass, HardwareModel};

use super::device_rows::{
    device_row, group_row, is_network, storage_row, usb_row, DeviceFilter, RowData, RowKind,
};
pub use super::tree_query::breadcrumb;
use super::tree_query::{device_matches, disk_matches, meaningful};

pub struct TreeRow {
    pub row: RowData,
    pub children: Vec<TreeRow>,
}

pub fn build(
    model: &HardwareModel,
    show_all: bool,
    filter: DeviceFilter,
    search: &str,
) -> Vec<TreeRow> {
    let query = search.trim().to_lowercase();
    let mut roots = Vec::new();

    // CPU 聚合根（原始 16 个 cpuN 作为子行，展开后才显示）。
    let cpus: Vec<(usize, &core_rs::model::DeviceInfo)> = model
        .devices
        .iter()
        .enumerate()
        .filter(|(_, device)| device.class == DeviceClass::Cpu)
        .filter(|(_, device)| query.is_empty() || device_matches(device, &query))
        .collect();
    if filter == DeviceFilter::All && !cpus.is_empty() {
        let refs: Vec<&core_rs::model::DeviceInfo> = cpus.iter().map(|(_, d)| *d).collect();
        roots.push(TreeRow {
            row: super::cpu_group::group_row(&refs, model.cpu.as_ref().map(|c| c.brand.as_str())),
            children: cpus
                .iter()
                .map(|(index, device)| TreeRow {
                    row: device_row(*index, device),
                    children: Vec::new(),
                })
                .collect(),
        });
    }

    if filter != DeviceFilter::Storage {
        roots.extend(device_tree(model, show_all, filter, &query));
    }

    let usb_matches: Vec<(usize, &core_rs::model::UsbDevice)> = model
        .usb_devices
        .iter()
        .enumerate()
        .filter(|(_, usb)| {
            query.is_empty()
                || usb.display_name().to_lowercase().contains(&query)
                || usb.vendor_product().contains(&query)
                || usb
                    .manufacturer
                    .as_deref()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(&query)
                || usb
                    .product
                    .as_deref()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(&query)
                || usb
                    .serial
                    .as_deref()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(&query)
        })
        .collect();
    if filter == DeviceFilter::All && !usb_matches.is_empty() {
        let group = group_row(
            RowKind::UsbGroup,
            "usb-group",
            "USB 设备（libusb）".to_owned(),
            "usb",
            format!("{} 个设备 · 展开查看描述符", usb_matches.len()),
            "usb",
        );
        roots.push(TreeRow {
            row: group,
            children: usb_matches
                .iter()
                .map(|(index, usb)| TreeRow {
                    row: usb_row(*index, usb),
                    children: Vec::new(),
                })
                .collect(),
        });
    }

    let storage_matches: Vec<(usize, &core_rs::model::StorageDevice)> = model
        .storage
        .iter()
        .enumerate()
        .filter(|(_, disk)| query.is_empty() || disk_matches(disk, &query))
        .collect();
    if filter != DeviceFilter::Network && !storage_matches.is_empty() {
        let group = group_row(
            RowKind::StorageGroup,
            "storage-group",
            "存储磁盘".to_owned(),
            "storage",
            format!("{} 块磁盘 · 展开查看分区", storage_matches.len()),
            "storage",
        );
        roots.push(TreeRow {
            row: group,
            children: storage_matches
                .iter()
                .map(|(index, disk)| TreeRow {
                    row: storage_row(*index, disk),
                    children: Vec::new(),
                })
                .collect(),
        });
    }

    roots
}

fn device_tree(
    model: &HardwareModel,
    show_all: bool,
    filter: DeviceFilter,
    query: &str,
) -> Vec<TreeRow> {
    let mut children_of: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut roots = Vec::new();
    for (index, device) in model.devices.iter().enumerate() {
        match device
            .parent
            .and_then(|parent| (parent as usize).checked_sub(0))
        {
            Some(parent)
                if parent < model.devices.len()
                    && parent != index
                    && model.devices[parent].class != DeviceClass::Cpu =>
            {
                children_of.entry(parent).or_default().push(index);
            }
            _ => roots.push(index),
        }
    }
    let mut visited = HashSet::new();
    let mut rows = Vec::new();
    for index in roots {
        rows.extend(build_visible(
            index,
            model,
            &children_of,
            show_all,
            filter,
            query,
            &mut visited,
        ));
    }
    rows
}

fn build_visible(
    index: usize,
    model: &HardwareModel,
    children_of: &HashMap<usize, Vec<usize>>,
    show_all: bool,
    filter: DeviceFilter,
    query: &str,
    visited: &mut HashSet<usize>,
) -> Vec<TreeRow> {
    if !visited.insert(index) {
        return Vec::new();
    }
    let Some(device) = model.devices.get(index) else {
        return Vec::new();
    };
    let mut child_rows = Vec::new();
    if let Some(children) = children_of.get(&index) {
        for child in children {
            child_rows.extend(build_visible(
                *child,
                model,
                children_of,
                show_all,
                filter,
                query,
                visited,
            ));
        }
    }

    let query_match = query.is_empty() || device_matches(device, query);
    if !show_all && !meaningful(device) && query.is_empty() {
        return child_rows; // 隐藏节点，但把可见子设备提升
    }
    if !show_all && device.class == DeviceClass::Cpu {
        return child_rows;
    }
    let matches = match filter {
        DeviceFilter::All => true,
        DeviceFilter::Storage => false,
        DeviceFilter::Network => is_network(device),
    } && query_match;
    if !matches && child_rows.is_empty() {
        return Vec::new();
    }
    let mut row = device_row(index, device);
    for gpu in [model.gpu.as_ref(), model.nvidia.as_ref()]
        .into_iter()
        .flatten()
    {
        if gpu.device_name.as_deref() != device.name.as_deref() {
            continue;
        }
        let badge = if let (Some(temp), Some(load)) = (gpu.temp_c, gpu.load_pct) {
            format!("[{temp:.0}°C | {load}%]")
        } else {
            "[传感器不可用]".to_owned()
        };
        row.subtitle = format!("{badge} · {}", row.subtitle);
    }
    if !child_rows.is_empty() {
        row.subtitle = format!("{} · {} 个子设备", row.subtitle, child_rows.len());
    }
    vec![TreeRow {
        row,
        children: child_rows,
    }]
}
