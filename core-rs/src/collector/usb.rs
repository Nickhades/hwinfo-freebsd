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
