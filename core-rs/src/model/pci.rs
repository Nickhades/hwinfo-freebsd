//! PCI 深度信息模型（配置空间解析结果）。

use serde::{Deserialize, Serialize};

/// 已解码的 BAR。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PciBar {
    pub base: u64,
    pub is_io: bool,
    pub is_mem64: bool,
    pub prefetchable: bool,
}

/// PCIe Link Status（速度代号 1=Gen1 … 6=Gen6）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PciLink {
    pub speed_code: u8,
    pub width: u8,
}

impl PciLink {
    /// 人类可读速率（只做显示层解释，不参与采集）。
    pub fn generation(&self) -> &'static str {
        match self.speed_code {
            1 => "Gen1",
            2 => "Gen2",
            3 => "Gen3",
            4 => "Gen4",
            5 => "Gen5",
            6 => "Gen6",
            _ => "unknown",
        }
    }
}

/// 单个 PCI 设备的深度信息。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PciInfo {
    pub domain: u32,
    pub bus: u8,
    pub slot: u8,
    pub func: u8,
    pub revision: u8,
    pub vendor_id: u16,
    pub device_id: u16,
    /// 24-bit PCI Class Code（如 0x030000）。
    pub class_code: u32,
    /// 人类可读类名（C 侧解释层；缺失时 "Unknown PCI device"）。
    pub class_name: String,
    pub bars: Vec<PciBar>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<PciLink>,
}
