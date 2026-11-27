//! CLI 传感器与网络表格。

use core_rs::i18n::tr;
use core_rs::model::{HardwareModel, SensorKind};

use super::style::{format_bytes, Style};

pub(super) fn sensors(model: &HardwareModel, style: Style) {
    if model.sensors.is_empty() {
        println!(
            "  {}",
            style.dim(tr("未检测到传感器", "no sensors detected"))
        );
        return;
    }
    for kind in [
        SensorKind::Temperature,
        SensorKind::Fan,
        SensorKind::Voltage,
        SensorKind::Frequency,
        SensorKind::Other,
    ] {
        let list: Vec<_> = model.sensors.iter().filter(|s| s.kind == kind).collect();
        if list.is_empty() {
            continue;
        }
        println!("  {}", style.key(kind_name(kind)));
        for sensor in list {
            let unit = sensor.unit.as_deref().unwrap_or_else(|| unit_name(kind));
            let value = match kind {
                SensorKind::Temperature => format!("{:.1} °C", sensor.value),
                SensorKind::Fan => format!("{:.0} RPM", sensor.value),
                SensorKind::Voltage => format!("{:.3} V", sensor.value),
                SensorKind::Frequency => format!("{:.0} MHz", sensor.value),
                SensorKind::Other => format!("{:.2} {unit}", sensor.value),
            };
            println!("    {:<42} {:>12}", style.dim(&sensor.name), value);
        }
    }
}

pub(super) fn networks(model: &HardwareModel, style: Style) {
    if model.networks.is_empty() {
        println!(
            "  {}",
            style.dim(tr("未检测到网络接口", "no network interfaces"))
        );
        return;
    }
    println!(
        "  {:<8} {:<18} {:>6} {:<5} {:>10} {:>10}  {}",
        style.key(tr("名称", "NAME")),
        style.key(tr("MAC", "MAC")),
        style.key(tr("MTU", "MTU")),
        style.key(tr("状态", "STATE")),
        style.key(tr("接收", "RX")),
        style.key(tr("发送", "TX")),
        style.key(tr("地址", "ADDRESSES"))
    );
    for net in &model.networks {
        let addresses = net
            .addresses
            .iter()
            .map(|a| format!("{}/{}", a.address, a.prefix_len))
            .collect::<Vec<_>>()
            .join(", ");
        println!(
            "  {:<8} {:<18} {:>6} {:<5} {:>10} {:>10}  {}",
            style.bold(&net.name),
            net.mac.as_deref().unwrap_or("-"),
            net.mtu,
            if net.up {
                style.good("up")
            } else {
                style.dim("down")
            },
            format_bytes(net.stats.rx_bytes),
            format_bytes(net.stats.tx_bytes),
            style.dim(if addresses.is_empty() {
                "-"
            } else {
                &addresses
            })
        );
    }
}

fn kind_name(kind: SensorKind) -> &'static str {
    match kind {
        SensorKind::Temperature => tr("温度", "temperature"),
        SensorKind::Fan => tr("风扇", "fans"),
        SensorKind::Voltage => tr("电压", "voltage"),
        SensorKind::Frequency => tr("频率", "frequency"),
        SensorKind::Other => tr("其它", "other"),
    }
}

fn unit_name(kind: SensorKind) -> &'static str {
    match kind {
        SensorKind::Temperature => "C",
        SensorKind::Fan => "RPM",
        SensorKind::Voltage => "V",
        SensorKind::Frequency => "MHz",
        SensorKind::Other => "",
    }
}
