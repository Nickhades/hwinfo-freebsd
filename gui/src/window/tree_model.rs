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

pub struct TreeRow {
    pub row: RowData,
    pub children: Vec<TreeRow>,
}

pub fn build(model: &HardwareModel, show_all: bool, filter: DeviceFilter) -> Vec<TreeRow> {
    let mut roots = Vec::new();

    // CPU 聚合根（原始 16 个 cpuN 作为子行，展开后才显示）。
    let cpus: Vec<(usize, &core_rs::model::DeviceInfo)> = model
        .devices
        .iter()
        .enumerate()
        .filter(|(_, device)| device.class == DeviceClass::Cpu)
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
        roots.extend(device_tree(model, show_all, filter));
    }

    if filter == DeviceFilter::All && !model.usb_devices.is_empty() {
        let group = group_row(
            RowKind::UsbGroup,
            "usb-group",
            "USB 设备（libusb）".to_owned(),
            "usb",
            format!("{} 个设备 · 展开查看描述符", model.usb_devices.len()),
            "🔌",
        );
        roots.push(TreeRow {
            row: group,
            children: model
                .usb_devices
                .iter()
                .enumerate()
                .map(|(index, usb)| TreeRow {
                    row: usb_row(index, usb),
                    children: Vec::new(),
                })
                .collect(),
        });
    }

    if filter != DeviceFilter::Network && !model.storage.is_empty() {
        let group = group_row(
            RowKind::StorageGroup,
            "storage-group",
            "存储磁盘".to_owned(),
            "storage",
            format!("{} 块磁盘 · 展开查看分区", model.storage.len()),
            "💾",
        );
        roots.push(TreeRow {
            row: group,
            children: model
                .storage
                .iter()
                .enumerate()
                .map(|(index, disk)| TreeRow {
                    row: storage_row(index, disk),
                    children: Vec::new(),
                })
                .collect(),
        });
    }

    roots
}

fn device_tree(model: &HardwareModel, show_all: bool, filter: DeviceFilter) -> Vec<TreeRow> {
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
                visited,
            ));
        }
    }

    if !show_all && !meaningful(device) {
        return child_rows; // 隐藏节点，但把可见子设备提升
    }
    if !show_all && device.class == DeviceClass::Cpu {
        return child_rows;
    }
    let matches = match filter {
        DeviceFilter::All => true,
        DeviceFilter::Storage => false,
        DeviceFilter::Network => is_network(device),
    };
    if !matches && child_rows.is_empty() {
        return Vec::new();
    }
    let mut row = device_row(index, device);
    if let Some(gpu) = &model.gpu {
        let is_gpu_device = gpu.device_name.as_deref() == device.name.as_deref();
        if is_gpu_device {
            let temp = gpu
                .temp_c
                .map(|value| format!("{value:.0}°C"))
                .unwrap_or_else(|| "-".to_owned());
            let load = gpu
                .load_pct
                .map(|value| format!("{value}%"))
                .unwrap_or_else(|| "-".to_owned());
            row.subtitle = format!("[{temp} | {load}] · {}", row.subtitle);
        }
    }
    if !child_rows.is_empty() {
        row.subtitle = format!("{} · {} 个子设备", row.subtitle, child_rows.len());
    }
    vec![TreeRow {
        row,
        children: child_rows,
    }]
}

/// 默认只显示对普通用户有意义的节点；内部 acpi/hwp 节点降噪。
fn meaningful(device: &core_rs::model::DeviceInfo) -> bool {
    let name = device.name.as_deref().unwrap_or("").to_ascii_lowercase();
    if name.is_empty() || name.contains("未命名") || name == "(unnamed)" {
        return false;
    }
    if name.starts_with("acpi")
        || name.starts_with("hwpsate")
        || name.starts_with("nexus")
        || name.starts_with("ram")
        || name.starts_with("isab")
        || name.starts_with("pci_link")
        || name.starts_with("atdma")
        || name.starts_with("atkbdc")
        || name.starts_with("ig4iic")
    {
        return false;
    }
    // ACPI 的 pci0/pci1 是中间总线节点；隐藏后 hostb0/pcib1 会提升为可见层级。
    if name.starts_with("pci") && name[3..].chars().all(|c| c.is_ascii_digit()) && name.len() > 3 {
        return false;
    }
    if device.class != DeviceClass::Unknown {
        return true;
    }
    // unknown 只保留明确的总线/桥/控制器名称；不做驱动白名单。
    const BUS_PREFIX: [&str; 6] = ["hostb", "pcib", "xhci", "ehci", "uhub", "usb"];
    BUS_PREFIX.iter().any(|prefix| name.starts_with(prefix))
}

/// 详情面包屑：只显示默认视图里可见的祖先，跳过 acpi0/pci0 等内部节点。
pub fn breadcrumb(model: &HardwareModel, index: usize) -> Vec<String> {
    let mut names = Vec::new();
    let mut current = Some(index);
    let mut seen = HashSet::new();
    while let Some(idx) = current {
        if !seen.insert(idx) {
            break;
        }
        let Some(device) = model.devices.get(idx) else {
            break;
        };
        if meaningful(device) || idx == index {
            if let Some(name) = device.name.clone().filter(|name| !name.is_empty()) {
                names.push(name);
            }
        }
        current = device.parent.map(|parent| parent as usize);
    }
    names.reverse();
    names
}
