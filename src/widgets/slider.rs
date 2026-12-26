//! Sliders: single value and range.
use super::number::{number_field, NumCfg};
use crate::layout::ControlSize;
use crate::paint;
use crate::theme::UiExt;
use crate::typography::styles as ty;
use egui::emath::Numeric;
use egui::{Id, Key, Rect, Response, Sense, Stroke, Ui, Vec2, Widget, WidgetInfo, WidgetType};

const THUMB: f32 = 14.0;

fn snap(v: f64, min: f64, step: Option<f64>) -> f64 {
    match step {
        Some(s) if s > 0.0 => min + ((v - min) / s).round() * s,
        _ => v,
    }
}

/// Carbon slider with optional numeric input.
///
/// ```ignore
/// ui.add(Slider::new(&mut fov, 20.0..=120.0).label("Field of view").suffix("°"));
/// ```
pub struct Slider<'a, N: Numeric> {
    value: &'a mut N,
    min: f64,
    max: f64,
    step: Option<f64>,
    label: Option<String>,
    suffix: String,
    decimals: Option<usize>,
    show_input: bool,
    width: Option<f32>,
    size: Option<ControlSize>,
    enabled: bool,
    id: Option<Id>,
}

impl<'a, N: Numeric> Slider<'a, N> {
    pub fn new(value: &'a mut N, range: std::ops::RangeInclusive<N>) -> Self {
        Self {
            value,
            min: range.start().to_f64(),
            max: range.end().to_f64(),
            step: if N::INTEGRAL { Some(1.0) } else { None },
            label: None,
            suffix: String::new(),
            decimals: None,
            show_input: true,
            width: None,
            size: None,
            enabled: true,
            id: None,
        }
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    pub fn step(mut self, s: f64) -> Self {
        self.step = Some(s);
        self
    }
    pub fn suffix(mut self, s: impl Into<String>) -> Self {
        self.suffix = s.into();
        self
    }
    pub fn decimals(mut self, d: usize) -> Self {
        self.decimals = Some(d);
        self
    }
    /// Hide the numeric input box.
    pub fn no_input(mut self) -> Self {
        self.show_input = false;
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }
    pub fn size(mut self, s: ControlSize) -> Self {
        self.size = Some(s);
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
    pub fn id(mut self, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id = Some(Id::NULL.with(id));
        self
    }
}

fn track_value(rect: Rect, x: f32, min: f64, max: f64) -> f64 {
    let t = ((x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0) as f64;
    min + (max - min) * t
}

impl<N: Numeric> Widget for Slider<'_, N> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = ui.layer();
        let size = self.size.unwrap_or(theme.control_size());
        let h = size.px();
        let enabled = ui.is_enabled() && self.enabled;
        let total_w = self.width.unwrap_or(crate::paint::avail_width(ui).min(360.0));
        let id = ui.id().with(self.id.unwrap_or_else(|| Id::new(self.value as *const N as usize)));
        let mut v = self.value.to_f64().clamp(self.min, self.max);
        let mut changed = false;
        let input_w = if self.show_input { 72.0 } else { 0.0 };
        let gap = if self.show_input { 12.0 } else { 0.0 };
        let cfg = NumCfg { min: self.min, max: self.max, speed: ((self.max - self.min) / 200.0).max(if N::INTEGRAL { 0.05 } else { 1e-6 }), decimals: self.decimals, integer: N::INTEGRAL, suffix: self.suffix.clone() };

        let mut resp = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                if let Some(lbl) = &self.label {
                    super::field::field_label(ui, lbl, !enabled);
                }
                let (row, _) = ui.allocate_exact_size(Vec2::new(total_w, h), Sense::hover());
                let track = Rect::from_min_max(egui::pos2(row.left() + THUMB * 0.5, row.top()), egui::pos2(row.right() - input_w - gap - THUMB * 0.5, row.bottom()));
                let r = ui.interact(track.expand2(Vec2::new(THUMB * 0.5, 0.0)), id, if enabled { Sense::click_and_drag() } else { Sense::hover() });
                if enabled && (r.dragged() || r.drag_started() || r.clicked()) {
                    if let Some(p) = r.interact_pointer_pos() {
                        let nv = snap(track_value(track, p.x, self.min, self.max), self.min, self.step).clamp(self.min, self.max);
                        if nv != v {
                            v = nv;
                            changed = true;
                        }
                    }
                    r.request_focus();
                }
                if enabled && r.has_focus() {
                    let range = self.max - self.min;
                    let step = self.step.unwrap_or(range / 100.0);
                    let (left, right, home, end) = ui.input(|i| (i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::ArrowDown), i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::ArrowUp), i.key_pressed(Key::Home), i.key_pressed(Key::End)));
                    let before = v;
                    if left {
                        v -= step;
                    }
                    if right {
                        v += step;
                    }
                    if home {
                        v = self.min;
                    }
                    if end {
                        v = self.max;
                    }
                    v = v.clamp(self.min, self.max);
                    changed |= v != before;
                }
                if ui.is_rect_visible(row) {
                    let frac = if self.max > self.min { ((v - self.min) / (self.max - self.min)) as f32 } else { 0.0 };
                    let x = track.left() + track.width() * frac;
                    let cy = row.center().y;
                    let p = ui.painter();
                    let (base, fill, knob) = if enabled { (l.border_strong, t.layer_selected_inverse, t.layer_selected_inverse) } else { (t.border_disabled, t.border_disabled, t.border_disabled) };
                    p.line_segment([egui::pos2(track.left(), cy), egui::pos2(track.right(), cy)], Stroke::new(2.0, base));
                    p.line_segment([egui::pos2(track.left(), cy), egui::pos2(x, cy)], Stroke::new(2.0, fill));
                    let rad = if r.hovered() || r.dragged() { THUMB * 0.5 + 1.0 } else { THUMB * 0.5 };
                    p.circle_filled(egui::pos2(x, cy), rad, knob);
                    if r.has_focus() && enabled {
                        p.circle_stroke(egui::pos2(x, cy), rad + 2.0, Stroke::new(2.0, t.focus));
                    }
                }
                if self.show_input {
                    let box_rect = Rect::from_min_size(egui::pos2(row.right() - input_w, row.top()), Vec2::new(input_w, h));
                    let hovered = enabled && ui.rect_contains_pointer(box_rect);
                    let nid = id.with("num");
                    let editing = ui.data(|d| d.get_temp::<String>(nid.with("editing"))).is_some();
                    super::field::paint_field(ui, box_rect, &l, t, super::field::FieldState { hovered, focused: editing, disabled: !enabled, ..Default::default() });
                    let nr = number_field(ui, nid, box_rect, &mut v, &cfg, 8.0, enabled, true);
                    if nr.changed() {
                        changed = true;
                    }
                }
                let _ = (ty::LABEL_01, paint::R0);
                r
            })
            .inner;
        if changed {
            *self.value = N::from_f64(snap(v, self.min, self.step).clamp(self.min, self.max));
            resp.mark_changed();
        }
        let lbl = self.label.clone().unwrap_or_default();
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Slider, enabled, lbl.clone()));
        resp
    }
}

