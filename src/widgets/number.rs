//! Numeric fields: [`NumberInput`] (labelled, with steppers) and [`ScrubField`] (compact drag-to-edit, for inspectors).
use super::field::{self, FieldState, Footer};
use crate::icons::Icon;
use crate::layout::ControlSize;
use crate::paint::{self, Interaction};
use crate::theme::UiExt;
use crate::typography::styles as ty;
use egui::emath::Numeric;
use egui::text::{CCursor, CCursorRange};
use egui::{Align, Color32, CursorIcon, Frame, Id, Key, Margin, Rect, Response, Sense, TextEdit, Ui, Vec2, Widget, WidgetInfo, WidgetType};

/// Behaviour shared by numeric fields.
#[derive(Clone, Debug)]
pub(crate) struct NumCfg {
    pub min: f64,
    pub max: f64,
    pub speed: f64,
    pub decimals: Option<usize>,
    pub integer: bool,
    pub suffix: String,
}

pub(crate) fn format_num(v: f64, cfg: &NumCfg) -> String {
    let mut s = if cfg.integer {
        format!("{}", v.round() as i64)
    } else if let Some(d) = cfg.decimals {
        format!("{:.*}", d, v)
    } else {
        let s = format!("{:.4}", v);
        let s = s.trim_end_matches('0').trim_end_matches('.').to_owned();
        if s.is_empty() || s == "-" {
            "0".to_owned()
        } else {
            s
        }
    };
    if !cfg.suffix.is_empty() {
        s.push_str(&cfg.suffix);
    }
    s
}

fn parse_num(text: &str, cfg: &NumCfg) -> Option<f64> {
    let t = text.trim().trim_end_matches(cfg.suffix.as_str()).trim().replace(',', ".");
    // tiny expression support: "a+b", "a-b", "a*b", "a/b"
    if let Ok(v) = t.parse::<f64>() {
        return Some(v);
    }
    for op in ['*', '/', '+', '-'] {
        if let Some(idx) = t.rfind(op) {
            if idx > 0 {
                let (a, b) = (t[..idx].trim().parse::<f64>().ok()?, t[idx + 1..].trim().parse::<f64>().ok()?);
                return Some(match op {
                    '*' => a * b,
                    '/' => a / b,
                    '+' => a + b,
                    _ => a - b,
                });
            }
        }
    }
    None
}

/// Draggable + click-to-type number editor drawn into `rect` (chrome is painted by the caller).
/// Returns a response whose `changed()` is set when `value` was modified.
pub(crate) fn number_field(ui: &mut Ui, id: Id, rect: Rect, value: &mut f64, cfg: &NumCfg, pad_x: f32, enabled: bool, align_right: bool) -> Response {
    let theme = ui.carbon();
    let t = &theme.t;
    let editing_id = id.with("editing");
    let mut buf: Option<String> = ui.data(|d| d.get_temp::<String>(editing_id));
    let sense = if enabled { Sense::click_and_drag() } else { Sense::hover() };
    let mut resp = ui.interact(rect, id, sense);
    let mut changed = false;

    if let Some(text) = buf.as_mut() {
        let inner = Rect::from_min_max(rect.min + Vec2::new(pad_x, 0.0), rect.max - Vec2::new(pad_x, 0.0));
        let te_id = id.with("te");
        let first = !ui.ctx().memory(|m| m.has_focus(te_id));
        let out = ui
            .scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                TextEdit::singleline(text)
                    .id(te_id)
                    .frame(Frame::NONE)
                    .margin(Margin::ZERO)
                    .font(ty::BODY_COMPACT_01.font_id())
                    .text_color(t.text_primary)
                    .horizontal_align(if align_right { Align::RIGHT } else { Align::LEFT })
                    .vertical_align(Align::Center)
                    .min_size(inner.size())
                    .desired_width(inner.width())
                    .show(ui)
            })
            .inner;
        if first {
            out.response.response.request_focus();
            let mut st = out.state.clone();
            st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(text.chars().count()))));
            TextEdit::store_state(ui.ctx(), te_id, st);
        }
        let cancel = ui.input(|i| i.key_pressed(Key::Escape));
        if out.response.response.lost_focus() {
            if !cancel {
                if let Some(v) = parse_num(text, cfg) {
                    let nv = v.clamp(cfg.min, cfg.max);
                    if nv != *value {
                        *value = nv;
                        changed = true;
                    }
                }
            }
            buf = None;
        }
    } else {
        // Static display + scrubbing.
        if enabled && resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        if resp.dragged() {
            let mods = ui.input(|i| i.modifiers);
            let mult = if mods.shift { 0.1 } else if mods.ctrl || mods.command { 10.0 } else { 1.0 };
            let dx = resp.drag_delta().x as f64;
            let nv = (*value + dx * cfg.speed * mult).clamp(cfg.min, cfg.max);
            let nv = if cfg.integer { nv.round() } else { nv };
            if nv != *value {
                *value = nv;
                changed = true;
            }
        }
        if resp.clicked() && enabled {
            buf = Some(format_num(*value, &NumCfg { suffix: String::new(), ..cfg.clone() }));
        }
        if ui.is_rect_visible(rect) {
            let g = paint::layout(ui, &format_num(*value, cfg), ty::BODY_COMPACT_01);
            let col = if enabled { t.text_primary } else { t.text_disabled };
            if align_right {
                paint::text_right_center(ui.painter(), rect.right() - pad_x, rect.center().y, g, col);
            } else {
                paint::text_left_center(ui.painter(), rect.left() + pad_x, rect.center().y, g, col);
            }
        }
    }
    ui.data_mut(|d| match buf {
        Some(b) => {
            d.insert_temp(editing_id, b);
        }
        None => {
            d.remove::<String>(editing_id);
        }
    });
    if changed {
        resp.mark_changed();
    }
    resp
}

