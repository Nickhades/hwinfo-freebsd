//! 树查询辅助：搜索匹配、bakecrumb、默认可见性判定。

use std::collections::HashSet;

use core_rs::model::{DeviceClass, HardwareModel};

/// 默认只显示对普通用户有意义的节点；内部 acpi/hwp 节点降噪。
pub(crate) fn meaningful(device: &core_rs::model::DeviceInfo) -> bool {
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

pub(crate) fn device_matches(device: &core_rs::model::DeviceInfo, query: &str) -> bool {
    [
        device.name.as_deref(),
        device.desc.as_deref(),
        device.driver.as_deref(),
        device.pnpinfo.as_deref(),
        device.location.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|value| value.to_lowercase().contains(query))
}

pub(crate) fn disk_matches(disk: &core_rs::model::StorageDevice, query: &str) -> bool {
    if disk.name.to_lowercase().contains(query) {
        return true;
    }
    if let Some(interface) = &disk.interface {
        if [
            interface.physical.as_deref(),
            interface.transport.as_deref(),
            interface.protocol.as_deref(),
        ]
        .into_iter()
        .flatten()
        .any(|value| value.to_lowercase().contains(query))
        {
            return true;
        }
    }
    disk.driver
        .as_deref()
        .is_some_and(|value| value.to_lowercase().contains(query))
}
