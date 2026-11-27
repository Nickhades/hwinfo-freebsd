//! 概览页左侧 SMBIOS 摘要卡。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n;
use core_rs::model::HardwareModel;

use super::detail_common::{muted, opt, title};

pub fn build(model: &HardwareModel) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 6);
    card.add_css_class("card");
    if let Some(smbios) = &model.smbios {
        card.append(&title(&format!(
            "{} {}",
            opt(&smbios.system.manufacturer),
            opt(&smbios.system.product)
        )));
        for (key, value) in [
            (
                "BIOS",
                format!("{} {}", opt(&smbios.bios.vendor), opt(&smbios.bios.version)),
            ),
            ("BIOS 日期", opt(&smbios.bios.date).to_owned()),
            (
                "主板",
                format!(
                    "{} {}",
                    opt(&smbios.board.manufacturer),
                    opt(&smbios.board.product)
                ),
            ),
            (
                "SMBIOS",
                format!(
                    "{}.{} · entry v{}",
                    smbios.table_major, smbios.table_minor, smbios.entry_point_type
                ),
            ),
            ("序列号", opt(&smbios.system.serial).to_owned()),
        ] {
            let row = gtk::Label::new(Some(&format!("{}: {value}", i18n::text(key))));
            row.set_xalign(0.0);
            row.set_selectable(true);
            row.add_css_class("field-value");
            card.append(&row);
        }
    } else {
        muted(&card, "SMBIOS 不可用");
    }
    card
}
