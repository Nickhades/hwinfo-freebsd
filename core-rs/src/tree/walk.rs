//! 设备树遍历：`DeviceTree::walk` + C↔Rust 回调桥。

use std::ffi::c_void;
use std::marker::PhantomData;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

use core_sys::bindings;

use crate::error::{check, zero_detail, Error};

use super::device::Device;

/// libdevinfo 的 `devinfo_init()`/`devinfo_free()` 操作的是**进程级全局快照**，
/// 并发遍历会互相踩踏（实测：多测试线程同时 walk → SIGSEGV）。
/// 因此用进程级锁把所有 `hwinfo_tree_walk` 串行化。
///
/// 注意：不要在遍历回调里再次调用 `walk()`（会在同一进程内自锁，属于编程错误）。
static WALK_LOCK: Mutex<()> = Mutex::new(());

/// 设备树遍历入口。
///
/// - 无状态：每次 `walk()` 内部执行 `devinfo_init → 递归遍历 → devinfo_free`；
/// - **不实现 `Send`/`Sync`**：libdevinfo 快照绑定调用线程，跨线程使用必踩雷；
/// - 回调同步执行于调用线程，因此闭包**不加 `Send + 'static`**，可借用局部状态。
pub struct DeviceTree {
    /// `PhantomData<*mut ()>`：让编译器强制 `!Send + !Sync`。
    _not_send_sync: PhantomData<*mut ()>,
}

/// 泛型 trampoline 的 userdata：把 Rust 闭包原样带回。
struct WalkCtx<F> {
    visitor: *mut F,
    panicked: bool,
}

/// C 侧回调入口（对每个 F 单态化一次）。
///
/// # Safety
/// - `userdata` 必须指向 `WalkCtx<F>`；
/// - **panic 绝不跨越 FFI 边界**：panic 被 `catch_unwind` 捕获，转为提前停止，
///   由 `walk()` 在 C 调用返回后转成 [`Error::VisitorPanicked`]。
unsafe extern "C" fn trampoline<F>(
    dev: *const bindings::hwinfo_device_t,
    userdata: *mut c_void,
    _err: *mut bindings::hwinfo_error_detail_t,
) -> std::ffi::c_int
where
    F: FnMut(&Device<'_>) -> bool,
{
    if dev.is_null() || userdata.is_null() {
        return 1;
    }
    // SAFETY: 由 walk() 保证 userdata 指向有效的 WalkCtx<F>。
    let ctx = unsafe { &mut *userdata.cast::<WalkCtx<F>>() };
    // SAFETY: dev 在本次回调期间有效（C 契约）；生命周期不逃逸回调。
    let device = unsafe { Device::from_raw(dev) };
    // SAFETY: visitor 指针由 walk() 在调用期间保证有效。
    let visitor = unsafe { &mut *ctx.visitor };
    match catch_unwind(AssertUnwindSafe(|| visitor(&device))) {
        Ok(true) => 0,  // 继续遍历
        Ok(false) => 1, // 正常提前停止
        Err(_) => {
            ctx.panicked = true;
            1
        }
    }
}

impl DeviceTree {
    /// 创建遍历入口，并做一次 ABI 校验。
    ///
    /// C 库运行期 ABI 版本必须等于编译期绑定版本，否则返回
    /// [`Error::AbiMismatch`]，防止旧二进制访问新结构体时越界。
    pub fn new() -> Result<Self, Error> {
        let runtime = core_sys::runtime_abi_version();
        let expected = core_sys::EXPECTED_ABI_VERSION;
        if runtime != expected {
            return Err(Error::AbiMismatch { runtime, expected });
        }
        Ok(Self {
            _not_send_sync: PhantomData,
        })
    }

    /// 遍历整棵设备树（同步执行于调用线程）。
    ///
    /// 回调返回 `false` = 正常提前停止，最终返回 `Ok(())`；
    /// 回调 panic 被捕获 → [`Error::VisitorPanicked`]；
    /// C 侧错误 → [`Error::C`]。
    pub fn walk<F>(&self, mut visitor: F) -> Result<(), Error>
    where
        F: FnMut(&Device<'_>) -> bool,
    {
        // 串行化全局 libdevinfo 快照；锁中毒时取回内部值继续（遍历层不持跨调用状态）。
        let _guard = WALK_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut ctx = WalkCtx {
            visitor: &mut visitor,
            panicked: false,
        };
        let mut detail = zero_detail();
        // SAFETY: ctx 在调用期间有效；trampoline 遵守 C 回调契约。
        let rc = unsafe {
            bindings::hwinfo_tree_walk(
                Some(trampoline::<F>),
                std::ptr::addr_of_mut!(ctx).cast::<c_void>(),
                &mut detail,
            )
        };
        if ctx.panicked {
            return Err(Error::VisitorPanicked);
        }
        // SAFETY: detail 来自同一次调用。
        unsafe { check(rc, &detail) }
    }
}

impl std::fmt::Debug for DeviceTree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DeviceTree").finish_non_exhaustive()
    }
}
