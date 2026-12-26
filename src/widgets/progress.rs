//! Progress bar, progress steps, spinner and skeleton placeholders.
use crate::icons::Icon;
use crate::paint;
use crate::theme::UiExt;
use crate::typography::styles as ty;
use egui::{Color32, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, Widget};

/// Status of a [`ProgressBar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ProgressStatus {
    #[default]
    Active,
    Finished,
    Error,
}

/// Linear progress bar. `value = None` shows an indeterminate animation.
///
/// ```ignore
/// ui.add(ProgressBar::new(Some(0.42)).label("Exporting").helper("12 of 28 files"));
/// ```
pub struct ProgressBar {
    value: Option<f32>,
    label: Option<String>,
    helper: Option<String>,
    status: ProgressStatus,
    small: bool,
    width: Option<f32>,
}

impl ProgressBar {
    pub fn new(value: Option<f32>) -> Self {
        Self { value, label: None, helper: None, status: ProgressStatus::Active, small: false, width: None }
    }
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    pub fn helper(mut self, h: impl Into<String>) -> Self {
        self.helper = Some(h.into());
        self
    }
    pub fn status(mut self, s: ProgressStatus) -> Self {
        self.status = s;
        self
    }
    /// 4px bar instead of 8px.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }
}

impl Widget for ProgressBar {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = ui.layer();
        let w = self.width.unwrap_or(crate::paint::avail_width(ui));
        let bar_h = if self.small { 4.0 } else { 8.0 };
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            if self.label.is_some() || self.value.is_some() {
                ui.horizontal(|ui| {
                    ui.set_width(w);
                    if let Some(lbl) = &self.label {
                        ui.label(ty::LABEL_01.rich(lbl, t.text_secondary));
                    }
                    if let Some(v) = self.value {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(ty::LABEL_01.rich(format!("{:.0}%", v.clamp(0.0, 1.0) * 100.0), t.text_secondary));
                        });
                    }
                });
            }
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, bar_h), Sense::hover());
            if ui.is_rect_visible(rect) {
                let fill = match self.status {
                    ProgressStatus::Active => t.interactive,
                    ProgressStatus::Finished => t.support_success,
                    ProgressStatus::Error => t.support_error,
                };
                paint::fill(ui.painter(), rect, l.layer_accent);
                match self.value {
                    Some(v) => {
                        let v = if self.status == ProgressStatus::Finished { 1.0 } else { v.clamp(0.0, 1.0) };
                        paint::fill(ui.painter(), Rect::from_min_size(rect.min, Vec2::new(rect.width() * v, bar_h)), fill);
                    }
                    None => {
                        let time = ui.input(|i| i.time) as f32;
                        let seg = rect.width() * 0.35;
                        let x = rect.left() + ((time * 0.8) % 1.0) * (rect.width() + seg) - seg;
                        let r = Rect::from_min_max(egui::pos2(x.max(rect.left()), rect.top()), egui::pos2((x + seg).min(rect.right()), rect.bottom()));
                        if r.width() > 0.0 {
                            paint::fill(ui.painter(), r, fill);
                        }
                        ui.ctx().request_repaint();
                    }
                }
            }
            if let Some(h) = &self.helper {
                let col = if self.status == ProgressStatus::Error { t.text_error } else { t.text_helper };
                ui.label(ty::HELPER_TEXT_01.rich(h, col));
            }
            resp
        })
        .inner
    }
}

/// Spinning loading indicator.
///
/// ```ignore
/// ui.add(Spinner::new().size(32.0));
/// ```
pub struct Spinner {
    size: f32,
    color: Option<Color32>,
}

impl Spinner {
    pub fn new() -> Self {
        Self { size: 16.0, color: None }
    }
    pub fn size(mut self, s: f32) -> Self {
        self.size = s;
        self
    }
    pub fn color(mut self, c: Color32) -> Self {
        self.color = Some(c);
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Spinner {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(self.size), Sense::hover());
        if ui.is_rect_visible(rect) {
            let c = rect.center();
            let r = self.size * 0.5 - 1.5;
            let w = (self.size / 10.0).clamp(1.5, 4.0);
            ui.painter().circle_stroke(c, r, Stroke::new(w, ui.layer().layer_accent));
            let time = ui.input(|i| i.time);
            let start = (time * 4.0) as f32;
            let n = 24;
            let pts: Vec<egui::Pos2> = (0..=n).map(|i| {
                let a = start + (i as f32 / n as f32) * std::f32::consts::TAU * 0.28;
                c + Vec2::angled(a) * r
            }).collect();
            ui.painter().add(Shape::line(pts, Stroke::new(w, self.color.unwrap_or(t.interactive))));
            ui.ctx().request_repaint();
        }
        resp
    }
}

