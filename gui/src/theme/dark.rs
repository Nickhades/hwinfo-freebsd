//! 暗色主题色表 + 公共选择器。

use super::COMMON_CSS;

/// 生成完整 CSS（@define-color 变量 + 公共选择器）。
pub fn css() -> String {
    let mut css = String::new();
    for line in [
        "@define-color record_red #e74c3c;",
        "@define-color bg-base #16181d;",
        "@define-color bg-panel #1e2128;",
        "@define-color fg-primary #e6e8eb;",
        "@define-color fg-dim #9aa3ad;",
        "@define-color accent #63b3ed;",
        "@define-color border #2d323b;",
        "@define-color warn-bg #4a3b12;",
        "@define-color warn-fg #f6e05e;",
        "@define-color good #68d391;",
        "@define-color warn #f6ad55;",
        "@define-color bad #fc8181;",
        "@define-color badge-bg #1a365d;",
        "@define-color badge-fg #90cdf4;",
    ] {
        css.push_str(line);
    }
    css.push_str(COMMON_CSS);
    css
}
