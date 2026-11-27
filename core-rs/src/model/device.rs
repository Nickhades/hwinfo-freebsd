//! 单设备的数据模型（字段全部 owned，可序列化、可跨线程）。

use serde::{Deserialize, Serialize};
use std::fmt;

use crate::error::Error;
use crate::tree::Device;
use crate::tree::DeviceClass as TreeDeviceClass;

use super::{Depth, NvmeDevice, PciInfo, UsbDevice};

/// 设备分类（serde 版本；与 `tree::DeviceClass` 一一对应）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceClass {
    Unknown,
    Pci,
    Usb,
    Cpu,
    Storage,
}

impl DeviceClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Pci => "pci",
            Self::Usb => "usb",
            Self::Cpu => "cpu",
            Self::Storage => "storage",
        }
    }
}

impl From<TreeDeviceClass> for DeviceClass {
    fn from(class: TreeDeviceClass) -> Self {
        match class {
            TreeDeviceClass::Unknown => Self::Unknown,
            TreeDeviceClass::Pci => Self::Pci,
            TreeDeviceClass::Usb => Self::Usb,
            TreeDeviceClass::Cpu => Self::Cpu,
            TreeDeviceClass::Storage => Self::Storage,
        }
    }
}

impl fmt::Display for DeviceClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 单设备信息。
///
/// 注意：C 侧空串/缺失统一映射为 `None`（见 `util::str`），而非 `Some("")`。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driver: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pnpinfo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    pub class: DeviceClass,
    /// 24-bit PCI Class Code（仅 PCI 设备）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pci_class_code: Option<u32>,
    /// PCI 深度信息（配置空间 BAR / PCIe Link；需要 root）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pci: Option<PciInfo>,
    /// NVMe 深度信息（Identify + SMART；需要 root）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nvme: Option<NvmeDevice>,
    /// 与设备树节点交叉匹配到的 USB 描述符（M7；仅 USB 设备，best-effort）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usb: Option<UsbDevice>,
    /// 本次遍历内的父设备序号（根节点 None）；GUI 用于重建总线树。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<u32>,
    /// 遍历树深度（根子节点 0）。
    pub tree_depth: u32,
    /// 深度采集降级说明（如“需要 root 权限”）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth_note: Option<String>,
    pub depth: Depth,
}

impl DeviceInfo {
    /// 从 C 借用视图构造 owned 模型（拷贝所有字符串）。
    pub fn from_device(device: &Device<'_>) -> Result<Self, Error> {
        let class = device.class();
        let pci_class_code = if class == TreeDeviceClass::Pci {
            device.pci_class_code().ok()
        } else {
            None
        };
        Ok(Self {
            name: device.name().map(str::to_owned),
            driver: device.driver().map(str::to_owned),
            desc: device.desc().map(str::to_owned),
            pnpinfo: device.pnpinfo().map(str::to_owned),
            location: device.location().map(str::to_owned),
            class: class.into(),
            pci_class_code,
            pci: None,
            nvme: None,
            usb: None,
            parent: device.parent_index().map(|index| index as u32),
            tree_depth: device.depth(),
            depth_note: None,
            depth: Depth::Tree,
        })
    }
}
