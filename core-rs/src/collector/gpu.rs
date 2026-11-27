//! GPU 采集：有 AMDGPU 传感器才返回 Some；用设备树补全可读名称。

use crate::ffi;
use crate::model::{DeviceInfo, GpuInfo};

pub fn collect(devices: &[DeviceInfo]) -> Option<GpuInfo> {
    let mut gpu = ffi::gpu::read().ok().flatten()?;
    if let Some(device_name) = gpu.device_name.as_deref() {
        if let Some(device) = devices
            .iter()
            .find(|device| device.name.as_deref() == Some(device_name))
        {
            if let Some(desc) = device.desc.as_deref().filter(|desc| !desc.is_empty()) {
                gpu.name = format!("{}（{}）", gpu.name, desc);
            }
        }
    }
    Some(gpu)
}
