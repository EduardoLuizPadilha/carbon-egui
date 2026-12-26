//! Dropdown (select), searchable dropdown and multi-select.
use super::field::{self, FieldState, Footer};
use crate::icons::Icon;
use crate::layout::ControlSize;
use crate::paint::{self, Interaction};
use crate::theme::UiExt;
use crate::typography::styles as ty;
use egui::containers::{Popup, PopupCloseBehavior};
use egui::{Align, Frame, Id, Key, Layout, Margin, Rect, Response, ScrollArea, Sense, Stroke, TextEdit, Ui, Vec2, Widget, WidgetInfo, WidgetType};

#[allow(dead_code)]
struct Chrome<'a> {
    label: Option<&'a str>,
    helper: Option<&'a str>,
    invalid: Option<&'a str>,
    size: ControlSize,
    width: f32,
    enabled: bool,
    id: Id,
}

fn popup_frame(ui: &Ui) -> Frame {
    let l = ui.layer();
    let th = ui.carbon();
    Frame::new()
        .fill(l.layer)
        .stroke(Stroke::NONE)
        .inner_margin(Margin::ZERO)
        .shadow(egui::epaint::Shadow { offset: [0, 2], blur: 6, spread: 0, color: paint::with_alpha(th.t.shadow, 0.6) })
}

fn paint_closed_field(ui: &mut Ui, c: &Chrome, display: &str, placeholder: bool, open: bool, invalid: bool, rect: Rect, resp: &Response) {
    let theme = ui.carbon();
    let t = &theme.t;
    let l = ui.layer();
    let it = Interaction::of(resp);
    field::paint_field(ui, rect, &l, t, FieldState { hovered: it.hovered, focused: it.focused, invalid, disabled: !c.enabled, open, ..Default::default() });
    let right = field::status_icon(ui, rect, t, invalid, false);
    let max_w = (right - rect.left() - 16.0 - 32.0).max(10.0);
    let g = paint::layout_truncated(ui, display, ty::BODY_COMPACT_01, max_w);
    let col = if !c.enabled { t.text_disabled } else if placeholder { t.text_placeholder } else { t.text_primary };
    paint::text_left_center(ui.painter(), rect.left() + 16.0, rect.center().y, g, col);
    let chev = Rect::from_center_size(egui::pos2(rect.right() - 16.0, rect.center().y), Vec2::splat(16.0));
    // rotate by swapping icon
    (if open { Icon::ChevronUp } else { Icon::ChevronDown }).paint(ui, chev, if c.enabled { t.icon_primary } else { t.icon_disabled });
}

fn item_row(ui: &mut Ui, id: Id, text: &str, selected: bool, checkbox: Option<bool>, height: f32, width: f32) -> Response {
    let theme = ui.carbon();
    let t = &theme.t;
    let l = ui.layer();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let _ = id;
    if ui.is_rect_visible(rect) {
        let it = Interaction::of(&resp);
        let bg = if it.hovered { l.layer_hover } else if selected && checkbox.is_none() { l.layer_selected } else { egui::Color32::TRANSPARENT };
        paint::fill(ui.painter(), rect, bg);
        let mut x = rect.left() + 16.0;
        if let Some(on) = checkbox {
            let bx = paint::rect_at_left(rect, x, Vec2::splat(16.0));
            if on {
                paint::fill(ui.painter(), bx, t.icon_primary);
                paint::check_mark(ui.painter(), bx.shrink(1.0), t.icon_inverse, 1.6);
            } else {
                paint::outline(ui.painter(), bx, 1.0, t.icon_primary);
            }
            x += 16.0 + 8.0;
        }
        let g = paint::layout_truncated(ui, text, ty::BODY_COMPACT_01, rect.right() - x - 16.0 - if selected && checkbox.is_none() { 24.0 } else { 0.0 });
        paint::text_left_center(ui.painter(), x, rect.center().y, g, if selected && checkbox.is_none() { t.text_primary } else { t.text_secondary }.gamma_multiply(1.0));
        if selected && checkbox.is_none() {
            Icon::Checkmark.paint(ui, Rect::from_center_size(egui::pos2(rect.right() - 16.0, rect.center().y), Vec2::splat(16.0)), t.icon_primary);
        }
        paint::bottom_border(ui.painter(), rect, 1.0, paint::with_alpha(l.border_subtle, 0.0));
        if it.focused {
            paint::focus_outline(ui.painter(), rect, t);
        }
    }
    resp
}

/// Select-style dropdown bound to a value.
///
/// ```ignore
/// ui.add(Dropdown::new("units", &mut state.unit, [(Unit::Mm, "Millimeters"), (Unit::In, "Inches")]).label("Units"));
/// ui.add(Dropdown::from_labels("mode", &mut state.mode_idx, ["Solid", "Wireframe"]));
/// ```
pub struct Dropdown<'a, T: PartialEq + Clone> {
    id: Id,
    value: &'a mut T,
    options: Vec<(T, String)>,
    label: Option<String>,
    helper: Option<String>,
    invalid: Option<String>,
    placeholder: String,
    size: Option<ControlSize>,
    width: Option<f32>,
    searchable: bool,
    enabled: bool,
}

