//! 采集调度：主线程遍历 → owned 深拷贝 → 快照释放后再建模。
//!
//! 深度采集（NVMe/PCI/SMBIOS 等）在后续里程碑接入，当前只产出 `Depth::Tree`。

use crate::error::Error;
use crate::model::{DeviceInfo, HardwareModel};
use crate::tree::{DeviceTree, OwnedDevice};

/// 采集整棵设备树的基础信息。
///
/// 流程严格遵循 SSOT §2.2：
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
    Ok(HardwareModel::new(devices))
}
