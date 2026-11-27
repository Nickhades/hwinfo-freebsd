//! 传感器页：实时数值 + 最近 60 秒 Sparkline。
//!
//! 每行由主窗口 1s 定时器调用 `update()` 更新；不重建控件，避免列表闪烁。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{SensorKind, SensorReading};

use super::detail_common::clear;
use super::sparkline::Sparkline;

/// 一行传感器控件与对应的 Sparkline。
pub struct SensorRow {
    pub name: String,
    pub value: gtk::Label,
    pub spark: Sparkline,
}

/// 构建传感器页并返回行句柄（供定时刷新）。
pub fn build_page(container: &gtk::Box, sensors: &[SensorReading]) -> Vec<SensorRow> {
    clear(container);
    let title = gtk::Label::new(Some(&format!("传感器实时读数 · {} 项", sensors.len())));
    title.set_xalign(0.0);
    title.add_css_class("title");
    container.append(&title);

    let hint = gtk::Label::new(Some(
        "最近 60 秒采样 · 1s 刷新（温度：<60 绿 / 60–80 黄 / >80 红）",
    ));
    hint.set_xalign(0.0);
    hint.add_css_class("subtitle");
    container.append(&hint);

    let mut ordered: Vec<&SensorReading> = sensors.iter().collect();
    ordered.sort_by(|a, b| {
        kind_rank(a.kind)
            .cmp(&kind_rank(b.kind))
            .then_with(|| a.name.cmp(&b.name))
    });

    let mut rows = Vec::with_capacity(ordered.len());
    for sensor in ordered {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        row.add_css_class("sensor-row");

        let name = gtk::Label::new(Some(&short_name(sensor)));
        name.set_xalign(0.0);
        name.set_width_chars(24);
        name.set_ellipsize(gtk::pango::EllipsizeMode::End);
        name.add_css_class("sensor-name");
        name.set_tooltip_text(Some(&format!(
            "{}\n{}",
            sensor.name,
            sensor.label.as_deref().unwrap_or("(no label)")
        )));

        let value = gtk::Label::new(Some(&format_value(
            sensor.kind,
            sensor.unit.as_deref(),
            sensor.value,
        )));
        value.set_xalign(1.0);
        value.set_width_chars(12);
        value.add_css_class("sensor-value");
        apply_status(&value, sensor);

        let spark = Sparkline::new(170, 32, 60, sensor.value, sensor.kind);
        row.append(&name);
        row.append(&value);
        row.append(&spark.widget());
        container.append(&row);

        rows.push(SensorRow {
            name: sensor.name.clone(),
            value,
            spark,
        });
    }
    rows
}

/// 定时刷新：按传感器全名匹配；更新数值、颜色并推入 Sparkline。
pub fn update(rows: &[SensorRow], sensors: &[SensorReading]) {
    for row in rows {
        if let Some(sensor) = sensors.iter().find(|sensor| sensor.name == row.name) {
            row.value.set_text(&format_value(
                sensor.kind,
                sensor.unit.as_deref(),
                sensor.value,
            ));
            apply_status(&row.value, sensor);
            row.spark.push(sensor.value);
        }
    }
}

fn kind_rank(kind: SensorKind) -> u8 {
    match kind {
        SensorKind::Temperature => 0,
        SensorKind::Fan => 1,
        SensorKind::Voltage => 2,
        SensorKind::Other => 3,
    }
}

fn short_name(sensor: &SensorReading) -> String {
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

fn format_value(kind: SensorKind, unit: Option<&str>, value: f64) -> String {
    match kind {
        SensorKind::Temperature => format!("{value:.1} °C"),
        SensorKind::Fan => format!("{value:.0} RPM"),
        SensorKind::Voltage => format!("{value:.3} V"),
        SensorKind::Other => match unit {
            Some(unit) => format!("{value:.2} {unit}"),
            None => format!("{value:.2}"),
        },
    }
}

fn apply_status(label: &gtk::Label, sensor: &SensorReading) {
    for class in ["good", "warn", "bad"] {
        label.remove_css_class(class);
    }
    if sensor.kind != SensorKind::Temperature {
        return;
    }
    let class = if sensor.value < 60.0 {
        "good"
    } else if sensor.value < 80.0 {
        "warn"
    } else {
        "bad"
    };
    label.add_css_class(class);
}