impl<'a, T: PartialEq + Clone> Dropdown<'a, T> {
    pub fn new<S: Into<String>>(id: impl std::hash::Hash + std::fmt::Debug, value: &'a mut T, options: impl IntoIterator<Item = (T, S)>) -> Self {
        Self {
            id: Id::NULL.with(id),
            value,
            options: options.into_iter().map(|(v, s)| (v, s.into())).collect(),
            label: None,
            helper: None,
            invalid: None,
            placeholder: "Select".into(),
            size: None,
            width: None,
            searchable: false,
            enabled: true,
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
    pub fn invalid(mut self, m: impl Into<String>) -> Self {
        self.invalid = Some(m.into());
        self
    }
    pub fn placeholder(mut self, p: impl Into<String>) -> Self {
        self.placeholder = p.into();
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
    /// Adds a filter box at the top of the list (use for long lists).
    pub fn searchable(mut self) -> Self {
        self.searchable = true;
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
}

impl<'a> Dropdown<'a, usize> {
    /// Index-based dropdown from plain labels.
    pub fn from_labels<S: Into<String>>(id: impl std::hash::Hash + std::fmt::Debug, value: &'a mut usize, labels: impl IntoIterator<Item = S>) -> Self {
        Self::new(id, value, labels.into_iter().enumerate().map(|(i, s)| (i, s)))
    }
}

impl<T: PartialEq + Clone> Widget for Dropdown<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let size = self.size.unwrap_or(theme.control_size());
        let width = self.width.unwrap_or(crate::paint::avail_width(ui).min(240.0));
        let enabled = ui.is_enabled() && self.enabled;
        let id = ui.id().with(self.id);
        let c = Chrome { label: self.label.as_deref(), helper: self.helper.as_deref(), invalid: self.invalid.as_deref(), size, width, enabled, id };
        let footer = Footer { helper: c.helper, error: c.invalid, warning: None };
        let selected_idx = self.options.iter().position(|(v, _)| *v == *self.value);
        let (display, is_ph) = match selected_idx {
            Some(i) => (self.options[i].1.clone(), false),
            None => (self.placeholder.clone(), true),
        };
        let mut new_idx: Option<usize> = None;
        let mut resp = field::decorated(ui, c.label, &footer, width, size.px(), !enabled, |ui, rect| {
            let resp = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
            let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&resp));
            paint_closed_field(ui, &c, &display, is_ph, open, c.invalid.is_some(), rect, &resp);
            if enabled && resp.has_focus() && !open {
                let (up, down) = ui.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown)));
                if let Some(cur) = selected_idx {
                    if up && cur > 0 {
                        new_idx = Some(cur - 1);
                    } else if down && cur + 1 < self.options.len() {
                        new_idx = Some(cur + 1);
                    }
                } else if (up || down) && !self.options.is_empty() {
                    new_idx = Some(0);
                }
            }
            let filter_id = id.with("filter");
            let popup = Popup::from_toggle_button_response(&resp)
                .close_behavior(PopupCloseBehavior::CloseOnClick)
                .layout(Layout::top_down_justified(Align::Min))
                .width(width)
                .frame(popup_frame(ui));
            let searchable = self.searchable;
            let options = &self.options;
            popup.show(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.set_min_width(width);
                let mut filter = ui.data(|d| d.get_temp::<String>(filter_id)).unwrap_or_default();
                if searchable {
                    let th = ui.carbon();
                    let l = ui.layer();
                    let (r, _) = ui.allocate_exact_size(Vec2::new(width, size.px()), Sense::hover());
                    paint::fill(ui.painter(), r, l.field);
                    Icon::Search.paint(ui, Rect::from_center_size(egui::pos2(r.left() + 16.0, r.center().y), Vec2::splat(16.0)), th.t.icon_secondary);
                    let inner = Rect::from_min_max(egui::pos2(r.left() + 36.0, r.top()), egui::pos2(r.right() - 12.0, r.bottom()));
                    let te = ui
                        .scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                            ui.add(TextEdit::singleline(&mut filter).frame(Frame::NONE).margin(Margin::ZERO).hint_text("Filter").font(ty::BODY_COMPACT_01.font_id()).min_size(inner.size()).desired_width(inner.width()).vertical_align(Align::Center))
                        })
                        .inner;
                    if !te.has_focus() && filter.is_empty() {
                        te.request_focus();
                    }
                    paint::bottom_border(ui.painter(), r, 1.0, l.border_strong);
                }
                let f = filter.to_lowercase();
                ScrollArea::vertical().max_height(size.px() * 8.0).auto_shrink([false, true]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    let mut any = false;
                    for (i, (v, label)) in options.iter().enumerate() {
                        if !f.is_empty() && !label.to_lowercase().contains(&f) {
                            continue;
                        }
                        any = true;
                        let sel = *v == *self.value;
                        let r = item_row(ui, id.with(i), label, sel, None, size.px(), width);
                        if r.clicked() {
                            new_idx = Some(i);
                        }
                    }
                    if !any {
                        let th = ui.carbon();
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.add_space(16.0);
                            ui.label(ty::HELPER_TEXT_01.rich("No matches", th.t.text_helper));
                        });
                        ui.add_space(8.0);
                    }
                });
                ui.data_mut(|d| d.insert_temp(filter_id, filter));
            });
            if !Popup::is_id_open(ui.ctx(), Popup::default_response_id(&resp)) {
                ui.data_mut(|d| {
                    d.remove::<String>(filter_id);
                });
            }
            resp
        });
        if let Some(i) = new_idx {
            if selected_idx != Some(i) {
                *self.value = self.options[i].0.clone();
                resp.mark_changed();
            }
        }
        let lbl = self.label.clone().unwrap_or_default();
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::ComboBox, enabled, lbl.clone()));
        resp
    }
}

