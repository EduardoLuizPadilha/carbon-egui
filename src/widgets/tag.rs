//! Tags, status indicators and badges.
use crate::icons::Icon;
use crate::paint::{self, Interaction};
use crate::theme::{Tokens, UiExt};
use crate::typography::styles as ty;
use egui::{Color32, CornerRadius, Rect, Response, Sense, Stroke, Ui, Vec2, Widget, WidgetInfo, WidgetType};

/// Tag color kind (Carbon tag palette).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TagKind {
    Red,
    Magenta,
    Purple,
    Blue,
    Cyan,
    Teal,
    Green,
    #[default]
    Gray,
    CoolGray,
    WarmGray,
    /// Inverse background (high emphasis).
    HighContrast,
    /// Transparent with outline.
    Outline,
}

impl TagKind {
    pub const ALL: [TagKind; 12] = [
        Self::Red,
        Self::Magenta,
        Self::Purple,
        Self::Blue,
        Self::Cyan,
        Self::Teal,
        Self::Green,
        Self::Gray,
        Self::CoolGray,
        Self::WarmGray,
        Self::HighContrast,
        Self::Outline,
    ];
    /// (background, foreground, hover, border)
    pub fn colors(self, t: &Tokens) -> (Color32, Color32, Color32, Color32) {
        use TagKind::*;
        match self {
            Red => (t.tag_background_red, t.tag_color_red, t.tag_hover_red, t.tag_border_red),
            Magenta => (t.tag_background_magenta, t.tag_color_magenta, t.tag_hover_magenta, t.tag_border_magenta),
            Purple => (t.tag_background_purple, t.tag_color_purple, t.tag_hover_purple, t.tag_border_purple),
            Blue => (t.tag_background_blue, t.tag_color_blue, t.tag_hover_blue, t.tag_border_blue),
            Cyan => (t.tag_background_cyan, t.tag_color_cyan, t.tag_hover_cyan, t.tag_border_cyan),
            Teal => (t.tag_background_teal, t.tag_color_teal, t.tag_hover_teal, t.tag_border_teal),
            Green => (t.tag_background_green, t.tag_color_green, t.tag_hover_green, t.tag_border_green),
            Gray => (t.tag_background_gray, t.tag_color_gray, t.tag_hover_gray, t.tag_border_gray),
            CoolGray => (t.tag_background_cool_gray, t.tag_color_cool_gray, t.tag_hover_cool_gray, t.tag_border_cool_gray),
            WarmGray => (t.tag_background_warm_gray, t.tag_color_warm_gray, t.tag_hover_warm_gray, t.tag_border_warm_gray),
            HighContrast => (t.background_inverse, t.text_inverse, t.background_inverse_hover, t.background_inverse),
            Outline => (Color32::TRANSPARENT, t.text_primary, t.background_hover, t.background_inverse),
        }
    }
}

/// Tag heights.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TagSize {
    /// 18px
    Sm,
    /// 24px
    #[default]
    Md,
    /// 32px
    Lg,
}

impl TagSize {
    pub fn px(self) -> f32 {
        match self {
            TagSize::Sm => 18.0,
            TagSize::Md => 24.0,
            TagSize::Lg => 32.0,
        }
    }
}

/// Result of showing a [`Tag`].
pub struct TagOutput {
    pub response: Response,
    /// The dismiss (x) button was clicked.
    pub dismissed: bool,
}

/// Carbon tag: read-only, operational (clickable), selectable or dismissible.
///
/// ```ignore
/// ui.add(Tag::new("Beta").kind(TagKind::Purple));
/// if Tag::new("Filter: Steel").dismissible().show(ui).dismissed { /* remove filter */ }
/// ```
pub struct Tag {
    text: String,
    kind: TagKind,
    size: TagSize,
    icon: Option<Icon>,
    dismissible: bool,
    clickable: bool,
    selected: Option<bool>,
    enabled: bool,
}

