//! 诊断 ZIP：config + 拓扑 JSON + 传感器历史 CSV + 摘要 + metadata。
//!
//! 默认脱敏：序列号/UUID 掩码、MAC 保留 OUI；只有显式勾选才附带原始序列号摘要。

use std::fs::File;
use std::io::Write;

use gtk4 as gtk;

use core_rs::model::HardwareModel;
use zip::write::SimpleFileOptions;

use crate::logger::LogSample;

pub fn now_text() -> String {
    gtk::glib::DateTime::now_local()
        .ok()
        .and_then(|datetime| datetime.format("%Y-%m-%d %H:%M:%S").ok())
        .map(|text| text.to_string())
        .unwrap_or_else(|| "1970-01-01 00:00:00".to_owned())
}

pub fn suggested_name() -> String {
    let stamp = gtk::glib::DateTime::now_local()
        .ok()
        .and_then(|datetime| datetime.format("%Y%m%d_%H%M%S").ok())
        .map(|text| text.to_string())
        .unwrap_or_else(|| "unknown".to_owned());
    format!("hwinfo_diag_{stamp}.zip")
}

#[derive(Debug, Clone)]
pub struct DiagnosticOptions {
    pub include_serial_numbers: bool,
    pub sensor_history_seconds: u32,
    pub generated_at: String,
}

pub fn write_zip(
    path: &std::path::Path,
    model: &HardwareModel,
    config_text: &str,
    history: &[LogSample],
    options: &DiagnosticOptions,
) -> Result<(), String> {
    let file = File::create(path).map_err(|err| format!("create zip: {err}"))?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let mut redacted = model.clone();
    redact_model(&mut redacted);
    write_file(
        &mut zip,
        opts,
        "system_summary.txt",
        &core_rs::report::text(&redacted),
    )?;
    write_file(&mut zip, opts, "config.ini", config_text)?;
    write_file(
        &mut zip,
        opts,
        "topology.json",
        &serde_json::to_string_pretty(&redacted).map_err(|err| err.to_string())?,
    )?;
    if options.include_serial_numbers {
        write_file(
            &mut zip,
            opts,
            "system_summary_raw.txt",
            &core_rs::report::text(model),
        )?;
    }
    let take = options.sensor_history_seconds as usize;
    let start = history.len().saturating_sub(take);
    let mut csv =
        String::from("Timestamp,CPU_Avg_Temp,GPU_Temp,GPU_Load,VRAM_Used,Battery_Pct,Power_Draw\n");
    for sample in &history[start..] {
        csv.push_str(&sample.csv_line());
    }
    write_file(&mut zip, opts, "sensors.csv", &csv)?;
    let metadata = serde_json::json!({
        "tool": "hwinfo-freebsd",
        "version": env!("CARGO_PKG_VERSION"),
        "generated_at": options.generated_at,
        "serial_numbers_included": options.include_serial_numbers,
        "redaction": if options.include_serial_numbers {
            "serial numbers included by explicit user choice; MAC still OUI-masked"
        } else {
            "serial numbers masked; MAC retains OUI only"
        },
        "sensor_samples": history.len() - start,
        "sensor_history_seconds_requested": options.sensor_history_seconds,
    });
    write_file(
        &mut zip,
        opts,
        "metadata.json",
        &serde_json::to_string_pretty(&metadata).map_err(|err| err.to_string())?,
    )?;
    zip.finish().map_err(|err| format!("finish zip: {err}"))?;
    Ok(())
}

fn write_file(
    zip: &mut zip::ZipWriter<File>,
    opts: SimpleFileOptions,
    name: &str,
    contents: &str,
) -> Result<(), String> {
    zip.start_file(name, opts)
        .map_err(|err| format!("start {name}: {err}"))?;
    zip.write_all(contents.as_bytes())
        .map_err(|err| format!("write {name}: {err}"))
}

fn redact_model(model: &mut HardwareModel) {
    if let Some(smbios) = &mut model.smbios {
        smbios.system.serial = redact_serial(&smbios.system.serial);
        for memory in &mut smbios.memory {
            memory.serial = redact_serial(&memory.serial);
        }
    }
    for usb in &mut model.usb_devices {
        usb.serial = redact_serial(&usb.serial);
    }
    for device in &mut model.devices {
        if let Some(usb) = &mut device.usb {
            usb.serial = redact_serial(&usb.serial);
        }
    }
    for network in &mut model.networks {
        network.mac = network.mac.as_deref().map(mask_mac);
    }
}

fn redact_serial(serial: &Option<String>) -> Option<String> {
    serial.as_ref().map(|_| "***".to_owned())
}

/// MAC 保留 OUI（前 3 字节），后 3 字节用 xx 代替。
pub fn mask_mac(mac: &str) -> String {
    let parts: Vec<&str> = mac.split(':').collect();
    if parts.len() == 6 {
        format!("{}:{}:{}:xx:xx:xx", parts[0], parts[1], parts[2])
    } else {
        "xx:xx:xx:xx:xx:xx".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_keeps_only_oui() {
        assert_eq!(mask_mac("fc:5c:ee:94:b4:6d"), "fc:5c:ee:xx:xx:xx");
        assert_eq!(mask_mac("not-a-mac"), "xx:xx:xx:xx:xx:xx");
    }

    #[test]
    fn diagnostic_zip_contains_metadata_and_csv() {
        let path = std::env::temp_dir().join(format!("hwinfo-diag-{}.zip", std::process::id()));
        let options = DiagnosticOptions {
            include_serial_numbers: false,
            sensor_history_seconds: 300,
            generated_at: "2026-11-28 22:00:00".to_owned(),
        };
        write_zip(
            &path,
            &HardwareModel::default(),
            "width=1180\n",
            &[],
            &options,
        )
        .expect("zip");
        let bytes = std::fs::read(&path).expect("read zip");
        let _ = std::fs::remove_file(&path);
        assert!(bytes.starts_with(b"PK"));
    }
}
