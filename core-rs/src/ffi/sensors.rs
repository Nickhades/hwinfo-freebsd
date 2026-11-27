//! 传感器：C 数组 → `Vec<SensorReading>`。
//!
//! 所有权模型：
//! 1. `hwinfo_sensors_enumerate` 返回 C malloc 的数组（字符串也归数组所有）；
//! 2. `SensorArray` 用 RAII 持有该数组，`Drop` 时调 `hwinfo_sensors_free`；
//! 3. 转换时把所有字段 copy 成 Rust `String`，之后即可丢弃 C 数组。

use core_sys::bindings;

use crate::error::{check, zero_detail, Error};
use crate::model::{SensorKind, SensorReading};
use crate::util::str as cstr;

/// C 传感器数组的 RAII 句柄。
struct SensorArray {
    items: *mut bindings::hwinfo_sensor_t,
    count: usize,
}

impl SensorArray {
    fn enumerate() -> Result<Self, Error> {
        let mut items: *mut bindings::hwinfo_sensor_t = std::ptr::null_mut();
        let mut count: usize = 0;
        let mut detail = zero_detail();
        // SAFETY: 输出参数为有效局部变量；成功后 items/count 由 C 分配。
        let rc = unsafe { bindings::hwinfo_sensors_enumerate(&mut items, &mut count, &mut detail) };
        unsafe { check(rc, &detail)? };
        Ok(Self { items, count })
    }

    fn as_slice(&self) -> &[bindings::hwinfo_sensor_t] {
        if self.items.is_null() || self.count == 0 {
            return &[];
        }
        // SAFETY: C 分配了 count 个元素，且在 Drop 之前保持有效。
        unsafe { std::slice::from_raw_parts(self.items, self.count) }
    }
}

impl Drop for SensorArray {
    fn drop(&mut self) {
        // SAFETY: 唯一释放点；空数组也允许（C 侧对 NULL 判空）。
        unsafe { bindings::hwinfo_sensors_free(self.items, self.count) };
    }
}

fn kind_from_raw(raw: bindings::hwinfo_sensor_kind_t) -> SensorKind {
    if raw == bindings::hwinfo_sensor_kind_t_HWINFO_SENSOR_TEMPERATURE {
        SensorKind::Temperature
    } else if raw == bindings::hwinfo_sensor_kind_t_HWINFO_SENSOR_FAN {
        SensorKind::Fan
    } else if raw == bindings::hwinfo_sensor_kind_t_HWINFO_SENSOR_VOLTAGE {
        SensorKind::Voltage
    } else if raw == bindings::hwinfo_sensor_kind_t_HWINFO_SENSOR_FREQUENCY {
        SensorKind::Frequency
    } else {
        SensorKind::Other
    }
}

/// 枚举全部传感器并转换为 owned 模型。
pub(crate) fn enumerate() -> Result<Vec<SensorReading>, Error> {
    let array = SensorArray::enumerate()?;
    let mut readings = Vec::with_capacity(array.count);
    for item in array.as_slice() {
        // SAFETY: 字符串由 C 列表持有，array 存活期间有效；立即 copy 成 String。
        let name = unsafe { cstr::borrowed(item.name) }
            .unwrap_or_default()
            .to_owned();
        if name.is_empty() {
            continue;
        }
        let label = unsafe { cstr::borrowed(item.label) }.map(str::to_owned);
        let unit = unsafe { cstr::borrowed(item.unit) }
            .filter(|unit| !unit.is_empty())
            .map(str::to_owned);
        readings.push(SensorReading {
            name,
            label,
            kind: kind_from_raw(item.kind),
            value: item.value,
            unit,
        });
    }
    Ok(readings)
}
