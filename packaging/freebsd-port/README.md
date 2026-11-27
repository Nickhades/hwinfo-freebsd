# FreeBSD Port 骨架（hwinfo-freebsd）

本目录是提交到 FreeBSD Ports 的骨架，**不是可直接安装的 port**：需要在一台装有
`/usr/ports` 的 FreeBSD 机器上补全 `distinfo` 后提交。

## 前置条件

- 项目已发布到 GitHub：`https://github.com/Nickhades/hwinfo-freebsd`，并打 tag `v1.0.0`；
- 本机有 `/usr/ports`（`ports-mgmt/portlint`、可选 `ports-mgmt/poudriere`）；
- Ports 版本足够新，包含 `USES=cargo`（13.x/14.x/15.x 均可）。

## 步骤

```sh
# 1) 复制到 ports 树
sudo cp -R packaging/freebsd-port /usr/ports/sysutils/hwinfo-freebsd
cd /usr/ports/sysutils/hwinfo-freebsd

# 2) 拉取 distfile 并生成校验和
sudo make makesum

# 3) 重新生成 Cargo 依赖列表（Rust 依赖变化后必须执行）
sudo make cargo-crates
# 把输出中的 CARGO_CRATES= 块替换进 Makefile（本骨架已按 Cargo.lock 预生成，
# 但提交前请以 make cargo-crates 的结果为准）

# 4) 语法/规范检查与试打包
portlint -C
sudo make stage
sudo make check-plist

# 5) poudriere 验证（推荐）
sudo poudriere testport -j <jail> sysutils/hwinfo-freebsd
```

## 注意事项

- **许可证**：项目本体 BSD-2-Clause；`core-c/vendor/smbios-parser/` 为 Apache-2.0，
  已在 Makefile 用 `LICENSE=BSD2CLAUSE APACHE20` + `LICENSE_COMB=multi` 声明。
- **厂商库补丁**：`smbios-parser` 的 4 处 UB 补丁已直接维护在仓库源码里（发布 tarball
  自带），因此 **不需要额外的 `files/patch-*`**；升级 vendor 时按
  `core-c/vendor/smbios-parser/README-INTEGRATION.md` 重新打补丁。
- **root 功能**：`hwinfo-gui` 需 GTK4；深度信息需要 root（port 的 pkg-message 已说明）。
- **提交**：到 <https://bugs.freebsd.org/bugzilla/> 新建 PR，Component 选 `Ports & Packages`，
  Summary 写 `[NEW PORT] sysutils/hwinfo-freebsd`，附上 port 目录的 shell archive（`shar`）。
