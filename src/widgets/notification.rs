//! Inline notifications and a toast queue.
use super::button::{Button, ButtonKind, IconButton};
use crate::icons::Icon;
use crate::layout::ControlSize;
use crate::paint;
use crate::theme::{ContextExt, Tokens, UiExt};
use crate::typography::styles as ty;
use egui::text::{LayoutJob, TextFormat};
use egui::{Align2, Area, Color32, Context, Frame, Id, Margin, Order, Rect, Response, Sense, Ui, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotificationKind {
    Info,
    Success,
    Warning,
    Error,
}

impl NotificationKind {
    pub fn icon(self) -> Icon {
        match self {
            Self::Info => Icon::InformationFilled,
            Self::Success => Icon::CheckmarkFilled,
            Self::Warning => Icon::WarningFilled,
            Self::Error => Icon::ErrorFilled,
        }
    }
    pub fn color(self, t: &Tokens) -> Color32 {
        match self {
            Self::Info => t.support_info,
            Self::Success => t.support_success,
            Self::Warning => t.support_warning,
            Self::Error => t.support_error,
        }
    }
    fn inverse_color(self, t: &Tokens) -> Color32 {
        match self {
            Self::Info => t.support_info_inverse,
            Self::Success => t.support_success_inverse,
            Self::Warning => t.support_warning_inverse,
            Self::Error => t.support_error_inverse,
        }
    }
    fn background(self, t: &Tokens) -> Color32 {
        match self {
            Self::Info => t.notification_background_info,
            Self::Success => t.notification_background_success,
            Self::Warning => t.notification_background_warning,
            Self::Error => t.notification_background_error,
        }
    }
}

/// Result of [`Notification::show`].
pub struct NotificationOutput {
    pub response: Response,
    /// The close (x) button was clicked.
    pub closed: bool,
    /// Index of the action button clicked this frame.
    pub action: Option<usize>,
}

/// Inline notification banner (info / success / warning / error).
///
/// ```ignore
/// if Notification::new(NotificationKind::Error, "Export failed").subtitle("Disk is full.").show(ui).closed { state.err = None; }
/// ```
pub struct Notification {
    kind: NotificationKind,
    title: String,
    subtitle: String,
    closable: bool,
    actions: Vec<String>,
}

impl Notification {
    pub fn new(kind: NotificationKind, title: impl Into<String>) -> Self {
        Self { kind, title: title.into(), subtitle: String::new(), closable: true, actions: vec![] }
    }
    pub fn subtitle(mut self, s: impl Into<String>) -> Self {
        self.subtitle = s.into();
        self
    }
    pub fn closable(mut self, c: bool) -> Self {
        self.closable = c;
        self
    }
    /// Adds an action button below the text.
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.actions.push(label.into());
        self
    }

    pub fn show(self, ui: &mut Ui) -> NotificationOutput {
        let theme = ui.carbon();
        let t = &theme.t;
        let width = crate::paint::avail_width(ui);
        let left = 16.0 + 20.0 + 12.0;
        let right = if self.closable { 48.0 } else { 16.0 };
        let text_w = (width - left - right).max(40.0);
        let mut job = LayoutJob::default();
        job.wrap.max_width = text_w;
        job.append(&self.title, 0.0, TextFormat { font_id: ty::HEADING_COMPACT_01.font_id(), color: t.text_primary, ..Default::default() });
        if !self.subtitle.is_empty() {
            job.append(&format!("  {}", self.subtitle), 0.0, TextFormat { font_id: ty::BODY_COMPACT_01.font_id(), color: t.text_primary, ..Default::default() });
        }
        let galley = ui.painter().layout_job(job);
        let actions_h = if self.actions.is_empty() { 0.0 } else { 40.0 };
        let h = (galley.size().y + 28.0).max(48.0) + actions_h;
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
        let mut closed = false;
        let mut action = None;
        if ui.is_rect_visible(rect) {
            let col = self.kind.color(t);
            paint::fill(ui.painter(), rect, self.kind.background(t));
            paint::outline(ui.painter(), rect, 1.0, paint::with_alpha(col, 0.35));
            paint::left_border(ui.painter(), rect, 3.0, col);
            self.kind.icon().paint(ui, Rect::from_min_size(egui::pos2(rect.left() + 16.0, rect.top() + 14.0), Vec2::splat(20.0)), col);
            ui.painter().galley(egui::pos2(rect.left() + left, rect.top() + 14.0), galley.clone(), t.text_primary);
            if self.closable {
                let r = Rect::from_min_size(egui::pos2(rect.right() - 48.0, rect.top()), Vec2::splat(48.0));
                let resp = ui.put(r, IconButton::new(Icon::Close).size(ControlSize::Lg).tooltip("Close"));
                closed = resp.clicked();
            }
            let mut x = rect.left() + left - 16.0;
            for (i, a) in self.actions.iter().enumerate() {
                let r = Rect::from_min_size(egui::pos2(x, rect.bottom() - 40.0), Vec2::new(rect.right() - x, 32.0));
                let resp = ui.scope_builder(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| ui.add(Button::new(a.clone()).kind(ButtonKind::Ghost).size(ControlSize::Sm))).inner;
                if resp.clicked() {
                    action = Some(i);
                }
                x += resp.rect.width() + 8.0;
            }
        }
        NotificationOutput { response, closed, action }
    }
}

