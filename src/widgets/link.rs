//! Hyperlinks.
use crate::icons::Icon;
use crate::paint::{self, Interaction};
use crate::theme::UiExt;
use crate::typography::{styles as ty, TypeStyle};
use egui::{Rect, Response, Sense, Ui, Vec2, Widget, WidgetInfo, WidgetType};

/// Text link. With [`Link::href`] it opens the URL in the browser when clicked.
///
/// ```ignore
/// if ui.add(Link::new("Documentation").href("https://carbondesignsystem.com")).clicked() {}
/// ```
pub struct Link {
    text: String,
    href: Option<String>,
    style: TypeStyle,
    icon: Option<Icon>,
    visited: bool,
    inline: bool,
    enabled: bool,
}

impl Link {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), href: None, style: ty::BODY_COMPACT_01, icon: None, visited: false, inline: false, enabled: true }
    }
    pub fn href(mut self, url: impl Into<String>) -> Self {
        self.href = Some(url.into());
        self
    }
    pub fn style(mut self, style: TypeStyle) -> Self {
        self.style = style;
        self
    }
    /// Trailing icon (e.g. `Icon::Launch` for external links).
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn visited(mut self, v: bool) -> Self {
        self.visited = v;
        self
    }
    /// Always underlined (for use inside paragraphs).
    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
}

impl Widget for Link {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let galley = paint::layout(ui, &self.text, self.style);
        let icon_px = 16.0;
        let gap = if self.icon.is_some() { 4.0 } else { 0.0 };
        let size = Vec2::new(galley.size().x + gap + if self.icon.is_some() { icon_px } else { 0.0 }, galley.size().y.max(self.style.line_px()));
        let enabled = ui.is_enabled() && self.enabled;
        let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
        let text = self.text.clone();
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Link, enabled, text.clone()));
        if ui.is_rect_visible(rect) {
            let it = Interaction::of(&resp);
            let color = if !enabled {
                t.text_disabled
            } else if it.active {
                t.text_primary
            } else if it.hovered {
                t.link_primary_hover
            } else if self.visited {
                t.link_visited
            } else {
                t.link_primary
            };
            let gsize = galley.size();
            paint::text_left_center(ui.painter(), rect.left(), rect.center().y, galley, color);
            if (it.hovered || self.inline) && enabled {
                let y = rect.center().y + gsize.y * 0.5 - 1.0;
                ui.painter().hline(rect.left()..=rect.left() + gsize.x, y, egui::Stroke::new(1.0, color));
            }
            if let Some(icon) = self.icon {
                icon.paint(ui, Rect::from_center_size(egui::pos2(rect.right() - icon_px * 0.5, rect.center().y), Vec2::splat(icon_px)), color);
            }
            if it.focused {
                paint::focus_outline(ui.painter(), rect.expand(2.0), t);
            }
        }
        if enabled && resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            if let Some(url) = &self.href {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        }
        resp
    }
}
