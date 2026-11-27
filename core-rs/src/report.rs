//! 纯报告生成（v3.0）：JSON 之外的 HWiNFO 风格文本，CLI 与 GUI 共用。
//!
//! 这里没有任何文件系统/GTK 调用；路径选择和写入由调用方负责，便于单测
//! 和 `hwinfo --export report.txt` 在无 GUI 环境复用。

use crate::model::{DeviceClass, HardwareModel, SensorKind};

/// 生成可读文本报告。
pub fn text(model: &HardwareModel) -> String {
    let mut out = String::new();
    out.push_str("FreeBSD HWINFO report\n");
    out.push_str("=====================\n\n");

    if let Some(cpu) = &model.cpu {
        out.push_str("[CPU / CPUID]\n");
        out.push_str(&format!("Vendor: {}\n", cpu.vendor));
        out.push_str(&format!("Brand: {}\n", cpu.brand));
        out.push_str(&format!(
            "Family/Model/Stepping: 0x{:02x} / 0x{:02x} / {}\n",
            cpu.family, cpu.model, cpu.stepping
        ));
        match cpu.microcode {
            Some(revision) => out.push_str(&format!("Microcode: {revision:#x}\n")),
            None => out.push_str("Microcode: need root (/dev/cpuctl0)\n"),
        }
        if !cpu.features.is_empty() {
            out.push_str(&format!("Features: {}\n", cpu.features.join(", ")));
        }
        for cache in &cpu.caches {
            out.push_str(&format!(
                "Cache L{} {}: {} bytes, {} ways, line {}B, shared by {}\n",
                cache.level,
                cache.kind,
                cache.size_bytes,
                cache.ways,
                cache.line_size,
                cache.shared_by
            ));
        }
        out.push('\n');
    }

    if let Some(battery) = &model.battery {
        out.push_str("[BATTERY]\n");
        out.push_str(&format!(
            "health={}% capacity={}% status={}\n",
            battery
                .health_percent
                .map(|value| format!("{value:.1}"))
                .unwrap_or_else(|| "-".to_owned()),
            battery
                .capacity_percent
                .map(|value| format!("{value:.0}"))
                .unwrap_or_else(|| "-".to_owned()),
            if battery.charging {
                "charging"
            } else {
                "discharging"
            }
        ));
        out.push_str(&format!(
            "design={}mWh last_full={}mWh remaining={}mWh cycles={}\n",
            battery.design_mwh,
            battery.last_full_mwh,
            battery.remaining_mwh,
            battery
                .cycle_count
                .map(|value| value.to_string())
                .unwrap_or_else(|| "-".to_owned())
        ));
        out.push('\n');
    }

    for gpu in [model.gpu.as_ref(), model.nvidia.as_ref()]
        .into_iter()
        .flatten()
    {
        out.push_str("[GPU]\n");
        out.push_str(&format!("{} ({})\n", gpu.name, gpu.vendor));
        out.push_str(&format!(
            "temp={} load={} sclk={}mhz mclk={}mhz vram={}/{}MB\n",
            gpu.temp_c
                .map(|value| format!("{value:.1}C"))
                .unwrap_or_else(|| "-".to_owned()),
            gpu.load_pct
                .map(|value| format!("{value}%"))
                .unwrap_or_else(|| "-".to_owned()),
            gpu.sclk_mhz.unwrap_or(0),
            gpu.mclk_mhz.unwrap_or(0),
            gpu.vram_used_mb.unwrap_or(0),
            gpu.vram_total_mb.unwrap_or(0),
        ));
        if let Some(note) = &gpu.note {
            out.push_str(&format!("note: {note}\n"));
        }
        out.push('\n');
    }

    if let Some(smbios) = &model.smbios {
        out.push_str("[SMBIOS]\n");
        out.push_str(&format!(
            "BIOS: {} {}\nSystem: {} {}\nBoard: {} {}\n",
            smbios.bios.vendor.as_deref().unwrap_or("-"),
            smbios.bios.version.as_deref().unwrap_or("-"),
            smbios.system.manufacturer.as_deref().unwrap_or("-"),
            smbios.system.product.as_deref().unwrap_or("-"),
            smbios.board.manufacturer.as_deref().unwrap_or("-"),
            smbios.board.product.as_deref().unwrap_or("-")
        ));
        for memory in &smbios.memory {
            out.push_str(&format!(
                "Memory {}: {} bytes, {} MT/s, installed={}\n",
                memory.locator.as_deref().unwrap_or("-"),
                memory.size_bytes,
                memory.speed_mts,
                memory.installed
            ));
        }
        out.push('\n');
    }

    out.push_str(&format!(
        "[DEVICES] total={} pci={} usb={} cpu={}\n",
        model.len(),
        model.count(DeviceClass::Pci),
        model.count(DeviceClass::Usb),
        model.count(DeviceClass::Cpu),
    ));
    for device in &model.devices {
        out.push_str(&format!(
            "{} | {} | {} | depth={}\n",
            device.name.as_deref().unwrap_or("-"),
            device.class.as_str(),
            device
                .desc
                .as_deref()
                .or(device.driver.as_deref())
                .unwrap_or("-"),
            device.depth.as_str()
        ));
    }
    out.push('\n');

    out.push_str(&format!("[SENSORS] total={}\n", model.sensors.len()));
    for sensor in &model.sensors {
        let unit = match sensor.kind {
            SensorKind::Temperature => "C",
            SensorKind::Fan => "RPM",
            SensorKind::Voltage => "V",
            SensorKind::Frequency => "MHz",
            SensorKind::Other => sensor.unit.as_deref().unwrap_or(""),
        };
        out.push_str(&format!("{} = {:.3} {}\n", sensor.name, sensor.value, unit));
    }
    out.push('\n');

    out.push_str("[NETWORK]\n");
    for net in &model.networks {
        out.push_str(&format!(
            "{} mtu={} up={} running={}\n",
            net.name, net.mtu, net.up, net.running
        ));
        for address in &net.addresses {
            out.push_str(&format!(
                "  {} {}\n",
                address.family.as_str(),
                address.address
            ));
        }
    }
    out.push('\n');

    out.push_str("[STORAGE]\n");
    for disk in &model.storage {
        out.push_str(&format!(
            "{} size={} driver={} smart={}\n",
            disk.name,
            disk.size_bytes.unwrap_or(0),
            disk.driver.as_deref().unwrap_or("-"),
            disk.smart.is_some()
        ));
        if let Some(interface) = &disk.interface {
            out.push_str(&format!(
                "  interface: {} | {} | {}\n",
                interface.physical.as_deref().unwrap_or("-"),
                interface.transport.as_deref().unwrap_or("-"),
                interface.protocol.as_deref().unwrap_or("-")
            ));
            if let Some(note) = &interface.note {
                out.push_str(&format!("  protocol note: {note}\n"));
            }
            if let Some(source) = &interface.source {
                out.push_str(&format!("  protocol source: {source}\n"));
            }
        }
        for partition in &disk.partitions {
            out.push_str(&format!(
                "  {} {} {}\n",
                partition.name, partition.size_bytes, partition.class_name
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::text;
    use crate::model::HardwareModel;

    #[test]
    fn text_report_has_main_sections() {
        let report = text(&HardwareModel::default());
        assert!(report.contains("FreeBSD HWINFO report"));
        assert!(report.contains("[DEVICES]"));
        assert!(report.contains("[SENSORS]"));
        assert!(report.contains("[STORAGE]"));
    }
}
