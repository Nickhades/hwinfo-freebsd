//! 传感器采集（M2：sysctl 动态枚举，非 root 可用）。

use crate::error::Error;
use crate::model::SensorReading;

/// 枚举全部传感器读数。
pub fn collect() -> Result<Vec<SensorReading>, Error> {
    crate::ffi::sensors::enumerate()
}
