//! 内嵌 SVG 图标：统一线框风格，避免 Emoji 在不同字体下失真。

use std::cell::RefCell;
use std::collections::HashMap;

use gtk4 as gtk;

const BRAND_SVG: &[u8] = include_bytes!("../../../assets/icon/icon.svg");
const CPU_SVG: &[u8] = include_bytes!("../../../assets/icons/cpu.svg");
const BRIDGE_SVG: &[u8] = include_bytes!("../../../assets/icons/bridge.svg");
const DISK_SVG: &[u8] = include_bytes!("../../../assets/icons/disk.svg");
const DISPLAY_SVG: &[u8] = include_bytes!("../../../assets/icons/display.svg");
const NETWORK_SVG: &[u8] = include_bytes!("../../../assets/icons/network.svg");
const USB_SVG: &[u8] = include_bytes!("../../../assets/icons/usb.svg");
const AUDIO_SVG: &[u8] = include_bytes!("../../../assets/icons/audio.svg");
const CHIP_SVG: &[u8] = include_bytes!("../../../assets/icons/chip.svg");
const STORAGE_SVG: &[u8] = include_bytes!("../../../assets/icons/storage.svg");
const TOOL_SVG: &[u8] = include_bytes!("../../../assets/icons/tool.svg");
const PIN_SVG: &[u8] = include_bytes!("../../../assets/icons/pin.svg");

thread_local! {
    static CACHE: RefCell<HashMap<&'static str, gtk::gdk::Texture>> = RefCell::new(HashMap::new());
}

fn source(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "cpu" => CPU_SVG,
        "bridge" => BRIDGE_SVG,
        "disk" => DISK_SVG,
        "display" => DISPLAY_SVG,
        "network" => NETWORK_SVG,
        "usb" => USB_SVG,
        "audio" => AUDIO_SVG,
        "chip" => CHIP_SVG,
        "storage" => STORAGE_SVG,
        "tool" => TOOL_SVG,
        "pin" => PIN_SVG,
        _ => return None,
    })
}

/// 取图标纹理；未知名称返回 None，由控件回退到文字/标准图标。
pub fn texture(name: &str) -> Option<gtk::gdk::Texture> {
    let source = source(name)?;
    CACHE.with(|cache| {
        if let Some(texture) = cache.borrow().get(name) {
            return Some(texture.clone());
        }
        let bytes = gtk::glib::Bytes::from_static(source);
        let texture = gtk::gdk::Texture::from_bytes(&bytes).ok()?;
        cache
            .borrow_mut()
            .insert(source_name(name), texture.clone());
        Some(texture)
    })
}

fn source_name(name: &str) -> &'static str {
    // 只缓存已知键；`source()` 已过滤，因此这里安全映射回静态串。
    match name {
        "cpu" => "cpu",
        "bridge" => "bridge",
        "disk" => "disk",
        "display" => "display",
        "network" => "network",
        "usb" => "usb",
        "audio" => "audio",
        "chip" => "chip",
        "storage" => "storage",
        "tool" => "tool",
        "pin" => "pin",
        _ => "tool",
    }
}

pub fn brand_image() -> gtk::Image {
    let bytes = gtk::glib::Bytes::from_static(BRAND_SVG);
    match gtk::gdk::Texture::from_bytes(&bytes) {
        Ok(texture) => {
            let image = gtk::Image::from_paintable(Some(&texture));
            image.set_pixel_size(22);
            image
        }
        Err(_) => gtk::Image::from_icon_name("applications-system-symbolic"),
    }
}
