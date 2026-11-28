//! 摘要页 CPU / 平台 / GPU 卡片。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::HardwareModel;

use super::detail_common::{format_bytes, opt};

pub(super) fn card(title_text: &str) -> (gtk::Frame, gtk::Grid) {
    let frame = gtk::Frame::new(Some(title_text));
    frame.add_css_class("summary-frame");
    let grid = gtk::Grid::builder()
        .column_spacing(10)
        .row_spacing(3)
        .build();
    grid.set_margin_top(4);
    grid.set_margin_bottom(4);
    grid.set_margin_start(6);
    grid.set_margin_end(6);
    frame.set_child(Some(&grid));
    (frame, grid)
}

pub(super) fn field(grid: &gtk::Grid, row: i32, key: &str, value: &str) {
    let key = gtk::Label::new(Some(key));
    key.set_xalign(0.0);
    key.add_css_class("field-name");
    key.set_width_chars(11);
    let value = gtk::Label::new(Some(value));
    value.set_xalign(0.0);
    value.set_wrap(true);
    value.set_selectable(true);
    value.add_css_class("summary-value");
    grid.attach(&key, 0, row, 1, 1);
    grid.attach(&value, 1, row, 1, 1);
}

pub(super) fn cpu_card(model: &HardwareModel) -> gtk::Frame {
    let (frame, grid) = card(tr("CPU", "CPU"));
    let Some(cpu) = &model.cpu else {
        field(
            &grid,
            0,
            tr("状态", "Status"),
            tr("CPUID 不可用", "CPUID unavailable"),
        );
        return frame;
    };
    field(&grid, 0, tr("品牌", "Brand"), &cpu.brand);
    field(
        &grid,
        1,
        tr("家族/型号/步进", "Family/Model/Stepping"),
        &format!("{} / {} / {}", cpu.family, cpu.model, cpu.stepping),
    );
    field(
        &grid,
        2,
        tr("频率", "Frequency"),
        &match (cpu.base_mhz, cpu.max_mhz) {
            (Some(base), Some(max)) => format!("{base} / {max} MHz"),
            _ => "-".to_owned(),
        },
    );
    field(
        &grid,
        3,
        tr("微码", "Microcode"),
        &cpu.microcode
            .map(|value| format!("{value:#x}"))
            .unwrap_or_else(|| tr("需 root", "root required").to_owned()),
    );
    let caches = cpu
        .caches
        .iter()
        .map(|cache| format!("L{} {}", cache.level, format_bytes(cache.size_bytes)))
        .collect::<Vec<_>>()
        .join(" · ");
    field(&grid, 4, tr("缓存", "Caches"), &caches);
    field(
        &grid,
        5,
        tr("核心", "Cores"),
        &format!("{}", model.count(core_rs::model::DeviceClass::Cpu)),
    );
    frame
}

pub(super) fn platform_card(model: &HardwareModel) -> gtk::Frame {
    let (frame, grid) = card(tr("主板 / 平台", "Board / platform"));
    let Some(smbios) = &model.smbios else {
        field(&grid, 0, "SMBIOS", tr("不可用", "unavailable"));
        return frame;
    };
    field(
        &grid,
        0,
        tr("系统", "System"),
        &format!(
            "{} {}",
            opt(&smbios.system.manufacturer),
            opt(&smbios.system.product)
        ),
    );
    field(
        &grid,
        1,
        tr("主板", "Board"),
        &format!(
            "{} {}",
            opt(&smbios.board.manufacturer),
            opt(&smbios.board.product)
        ),
    );
    field(
        &grid,
        2,
        "BIOS",
        &format!("{} {}", opt(&smbios.bios.vendor), opt(&smbios.bios.version)),
    );
    field(
        &grid,
        3,
        tr("BIOS 日期", "BIOS date"),
        opt(&smbios.bios.date),
    );
    field(
        &grid,
        4,
        "SMBIOS",
        &format!(
            "{}.{} · entry v{}",
            smbios.table_major, smbios.table_minor, smbios.entry_point_type
        ),
    );
    frame
}

pub(super) fn gpu_card(model: &HardwareModel) -> gtk::Frame {
    let (frame, grid) = card(tr("GPU", "GPU"));
    if let Some(gpu) = &model.gpu {
        field(&grid, 0, tr("设备", "Device"), &gpu.name);
        field(&grid, 1, tr("厂商", "Vendor"), &gpu.vendor);
        field(
            &grid,
            2,
            tr("温度 / 负载", "Temp / load"),
            &format!(
                "{} / {}",
                gpu.temp_c
                    .map(|v| format!("{v:.1} °C"))
                    .unwrap_or_else(|| "-".to_owned()),
                gpu.load_pct
                    .map(|v| format!("{v}%"))
                    .unwrap_or_else(|| "-".to_owned())
            ),
        );
        field(
            &grid,
            3,
            tr("显存", "VRAM"),
            &format!(
                "{} / {} MB",
                gpu.vram_used_mb.unwrap_or(0),
                gpu.vram_total_mb.unwrap_or(0)
            ),
        );
        field(
            &grid,
            4,
            "SCLK / MCLK",
            &format!(
                "{} / {} MHz",
                gpu.sclk_mhz.unwrap_or(0),
                gpu.mclk_mhz.unwrap_or(0)
            ),
        );
    } else {
        field(
            &grid,
            0,
            tr("状态", "Status"),
            tr("未检测到 GPU", "no GPU detected"),
        );
    }
    if let Some(nvidia) = &model.nvidia {
        field(
            &grid,
            5,
            "NVIDIA",
            &nvidia
                .note
                .clone()
                .unwrap_or_else(|| tr("传感器不可用", "sensors unavailable").to_owned()),
        );
    }
    frame
}
