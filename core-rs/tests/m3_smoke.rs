//! M3 冒烟测试：PCI 配置空间 + NVMe SMART。
//!
//! - 非 root：深度采集应降级为 depth_note（含 “root”），不得报错/崩溃；
//! - root：应对拍 nvmecontrol(8)/pciconf(8) 的输出。
//!
//! 测试二进制本身用 `sudo` 跑即可切到 root 分支：
//!   cargo test -p core-rs --test m3_smoke --no-run
//!   sudo <target>/m3_smoke-*

use std::fs::OpenOptions;
use std::process::Command;

use core_rs::collector;
use core_rs::model::{DeviceClass, HardwareModel, PciInfo};
use core_rs::tree::DeviceTree;

fn collect_model() -> HardwareModel {
    let tree = DeviceTree::new().expect("ABI 校验失败");
    collector::collect(&tree).expect("采集失败")
}

/// 用能否打开 /dev/nvme0 判断是否 root（非 root 会 EACCES）。
fn is_root() -> bool {
    OpenOptions::new().read(true).open("/dev/nvme0").is_ok()
}

fn nvmecontrol(args: &[&str]) -> String {
    let output = Command::new("nvmecontrol")
        .args(args)
        .output()
        .expect("运行 nvmecontrol 失败");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn pciconf(args: &[&str]) -> String {
    let output = Command::new("pciconf")
        .args(args)
        .output()
        .expect("运行 pciconf 失败");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// 从 "Percentage used:               6" 这类行里取数字。
fn parse_u64_after(text: &str, marker: &str) -> Option<u64> {
    text.lines()
        .find_map(|line| line.strip_prefix(marker))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|token| token.trim_end_matches(',').parse().ok())
}

fn parse_model_number(text: &str) -> Option<String> {
    text.lines()
        .find(|line| line.starts_with("Model Number:"))
        .map(|line| line["Model Number:".len()..].trim().to_owned())
}

/// "Temperature: 315 K, 41.85 C, ..." → 41.85
///
/// 注意 nvmecontrol 的 critical warning 段里还有一行 " Temperature: 0"，
/// 必须遍历所有 Temperature 行，取真正带 ", xx.xx C" 的那一行。
fn parse_temperature_celsius(text: &str) -> Option<f64> {
    text.lines()
        .filter(|line| line.trim_start().starts_with("Temperature:"))
        .filter_map(|line| {
            let after = line.split("Temperature:").nth(1)?;
            let celsius = after.split(',').find(|part| part.trim().ends_with('C'))?;
            celsius.trim().trim_end_matches('C').trim().parse().ok()
        })
        .next()
}

#[test]
fn deep_collection_degrades_or_works() {
    let model = collect_model();
    let pci_devices: Vec<_> = model
        .devices
        .iter()
        .filter(|device| device.class == DeviceClass::Pci)
        .collect();
    assert!(!pci_devices.is_empty(), "没有 PCI 设备");

    if is_root() {
        assert!(
            pci_devices.iter().any(|device| device.pci.is_some()),
            "root 下应至少有一个设备拿到 PCI 深度信息"
        );
        assert!(
            model.devices.iter().any(|device| device.nvme.is_some()),
            "root 下应至少有 NVMe 深度信息"
        );
    } else {
        for device in &pci_devices {
            assert!(device.pci.is_none(), "非 root 不应有 PCI 深度信息");
            let note = device.depth_note.as_deref().unwrap_or("");
            assert!(note.contains("root"), "降级提示缺少 root 字样：{note}");
        }
        let nvme = model
            .devices
            .iter()
            .find(|device| device.pci_class_code == Some(0x010802))
            .expect("没有 NVMe 控制器设备");
        assert!(nvme.nvme.is_none());
        assert!(
            nvme.depth_note.as_deref().unwrap_or("").contains("NVMe"),
            "NVMe 降级提示不对：{:?}",
            nvme.depth_note
        );
    }
}

#[test]
fn nvme_smart_matches_nvmecontrol() {
    if !is_root() {
        eprintln!("skip: 需要 root（用 sudo 跑测试二进制）");
        return;
    }
    let model = collect_model();
    let device = model
        .devices
        .iter()
        .find(|device| device.nvme.is_some())
        .expect("没有 NVMe 深度信息");
    let nvme = device.nvme.as_ref().unwrap();
    let smart = &nvme.smart;

    let logpage = nvmecontrol(&["logpage", "-p", "2", "nvme0"]);
    let used_ref = parse_u64_after(&logpage, "Percentage used:").expect("解析 percentage used");
    let temp_ref = parse_temperature_celsius(&logpage).expect("解析 Temperature");
    assert_eq!(
        u64::from(smart.percentage_used),
        used_ref,
        "SMART percentage_used 与 nvmecontrol 不一致"
    );
    assert!(
        (smart.temperature_celsius - temp_ref).abs() < 5.0,
        "SMART 温度 {}C 与 nvmecontrol {}C 偏差过大",
        smart.temperature_celsius,
        temp_ref
    );
    eprintln!(
        "nvme_smoke: used={}% (ref {}%), temp={:.2}C (ref {:.2}C), spare={}%, cw=0x{:02x}, \
         units_read={}, units_written={}, hours={}, media_errors={}",
        smart.percentage_used,
        used_ref,
        smart.temperature_celsius,
        temp_ref,
        smart.available_spare,
        smart.critical_warning.raw,
        smart.data_units_read,
        smart.data_units_written,
        smart.power_on_hours,
        smart.media_errors
    );

    let identify = nvmecontrol(&["identify", "nvme0"]);
    let model_ref = parse_model_number(&identify).expect("解析 Model Number");
    assert_eq!(
        nvme.controller.model, model_ref,
        "NVMe model 与 nvmecontrol 不一致"
    );
}

fn parse_hex_after(text: &str, marker: &str) -> Option<u32> {
    let index = text.find(marker)?;
    let rest = &text[index + marker.len()..];
    let token = rest.split_whitespace().next()?;
    u32::from_str_radix(token.trim_end_matches(','), 16).ok()
}

/// 从 pciconf -b 输出解析 "base 0x..." 地址集合。
fn parse_bar_bases(text: &str) -> Vec<u64> {
    let mut bases = Vec::new();
    for line in text.lines() {
        let Some(index) = line.find("base 0x") else {
            continue;
        };
        let rest = &line[index + "base 0x".len()..];
        let token: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        if let Ok(base) = u64::from_str_radix(&token, 16) {
            bases.push(base);
        }
    }
    bases
}

#[test]
fn pci_info_matches_pciconf() {
    let model = collect_model();
    let Some(device) = model
        .devices
        .iter()
        .find(|device| device.pci.is_some() && !device.pci.as_ref().unwrap().bars.is_empty())
    else {
        eprintln!("skip: 本机没有同时具备深度信息与 BAR 的 PCI 设备");
        return;
    };
    if !is_root() {
        eprintln!("skip: 需要 root");
        return;
    }
    let name = device.name.as_deref().expect("设备名缺失");
    let pci: &PciInfo = device.pci.as_ref().unwrap();

    let listing = pciconf(&["-lv", name]);
    let vendor = parse_hex_after(&listing, "vendor=0x").expect("解析 vendor");
    let device_id = parse_hex_after(&listing, "device=0x").expect("解析 device");
    assert_eq!(u32::from(pci.vendor_id), vendor, "PCI vendor 不一致");
    assert_eq!(u32::from(pci.device_id), device_id, "PCI device 不一致");

    // pciconf 的 BAR 模式是 -l 的子选项：pciconf -l -b <device>
    let bar_output = pciconf(&["-l", "-b", name]);
    let ref_bases = parse_bar_bases(&bar_output);
    let our_bases: Vec<u64> = pci.bars.iter().map(|bar| bar.base).collect();
    for base in &our_bases {
        assert!(
            ref_bases.contains(base),
            "BAR base 0x{base:x} 不在 pciconf 结果里：{ref_bases:?}"
        );
    }
    eprintln!(
        "pci_smoke: {name} {:04x}:{:04x} bars={:?} link={:?}",
        pci.vendor_id, pci.device_id, our_bases, pci.link
    );
}
