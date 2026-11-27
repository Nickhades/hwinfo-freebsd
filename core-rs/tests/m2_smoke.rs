//! M2 冒烟测试：传感器（sysctl）+ 网络接口（getifaddrs），非 root 运行。

use core_rs::collector;
use core_rs::model::{HardwareModel, IpFamily, SensorKind};
use core_rs::tree::DeviceTree;

fn collect_model() -> HardwareModel {
    let tree = DeviceTree::new().expect("ABI 校验失败");
    collector::collect(&tree).expect("采集失败")
}

#[test]
fn sensors_present_and_plausible() {
    let model = collect_model();
    assert!(!model.sensors.is_empty(), "未发现任何传感器");

    let temperatures: Vec<_> = model
        .sensors
        .iter()
        .filter(|sensor| sensor.kind == SensorKind::Temperature)
        .collect();
    assert!(!temperatures.is_empty(), "未发现温度传感器");
    for sensor in &temperatures {
        assert!(
            sensor.value > -60.0 && sensor.value < 200.0,
            "温度越界：{} = {:.2}",
            sensor.name,
            sensor.value
        );
        assert_eq!(sensor.unit.as_deref(), Some("C"));
    }
    assert!(model.sensors.iter().all(|sensor| !sensor.name.is_empty()));
}

#[test]
fn networks_include_lo0_and_addresses() {
    let model = collect_model();
    assert!(!model.networks.is_empty(), "未发现网络接口");

    let loopback = model
        .networks
        .iter()
        .find(|interface| interface.name == "lo0")
        .expect("缺少 lo0");
    assert!(loopback.up, "lo0 应为 up 状态");
    assert!(
        loopback
            .addresses
            .iter()
            .any(|address| address.family == IpFamily::V4 && address.address == "127.0.0.1"),
        "lo0 缺少 127.0.0.1"
    );
    assert!(
        model
            .networks
            .iter()
            .any(|interface| interface.mac.is_some()),
        "所有接口都没有 MAC（getifaddrs 解析可能失效）"
    );
}

#[test]
fn json_contains_all_sections() {
    let model = collect_model();
    let json = serde_json::to_string(&model).expect("序列化失败");
    assert!(json.contains("\"devices\""), "JSON 缺 devices");
    assert!(json.contains("\"sensors\""), "JSON 缺 sensors");
    assert!(json.contains("\"networks\""), "JSON 缺 networks");
    assert!(json.contains("\"temperature\""), "JSON 缺 temperature 类型");
}
