//! 网络接口采集（M2：getifaddrs 静态信息 + if_data 统计）。

use crate::error::Error;
use crate::model::NetworkInterface;

/// 枚举网络接口（含 IP 地址与累计统计）。
pub fn collect() -> Result<Vec<NetworkInterface>, Error> {
    crate::ffi::net::enumerate()
}
