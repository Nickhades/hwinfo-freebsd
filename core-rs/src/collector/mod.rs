//! 采集调度：主线程遍历 → owned 深拷贝 → 快照释放后再建模；
//! 传感器 / 网络接口走各自 C 数组接口（M2）；
//! PCI 配置空间 / NVMe SMART 走深度采集（M3，需要 root，失败只降级不报错）。

pub mod net;
pub mod sensors;
pub mod smbios;

use crate::error::Error;
use crate::ffi;
use crate::model::{Depth, DeviceInfo, HardwareModel};
use crate::tree::{DeviceClass, DeviceTree, OwnedDevice};

/// 深度采集失败时的友好提示；返回 None 表示无提示。
fn degrade_note(err: &Error, what: &str) -> Option<String> {
    if err.is_perm() {
        Some(format!("{what}需要 root 权限（sudo 运行时可见）"))
    } else {
        Some(format!("{what}深度采集失败"))
    }
}

/// 采集硬件信息矩阵：设备树 + 传感器 + 网络接口 + 深度信息。
///
/// 设备树流程严格遵循 SSOT §2.2：
/// 1. `walk()` 内部取 devinfo 快照并逐设备回调；
/// 2. 回调内只做 `OwnedDevice::clone_from()`（深拷贝，脱钩快照）；
/// 3. `walk()` 返回时快照已释放，之后才访问 owned 数据并转 `HardwareModel`。
///
/// 深度采集（M3）只对 owned 设备操作，绝不触碰 devinfo 句柄；失败按
/// depth_note 降级（典型：非 root），不中断整个采集。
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

    collect_deep(&owned, &mut devices);

    let sensor_readings = sensors::collect()?;
    let networks = net::collect()?;
    let smbios = smbios::collect()?;
    Ok(HardwareModel::new(
        smbios,
        devices,
        sensor_readings,
        networks,
    ))
}

/// PCI / NVMe 深度采集（M3）。
fn collect_deep(owned: &[OwnedDevice], devices: &mut [DeviceInfo]) {
    for (index, owned_device) in owned.iter().enumerate() {
        let device = owned_device.as_device();
        if device.class() != DeviceClass::Pci {
            continue;
        }

        match ffi::pci::info(&device) {
            Ok(info) => {
                devices[index].pci = Some(info);
                devices[index].depth = Depth::Full;
            }
            Err(err) => {
                devices[index].depth_note = degrade_note(&err, "读取 PCI 配置空间");
            }
        }

        // PCI class 0x0108 = NVM Express controller（Base 0x01 / SubClass 0x08）
        let is_nvme = devices[index]
            .pci_class_code
            .is_some_and(|code| (code >> 8) == 0x0108);
        if !is_nvme {
            continue;
        }
        match ffi::nvme::read(&device) {
            Ok(nvme) => {
                devices[index].nvme = Some(nvme);
                devices[index].depth = Depth::Full;
                devices[index].depth_note = None;
            }
            Err(err) => {
                devices[index].depth_note = degrade_note(&err, "读取 NVMe SMART");
            }
        }
    }
}
