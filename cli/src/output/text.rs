//! 文本输出（人类可读）。

use core_rs::model::{DeviceClass, HardwareModel, SensorKind};

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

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

/// 打印深度信息（PCI 配置空间 / NVMe SMART）；无深度信息的设备跳过。
fn print_deep(model: &HardwareModel) {
    for device in &model.devices {
        let name = device.name.as_deref().unwrap_or("-");
        if let Some(note) = &device.depth_note {
            println!("{name}: [depth] {note}");
        }
        if let Some(pci) = &device.pci {
            let bars = pci
                .bars
                .iter()
                .enumerate()
                .map(|(index, bar)| {
                    let kind = if bar.is_io {
                        "io"
                    } else if bar.is_mem64 {
                        "mem64"
                    } else {
                        "mem32"
                    };
                    let prefetch = if bar.prefetchable { ",pref" } else { "" };
                    format!("BAR{index}=0x{:x}({kind}{prefetch})", bar.base)
                })
                .collect::<Vec<_>>()
                .join(" ");
            let link = pci
                .link
                .map(|link| format!("{} x{}", link.generation(), link.width))
                .unwrap_or_else(|| "-".to_owned());
            println!(
                "{name}: PCI {vendor:04x}:{device:04x} rev 0x{revision:02x} class=0x{class:06x} ({cname}) bdf {domain}:{bus}:{slot}.{func} {bars} link={link}",
                vendor = pci.vendor_id,
                device = pci.device_id,
                revision = pci.revision,
                class = pci.class_code,
                cname = pci.class_name,
                domain = pci.domain,
                bus = pci.bus,
                slot = pci.slot,
                func = pci.func,
            );
        }
        if let Some(nvme) = &device.nvme {
            let smart = &nvme.smart;
            let critical = if smart.critical_warning.any() {
                format!("cw=0x{:02x}", smart.critical_warning.raw)
            } else {
                "cw=ok".to_owned()
            };
            println!(
                "{name}: NVMe {} fw={} ns={} cap={}B sector={} | {:.2}C used={}% spare={}/{} {critical} units_read={} units_written={} hours={} unsafe={} media_err={}",
                nvme.controller.model,
                nvme.controller.firmware,
                nvme.controller.namespace_count,
                nvme.controller.namespace_size,
                nvme.controller.sector_size,
                smart.temperature_celsius,
                smart.percentage_used,
                smart.available_spare,
                smart.available_spare_threshold,
                smart.data_units_read,
                smart.data_units_written,
                smart.power_on_hours,
                smart.unsafe_shutdowns,
                smart.media_errors,
            );
        }
    }
}

