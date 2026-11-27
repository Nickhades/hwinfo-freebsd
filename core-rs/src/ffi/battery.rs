//! ACPI 电池 FFI：C 扁平结构 → 模型。

use core_sys::bindings;

use crate::error::{check, zero_detail, Error};
use crate::model::BatteryInfo;

fn text<const N: usize>(array: &[std::os::raw::c_char; N]) -> Option<String> {
    if array[0] == 0 {
        return None;
    }
    // SAFETY: C 侧保证 NUL 结尾。
    let value = unsafe { std::ffi::CStr::from_ptr(array.as_ptr()) }
        .to_string_lossy()
        .trim()
        .to_owned();
    (!value.is_empty()).then_some(value)
}

pub(crate) fn read() -> Result<BatteryInfo, Error> {
    // SAFETY: 输出结构零值合法；C 只写这个结构。
    let mut raw: bindings::hwinfo_battery_info_t = unsafe { std::mem::zeroed() };
    let mut detail = zero_detail();
    let rc = unsafe { bindings::hwinfo_battery_read(&mut raw, &mut detail) };
    unsafe { check(rc, &detail)? };
    Ok(BatteryInfo {
        present: raw.present != 0,
        charging: raw.charging != 0,
        critical: raw.critical != 0,
        health_percent: (raw.has_health != 0 && raw.design_mwh > 0)
            .then_some(raw.last_full_mwh as f32 * 100.0 / raw.design_mwh as f32),
        capacity_percent: (raw.present != 0 && raw.last_full_mwh > 0)
            .then_some(raw.remaining_mwh as f32 * 100.0 / raw.last_full_mwh as f32),
        design_mwh: raw.design_mwh,
        last_full_mwh: raw.last_full_mwh,
        remaining_mwh: raw.remaining_mwh,
        cycle_count: (raw.has_cycles != 0).then_some(raw.cycle_count),
        design_voltage_mv: (raw.design_voltage_mv != 0).then_some(raw.design_voltage_mv),
        present_voltage_mv: (raw.present_voltage_mv != 0 && raw.present_voltage_mv != u32::MAX)
            .then_some(raw.present_voltage_mv),
        rate_mw: (raw.rate_mw >= 0).then_some(raw.rate_mw),
        model: text(&raw.model),
        serial: text(&raw.serial),
    })
}
