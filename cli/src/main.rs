//! hwinfo CLI —— W1 版本：设备树 text/json 输出。

mod output;

use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use core_rs::collector;
use core_rs::model::DeviceClass;
use core_rs::tree::DeviceTree;

#[derive(Debug, Parser)]
#[command(name = "hwinfo", version, about = "FreeBSD 硬件信息采集（W1：设备树）")]
struct Args {
    /// 输出格式
    #[arg(long, value_enum, default_value_t = Format::Text)]
    format: Format,
    /// 只显示某一类设备
    #[arg(long, value_enum, default_value_t = ClassFilter::All)]
    class: ClassFilter,
    /// 最多显示 N 个设备（0 = 不限制）
    #[arg(long, default_value_t = 0)]
    limit: usize,
    /// 只打印统计信息
    #[arg(long)]
    stats: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Format {
    Text,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum ClassFilter {
    All,
    Pci,
    Usb,
    Cpu,
    Storage,
    Unknown,
}

impl ClassFilter {
    fn as_class(self) -> Option<DeviceClass> {
        match self {
            Self::All => None,
            Self::Pci => Some(DeviceClass::Pci),
            Self::Usb => Some(DeviceClass::Usb),
            Self::Cpu => Some(DeviceClass::Cpu),
            Self::Storage => Some(DeviceClass::Storage),
            Self::Unknown => Some(DeviceClass::Unknown),
        }
    }
}

fn main() -> ExitCode {
    let args = Args::parse();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("hwinfo: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let tree = DeviceTree::new()?;
    let model = collector::collect(&tree)?;

    if args.stats {
        output::text::print_stats(&model);
        return Ok(());
    }
    match args.format {
        Format::Text => output::text::print(&model, args.class.as_class(), args.limit),
        Format::Json => println!("{}", serde_json::to_string_pretty(&model)?),
    }
    Ok(())
}
