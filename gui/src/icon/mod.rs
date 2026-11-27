//! 品牌图标：内嵌 SVG（currentColor 由 CSS 的 color 控制）。
//!
//! 若 SVG loader 不可用则回退到标准图标名；**绝不 panic**。

use gtk4 as gtk;

const ICON_SVG: &[u8] = include_bytes!("../../../assets/icon/icon.svg");

pub fn brand_image() -> gtk::Image {
    let bytes = gtk::glib::Bytes::from_static(ICON_SVG);
    match gtk::gdk::Texture::from_bytes(&bytes) {
        Ok(texture) => {
            let image = gtk::Image::from_paintable(Some(&texture));
            image.set_pixel_size(22);
            image
        }
        Err(_) => gtk::Image::from_icon_name("applications-system-symbolic"),
    }
}
