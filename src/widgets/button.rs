//! Buttons: primary, secondary, tertiary, ghost, danger variants and icon buttons.
use crate::icons::Icon;
use crate::layout::ControlSize;
use crate::paint::{self, Interaction};
use crate::theme::{Tokens, UiExt};
use crate::tooltip::TooltipExt;
use crate::typography::styles as ty;
use egui::{Color32, Rect, Response, Sense, Ui, Vec2, Widget, WidgetInfo, WidgetType};

/// Visual kind of a [`Button`] / [`IconButton`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ButtonKind {
    /// Filled blue — the single main action of a view.
    #[default]
    Primary,
    /// Filled gray — secondary action next to a primary.
    Secondary,
    /// Outlined.
    Tertiary,
    /// Text only (link colored).
    Ghost,
    /// Filled red — destructive action.
    Danger,
    /// Outlined red.
    DangerTertiary,
    /// Red text only.
    DangerGhost,
}

#[derive(Clone, Copy)]
pub(crate) struct ButtonColors {
    pub bg: Color32,
    pub fg: Color32,
    pub border: Option<Color32>,
}

pub(crate) fn button_colors(kind: ButtonKind, t: &Tokens, it: Interaction, selected: bool, icon_only: bool) -> ButtonColors {
    use ButtonKind::*;
    let none = Color32::TRANSPARENT;
    if !it.enabled {
        return match kind {
            Primary | Secondary | Danger => ButtonColors { bg: t.button_disabled, fg: t.text_on_color_disabled, border: None },
            Tertiary | DangerTertiary => ButtonColors { bg: none, fg: t.text_on_color_disabled, border: Some(t.button_disabled) },
            Ghost | DangerGhost => ButtonColors { bg: none, fg: t.text_on_color_disabled, border: None },
        };
    }
    let pick = |normal: Color32, hover: Color32, active: Color32| if it.active { active } else if it.hovered { hover } else { normal };
    match kind {
        Primary => ButtonColors { bg: pick(t.button_primary, t.button_primary_hover, t.button_primary_active), fg: t.text_on_color, border: None },
        Secondary => ButtonColors { bg: pick(t.button_secondary, t.button_secondary_hover, t.button_secondary_active), fg: t.text_on_color, border: None },
        Danger => ButtonColors { bg: pick(t.button_danger_primary, t.button_danger_hover, t.button_danger_active), fg: t.text_on_color, border: None },
        Tertiary => {
            let on = it.hovered || it.active;
            ButtonColors {
                bg: pick(none, t.button_tertiary_hover, t.button_tertiary_active),
                fg: if on { t.text_inverse } else { t.button_tertiary },
                border: Some(t.button_tertiary),
            }
        }
        DangerTertiary => {
            let on = it.hovered || it.active;
            ButtonColors {
                bg: pick(none, t.button_danger_hover, t.button_danger_active),
                fg: if on { t.text_on_color } else { t.button_danger_secondary },
                border: Some(t.button_danger_secondary),
            }
        }
        Ghost => {
            let bg = if selected { t.background_selected } else { pick(none, t.background_hover, t.background_active) };
            let bg = if selected && it.hovered { t.background_selected_hover } else { bg };
            let fg = if icon_only { t.icon_primary } else if it.hovered { t.link_primary_hover } else { t.link_primary };
            ButtonColors { bg, fg, border: None }
        }
        DangerGhost => {
            let on = it.hovered || it.active;
            ButtonColors { bg: pick(none, t.button_danger_hover, t.button_danger_active), fg: if on { t.text_on_color } else { t.button_danger_secondary }, border: None }
        }
    }
}

/// A Carbon text button, optionally with a trailing icon.
///
/// ```ignore
/// if ui.add(Button::primary("Save").icon(Icon::Save)).clicked() { /* ... */ }
/// ui.add(Button::ghost("Cancel").size(ControlSize::Sm));
/// ```
pub struct Button {
    label: String,
    kind: ButtonKind,
    size: Option<ControlSize>,
    icon: Option<Icon>,
    icon_leading: bool,
    full_width: bool,
    min_width: f32,
    enabled: bool,
    selected: bool,
    tooltip: Option<String>,
    shortcut: Option<String>,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            kind: ButtonKind::Primary,
            size: None,
            icon: None,
            icon_leading: false,
            full_width: false,
            min_width: 0.0,
            enabled: true,
            selected: false,
            tooltip: None,
            shortcut: None,
        }
    }
    pub fn primary(label: impl Into<String>) -> Self {
        Self::new(label)
    }
    pub fn secondary(label: impl Into<String>) -> Self {
        Self::new(label).kind(ButtonKind::Secondary)
    }
    pub fn tertiary(label: impl Into<String>) -> Self {
        Self::new(label).kind(ButtonKind::Tertiary)
    }
    pub fn ghost(label: impl Into<String>) -> Self {
        Self::new(label).kind(ButtonKind::Ghost)
    }
    pub fn danger(label: impl Into<String>) -> Self {
        Self::new(label).kind(ButtonKind::Danger)
    }
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }
    /// Control height (default: theme density).
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }
    /// Trailing icon (Carbon style).
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self.icon_leading = false;
        self
    }
    /// Leading icon (left of the label).
    pub fn icon_leading(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self.icon_leading = true;
        self
    }
    /// Stretch to the available width (label left, icon right — the Carbon "expressive" layout).
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }
    pub fn min_width(mut self, w: f32) -> Self {
        self.min_width = w;
        self
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    /// Toggled-on look (only visible for ghost buttons).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(text.into());
        self
    }
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }
}

