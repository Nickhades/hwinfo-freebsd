# vendored: smbios-parser

- Upstream: https://github.com/brunexgeek/smbios-parser (branch master, snapshot 2026-11-28)
- License: Apache License 2.0（见同目录 LICENSE，保留原版权声明）
- Vendored files: `smbios.c`、`smbios.h`（**未修改**）；`smbios_decode.c` 未引入（含 main，避免污染库）
- 编译方式：由 `core-sys/build.rs` 独立编译为 `hwinfo_vendor`，**不套 `-Werror`**
- 使用范围：仅 `core-c/src/smbios/` 内部调用；不进入 `hwinfo_core.h`，Rust 只见扁平结构体

## 本地补丁（必须保留）

上游 `smbios.c` 的 `read_uint32` / `read_uint64` 先做 `int` 左移再转无符号，
左移 ≥ 32 位（及 32 位有符号溢出）属于 UB；x86 上 `uint64_t` 读取会得到错误值
（UBSan 实测 `smbios.c:205 shift exponent 32 is too large`）。本项目已做 4 处最小补丁：

```c
// before: (uint32_t)(context->ptr[i] << (i * 8))
// after:  (uint32_t)context->ptr[i] << (i * 8)   // uint64 同理
```

仅影响字节序读取辅助函数，不改变解析行为；升级 vendor 版本时需重新应用。
