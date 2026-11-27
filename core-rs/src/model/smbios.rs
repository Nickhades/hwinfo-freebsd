//! SMBIOS 数据模型（主板 / BIOS / 系统 / 内存条）。
//!
//! 字段来自 C 侧扁平结构；空串在 Rust 侧统一映射为 `None`。

use serde::{Deserialize, Serialize};

/// Type 0：BIOS。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmbiosBios {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
}

/// Type 1：系统。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmbiosSystem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manufacturer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serial: Option<String>,
}

/// Type 2：主板。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmbiosBoard {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manufacturer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
}

/// 单根内存条 / 槽位（Type 17）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmbiosMemory {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locator: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manufacturer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serial: Option<String>,
    pub size_bytes: u64,
    pub speed_mts: u32,
    /// SMBIOS Memory Type 原始值（0x1A=DDR4、0x22=DDR5 …）。
    pub memory_type_raw: u16,
    pub installed: bool,
}

impl SmbiosMemory {
    /// 人类可读内存类型（解释层，不参与采集）。
    pub fn type_name(&self) -> &'static str {
        match self.memory_type_raw {
            0x01 => "Other",
            0x02 => "Unknown",
            0x03 => "DRAM",
            0x0F => "SDRAM",
            0x12 => "DDR",
            0x13 => "DDR2",
            0x18 => "DDR3",
            0x1A => "DDR4",
            0x22 => "DDR5",
            0x23 => "LPDDR5",
            _ => "Unsupported",
        }
    }
}

/// SMBIOS 顶层信息。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmbiosInfo {
    pub bios: SmbiosBios,
    pub system: SmbiosSystem,
    pub board: SmbiosBoard,
    /// 表版本（如 3.4）。
    pub table_major: u8,
    pub table_minor: u8,
    /// entry point 版本：2 或 3；0 表示未定位。
    pub entry_point_type: u8,
    /// 是否完成 `/dev/mem` 全表解析（root）。
    pub full_parsed: bool,
    pub memory: Vec<SmbiosMemory>,
    /// 降级说明（如“全表解析需要 root”）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}
