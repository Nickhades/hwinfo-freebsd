//! CLI 文本仪表盘 / 双语 / stats 冒烟测试（非 root 可跑）。

use std::process::Command;

fn run(args: &[&str]) -> String {
    let bin = env!("CARGO_BIN_EXE_hwinfo");
    let output = Command::new(bin)
        .args(args)
        .env("HWINFO_LANG", "zh")
        .output()
        .expect("run hwinfo");
    assert!(
        output.status.success(),
        "hwinfo failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("utf8")
}

#[test]
fn dashboard_has_gui_like_sections_in_english() {
    let text = run(&["--lang", "en", "--no-color", "--limit", "1"]);
    for marker in [
        "SMBIOS system",
        "Health",
        "Device topology",
        "Sensors",
        "Storage & protocol stack",
    ] {
        assert!(text.contains(marker), "missing {marker}:\n{text}");
    }
    assert!(
        !text.contains("健康  CPU"),
        "English mode leaked Chinese header:\n{text}"
    );
}

#[test]
fn dashboard_switches_to_chinese() {
    let text = run(&["--lang", "zh", "--no-color", "--limit", "1"]);
    for marker in ["SMBIOS 系统", "健康", "设备拓扑", "传感器", "存储与协议栈"] {
        assert!(text.contains(marker), "missing {marker}:\n{text}");
    }
}

#[test]
fn stats_remains_machine_readable() {
    let text = run(&["--stats"]);
    assert!(text.contains("devices="));
    assert!(text.contains("sensors="));
    assert!(text.contains("usb_devices="));
}
