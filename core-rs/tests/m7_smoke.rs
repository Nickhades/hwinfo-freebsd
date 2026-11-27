//! M7 冒烟：ATA/SAT SMART + USB 设备树交叉匹配。
//!
//! - 非 root：SMART 必须优雅降级（PERM/UNSUPPORTED），USB 匹配为空；
//! - root：磁盘发现正常、SMART 路径可达（本机只有 NVMe，断言不崩溃 +
//!   明确错误码）；USB 节点能匹配到 libusb20 描述符（VID/PID 回对）。
//!
//! root 分支：`cargo test -p core-rs --test m7_smoke --no-run` 后 `sudo <binary>`。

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
fn storage_is_discovered_and_smart_degrades() {
    let model = collect_model();
    assert!(!model.storage.is_empty(), "设备树里应发现磁盘（nda0 等）");
    assert!(
        model.storage.iter().any(|disk| disk.name == "nda0"),
        "应发现 NVMe 磁盘 nda0: {:?}",
        model.storage.iter().map(|d| &d.name).collect::<Vec<_>>()
    );

    let probe = collector::storage::read_smart("nda0");
    if is_root() {
        // 本机无 ATA 盘；root 也可能因环境限制打不开 CAM pass。
        if let Ok(smart) = probe {
            assert!(smart.supported, "成功返回的 SMART 必须 supported");
        }
        // 不存在的磁盘必须是明确错误
        assert!(collector::storage::read_smart("no-such-disk-xyz").is_err());
    } else {
        let err = probe.expect_err("非 root 不应读到 SMART");
        assert!(
            err.is_perm() || err.is_unsupported(),
            "非 root SMART 应降级为 PERM/UNSUPPORTED：{err}"
        );
        for disk in &model.storage {
            if matches!(disk.driver.as_deref(), Some("ada") | Some("da")) {
                assert!(disk.smart.is_none(), "非 root 不应有 ATA SMART: {disk:?}");
            }
        }
    }
    eprintln!("storage: {:?}", model.storage);
}

#[test]
fn usb_tree_nodes_cross_match() {
    let model = collect_model();
    let usb_nodes: Vec<_> = model
        .devices
        .iter()
        .filter(|device| device.class == DeviceClass::Usb)
        .collect();
    assert!(!usb_nodes.is_empty(), "设备树应包含 USB 节点");

    if is_root() {
        let matched: Vec<_> = usb_nodes
            .iter()
            .filter(|device| device.usb.is_some())
            .collect();
        assert!(
            !matched.is_empty(),
            "root 下应至少有一个 USB 节点匹配到描述符（libusb20 枚举 {} 台）",
            model.usb_devices.len()
        );
        let matched_count = matched.len();
        for device in &matched {
            let usb = device.usb.as_ref().unwrap();
            let pnpinfo = device.pnpinfo.as_deref().unwrap_or_default();
            assert!(
                pnpinfo.contains(&format!("vendor=0x{:04x}", usb.vendor_id)),
                "匹配结果 VID 与 pnpinfo 不一致：{usb:?} vs {pnpinfo}"
            );
            assert!(
                pnpinfo.contains(&format!("product=0x{:04x}", usb.product_id)),
                "匹配结果 PID 与 pnpinfo 不一致：{usb:?} vs {pnpinfo}"
            );
        }
        eprintln!("usb matched nodes: {matched_count}");
    } else {
        assert!(
            usb_nodes.iter().all(|device| device.usb.is_none()),
            "非 root 无法枚举 USB，匹配必须为空"
        );
    }
}
