//! W1 FFI 冒烟测试：在真实 FreeBSD 设备树上验证安全封装。
//!
//! 这些测试要求运行环境就是 FreeBSD（本机 15.2），且 libdevinfo 可用（非 root 即可）。

use core_rs::collector;
use core_rs::model::{DeviceClass, HardwareModel};
use core_rs::tree::{DeviceTree, OwnedDevice};
use core_rs::Error;

fn collect_model() -> HardwareModel {
    let tree = DeviceTree::new().expect("ABI 校验失败");
    collector::collect(&tree).expect("设备树采集失败")
}

#[test]
fn tree_walk_reaches_full_tree() {
    let model = collect_model();
    assert!(
        model.len() >= 300,
        "设备数 {} < 300，递归遍历可能失效",
        model.len()
    );
    assert_eq!(model.count(DeviceClass::Cpu), 16, "CPU 分类数不对");
    assert!(
        model.count(DeviceClass::Pci) >= 35,
        "PCI 分类数 {} < 35",
        model.count(DeviceClass::Pci)
    );
    assert!(
        model.count(DeviceClass::Usb) >= 6,
        "USB 分类数 {} < 6",
        model.count(DeviceClass::Usb)
    );
}

#[test]
fn empty_name_is_none_not_empty_string() {
    let model = collect_model();
    // 本机实测 111 个设备 dd_name 为空串 → 模型里应为 None。
    assert!(
        model.devices.iter().any(|d| d.name.is_none()),
        "未观察到空设备名（空串应映射为 None）"
    );
}

#[test]
fn pci_class_code_and_location() {
    let model = collect_model();
    let pci: Vec<_> = model
        .devices
        .iter()
        .filter(|d| d.class == DeviceClass::Pci)
        .collect();
    assert!(!pci.is_empty());
    for device in &pci {
        let cc = device.pci_class_code.expect("PCI 设备必须有 class code");
        assert!(cc <= 0x00ff_ffff, "class code 超出 24-bit: {cc:#x}");
    }
    // location 里应能验证总线路径（dbsf=pciN:D:F:F）
    assert!(
        pci.iter().any(|d| d
            .location
            .as_deref()
            .is_some_and(|l| l.contains("dbsf=pci"))),
        "PCI 设备的 location 未包含 dbsf=pci…"
    );
}

#[test]
fn walk_early_stop_is_ok() {
    let tree = DeviceTree::new().expect("ABI 校验失败");
    let mut count = 0usize;
    tree.walk(|_device| {
        count += 1;
        // 返回 false = 正常提前停止
        count < 10
    })
    .expect("提前停止应返回 Ok");
    assert_eq!(count, 10);
}

#[test]
fn panic_in_visitor_is_caught() {
    let tree = DeviceTree::new().expect("ABI 校验失败");
    let result = tree.walk(|_device| panic!("visitor panic 不得跨越 FFI 边界"));
    assert!(
        matches!(result, Err(Error::VisitorPanicked)),
        "panic 应被捕获并转成 VisitorPanicked，实际 {result:?}"
    );
}

#[test]
fn owned_device_survives_snapshot_and_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<OwnedDevice>();

    let tree = DeviceTree::new().expect("ABI 校验失败");
    let mut owned: Vec<OwnedDevice> = Vec::new();
    tree.walk(|device| {
        owned.push(OwnedDevice::clone_from(device).expect("clone 失败"));
        true
    })
    .expect("遍历失败");

    // walk 已返回 → devinfo 快照已释放；以下访问验证深拷贝有效（防 UAF）。
    assert!(!owned.is_empty());
    let name_bytes: usize = owned
        .iter()
        .map(|d| d.as_device().name().map_or(0, str::len))
        .sum();
    assert!(name_bytes > 0, "owned 设备名全空，clone 可能未生效");
}
