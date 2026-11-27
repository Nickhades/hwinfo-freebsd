//! SMBIOS 采集（M5：kenv 摘要 + /dev/mem 全表）。

use crate::error::Error;
use crate::model::SmbiosInfo;

/// 读取 SMBIOS。非 root 时返回仅含 kenv 摘要的 [`SmbiosInfo`]（带 note），
/// 不视为错误；只有完全没有 SMBIOS 数据时才返回 `Ok(None)`。
pub fn collect() -> Result<Option<SmbiosInfo>, Error> {
    match crate::ffi::smbios::read() {
        Ok(info) => Ok(Some(info)),
        Err(err) if err.is_perm() => Ok(None),
        Err(_) => Ok(None),
    }
}
