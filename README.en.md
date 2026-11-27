# FreeBSD HWINFO System

[中文](README.md) | **English**

A native **FreeBSD 15.2** hardware information tool: full device tree, readable
PCI/USB names, sensors, network interfaces, NVMe SMART, SMBIOS, USB enumeration
and GEOM storage topology/partitions. The C core talks to hardware; a safe Rust
layer builds the typed model shared by the CLI and the GTK4 GUI
(light/dark themes).

![GUI overview](docs/screenshots/gui-light.png)
![GUI sensors](docs/screenshots/gui-sensors.png)
![GUI CPUID](docs/screenshots/gui-cpuid.png)
![GUI devices](docs/screenshots/gui-devices.png)
![GUI storage](docs/screenshots/gui-storage.png)

## Features

- **Device tree**: full libdevinfo walk (~340 devices), PCI/USB/CPU classes and
  human-readable PCI class names (Host bridge / VGA compatible controller /
  NVM Express controller …).
- **Sensors**: sysctl tree (cpu/amdtemp/acpi_thermal); the GUI shows semicircle
  temperature gauges refreshed every 2s.
- **Network**: getifaddrs interfaces, addresses, MAC, MTU and statistics.
- **NVMe**: Identify Controller/Namespace + SMART health page (root).
- **SMBIOS**: kenv summary as a normal user; full `/dev/mem` table as root
  (Type 0/1/2/17, DDR5 size/speed).
- **USB**: libusb20 enumeration (VID/PID/class/speed/strings) plus best-effort
  four-key cross-matching to device-tree nodes (root).
- **Storage**: `kern.disks` disk discovery + GEOM provider topology
  (disk/partitions/labels) + ATA/SAT SMART (root).
- **Graceful degradation**: `depth` / `depth_note` across the whole stack; as a
  non-root user the status bar shows “limited mode (N missing)”, detail panels
  show a yellow warning, and clicking the status bar shows a `sudo` hint.
- **CPU depth**: runtime CPUID via `raw-cpuid` (vendor/brand/family/model/stepping/features/
  L1–L3 caches); loaded microcode revision via cpuctl MSR 0x8B (root); no model tables.
- **Report export**: one-click JSON or HWiNFO-style text via native file dialog.
- **Hot-plug**: devd `/var/run/devd.seqpacket.pipe` event-driven refresh (250ms debounce),
  with a 15s polling fallback only when the socket is unavailable.
- **Battery/GPU (v3.5)**: ACPI _BIX/_BST battery health + AMDGPU live sensors (temp/load/clocks/VRAM); NVIDIA sensors not faked.
- **Storage protocol stack** (v3.4: exact daN↔umass sernum matching, protocol source labels): per-disk physical interface / transport / protocol, NVMe PCIe link and USB BOT/UASP detection.
- **GUI (v3 bus topology)**: Tabbed stack + metric cards/donut; real `TreeListModel`
  hierarchy (`pcib0 → pcib1 → vgapci0/hdac0`) with bridges expanded and CPU cores collapsed;
  internal acpi_perf/hwpstate/unnamed nodes hidden by default; emoji badges/context menu;
  16-core temperature overlay + fan/frequency bars; NVMe SMART inlined into ndaX cards.
- **License hygiene**: no GPL components are linked (libdevinfo/libgeom/libcam/
  libusb20/GTK4 are BSD/LGPL-compatible); the FFI contract is append-only ABI v1.

## Build

Requirements: FreeBSD 15.2, clang, pkgconf, Rust (rustup), GTK4 for the GUI, and
libclang for bindgen.

```sh
# libclang path is injected by .cargo/config.toml on this machine
cargo build --release -p cli -p gui
```

Measured with LTO + strip (dynamic linking):
`target/release/hwinfo` **≈ 846 KB**, `target/release/hwinfo-gui` **≈ 599 KB**.

## Run

