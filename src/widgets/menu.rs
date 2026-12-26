//! Menus: menu bar, menu items, context menu, overflow menu.
use super::button::IconButton;
use crate::icons::Icon;
use crate::paint::{self, Interaction};
use crate::theme::UiExt;
use crate::typography::styles as ty;
use egui::containers::menu::{self as egui_menu, MenuBar};
use egui::containers::{Popup, PopupCloseBehavior};
use egui::{InnerResponse, Response, Sense, Ui, Vec2, Widget, WidgetInfo, WidgetType};

/// One row inside a menu / context menu / overflow menu. Closes the menu when clicked.
///
/// ```ignore
/// if ui.add(MenuItem::new("Open…").icon(Icon::FolderOpen).shortcut("Ctrl+O")).clicked() { /* … */ }
/// ui.add(MenuItem::new("Show grid").checked(state.grid));
/// ui.add(MenuItem::new("Delete").danger());
/// ```
pub struct MenuItem {
    label: String,
    icon: Option<Icon>,
    shortcut: Option<String>,
    enabled: bool,
    checked: Option<bool>,
    danger: bool,
    keep_open: bool,
}

impl MenuItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), icon: None, shortcut: None, enabled: true, checked: None, danger: false, keep_open: false }
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Right-aligned shortcut hint (display only).
    pub fn shortcut(mut self, s: impl Into<String>) -> Self {
        self.shortcut = Some(s.into());
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
    /// Shows a check mark when `true` (checkable item).
    pub fn checked(mut self, c: bool) -> Self {
        self.checked = Some(c);
        self
    }
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
    /// Do not close the menu on click.
    pub fn keep_open(mut self) -> Self {
        self.keep_open = true;
        self
    }
}

impl Widget for MenuItem {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = theme.layer(0);
        let h = 32.0;
        let label_g = paint::layout(ui, &self.label, ty::BODY_COMPACT_01);
        let sc_g = self.shortcut.as_ref().map(|s| paint::layout(ui, s, ty::CODE_01));
        let want = 16.0 + 16.0 + 8.0 + label_g.size().x + sc_g.as_ref().map(|g| 32.0 + g.size().x).unwrap_or(0.0) + 16.0;
        let w = crate::paint::avail_width(ui).max(want).max(200.0);
        let enabled = ui.is_enabled() && self.enabled;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), if enabled { Sense::click() } else { Sense::hover() });
        let label = self.label.clone();
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label.clone()));
        if ui.is_rect_visible(rect) {
            let it = Interaction::of(&resp);
            let (fg, hover_bg) = if self.danger { (t.support_error, t.button_danger_primary) } else { (t.text_primary, l.layer_hover) };
            if it.hovered {
                let bg = hover_bg;
                paint::fill(ui.painter(), rect, bg);
            }
            let fg_final = if !enabled { t.text_disabled } else if self.danger && it.hovered { t.text_on_color } else { fg };
            let mut x = rect.left() + 16.0;
            if let Some(c) = self.checked {
                if c {
                    Icon::Checkmark.paint(ui, paint::rect_at_left(rect, x, Vec2::splat(16.0)), fg_final);
                }
                x += 24.0;
            } else if let Some(icon) = self.icon {
                icon.paint(ui, paint::rect_at_left(rect, x, Vec2::splat(16.0)), if enabled { if self.danger && it.hovered { t.text_on_color } else { t.icon_primary } } else { t.icon_disabled });
                x += 24.0;
            } else {
                x += 0.0;
            }
            paint::text_left_center(ui.painter(), x, rect.center().y, label_g, fg_final);
            if let Some(g) = sc_g {
                paint::text_right_center(ui.painter(), rect.right() - 16.0, rect.center().y, g, if enabled { t.text_secondary } else { t.text_disabled });
            }
            if it.focused {
                paint::focus_outline(ui.painter(), rect, t);
            }
        }
        if resp.clicked() && !self.keep_open && egui_menu::is_in_menu(ui) {
            ui.close();
        }
        resp
    }
}

/// Thin separator between menu groups.
pub fn separator(ui: &mut Ui) {
    let l = ui.carbon().layer(0).border_subtle;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(crate::paint::avail_width(ui).max(200.0), 9.0), Sense::hover());
    ui.painter().hline(rect.x_range(), rect.center().y, egui::Stroke::new(1.0, l));
}

fn prepare(ui: &mut Ui) {
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    ui.set_min_width(220.0);
}

/// Application menu bar. Put [`menu`] calls inside.
///
/// ```ignore
/// menu::bar(ui, |ui| {
///     menu::menu(ui, "File", |ui| { ui.add(MenuItem::new("Open…").shortcut("Ctrl+O")); });
/// });
/// ```
pub fn bar<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    MenuBar::new().ui(ui, add_contents)
}

/// A top-level (or nested submenu) menu button with content.
pub fn menu<R>(ui: &mut Ui, title: &str, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<Option<R>> {
    let color = ui.carbon().t.text_primary;
    ui.menu_button(egui::RichText::new(title).font(ty::BODY_COMPACT_01.font_id()).color(color), |ui| {
        prepare(ui);
        add_contents(ui)
    })
}

/// Right-click context menu for a response.
///
/// ```ignore
/// menu::context(&resp, |ui| { ui.add(MenuItem::new("Rename").shortcut("F2")); });
/// ```
pub fn context(resp: &Response, add_contents: impl FnOnce(&mut Ui)) {
    resp.context_menu(|ui| {
        prepare(ui);
        add_contents(ui);
    });
}

/// Overflow ("kebab") menu button. Returns the button response.
///
/// ```ignore
/// menu::overflow(ui, |ui| { ui.add(MenuItem::new("Duplicate")); ui.add(MenuItem::new("Delete").danger()); });
/// ```
pub fn overflow(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) -> Response {
    let resp = ui.add(IconButton::new(Icon::OverflowMenuVertical).tooltip("Options"));
    Popup::menu(&resp).close_behavior(PopupCloseBehavior::CloseOnClick).show(|ui| {
        prepare(ui);
        add_contents(ui);
    });
    resp
}
