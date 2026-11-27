//! CPUID 深度信息模型（v2.1）：厂商/品牌/家族/步进/微码/频率/指令集/缓存。
//!
//! 全部字段来自运行期 CPUID，不做型号表硬编码；`features` 只是可读解释层。

use serde::{Deserialize, Serialize};

/// 一级/二级/三级缓存描述（按 CPUID 子叶动态枚举）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CpuCache {
    pub level: u8,
    /// Data / Instruction / Unified。
    pub kind: String,
    pub size_bytes: u64,
    pub line_size: u32,
    pub ways: u32,
    pub shared_by: u32,
}

/// 一颗物理包的 CPUID 信息；多路系统当前取 CPU0。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CpuInfo {
    pub vendor: String,
    pub brand: String,
    pub family: u8,
    pub model: u8,
    pub stepping: u8,
    /// cpuctl MSR 0x8B 当前加载的微码 revision；非 root 为 None。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub microcode: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_mhz: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mhz: Option<u16>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub caches: Vec<CpuCache>,
}
