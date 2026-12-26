//! Code snippet, keyboard shortcut chip, log view, date/time pickers.
use super::button::IconButton;
use crate::icons::Icon;
use crate::paint::{self, Interaction};
use crate::theme::UiExt;
use crate::tooltip::TooltipExt;
use crate::typography::styles as ty;
use egui::{Color32, Id, Rect, Response, ScrollArea, Sense, Ui, Vec2, Widget};

/// Monospace code block with a copy button.
///
/// ```ignore
/// ui.add(CodeSnippet::new("cargo add carbon-egui"));
/// ```
pub struct CodeSnippet {
    code: String,
    inline: bool,
    max_height: Option<f32>,
}

impl CodeSnippet {
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into(), inline: false, max_height: None }
    }
    /// Single-line inline style.
    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }
    pub fn max_height(mut self, h: f32) -> Self {
        self.max_height = Some(h);
        self
    }
}

impl Widget for CodeSnippet {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = ui.layer();
        let w = crate::paint::avail_width(ui);
        let font = ty::CODE_02;
        let galley = ui.painter().layout(self.code.clone(), font.font_id(), Color32::PLACEHOLDER, if self.inline { f32::INFINITY } else { w - 16.0 - 48.0 });
        let h = if self.inline { 32.0 } else { (galley.size().y + 24.0).max(40.0).min(self.max_height.unwrap_or(f32::INFINITY)) };
        let wd = if self.inline { galley.size().x + 16.0 + 32.0 } else { w };
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(wd, h), Sense::hover());
        if ui.is_rect_visible(rect) {
            paint::fill(ui.painter(), rect, l.layer);
            let top = if self.inline { rect.center().y - galley.size().y / 2.0 } else { rect.top() + 12.0 };
            ui.painter().with_clip_rect(rect).galley(egui::pos2(rect.left() + 16.0, top), galley, t.text_primary);
        }
        let btn = Rect::from_min_size(egui::pos2(rect.right() - 32.0, rect.top()), Vec2::splat(32.0));
        let copied_id = Id::new(("copied", rect.min.x as i32, rect.min.y as i32));
        let r = ui.put(btn, IconButton::new(Icon::Copy).size(crate::layout::ControlSize::Sm).tooltip("Copy"));
        if r.clicked() {
            ui.ctx().copy_text(self.code.clone());
            ui.data_mut(|d| d.insert_temp(copied_id, ui.input(|i| i.time)));
        }
        if let Some(t0) = ui.data(|d| d.get_temp::<f64>(copied_id)) {
            if ui.input(|i| i.time) - t0 < 1.5 {
                let _ = resp.clone().tooltip("Copied!");
                ui.ctx().request_repaint();
            }
        }
        resp
    }
}

/// Keyboard shortcut chip, e.g. `Kbd::new("Ctrl+K")`.
pub struct Kbd {
    text: String,
}

impl Kbd {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}

impl Widget for Kbd {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = ui.layer();
        let g = paint::layout(ui, &self.text, ty::CODE_01);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(g.size().x + 12.0, 20.0), Sense::hover());
        paint::fill(ui.painter(), rect, l.layer_accent);
        paint::outline(ui.painter(), rect, 1.0, l.border_subtle);
        paint::text_center(ui.painter(), rect.center(), g, t.text_secondary);
        resp
    }
}

/// Severity of a log line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

/// One entry of a [`LogView`].
#[derive(Clone, Debug)]
pub struct LogEntry {
    pub level: LogLevel,
    pub time: String,
    pub source: String,
    pub message: String,
}

impl LogEntry {
    pub fn new(level: LogLevel, message: impl Into<String>) -> Self {
        Self { level, time: String::new(), source: String::new(), message: message.into() }
    }
    pub fn time(mut self, t: impl Into<String>) -> Self {
        self.time = t.into();
        self
    }
    pub fn source(mut self, s: impl Into<String>) -> Self {
        self.source = s.into();
        self
    }
}

/// Filter state for [`LogView`]; keep in app state.
#[derive(Clone, Debug)]
pub struct LogFilter {
    pub min_level: LogLevel,
    pub text: String,
    pub follow: bool,
}

impl Default for LogFilter {
    fn default() -> Self {
        Self { min_level: LogLevel::Debug, text: String::new(), follow: true }
    }
}

/// Virtualised console / log list with level colors, text filter and auto-follow.
///
/// ```ignore
/// LogView::new("console", &state.logs).show(ui, &mut state.log_filter);
/// ```
pub struct LogView<'a> {
    id: Id,
    entries: &'a [LogEntry],
    max_height: Option<f32>,
}

