//! Viewport helpers for 3D / canvas areas: camera input mapping, HUD text and an axis gizmo.
//!
//! The viewport itself is rendered by *your* wgpu code (see `paint_wgpu`, feature `app`); this module gives you
//! the rect, the CAD-style camera input and 2D overlays drawn on top.
use crate::paint;
use crate::palette;
use crate::theme::{ContextExt, UiExt};
use crate::typography::styles as ty;
use egui::{Align2, Color32, Painter, PointerButton, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

/// Camera-related input extracted from pointer + keyboard for one frame.
///
/// Mapping (CAD-style): orbit = middle-drag or Alt+left-drag; pan = Shift+middle-drag or Shift+Alt+left-drag;
/// zoom = scroll wheel / pinch; `primary_*` = plain left-drag/click for selection and tools.
#[derive(Clone, Copy, Debug, Default)]
pub struct ViewportInput {
    /// Orbit delta in points.
    pub orbit: Vec2,
    /// Pan delta in points.
    pub pan: Vec2,
    /// Zoom delta (positive = zoom in), already smoothed by egui.
    pub zoom: f32,
    /// Pointer position inside the viewport.
    pub pointer: Option<Pos2>,
    pub hovered: bool,
    /// Plain left click (no modifiers).
    pub clicked: bool,
    pub double_clicked: bool,
    /// Plain left drag (selection box / tool drag).
    pub primary_drag: Vec2,
    pub primary_drag_started: bool,
    pub primary_drag_stopped: bool,
}

/// Result of showing a [`Viewport`].
pub struct ViewportOutput {
    pub rect: Rect,
    pub response: Response,
    pub input: ViewportInput,
}

/// Allocates the remaining space as an interactive viewport.
///
/// ```ignore
/// let out = Viewport::new("main").show(ui);
/// camera.orbit(out.input.orbit); camera.pan(out.input.pan); camera.zoom(out.input.zoom);
/// // then render into out.rect with wgpu (egui_wgpu::Callback) and draw HUD overlays:
/// viewport::hud_text(ui.painter(), out.rect, Align2::LEFT_TOP, "Perspective | 60 FPS");
/// ```
pub struct Viewport {
    id: egui::Id,
    background: Option<Color32>,
    min_size: Vec2,
    size: Option<Vec2>,
}

impl Viewport {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self { id: egui::Id::NULL.with(id), background: None, min_size: Vec2::new(64.0, 64.0), size: None }
    }
    /// Fill color painted under your GPU rendering (default: `background`).
    pub fn background(mut self, c: Color32) -> Self {
        self.background = Some(c);
        self
    }
    pub fn size(mut self, s: Vec2) -> Self {
        self.size = Some(s);
        self
    }
    pub fn show(self, ui: &mut Ui) -> ViewportOutput {
        let theme = ui.carbon();
        let size = self.size.unwrap_or_else(|| ui.available_size()).max(self.min_size);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let response = ui.interact(rect, ui.id().with(self.id), Sense::click_and_drag());
        ui.painter().rect_filled(rect, 0.0, self.background.unwrap_or(theme.t.background));
        let mut input = ViewportInput { pointer: response.hover_pos(), hovered: response.hovered(), ..Default::default() };
        let (alt, shift) = ui.input(|i| (i.modifiers.alt, i.modifiers.shift));
        let d = response.drag_delta();
        if response.dragged_by(PointerButton::Middle) {
            if shift {
                input.pan = d;
            } else {
                input.orbit = d;
            }
        } else if response.dragged_by(PointerButton::Primary) {
            if alt {
                if shift {
                    input.pan = d;
                } else {
                    input.orbit = d;
                }
            } else {
                input.primary_drag = d;
            }
        }
        input.primary_drag_started = response.drag_started_by(PointerButton::Primary) && !alt;
        input.primary_drag_stopped = response.drag_stopped_by(PointerButton::Primary);
        input.clicked = response.clicked_by(PointerButton::Primary) && !alt;
        input.double_clicked = response.double_clicked();
        if response.hovered() {
            input.zoom = ui.input(|i| i.smooth_scroll_delta.y * 0.01 + (i.zoom_delta() - 1.0));
        }
        ViewportOutput { rect, response, input }
    }
}

