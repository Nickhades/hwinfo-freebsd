//! 导出报告（v2.2）：JSON（完整模型）或 HWiNFO 风格文本，FileChooserNative 选择路径。

use std::fs;

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{DeviceClass, HardwareModel, SensorKind};

/// 弹出保存对话框；`parent` 用于模态归属。
pub fn choose(parent: &gtk::ApplicationWindow, model: &HardwareModel) {
    let dialog = gtk::FileDialog::builder()
        .title("导出硬件报告")
        .initial_name("hwinfo-report.json")
        .modal(true)
        .build();
    let filters = gtk::gio::ListStore::new::<gtk::FileFilter>();
    let json_filter = gtk::FileFilter::new();
    json_filter.set_name(Some("JSON 报告"));
    json_filter.add_suffix("json");
    filters.append(&json_filter);
    let text_filter = gtk::FileFilter::new();
    text_filter.set_name(Some("文本报告"));
    text_filter.add_suffix("txt");
    filters.append(&text_filter);
    dialog.set_filters(Some(&filters));

    let model = model.clone();
    dialog.save(Some(parent), gtk::gio::Cancellable::NONE, move |result| {
        let Ok(file) = result else {
            return;
        };
        let Some(path) = file.path() else {
            return;
        };
        let is_text = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"));
        let content = if is_text {
            text(&model)
        } else {
            serde_json::to_string_pretty(&model)
                .map(|json| format!("{json}\n"))
                .unwrap_or_else(|err| format!("序列化失败：{err}"))
        };
        if let Err(err) = fs::write(&path, content) {
            eprintln!("导出报告失败 {}: {err}", path.display());
        }
    });
}

/// 生成类似 HWiNFO 的可读文本报告（面向论坛求助）。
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
    use core_rs::model::HardwareModel;

    #[test]
    fn text_report_has_main_sections() {
        let report = text(&HardwareModel::default());
        assert!(report.contains("FreeBSD HWINFO report"));
        assert!(report.contains("[DEVICES]"));
        assert!(report.contains("[SENSORS]"));
        assert!(report.contains("[STORAGE]"));
    }
}
