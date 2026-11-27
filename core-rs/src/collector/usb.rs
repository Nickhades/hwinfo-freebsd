//! USB 采集（M6：libusb20 枚举）。

use crate::error::Error;
use crate::model::UsbDevice;

/// 枚举 USB 设备。枚举器不可用（如极简内核）时降级为空列表，不中断整体采集。
pub fn collect() -> Result<Vec<UsbDevice>, Error> {
    match crate::ffi::usb::enumerate() {
        Ok(devices) => Ok(devices),
        Err(_) => Ok(Vec::new()),
    }
}

/// `vendor=0x18f8` / `port=2` 这类 token 的十六进制值。
fn hex_token(text: &str, key: &str) -> Option<u32> {
    text.split_whitespace().find_map(|token| {
        let value = token.strip_prefix(key)?.strip_prefix('=')?;
        u32::from_str_radix(value.trim_start_matches("0x"), 16).ok()
    })
}

/// location 中 `devaddr=4` / `bus=0` 这类十进制值。
fn dec_token(text: &str, key: &str) -> Option<u32> {
    text.split_whitespace().find_map(|token| {
        let value = token.strip_prefix(key)?.strip_prefix('=')?;
        value.parse::<u32>().ok()
    })
}

/// 把 libusb20 枚举结果交叉匹配到设备树 USB 节点（best-effort）。
///
/// 优先 (VID, PID, bus, devaddr) 全匹配；否则 VID/PID 唯一时回退。
pub fn match_to_devices(devices: &mut [crate::model::DeviceInfo], usbs: &[UsbDevice]) {
    if usbs.is_empty() {
        return;
    }
    for device in devices.iter_mut() {
        if device.class != crate::model::DeviceClass::Usb {
            continue;
        }
        let Some(pnpinfo) = device.pnpinfo.as_deref() else {
            continue;
        };
        let (Some(vendor), Some(product)) =
            (hex_token(pnpinfo, "vendor"), hex_token(pnpinfo, "product"))
        else {
            continue;
        };
        let location = device.location.as_deref().unwrap_or_default();
        let bus = dec_token(location, "bus");
        let address = dec_token(location, "devaddr");

        let exact = usbs.iter().find(|usb| {
            u32::from(usb.vendor_id) == vendor
                && u32::from(usb.product_id) == product
                && bus == Some(u32::from(usb.bus))
                && address == Some(u32::from(usb.address))
        });
        let matched = exact.or_else(|| {
            let mut candidates = usbs.iter().filter(|usb| {
                u32::from(usb.vendor_id) == vendor && u32::from(usb.product_id) == product
            });
            let first = candidates.next()?;
            candidates.next().is_none().then_some(first)
        });
        if let Some(usb) = matched {
            device.usb = Some(usb.clone());
        }
    }
}
