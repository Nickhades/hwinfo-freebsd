//! `OwnedDevice`：C 侧深拷贝设备的 RAII 封装。

use std::fmt;
use std::ptr::NonNull;

use core_sys::bindings;

use crate::error::{zero_detail, Error};

use super::device::Device;

/// C 侧 `hwinfo_device_clone()` 得到的 owned 设备。
///
/// - 完全独立于 devinfo 快照：`devinfo_free()` 之后依然可用，可跨线程移动；
/// - `unsafe impl Send`：C 侧 clone 是逐字段 strdup 的独立堆内存，所有权唯一；
/// - **不实现 `Sync`**：同一句柄不允许多线程并发访问（C 侧无锁）；
/// - `Drop` 是唯一释放点（调 C 侧 `hwinfo_device_free`）。
pub struct OwnedDevice {
    raw: NonNull<bindings::hwinfo_device_t>,
}

// SAFETY: 见类型文档。owned 句柄是完整深拷贝，不引用 devinfo 快照或任何线程局部状态；
// 单独移动所有权（而非共享）在 C API 契约下是安全的。
unsafe impl Send for OwnedDevice {}

impl OwnedDevice {
    /// 从借用视图深拷贝一个 owned 设备。
    pub fn clone_from(dev: &Device<'_>) -> Result<Self, Error> {
        let mut detail = zero_detail();
        // SAFETY: dev 有效；clone 成功时返回独立 owned 对象，失败时填 detail。
        let raw = unsafe { bindings::hwinfo_device_clone(dev.raw(), &mut detail) };
        let Some(raw) = NonNull::new(raw) else {
            // SAFETY: detail 来自同一次调用。
            return Err(unsafe { Error::from_detail(&detail) });
        };
        Ok(Self { raw })
    }

    /// 以借用视图访问 owned 设备；返回的 `Device<'_>` 生命周期绑定 `&self`。
    pub fn as_device(&self) -> Device<'_> {
        // SAFETY: raw 由 clone 得到，在 &self 借用期间有效。
        unsafe { Device::from_raw(self.raw.as_ptr()) }
    }
}

impl fmt::Debug for OwnedDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OwnedDevice")
            .field("device", &self.as_device())
            .finish()
    }
}

impl Drop for OwnedDevice {
    fn drop(&mut self) {
        // SAFETY: 唯一释放点，句柄由 clone 得到且只释放一次。
        unsafe { bindings::hwinfo_device_free(self.raw.as_ptr()) };
    }
}
