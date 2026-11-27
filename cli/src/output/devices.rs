//! CLI 设备树渲染。

use std::collections::HashMap;

use core_rs::i18n::tr;
use core_rs::model::{DeviceClass, DeviceInfo, HardwareModel};

use super::style::Style;

struct TreeCtx<'a> {
    model: &'a HardwareModel,
    children: &'a HashMap<usize, Vec<usize>>,
    filter: Option<DeviceClass>,
    limit: usize,
    printed: usize,
    style: Style,
}

pub(super) fn device_tree(
    model: &HardwareModel,
    filter: Option<DeviceClass>,
    limit: usize,
    style: Style,
) {
    let mut children: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut roots = Vec::new();
    for (index, device) in model.devices.iter().enumerate() {
        match device.parent.map(|parent| parent as usize) {
            Some(parent) if parent < model.devices.len() => {
                children.entry(parent).or_default().push(index);
            }
            _ => roots.push(index),
        }
    }
    let mut ctx = TreeCtx {
        model,
        children: &children,
        filter,
        limit,
        printed: 0,
        style,
    };
    for root in roots {
        print_node(&mut ctx, root, 0);
    }
    println!(
        "  {}",
        style.dim(&format!(
            "{} {} · {} {}",
            ctx.printed,
            tr("已显示", "shown"),
            model.len(),
            tr("总设备", "total")
        ))
    );
}

fn print_node(ctx: &mut TreeCtx<'_>, index: usize, depth: usize) {
    if ctx.limit != 0 && ctx.printed >= ctx.limit {
        return;
    }
    let Some(device) = ctx.model.devices.get(index) else {
        return;
    };
    if ctx.filter.is_none_or(|class| device.class == class) {
        print_device_line(device, depth, ctx.style);
        ctx.printed += 1;
    }
    if let Some(kids) = ctx.children.get(&index) {
        for child in kids {
            print_node(ctx, *child, depth + 1);
        }
    }
}

fn print_device_line(device: &DeviceInfo, depth: usize, style: Style) {
    let indent = "  ".repeat(depth);
    let icon = icon(device);
    let name = device.name.as_deref().unwrap_or("(unnamed)");
    let desc = device
        .desc
        .as_deref()
        .or(device.driver.as_deref())
        .unwrap_or("-");
    let depth_mark = if depth == 0 {
        String::new()
    } else {
        style.dim("└─")
    };
    println!(
        "{indent}{depth_mark}{icon} {:<18} {:<8} {}",
        style.bold(name),
        device.class.as_str(),
        style.dim(desc)
    );
}

fn icon(device: &DeviceInfo) -> &'static str {
    let name = device.name.as_deref().unwrap_or("").to_ascii_lowercase();
    let desc = device.desc.as_deref().unwrap_or("").to_ascii_lowercase();
    if name.starts_with("cpu") || device.class == DeviceClass::Cpu {
        "▣"
    } else if name.starts_with("pcib") || name.starts_with("hostb") {
        "⌘"
    } else if name.contains("nvme") || name.starts_with("nda") {
        "▤"
    } else if desc.contains("display") || name.starts_with("vga") {
        "▥"
    } else if desc.contains("network") || desc.contains("ethernet") {
        "≋"
    } else if desc.contains("audio") {
        "♪"
    } else if name.starts_with("xhci")
        || name.starts_with("uhub")
        || device.class == DeviceClass::Usb
    {
        "⊙"
    } else if device.class == DeviceClass::Storage {
        "▤"
    } else {
        "·"
    }
}
