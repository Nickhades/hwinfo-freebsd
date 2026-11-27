//! 采集调度：主线程遍历 → owned 深拷贝 → 快照释放后再建模；
//! 传感器 / 网络接口走各自 C 数组接口（M2）。

pub mod net;
pub mod sensors;

use crate::error::Error;
use crate::model::{DeviceInfo, HardwareModel};
use crate::tree::{DeviceTree, OwnedDevice};

/// 采集硬件信息矩阵：设备树 + 传感器 + 网络接口。
///
/// 设备树流程严格遵循 SSOT §2.2：
/// 1. `walk()` 内部取 devinfo 快照并逐设备回调；
/// 2. 回调内只做 `OwnedDevice::clone_from()`（深拷贝，脱钩快照）；
/// 3. `walk()` 返回时快照已释放，之后才访问 owned 数据并转 `HardwareModel`。
pub fn collect(tree: &DeviceTree) -> Result<HardwareModel, Error> {
    let mut owned: Vec<OwnedDevice> = Vec::new();
    let mut clone_error: Option<Error> = None;

    tree.walk(|device| match OwnedDevice::clone_from(device) {
        Ok(copy) => {
            owned.push(copy);
            true
        }
        Err(err) => {
            clone_error = Some(err);
            false // 正常提前停止；错误在 walk 返回后统一上报
        }
    })?;

    if let Some(err) = clone_error {
        return Err(err);
    }

    let mut devices = Vec::with_capacity(owned.len());
    for owned_device in &owned {
        devices.push(DeviceInfo::from_device(&owned_device.as_device())?);
    }

    let sensor_readings = sensors::collect()?;
    let networks = net::collect()?;
    Ok(HardwareModel::new(devices, sensor_readings, networks))
}
