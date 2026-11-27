//! 错误类型：把 C 侧 `hwinfo_error_t` / `hwinfo_error_detail_t` 映射为 Rust `Error`。

use core_sys::bindings;
use std::ffi::CStr;

mod display;

/// C 侧错误码的 Rust 映射。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    Perm,
    Ioctl,
    NotFound,
    NoMem,
    InvalidArg,
    Timeout,
    Unsupported,
    Internal,
    Unknown(u32),
}

impl ErrorCode {
    pub(crate) fn from_raw(raw: bindings::hwinfo_error_t) -> Self {
        // 用 if 链而不是 match 常量模式：bindgen 生成的常量名是
        // `hwinfo_error_t_HWINFO_ERR_*`，直接做 match 模式会触发
        // non_upper_case_globals 告警，而本仓库门禁是 -D warnings。
        if raw == bindings::hwinfo_error_t_HWINFO_ERR_PERM {
            Self::Perm
        } else if raw == bindings::hwinfo_error_t_HWINFO_ERR_IOCTL {
            Self::Ioctl
        } else if raw == bindings::hwinfo_error_t_HWINFO_ERR_NOT_FOUND {
            Self::NotFound
        } else if raw == bindings::hwinfo_error_t_HWINFO_ERR_NOMEM {
            Self::NoMem
        } else if raw == bindings::hwinfo_error_t_HWINFO_ERR_INVALID_ARG {
            Self::InvalidArg
        } else if raw == bindings::hwinfo_error_t_HWINFO_ERR_TIMEOUT {
            Self::Timeout
        } else if raw == bindings::hwinfo_error_t_HWINFO_ERR_UNSUPPORTED {
            Self::Unsupported
        } else if raw == bindings::hwinfo_error_t_HWINFO_ERR_INTERNAL {
            Self::Internal
        } else {
            Self::Unknown(raw)
        }
    }
}

/// C 侧错误详情（message 已从静态 C 字符串复制为 Rust String）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CError {
    pub code: ErrorCode,
    pub sys_errno: i32,
    pub message: Option<String>,
}

impl CError {
    /// 读取 C 填好的错误详情。
    ///
    /// # Safety
    /// `detail` 必须指向一个由 C 侧初始化完成的错误详情；`message` 若非空必须是
    /// 有效的 NUL 结尾静态字符串。
    pub(crate) unsafe fn from_detail(detail: &bindings::hwinfo_error_detail_t) -> Self {
        let message = if detail.message.is_null() {
            None
        } else {
            // SAFETY: C 契约保证 message 非空时是有效 C 字符串。
            CStr::from_ptr(detail.message)
                .to_str()
                .ok()
                .map(str::to_owned)
        };
        Self {
            code: ErrorCode::from_raw(detail.code),
            sys_errno: detail.sys_errno,
            message,
        }
    }
}

/// 封装层统一错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// 运行期 C 库 ABI 与编译期绑定不一致。
    AbiMismatch { runtime: u32, expected: u32 },
    /// C 核心返回的错误。
    C(CError),
    /// C 返回了不应出现的空指针。
    NullPointer(&'static str),
    /// 用户回调 panic：已在下层 catch，不让 panic 跨过 FFI 边界。
    VisitorPanicked,
    /// 目标对象不存在（如按名字找不到设备）。
    NotFound(String),
}

impl Error {
    /// # Safety
    /// 与 [`CError::from_detail`] 相同。
    pub(crate) unsafe fn from_detail(detail: &bindings::hwinfo_error_detail_t) -> Self {
        Self::C(CError::from_detail(detail))
    }

    /// 是否是权限错误（非 root 跑深度采集时的正常降级信号）。
    pub fn is_perm(&self) -> bool {
        matches!(self, Self::C(err) if err.code == ErrorCode::Perm)
    }

    /// C 侧返回“硬件/内核不支持”时用于降级判断。
    pub fn is_unsupported(&self) -> bool {
        matches!(self, Self::C(err) if err.code == ErrorCode::Unsupported)
    }
}

/// 零初始化的错误详情，供输出参数使用。
pub(crate) fn zero_detail() -> bindings::hwinfo_error_detail_t {
    // SAFETY: 该结构只含整数与指针，全零是合法初始状态。
    unsafe { std::mem::zeroed() }
}

/// 把 C 返回码翻译成 `Result`；成功返回 `Ok(())`。
///
/// # Safety
/// `detail` 必须来自同一次 C 调用的输出参数。
pub(crate) unsafe fn check(
    code: bindings::hwinfo_error_t,
    detail: &bindings::hwinfo_error_detail_t,
) -> Result<(), Error> {
    if code == bindings::hwinfo_error_t_HWINFO_OK {
        Ok(())
    } else {
        Err(Error::from_detail(detail))
    }
}
