//! hwinfo CLI —— W1 版本：设备树 text/json 输出。

mod output;
mod tui;

use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, ValueEnum};
use core_rs::collector;
use core_rs::i18n::{self, Lang};
use core_rs::model::DeviceClass;
use core_rs::tree::DeviceTree;

#[derive(Debug, Parser)]
#[command(
    name = "hwinfo",
    version,
    about = "FreeBSD hardware information / 硬件信息采集"
)]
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
    /// 导出报告到文件（.json = 完整 JSON，.txt = HWiNFO 风格文本）
    #[arg(long, value_name = "PATH")]
    export: Option<PathBuf>,
    /// 语言：zh / en（默认读 HWINFO_LANG，否则中文）
    #[arg(long, value_enum)]
    lang: Option<CliLang>,
    /// 禁用 ANSI 颜色
    #[arg(long)]
    no_color: bool,
    /// 强制全屏 TUI（交互式终端）
    #[arg(long)]
    tui: bool,
    /// 强制纯文本模式（不自动进入 TUI）
    #[arg(long)]
    no_tui: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum CliLang {
    Zh,
    En,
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
    i18n::init_from_env();
    if let Some(lang) = args.lang {
        i18n::set_lang(match lang {
            CliLang::Zh => Lang::Zh,
            CliLang::En => Lang::En,
        });
    }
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

    if let Some(path) = &args.export {
        let is_text = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"));
        let content = if is_text {
            core_rs::report::text(&model)
        } else {
            format!("{}\n", serde_json::to_string_pretty(&model)?)
        };
        std::fs::write(path, content)?;
        eprintln!("hwinfo: 报告已写入 {}", path.display());
        return Ok(());
    }
    if args.stats {
        output::stats::print_stats(&model);
        return Ok(());
    }
    match args.format {
        Format::Text => {
            let interactive = args.tui
                || (!args.no_tui
                    && std::io::stdout().is_terminal()
                    && !args.stats
                    && args.export.is_none());
            if interactive {
                tui::run(model)?;
                return Ok(());
            }
            let style = output::style::Style::detect(args.no_color);
            output::dashboard::print(&model, args.class.as_class(), args.limit, style);
        }
        Format::Json => println!("{}", serde_json::to_string_pretty(&model)?),
    }
    Ok(())
}
