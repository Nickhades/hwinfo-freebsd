//! USB 设备模型。
//!
//! C 侧只回传描述符原始字段与定长字符串；"Unknown USB Device" 兜底在 Rust 侧完成。

use serde::{Deserialize, Serialize};

/// 单个 USB 设备。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsbDevice {
    pub bus: u8,
    pub address: u8,
    pub vendor_id: u16,
    pub product_id: u16,
    pub class_code: u8,
    pub subclass: u8,
    pub protocol: u8,
    /// LIBUSB20_SPEED_* 原始值（1=Low … 6=Super+）。
    pub speed: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manufacturer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serial: Option<String>,
}

impl UsbDevice {
    /// 展示名：优先 product，其次 manufacturer，最后兜底（绝不返回空串）。
    pub fn display_name(&self) -> String {
        self.product
            .clone()
            .or_else(|| self.manufacturer.clone())
            .unwrap_or_else(|| "Unknown USB Device".to_owned())
    }

    /// `vvvv:pppp`（GUI 里作为副标题）。
    pub fn vendor_product(&self) -> String {
        format!("{:04x}:{:04x}", self.vendor_id, self.product_id)
    }

    /// 人类可读速率。
    pub fn speed_name(&self) -> &'static str {
        match self.speed {
            1 => "Low (1.5Mbps)",
            2 => "Full (12Mbps)",
            3 => "High (480Mbps)",
            4 => "Variable",
            5 => "Super (5Gbps)",
            6 => "Super+ (10Gbps+)",
            _ => "Unknown",
        }
    }

    /// 是否为 hub（class 09）。
    pub fn is_hub(&self) -> bool {
        self.class_code == 0x09
    }
}
