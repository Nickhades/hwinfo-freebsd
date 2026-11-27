//! CPU 深度 FFI：从 cpuctl 读取已加载微码 revision（root）。

use core_sys::bindings;

use crate::error::zero_detail;

/// 读取 MSR 0x8B 微码 revision；无权限/不支持时返回 None（不视为致命错误）。
pub(crate) fn microcode() -> Option<u32> {
    let mut revision: u32 = 0;
    let mut detail = zero_detail();
    // SAFETY: 输出参数为有效局部变量；C 只写一个 u32，不持有指针。
    let rc = unsafe { bindings::hwinfo_cpu_microcode(&mut revision, &mut detail) };
    (rc == bindings::hwinfo_error_t_HWINFO_OK).then_some(revision)
}
