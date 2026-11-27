//! 传感器数据模型（与具体 sysctl 实现解耦，未来 ACPI/其它来源可复用）。

use serde::{Deserialize, Serialize};
use std::fmt;

/// 传感器类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SensorKind {
    Temperature,
    Fan,
    Voltage,
    Frequency,
    Other,
}

impl SensorKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Temperature => "temperature",
            Self::Fan => "fan",
            Self::Voltage => "voltage",
            Self::Frequency => "frequency",
            Self::Other => "other",
        }
    }
}

impl fmt::Display for SensorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 一条传感器读数（字段全部 owned）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SensorReading {
    /// sysctl 全名，如 `dev.cpu.0.temperature`。
    pub name: String,
    /// sysctl OIDDESCR 描述；为空时为 None。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub kind: SensorKind,
    pub value: f64,
    /// `C` / `RPM` / `V`；未知为 None。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}
