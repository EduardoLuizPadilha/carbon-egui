//! Typography helpers: Carbon type styles with semantic text colors.
//!
//! ```ignore
//! text::heading(ui, "Project settings");
//! text::label(ui, "Name");
//! text::helper(ui, "Shown in the title bar");
//! ```
use crate::theme::UiExt;
use crate::typography::{styles as ty, TypeStyle};
use egui::{Color32, Response, RichText, Ui};

/// Semantic text color role.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TextColor {
    #[default]
    Primary,
    Secondary,
    Helper,
    Placeholder,
    Disabled,
    Error,
    Link,
    OnColor,
    Inverse,
    Success,
    Warning,
    Info,
}

impl TextColor {
    pub fn resolve(self, ui: &Ui) -> Color32 {
        let t = ui.carbon();
        let t = &t.t;
        match self {
            TextColor::Primary => t.text_primary,
            TextColor::Secondary => t.text_secondary,
            TextColor::Helper => t.text_helper,
            TextColor::Placeholder => t.text_placeholder,
            TextColor::Disabled => t.text_disabled,
            TextColor::Error => t.text_error,
            TextColor::Link => t.link_primary,
            TextColor::OnColor => t.text_on_color,
            TextColor::Inverse => t.text_inverse,
            TextColor::Success => t.support_success,
            TextColor::Warning => t.support_warning,
            TextColor::Info => t.support_info,
        }
    }
}

/// Builds `RichText` in a type style/color.
pub fn rich(ui: &Ui, style: TypeStyle, color: TextColor, text: impl Into<String>) -> RichText {
    RichText::new(text).font(style.font_id()).color(color.resolve(ui))
}

/// Adds a label in an arbitrary type style and color role.
pub fn styled(ui: &mut Ui, style: TypeStyle, color: TextColor, text: impl Into<String>) -> Response {
    let rt = rich(ui, style, color, text);
    ui.label(rt)
}

/// Page/panel title (heading-03, 20px).
pub fn title(ui: &mut Ui, text: impl Into<String>) -> Response {
    styled(ui, ty::HEADING_03, TextColor::Primary, text)
}
/// Large title (heading-04, 28px).
pub fn heading(ui: &mut Ui, text: impl Into<String>) -> Response {
    styled(ui, ty::HEADING_04, TextColor::Primary, text)
}
/// Section heading (productive heading-02, 16px semibold).
pub fn section(ui: &mut Ui, text: impl Into<String>) -> Response {
    styled(ui, ty::HEADING_COMPACT_02, TextColor::Primary, text)
}
/// Compact heading (14px semibold).
pub fn subheading(ui: &mut Ui, text: impl Into<String>) -> Response {
    styled(ui, ty::HEADING_COMPACT_01, TextColor::Primary, text)
}
/// Body text (body-short-01, 14px).
pub fn body(ui: &mut Ui, text: impl Into<String>) -> Response {
    styled(ui, ty::BODY_SHORT_01, TextColor::Primary, text)
}
/// Secondary body text.
pub fn secondary(ui: &mut Ui, text: impl Into<String>) -> Response {
    styled(ui, ty::BODY_SHORT_01, TextColor::Secondary, text)
}
/// Field label (label-01, 12px, secondary).
pub fn label(ui: &mut Ui, text: impl Into<String>) -> Response {
    styled(ui, ty::LABEL_01, TextColor::Secondary, text)
}
/// Helper text under fields (helper-text-01, 12px).
pub fn helper(ui: &mut Ui, text: impl Into<String>) -> Response {
    styled(ui, ty::HELPER_TEXT_01, TextColor::Helper, text)
}
/// Caption / legal text (12px secondary).
pub fn caption(ui: &mut Ui, text: impl Into<String>) -> Response {
    styled(ui, ty::CAPTION_01, TextColor::Secondary, text)
}
/// Error text (12px).
pub fn error(ui: &mut Ui, text: impl Into<String>) -> Response {
    styled(ui, ty::HELPER_TEXT_01, TextColor::Error, text)
}
/// Monospace code text (code-01, 12px).
pub fn code(ui: &mut Ui, text: impl Into<String>) -> Response {
    styled(ui, ty::CODE_01, TextColor::Primary, text)
}
/// Monospace code text 14px (code-02).
pub fn code_lg(ui: &mut Ui, text: impl Into<String>) -> Response {
    styled(ui, ty::CODE_02, TextColor::Primary, text)
}
/// Display text (display-01 light, 42px).
pub fn display(ui: &mut Ui, text: impl Into<String>) -> Response {
    styled(ui, ty::DISPLAY_01, TextColor::Primary, text)
}
