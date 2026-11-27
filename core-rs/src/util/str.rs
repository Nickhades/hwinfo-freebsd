//! `hwinfo_str_t` → `&str` 的**唯一** unsafe 转换点。
//!
//! 生命周期契约（本层最容易踩的坑）：
//! - C 侧字符串只在「产生它的作用域」内有效：回调内 = 本次回调；
//!   owned 设备 = 直到 `hwinfo_device_free`；
//! - 返回的 `&'a str` 的 `'a` 由调用方通过 `Device<'a>` 的生命周期参数担保，
//!   这是 `unsafe fn` 的前提，而不是由本函数自行证明；
//! - 想跨作用域/跨线程保留内容，必须 `OwnedDevice::clone_from()` 或显式 `to_owned()`。

use core_sys::bindings;

/// 把 C 借用字符串转成 Rust 字符串切片（零拷贝）。
///
/// 语义：
/// - `data == NULL` 或 `len == 0` → `None`（空串与缺失统一为 `None`，**不 panic**）；
/// - 非法 UTF-8 → `None`（不做 lossy 回退，**不 panic**）；
/// - 否则返回借用切片。
///
/// # Safety
/// 调用方必须保证 `raw.data` 在返回引用的生命周期内有效且可读 `raw.len` 字节。
pub(crate) unsafe fn borrowed<'a>(raw: bindings::hwinfo_str_t) -> Option<&'a str> {
    if raw.data.is_null() || raw.len == 0 {
        return None;
    }
    // SAFETY: 调用方担保 (data, len) 有效；C 契约保证 data 不以 NUL 结尾。
    let bytes = std::slice::from_raw_parts(raw.data.cast::<u8>(), raw.len);
    // 非法 UTF-8 属于异常数据，返回 None 而不是 panic。
    std::str::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_null_are_none() {
        let null_raw = bindings::hwinfo_str_t {
            data: std::ptr::null(),
            len: 0,
        };
        assert!(unsafe { borrowed(null_raw) }.is_none());

        let empty = b"";
        let empty_raw = bindings::hwinfo_str_t {
            data: empty.as_ptr().cast(),
            len: 0,
        };
        assert!(unsafe { borrowed(empty_raw) }.is_none());
    }

    #[test]
    fn valid_string_is_borrowed() {
        let text = b"pci0:2:0:0";
        let raw = bindings::hwinfo_str_t {
            data: text.as_ptr().cast(),
            len: text.len(),
        };
        assert_eq!(unsafe { borrowed(raw) }, Some("pci0:2:0:0"));
    }

    #[test]
    fn invalid_utf8_is_none_not_panic() {
        let bytes = [0xffu8, 0xfe];
        let raw = bindings::hwinfo_str_t {
            data: bytes.as_ptr().cast(),
            len: bytes.len(),
        };
        assert!(unsafe { borrowed(raw) }.is_none());
    }
}
