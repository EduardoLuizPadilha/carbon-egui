//! Text inputs: single-line, password, search and multi-line.
use super::field::{self, FieldState, Footer};
use crate::icons::Icon;
use crate::layout::ControlSize;
use crate::paint::{self, Interaction};
use crate::theme::UiExt;
use crate::typography::styles as ty;
use egui::{Align, Frame, Id, Key, Margin, Rect, Response, Sense, TextEdit, Ui, Vec2, Widget, WidgetInfo};

/// Carbon text input.
///
/// ```ignore
/// ui.add(TextInput::new(&mut state.name).label("Name").placeholder("Untitled").helper("Shown in the title bar"));
/// ui.add(TextInput::new(&mut state.query).search());          // search field with clear button
/// ui.add(TextInput::new(&mut state.pw).label("Password").password());
/// ui.add(TextInput::new(&mut state.notes).multiline(4));      // text area
/// ```
pub struct TextInput<'a> {
    value: &'a mut String,
    label: Option<String>,
    helper: Option<String>,
    invalid: Option<String>,
    warning: Option<String>,
    placeholder: String,
    size: Option<ControlSize>,
    width: Option<f32>,
    password: bool,
    search: bool,
    rows: Option<usize>,
    read_only: bool,
    enabled: bool,
    mono: bool,
    icon: Option<Icon>,
    char_limit: Option<usize>,
    id: Option<Id>,
    clearable: bool,
}

