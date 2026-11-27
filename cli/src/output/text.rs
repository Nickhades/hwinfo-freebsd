//! 文本输出（人类可读）。

use core_rs::model::{DeviceClass, HardwareModel};

/// 打印分类统计。
pub fn print_stats(model: &HardwareModel) {
    println!("schema_version={}", model.schema_version);
    println!("devices={}", model.len());
    for class in [
        DeviceClass::Pci,
        DeviceClass::Usb,
        DeviceClass::Cpu,
        DeviceClass::Storage,
        DeviceClass::Unknown,
    ] {
        println!("{:>8}={}", class.as_str(), model.count(class));
    }
}

/// 打印设备表；`filter` 为 None 表示全部，`limit` 为 0 表示不限制。
pub fn print(model: &HardwareModel, filter: Option<DeviceClass>, limit: usize) {
    // 表头用 format! 生成，避免 print! 宏直接格式化字面量（clippy::print_literal）。
    let header = format!(
        "{:<5} {:<16} {:<7} {:<30} {:<10} DESC",
        "#", "NAME", "CLASS", "LOCATION", "PCI_CLASS"
    );
    println!("{header}");
    let mut shown = 0usize;
    for (index, device) in model.devices.iter().enumerate() {
        if let Some(filter) = filter {
            if device.class != filter {
                continue;
            }
        }
        if limit != 0 && shown >= limit {
            break;
        }
        shown += 1;
        let pci_class = device
            .pci_class_code
            .map(|code| format!("0x{code:06x}"))
            .unwrap_or_else(|| "-".to_owned());
        println!(
            "{:<5} {:<16} {:<7} {:<30} {:<10} {}",
            index,
            device.name.as_deref().unwrap_or("-"),
            device.class.as_str(),
            device.location.as_deref().unwrap_or("-"),
            pci_class,
            device.desc.as_deref().unwrap_or("-"),
        );
    }
    println!("({shown} shown / {} total)", model.len());
}