/// Animated placeholder block while content loads.
///
/// ```ignore
/// ui.add(Skeleton::text(3));          // three text lines
/// ui.add(Skeleton::rect(200.0, 80.0));
/// ```
pub struct Skeleton {
    width: Option<f32>,
    height: f32,
    lines: usize,
}

impl Skeleton {
    /// Placeholder for `lines` lines of text.
    pub fn text(lines: usize) -> Self {
        Self { width: None, height: 16.0, lines: lines.max(1) }
    }
    pub fn rect(width: f32, height: f32) -> Self {
        Self { width: Some(width), height, lines: 1 }
    }
}

impl Widget for Skeleton {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let w = self.width.unwrap_or(crate::paint::avail_width(ui));
        let total = self.height * self.lines as f32 + 8.0 * (self.lines as f32 - 1.0);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, total), Sense::hover());
        if ui.is_rect_visible(rect) {
            let time = ui.input(|i| i.time) as f32;
            let pulse = 0.65 + 0.35 * (time * 3.0).sin().abs();
            let col = paint::with_alpha(t.skeleton_background, pulse.max(0.5)).gamma_multiply(1.0);
            for i in 0..self.lines {
                let y = rect.top() + i as f32 * (self.height + 8.0);
                let lw = if self.width.is_none() && self.lines > 1 && i + 1 == self.lines { w * 0.6 } else { w };
                paint::fill(ui.painter(), Rect::from_min_size(egui::pos2(rect.left(), y), Vec2::new(lw, self.height)), col);
            }
            ui.ctx().request_repaint();
        }
        resp
    }
}

/// Horizontal step indicator. Returns the clicked step index.
///
/// ```ignore
/// if let Some(i) = ProgressSteps::new(["Import", "Mesh", "Solve", "Report"], state.step).show(ui) { state.step = i; }
/// ```
pub struct ProgressSteps {
    labels: Vec<String>,
    current: usize,
    clickable: bool,
}

impl ProgressSteps {
    pub fn new<S: Into<String>>(labels: impl IntoIterator<Item = S>, current: usize) -> Self {
        Self { labels: labels.into_iter().map(Into::into).collect(), current, clickable: true }
    }
    pub fn clickable(mut self, c: bool) -> Self {
        self.clickable = c;
        self
    }
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        let theme = ui.carbon();
        let t = &theme.t;
        let n = self.labels.len().max(1);
        let w = crate::paint::avail_width(ui);
        let step_w = w / n as f32;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 48.0), Sense::hover());
        let mut clicked = None;
        for (i, label) in self.labels.iter().enumerate() {
            let r = Rect::from_min_size(egui::pos2(rect.left() + step_w * i as f32, rect.top()), Vec2::new(step_w, 48.0));
            let resp = ui.interact(r, ui.id().with(("step", i)), if self.clickable { Sense::click() } else { Sense::hover() });
            if resp.clicked() {
                clicked = Some(i);
            }
            let cx = r.left() + 8.0 + 8.0;
            let cy = r.top() + 12.0;
            let line_y = cy;
            if i + 1 < n {
                let done = i < self.current;
                ui.painter().line_segment([egui::pos2(cx + 12.0, line_y), egui::pos2(r.right() + 4.0, line_y)], Stroke::new(if done { 2.0 } else { 1.0 }, if done { t.interactive } else { t.border_subtle_01 }));
            }
            let c = egui::pos2(cx, cy);
            if i < self.current {
                Icon::CheckmarkOutline.paint(ui, Rect::from_center_size(c, Vec2::splat(16.0)), t.interactive);
            } else if i == self.current {
                ui.painter().circle_stroke(c, 7.0, Stroke::new(1.5, t.interactive));
                ui.painter().circle_filled(c, 3.0, t.interactive);
            } else {
                ui.painter().circle_stroke(c, 7.0, Stroke::new(1.0, t.icon_disabled.gamma_multiply(1.0)));
            }
            let g = paint::layout(ui, label, if i == self.current { ty::HEADING_COMPACT_01 } else { ty::BODY_COMPACT_01 });
            paint::text_left_center(ui.painter(), r.left() + 8.0, r.top() + 36.0, g, if i <= self.current { t.text_primary } else { t.text_secondary });
        }
        clicked
    }
}
