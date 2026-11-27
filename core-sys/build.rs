// core-sys/build.rs — 编译 C 核心并生成 bindgen 绑定
//
// 环境前提（本机 FreeBSD 15.2 实测）：
//   - build script 的 CWD 是 core-sys/，所有路径必须基于 CARGO_MANIFEST_DIR；
//   - FreeBSD base 库没有 .pc 文件，pkg-config 探测失败后回退到 -l 链接名；
//   - FreeBSD 没有 librt，不得链接 rt；
//   - libusb 的链接名是 -lusb（源码即原 libusb20，BSD-2-Clause）；
//   - libclang 由仓库根 .cargo/config.toml 的 [env] LIBCLANG_PATH 提供。

fn main() {
    // 0. 所有路径基于 CARGO_MANIFEST_DIR：
    //    build script 的 CWD 是 core-sys/，直接用 "core-c/..." 相对路径会找错目录。
    let manifest_dir =
        std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let core_c = manifest_dir.join("../core-c");
    let include = core_c.join("include");
    let include_internal = include.join("internal");
    let vendor = core_c.join("vendor/smbios-parser");

    println!("cargo:rerun-if-changed={}", core_c.display());

    // 1. 编译 C 核心：glob 收集，新增采集器无需改构建脚本
    let pattern = core_c.join("src/**/*.c");
    let sources = glob::glob(&pattern.to_string_lossy()).unwrap();
    cc::Build::new()
        .files(sources.filter_map(Result::ok))
        .include(&include)
        .include(&include_internal)
        .include(&vendor)
        .warnings(true)
        .flag_if_supported("-std=c11")
        .flag_if_supported("-Wall")
        .flag_if_supported("-Wextra")
        .flag_if_supported("-Werror") // 开发期开启；vendor 第三方代码除外
        .compile("hwinfo_core");

    // 2. vendor 第三方源码单独编译：不套 -Werror，避免第三方告警阻断构建
    let vendor_pattern = vendor.join("**/*.c");
    let vendor_sources = glob::glob(&vendor_pattern.to_string_lossy()).unwrap();
    let vendor_files: Vec<_> = vendor_sources.filter_map(Result::ok).collect();
    if !vendor_files.is_empty() {
        cc::Build::new()
            .files(&vendor_files)
            .include(&vendor)
            .warnings(true)
            .flag_if_supported("-std=c11")
            .compile("hwinfo_vendor");
    }

    // 3. 链接系统库：FreeBSD base 库无 .pc 文件，pkg-config 探测失败则回退到 -l。
    //    链接名：devinfo、geom、usb（源码即原 libusb20，BSD-2-Clause）；绝不链接 libpci（GPL）。
    //    注意：FreeBSD 无 librt，不得链接 rt。
    let libs = ["libdevinfo", "libgeom", "usb", "libcam"];
    for name in libs {
        if pkg_config::Config::new().probe(name).is_err() {
            println!("cargo:rustc-link-lib={}", name.trim_start_matches("lib"));
        }
    }

    // 4. bindgen：复杂类型标 opaque，经辅助函数访问
    //    libclang 由仓库根 .cargo/config.toml 的 [env] LIBCLANG_PATH 提供
    let bindings = bindgen::Builder::default()
        .header(include.join("hwinfo_core.h").to_string_lossy())
        .allowlist_type("hwinfo_.*")
        .allowlist_function("hwinfo_.*")
        .allowlist_var("HWINFO_.*")
        .opaque_type("nvme_pt_command")
        .opaque_type("nvme_controller_data")
        .opaque_type("nvme_health_information_page")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen failed");
    bindings
        .write_to_file(
            std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("bindings.rs"),
        )
        .unwrap();
}
