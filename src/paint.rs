//! Low-level painting helpers shared by all Carbon widgets.
use crate::theme::Tokens;
use crate::typography::TypeStyle;
use egui::epaint::StrokeKind;
use egui::text::{LayoutJob, TextWrapping};
use egui::{Color32, CornerRadius, Galley, Id, Painter, Pos2, Rect, Response, Stroke, Ui, Vec2};
use std::sync::Arc;

/// Carbon components have square corners.
pub const R0: CornerRadius = CornerRadius::ZERO;

pub fn fill(p: &Painter, rect: Rect, color: Color32) {
    p.rect_filled(rect, R0, color);
}

/// Strokes the inside edge of `rect`.
pub fn outline(p: &Painter, rect: Rect, width: f32, color: Color32) {
    p.rect_stroke(rect, R0, Stroke::new(width, color), StrokeKind::Inside);
}

/// Carbon focus ring: 2px `focus` + 1px `focus_inset` inside it.
pub fn focus_ring(p: &Painter, rect: Rect, t: &Tokens) {
    p.rect_stroke(rect, R0, Stroke::new(2.0, t.focus), StrokeKind::Inside);
    p.rect_stroke(rect.shrink(2.0), R0, Stroke::new(1.0, t.focus_inset), StrokeKind::Inside);
}

/// 2px inset focus ring without the inner inset line (for dense rows).
pub fn focus_outline(p: &Painter, rect: Rect, t: &Tokens) {
    p.rect_stroke(rect, R0, Stroke::new(2.0, t.focus), StrokeKind::Inside);
}

pub fn bottom_border(p: &Painter, rect: Rect, width: f32, color: Color32) {
    p.rect_filled(Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - width), rect.right_bottom()), R0, color);
}

pub fn left_border(p: &Painter, rect: Rect, width: f32, color: Color32) {
    p.rect_filled(Rect::from_min_max(rect.left_top(), Pos2::new(rect.left() + width, rect.bottom())), R0, color);
}

/// Lays out single-line text with a placeholder color (the real color is applied when painting).
pub fn layout(ui: &Ui, text: &str, ts: TypeStyle) -> Arc<Galley> {
    ui.painter().layout_no_wrap(text.to_owned(), ts.font_id(), Color32::PLACEHOLDER)
}

/// Lays out text wrapped at `width`.
pub fn layout_wrapped(ui: &Ui, text: &str, ts: TypeStyle, width: f32) -> Arc<Galley> {
    ui.painter().layout(text.to_owned(), ts.font_id(), Color32::PLACEHOLDER, width)
}

/// Single-line text truncated with an ellipsis when wider than `max_width`.
pub fn layout_truncated(ui: &Ui, text: &str, ts: TypeStyle, max_width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), ts.font_id(), Color32::PLACEHOLDER);
    job.wrap = TextWrapping { max_width: max_width.max(1.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    ui.painter().layout_job(job)
}

/// Paints `galley` vertically centered at `center_y`, starting at `x`.
pub fn text_left_center(p: &Painter, x: f32, center_y: f32, galley: Arc<Galley>, color: Color32) {
    let pos = Pos2::new(x, center_y - galley.size().y * 0.5);
    p.galley(pos, galley, color);
}

pub fn text_center(p: &Painter, center: Pos2, galley: Arc<Galley>, color: Color32) {
    let pos = center - galley.size() * 0.5;
    p.galley(pos, galley, color);
}

pub fn text_right_center(p: &Painter, right: f32, center_y: f32, galley: Arc<Galley>, color: Color32) {
    let pos = Pos2::new(right - galley.size().x, center_y - galley.size().y * 0.5);
    p.galley(pos, galley, color);
}

/// Width of a single line of text in the given style.
pub fn text_width(ui: &Ui, text: &str, ts: TypeStyle) -> f32 {
    layout(ui, text, ts).size().x
}

/// Multiplies the alpha of `c` by `a` (0..1).
pub fn with_alpha(c: Color32, a: f32) -> Color32 {
    let [r, g, b, al] = c.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, ((al as f32) * a.clamp(0.0, 1.0)).round() as u8)
}

/// Replaces the alpha of `c` (0..1).
pub fn set_alpha(c: Color32, a: f32) -> Color32 {
    let [r, g, b, _] = c.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Smoothly animates between `base` and `target` as `on` toggles (Carbon fast-02 motion).
pub fn fade(ui: &Ui, id: Id, on: bool, base: Color32, target: Color32) -> Color32 {
    let t = ui.ctx().animate_bool_with_time(id, on, crate::motion::FAST_01);
    if t <= 0.0 {
        base
    } else if t >= 1.0 {
        target
    } else {
        base.lerp_to_gamma(target, t)
    }
}

/// Pointer interaction state of a widget response.
#[derive(Clone, Copy, Debug, Default)]
pub struct Interaction {
    pub hovered: bool,
    pub active: bool,
    pub focused: bool,
    pub enabled: bool,
}

impl Interaction {
    pub fn of(resp: &Response) -> Self {
        let enabled = resp.enabled();
        Self { hovered: enabled && resp.hovered(), active: enabled && resp.is_pointer_button_down_on(), focused: enabled && resp.has_focus(), enabled }
    }
}

/// Rect of size `size` centered vertically inside `rect`, starting at `x`.
pub fn rect_at_left(rect: Rect, x: f32, size: Vec2) -> Rect {
    Rect::from_min_size(Pos2::new(x, rect.center().y - size.y * 0.5), size)
}

/// Draws a check mark (two line segments) inside `rect`.
pub fn check_mark(p: &Painter, rect: Rect, color: Color32, width: f32) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let a = c + Vec2::new(-0.28 * s, 0.02 * s);
    let b = c + Vec2::new(-0.07 * s, 0.24 * s);
    let d = c + Vec2::new(0.30 * s, -0.22 * s);
    p.line_segment([a, b], Stroke::new(width, color));
    p.line_segment([b, d], Stroke::new(width, color));
}

/// Available width limited to the visible clip rect (robust inside docked tabs / scroll areas).
pub fn avail_width(ui: &Ui) -> f32 {
    let w = ui.available_width();
    let visible = ui.clip_rect().right() - ui.cursor().left();
    if visible.is_finite() && visible > 0.0 {
        w.min(visible)
    } else {
        w
    }
}
