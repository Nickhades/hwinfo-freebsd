//! PCI 深度信息：C 解析好的 `hwinfo_pci_info_t` → 模型。

use std::ffi::CStr;

use core_sys::bindings;

use crate::error::{check, zero_detail, Error};
use crate::model::{PciBar, PciInfo, PciLink};
use crate::tree::Device;

pub(crate) fn info(device: &Device<'_>) -> Result<PciInfo, Error> {
    // SAFETY: 输出结构全部为整数，全零是合法初始状态。
    let mut raw: bindings::hwinfo_pci_info_t = unsafe { std::mem::zeroed() };
    let mut detail = zero_detail();
    // SAFETY: device.raw() 在借用期间有效；raw/detail 为有效输出参数。
    let rc = unsafe { bindings::hwinfo_pci_get_info(device.raw(), &mut raw, &mut detail) };
    unsafe { check(rc, &detail)? };

    let mut bars = Vec::new();
    for bar in &raw.bars {
        if bar.present == 0 {
            continue;
        }
        bars.push(PciBar {
            base: bar.base,
            is_io: bar.is_io != 0,
            is_mem64: bar.is_mem64 != 0,
            prefetchable: bar.prefetchable != 0,
        });
    }
    // SAFETY: C 侧用 snprintf 保证 NUL 结尾，数组在本次调用期间有效。
    let class_name = unsafe { CStr::from_ptr(raw.class_name.as_ptr()) }
        .to_string_lossy()
        .into_owned();
    let link = if raw.has_pcie_link != 0 {
        Some(PciLink {
            speed_code: raw.link_speed_code,
            width: raw.link_width,
        })
    } else {
        None
    };
    Ok(PciInfo {
        domain: raw.domain,
        bus: raw.bus,
        slot: raw.slot,
        func: raw.func,
        revision: raw.revision,
        vendor_id: raw.vendor_id,
        device_id: raw.device_id,
        class_code: raw.class_code,
        class_name,
        bars,
        link,
    })
}
