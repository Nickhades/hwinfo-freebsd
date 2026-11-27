//! CLI SMBIOS 摘要（系统/主板/BIOS/内存）。

use core_rs::i18n::tr;
use core_rs::model::HardwareModel;

use super::style::format_bytes;

pub(super) fn print(model: &HardwareModel, style: super::style::Style) {
    let Some(smbios) = &model.smbios else {
        println!("  {}", style.dim(tr("SMBIOS 不可用", "SMBIOS unavailable")));
        return;
    };
    println!(
        "  {} {} / {} / {}",
        style.key(tr("系统", "System")),
        smbios.system.manufacturer.as_deref().unwrap_or("-"),
        smbios.system.product.as_deref().unwrap_or("-"),
        smbios.system.serial.as_deref().unwrap_or("-")
    );
    println!(
        "  {} {} {} · {} {} {} · {} {}.{}",
        style.key("BIOS"),
        smbios.bios.vendor.as_deref().unwrap_or("-"),
        smbios.bios.version.as_deref().unwrap_or("-"),
        style.key(tr("主板", "Board")),
        smbios.board.manufacturer.as_deref().unwrap_or("-"),
        smbios.board.product.as_deref().unwrap_or("-"),
        style.key("SMBIOS"),
        smbios.table_major,
        smbios.table_minor
    );
    let installed: Vec<_> = smbios.memory.iter().filter(|m| m.installed).collect();
    if installed.is_empty() {
        println!(
            "  {} {}",
            style.key(tr("内存", "Memory")),
            style.dim(tr("需要 root 读取 Type 17", "root required for Type 17"))
        );
    } else {
        let total: u64 = installed.iter().map(|m| m.size_bytes).sum();
        println!(
            "  {} {} · {} {}",
            style.key(tr("内存", "Memory")),
            format_bytes(total),
            installed.len(),
            tr("条", "modules")
        );
        for memory in installed {
            println!(
                "    {:<20} {:<12} {:>9} {:<7} {:>5} MT/s",
                memory.locator.as_deref().unwrap_or("-"),
                memory.manufacturer.as_deref().unwrap_or("-"),
                format_bytes(memory.size_bytes),
                memory.type_name(),
                memory.speed_mts
            );
        }
    }
}
