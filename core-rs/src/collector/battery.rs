//! 电池采集：失败/无电池返回 None，不阻塞主模型。

use crate::ffi;
use crate::model::BatteryInfo;

pub fn collect() -> Option<BatteryInfo> {
    ffi::battery::read().ok().filter(|battery| battery.present)
}
