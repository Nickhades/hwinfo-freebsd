//! 传感器表的 CPU 聚合分组与共享小工具。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::{SensorKind, SensorReading};

pub(super) struct Entry {
    pub(super) display: String,
    pub(super) names: Vec<String>,
    pub(super) kind: SensorKind,
}

pub(super) fn entries(sensors: &[SensorReading]) -> Vec<Entry> {
    let cpu_names: Vec<String> = sensors
        .iter()
        .filter(|sensor| is_cpu_core(sensor))
        .map(|sensor| sensor.name.clone())
        .collect();
    let mut entries = Vec::new();
    if cpu_names.len() > 1 {
        entries.push(Entry {
            display: format!("{} ({})", tr("CPU 核心组", "CPU cores"), cpu_names.len()),
            names: cpu_names,
            kind: SensorKind::Temperature,
        });
    }
    for sensor in sensors {
        if sensor.kind == SensorKind::Frequency || is_cpu_core(sensor) {
            continue;
        }
        entries.push(Entry {
            display: sensor.label.clone().unwrap_or_else(|| short_name(sensor)),
            names: vec![sensor.name.clone()],
            kind: sensor.kind,
        });
    }
    entries
}

pub(super) fn values_for(sensors: &[SensorReading], names: &[String]) -> Vec<f64> {
    names
        .iter()
        .filter_map(|name| {
            sensors
                .iter()
                .find(|sensor| sensor.name == *name)
                .map(|sensor| sensor.value)
        })
        .collect()
}

pub(super) fn average(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len().max(1) as f64
}

pub(super) fn is_cpu_core(sensor: &SensorReading) -> bool {
    sensor.kind == SensorKind::Temperature
        && sensor.name.starts_with("dev.cpu.")
        && sensor.name.ends_with(".temperature")
}

pub(super) fn short_name(sensor: &SensorReading) -> String {
    if let Some(rest) = sensor.name.strip_prefix("dev.amdtemp.") {
        if let Some(core) = rest.split('.').find_map(|part| part.strip_prefix("core")) {
            return format!("AMD Core{core}");
        }
    }
    if let Some(zone) = sensor
        .name
        .strip_prefix("hw.acpi.thermal.")
        .and_then(|rest| rest.split('.').next())
    {
        return format!("ACPI {zone}");
    }
    sensor
        .name
        .rsplit('.')
        .next()
        .unwrap_or(&sensor.name)
        .to_owned()
}

pub(super) fn value_label(text: String, current: bool) -> gtk::Label {
    let label = gtk::Label::new(Some(&text));
    label.set_xalign(1.0);
    label.set_width_chars(9);
    if current {
        label.add_css_class("sensor-value");
    } else {
        label.add_css_class("subtitle");
    }
    label
}
