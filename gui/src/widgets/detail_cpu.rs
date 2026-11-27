//! CPUID 深度详情（v2.1）：代号/步进/微码/指令集/缓存，全部运行时探测。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::CpuInfo;

use super::detail_common::{format_bytes, line, section};

pub fn render(container: &gtk::Box, cpu: &CpuInfo) {
    container.append(&section("CPUID 深度"));
    container.append(&line("厂商", &cpu.vendor));
    container.append(&line("品牌", &cpu.brand));
    container.append(&line(
        "家族/型号/步进",
        &format!(
            "family 0x{:02x} · model 0x{:02x} · stepping {}",
            cpu.family, cpu.model, cpu.stepping
        ),
    ));
    container.append(&line(
        "微码 revision",
        &match cpu.microcode {
            Some(revision) => format!("{revision:#x} ({revision})"),
            None => "需要 root（/dev/cpuctl0）".to_owned(),
        },
    ));
    if let (Some(base), Some(max)) = (cpu.base_mhz, cpu.max_mhz) {
        container.append(&line(
            "频率",
            &format!("基础 {base} MHz · 最大 {max} MHz（CPUID 0x16）"),
        ));
    }

    if !cpu.features.is_empty() {
        container.append(&section("指令集"));
        let features = gtk::Label::new(Some(&cpu.features.join(" · ")));
        features.set_xalign(0.0);
        features.set_wrap(true);
        features.set_selectable(true);
        features.add_css_class("field-value");
        container.append(&features);
    }

    if !cpu.caches.is_empty() {
        container.append(&section("缓存"));
        for cache in &cpu.caches {
            let kind = match cache.kind.as_str() {
                "Data" => "数据",
                "Instruction" => "指令",
                "Unified" => "统一",
                other => other,
            };
            container.append(&line(
                &format!("L{} {kind}", cache.level),
                &format!(
                    "{} · {} 路 · {}B line · {} 个逻辑核共享",
                    format_bytes(cache.size_bytes),
                    cache.ways,
                    cache.line_size,
                    cache.shared_by
                ),
            ));
        }
    }
}
