//! core-sys — `hwinfo_core.h` 的 bindgen 绑定层。
//!
//! 规则：
//! - 本 crate 只包含自动生成的绑定与最小 ABI 辅助，不写业务逻辑；
//! - 绑定不手改（`bindings.rs` 生成在 `OUT_DIR`）；
//! - 只有 `core-rs` 的边界模块（`tree/`、`util/str.rs`）可以依赖本 crate；
//! - `unsafe` 不得越过 `core-rs` 的封装直接暴露给上层。
#![allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code
)]

pub mod bindings {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

/// 编译期 ABI 版本（来自 `hwinfo_core.h` 的 `HWINFO_CORE_ABI_VERSION`）。
pub const EXPECTED_ABI_VERSION: u32 = bindings::HWINFO_CORE_ABI_VERSION;

/// 运行期 ABI 版本（来自已链接的 C 核心）。
pub fn runtime_abi_version() -> u32 {
    // SAFETY: `hwinfo_core_abi_version` 无参数、无副作用、返回常量。
    unsafe { bindings::hwinfo_core_abi_version() }
}

/// 校验运行期与编译期 ABI 一致。封装层初始化时调用，不匹配直接 panic。
pub fn assert_abi_compatible() {
    let runtime = runtime_abi_version();
    assert_eq!(
        runtime, EXPECTED_ABI_VERSION,
        "hwinfo_core ABI 不匹配：运行期 {runtime}，编译期 {EXPECTED_ABI_VERSION}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 编译期常量来自 hwinfo_core.h 的 `#define HWINFO_CORE_ABI_VERSION 1`。
    #[test]
    fn abi_const_is_one() {
        assert_eq!(EXPECTED_ABI_VERSION, 1);
    }

    /// 端到端冒烟：Rust 链接 libhwinfo_core.a → 调 C 函数 → 校验 ABI。
    /// 同时验证 build.rs 的 -l static + 系统库链接链路是通的。
    #[test]
    fn runtime_abi_matches_compile_time() {
        assert_abi_compatible();
    }
}