/// Two-thumb range slider (`lo <= hi`).
pub struct RangeSlider<'a> {
    lo: &'a mut f64,
    hi: &'a mut f64,
    min: f64,
    max: f64,
    label: Option<String>,
    width: Option<f32>,
    enabled: bool,
    id: Option<Id>,
}

impl<'a> RangeSlider<'a> {
    pub fn new(lo: &'a mut f64, hi: &'a mut f64, range: std::ops::RangeInclusive<f64>) -> Self {
        Self { lo, hi, min: *range.start(), max: *range.end(), label: None, width: None, enabled: true, id: None }
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
    pub fn id(mut self, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id = Some(Id::NULL.with(id));
        self
    }
}

impl Widget for RangeSlider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = ui.layer();
        let h = theme.control_size().px();
        let enabled = ui.is_enabled() && self.enabled;
        let w = self.width.unwrap_or(crate::paint::avail_width(ui).min(360.0));
        let id = ui.id().with(self.id.unwrap_or_else(|| Id::new(self.lo as *const f64 as usize)));
        let mut changed = false;
        let (min, max) = (self.min, self.max);
        let lo = &mut *self.lo;
        let hi = &mut *self.hi;
        let mut resp = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                if let Some(lbl) = &self.label {
                    super::field::field_label(ui, lbl, !enabled);
                }
                let (row, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
                let track = Rect::from_min_max(egui::pos2(row.left() + THUMB * 0.5, row.top()), egui::pos2(row.right() - THUMB * 0.5, row.bottom()));
                let r = ui.interact(row, id, if enabled { Sense::click_and_drag() } else { Sense::hover() });
                let active_id = id.with("active");
                if r.drag_started() || r.clicked() {
                    if let Some(p) = r.interact_pointer_pos() {
                        let v = track_value(track, p.x, min, max);
                        let which = if (v - *lo).abs() <= (v - *hi).abs() { 0u8 } else { 1u8 };
                        ui.data_mut(|d| d.insert_temp(active_id, which));
                    }
                }
                if enabled && (r.dragged() || r.clicked()) {
                    if let Some(p) = r.interact_pointer_pos() {
                        let v = track_value(track, p.x, min, max);
                        let which = ui.data(|d| d.get_temp::<u8>(active_id)).unwrap_or(0);
                        if which == 0 {
                            let nv = v.min(*hi);
                            changed |= nv != *lo;
                            *lo = nv;
                        } else {
                            let nv = v.max(*lo);
                            changed |= nv != *hi;
                            *hi = nv;
                        }
                    }
                }
                let fx = |v: f64| track.left() + track.width() * ((v - min) / (max - min).max(1e-12)) as f32;
                let cy = row.center().y;
                let p = ui.painter();
                let (base, fill) = if enabled { (l.border_strong, t.layer_selected_inverse) } else { (t.border_disabled, t.border_disabled) };
                p.line_segment([egui::pos2(track.left(), cy), egui::pos2(track.right(), cy)], Stroke::new(2.0, base));
                p.line_segment([egui::pos2(fx(*lo), cy), egui::pos2(fx(*hi), cy)], Stroke::new(2.0, fill));
                for v in [*lo, *hi] {
                    p.circle_filled(egui::pos2(fx(v), cy), THUMB * 0.5, fill);
                }
                r
            })
            .inner;
        if changed {
            resp.mark_changed();
        }
        resp
    }
}
