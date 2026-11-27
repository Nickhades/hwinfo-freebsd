//! CLI 仪表盘：接近 GUI 的健康摘要、设备树、传感器、存储协议栈与深度信息。

use core_rs::i18n::tr;
use core_rs::model::{DeviceClass, HardwareModel, SensorKind};

use super::style::{format_bytes, Style};

pub fn print(model: &HardwareModel, filter: Option<DeviceClass>, limit: usize, style: Style) {
    header(model, style);
    section(style, tr("SMBIOS 系统", "SMBIOS system"));
    super::smbios::print(model, style);
    health(model, style);
    cpu(model, style);
    gpu_battery(model, style);
    println!();
    section(style, tr("设备拓扑", "Device topology"));
    super::devices::device_tree(model, filter, limit, style);
    println!();
    section(style, tr("传感器", "Sensors"));
    super::tables::sensors(model, style);
    println!();
    section(style, tr("网络接口", "Network interfaces"));
    super::tables::networks(model, style);
    println!();
    section(style, tr("存储与协议栈", "Storage & protocol stack"));
    super::storage_sections::storage(model, style);
    println!();
    section(style, tr("USB 设备", "USB devices"));
    super::storage_sections::usb(model, style);
    println!();
    section(style, tr("深度信息（root）", "Deep information (root)"));
    super::storage_sections::deep(model, style);
}

fn header(model: &HardwareModel, style: Style) {
    println!(
        "{}",
        style.title(tr("FreeBSD 硬件信息矩阵", "FreeBSD HWINFO"))
    );
    let system = model
        .smbios
        .as_ref()
        .map(|smbios| {
            format!(
                "{} {}",
                smbios.system.manufacturer.as_deref().unwrap_or("-"),
                smbios.system.product.as_deref().unwrap_or("-")
            )
        })
        .unwrap_or_else(|| tr("SMBIOS 不可用", "SMBIOS unavailable").to_owned());
    let mode = if model
        .smbios
        .as_ref()
        .is_some_and(|smbios| smbios.full_parsed)
    {
        tr("全量模式", "full mode")
    } else {
        tr("受限模式", "limited mode")
    };
    println!(
        "{} · {} · {} · {} {}",
        style.bold(&system),
        mode,
        format_args!("{} {}", model.len(), tr("设备", "devices")),
        model.sensors.len(),
        tr("传感器", "sensors")
    );
}

fn health(model: &HardwareModel, style: Style) {
    let cpu = avg_cpu_temp(model);
    let gpu = model.gpu.as_ref().and_then(|gpu| gpu.temp_c);
    let battery = model
        .battery
        .as_ref()
        .and_then(|battery| battery.capacity_percent);
    let memory = installed_memory(model);
    let up = model.networks.iter().filter(|net| net.up).count();
    let cpu_text = match cpu {
        Some(value) if value >= 80.0 => style.bad(&format!("CPU {value:.1}°C")),
        Some(value) if value >= 60.0 => style.warn(&format!("CPU {value:.1}°C")),
        Some(value) => style.good(&format!("CPU {value:.1}°C")),
        None => style.dim("CPU —"),
    };
    let gpu_text = match gpu {
        Some(value) => style.good(&format!("GPU {value:.1}°C")),
        None => style.dim("GPU —"),
    };
    let battery_text = match battery {
        Some(value) => style.good(&format!("{} {value:.1}%", tr("电池", "Battery"))),
        None => style.dim(tr("电池 —", "Battery —")),
    };
    let memory_text = if memory == 0 {
        format!("{} —", tr("内存", "Memory"))
    } else {
        format!("{} {}", tr("内存", "Memory"), format_bytes(memory))
    };
    let network_text = format!("{} {up} UP", tr("网络", "Network"));
    let record_text = format!("{} {}", tr("REC", "REC"), tr("未录制", "off"));
    println!();
    println!(
        "{}  {}   {}  {}  {}  {}  {}",
        style.key(tr("健康", "Health")),
        cpu_text,
        gpu_text,
        battery_text,
        memory_text,
        network_text,
        style.dim(&record_text),
    );
}