/// Labelled numeric input with optional steppers (−/+), drag-to-scrub and typed expressions (`2*3.5`).
///
/// ```ignore
/// ui.add(NumberInput::new(&mut radius).label("Radius").range(0.0..=100.0).step(0.5).suffix(" mm"));
/// ```
pub struct NumberInput<'a, N: Numeric> {
    value: &'a mut N,
    label: Option<String>,
    helper: Option<String>,
    invalid: Option<String>,
    min: f64,
    max: f64,
    step: f64,
    speed: Option<f64>,
    decimals: Option<usize>,
    suffix: String,
    size: Option<ControlSize>,
    width: Option<f32>,
    steppers: bool,
    enabled: bool,
    id: Option<Id>,
}

impl<'a, N: Numeric> NumberInput<'a, N> {
    pub fn new(value: &'a mut N) -> Self {
        Self {
            value,
            label: None,
            helper: None,
            invalid: None,
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            step: if N::INTEGRAL { 1.0 } else { 0.1 },
            speed: None,
            decimals: None,
            suffix: String::new(),
            size: None,
            width: None,
            steppers: true,
            enabled: true,
            id: None,
        }
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    pub fn helper(mut self, h: impl Into<String>) -> Self {
        self.helper = Some(h.into());
        self
    }
    /// Marks the field invalid and shows the message.
    pub fn invalid(mut self, msg: impl Into<String>) -> Self {
        self.invalid = Some(msg.into());
        self
    }
    pub fn range(mut self, r: std::ops::RangeInclusive<N>) -> Self {
        self.min = r.start().to_f64();
        self.max = r.end().to_f64();
        self
    }
    /// Stepper increment.
    pub fn step(mut self, s: f64) -> Self {
        self.step = s;
        self
    }
    /// Drag sensitivity (value change per pixel).
    pub fn speed(mut self, s: f64) -> Self {
        self.speed = Some(s);
        self
    }
    pub fn decimals(mut self, d: usize) -> Self {
        self.decimals = Some(d);
        self
    }
    pub fn suffix(mut self, s: impl Into<String>) -> Self {
        self.suffix = s.into();
        self
    }
    pub fn size(mut self, s: ControlSize) -> Self {
        self.size = Some(s);
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }
    pub fn steppers(mut self, on: bool) -> Self {
        self.steppers = on;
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

impl<N: Numeric> Widget for NumberInput<'_, N> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = ui.layer();
        let size = self.size.unwrap_or(theme.control_size());
        let h = size.px();
        let width = self.width.unwrap_or(crate::paint::avail_width(ui).min(200.0));
        let enabled = ui.is_enabled() && self.enabled;
        let id = ui.id().with(self.id.unwrap_or_else(|| Id::new(self.value as *const N as usize)));
        let cfg = NumCfg {
            min: self.min,
            max: self.max,
            speed: self.speed.unwrap_or(if N::INTEGRAL { 0.25 } else { (self.step / 4.0).max(0.001) }),
            decimals: self.decimals,
            integer: N::INTEGRAL,
            suffix: self.suffix.clone(),
        };
        let footer = Footer { helper: self.helper.as_deref(), error: self.invalid.as_deref(), warning: None };
        let steppers = self.steppers;
        let step = self.step;
        let invalid = self.invalid.is_some();
        let mut v = self.value.to_f64();
        let mut changed = false;
        let mut resp = field::decorated(ui, self.label.as_deref(), &footer, width, h, !enabled, |ui, rect| {
            let btn_w = if steppers { h } else { 0.0 };
            let num_rect = Rect::from_min_max(rect.min, egui::pos2(rect.right() - btn_w * 2.0, rect.bottom()));
            let editing = ui.data(|d| d.get_temp::<String>(id.with("editing"))).is_some();
            let hovered = enabled && ui.rect_contains_pointer(rect);
            field::paint_field(ui, rect, &l, t, FieldState { hovered, focused: editing, invalid, disabled: !enabled, ..Default::default() });
            let mut r = number_field(ui, id, num_rect, &mut v, &cfg, 16.0, enabled, false);
            if steppers {
                for (i, (icon, delta)) in [(Icon::Subtract, -step), (Icon::Add, step)].into_iter().enumerate() {
                    let br = Rect::from_min_size(egui::pos2(rect.right() - btn_w * (2 - i) as f32, rect.top()), Vec2::new(btn_w, h));
                    let bid = id.with(("step", i));
                    let br_resp = ui.interact(br, bid, if enabled { Sense::click() } else { Sense::hover() });
                    let it = Interaction::of(&br_resp);
                    let bg = if it.active { l.layer_active } else if it.hovered { l.layer_hover } else { egui::Color32::TRANSPARENT };
                    paint::fill(ui.painter(), br, bg);
                    icon.paint(ui, Rect::from_center_size(br.center(), Vec2::splat(16.0)), if enabled { t.icon_primary } else { t.icon_disabled });
                    if br_resp.clicked() {
                        v = (v + delta).clamp(cfg.min, cfg.max);
                        if cfg.integer {
                            v = v.round();
                        }
                        changed = true;
                        r.mark_changed();
                    }
                }
                ui.painter().vline(rect.right() - btn_w * 2.0, rect.y_range(), egui::Stroke::new(1.0, l.border_subtle));
                ui.painter().vline(rect.right() - btn_w, rect.y_range(), egui::Stroke::new(1.0, l.border_subtle));
            }
            if r.has_focus() || ui.memory(|m| m.has_focus(id.with("te"))) {
                paint::outline(ui.painter(), rect, 2.0, t.focus);
            }
            r
        });
        if resp.changed() || changed {
            *self.value = N::from_f64(v);
            resp.mark_changed();
        }
        let lbl = self.label.clone().unwrap_or_default();
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::DragValue, enabled, lbl.clone()));
        resp
    }
}

