//! CLI `--stats` 机器可读统计（保持稳定 key=value）。

use core_rs::model::{DeviceClass, HardwareModel, SensorKind};

/// 打印分类统计（设备 / 传感器 / 网络）。
pub fn print_stats(model: &HardwareModel) {
    println!("schema_version={}", model.schema_version);
    match &model.smbios {
        Some(smbios) => {
            println!("smbios.full={}", smbios.full_parsed);
            println!("smbios.memory={}", smbios.memory.len());
            println!(
                "smbios.installed={}",
                smbios.memory.iter().filter(|m| m.installed).count()
            );
            if let Some(note) = &smbios.note {
                println!("smbios.note={note}");
            }
        }
        None => println!("smbios=none"),
    }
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
    println!("sensors={}", model.sensors.len());
    for kind in [
        SensorKind::Temperature,
        SensorKind::Fan,
        SensorKind::Voltage,
        SensorKind::Frequency,
        SensorKind::Other,
    ] {
        println!("  {:<12}= {}", kind.as_str(), model.count_sensors(kind));
    }
    println!("networks={}", model.networks.len());
    let addresses: usize = model.networks.iter().map(|net| net.addresses.len()).sum();
    println!("addresses={addresses}");
    println!("usb_devices={}", model.usb_devices.len());
    println!("storage_devices={}", model.storage.len());
    println!(
        "deep.pci={}",
        model.devices.iter().filter(|d| d.pci.is_some()).count()
    );
    println!(
        "deep.nvme={}",
        model.devices.iter().filter(|d| d.nvme.is_some()).count()
    );
    println!(
        "deep.notes={}",
        model
            .devices
            .iter()
            .filter(|d| d.depth_note.is_some())
            .count()
    );
}
