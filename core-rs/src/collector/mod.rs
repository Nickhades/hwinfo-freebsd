//! 采集调度：主线程遍历 → owned 深拷贝 → 快照释放后再建模；
//! 传感器 / 网络接口走各自 C 数组接口（M2）；
//! PCI 配置空间 / NVMe SMART 走深度采集（M3，需要 root，失败只降级不报错）。

pub mod battery;
pub mod cpu;
pub mod cpu_load;
pub mod gpu;
pub mod net;
pub mod sensors;
pub mod smbios;
pub mod storage;
pub mod usb;

use crate::error::Error;
use crate::ffi;
use crate::i18n::tr;
use crate::model::{Depth, DeviceInfo, HardwareModel, NvmeDevice, PciInfo};
use crate::tree::{DeviceClass, DeviceTree, OwnedDevice};

/// 深度采集失败时的友好提示；返回 None 表示无提示。
fn degrade_note(err: &Error, zh_what: &'static str, en_what: &'static str) -> Option<String> {
    let what = tr(zh_what, en_what);
    if err.is_perm() {
        Some(format!(
            "{} {}",
            what,
            tr(
                "需要 root 权限（sudo 运行时可见）",
                "requires root (run with sudo)"
            )
        ))
    } else {
        Some(format!(
            "{} {}",
            what,
            tr("深度采集失败", "deep collection failed")
        ))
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
    collect_impl(tree, true)
}

/// 只采集基础信息（不含 PCI/NVMe 深度），供 GUI 首屏快速渲染。
pub fn collect_base(tree: &DeviceTree) -> Result<HardwareModel, Error> {
    collect_impl(tree, false)
}

/// 单设备深度采集结果（GUI 点击设备后懒加载）。
#[derive(Debug, Clone, Default)]
pub struct DeviceDeep {
    pub pci: Option<PciInfo>,
    pub nvme: Option<NvmeDevice>,
    pub note: Option<String>,
    pub depth: Depth,
}

fn collect_impl(tree: &DeviceTree, deep: bool) -> Result<HardwareModel, Error> {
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

    if deep {
        collect_deep(&owned, &mut devices);
    }

    let sensor_readings = sensors::collect()?;
    let networks = net::collect()?;
    let smbios = smbios::collect()?;
    let usb_devices = usb::collect()?;
    usb::match_to_devices(&mut devices, &usb_devices);
    let storage = storage::collect();
    let cpu_info = cpu::collect();
    let battery = battery::collect();
    let gpu = gpu::collect(&devices);
    let nvidia = gpu::collect_nvidia(&devices);
    let mut model = HardwareModel::new(
        smbios,
        devices,
        sensor_readings,
        networks,
        usb_devices,
        storage,
    );
    model.cpu = cpu_info;
    model.cpu_loads = cpu_load::collect().ok();
    model.battery = battery;
    model.gpu = gpu;
    model.nvidia = nvidia;
    Ok(model)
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
                devices[index].depth_note =
                    degrade_note(&err, "读取 PCI 配置空间", "reading PCI config space");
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
                devices[index].depth_note =
                    degrade_note(&err, "读取 NVMe SMART", "reading NVMe SMART");
            }
        }
    }
}

/// 按设备名做一次深度采集（GUI 用；会重新遍历设备树，绝不持有跨线程句柄）。
///
/// 非 root 时返回的 `note` 为友好降级提示；设备不存在返回 [`Error::NotFound`]。
pub fn collect_device_deep(name: &str) -> Result<DeviceDeep, Error> {
    let tree = DeviceTree::new()?;
    let mut target: Option<OwnedDevice> = None;
    let mut clone_error: Option<Error> = None;

    tree.walk(|device| {
        let matches = device.name().is_some_and(|device_name| device_name == name);
        if !matches {
            return true;
        }
        match OwnedDevice::clone_from(device) {
            Ok(copy) => target = Some(copy),
            Err(err) => clone_error = Some(err),
        }
        false // 找到目标即停止遍历
    })?;
    if let Some(err) = clone_error {
        return Err(err);
    }
    let owned = target.ok_or_else(|| Error::NotFound(format!("device '{name}'")))?;
    let device = owned.as_device();

    let mut result = DeviceDeep::default();
    if device.class() != DeviceClass::Pci {
        return Ok(result);
    }
    match ffi::pci::info(&device) {
        Ok(info) => {
            result.pci = Some(info);
            result.depth = Depth::Full;
        }
        Err(err) => {
            result.note = degrade_note(&err, "读取 PCI 配置空间", "reading PCI config space");
        }
    }
    let is_nvme = result
        .pci
        .as_ref()
        .is_some_and(|pci| (pci.class_code >> 8) == 0x0108)
        || name.starts_with("nvme");
    if is_nvme {
        match ffi::nvme::read(&device) {
            Ok(nvme) => {
                result.nvme = Some(nvme);
                result.depth = Depth::Full;
                result.note = None;
            }
            Err(err) => {
                result.note = degrade_note(&err, "读取 NVMe SMART", "reading NVMe SMART");
            }
        }
    }
    Ok(result)
}
