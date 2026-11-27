//! M6 数据层冒烟：PCI 人类可读类名 + USB 枚举（libusb20）。
//!
//! root 分支：`cargo test -p core-rs --test m6_smoke --no-run` 后 `sudo <binary>`。

use std::fs::OpenOptions;

use core_rs::collector;
use core_rs::model::{DeviceClass, HardwareModel};
use core_rs::tree::DeviceTree;

fn collect_model() -> HardwareModel {
    let tree = DeviceTree::new().expect("ABI 校验失败");
    collector::collect(&tree).expect("采集失败")
}

fn is_root() -> bool {
    OpenOptions::new().read(true).open("/dev/mem").is_ok()
}

#[test]
fn pci_class_names_are_readable() {
    let model = collect_model();
    let Some(device) = model.devices.iter().find(|d| d.pci.is_some()) else {
        assert!(!is_root(), "root 下应有 PCI 深度信息");
        return;
    };
    let pci = device.pci.as_ref().unwrap();
    assert!(pci.class_code <= 0x00ff_ffff);
    assert!(!pci.class_name.is_empty(), "PCI class_name 不应为空");
    assert_ne!(pci.class_name, "Unknown PCI device", "类名应命中映射表");

    // 至少覆盖本机三类常见设备（Host bridge / VGA / NVM Express / PCI bridge 之一）
    let known = model
        .devices
        .iter()
        .filter_map(|d| d.pci.as_ref())
        .filter(|pci| {
            matches!(
                pci.class_code,
                0x060000 | 0x060400 | 0x030000 | 0x010802 | 0x040300
            )
        })
        .count();
    assert!(known > 0, "未命中任何已知 PCI class code");
}

#[test]
fn usb_enumeration_works_or_degrades() {
    let model = collect_model();
    if !is_root() {
        // 非 root 通常拿不到 USB 设备（内核权限），但必须是空列表而不是崩溃/错误
        eprintln!("non-root usb_devices={}", model.usb_devices.len());
        return;
    }
    assert!(!model.usb_devices.is_empty(), "root 下应枚举到 USB 设备");

    let mut hubs = 0;
    let mut real_devices = 0;
    for device in &model.usb_devices {
        assert!(!device.display_name().is_empty(), "display_name 兜底失败");
        assert!(!device.vendor_product().is_empty());
        if device.is_hub() {
            hubs += 1;
            continue;
        }
        real_devices += 1;
        assert_ne!(device.vendor_id, 0, "非 hub 设备应有 VID: {device:?}");
        assert_ne!(device.product_id, 0, "非 hub 设备应有 PID: {device:?}");
    }
    assert!(hubs >= 1, "应至少枚举到一个 USB hub");
    assert!(real_devices >= 1, "应至少枚举到一个真实 USB 设备");
    eprintln!(
        "m6_smoke: usb devices={} hubs={} real={} sample={:?} {:?} {}",
        model.usb_devices.len(),
        hubs,
        real_devices,
        model.usb_devices[0].display_name(),
        model.usb_devices[0].vendor_product(),
        model.usb_devices[0].speed_name(),
    );
}

#[test]
fn lazy_device_deep_works() {
    let model = collect_model();
    let name = model
        .devices
        .iter()
        .find(|device| device.class == DeviceClass::Pci)
        .and_then(|device| device.name.clone())
        .expect("应至少存在一个 PCI 设备");

    let deep = core_rs::collector::collect_device_deep(&name).expect("深度采集失败");
    if is_root() {
        assert!(deep.pci.is_some(), "root 下懒加载应拿到 PCI 配置空间");
    } else {
        assert!(deep.pci.is_none(), "非 root 不应拿到 PCI 配置空间");
        assert!(
            deep.note.as_deref().unwrap_or("").contains("root"),
            "非 root 懒加载应带友好降级提示：{:?}",
            deep.note
        );
    }
    assert!(matches!(
        core_rs::collector::collect_device_deep("no-such-device-xyz"),
        Err(core_rs::Error::NotFound(_))
    ));
}
