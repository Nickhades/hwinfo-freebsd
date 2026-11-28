//! 数据模型（serde 可序列化；不依赖 collector，可独立序列化）。

mod battery;
mod cpu;
mod cpu_load;
mod depth;
mod device;
mod gpu;
mod net;
mod nvme;
mod pci;
mod sensor;
mod smbios;
mod storage;
mod usb;

pub use battery::BatteryInfo;
pub use cpu::{CpuCache, CpuInfo};
pub use cpu_load::{CoreLoad, CpuLoad};
pub use depth::Depth;
pub use device::{DeviceClass, DeviceInfo};
pub use gpu::GpuInfo;
pub use net::{IpFamily, NetworkAddress, NetworkInterface, NetworkStats};
pub use nvme::{NvmeControllerInfo, NvmeCriticalWarning, NvmeDevice, NvmeSmart};
pub use pci::{PciBar, PciInfo, PciLink};
pub use sensor::{SensorKind, SensorReading};
pub use smbios::{SmbiosBios, SmbiosBoard, SmbiosInfo, SmbiosMemory, SmbiosSystem};
pub use storage::{StorageDevice, StorageInterface, StoragePartition, StorageSmart};
pub use usb::UsbDevice;

use serde::{Deserialize, Serialize};

/// 一次采集得到的硬件属性矩阵。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HardwareModel {
    /// 模型结构版本（与 FFI ABI 版本独立）。
    pub schema_version: u32,
    /// CPUID 深度信息（v2.1；CPU0/物理包）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu: Option<CpuInfo>,
    /// 逐核 CPU 负载（首次采样为 None）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_loads: Option<CpuLoad>,
    /// ACPI 电池（v3.5；笔记本无电池时 None）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery: Option<BatteryInfo>,
    /// AMDGPU 实时传感器（v3.5）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu: Option<GpuInfo>,
    /// NVIDIA 传感器（v3.5；无驱动时仅占位，不伪造数值）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nvidia: Option<GpuInfo>,
    /// SMBIOS 面板（主板 / BIOS / 系统 / 内存条）；CLI 中位于最前。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smbios: Option<SmbiosInfo>,
    pub devices: Vec<DeviceInfo>,
    pub sensors: Vec<SensorReading>,
    pub networks: Vec<NetworkInterface>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub usb_devices: Vec<UsbDevice>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub storage: Vec<StorageDevice>,
}

impl HardwareModel {
    pub const SCHEMA_VERSION: u32 = 2;

    pub fn new(
        smbios: Option<SmbiosInfo>,
        devices: Vec<DeviceInfo>,
        sensors: Vec<SensorReading>,
        networks: Vec<NetworkInterface>,
        usb_devices: Vec<UsbDevice>,
        storage: Vec<StorageDevice>,
    ) -> Self {
        Self {
            schema_version: Self::SCHEMA_VERSION,
            cpu: None,
            cpu_loads: None,
            battery: None,
            gpu: None,
            nvidia: None,
            smbios,
            devices,
            sensors,
            networks,
            usb_devices,
            storage,
        }
    }

    pub fn len(&self) -> usize {
        self.devices.len()
    }

    pub fn is_empty(&self) -> bool {
        self.devices.is_empty()
    }

    /// 指定分类的设备计数。
    pub fn count(&self, class: DeviceClass) -> usize {
        self.devices
            .iter()
            .filter(|device| device.class == class)
            .count()
    }

    /// 指定类型的传感器计数。
    pub fn count_sensors(&self, kind: SensorKind) -> usize {
        self.sensors
            .iter()
            .filter(|sensor| sensor.kind == kind)
            .count()
    }
}
