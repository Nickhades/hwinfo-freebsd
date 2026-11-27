# Roadmap / 路线图

> 当前：**v1.0.0**（W1 + M2/M3/M4 USB/M5/M6/M7/M8 全部落地）。
> 作者 / Author：Nickhades — <https://github.com/Nickhades/>

## v1.x：分发与社区化 / Distribution

- **FreeBSD Port 提交**：`packaging/freebsd-port/` 已提供骨架（Makefile / pkg-descr /
  pkg-plist / pkg-message / README），在装有 `/usr/ports` 的机器上补 `distinfo` +
  `make cargo-crates` 后提交 Bugzilla `[NEW PORT] sysutils/hwinfo-freebsd`。
- **CI**：`.github/workflows/ci.yml` 用 `vmactions/freebsd-vm` 跑构建 + 可移植测试；
  15.2 镜像可用后加入矩阵。
- **双语文档**：`README.md`（中文）与 `README.en.md`（English）双入口。

## v2：功能增强 / Feature ideas

1. **devd 热插拔事件**（毫秒级）
   - 监听 `/var/run/devd.seqpacket.pipe`（或 `devd` unix socket），过滤
     `system=USB` / `system=GEOM` / `subsystem=NVME`；
   - GUI 增量更新对应设备，替换当前 5s `DeviceTree::walk` 计数轮询。
2. **导出报告**
   - Rust `HardwareModel` 已全量 serde；GUI HeaderBar 加“导出”按钮（JSON / 文本），
     可选生成 hw-probe 风格的可上传文件；
   - CLI 已有 `--format json`，补 `--output <file>` 即可复用。
3. **CPUID 深度信息**
   - `core-c/src/cpu/cpuid.c`：stepping/model/family、microcode revision、
     ISA flags（AVX2/AVX-512 等）；
   - `model/cpu.rs` + 设备详情“处理器”面板。
4. **真机 SATA/SAS SMART 验证**
   - CI/社区硬件补测 `storage::read_smart("ada0")`；有硬件后把 m7 的
     unsupported 分支升级为真实属性断言。

## 架构原则（不变）

C 只负责取数据（数组/扁平结构跨 FFI）→ Rust 负责组装/解释/渲染；FFI 是唯一信任边界；
渐进式 `depth` 降级；不链接 GPL；文件规模红线（C ≤300 / Rust ≤250 / widget ≤200）。
