//! ACPI 电池模型（v3.5）：容量统一为 mWh，健康度来自 _BIX。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatteryInfo {
    pub present: bool,
    pub charging: bool,
    pub critical: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_percent: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capacity_percent: Option<f32>,
    pub design_mwh: u32,
    pub last_full_mwh: u32,
    pub remaining_mwh: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cycle_count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design_voltage_mv: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub present_voltage_mv: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_mw: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serial: Option<String>,
}
