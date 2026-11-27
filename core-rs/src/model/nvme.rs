//! NVMe 深度信息模型。
//!
//! 位解包与单位换算全部在 Rust 侧完成：C 只回传原始 uint8/uint16/u64。

use serde::{Deserialize, Serialize};

/// 精简 Controller 信息（对应 C 侧 `hwinfo_nvme_controller_info_t`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NvmeControllerInfo {
    pub model: String,
    pub serial: String,
    pub firmware: String,
    pub namespace_count: u32,
    pub namespace_id: u32,
    pub namespace_size: u64,
    pub sector_size: u32,
}

/// critical_warning 位掩码的 Rust 解包结果（原始值 + 人类可读布尔）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NvmeCriticalWarning {
    pub raw: u8,
    pub available_spare_low: bool,
    pub temperature_threshold: bool,
    pub nvm_subsystem_reliability: bool,
    pub read_only: bool,
    pub volatile_memory_backup_failed: bool,
    pub persistent_memory_read_only: bool,
}

impl NvmeCriticalWarning {
    pub fn from_raw(raw: u8) -> Self {
        Self {
            raw,
            available_spare_low: raw & 0x01 != 0,
            temperature_threshold: raw & 0x02 != 0,
            nvm_subsystem_reliability: raw & 0x04 != 0,
            read_only: raw & 0x08 != 0,
            volatile_memory_backup_failed: raw & 0x10 != 0,
            persistent_memory_read_only: raw & 0x20 != 0,
        }
    }

    /// 是否处于任何告警状态（用于 CLI 高亮）。
    pub fn any(&self) -> bool {
        self.available_spare_low
            || self.temperature_threshold
            || self.nvm_subsystem_reliability
            || self.read_only
            || self.volatile_memory_backup_failed
            || self.persistent_memory_read_only
    }
}

/// SMART/Health 数据（温度已换算为 °C；其余保留原始计数）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NvmeSmart {
    pub temperature_kelvin: u16,
    pub temperature_celsius: f64,
    pub available_spare: u8,
    pub available_spare_threshold: u8,
    pub percentage_used: u8,
    pub critical_warning: NvmeCriticalWarning,
    /// 单位：512,000 字节（NVMe 规范定义的 data unit）。
    pub data_units_read: u64,
    pub data_units_written: u64,
    pub host_read_commands: u64,
    pub host_write_commands: u64,
    pub power_cycles: u64,
    pub power_on_hours: u64,
    pub unsafe_shutdowns: u64,
    pub media_errors: u64,
    pub warning_temp_time: u32,
    pub error_temp_time: u32,
}

/// 一个 NVMe 设备的完整深度信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NvmeDevice {
    pub controller: NvmeControllerInfo,
    pub smart: NvmeSmart,
}