/// Compact drag-to-scrub numeric field without chrome labels — the building block of inspector rows.
///
/// ```ignore
/// ui.add(ScrubField::new(&mut transform.scale).prefix("S").prefix_color(palette::AXIS_X).width(80.0));
/// ```
pub struct ScrubField<'a, N: Numeric> {
    value: &'a mut N,
    min: f64,
    max: f64,
    speed: f64,
    decimals: Option<usize>,
    suffix: String,
    prefix: Option<String>,
    prefix_color: Option<Color32>,
    width: Option<f32>,
    size: Option<ControlSize>,
    enabled: bool,
    id: Option<Id>,
}

impl<'a, N: Numeric> ScrubField<'a, N> {
    pub fn new(value: &'a mut N) -> Self {
        Self { value, min: f64::NEG_INFINITY, max: f64::INFINITY, speed: if N::INTEGRAL { 0.25 } else { 0.01 }, decimals: None, suffix: String::new(), prefix: None, prefix_color: None, width: None, size: None, enabled: true, id: None }
    }
    pub fn range(mut self, r: std::ops::RangeInclusive<N>) -> Self {
        self.min = r.start().to_f64();
        self.max = r.end().to_f64();
        self
    }
    pub fn speed(mut self, s: f64) -> Self {
        self.speed = s;
        self
    }
    pub fn decimals(mut self, d: usize) -> Self {
        self.decimals = Some(d);
        self
    }
    pub fn suffix(mut self, s: impl Into<String>) -> Self {
        self.suffix = s.into();
        self
    }
    /// Short text shown on the left (e.g. "X"); typical for vector fields.
    pub fn prefix(mut self, p: impl Into<String>) -> Self {
        self.prefix = Some(p.into());
        self
    }
    pub fn prefix_color(mut self, c: Color32) -> Self {
        self.prefix_color = Some(c);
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

impl<N: Numeric> Widget for ScrubField<'_, N> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = ui.layer();
        let size = self.size.unwrap_or(theme.control_size());
        let h = size.px();
        let width = self.width.unwrap_or(crate::paint::avail_width(ui).min(96.0)).max(40.0);
        let enabled = ui.is_enabled() && self.enabled;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
        let id = ui.id().with(self.id.unwrap_or_else(|| Id::new(self.value as *const N as usize)));
        let cfg = NumCfg { min: self.min, max: self.max, speed: self.speed, decimals: self.decimals, integer: N::INTEGRAL, suffix: self.suffix.clone() };
        let editing = ui.data(|d| d.get_temp::<String>(id.with("editing"))).is_some();
        let hovered = enabled && ui.rect_contains_pointer(rect);
        field::paint_field(ui, rect, &l, t, FieldState { hovered, focused: editing, disabled: !enabled, ..Default::default() });
        let mut pad = 8.0;
        if let Some(p) = &self.prefix {
            let g = paint::layout(ui, p, ty::LABEL_01);
            let w = g.size().x;
            paint::text_left_center(ui.painter(), rect.left() + 8.0, rect.center().y, g, self.prefix_color.unwrap_or(t.text_secondary));
            pad = 8.0 + w + 6.0;
        }
        let mut v = self.value.to_f64();
        let resp = number_field(ui, id, rect, &mut v, &cfg, pad, enabled, false);
        if resp.changed() {
            *self.value = N::from_f64(v);
        }
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::DragValue, enabled, ""));
        resp
    }
}
