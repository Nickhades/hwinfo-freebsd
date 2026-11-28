//! 逐核 CPU 负载（v5.4）：`kern.cp_times` 差分结果，首次采样无效。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CoreLoad {
    pub core_id: u32,
    /// None = 首次采样/回绕，UI 显示 “-”，不伪造 0%。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load_percent: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CpuLoad {
    pub cpu_count: u32,
    pub cores: Vec<CoreLoad>,
}