/// Multi-select dropdown; selected values live in a `Vec<T>`.
///
/// ```ignore
/// ui.add(MultiSelect::new("layers", &mut state.visible, [(0, "Base"), (1, "Dimensions")]).label("Visible layers"));
/// ```
pub struct MultiSelect<'a, T: PartialEq + Clone> {
    id: Id,
    values: &'a mut Vec<T>,
    options: Vec<(T, String)>,
    label: Option<String>,
    placeholder: String,
    size: Option<ControlSize>,
    width: Option<f32>,
    enabled: bool,
}

impl<'a, T: PartialEq + Clone> MultiSelect<'a, T> {
    pub fn new<S: Into<String>>(id: impl std::hash::Hash + std::fmt::Debug, values: &'a mut Vec<T>, options: impl IntoIterator<Item = (T, S)>) -> Self {
        Self { id: Id::NULL.with(id), values, options: options.into_iter().map(|(v, s)| (v, s.into())).collect(), label: None, placeholder: "Select".into(), size: None, width: None, enabled: true }
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    pub fn placeholder(mut self, p: impl Into<String>) -> Self {
        self.placeholder = p.into();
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
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
}

impl<T: PartialEq + Clone> Widget for MultiSelect<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let size = self.size.unwrap_or(theme.control_size());
        let width = self.width.unwrap_or(crate::paint::avail_width(ui).min(240.0));
        let enabled = ui.is_enabled() && self.enabled;
        let id = ui.id().with(self.id);
        let c = Chrome { label: self.label.as_deref(), helper: None, invalid: None, size, width, enabled, id };
        let footer = Footer { helper: None, error: None, warning: None };
        let n = self.values.len();
        let (display, is_ph) = if n == 0 {
            (self.placeholder.clone(), true)
        } else if n == 1 {
            (self.options.iter().find(|(v, _)| *v == self.values[0]).map(|(_, s)| s.clone()).unwrap_or_default(), false)
        } else {
            (format!("{n} selected"), false)
        };
        let mut toggled: Option<T> = None;
        let mut clear = false;
        let mut resp = field::decorated(ui, c.label, &footer, width, size.px(), !enabled, |ui, rect| {
            let resp = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
            let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&resp));
            paint_closed_field(ui, &c, &display, is_ph, open, false, rect, &resp);
            let popup = Popup::from_toggle_button_response(&resp).close_behavior(PopupCloseBehavior::CloseOnClickOutside).layout(Layout::top_down_justified(Align::Min)).width(width).frame(popup_frame(ui));
            let options = &self.options;
            let values = &*self.values;
            popup.show(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.set_min_width(width);
                ScrollArea::vertical().max_height(size.px() * 8.0).auto_shrink([false, true]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    for (i, (v, label)) in options.iter().enumerate() {
                        let on = values.contains(v);
                        if item_row(ui, id.with(i), label, on, Some(on), size.px(), width).clicked() {
                            toggled = Some(v.clone());
                        }
                    }
                });
                if !values.is_empty() {
                    let l = ui.layer();
                    let (r, rr) = ui.allocate_exact_size(Vec2::new(width, size.px()), Sense::click());
                    if rr.hovered() {
                        paint::fill(ui.painter(), r, l.layer_hover);
                    }
                    let th = ui.carbon();
                    let g = paint::layout(ui, "Clear selection", ty::BODY_COMPACT_01);
                    paint::text_left_center(ui.painter(), r.left() + 16.0, r.center().y, g, th.t.link_primary);
                    if rr.clicked() {
                        clear = true;
                    }
                }
            });
            resp
        });
        if clear {
            self.values.clear();
            resp.mark_changed();
        }
        if let Some(v) = toggled {
            if let Some(pos) = self.values.iter().position(|x| *x == v) {
                self.values.remove(pos);
            } else {
                self.values.push(v);
            }
            resp.mark_changed();
        }
        resp
    }
}