fn print_devices(model: &HardwareModel, filter: Option<DeviceClass>, limit: usize) {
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

fn print_sensors(model: &HardwareModel) {
    let header = format!(
        "{:<36} {:<12} {:>10} {:<5} LABEL",
        "NAME", "KIND", "VALUE", "UNIT"
    );
    println!("{header}");
    for sensor in &model.sensors {
        println!(
            "{:<36} {:<12} {:>10.2} {:<5} {}",
            sensor.name,
            sensor.kind.as_str(),
            sensor.value,
            sensor.unit.as_deref().unwrap_or("-"),
            sensor.label.as_deref().unwrap_or("-"),
        );
    }
    println!("({} sensors)", model.sensors.len());
}

fn print_storage(model: &HardwareModel) {
    if model.storage.is_empty() {
        println!("(no disks found in device tree)");
        return;
    }
    for disk in &model.storage {
        match &disk.smart {
            Some(smart) => {
                let mut fields = Vec::new();
                if let Some(temp) = smart.temperature_celsius {
                    fields.push(format!("{temp}°C"));
                }
                if let Some(hours) = smart.power_on_hours {
                    fields.push(format!("{hours}h"));
                }
                if let Some(realloc) = smart.reallocated_sectors {
                    fields.push(format!("realloc={realloc}"));
                }
                if let Some(pending) = smart.pending_sectors {
                    fields.push(format!("pending={pending}"));
                }
                if let Some(wear) = smart.wear_leveling {
                    fields.push(format!("wear={wear}"));
                }
                println!(
                    "{:<8} {:<6} SMART {}",
                    disk.name,
                    disk.driver.as_deref().unwrap_or("-"),
                    fields.join(" · ")
                );
            }
            None => println!(
                "{:<8} {:<6} SMART 不可用：{}",
                disk.name,
                disk.driver.as_deref().unwrap_or("-"),
                disk.smart_note.as_deref().unwrap_or("-")
            ),
        }
        if let Some(size) = disk.size_bytes {
            println!(
                "        容量 {}（{} 个分区）",
                format_bytes(size),
                disk.partitions.len()
            );
        }
        for partition in &disk.partitions {
            println!(
                "        └ {:<10} {:>9} {}{}",
                partition.name,
                format_bytes(partition.size_bytes),
                partition.class_name,
                partition
                    .label
                    .as_deref()
                    .map(|label| format!(" · {label}"))
                    .unwrap_or_default(),
            );
        }
    }
}

fn print_usb(model: &HardwareModel) {
    let header = format!(
        "{:<8} {:<7} {:<10} {:<8} {:<18} {}",
        "BUS", "ADDR", "VID:PID", "CLASS", "SPEED", "DEVICE"
    );
    println!("{header}");
    for device in &model.usb_devices {
        println!(
            "{:<8} {:<7} {:<10} {:<8} {:<18} {}",
            device.bus,
            device.address,
            device.vendor_product(),
            format!("{:02x}", device.class_code),
            device.speed_name(),
            device.display_name(),
        );
    }
    println!("({} USB devices)", model.usb_devices.len());
}

fn print_networks(model: &HardwareModel) {
    let header = format!(
        "{:<8} {:<18} {:>6} {:<4} {:<4} {:>11} {:>11} ADDRESSES",
        "NAME", "MAC", "MTU", "UP", "RUN", "RX", "TX"
    );
    println!("{header}");
    for interface in &model.networks {
        let addresses = interface
            .addresses
            .iter()
            .map(|address| format!("{}/{}", address.address, address.prefix_len))
            .collect::<Vec<_>>()
            .join(", ");
        println!(
            "{:<8} {:<18} {:>6} {:<4} {:<4} {:>11} {:>11} {}",
            interface.name,
            interface.mac.as_deref().unwrap_or("-"),
            interface.mtu,
            if interface.up { "up" } else { "down" },
            if interface.running { "yes" } else { "no" },
            format_bytes(interface.stats.rx_bytes),
            format_bytes(interface.stats.tx_bytes),
            if addresses.is_empty() {
                "-".to_owned()
            } else {
                addresses
            },
        );
    }
    println!("({} interfaces)", model.networks.len());
}

/// 打印 SMBIOS 面板（用户第一眼想看的“我这是什么机器”）。
fn print_smbios(model: &HardwareModel) {
    let Some(smbios) = &model.smbios else {
        println!("(no SMBIOS data)");
        return;
    };
    println!(
        "BIOS:   {} {} ({})",
        smbios.bios.vendor.as_deref().unwrap_or("-"),
        smbios.bios.version.as_deref().unwrap_or("-"),
        smbios.bios.date.as_deref().unwrap_or("-"),
    );
    println!(
        "SYSTEM: {} {} (SN {})",
        smbios.system.manufacturer.as_deref().unwrap_or("-"),
        smbios.system.product.as_deref().unwrap_or("-"),
        smbios.system.serial.as_deref().unwrap_or("-"),
    );
    println!(
        "BOARD:  {} {}",
        smbios.board.manufacturer.as_deref().unwrap_or("-"),
        smbios.board.product.as_deref().unwrap_or("-"),
    );
    println!(
        "TABLE:  SMBIOS {}.{} entry=v{} full={}{}",
        smbios.table_major,
        smbios.table_minor,
        smbios.entry_point_type,
        smbios.full_parsed,
        smbios
            .note
            .as_deref()
            .map(|note| format!(" ({note})"))
            .unwrap_or_default(),
    );
    if smbios.memory.is_empty() {
        println!("MEMORY: (需要 root 才能读取 Type 17 内存条信息)");
        return;
    }
    println!("MEMORY:");
    for memory in &smbios.memory {
        println!(
            "  {:<20} {:<12} {:>9} {:<7} {:>5} MT/s {}",
            memory.locator.as_deref().unwrap_or("-"),
            memory.manufacturer.as_deref().unwrap_or("-"),
            format_bytes(memory.size_bytes),
            memory.type_name(),
            memory.speed_mts,
            if memory.installed { "" } else { "[empty slot]" },
        );
    }
}

/// 打印全部区块：SMBIOS、设备、传感器、网络接口、深度信息。
pub fn print(model: &HardwareModel, filter: Option<DeviceClass>, limit: usize) {
    println!("== SMBIOS ==");
    print_smbios(model);
    println!();
    println!("== DEVICES ==");

    print_devices(model, filter, limit);
    println!();
    println!("== SENSORS ==");
    print_sensors(model);
    println!();
    println!("== NETWORKS ==");
    print_networks(model);
    println!();
    println!("== STORAGE ==");
    print_storage(model);
    println!();
    println!("== USB ==");
    print_usb(model);
    println!();
    println!("== DEEP (root) ==");
    print_deep(model);
}
