/*
 * abi.c — ABI 版本查询（core-c/src/common/abi.c）
 *
 * 这是 core-c 的第一个落地文件：验证 hwinfo_core.h 可被 C11 编译、
 * 验证 build.rs 的 glob/include 通路，也是 Rust 侧 ABI 校验的落点。
 */
#include "hwinfo_core.h"

uint32_t hwinfo_core_abi_version(void)
{
    return HWINFO_CORE_ABI_VERSION;
}
