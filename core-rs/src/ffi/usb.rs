//! USB：C 数组 → `Vec<UsbDevice>`（RAII 释放）。

use std::ffi::CStr;

use core_sys::bindings;

use crate::error::{check, zero_detail, Error};
use crate::model::UsbDevice;

struct UsbArray {
    items: *mut bindings::hwinfo_usb_device_t,
    count: usize,
}

impl UsbArray {
    fn enumerate() -> Result<Self, Error> {
        let mut items: *mut bindings::hwinfo_usb_device_t = std::ptr::null_mut();
        let mut count: usize = 0;
        let mut detail = zero_detail();
        // SAFETY: 输出参数为有效局部变量。
        let rc = unsafe { bindings::hwinfo_usb_enumerate(&mut items, &mut count, &mut detail) };
        unsafe { check(rc, &detail)? };
        Ok(Self { items, count })
    }

    fn as_slice(&self) -> &[bindings::hwinfo_usb_device_t] {
        if self.items.is_null() || self.count == 0 {
            return &[];
        }
        // SAFETY: C 分配了 count 个元素，Drop 前有效。
        unsafe { std::slice::from_raw_parts(self.items, self.count) }
    }
}

impl Drop for UsbArray {
    fn drop(&mut self) {
        // SAFETY: 唯一释放点。
        unsafe { bindings::hwinfo_usb_free(self.items, self.count) };
    }
}

fn c_array_to_option<const N: usize>(array: &[std::os::raw::c_char; N]) -> Option<String> {
    if array[0] == 0 {
        return None;
    }
    // SAFETY: C 侧保证 NUL 结尾，数组在本次调用期间有效。
    let text = unsafe { CStr::from_ptr(array.as_ptr()) }
        .to_string_lossy()
        .trim()
        .to_owned();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// 枚举 USB 设备（非 root 时通常是空列表，不视为错误）。
pub(crate) fn enumerate() -> Result<Vec<UsbDevice>, Error> {
    let array = UsbArray::enumerate()?;
    let devices = array
        .as_slice()
        .iter()
        .map(|raw| UsbDevice {
            bus: raw.bus,
            address: raw.address,
            vendor_id: raw.vendor_id,
            product_id: raw.product_id,
            class_code: raw.class_code,
            subclass: raw.subclass,
            protocol: raw.protocol,
            speed: raw.speed,
            manufacturer: c_array_to_option(&raw.manufacturer),
            product: c_array_to_option(&raw.product),
            serial: c_array_to_option(&raw.serial),
        })
        .collect();
    Ok(devices)
}
