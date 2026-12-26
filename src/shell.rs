//! Application shell: header, side navigation, status bar, central area.
//!
//! Call order inside `eframe::App::ui`: `header` → `status_bar` → `side_nav` → `central` (panels claim space in call order).
use crate::icons::Icon;
use crate::layout::{HEADER_HEIGHT, SIDE_NAV_RAIL_WIDTH, SIDE_NAV_WIDTH, STATUS_BAR_HEIGHT};
use crate::paint::{self, Interaction};
use crate::theme::{Theme, ThemeKind, UiExt};
use crate::tooltip::TooltipExt;
use crate::typography::styles as ty;
use crate::widgets::IconButton;
use egui::{CentralPanel, Frame, Id, Margin, Panel, Rect, Sense, Ui, Vec2};

/// Top application header (48px, always dark like Carbon's UI shell).
///
/// ```ignore
/// shell::Header::new("Acme", "CAD Studio").show(ui, |ui| {
///     menu::bar(ui, |ui| { /* menus */ });
/// }, |ui| {
///     ui.add(IconButton::new(Icon::Settings).tooltip("Settings"));
/// });
/// ```
pub struct Header {
    prefix: String,
    name: String,
}

impl Header {
    pub fn new(prefix: impl Into<String>, name: impl Into<String>) -> Self {
        Self { prefix: prefix.into(), name: name.into() }
    }
    /// `left` content follows the product name; `right` content is right-aligned (icon buttons).
    pub fn show(self, ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
        let shell = Theme::new(ThemeKind::G100);
        let fill = shell.t.background;
        let border = shell.t.border_subtle_00;
        Panel::top("carbon_header")
            .exact_size(HEADER_HEIGHT)
            .show_separator_line(false)
            .frame(Frame::new().fill(fill).inner_margin(Margin::ZERO))
            .show(ui, |ui| {
                ui.with_theme(&shell, |ui| {
                    let rect = ui.max_rect();
                    ui.painter().hline(rect.x_range(), rect.bottom() - 0.5, egui::Stroke::new(1.0, border));
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.add_space(16.0);
                        let t = &shell.t;
                        ui.label(ty::HEADING_COMPACT_01.rich(&self.prefix, t.text_primary));
                        ui.add_space(4.0);
                        ui.label(ty::BODY_COMPACT_01.rich(&self.name, t.text_primary));
                        ui.add_space(24.0);
                        left(ui);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            right(ui);
                        });
                    });
                });
            });
    }
}

/// Header icon action (48×48 ghost icon button, dark shell colors). Use inside [`Header::show`].
pub fn header_action(ui: &mut Ui, icon: Icon, tooltip: &str) -> egui::Response {
    ui.add(IconButton::new(icon).size(crate::layout::ControlSize::Lg).tooltip(tooltip))
}

/// An entry of a [`SideNav`].
#[derive(Clone, Debug)]
pub enum NavEntry {
    Item { icon: Option<Icon>, label: String, badge: Option<u32> },
    Heading(String),
    Divider,
}

impl NavEntry {
    pub fn item(icon: Icon, label: impl Into<String>) -> Self {
        Self::Item { icon: Some(icon), label: label.into(), badge: None }
    }
    pub fn text(label: impl Into<String>) -> Self {
        Self::Item { icon: None, label: label.into(), badge: None }
    }
    pub fn item_badge(icon: Icon, label: impl Into<String>, badge: u32) -> Self {
        Self::Item { icon: Some(icon), label: label.into(), badge: Some(badge) }
    }
    pub fn heading(label: impl Into<String>) -> Self {
        Self::Heading(label.into())
    }
    pub fn divider() -> Self {
        Self::Divider
    }
}

/// Left side navigation (256px expanded, 48px rail). `selected` indexes into `entries`.
///
/// ```ignore
/// SideNav::new("nav", &entries, &mut state.page, &mut state.nav_expanded).show(ui);
/// ```
pub struct SideNav<'a> {
    id: Id,
    entries: &'a [NavEntry],
    selected: &'a mut usize,
    expanded: &'a mut bool,
}