/// Text overlay in a corner of the viewport (e.g. camera mode, FPS).
pub fn hud_text(painter: &Painter, rect: Rect, anchor: Align2, text: &str) {
    let ctx = painter.ctx();
    let t = ctx.carbon();
    let pos = match anchor {
        Align2::LEFT_TOP => rect.left_top() + Vec2::new(12.0, 8.0),
        Align2::RIGHT_TOP => rect.right_top() + Vec2::new(-12.0, 8.0),
        Align2::LEFT_BOTTOM => rect.left_bottom() + Vec2::new(12.0, -8.0),
        _ => rect.right_bottom() + Vec2::new(-12.0, -8.0),
    };
    painter.text(pos, anchor, text, ty::LABEL_01.font_id(), paint::with_alpha(t.t.text_primary, 0.85));
}

/// Draws a 3-axis orientation gizmo. `right`, `up`, `forward` are the camera basis vectors in world space.
///
/// ```ignore
/// viewport::axis_gizmo(ui.painter(), out.rect.right_top() + vec2(-48.0, 48.0), 28.0, cam.right(), cam.up(), cam.forward());
/// ```
pub fn axis_gizmo(painter: &Painter, center: Pos2, radius: f32, right: [f32; 3], up: [f32; 3], forward: [f32; 3]) {
    let colors = [palette::AXIS_X, palette::AXIS_Y, palette::AXIS_Z];
    let names = ["X", "Y", "Z"];
    let mut axes: Vec<(f32, usize, Pos2, bool)> = Vec::new();
    for i in 0..3 {
        for sign in [1.0f32, -1.0] {
            let v = Vec2::new(right[i] * sign, -up[i] * sign) * radius;
            axes.push((forward[i] * sign, i, center + v, sign > 0.0));
        }
    }
    axes.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    painter.circle_filled(center, radius + 10.0, paint::with_alpha(Color32::BLACK, 0.25));
    for (_, i, p, positive) in axes {
        let c = colors[i];
        if positive {
            painter.line_segment([center, p], Stroke::new(2.0, c));
            painter.circle_filled(p, 8.0, c);
            painter.text(p, Align2::CENTER_CENTER, names[i], ty::LABEL_01.font_id(), Color32::BLACK);
        } else {
            painter.circle_filled(p, 6.0, paint::with_alpha(c, 0.45));
        }
    }
}

/// Draws an infinite-looking 2D grid (for orthographic/2D canvases). `origin` is the screen position of world (0,0).
pub fn grid_2d(painter: &Painter, rect: Rect, origin: Pos2, spacing: f32) {
    let t = painter.ctx().carbon();
    let minor = paint::with_alpha(t.t.border_subtle_01, 0.45);
    let major = paint::with_alpha(t.t.border_strong_01, 0.7);
    let p = painter.with_clip_rect(rect);
    let spacing = spacing.max(4.0);
    let start_x = origin.x + ((rect.left() - origin.x) / spacing).floor() * spacing;
    let mut x = start_x;
    let mut i = ((x - origin.x) / spacing).round() as i32;
    while x <= rect.right() {
        p.vline(x, rect.y_range(), Stroke::new(1.0, if i % 5 == 0 { major } else { minor }));
        x += spacing;
        i += 1;
    }
    let start_y = origin.y + ((rect.top() - origin.y) / spacing).floor() * spacing;
    let mut y = start_y;
    let mut j = ((y - origin.y) / spacing).round() as i32;
    while y <= rect.bottom() {
        p.hline(rect.x_range(), y, Stroke::new(1.0, if j % 5 == 0 { major } else { minor }));
        y += spacing;
        j += 1;
    }
    p.hline(rect.x_range(), origin.y, Stroke::new(1.5, palette::AXIS_X.gamma_multiply(0.8)));
    p.vline(origin.x, rect.y_range(), Stroke::new(1.5, palette::AXIS_Y.gamma_multiply(0.8)));
}

/// Queues a wgpu paint callback into `rect` (eframe wgpu backend). Implement `egui_wgpu::CallbackTrait` for your renderer.
#[cfg(feature = "app")]
pub fn paint_wgpu(ui: &Ui, rect: Rect, callback: impl eframe::egui_wgpu::CallbackTrait + 'static) {
    ui.painter().add(eframe::egui_wgpu::Callback::new_paint_callback(rect, callback));
}
