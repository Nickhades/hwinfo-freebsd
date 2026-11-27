//! AMDGPU 传感器 FFI：C 扁平结构 → 模型。

use core_sys::bindings;

use crate::error::{check, zero_detail, Error};
use crate::model::GpuInfo;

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

pub(crate) fn read() -> Result<Option<GpuInfo>, Error> {
    // SAFETY: 输出结构零值合法；C 只写这个结构。
    let mut raw: bindings::hwinfo_gpu_info_t = unsafe { std::mem::zeroed() };
    let mut detail = zero_detail();
    let rc = unsafe { bindings::hwinfo_gpu_read(&mut raw, &mut detail) };
    unsafe { check(rc, &detail)? };
    if raw.present == 0 {
        return Ok(None);
    }
    Ok(Some(GpuInfo {
        name: text(&raw.name).unwrap_or_else(|| "AMD Radeon Graphics".to_owned()),
        vendor: "AMD".to_owned(),
        temp_c: (raw.has_temp != 0).then_some(raw.temp_millicelsius as f32 / 1000.0),
        load_pct: (raw.has_load != 0).then_some(raw.load_pct),
        vram_total_mb: (raw.has_vram != 0).then_some(raw.vram_total_bytes / (1024 * 1024)),
        vram_used_mb: (raw.has_vram != 0)
            .then_some(raw.vram_used_bytes.min(raw.vram_total_bytes) / (1024 * 1024)),
        sclk_mhz: (raw.has_sclk != 0).then_some(raw.sclk_mhz),
        mclk_mhz: (raw.has_mclk != 0).then_some(raw.mclk_mhz),
        device_name: text(&raw.device_name),
        note: text(&raw.note),
    }))
}
