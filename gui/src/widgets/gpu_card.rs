//! 概览页 GPU 实时卡（v3.5，AMDGPU）。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::GpuInfo;

pub fn build(gpu: &GpuInfo) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 4);
    card.add_css_class("card");
    card.set_hexpand(true);

    let title = gtk::Label::new(Some(tr("GPU 实时", "GPU sensors")));
    title.set_xalign(0.0);
    title.add_css_class("metric-title");
    card.append(&title);

    let temp = gpu
        .temp_c
        .map(|value| format!("{value:.1} °C"))
        .unwrap_or_else(|| "—".to_owned());
    let value = gtk::Label::new(Some(&temp));
    value.set_xalign(0.0);
    value.add_css_class("metric-value");
    if let Some(temp) = gpu.temp_c {
        value.add_css_class(if temp < 70.0 {
            "good"
        } else if temp < 85.0 {
            "warn"
        } else {
            "bad"
        });
    }
    card.append(&value);

    let load = gpu.load_pct.unwrap_or(0);
    let line = format!(
        "{} {load}% · {} {}/{} MB",
        tr("负载", "Load"),
        tr("显存", "VRAM"),
        gpu.vram_used_mb.unwrap_or(0),
        gpu.vram_total_mb.unwrap_or(0)
    );
    let detail = gtk::Label::new(Some(&line));
    detail.set_xalign(0.0);
    detail.add_css_class("subtitle");
    card.append(&detail);

    let clocks = format!(
        "SCLK {} MHz · MCLK {} MHz",
        gpu.sclk_mhz.unwrap_or(0),
        gpu.mclk_mhz.unwrap_or(0)
    );
    let clock_label = gtk::Label::new(Some(&clocks));
    clock_label.set_xalign(0.0);
    clock_label.add_css_class("muted");
    card.append(&clock_label);
    card
}

/// 传感器页 GPU 卡片句柄：1s 定时器更新温度和负载。
pub struct GpuCard {
    temp: gtk::Label,
    load: gtk::Label,
}

pub fn sensor_card(container: &gtk::Box, gpu: &GpuInfo) -> GpuCard {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 8);
    card.add_css_class("card");
    let heading = gtk::Label::new(Some(tr("GPU 实时 · AMDGPU", "GPU sensors · AMDGPU")));
    heading.set_xalign(0.0);
    heading.add_css_class("metric-title");
    card.append(&heading);
    let temp = gtk::Label::new(None);
    temp.set_xalign(0.0);
    temp.add_css_class("metric-value");
    let load = gtk::Label::new(None);
    load.set_xalign(0.0);
    load.add_css_class("subtitle");
    card.append(&temp);
    card.append(&load);
    container.append(&card);
    let handle = GpuCard {
        temp: temp.clone(),
        load: load.clone(),
    };
    handle.update(gpu);
    handle
}

impl GpuCard {
    pub fn update(&self, gpu: &GpuInfo) {
        let temp = gpu
            .temp_c
            .map(|value| format!("{value:.1} °C"))
            .unwrap_or_else(|| "—".to_owned());
        self.temp.set_text(&temp);
        let load = gpu.load_pct.unwrap_or(0);
        self.load.set_text(&format!(
            "{} {load}% · SCLK {} MHz · MCLK {} MHz · {} {}/{} MB",
            tr("负载", "Load"),
            gpu.sclk_mhz.unwrap_or(0),
            gpu.mclk_mhz.unwrap_or(0),
            tr("显存", "VRAM"),
            gpu.vram_used_mb.unwrap_or(0),
            gpu.vram_total_mb.unwrap_or(0)
        ));
    }
}

/// NVIDIA 占位/实时卡；无传感器时明确显示不可用，不显示 0°C。
pub fn build_nvidia(gpu: &GpuInfo) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 4);
    card.add_css_class("card");
    card.set_hexpand(true);
    let title = gtk::Label::new(Some("NVIDIA GPU"));
    title.set_xalign(0.0);
    title.add_css_class("metric-title");
    card.append(&title);
    let value = gtk::Label::new(Some(
        &gpu.temp_c
            .map(|value| format!("{value:.1} °C"))
            .unwrap_or_else(|| tr("传感器不可用", "sensors unavailable").to_owned()),
    ));
    value.set_xalign(0.0);
    value.add_css_class("metric-value");
    if gpu.temp_c.is_none() {
        value.add_css_class("muted");
    }
    card.append(&value);
    let detail_text = if let (Some(load), Some(used), Some(total)) =
        (gpu.load_pct, gpu.vram_used_mb, gpu.vram_total_mb)
    {
        format!(
            "{} {load}% · {} {used}/{total} MB",
            tr("负载", "Load"),
            tr("显存", "VRAM")
        )
    } else {
        gpu.note
            .as_deref()
            .unwrap_or(tr(
                "nvidia-smi 已读取；负载/显存见详情",
                "nvidia-smi read; see details for load/VRAM",
            ))
            .to_owned()
    };
    let detail = gtk::Label::new(Some(&detail_text));
    detail.set_xalign(0.0);
    detail.set_wrap(true);
    detail.add_css_class("muted");
    card.append(&detail);
    card
}