impl<'a> TextInput<'a> {
    pub fn new(value: &'a mut String) -> Self {
        Self {
            value,
            label: None,
            helper: None,
            invalid: None,
            warning: None,
            placeholder: String::new(),
            size: None,
            width: None,
            password: false,
            search: false,
            rows: None,
            read_only: false,
            enabled: true,
            mono: false,
            icon: None,
            char_limit: None,
            id: None,
            clearable: false,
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
    /// Marks the input invalid and shows the message instead of the helper text.
    pub fn invalid(mut self, msg: impl Into<String>) -> Self {
        self.invalid = Some(msg.into());
        self
    }
    pub fn warning(mut self, msg: impl Into<String>) -> Self {
        self.warning = Some(msg.into());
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
    /// Fill the available width.
    pub fn fill_width(mut self) -> Self {
        self.width = Some(f32::INFINITY);
        self
    }
    /// Masks the text and adds a show/hide toggle.
    pub fn password(mut self) -> Self {
        self.password = true;
        self
    }
    /// Search style: magnifier icon on the left, clear button, Esc clears.
    pub fn search(mut self) -> Self {
        self.search = true;
        self.clearable = true;
        if self.placeholder.is_empty() {
            self.placeholder = "Search".into();
        }
        self
    }
    /// Multi-line text area with `rows` visible lines.
    pub fn multiline(mut self, rows: usize) -> Self {
        self.rows = Some(rows.max(2));
        self
    }
    pub fn read_only(mut self, v: bool) -> Self {
        self.read_only = v;
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
    /// Monospace font (code, paths, ids).
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }
    /// Leading icon.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn char_limit(mut self, n: usize) -> Self {
        self.char_limit = Some(n);
        self
    }
    /// Shows a clear (x) button when non-empty.
    pub fn clearable(mut self, v: bool) -> Self {
        self.clearable = v;
        self
    }
    /// Explicit id (needed only when two fields would otherwise share an id).
    pub fn id(mut self, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id = Some(Id::NULL.with(id));
        self
    }
}

impl Widget for TextInput<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = ui.layer();
        let size = self.size.unwrap_or(theme.control_size());
        let line_h = ty::BODY_COMPACT_01.line_px();
        let h = match self.rows {
            Some(r) => (line_h * r as f32 + 16.0).max(size.px()),
            None => size.px(),
        };
        let width = match self.width {
            Some(w) if w.is_finite() => w,
            Some(_) => crate::paint::avail_width(ui),
            None => crate::paint::avail_width(ui).min(320.0),
        };
        let enabled = ui.is_enabled() && self.enabled;
        let id = ui.id().with(self.id.unwrap_or_else(|| Id::new(self.value as *const String as usize)));
        let footer = Footer { helper: self.helper.as_deref(), error: self.invalid.as_deref(), warning: self.warning.as_deref() };
        let show_pw_id = id.with("show_pw");
        let mut show_pw = ui.data(|d| d.get_temp::<bool>(show_pw_id)).unwrap_or(false);
        let invalid = self.invalid.is_some();
        let warn = self.warning.is_some();
        let font = if self.mono { ty::CODE_02.font_id() } else { ty::BODY_COMPACT_01.font_id() };
        let was_focused = ui.memory(|m| m.has_focus(id));
        let mut text_resp: Option<Response> = None;
        let mut cleared = false;

        field::decorated(ui, self.label.as_deref(), &footer, width, h, !enabled, |ui, rect| {
            let hovered = enabled && ui.rect_contains_pointer(rect);
            field::paint_field(ui, rect, &l, t, FieldState { hovered, focused: was_focused, invalid, warning: warn, disabled: !enabled, read_only: self.read_only, open: false });
            let mut left = rect.left() + 16.0;
            if self.search || self.icon.is_some() {
                let icon = if self.search { Icon::Search } else { self.icon.unwrap() };
                let cy = if self.rows.is_some() { rect.top() + 8.0 + line_h * 0.5 } else { rect.center().y };
                icon.paint(ui, Rect::from_center_size(egui::pos2(left + 8.0, cy), Vec2::splat(16.0)), if enabled { t.icon_secondary } else { t.icon_disabled });
                left += 16.0 + 8.0;
            }
            let mut right = field::status_icon(ui, rect, t, invalid, warn);
            let trailing = |ui: &mut Ui, right: &mut f32, icon: Icon, tag: &str| -> bool {
                let s = size.px().min(32.0);
                let r = Rect::from_center_size(egui::pos2(*right - s * 0.5, rect.top() + size.px() * 0.5), Vec2::splat(s));
                let resp = ui.interact(r, id.with(tag), Sense::click());
                if Interaction::of(&resp).hovered {
                    paint::fill(ui.painter(), r, l.layer_hover);
                }
                icon.paint(ui, Rect::from_center_size(r.center(), Vec2::splat(16.0)), t.icon_primary);
                *right = r.left();
                resp.clicked()
            };
            let mut had_button = false;
            if self.password && enabled {
                let ic = if show_pw { Icon::ViewOff } else { Icon::View };
                if trailing(ui, &mut right, ic, "pw") {
                    show_pw = !show_pw;
                }
                had_button = true;
            }
            if self.clearable && enabled && !self.value.is_empty() {
                if trailing(ui, &mut right, Icon::Close, "clear") {
                    cleared = true;
                }
                had_button = true;
            }
            if !had_button && right == rect.right() {
                right -= 16.0;
            }
            let inner = Rect::from_min_max(egui::pos2(left, rect.top() + if self.rows.is_some() { 8.0 } else { 0.0 }), egui::pos2(right.max(left + 20.0), rect.bottom() - if self.rows.is_some() { 8.0 } else { 0.0 }));
            let value = &mut *self.value;
            let r = ui
                .scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                    let mut te = if self.rows.is_some() { TextEdit::multiline(value).desired_rows(self.rows.unwrap_or(2)) } else { TextEdit::singleline(value) };
                    te = te
                        .id(id)
                        .frame(Frame::NONE)
                        .margin(Margin::ZERO)
                        .font(font.clone())
                        .text_color(if enabled { t.text_primary } else { t.text_disabled })
                        .hint_text(egui::RichText::new(&self.placeholder).font(font.clone()).color(t.text_placeholder))
                        .password(self.password && !show_pw)
                        .interactive(enabled && !self.read_only)
                        .min_size(inner.size())
                        .desired_width(inner.width())
                        .vertical_align(if self.rows.is_some() { Align::TOP } else { Align::Center });
                    if let Some(n) = self.char_limit {
                        te = te.char_limit(n);
                    }
                    ui.add(te)
                })
                .inner;
            text_resp = Some(r);
        });
        ui.data_mut(|d| d.insert_temp(show_pw_id, show_pw));
        let mut resp = text_resp.expect("text edit response");
        if cleared {
            self.value.clear();
            resp.mark_changed();
            ui.memory_mut(|m| m.request_focus(id));
        }
        if self.search && was_focused && ui.input(|i| i.key_pressed(Key::Escape)) && !self.value.is_empty() {
            self.value.clear();
            resp.mark_changed();
        }
        let lbl = self.label.clone().unwrap_or_default();
        let val = self.value.clone();
        resp.widget_info(|| WidgetInfo::text_edit(enabled, val.clone(), val.clone(), lbl.clone()));
        resp
    }
}
