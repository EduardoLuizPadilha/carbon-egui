//! Selection controls: checkbox, radio button / group, toggle.
use crate::layout::ControlSize;
use crate::paint::{self, Interaction};
use crate::theme::UiExt;
use crate::typography::styles as ty;
use egui::{Color32, Rect, Response, Sense, Stroke, Ui, Vec2, Widget, WidgetInfo, WidgetType};

const BOX: f32 = 16.0;
const GAP: f32 = 8.0;

/// Carbon checkbox bound to a `bool`.
///
/// ```ignore
/// ui.add(Checkbox::new(&mut state.snap, "Snap to grid"));
/// ```
pub struct Checkbox<'a> {
    value: &'a mut bool,
    label: String,
    indeterminate: bool,
    enabled: bool,
    invalid: bool,
    read_only: bool,
}

impl<'a> Checkbox<'a> {
    pub fn new(value: &'a mut bool, label: impl Into<String>) -> Self {
        Self { value, label: label.into(), indeterminate: false, enabled: true, invalid: false, read_only: false }
    }
    /// Shows the mixed state (clicking resolves it to checked).
    pub fn indeterminate(mut self, v: bool) -> Self {
        self.indeterminate = v;
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
    pub fn invalid(mut self, v: bool) -> Self {
        self.invalid = v;
        self
    }
    pub fn read_only(mut self, v: bool) -> Self {
        self.read_only = v;
        self
    }
}

impl Widget for Checkbox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let galley = paint::layout(ui, &self.label, ty::BODY_COMPACT_01);
        let row_h = ControlSize::Xs.px();
        let w = BOX + if self.label.is_empty() { 0.0 } else { GAP + galley.size().x };
        let enabled = ui.is_enabled() && self.enabled;
        let sense = if enabled && !self.read_only { Sense::click() } else { Sense::hover() };
        let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(w, row_h), sense);
        if resp.clicked() {
            *self.value = if self.indeterminate { true } else { !*self.value };
            resp.mark_changed();
        }
        let checked = *self.value;
        let indet = self.indeterminate;
        let label = self.label.clone();
        resp.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, checked, label.clone()));
        if ui.is_rect_visible(rect) {
            let it = Interaction::of(&resp);
            let bx = paint::rect_at_left(rect, rect.left(), Vec2::splat(BOX));
            let line = if !enabled {
                t.border_disabled
            } else if self.invalid {
                t.support_error
            } else {
                t.icon_primary
            };
            let p = ui.painter();
            if checked || indet {
                paint::fill(p, bx, if enabled { t.icon_primary } else { t.border_disabled });
                if indet {
                    p.rect_filled(Rect::from_center_size(bx.center(), Vec2::new(8.0, 2.0)), paint::R0, if enabled { t.icon_inverse } else { t.icon_on_color_disabled });
                } else {
                    paint::check_mark(p, bx.shrink(1.0), if enabled { t.icon_inverse } else { t.icon_on_color_disabled }, 1.6);
                }
            } else {
                paint::outline(p, bx, 1.0, line);
                if self.invalid {
                    paint::outline(p, bx, 2.0, line);
                }
            }
            if !self.label.is_empty() {
                let col = if enabled { t.text_primary } else { t.text_disabled };
                paint::text_left_center(ui.painter(), rect.left() + BOX + GAP, rect.center().y, galley, col);
            }
            if it.focused {
                paint::focus_outline(ui.painter(), bx.expand(2.0), t);
            }
        }
        resp
    }
}

/// A single radio button. Prefer [`RadioGroup`] for the common case.
pub struct RadioButton {
    selected: bool,
    label: String,
    enabled: bool,
}

impl RadioButton {
    pub fn new(selected: bool, label: impl Into<String>) -> Self {
        Self { selected, label: label.into(), enabled: true }
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
}

impl Widget for RadioButton {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let galley = paint::layout(ui, &self.label, ty::BODY_COMPACT_01);
        let row_h = ControlSize::Xs.px();
        let w = BOX + if self.label.is_empty() { 0.0 } else { GAP + galley.size().x };
        let enabled = ui.is_enabled() && self.enabled;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, row_h), if enabled { Sense::click() } else { Sense::hover() });
        let label = self.label.clone();
        let selected = self.selected;
        resp.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, enabled, selected, label.clone()));
        if ui.is_rect_visible(rect) {
            let it = Interaction::of(&resp);
            let c = paint::rect_at_left(rect, rect.left(), Vec2::splat(BOX)).center();
            let line = if enabled { t.icon_primary } else { t.border_disabled };
            let p = ui.painter();
            p.circle_stroke(c, BOX * 0.5 - 0.5, Stroke::new(1.0, line));
            if self.selected {
                p.circle_filled(c, 4.0, line);
            }
            if !self.label.is_empty() {
                let col = if enabled { t.text_primary } else { t.text_disabled };
                paint::text_left_center(ui.painter(), rect.left() + BOX + GAP, rect.center().y, galley, col);
            }
            if it.focused {
                ui.painter().circle_stroke(c, BOX * 0.5 + 2.0, Stroke::new(2.0, t.focus));
            }
        }
        resp
    }
}

