//! 传感器表的格式化 / 状态色 / 进度归一化。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::SensorKind;

pub(super) fn format_value_kind(kind: SensorKind, value: f64) -> String {
    match kind {
        SensorKind::Temperature => format!("{value:.1} °C"),
        SensorKind::Fan => format!("{value:.0} RPM"),
        SensorKind::Voltage => format!("{value:.3} V"),
        SensorKind::Frequency => format!("{value:.0} MHz"),
        SensorKind::Other => format!("{value:.2}"),
    }
}

pub(super) fn fraction_value(kind: SensorKind, value: f64) -> f64 {
    match kind {
        SensorKind::Temperature => (value / 100.0).clamp(0.0, 1.0),
        SensorKind::Frequency => (value / 5000.0).clamp(0.0, 1.0),
        SensorKind::Fan => (value / 5000.0).clamp(0.0, 1.0),
        SensorKind::Voltage => (value / 1.5).clamp(0.0, 1.0),
        SensorKind::Other => 0.5,
    }
}

pub(super) fn apply_status_value(label: &gtk::Label, kind: SensorKind, value: f64) {
    for class in ["good", "warn", "bad"] {
        label.remove_css_class(class);
    }
    if kind != SensorKind::Temperature {
        return;
    }
    if value >= 80.0 {
        label.add_css_class("bad");
    } else if value >= 60.0 {
        label.add_css_class("warn");
    } else {
        label.add_css_class("good");
    }
}

pub(super) fn apply_bar_status_value(bar: &gtk::ProgressBar, kind: SensorKind, value: f64) {
    for class in ["bar-good", "bar-warn", "bar-bad"] {
        bar.remove_css_class(class);
    }
    if kind != SensorKind::Temperature {
        bar.add_css_class("bar-good");
    } else if value >= 80.0 {
        bar.add_css_class("bar-bad");
    } else if value >= 60.0 {
        bar.add_css_class("bar-warn");
    } else {
        bar.add_css_class("bar-good");
    }
}
