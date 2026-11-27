//! 概览页“自定义监控”卡片：复用传感器 1s 数据流，不额外起定时器。

use std::collections::HashSet;

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{SensorKind, SensorReading};

pub struct PinnedCard {
    outer: gtk::Box,
    inner: gtk::Box,
}

impl PinnedCard {
    pub fn build(pinned: &HashSet<String>, sensors: &[SensorReading]) -> Self {
        let outer = gtk::Box::new(gtk::Orientation::Vertical, 6);
        outer.add_css_class("card");
        let title = gtk::Label::new(Some("自定义监控"));
        title.set_xalign(0.0);
        title.add_css_class("metric-title");
        outer.append(&title);
        let inner = gtk::Box::new(gtk::Orientation::Horizontal, 18);
        outer.append(&inner);
        let card = Self { outer, inner };
        card.update(sensors, pinned);
        card
    }

    pub fn widget(&self) -> gtk::Widget {
        self.outer.clone().upcast()
    }

    pub fn update(&self, sensors: &[SensorReading], pinned: &HashSet<String>) {
        while let Some(child) = self.inner.first_child() {
            self.inner.remove(&child);
        }
        self.outer.set_visible(!pinned.is_empty());
        for name in pinned {
            let Some(sensor) = sensors.iter().find(|sensor| sensor.name == *name) else {
                continue;
            };
            let item = gtk::Box::new(gtk::Orientation::Vertical, 2);
            let label = gtk::Label::new(Some(&short_name(sensor)));
            label.set_xalign(0.0);
            label.add_css_class("subtitle");
            let value = gtk::Label::new(Some(&format_value(sensor)));
            value.set_xalign(0.0);
            value.add_css_class("sensor-value");
            item.append(&label);
            item.append(&value);
            self.inner.append(&item);
        }
    }
}

fn short_name(sensor: &SensorReading) -> String {
    if let Some(core) = sensor
        .name
        .strip_prefix("dev.amdtemp.")
        .and_then(|rest| rest.split('.').find_map(|part| part.strip_prefix("core")))
    {
        return format!("AMD Core{core}");
    }
    if let Some(core) = sensor
        .name
        .strip_prefix("dev.cpu.")
        .and_then(|rest| rest.strip_suffix(".temperature"))
    {
        return format!("CPU Core{core}");
    }
    if let Some(zone) = sensor
        .name
        .strip_prefix("hw.acpi.thermal.")
        .and_then(|rest| rest.split('.').next())
    {
        return format!("ACPI {zone}");
    }
    sensor.label.clone().unwrap_or_else(|| {
        sensor
            .name
            .rsplit('.')
            .next()
            .unwrap_or(&sensor.name)
            .to_owned()
    })
}

fn format_value(sensor: &SensorReading) -> String {
    match sensor.kind {
        SensorKind::Temperature => format!("{:.1} °C", sensor.value),
        SensorKind::Fan => format!("{:.0} RPM", sensor.value),
        SensorKind::Voltage => format!("{:.3} V", sensor.value),
        SensorKind::Frequency => format!("{:.0} MHz", sensor.value),
        SensorKind::Other => match sensor.unit.as_deref() {
            Some(unit) => format!("{:.2} {unit}", sensor.value),
            None => format!("{:.2}", sensor.value),
        },
    }
}
