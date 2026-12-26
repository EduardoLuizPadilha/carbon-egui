//! Shared field chrome for inputs, dropdowns and number fields (label, helper text, borders, focus).
use crate::icons::Icon;
use crate::paint;
use crate::theme::{LayerTokens, Tokens, UiExt};
use crate::typography::styles as ty;
use egui::{Rect, Sense, Ui, Vec2};

#[derive(Clone, Copy, Debug, Default)]
#[allow(dead_code)]
pub(crate) struct FieldState {
    pub hovered: bool,
    pub focused: bool,
    pub invalid: bool,
    pub warning: bool,
    pub disabled: bool,
    pub read_only: bool,
    pub open: bool,
}

/// Paints the Carbon field background, bottom border, and invalid/focus outlines.
pub(crate) fn paint_field(ui: &Ui, rect: Rect, l: &LayerTokens, t: &Tokens, s: FieldState) {
    let p = ui.painter();
    let bg = if s.read_only {
        egui::Color32::TRANSPARENT
    } else if s.hovered && !s.disabled && !s.focused {
        l.field_hover
    } else {
        l.field
    };
    paint::fill(p, rect, bg);
    let border = if s.disabled {
        t.border_disabled
    } else if s.read_only {
        l.border_subtle
    } else {
        l.border_strong
    };
    paint::bottom_border(p, rect, 1.0, border);
    if s.invalid && !s.disabled {
        paint::outline(p, rect, 2.0, t.support_error);
    }
    if (s.focused || s.open) && !s.disabled && !s.read_only {
        paint::outline(p, rect, 2.0, t.focus);
    }
}

/// Text shown below a field.
pub(crate) struct Footer<'a> {
    pub helper: Option<&'a str>,
    pub error: Option<&'a str>,
    pub warning: Option<&'a str>,
}

pub(crate) fn footer(ui: &mut Ui, f: &Footer, disabled: bool) {
    let t = ui.carbon();
    let t = &t.t;
    if let Some(e) = f.error {
        ui.label(ty::HELPER_TEXT_01.rich(e, t.text_error));
    } else if let Some(w) = f.warning {
        ui.label(ty::HELPER_TEXT_01.rich(w, t.text_primary));
    } else if let Some(h) = f.helper {
        ui.label(ty::HELPER_TEXT_01.rich(h, if disabled { t.text_disabled } else { t.text_helper }));
    }
}

pub(crate) fn field_label(ui: &mut Ui, label: &str, disabled: bool) {
    let t = ui.carbon();
    ui.label(ty::LABEL_01.rich(label, if disabled { t.t.text_disabled } else { t.t.text_secondary }));
}

/// Lays out `label / field / footer` vertically and calls `add_field` with the field rect.
pub(crate) fn decorated<R>(
    ui: &mut Ui,
    label: Option<&str>,
    footer_info: &Footer,
    width: f32,
    height: f32,
    disabled: bool,
    add_field: impl FnOnce(&mut Ui, Rect) -> R,
) -> R {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        if let Some(l) = label {
            field_label(ui, l, disabled);
        }
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
        let r = add_field(ui, rect);
        footer(ui, footer_info, disabled);
        r
    })
    .inner
}

/// Draws a small status icon (error / warning) at the right edge of a field; returns the x where content must stop.
pub(crate) fn status_icon(ui: &Ui, rect: Rect, t: &Tokens, invalid: bool, warning: bool) -> f32 {
    let mut right = rect.right();
    if invalid || warning {
        let (icon, color) = if invalid { (Icon::ErrorFilled, t.support_error) } else { (Icon::WarningAltFilled, t.support_warning) };
        right -= 16.0;
        icon.paint(ui, Rect::from_center_size(egui::pos2(right, rect.center().y), Vec2::splat(16.0)), color);
        right -= 8.0;
    }
    right
}
