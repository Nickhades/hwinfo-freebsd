//! TUI 设备树展开：默认过滤内部节点，`a` 可显示全部。

use std::collections::HashMap;

use core_rs::model::{DeviceClass, HardwareModel};

#[derive(Debug, Clone)]
pub struct DeviceRow {
    pub index: usize,
    pub depth: usize,
    pub name: String,
    pub class: &'static str,
}

pub fn flatten(model: &HardwareModel, show_all: bool) -> Vec<DeviceRow> {
    let mut children: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut roots = Vec::new();
    for (index, device) in model.devices.iter().enumerate() {
        match device.parent.map(|parent| parent as usize) {
            Some(parent) if parent < model.devices.len() => {
                children.entry(parent).or_default().push(index)
            }
            _ => roots.push(index),
        }
    }
    let mut rows = Vec::with_capacity(model.devices.len());
    for root in roots {
        push_node(model, root, 0, &children, &mut rows, show_all);
    }
    rows
}

fn visible(device: &core_rs::model::DeviceInfo, show_all: bool) -> bool {
    if show_all {
        return true;
    }
    if matches!(
        device.class,
        DeviceClass::Cpu | DeviceClass::Pci | DeviceClass::Usb | DeviceClass::Storage
    ) {
        return true;
    }
    let name = device.name.as_deref().unwrap_or("").to_ascii_lowercase();
    name.starts_with("pcib") || name.starts_with("hostb")
}

fn push_node(
    model: &HardwareModel,
    index: usize,
    depth: usize,
    children: &HashMap<usize, Vec<usize>>,
    rows: &mut Vec<DeviceRow>,
    show_all: bool,
) {
    let Some(device) = model.devices.get(index) else {
        return;
    };
    let is_visible = visible(device, show_all);
    if is_visible {
        rows.push(DeviceRow {
            index,
            depth,
            name: device
                .name
                .clone()
                .unwrap_or_else(|| "(unnamed)".to_owned()),
            class: device.class.as_str(),
        });
    }
    if let Some(kids) = children.get(&index) {
        for child in kids {
            push_node(
                model,
                *child,
                if is_visible { depth + 1 } else { depth },
                children,
                rows,
                show_all,
            );
        }
    }
}
