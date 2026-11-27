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

/// GEOM provider / 分区（来自 libgeom，非 root 可用）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoragePartition {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// GEOM 类：DISK / PART / LABEL。
    pub class_name: String,
    pub size_bytes: u64,
    pub sectorsize: u32,
    pub is_partition: bool,
    /// 挂在本分区下的 LABEL 名（如 gpt/efiboot0）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// 物理接口 / 总线 / 协议三层描述（best-effort，动态探测）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageInterface {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub physical: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// 判定来源：name-rule / umass-serial / umass-single / umass-ambiguous。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// 磁盘（名字来自 kern.disks，不硬编码 /dev/passX）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageDevice {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driver: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub partitions: Vec<StoragePartition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smart: Option<StorageSmart>,
    /// SMART 不可用原因（降级说明，不影响设备展示）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smart_note: Option<String>,
    /// 物理接口 / 通道 / 协议（v3.3；如 USB → USB → BOT）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interface: Option<StorageInterface>,
}
