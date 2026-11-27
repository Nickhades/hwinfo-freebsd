//! `Display` / `std::error::Error` 实现（与错误定义分离，保持 mod.rs 精简）。

use std::fmt;

use super::{CError, Error, ErrorCode};

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Perm => "permission denied (root required?)",
            Self::Ioctl => "ioctl failed",
            Self::NotFound => "not found",
            Self::NoMem => "out of memory",
            Self::InvalidArg => "invalid argument",
            Self::Timeout => "timeout",
            Self::Unsupported => "unsupported",
            Self::Internal => "internal error",
            Self::Unknown(raw) => return write!(f, "unknown error code {raw}"),
        };
        f.write_str(name)
    }
}

impl fmt::Display for CError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.code)?;
        if self.sys_errno != 0 {
            write!(f, " (errno {})", self.sys_errno)?;
        }
        if let Some(message) = &self.message {
            write!(f, ": {message}")?;
        }
        Ok(())
    }
}

impl std::error::Error for CError {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AbiMismatch { runtime, expected } => write!(
                f,
                "hwinfo_core ABI 不匹配：运行期 {runtime}，编译期 {expected}（请重新编译）"
            ),
            Self::C(err) => write!(f, "C 核心错误：{err}"),
            Self::NullPointer(what) => write!(f, "C 返回空指针：{what}"),
            Self::VisitorPanicked => f.write_str("遍历回调 panic（已被捕获，未跨越 FFI 边界）"),
            Self::NotFound(what) => write!(f, "not found: {what}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::C(err) => Some(err),
            _ => None,
        }
    }
}
