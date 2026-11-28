//! 逐核负载采集（1s 调用；C 侧维护上次 tick 快照）。

use crate::error::Error;
use crate::model::CpuLoad;

pub fn collect() -> Result<CpuLoad, Error> {
    crate::ffi::cpu_load::read()
}