fn cpu(model: &HardwareModel, style: Style) {
    let Some(cpu) = &model.cpu else {
        return;
    };
    println!();
    section(style, tr("CPU / CPUID", "CPU / CPUID"));
    println!("  {} {}", style.key(tr("品牌", "Brand")), cpu.brand);
    println!(
        "  {} 0x{:02x} / 0x{:02x} / {}    {} {}",
        style.key(tr("家族/型号/步进", "Family/Model/Stepping")),
        cpu.family,
        cpu.model,
        cpu.stepping,
        style.key(tr("微码", "Microcode")),
        cpu.microcode
            .map(|value| format!("{value:#x}"))
            .unwrap_or_else(|| tr("需 root", "root required").to_owned())
    );
    let caches = cpu
        .caches
        .iter()
        .map(|cache| format!("L{} {:.0}K", cache.level, cache.size_bytes as f64 / 1024.0))
        .collect::<Vec<_>>()
        .join(" · ");
    println!("  {} {caches}", style.key(tr("缓存", "Caches")));
    if !cpu.features.is_empty() {
        println!(
            "  {} {}",
            style.key(tr("指令集", "Features")),
            style.dim(&cpu.features.join(" "))
        );
    }
}

fn gpu_battery(model: &HardwareModel, style: Style) {
    if let Some(gpu) = &model.gpu {
        println!();
        section(style, tr("GPU 实时", "GPU sensors"));
        let temp = gpu
            .temp_c
            .map(|value| format!("{value:.1} °C"))
            .unwrap_or_else(|| "—".to_owned());
        println!(
            "  {} {} ({}) · {} {} · {} {} · {} {}/{} MB",
            style.key(tr("设备", "Device")),
            gpu.name,
            gpu.vendor,
            style.key(tr("温度", "Temp")),
            temp,
            style.key(tr("负载", "Load")),
            gpu.load_pct
                .map(|v| format!("{v}%"))
                .unwrap_or_else(|| "—".to_owned()),
            style.key(tr("显存", "VRAM")),
            gpu.vram_used_mb.unwrap_or(0),
            gpu.vram_total_mb.unwrap_or(0),
        );
        println!(
            "  {} {} MHz / {} MHz",
            style.key(tr("SCLK / MCLK", "SCLK / MCLK")),
            gpu.sclk_mhz.unwrap_or(0),
            gpu.mclk_mhz.unwrap_or(0)
        );
    }
    if let Some(nvidia) = &model.nvidia {
        section(style, tr("NVIDIA GPU", "NVIDIA GPU"));
        println!(
            "  {} {}",
            style.key(tr("状态", "Status")),
            nvidia
                .temp_c
                .map(|value| format!("{value:.1} °C"))
                .unwrap_or_else(|| tr("传感器不可用", "sensors unavailable").to_owned())
        );
        if let Some(note) = &nvidia.note {
            println!("  {} {}", style.key(tr("说明", "Note")), style.dim(note));
        }
    }
    if let Some(battery) = &model.battery {
        section(style, tr("电池健康", "Battery health"));
        println!(
            "  {} {:.1}% · {} {} · {} {:.1}% · {} {} mW",
            style.key(tr("健康度", "Health")),
            battery.health_percent.unwrap_or(0.0),
            style.key(tr("循环", "Cycles")),
            battery.cycle_count.unwrap_or(0),
            style.key(tr("电量", "Charge")),
            battery.capacity_percent.unwrap_or(0.0),
            style.key(tr("功耗", "Power")),
            battery.rate_mw.unwrap_or(0).abs()
        );
    }
}

fn section(style: Style, title: &str) {
    println!("{}", style.rule(title));
}

fn avg_cpu_temp(model: &HardwareModel) -> Option<f64> {
    let values: Vec<f64> = model
        .sensors
        .iter()
        .filter(|s| s.kind == SensorKind::Temperature && s.name.starts_with("dev.cpu."))
        .map(|s| s.value)
        .collect();
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<f64>() / values.len() as f64)
    }
}

fn installed_memory(model: &HardwareModel) -> u64 {
    model
        .smbios
        .as_ref()
        .map(|s| {
            s.memory
                .iter()
                .filter(|m| m.installed)
                .map(|m| m.size_bytes)
                .sum()
        })
        .unwrap_or(0)
}
