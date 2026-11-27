//! NVMe 深度信息：Identify Controller + SMART/Health → 模型。
//!
//! C 只回传原始值；温度换算、critical_warning 位解包都在这里完成。

use std::ffi::CStr;

use core_sys::bindings;

use crate::error::{check, zero_detail, Error};
use crate::model::{NvmeControllerInfo, NvmeCriticalWarning, NvmeDevice, NvmeSmart};
use crate::tree::Device;

/// 把 C 的 NUL 结尾定长字符数组转为 String（C 侧已保证 NUL 结尾）。
fn c_char_array_to_string<const N: usize>(array: &[std::os::raw::c_char; N]) -> String {
    if array[0] == 0 {
        return String::new();
    }
    // SAFETY: 定长数组以 NUL 结尾，且数组在本次调用期间有效。
    unsafe { CStr::from_ptr(array.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}

fn read_info(device: &Device<'_>) -> Result<NvmeControllerInfo, Error> {
    // SAFETY: 结构只含整数/字符数组，全零合法。
    let mut raw: bindings::hwinfo_nvme_controller_info_t = unsafe { std::mem::zeroed() };
    let mut detail = zero_detail();
    let rc = unsafe { bindings::hwinfo_nvme_read_info(device.raw(), &mut raw, &mut detail) };
    unsafe { check(rc, &detail)? };
    Ok(NvmeControllerInfo {
        model: c_char_array_to_string(&raw.model),
        serial: c_char_array_to_string(&raw.serial),
        firmware: c_char_array_to_string(&raw.firmware),
        namespace_count: raw.namespace_count,
        namespace_id: raw.namespace_id,
        namespace_size: raw.namespace_size,
        sector_size: raw.sector_size,
    })
}

fn read_smart(device: &Device<'_>) -> Result<NvmeSmart, Error> {
    // SAFETY: 结构只含整数，全零合法。
    let mut raw: bindings::hwinfo_nvme_smart_t = unsafe { std::mem::zeroed() };
    let mut detail = zero_detail();
    let rc = unsafe { bindings::hwinfo_nvme_read_smart(device.raw(), &mut raw, &mut detail) };
    unsafe { check(rc, &detail)? };
    Ok(NvmeSmart {
        temperature_kelvin: raw.temperature_kelvin,
        temperature_celsius: f64::from(raw.temperature_kelvin) - 273.15,
        available_spare: raw.available_spare,
        available_spare_threshold: raw.available_spare_threshold,
        percentage_used: raw.percentage_used,
        critical_warning: NvmeCriticalWarning::from_raw(raw.critical_warning),
        data_units_read: raw.data_units_read,
        data_units_written: raw.data_units_written,
        host_read_commands: raw.host_read_commands,
        host_write_commands: raw.host_write_commands,
        power_cycles: raw.power_cycles,
        power_on_hours: raw.power_on_hours,
        unsafe_shutdowns: raw.unsafe_shutdowns,
        media_errors: raw.media_errors,
        warning_temp_time: raw.warning_temp_time,
        error_temp_time: raw.error_temp_time,
    })
}

/// 读取一个 NVMe 控制器的 Identify + SMART。
pub(crate) fn read(device: &Device<'_>) -> Result<NvmeDevice, Error> {
    Ok(NvmeDevice {
        controller: read_info(device)?,
        smart: read_smart(device)?,
    })
}