struct Toast {
    kind: NotificationKind,
    title: String,
    subtitle: String,
    created: f64,
    duration: Option<f64>,
    id: u64,
}

/// Toast notification queue shown at the top-right of the window. Keep one instance in your app state.
///
/// ```ignore
/// self.toasts.success("Saved", "project.cds");
/// // in update():
/// self.toasts.show(ctx);
/// ```
#[derive(Default)]
pub struct Toasts {
    items: Vec<Toast>,
    next_id: u64,
}

impl Toasts {
    pub fn new() -> Self {
        Self::default()
    }
    /// Pushes a toast that auto-dismisses after 5 seconds.
    pub fn push(&mut self, kind: NotificationKind, title: impl Into<String>, subtitle: impl Into<String>) {
        self.push_for(kind, title, subtitle, Some(5.0));
    }
    /// `duration = None` keeps the toast until the user closes it.
    pub fn push_for(&mut self, kind: NotificationKind, title: impl Into<String>, subtitle: impl Into<String>, duration: Option<f64>) {
        self.next_id += 1;
        self.items.push(Toast { kind, title: title.into(), subtitle: subtitle.into(), created: -1.0, duration, id: self.next_id });
    }
    pub fn info(&mut self, title: impl Into<String>, subtitle: impl Into<String>) {
        self.push(NotificationKind::Info, title, subtitle);
    }
    pub fn success(&mut self, title: impl Into<String>, subtitle: impl Into<String>) {
        self.push(NotificationKind::Success, title, subtitle);
    }
    pub fn warning(&mut self, title: impl Into<String>, subtitle: impl Into<String>) {
        self.push(NotificationKind::Warning, title, subtitle);
    }
    pub fn error(&mut self, title: impl Into<String>, subtitle: impl Into<String>) {
        self.push_for(NotificationKind::Error, title, subtitle, Some(10.0));
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Draws all toasts. Call once per frame at the end of `update`.
    pub fn show(&mut self, ctx: &Context) {
        if self.items.is_empty() {
            return;
        }
        let now = ctx.input(|i| i.time);
        for t in &mut self.items {
            if t.created < 0.0 {
                t.created = now;
            }
        }
        self.items.retain(|t| t.duration.is_none_or(|d| now - t.created < d));
        if self.items.is_empty() {
            return;
        }
        let theme = ctx.carbon();
        let t = theme.t.clone();
        let mut remove: Option<u64> = None;
        Area::new(Id::new("carbon_toasts")).order(Order::Tooltip).anchor(Align2::RIGHT_TOP, Vec2::new(-16.0, 64.0)).show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            for toast in &self.items {
                let col = toast.kind.inverse_color(&t);
                let fr = Frame::new().fill(t.background_inverse).inner_margin(Margin::same(0)).shadow(egui::epaint::Shadow { offset: [0, 2], blur: 8, spread: 0, color: paint::with_alpha(t.shadow, 0.6) });
                fr.show(ui, |ui| {
                    ui.set_width(320.0);
                    let mut job = LayoutJob::default();
                    job.wrap.max_width = 320.0 - 16.0 - 20.0 - 12.0 - 48.0;
                    job.append(&toast.title, 0.0, TextFormat { font_id: ty::HEADING_COMPACT_01.font_id(), color: t.text_inverse, ..Default::default() });
                    if !toast.subtitle.is_empty() {
                        job.append(&format!("\n{}", toast.subtitle), 0.0, TextFormat { font_id: ty::BODY_COMPACT_01.font_id(), color: paint::with_alpha(t.text_inverse, 0.85), ..Default::default() });
                    }
                    let g = ui.painter().layout_job(job);
                    let h = (g.size().y + 28.0).max(48.0);
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(320.0, h), Sense::hover());
                    paint::left_border(ui.painter(), rect, 3.0, col);
                    toast.kind.icon().paint(ui, Rect::from_min_size(egui::pos2(rect.left() + 16.0, rect.top() + 14.0), Vec2::splat(20.0)), col);
                    ui.painter().galley(egui::pos2(rect.left() + 48.0, rect.top() + 14.0), g, t.text_inverse);
                    let r = Rect::from_min_size(egui::pos2(rect.right() - 48.0, rect.top()), Vec2::splat(48.0));
                    let close = ui.put(r, IconButton::new(Icon::Close).size(ControlSize::Lg).color(t.icon_inverse).tooltip("Close"));
                    if close.clicked() {
                        remove = Some(toast.id);
                    }
                });
            }
        });
        if let Some(id) = remove {
            self.items.retain(|t| t.id != id);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
}
