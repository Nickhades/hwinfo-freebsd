//! 设备借用视图 `Device<'a>` 与分类枚举。

use std::fmt;
use std::marker::PhantomData;

use core_sys::bindings;

use crate::error::{check, zero_detail, Error};
use crate::util::str as cstr;

/// 设备分类（解释层结果，由 C 侧从 libdevinfo 字段推断）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeviceClass {
    Unknown,
    Pci,
    Usb,
    Cpu,
    Storage,
}

impl DeviceClass {
    pub(crate) fn from_raw(raw: bindings::hwinfo_dev_class_t) -> Self {
        // 用 if 链避免 bindgen 常量名触发的 non_upper_case_globals 告警。
        if raw == bindings::hwinfo_dev_class_t_HWINFO_DEV_PCI {
            Self::Pci
        } else if raw == bindings::hwinfo_dev_class_t_HWINFO_DEV_USB {
            Self::Usb
        } else if raw == bindings::hwinfo_dev_class_t_HWINFO_DEV_CPU {
            Self::Cpu
        } else if raw == bindings::hwinfo_dev_class_t_HWINFO_DEV_STORAGE {
            Self::Storage
        } else {
            Self::Unknown
        }
    }

    /// 小写稳定字符串（CLI/JSON 共用）。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Pci => "pci",
            Self::Usb => "usb",
            Self::Cpu => "cpu",
            Self::Storage => "storage",
        }
    }
}

impl fmt::Display for DeviceClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// C 设备的借用视图（零拷贝）。
///
/// - 只由 `tree/` 内部的 unsafe 边界构造；
/// - 生命周期 `'a` 表示「C 数据保证存活的区间」：
///   回调内 = 本次回调；owned 设备 = `OwnedDevice` 存活期（经 `as_device()` 获得）；
/// - 访问器返回 `Option<&'a str>`：**不返回 `String`**，避免误以为拥有所有权；
///   需要跨作用域/跨线程保留请用 `OwnedDevice::clone_from()` 或 `.map(str::to_owned)`。
pub struct Device<'a> {
    raw: *const bindings::hwinfo_device_t,
    _borrow: PhantomData<&'a bindings::hwinfo_device_t>,
}

impl<'a> Device<'a> {
    /// # Safety
    /// `raw` 必须指向在 `'a` 内有效的 C 设备句柄（回调期间或 owned 设备持有期间）。
    pub(crate) unsafe fn from_raw(raw: *const bindings::hwinfo_device_t) -> Self {
        debug_assert!(!raw.is_null(), "Device::from_raw(NULL)");
        Self {
            raw,
            _borrow: PhantomData,
        }
    }

    pub(crate) fn raw(&self) -> *const bindings::hwinfo_device_t {
        self.raw
    }

    /// `dd_name`，可能为空 → `None`。
    pub fn name(&self) -> Option<&'a str> {
        // SAFETY: C 访问器返回借用字符串；'a 由 Device 的生命周期参数担保。
        unsafe { cstr::borrowed(bindings::hwinfo_device_name(self.raw)) }
    }

    /// `dd_drivername`，可能为空 → `None`。
    pub fn driver(&self) -> Option<&'a str> {
        unsafe { cstr::borrowed(bindings::hwinfo_device_driver(self.raw)) }
    }

    /// `dd_desc` 人类可读描述，可能为空 → `None`。
    pub fn desc(&self) -> Option<&'a str> {
        unsafe { cstr::borrowed(bindings::hwinfo_device_desc(self.raw)) }
    }

    /// `dd_pnpinfo`，可能为空 → `None`。
    pub fn pnpinfo(&self) -> Option<&'a str> {
        unsafe { cstr::borrowed(bindings::hwinfo_device_pnpinfo(self.raw)) }
    }

    /// `dd_location`（含 slot/function/dbsf），可能为空 → `None`。
    pub fn location(&self) -> Option<&'a str> {
        unsafe { cstr::borrowed(bindings::hwinfo_device_location(self.raw)) }
    }

    /// 设备分类。
    pub fn class(&self) -> DeviceClass {
        // SAFETY: 纯值访问器。
        DeviceClass::from_raw(unsafe { bindings::hwinfo_device_class(self.raw) })
    }

    /// 本次遍历内的父设备序号；根节点 None。
    pub fn parent_index(&self) -> Option<usize> {
        // SAFETY: 纯值访问器；-1 表示根。
        let raw = unsafe { bindings::hwinfo_device_parent_index(self.raw) };
        (raw >= 0).then_some(raw as usize)
    }

    /// 遍历树深度（根子节点为 0）。
    pub fn depth(&self) -> u32 {
        // SAFETY: 纯值访问器。
        unsafe { bindings::hwinfo_device_depth(self.raw) }.max(0) as u32
    }

    /// PCI Class Code（24-bit）；非 PCI 设备返回 [`Error::C`] 且 code=NotFound。
    pub fn pci_class_code(&self) -> Result<u32, Error> {
        let mut out: u32 = 0;
        let mut detail = zero_detail();
        // SAFETY: dev 有效；out 为可写局部变量；detail 为输出参数。
        let rc = unsafe { bindings::hwinfo_device_pci_class_code(self.raw, &mut out, &mut detail) };
        unsafe { check(rc, &detail) }?;
        Ok(out)
    }
}

impl fmt::Debug for Device<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Device")
            .field("name", &self.name())
            .field("class", &self.class())
            .field("location", &self.location())
            .finish()
    }
}
