//! 网络接口数据模型。
//!
//! C 侧已经把 `getifaddrs`/`sockaddr` 全部解析成扁平结构，Rust 只处理字符串与数值。

use serde::{Deserialize, Serialize};

/// IP 地址族。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IpFamily {
    #[serde(rename = "v4")]
    V4,
    #[serde(rename = "v6")]
    V6,
}

impl IpFamily {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::V4 => "v4",
            Self::V6 => "v6",
        }
    }
}

/// 单条 IP 地址。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkAddress {
    pub address: String,
    pub family: IpFamily,
    pub prefix_len: u8,
}

/// 累计收发统计（来自 getifaddrs 的 `struct if_data`）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkStats {
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub rx_packets: u64,
    pub tx_packets: u64,
    pub rx_errors: u64,
    pub tx_errors: u64,
}

/// 一个网络接口：静态信息 + 统计 + 地址列表。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkInterface {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mac: Option<String>,
    pub mtu: u32,
    pub up: bool,
    pub running: bool,
    pub stats: NetworkStats,
    pub addresses: Vec<NetworkAddress>,
}