/// A group of mutually exclusive radio buttons bound to a value.
///
/// ```ignore
/// ui.add(RadioGroup::new(&mut state.mode, [(Mode::A, "Mode A"), (Mode::B, "Mode B")]));
/// ```
pub struct RadioGroup<'a, T: PartialEq + Clone> {
    value: &'a mut T,
    options: Vec<(T, String)>,
    horizontal: bool,
    legend: Option<String>,
    enabled: bool,
}

impl<'a, T: PartialEq + Clone> RadioGroup<'a, T> {
    pub fn new<S: Into<String>>(value: &'a mut T, options: impl IntoIterator<Item = (T, S)>) -> Self {
        Self { value, options: options.into_iter().map(|(v, s)| (v, s.into())).collect(), horizontal: false, legend: None, enabled: true }
    }
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }
    pub fn legend(mut self, legend: impl Into<String>) -> Self {
        self.legend = Some(legend.into());
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
}

impl<T: PartialEq + Clone> Widget for RadioGroup<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self { value, options, horizontal, legend, enabled } = self;
        let mut changed = false;
        let mut body = |ui: &mut Ui| {
            if let Some(l) = &legend {
                crate::text::label(ui, l.clone());
            }
            for (v, label) in &options {
                let r = ui.add(RadioButton::new(*value == *v, label.clone()).enabled(enabled));
                if r.clicked() && *value != *v {
                    *value = v.clone();
                    changed = true;
                }
            }
        };
        let mut resp = if horizontal {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 24.0;
                body(ui)
            })
            .response
        } else {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                body(ui)
            })
            .response
        };
        if changed {
            resp.mark_changed();
        }
        resp
    }
}

/// Carbon toggle switch.
///
/// ```ignore
/// ui.add(Toggle::new(&mut state.dark, "Dark mode"));
/// ui.add(Toggle::new(&mut state.on, "").state_labels("On", "Off"));
/// ```
pub struct Toggle<'a> {
    value: &'a mut bool,
    label: String,
    state_labels: Option<(String, String)>,
    small: Option<bool>,
    enabled: bool,
}

impl<'a> Toggle<'a> {
    pub fn new(value: &'a mut bool, label: impl Into<String>) -> Self {
        Self { value, label: label.into(), state_labels: None, small: None, enabled: true }
    }
    /// Text shown next to the switch depending on its state (`on`, `off`), e.g. "On" / "Off".
    pub fn state_labels(mut self, on: impl Into<String>, off: impl Into<String>) -> Self {
        self.state_labels = Some((on.into(), off.into()));
        self
    }
    /// Forces the small (32x16) variant; by default it follows the theme density.
    pub fn small(mut self, small: bool) -> Self {
        self.small = Some(small);
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
}

impl Widget for Toggle<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let small = self.small.unwrap_or(theme.control_size() == ControlSize::Xs);
        let (tw, th, knob): (f32, f32, f32) = if small { (32.0, 16.0, 10.0) } else { (48.0, 24.0, 18.0) };
        let text = match &self.state_labels {
            Some((on, off)) => {
                if *self.value {
                    on.clone()
                } else {
                    off.clone()
                }
            }
            None => String::new(),
        };
        let galley = paint::layout(ui, &self.label, ty::BODY_COMPACT_01);
        let state_galley = paint::layout(ui, &text, ty::BODY_COMPACT_01);
        let mut w = tw;
        if !self.label.is_empty() {
            w += 12.0 + galley.size().x;
        }
        if !text.is_empty() {
            w += 8.0 + state_galley.size().x;
        }
        let enabled = ui.is_enabled() && self.enabled;
        let h = th.max(ControlSize::Xs.px());
        let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(w, h), if enabled { Sense::click() } else { Sense::hover() });
        if resp.clicked() {
            *self.value = !*self.value;
            resp.mark_changed();
        }
        let on = *self.value;
        let label = self.label.clone();
        resp.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, on, label.clone()));
        if ui.is_rect_visible(rect) {
            let it = Interaction::of(&resp);
            let k = ui.ctx().animate_bool_with_time(resp.id.with("t"), on, crate::motion::FAST_02);
            let track = paint::rect_at_left(rect, rect.left(), Vec2::new(tw, th));
            let track_col = if !enabled {
                t.border_disabled
            } else if on {
                t.support_success
            } else {
                t.toggle_off
            };
            let p = ui.painter();
            p.rect_filled(track, egui::CornerRadius::same((th / 2.0) as u8), track_col);
            let margin = (th - knob) * 0.5;
            let x0 = track.left() + margin + knob * 0.5;
            let x1 = track.right() - margin - knob * 0.5;
            let cx = x0 + (x1 - x0) * k;
            let knob_col: Color32 = if enabled { t.icon_on_color } else { t.icon_on_color_disabled };
            p.circle_filled(egui::pos2(cx, track.center().y), knob * 0.5, knob_col);
            let mut x = track.right() + 12.0;
            if !self.label.is_empty() {
                let gw = galley.size().x;
                paint::text_left_center(ui.painter(), x, rect.center().y, galley, if enabled { t.text_primary } else { t.text_disabled });
                x += gw + 8.0;
            }
            if !text.is_empty() {
                let gx = if self.label.is_empty() { track.right() + 8.0 } else { x };
                paint::text_left_center(ui.painter(), gx, rect.center().y, state_galley, if enabled { t.text_secondary } else { t.text_disabled });
            }
            if it.focused {
                paint::focus_outline(ui.painter(), track.expand(1.0), t);
            }
        }
        resp
    }
}
