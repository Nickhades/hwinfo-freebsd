//! `hwinfo_cpu_loads_t` → `CpuLoad`（定长浮点数组，无 C 分配内存）。

use core_sys::bindings;

use crate::error::{check, zero_detail, Error};
use crate::model::{CoreLoad, CpuLoad};

/// 读取一帧逐核负载；首次调用 C 侧返回全 -1（模型为 None）。
pub(crate) fn read() -> Result<CpuLoad, Error> {
    let mut raw: bindings::hwinfo_cpu_loads_t = unsafe { std::mem::zeroed() };
    let mut detail = zero_detail();
    // SAFETY: raw/detail 是有效栈变量；C 只写 out 结构，不保存指针。
    let rc = unsafe { bindings::hwinfo_cpu_loads_read(&mut raw, &mut detail) };
    unsafe { check(rc, &detail)? };

    let count = (raw.cpu_count as usize).min(raw.loads.len());
    let cores = (0..count)
        .map(|index| {
            let raw_load = raw.loads[index];
            CoreLoad {
                core_id: index as u32,
                load_percent: if raw_load < 0.0 {
                    None
                } else {
                    Some(raw_load.clamp(0.0, 100.0))
                },
            }
        })
        .collect();
    Ok(CpuLoad {
        cpu_count: count as u32,
        cores,
    })
}
