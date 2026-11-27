//! 浅色主题色表 + 公共选择器。

use super::COMMON_CSS;

/// 生成完整 CSS（@define-color 变量 + 公共选择器）。
pub fn css() -> String {
    let mut css = String::new();
    for line in [
        "@define-color record_red #e74c3c;",
        "@define-color bg-base #f7fafc;",
        "@define-color bg-panel #ffffff;",
        "@define-color fg-primary #1a202c;",
        "@define-color fg-dim #4a5568;",
        "@define-color accent #2b6cb0;",
        "@define-color border #e2e8f0;",
        "@define-color warn-bg #fff3cd;",
        "@define-color warn-fg #8a6d3b;",
        "@define-color good #2f855a;",
        "@define-color warn #b7791f;",
        "@define-color bad #c53030;",
        "@define-color badge-bg #ebf4ff;",
        "@define-color badge-fg #2b6cb0;",
    ] {
        css.push_str(line);
    }
    css.push_str(COMMON_CSS);
    css
}
