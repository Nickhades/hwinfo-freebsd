# Contributing / 贡献指南

> 先读 [`AGENTS.md`](AGENTS.md)（本机实测事实/坑）与 [`项目清单.txt`](项目清单.txt)（SSOT）。
> 任何偏离 SSOT 的设计，**先改 SSOT，再改代码**。

## 1. 架构约束 / Architecture rules

- **C 只取数据，Rust 组装解释**：C 侧只碰硬件，输出定长数组/扁平结构；业务组装、解释、
  渲染都在 Rust。USB 匹配保持 Rust model 层，不引入 C `usb_ext`（M7 架构定论）。
- **FFI 是唯一信任边界**：`hwinfo_device_t` 不透明；ABI 只尾部追加；`unsafe` 仅限
  `core-rs/src/{util/str.rs,tree/,ffi/}`；C 分配必须有配套 free，Rust `Drop` 是唯一释放点。
- **禁止 panic 穿越 FFI**：Rust 回调 panic 必须 `catch_unwind`；C 回调契约同步执行。
- **渐进降级是硬性要求**：任何新功能都要有非 root / 硬件不支持时的 `depth_note` 与 UI 降级，
  不允许崩溃或弹错误窗；新增深度采集必须可被 `depth` 表达。
- **无 GPL 依赖**：不得链接 libpci/dmidecode 等；FreeBSD base 库优先。

## 2. 编码与提交门禁 / Coding gates

| 类型 | 上限 | 备注 |
| :--- | :--- | :--- |
| C 采集逻辑 | ≤300 行 | 按命令/Type 拆 |
| Rust 模块 | ≤250 行 | 按职责拆 |
| GUI widget | ≤200 行 | 一控件一文件 |

提交前必须通过：

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                 # 非 root 25 项（真机）
# C 解析 Mock（无 SATA 也可跑）
cc -std=c11 -Wall -Wextra -Werror -fsanitize=address,undefined \
  -I core-c/include -I core-c/include/internal \
  core-c/src/common/*.c core-c/src/storage/cam_smart.c \
  core-c/tests/test_cam_smart_parse.c -o /tmp/test_cam_smart -lcam && /tmp/test_cam_smart
```

C 侧改动请额外跑 ASan/UBSan 构建；硬件相关 smoke（m2/m3/m5/m6/m7）见 README「测试」。

## 3. 提交流程 / Workflow

1. Fork + 分支（`feat/...`、`fix/...`）；改动尽量小、单一职责。
2. 新增采集器按 SSOT §13.3：`core-c/src/<domain>/` → 内部头 → 公共 FFI（仅必要时）→
   `core-rs/{model,ffi,collector}` → 测试 → build.rs glob 自动纳入。
3. 如修改 spec/行为，先更新 `项目清单.txt` 与 `AGENTS.md`；再改代码和测试。
4. 提交 PR：说明动机、平台（FreeBSD 版本/硬件）、降级行为、测试结果；CI 必须全绿。
5. 不要在 PR 中引入 GPL 代码/链接，也不要把 `target/`、`*.core` 提交进仓库。

## 4. 测试矩阵 / Test matrix

- **CI（FreeBSD VM）**：fmt + clippy + 构建 CLI/GUI + 可移植单元测试 + CAM SMART 解析 Mock。
- **真机（非 root）**：`cargo test --workspace`（设备树/传感器/网络/SMBIOS 摘要/GEOM/USB 降级）。
- **真机（root）**：m3/m5/m6/m7 smoke 二进制（PCI/NVMe/SMBIOS/USB/存储）。
- **SATA 硬件**：`storage::read_smart("ada0")`；本机开发环境无 SATA，欢迎补测。

---

## English summary

- C fetches hardware data only; Rust owns assembly/interpretation/rendering.
- FFI is the single trust boundary: opaque handles, append-only ABI, no panic across FFI,
  C allocations matched by Rust `Drop`.
- Every new feature must degrade gracefully without root or hardware support (`depth_note`).
- Hard limits: C ≤300 lines, Rust ≤250, GUI widgets ≤200; `fmt` + `clippy -D warnings` are
  required; no GPL dependencies.
- Before coding, update the SSOT (`项目清单.txt`) / `AGENTS.md`; then code + tests.
- Hardware smoke tests are manual; CI runs build + lint + portable tests + a CAM SMART parser
  mock (Fed with a hard-coded 512-byte ATA SMART block).
