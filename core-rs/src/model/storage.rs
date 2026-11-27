//! 存储设备与 ATA/SAT SMART 模型（M7）。

use serde::{Deserialize, Serialize};

/// ATA SMART 属性（未读到的字段为 `None`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageSmart {
    pub supported: bool,
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature_celsius: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_on_hours: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reallocated_sectors: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_sectors: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uncorrectable_sectors: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crc_errors: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wear_leveling: Option<u32>,
}

/// 磁盘（名字来自 devinfo，不硬编码 /dev/passX）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageDevice {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driver: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smart: Option<StorageSmart>,
    /// SMART 不可用原因（降级说明，不影响设备展示）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smart_note: Option<String>,
}