impl<'a> LogView<'a> {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug, entries: &'a [LogEntry]) -> Self {
        Self { id: Id::NULL.with(id), entries, max_height: None }
    }
    pub fn max_height(mut self, h: f32) -> Self {
        self.max_height = Some(h);
        self
    }
    pub fn show(self, ui: &mut Ui, filter: &mut LogFilter) {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = ui.layer();
        let id = ui.id().with(self.id);
        // toolbar
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let mut lvl = filter.min_level as usize;
            ui.add(super::dropdown::Dropdown::from_labels(id.with("lvl"), &mut lvl, ["Trace", "Debug", "Info", "Warn", "Error"]).width(110.0));
            filter.min_level = [LogLevel::Trace, LogLevel::Debug, LogLevel::Info, LogLevel::Warn, LogLevel::Error][lvl];
            ui.add(super::text_input::TextInput::new(&mut filter.text).search().width(220.0).id(id.with("txt")));
            ui.add(super::selection::Checkbox::new(&mut filter.follow, "Follow"));
        });
        let ft = filter.text.to_lowercase();
        let visible: Vec<&LogEntry> = self.entries.iter().filter(|e| e.level >= filter.min_level && (ft.is_empty() || e.message.to_lowercase().contains(&ft) || e.source.to_lowercase().contains(&ft))).collect();
        let row_h = 20.0;
        let mut area = ScrollArea::vertical().id_salt(id.with("scroll")).auto_shrink([false, false]);
        if let Some(h) = self.max_height {
            area = area.max_height(h);
        }
        if filter.follow {
            area = area.stick_to_bottom(true);
        }
        let (rect, _) = ui.allocate_exact_size(Vec2::new(crate::paint::avail_width(ui), 0.0), Sense::hover());
        let _ = rect;
        area.show_rows(ui, row_h, visible.len(), |ui, range| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for i in range {
                let e = visible[i];
                let (r, resp) = ui.allocate_exact_size(Vec2::new(crate::paint::avail_width(ui), row_h), Sense::click());
                let it = Interaction::of(&resp);
                if it.hovered {
                    paint::fill(ui.painter(), r, l.layer_hover);
                }
                let (icon, col) = match e.level {
                    LogLevel::Error => (Some(Icon::ErrorFilled), t.support_error),
                    LogLevel::Warn => (Some(Icon::WarningAltFilled), t.support_warning),
                    LogLevel::Info => (Some(Icon::InformationFilled), t.support_info),
                    LogLevel::Debug => (None, t.text_secondary),
                    LogLevel::Trace => (None, t.text_helper),
                };
                let mut x = r.left() + 8.0;
                if let Some(ic) = icon {
                    ic.paint(ui, paint::rect_at_left(r, x, Vec2::splat(14.0)), col);
                }
                x += 22.0;
                if !e.time.is_empty() {
                    let g = paint::layout(ui, &e.time, ty::CODE_01);
                    let w = g.size().x;
                    paint::text_left_center(ui.painter(), x, r.center().y, g, t.text_helper);
                    x += w + 12.0;
                }
                if !e.source.is_empty() {
                    let g = paint::layout(ui, &e.source, ty::CODE_01);
                    let w = g.size().x;
                    paint::text_left_center(ui.painter(), x, r.center().y, g, t.text_secondary);
                    x += w + 12.0;
                }
                let g = paint::layout_truncated(ui, &e.message, ty::CODE_01, (r.right() - x - 8.0).max(10.0));
                paint::text_left_center(ui.painter(), x, r.center().y, g, if e.level >= LogLevel::Warn { col } else { t.text_primary });
            }
        });
    }
}

/// Calendar date (proleptic Gregorian). Months are 1..=12.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    pub fn new(year: i32, month: u32, day: u32) -> Self {
        Self { year, month: month.clamp(1, 12), day: day.max(1) }
    }
    pub fn is_leap(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }
    pub fn days_in_month(year: i32, month: u32) -> u32 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            _ => if Self::is_leap(year) { 29 } else { 28 },
        }
    }
    /// Day of week, 0 = Monday ... 6 = Sunday.
    pub fn weekday(&self) -> u32 {
        let (y, m) = if self.month < 3 { (self.year - 1, self.month + 12) } else { (self.year, self.month) };
        let k = y.rem_euclid(100);
        let j = y.div_euclid(100);
        let h = (self.day as i32 + (13 * (m as i32 + 1)) / 5 + k + k / 4 + j / 4 + 5 * j).rem_euclid(7);
        ((h + 5) % 7) as u32
    }
    /// ISO-8601 `YYYY-MM-DD`.
    pub fn iso(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
    /// Parses `YYYY-MM-DD`.
    pub fn parse_iso(s: &str) -> Option<Self> {
        let mut p = s.trim().split('-');
        let y = p.next()?.parse().ok()?;
        let m: u32 = p.next()?.parse().ok()?;
        let d: u32 = p.next()?.parse().ok()?;
        if !(1..=12).contains(&m) || d == 0 || d > Self::days_in_month(y, m) {
            return None;
        }
        Some(Self { year: y, month: m, day: d })
    }
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// Date picker field with a calendar popup.
///
/// ```ignore
/// ui.add(DatePicker::new(&mut state.date).label("Due date"));
/// ```
pub struct DatePicker<'a> {
    date: &'a mut Date,
    label: Option<String>,
    width: Option<f32>,
}