impl<'a> SideNav<'a> {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug, entries: &'a [NavEntry], selected: &'a mut usize, expanded: &'a mut bool) -> Self {
        Self { id: Id::NULL.with(id), entries, selected, expanded }
    }
    /// Returns `true` if the selection changed.
    pub fn show(self, ui: &mut Ui) -> bool {
        let theme = ui.carbon();
        let t = theme.t.clone();
        let l = *theme.layer(0);
        let width = if *self.expanded { SIDE_NAV_WIDTH } else { SIDE_NAV_RAIL_WIDTH };
        let mut changed = false;
        let expanded = *self.expanded;
        let mut toggle = false;
        Panel::left(self.id)
            .exact_size(width)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(l.layer).inner_margin(Margin::ZERO))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let full = ui.max_rect();
                ui.painter().vline(full.right() - 0.5, full.y_range(), egui::Stroke::new(1.0, l.border_subtle));
                ui.add_space(8.0);
                for (i, e) in self.entries.iter().enumerate() {
                    match e {
                        NavEntry::Heading(h) => {
                            if expanded {
                                ui.add_space(8.0);
                                let (r, _) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::hover());
                                let g = paint::layout(ui, h, ty::LABEL_01);
                                paint::text_left_center(ui.painter(), r.left() + 16.0, r.center().y, g, t.text_helper);
                            } else {
                                ui.add_space(8.0);
                            }
                        }
                        NavEntry::Divider => {
                            let (r, _) = ui.allocate_exact_size(Vec2::new(width, 9.0), Sense::hover());
                            ui.painter().hline((r.left() + 8.0)..=(r.right() - 8.0), r.center().y, egui::Stroke::new(1.0, l.border_subtle));
                        }
                        NavEntry::Item { icon, label, badge } => {
                            let h = 32.0;
                            let (r, _) = ui.allocate_exact_size(Vec2::new(width - 1.0, h), Sense::hover());
                            let resp = ui.interact(r, self.id.with(i), Sense::click());
                            let it = Interaction::of(&resp);
                            let selected = *self.selected == i;
                            let bg = if selected { l.layer_selected } else if it.hovered { l.layer_hover } else { egui::Color32::TRANSPARENT };
                            paint::fill(ui.painter(), r, bg);
                            if selected {
                                paint::left_border(ui.painter(), r, 3.0, t.border_interactive);
                            }
                            let mut x = r.left() + 16.0;
                            if let Some(ic) = icon {
                                ic.paint(ui, paint::rect_at_left(r, x, Vec2::splat(16.0)), if selected { t.icon_primary } else { t.icon_secondary });
                                x += 28.0;
                            }
                            if expanded {
                                let g = paint::layout_truncated(ui, label, if selected { ty::HEADING_COMPACT_01 } else { ty::BODY_COMPACT_01 }, (r.right() - x - 16.0 - if badge.is_some() { 28.0 } else { 0.0 }).max(10.0));
                                paint::text_left_center(ui.painter(), x, r.center().y, g, if selected { t.text_primary } else { t.text_secondary });
                                if let Some(b) = badge {
                                    let bg = Rect::from_center_size(egui::pos2(r.right() - 24.0, r.center().y), Vec2::new(24.0, 16.0));
                                    ui.painter().rect_filled(bg, egui::CornerRadius::same(8), t.support_error);
                                    let g = paint::layout(ui, &b.to_string(), ty::CAPTION_01);
                                    paint::text_center(ui.painter(), bg.center(), g, egui::Color32::WHITE);
                                }
                            } else {
                                let _ = crate::tooltip::text(resp.clone(), label);
                            }
                            if resp.clicked() && *self.selected != i {
                                *self.selected = i;
                                changed = true;
                            }
                            if it.focused {
                                paint::focus_outline(ui.painter(), r, &t);
                            }
                        }
                    }
                }
                // collapse toggle pinned to bottom
                let rest = ui.available_height();
                if rest > 40.0 {
                    ui.add_space(rest - 40.0);
                }
                let icon = if expanded { Icon::ChevronLeft } else { Icon::ChevronRight };
                let b = ui.add(IconButton::new(icon).size(crate::layout::ControlSize::Lg).tooltip(if expanded { "Collapse" } else { "Expand" }));
                if b.clicked() {
                    toggle = true;
                }
            });
        if toggle {
            *self.expanded = !*self.expanded;
        }
        changed
    }
}

/// Bottom status bar (24px). `left` items flow left-to-right, `right` items right-to-left.
///
/// ```ignore
/// shell::StatusBar::show(ui, |ui| { shell::status_item(ui, Some(Icon::CheckmarkFilled), "Ready"); }, |ui| { shell::status_item(ui, None, "60 FPS"); });
/// ```
pub struct StatusBar;

impl StatusBar {
    pub fn show(ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
        let theme = ui.carbon();
        let l = *theme.layer(0);
        Panel::bottom("carbon_status_bar")
            .exact_size(STATUS_BAR_HEIGHT)
            .show_separator_line(false)
            .frame(Frame::new().fill(l.layer).inner_margin(Margin::symmetric(8, 0)))
            .show(ui, |ui| {
                let r = ui.max_rect();
                ui.painter().hline(r.x_range(), r.top() + 0.5, egui::Stroke::new(1.0, l.border_subtle));
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 16.0;
                    left(ui);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 16.0;
                        right(ui);
                    });
                });
            });
    }
}

/// A status bar item: optional icon + 12px text.
pub fn status_item(ui: &mut Ui, icon: Option<Icon>, text: &str) -> egui::Response {
    let theme = ui.carbon();
    let t = &theme.t;
    let g = paint::layout(ui, text, ty::LABEL_01);
    let w = g.size().x + if icon.is_some() { 20.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, STATUS_BAR_HEIGHT), Sense::click());
    let mut x = rect.left();
    if let Some(ic) = icon {
        ic.paint(ui, paint::rect_at_left(rect, x, Vec2::splat(14.0)), t.icon_secondary);
        x += 20.0;
    }
    paint::text_left_center(ui.painter(), x, rect.center().y, g, if resp.hovered() { t.text_primary } else { t.text_secondary });
    resp
}

/// The central work area (`background` fill, no padding). Call last.
pub fn central<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    let bg = ui.carbon().t.background;
    CentralPanel::default().frame(Frame::new().fill(bg).inner_margin(Margin::ZERO)).show(ui, add_contents).inner
}

/// Fills the whole window with the theme background; call at the very start of `App::ui` when you do not use panels.
pub fn background(ui: &mut Ui) {
    let bg = ui.carbon().t.background;
    ui.painter().rect_filled(ui.max_rect(), 0.0, bg);
}

#[allow(dead_code)]
fn _t(r: egui::Response) -> egui::Response {
    r.tooltip("")
}
