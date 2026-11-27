//! M8 冒烟（v3.5）：电池健康与 GPU 传感器必须有界，缺失时优雅为 None。

use core_rs::collector;
use core_rs::model::HardwareModel;
use core_rs::tree::DeviceTree;

fn collect_model() -> HardwareModel {
    let tree = DeviceTree::new().expect("ABI 校验失败");
    collector::collect(&tree).expect("采集失败")
}

#[test]
fn battery_and_gpu_are_sane_if_present() {
    let model = collect_model();
    if let Some(battery) = &model.battery {
        assert!(battery.present);
        assert!(battery.design_mwh > 0, "设计容量异常: {battery:?}");
        assert!(battery.last_full_mwh > 0, "满充容量异常: {battery:?}");
        let health = battery.health_percent.expect("present 电池应有健康度");
        assert!((0.0..=150.0).contains(&health), "健康度异常: {health}");
        let capacity = battery.capacity_percent.expect("present 电池应有电量");
        assert!((0.0..=150.0).contains(&capacity), "电量异常: {capacity}");
    }
    if let Some(nvidia) = &model.nvidia {
        assert_eq!(nvidia.vendor, "NVIDIA");
        if nvidia.temp_c.is_none() {
            assert!(nvidia.note.is_some(), "无 NVIDIA 传感器时必须给出降级说明");
        }
    }
    if let Some(gpu) = &model.gpu {
        assert!(!gpu.vendor.is_empty());
        if let Some(temp) = gpu.temp_c {
            assert!((-20.0..=150.0).contains(&temp), "GPU 温度异常: {temp}");
        }
        if let (Some(used), Some(total)) = (gpu.vram_used_mb, gpu.vram_total_mb) {
            assert!(total > 0, "GPU 显存总量异常");
            assert!(used <= total.max(1), "GPU 显存 used > total: {gpu:?}");
        }
    }
    eprintln!("battery={:?} gpu={:?}", model.battery, model.gpu);
}
