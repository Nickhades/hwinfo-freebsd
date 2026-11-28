//! core-rs — `hwinfo_core.h` 之上的安全 Rust 封装层。
//!
//! 分层规则（SSOT §5.1）：
//! - `error/`：C 错误码 → Rust `Error`，实现 `Display` / `std::error::Error`；
//! - `tree/`：`DeviceTree`、`Device<'a>`（借用视图）、`OwnedDevice`（RAII 深拷贝）；
//! - `ffi/`：C 动态数组 ↔ Rust `Vec` 的所有权边界（传感器 / 网络接口）；
//! - `model/`：`DeviceInfo` / `SensorReading` / `NetworkInterface` / `HardwareModel`；
//! - `collector/`：调度与各域采集封装；
//! - `util/`：`hwinfo_str_t` → `&str` 的唯一 unsafe 转换点。
//!
//! `unsafe` 只允许出现在 `util/str.rs`、`tree/` 与 `ffi/` 边界模块，对外只暴露 safe 函数。

mod ffi;

pub mod collector;
pub mod error;
pub mod i18n;
pub mod model;
pub mod report;
pub mod tree;
pub mod util;

pub use collector::DeviceDeep;
pub use error::{CError, Error, ErrorCode};
pub use model::{
    CoreLoad, CpuLoad, Depth, DeviceClass, DeviceInfo, HardwareModel, IpFamily, NetworkAddress,
    NetworkInterface, NetworkStats, NvmeControllerInfo, NvmeCriticalWarning, NvmeDevice, NvmeSmart,
    PciBar, PciInfo, PciLink, SensorKind, SensorReading, SmbiosBios, SmbiosBoard, SmbiosInfo,
    SmbiosMemory, SmbiosSystem, StorageDevice, StorageSmart, UsbDevice,
};
pub use tree::{Device, DeviceTree, OwnedDevice};