```sh
./target/release/hwinfo --stats               # classification summary
./target/release/hwinfo --limit 10            # text: devices/sensors/network/storage/USB
./target/release/hwinfo --format json         # full JSON model
sudo ./target/release/hwinfo --format json    # deep info (PCI/NVMe/SMBIOS/USB/SMART)
./target/release/hwinfo --export report.txt   # HWiNFO-style text report
./target/release/hwinfo --export report.json  # full JSON (incl. CPUID)

./target/release/hwinfo-gui                   # light theme
HWINFO_THEME=dark ./target/release/hwinfo-gui # dark theme
sudo ./target/release/hwinfo-gui              # “full mode” (needs X access)
```

GUI: left side lists devices/storage/USB; clicking a PCI device triggers
background deep collection; the right side shows SMBIOS, temperature gauges,
network and statistics. The status bar shows full/limited mode and a `sudo`
hint; refresh button and a 5s hot-plug poll are available.

## Packaging & CI

- **Contributing**: see [`CONTRIBUTING.md`](CONTRIBUTING.md) (C/Rust split, FFI safety,
  degradation requirement, gates).
- **FreeBSD Port skeleton** (personal GitHub use, not submitted upstream):
  [`packaging/freebsd-port/`](packaging/freebsd-port/)
  (Makefile, pkg-descr, pkg-plist, pkg-message). Needs `make makesum` and
  `make cargo-crates` on a machine with `/usr/ports` before submitting upstream.
- **GitHub Actions**: [`.github/workflows/ci.yml`](.github/workflows/ci.yml)
  builds the **CLI** on a clean FreeBSD VM, runs fmt/clippy on the core crates, portable
  tests and the CAM SMART parser mock (GUI needs the full GTK4 dependency chain and is
  validated locally).
- **Roadmap**: [`docs/ROADMAP.md`](docs/ROADMAP.md) (devd hot-plug, export
  report, CPUID depth, real SATA SMART validation).

## Tests

```sh
cargo test --workspace                        # 25 non-root tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# root-only smoke tests (PCI/NVMe/SMBIOS/USB/storage)
cargo test -p core-rs --test m3_smoke --no-run
sudo $(ls -t target/debug/build/core-rs/*/out/m3_smoke-* | head -1) --nocapture --test-threads=1
```

## Known limitations

- **CAM SMART has not been validated on real SATA hardware**: the development
  machine only has NVMe (`nda0`), and its environment denies `/dev/pass0` even
  to root (EPERM). The code path (libcam → ATA SMART → SAT fallback), attribute
  parsing and error degradation are implemented and covered for the
  non-root/unsupported paths. **Reports from users with SATA disks are very
  welcome** (`storage::read_smart("ada0")`).
- USB enumeration/SMART/deep information require root; as a normal user USB is
  empty and deep info degrades to hints.
- USB↔device-tree matching is best-effort (VID/PID + bus/devaddr).
- GUI requires GTK4; the CLI never depends on graphics libraries.
- GEOM shows the GEOM class (DISK/PART/LABEL) and label, not the filesystem type.

## Documentation

| Doc | Description |
| :--- | :--- |
| [项目清单.txt](项目清单.txt) | Specification / SSOT (FFI contract, layout, milestones) |
| [AGENTS.md](AGENTS.md) | Execution checklist + environment facts/pitfalls |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contribution guide (architecture rules, gates, workflow) |
| [docs/ROADMAP.md](docs/ROADMAP.md) | v1.x packaging / v2 feature roadmap |
| [docs/screenshots/](docs/screenshots/) | GUI light/dark screenshots |

## Author & License

Author: **Nickhades** — <https://github.com/Nickhades/>

Project: BSD 2-Clause, see [LICENSE](LICENSE).
Third-party: `smbios-parser` (Apache-2.0, vendored, with a documented local UB
patch); FreeBSD base `libdevinfo`/`libgeom`/`libcam`/`libusb20`; GTK4. See the
license matrix in SSOT §10. **No GPL components are linked.**