impl Tag {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), kind: TagKind::Gray, size: TagSize::Md, icon: None, dismissible: false, clickable: false, selected: None, enabled: true }
    }
    pub fn kind(mut self, kind: TagKind) -> Self {
        self.kind = kind;
        self
    }
    pub fn size(mut self, size: TagSize) -> Self {
        self.size = size;
        self
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Adds an "x" button; check [`TagOutput::dismissed`].
    pub fn dismissible(mut self) -> Self {
        self.dismissible = true;
        self
    }
    /// Makes the tag clickable (operational tag).
    pub fn clickable(mut self) -> Self {
        self.clickable = true;
        self
    }
    /// Selectable tag state; clicking toggles it (read `response.clicked()`).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self.clickable = true;
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }

    pub fn show(self, ui: &mut Ui) -> TagOutput {
        let theme = ui.carbon();
        let t = &theme.t;
        let h = self.size.px();
        let galley = paint::layout(ui, &self.text, ty::LABEL_01);
        let pad = 8.0;
        let icon_px = 16.0;
        let mut w = pad * 2.0 + galley.size().x;
        if self.icon.is_some() {
            w += icon_px + 4.0;
        }
        if self.dismissible {
            w += icon_px + 4.0 - 4.0;
        }
        let enabled = ui.is_enabled() && self.enabled;
        let sense = if enabled && (self.clickable || self.dismissible) { Sense::click() } else { Sense::hover() };
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), sense);
        let txt = self.text.clone();
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, txt.clone()));
        let mut dismissed = false;
        if ui.is_rect_visible(rect) {
            let it = Interaction::of(&resp);
            let (bg0, fg0, hover, border) = self.kind.colors(t);
            let mut bg = bg0;
            let mut fg = fg0;
            let mut stroke = if self.kind == TagKind::Outline { Some(border) } else { None };
            if let Some(sel) = self.selected {
                if sel {
                    bg = t.background_inverse;
                    fg = t.text_inverse;
                    stroke = None;
                } else if self.kind != TagKind::Outline {
                    stroke = Some(border);
                }
            }
            let close_rect = Rect::from_center_size(egui::pos2(rect.right() - pad - icon_px * 0.5 + 4.0, rect.center().y), Vec2::splat(icon_px));
            let close_hover = self.dismissible && enabled && ui.input(|i| i.pointer.hover_pos()).is_some_and(|p| close_rect.contains(p)) && resp.hovered();
            if enabled && (self.clickable) && it.hovered && !close_hover && self.selected != Some(true) {
                bg = hover;
            }
            if !enabled {
                bg = if self.kind == TagKind::Outline { Color32::TRANSPARENT } else { t.button_disabled };
                fg = t.text_on_color_disabled;
                stroke = if self.kind == TagKind::Outline { Some(t.border_disabled) } else { None };
            }
            let p = ui.painter();
            p.rect_filled(rect, CornerRadius::same((h / 2.0) as u8), bg);
            if let Some(s) = stroke {
                p.rect_stroke(rect, CornerRadius::same((h / 2.0) as u8), Stroke::new(1.0, s), egui::epaint::StrokeKind::Inside);
            }
            let mut x = rect.left() + pad;
            if let Some(icon) = self.icon {
                icon.paint(ui, Rect::from_center_size(egui::pos2(x + icon_px * 0.5, rect.center().y), Vec2::splat(icon_px)), fg);
                x += icon_px + 4.0;
            }
            paint::text_left_center(ui.painter(), x, rect.center().y, galley, fg);
            if self.dismissible {
                if close_hover {
                    ui.painter().circle_filled(close_rect.center(), icon_px * 0.5, paint::with_alpha(fg, 0.15));
                }
                Icon::Close.paint(ui, close_rect.shrink(2.0), fg);
                if resp.clicked() && close_hover {
                    dismissed = true;
                }
            }
            if it.focused {
                paint::focus_outline(ui.painter(), rect, t);
            }
        }
        TagOutput { response: resp, dismissed }
    }
}

impl Widget for Tag {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui).response
    }
}

/// Kinds of [`StatusIndicator`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusKind {
    Success,
    Info,
    Warning,
    Error,
    Running,
    Pending,
    Stopped,
    Unknown,
}

/// Icon + label status (e.g. "Running", "Failed").
///
/// ```ignore
/// ui.add(StatusIndicator::new(StatusKind::Success, "Build passed"));
/// ```
pub struct StatusIndicator {
    kind: StatusKind,
    label: String,
}

impl StatusIndicator {
    pub fn new(kind: StatusKind, label: impl Into<String>) -> Self {
        Self { kind, label: label.into() }
    }
}

impl StatusKind {
    pub fn icon(self) -> Icon {
        match self {
            StatusKind::Success => Icon::CheckmarkFilled,
            StatusKind::Info => Icon::InformationFilled,
            StatusKind::Warning => Icon::WarningAltFilled,
            StatusKind::Error => Icon::ErrorFilled,
            StatusKind::Running => Icon::PlayFilledAlt,
            StatusKind::Pending => Icon::Time,
            StatusKind::Stopped => Icon::StopFilledAlt,
            StatusKind::Unknown => Icon::Help,
        }
    }
    pub fn color(self, t: &Tokens) -> Color32 {
        match self {
            StatusKind::Success => t.support_success,
            StatusKind::Info => t.support_info,
            StatusKind::Warning => t.support_warning,
            StatusKind::Error => t.support_error,
            StatusKind::Running => t.status_green,
            StatusKind::Pending => t.status_gray,
            StatusKind::Stopped => t.status_red,
            StatusKind::Unknown => t.status_gray,
        }
    }
}

impl Widget for StatusIndicator {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let galley = paint::layout(ui, &self.label, ty::BODY_COMPACT_01);
        let size = Vec2::new(16.0 + 8.0 + galley.size().x, 24.0);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
        if ui.is_rect_visible(rect) {
            self.kind.icon().paint(ui, paint::rect_at_left(rect, rect.left(), Vec2::splat(16.0)), self.kind.color(t));
            paint::text_left_center(ui.painter(), rect.left() + 24.0, rect.center().y, galley, t.text_primary);
        }
        resp
    }
}

/// Small count badge (e.g. unread notifications). `Badge::dot()` draws only a dot.
pub struct Badge {
    count: Option<u32>,
    color: Option<Color32>,
}

impl Badge {
    pub fn new(count: u32) -> Self {
        Self { count: Some(count), color: None }
    }
    pub fn dot() -> Self {
        Self { count: None, color: None }
    }
    pub fn color(mut self, c: Color32) -> Self {
        self.color = Some(c);
        self
    }
}

impl Widget for Badge {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let bg = self.color.unwrap_or(t.support_error);
        match self.count {
            None => {
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 4.0, bg);
                resp
            }
            Some(n) => {
                let txt = if n > 99 { "99+".to_owned() } else { n.to_string() };
                let galley = paint::layout(ui, &txt, ty::CAPTION_01);
                let w = (galley.size().x + 10.0).max(16.0);
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
                paint::text_center(ui.painter(), rect.center(), galley, Color32::WHITE);
                resp
            }
        }
    }
}
