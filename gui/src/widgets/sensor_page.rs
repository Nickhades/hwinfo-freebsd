//! 传感器页（v2.5）：CPU 核心温度叠图 + 风扇/频率长条 + 其余读数网格。
//!
//! 1s 定时器调用 `update()`，不重建控件；图表/长条/标签句柄共享。

use gtk::prelude::*;
use gtk4 as gtk;

use std::{cell::RefCell, collections::HashSet, rc::Rc};

use core_rs::i18n::tr;
use core_rs::model::{BatteryInfo, GpuInfo, HardwareModel, SensorKind, SensorReading};

use super::battery_trend::BatteryTrend;
use super::detail_common::{clear, section};
use super::gpu_card::GpuCard;
use super::sensor_bars::{self, BarRow};
use super::sensor_chart::{self, ChartPanel};

/// 其余传感器的紧凑数值行。
pub struct SensorRow {
    pub name: String,
    pub value: gtk::Label,
}

pub struct SensorPage {
    chart: Option<ChartPanel>,
    bars: Vec<BarRow>,
    rows: Vec<SensorRow>,
    gpu: Option<GpuCard>,
    battery: Option<BatteryTrend>,
}

/// 构建传感器页。
pub fn build_page(
    container: &gtk::Box,
    model: &HardwareModel,
    pinned: Rc<RefCell<HashSet<String>>>,
) -> SensorPage {
    let sensors = &model.sensors;
    clear(container);
    let title = gtk::Label::new(Some(&format!(
        "{} · {} {}",
        tr("传感器实时读数", "Live sensors"),
        sensors.len(),
        tr("项", "items")
    )));
    title.set_xalign(0.0);
    title.add_css_class("title");
    container.append(&title);
    let hint = gtk::Label::new(Some(tr(
        "1s 采样 · CPU 核心温度叠图 · 风扇/频率长条为相对观测峰值，标签为绝对值",
        "1s sampling · CPU core temperature overlay · fan/frequency bars are relative to observed peak",
    )));
    hint.set_xalign(0.0);
    hint.set_wrap(true);
    hint.add_css_class("subtitle");
    container.append(&hint);

    let gpu = model
        .gpu
        .as_ref()
        .map(|gpu| super::gpu_card::sensor_card(container, gpu));
    let battery = model
        .battery
        .as_ref()
        .map(|battery| super::battery_trend::build(container, battery));
    let chart = sensor_chart::build(container, sensors, model.gpu.as_ref());
    container.append(&section(tr("风扇 / 频率", "Fans / frequency")));
    let bars = sensor_bars::build(container, sensors);

    let cpu_cores: Vec<&SensorReading> = sensors
        .iter()
        .filter(|sensor| sensor.kind == SensorKind::Temperature && is_cpu_core(sensor))
        .collect();
    let chart_covers_cores = chart.is_some() && cpu_cores.len() >= 2;
    let mut others: Vec<&SensorReading> = sensors
        .iter()
        .filter(|sensor| {
            if chart_covers_cores && is_cpu_core(sensor) {
                return false;
            }
            !matches!(sensor.kind, SensorKind::Fan | SensorKind::Frequency)
        })
        .collect();
    others.sort_by(|a, b| a.name.cmp(&b.name));

    let mut rows = Vec::with_capacity(others.len());
    if !others.is_empty() {
        container.append(&section(tr("其他传感器", "Other sensors")));
        let grid = gtk::Grid::builder()
            .column_spacing(18)
            .row_spacing(4)
            .column_homogeneous(true)
            .build();
        for (index, sensor) in others.iter().enumerate() {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let name = gtk::Label::new(Some(&short_name(sensor)));
            name.set_xalign(0.0);
            name.add_css_class("sensor-name");
            name.set_tooltip_text(Some(&sensor.name));
            let value = gtk::Label::new(Some(&format_value(sensor)));
            value.set_xalign(1.0);
            value.set_hexpand(true);
            value.add_css_class("sensor-value");
            apply_status(&value, sensor);
            row.append(&name);
            row.append(&value);
            row.append(&super::sensor_pin::button(&sensor.name, &pinned));
            grid.attach(&row, (index % 2) as i32, (index / 2) as i32, 1, 1);
            rows.push(SensorRow {
                name: sensor.name.clone(),
                value,
            });
        }
        container.append(&grid);
    }

    SensorPage {
        chart,
        bars,
        rows,
        gpu,
        battery,
    }
}

pub fn update(
    page: &SensorPage,
    sensors: &[SensorReading],
    gpu: Option<&GpuInfo>,
    battery: Option<&BatteryInfo>,
) {
    if let (Some(card), Some(gpu)) = (&page.gpu, gpu) {
        card.update(gpu);
    }
    if let (Some(card), Some(battery)) = (&page.battery, battery) {
        card.update(battery);
    }
    if let Some(chart) = &page.chart {
        chart.update(sensors, gpu);
    }
    sensor_bars::update(&page.bars, sensors);
    for row in &page.rows {
        if let Some(sensor) = sensors.iter().find(|sensor| sensor.name == row.name) {
            row.value.set_text(&format_value(sensor));
            apply_status(&row.value, sensor);
        }
    }
}

fn is_cpu_core(sensor: &SensorReading) -> bool {
    sensor.name.starts_with("dev.cpu.") && sensor.name.ends_with(".temperature")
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