impl Widget for Button {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let size = self.size.unwrap_or(theme.control_size());
        let h = size.px();
        let pad = size.padding_x();
        let galley = paint::layout(ui, &self.label, ty::BODY_COMPACT_01);
        let icon_px = 16.0;
        let gap = if self.icon.is_some() && !self.label.is_empty() { if size == ControlSize::Xs { 8.0 } else { 12.0 } } else { 0.0 };
        let content_w = galley.size().x + if self.icon.is_some() { icon_px + gap } else { 0.0 };
        let mut w = (pad * 2.0 + content_w).max(self.min_width);
        if self.full_width {
            w = crate::paint::avail_width(ui).max(w);
        }
        let enabled = ui.is_enabled() && self.enabled;
        let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(w, h), if enabled { Sense::click() } else { Sense::hover() });
        let label = self.label.clone();
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label.clone()));
        if ui.is_rect_visible(rect) {
            let mut it = Interaction::of(&resp);
            it.enabled = enabled;
            let c = button_colors(self.kind, t, it, self.selected, false);
            let bg = if it.active || !it.enabled { c.bg } else { paint::fade(ui, resp.id.with("bg"), it.hovered, button_colors(self.kind, t, Interaction { hovered: false, active: false, ..it }, self.selected, false).bg, c.bg) };
            let p = ui.painter();
            paint::fill(p, rect, bg);
            if let Some(b) = c.border {
                paint::outline(p, rect, 1.0, b);
            }
            let cy = rect.center().y;
            if self.icon_leading {
                let mut x = rect.left() + pad;
                if let Some(icon) = self.icon {
                    icon.paint(ui, Rect::from_center_size(egui::pos2(x + icon_px * 0.5, cy), Vec2::splat(icon_px)), c.fg);
                    x += icon_px + gap;
                }
                paint::text_left_center(ui.painter(), x, cy, galley, c.fg);
            } else {
                paint::text_left_center(p, rect.left() + pad, cy, galley, c.fg);
                if let Some(icon) = self.icon {
                    let ix = rect.right() - pad - icon_px * 0.5;
                    icon.paint(ui, Rect::from_center_size(egui::pos2(ix, cy), Vec2::splat(icon_px)), c.fg);
                }
            }
            if it.focused {
                paint::focus_ring(ui.painter(), rect, t);
            }
        }
        if let Some(tip) = &self.tooltip {
            resp = match &self.shortcut {
                Some(s) => resp.tooltip_shortcut(tip, s),
                None => resp.tooltip(tip),
            };
        }
        resp
    }
}

/// Square icon-only button (toolbars, panel headers). Always give it a tooltip for accessibility.
///
/// ```ignore
/// if ui.add(IconButton::new(Icon::Settings).tooltip("Settings")).clicked() {}
/// ```
pub struct IconButton {
    icon: Icon,
    kind: ButtonKind,
    size: Option<ControlSize>,
    enabled: bool,
    selected: bool,
    tooltip: Option<String>,
    shortcut: Option<String>,
    icon_px: Option<f32>,
    badge: bool,
    color: Option<Color32>,
}

impl IconButton {
    /// Ghost icon button (default).
    pub fn new(icon: Icon) -> Self {
        Self { icon, kind: ButtonKind::Ghost, size: None, enabled: true, selected: false, tooltip: None, shortcut: None, icon_px: None, badge: false, color: None }
    }
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    /// Toggled-on look (highlighted background).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(text.into());
        self
    }
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }
    /// Overrides the icon size (default 16, or 20 for Lg and above).
    pub fn icon_size(mut self, px: f32) -> Self {
        self.icon_px = Some(px);
        self
    }
    /// Shows a small notification dot.
    pub fn badge(mut self, on: bool) -> Self {
        self.badge = on;
        self
    }
    /// Overrides the icon color.
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }
}

impl Widget for IconButton {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let size = self.size.unwrap_or(theme.control_size());
        let side = size.px();
        let icon_px = self.icon_px.unwrap_or(if side >= 48.0 { 20.0 } else { 16.0 });
        let enabled = ui.is_enabled() && self.enabled;
        let (rect, mut resp) = ui.allocate_exact_size(Vec2::splat(side), if enabled { Sense::click() } else { Sense::hover() });
        let tip = self.tooltip.clone().unwrap_or_else(|| self.icon.friendly_name().to_owned());
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, tip.clone()));
        if ui.is_rect_visible(rect) {
            let mut it = Interaction::of(&resp);
            it.enabled = enabled;
            let c = button_colors(self.kind, t, it, self.selected, true);
            let base = button_colors(self.kind, t, Interaction { hovered: false, active: false, ..it }, self.selected, true).bg;
            let bg = if it.active || !it.enabled { c.bg } else { paint::fade(ui, resp.id.with("bg"), it.hovered, base, c.bg) };
            let p = ui.painter();
            paint::fill(p, rect, bg);
            if let Some(b) = c.border {
                paint::outline(p, rect, 1.0, b);
            }
            let fg = if !enabled { t.icon_disabled } else { self.color.unwrap_or(c.fg) };
            self.icon.paint(ui, Rect::from_center_size(rect.center(), Vec2::splat(icon_px)), fg);
            if self.badge {
                ui.painter().circle_filled(egui::pos2(rect.center().x + icon_px * 0.45, rect.center().y - icon_px * 0.45), 3.5, t.support_error);
            }
            if it.focused {
                paint::focus_ring(ui.painter(), rect, t);
            }
        }
        if self.tooltip.is_some() {
            resp = match &self.shortcut {
                Some(s) => resp.tooltip_shortcut(&tip, s),
                None => resp.tooltip(&tip),
            };
        }
        resp
    }
}
