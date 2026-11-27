//! 底部全局状态栏：采集摘要 + CPU/GPU/内存/电池/REC 实时心跳。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::{BatteryInfo, GpuInfo, HardwareModel, SensorKind, SensorReading};

pub struct StatusBar {
    pub root: gtk::Box,
    pub summary: gtk::Label,
    cpu: gtk::Label,
    gpu: gtk::Label,
    memory: gtk::Label,
    battery: gtk::Label,
    pub record: gtk::Label,
}

pub fn build() -> StatusBar {
    let root = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    root.add_css_class("status-row");
    let summary = gtk::Label::new(Some(tr("正在采集设备树…", "Collecting device tree…")));
    summary.set_xalign(0.0);
    summary.set_hexpand(true);
    summary.set_ellipsize(gtk::pango::EllipsizeMode::End);
    summary.add_css_class("status-bar");
    let gesture = gtk::GestureClick::new();
    let summary_for_hint = summary.clone();
    gesture.connect_released(move |_, _, _, _| super::root_hint::show(&summary_for_hint));
    summary.add_controller(gesture);
    root.append(&summary);

    let separator = gtk::Separator::new(gtk::Orientation::Vertical);
    separator.set_margin_top(2);
    separator.set_margin_bottom(2);
    root.append(&separator);

    let cpu = live_label("CPU —");
    let gpu = live_label("GPU —");
    let memory = live_label(tr("内存 —", "Memory —"));
    let battery = live_label(tr("电池 —", "Battery —"));
    let record = live_label("● REC");
    record.add_css_class("record-label");
    record.set_visible(false);
    for label in [&cpu, &gpu, &memory, &battery, &record] {
        root.append(label);
    }

    StatusBar {
        root,
        summary,
        cpu,
        gpu,
        memory,
        battery,
        record,
    }
}

fn live_label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.add_css_class("status-live");
    label
}

/// 1s 心跳更新；CPU/GPU 温度超标时原地变色，不重建控件。
pub fn update_live(
    bar: &StatusBar,
    sensors: &[SensorReading],
    gpu: Option<&GpuInfo>,
    battery: Option<&BatteryInfo>,
    installed_memory: u64,
    recording: Option<&str>,
) {
    let cpu_temps: Vec<f64> = sensors
        .iter()
        .filter(|sensor| {
            sensor.kind == SensorKind::Temperature && sensor.name.starts_with("dev.cpu.")
        })
        .map(|sensor| sensor.value)
        .collect();
    if cpu_temps.is_empty() {
        bar.cpu.set_text("CPU —");
        clear_temp_class(&bar.cpu);
    } else {
        let avg = cpu_temps.iter().sum::<f64>() / cpu_temps.len() as f64;
        bar.cpu.set_text(&format!("CPU {avg:.1}°C"));
        set_temp_class(&bar.cpu, avg);
    }

    match gpu.and_then(|gpu| gpu.temp_c) {
        Some(temp) => {
            bar.gpu.set_text(&format!("GPU {temp:.1}°C"));
            set_temp_class(&bar.gpu, f64::from(temp));
        }
        None => {
            bar.gpu.set_text("GPU —");
            clear_temp_class(&bar.gpu);
        }
    }

    bar.memory.set_text(&if installed_memory == 0 {
        tr("内存 —", "Memory —").to_owned()
    } else {
        format!(
            "{} {}",
            tr("内存", "Memory"),
            super::super::widgets::detail_common::format_bytes(installed_memory)
        )
    });

    match battery.and_then(|battery| battery.capacity_percent) {
        Some(percent) => bar.battery.set_text(&format!(
            "{} {percent:.0}%{}",
            tr("电池", "Battery"),
            if battery.is_some_and(|battery| battery.charging) {
                " ⚡"
            } else {
                ""
            }
        )),
        None => bar.battery.set_text(tr("电池 —", "Battery —")),
    }

    match recording {
        Some(text) => {
            bar.record.set_text(&format!("● {text}"));
            bar.record.set_visible(true);
        }
        None => bar.record.set_visible(false),
    }
}

fn set_temp_class(label: &gtk::Label, value: f64) {
    clear_temp_class(label);
    label.add_css_class(if value < 60.0 {
        "good"
    } else if value < 80.0 {
        "warn"
    } else {
        "bad"
    });
}

fn clear_temp_class(label: &gtk::Label) {
    for class in ["good", "warn", "bad"] {
        label.remove_css_class(class);
    }
}

pub fn summary_text(model: &HardwareModel) -> String {
    let smbios_full = model
        .smbios
        .as_ref()
        .is_some_and(|smbios| smbios.full_parsed);
    let usb_ready = !model.usb_devices.is_empty();
    let mode = if smbios_full && usb_ready {
        tr("全量模式", "Full mode").to_owned()
    } else {
        let mut missing = 0usize;
        if !smbios_full {
            missing += 1;
        }
        if !usb_ready {
            missing += 1;
        }
        missing += model
            .devices
            .iter()
            .filter(|device| device.depth_note.is_some())
            .count()
            .min(3);
        format!("{} ({missing})", tr("受限模式", "Limited mode"))
    };
    let smbios = model
        .smbios
        .as_ref()
        .map(|smbios| {
            format!(
                "{} {}",
                smbios.system.manufacturer.as_deref().unwrap_or("-"),
                smbios.system.product.as_deref().unwrap_or("-")
            )
        })
        .unwrap_or_else(|| tr("SMBIOS 不可用", "SMBIOS unavailable").to_owned());
    format!(
        "{mode} · {} {} · {} {} · {} {} · {} USB · {smbios}",
        model.len(),
        tr("设备", "devices"),
        model.sensors.len(),
        tr("传感器", "sensors"),
        model.networks.len(),
        tr("网络接口", "interfaces"),
        model.usb_devices.len()
    )
}