impl<'a> DatePicker<'a> {
    pub fn new(date: &'a mut Date) -> Self {
        Self { date, label: None, width: None }
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }
}

impl Widget for DatePicker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = theme.t.clone();
        let l = ui.layer();
        let h = theme.control_size().px();
        let w = self.width.unwrap_or(160.0);
        let id = ui.id().with(("date", self.date as *const Date as usize));
        let mut changed = false;
        let date = self.date;
        let mut resp = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                if let Some(lbl) = &self.label {
                    super::field::field_label(ui, lbl, false);
                }
                let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
                let resp = ui.interact(rect, id, Sense::click());
                let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&resp));
                super::field::paint_field(ui, rect, &l, &t, super::field::FieldState { hovered: resp.hovered(), focused: resp.has_focus(), open, ..Default::default() });
                let g = paint::layout(ui, &date.iso(), ty::BODY_COMPACT_01);
                paint::text_left_center(ui.painter(), rect.left() + 16.0, rect.center().y, g, t.text_primary);
                Icon::Calendar.paint(ui, Rect::from_center_size(egui::pos2(rect.right() - 16.0, rect.center().y), Vec2::splat(16.0)), t.icon_primary);
                let view_id = id.with("view");
                egui::Popup::from_toggle_button_response(&resp)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .frame(egui::Frame::new().fill(l.layer).shadow(egui::epaint::Shadow { offset: [0, 2], blur: 6, spread: 0, color: paint::with_alpha(t.shadow, 0.6) }))
                    .show(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        let (mut vy, mut vm) = ui.data(|d| d.get_temp::<(i32, u32)>(view_id)).unwrap_or((date.year, date.month));
                        let cell = 36.0;
                        ui.set_width(cell * 7.0);
                        ui.horizontal(|ui| {
                            if ui.add(IconButton::new(Icon::CaretLeft).tooltip("Previous month")).clicked() {
                                if vm == 1 {
                                    vm = 12;
                                    vy -= 1;
                                } else {
                                    vm -= 1;
                                }
                            }
                            let title = format!("{} {}", MONTHS[(vm - 1) as usize], vy);
                            let g = paint::layout(ui, &title, ty::HEADING_COMPACT_01);
                            let wt = g.size().x;
                            let (r, _) = ui.allocate_exact_size(Vec2::new(cell * 7.0 - 64.0, 32.0), Sense::hover());
                            paint::text_left_center(ui.painter(), r.center().x - wt / 2.0, r.center().y, g, t.text_primary);
                            if ui.add(IconButton::new(Icon::CaretRight).tooltip("Next month")).clicked() {
                                if vm == 12 {
                                    vm = 1;
                                    vy += 1;
                                } else {
                                    vm += 1;
                                }
                            }
                        });
                        for (i, d) in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"].iter().enumerate() {
                            let _ = i;
                            let _ = d;
                        }
                        let (hr, _) = ui.allocate_exact_size(Vec2::new(cell * 7.0, 28.0), Sense::hover());
                        for (i, d) in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"].iter().enumerate() {
                            let g = paint::layout(ui, d, ty::LABEL_01);
                            paint::text_center(ui.painter(), egui::pos2(hr.left() + cell * (i as f32 + 0.5), hr.center().y), g, t.text_secondary);
                        }
                        let first = Date::new(vy, vm, 1).weekday();
                        let dim = Date::days_in_month(vy, vm);
                        let rows = (first + dim).div_ceil(7);
                        let (gr, _) = ui.allocate_exact_size(Vec2::new(cell * 7.0, cell * rows as f32 + 8.0), Sense::hover());
                        for day in 1..=dim {
                            let idx = first + day - 1;
                            let (cx, cy) = (idx % 7, idx / 7);
                            let r = Rect::from_min_size(egui::pos2(gr.left() + cell * cx as f32, gr.top() + cell * cy as f32), Vec2::splat(cell));
                            let cr = ui.interact(r, id.with(("d", vy, vm, day)), Sense::click());
                            let selected = date.year == vy && date.month == vm && date.day == day;
                            let it = Interaction::of(&cr);
                            if selected {
                                paint::fill(ui.painter(), r.shrink(1.0), t.interactive);
                            } else if it.hovered {
                                paint::fill(ui.painter(), r.shrink(1.0), l.layer_hover);
                            }
                            let g = paint::layout(ui, &day.to_string(), ty::BODY_COMPACT_01);
                            paint::text_center(ui.painter(), r.center(), g, if selected { t.text_on_color } else { t.text_primary });
                            if cr.clicked() {
                                *date = Date::new(vy, vm, day);
                                changed = true;
                                ui.close();
                            }
                        }
                        ui.data_mut(|d| d.insert_temp(view_id, (vy, vm)));
                    });
                resp
            })
            .inner;
        if changed {
            resp.mark_changed();
        }
        resp
    }
}
