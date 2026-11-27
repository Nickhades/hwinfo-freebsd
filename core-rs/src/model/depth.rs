//! 采集深度（降级策略，SSOT §2.3）。

use serde::{Deserialize, Serialize};
use std::fmt;

/// 设备信息的完整程度。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Depth {
    /// 仅 libdevinfo 基础信息（非 root 或深度采集未执行）。
    #[default]
    Tree,
    /// 补充了 sysctl 属性（传感器/网络等）。
    Sysctl,
    /// root 下专项深度采集完成（NVMe/PCI/SMBIOS 等）。
    Full,
}

impl Depth {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tree => "tree",
            Self::Sysctl => "sysctl",
            Self::Full => "full",
        }
    }
}

impl fmt::Display for Depth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
