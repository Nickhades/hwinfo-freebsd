//! 传感器页（v2.5）：CPU 核心温度叠图 + 风扇/频率长条 + 其余读数网格。
//!
//! 1s 定时器调用 `update()`，不重建控件；图表/长条/标签句柄共享。

use gtk::prelude::*;
use gtk4 as gtk;

use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    rc::Rc,
};

use core_rs::i18n::tr;
use core_rs::model::{BatteryInfo, GpuInfo, HardwareModel, SensorReading};

use super::battery_trend::BatteryTrend;
use super::cpu_load_grid::{self, CpuLoadGrid};
use super::detail_common::{clear, section};
use super::gpu_card::GpuCard;
use super::sensor_bars::{self, BarRow};
use super::sensor_chart::{self, ChartPanel};
use super::sensor_group::{self, CpuGroup};
use super::sensor_table::{self, SensorTable};

pub struct SensorPage {
    chart: Option<ChartPanel>,
    bars: Vec<BarRow>,
    loads: CpuLoadGrid,
    table: SensorTable,
    core_group: CpuGroup,
    gpu: Option<GpuCard>,
    battery: Option<BatteryTrend>,
}

/// 构建传感器页。
pub fn build_page(
    container: &gtk::Box,
    model: &HardwareModel,
    pinned: Rc<RefCell<HashSet<String>>>,
    core_expanded: Rc<Cell<bool>>,
    load_expanded: Rc<Cell<bool>>,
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
    let core_group = sensor_group::build(
        container,
        sensors,
        core_expanded,
        model.count(core_rs::model::DeviceClass::Cpu),
    );
    container.append(&section(tr("风扇 / 频率", "Fans / frequency")));
    let bars = sensor_bars::build(container, sensors);

    let load_expander = gtk::Expander::new(Some(tr("CPU 负载 · 逐核", "CPU load · per core")));
    let load_box = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let loads = cpu_load_grid::build(&load_box, model);
    load_expander.set_child(Some(&load_box));
    load_expander.set_expanded(load_expanded.get());
    let load_state = load_expanded.clone();
    load_expander.connect_expanded_notify(move |expander| {
        load_state.set(expander.is_expanded());
    });
    container.append(&load_expander);
    container.append(&section(tr("传感器表", "Sensor table")));
    let table = sensor_table::build(container, sensors, pinned);

    SensorPage {
        chart,
        bars,
        loads,
        table,
        core_group,
        gpu,
        battery,
    }
}

pub fn update(
    page: &SensorPage,
    sensors: &[SensorReading],
    gpu: Option<&GpuInfo>,
    battery: Option<&BatteryInfo>,
    cpu_load: Option<&core_rs::model::CpuLoad>,
) {
    if let (Some(card), Some(gpu)) = (&page.gpu, gpu) {
        card.update(gpu);
    }
    if let (Some(card), Some(battery)) = (&page.battery, battery) {
        card.update(battery);
    }
    page.core_group.update(sensors);
    if let Some(chart) = &page.chart {
        chart.update(sensors, gpu);
    }
    sensor_bars::update(&page.bars, sensors);
    if let Some(load) = cpu_load {
        page.loads.update(load);
    }
    page.table.update(sensors);
}
