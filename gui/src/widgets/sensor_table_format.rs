//! 传感器表的格式化 / 状态色 / 进度归一化。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{SensorKind, SensorReading};

pub(super) fn short_name(sensor: &SensorReading) -> String {
    if let Some(core) = sensor
        .name
        .strip_prefix("dev.cpu.")
        .and_then(|rest| rest.strip_suffix(".temperature"))
    {
        return format!("CPU Core{core}");
    }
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
    sensor.label.clone().unwrap_or_else(|| sensor.name.clone())
}

pub(super) fn format_value(sensor: &SensorReading) -> String {
    format_value_kind(sensor.kind, sensor.value)
}

pub(super) fn format_value_kind(kind: SensorKind, value: f64) -> String {
    match kind {
        SensorKind::Temperature => format!("{value:.1} °C"),
        SensorKind::Fan => format!("{value:.0} RPM"),
        SensorKind::Voltage => format!("{value:.3} V"),
        SensorKind::Frequency => format!("{value:.0} MHz"),
        SensorKind::Other => format!("{value:.2}"),
    }
}

pub(super) fn fraction(sensor: &SensorReading) -> f64 {
    match sensor.kind {
        SensorKind::Temperature => (sensor.value / 100.0).clamp(0.0, 1.0),
        SensorKind::Frequency => (sensor.value / 5000.0).clamp(0.0, 1.0),
        SensorKind::Fan => (sensor.value / 5000.0).clamp(0.0, 1.0),
        SensorKind::Voltage => (sensor.value / 1.5).clamp(0.0, 1.0),
        SensorKind::Other => 0.5,
    }
}

pub(super) fn apply_status(label: &gtk::Label, sensor: &SensorReading) {
    for class in ["good", "warn", "bad"] {
        label.remove_css_class(class);
    }
    if sensor.kind != SensorKind::Temperature {
        return;
    }
    if sensor.value >= 80.0 {
        label.add_css_class("bad");
    } else if sensor.value >= 60.0 {
        label.add_css_class("warn");
    } else {
        label.add_css_class("good");
    }
}

pub(super) fn apply_bar_status(bar: &gtk::ProgressBar, sensor: &SensorReading) {
    for class in ["bar-good", "bar-warn", "bar-bad"] {
        bar.remove_css_class(class);
    }
    if sensor.kind != SensorKind::Temperature {
        bar.add_css_class("bar-good");
    } else if sensor.value >= 80.0 {
        bar.add_css_class("bar-bad");
    } else if sensor.value >= 60.0 {
        bar.add_css_class("bar-warn");
    } else {
        bar.add_css_class("bar-good");
    }
}
