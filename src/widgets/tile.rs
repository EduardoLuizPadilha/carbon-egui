//! Tiles (cards) and collapsible sections / accordion.
use super::button::IconButton;
use crate::icons::Icon;
use crate::paint::{self, Interaction};
use crate::theme::{ContextExt, UiExt};
use crate::typography::styles as ty;
use egui::collapsing_header::CollapsingState;
use egui::{Frame, Id, InnerResponse, Margin, Rect, Sense, Ui, Vec2};

/// Carbon tile: a `layer` container; children automatically use the next layering level.
///
/// ```ignore
/// Tile::new().show(ui, |ui| { text::section(ui, "Material"); text::secondary(ui, "AISI 304"); });
/// let r = Tile::new().clickable().show(ui, |ui| {...}); if r.response.clicked() {}
/// Tile::new().selectable(&mut state.selected).show(ui, |ui| {...});
/// ```
pub struct Tile<'a> {
    id: Option<Id>,
    clickable: bool,
    selected: Option<&'a mut bool>,
    padding: f32,
    width: Option<f32>,
    min_height: f32,
    border: bool,
    enabled: bool,
}

impl<'a> Tile<'a> {
    pub fn new() -> Self {
        Self { id: None, clickable: false, selected: None, padding: 16.0, width: None, min_height: 0.0, border: false, enabled: true }
    }
    /// Makes the tile react to hover/click (check `response.clicked()`).
    pub fn clickable(mut self) -> Self {
        self.clickable = true;
        self
    }
    /// Selectable tile with a check mark toggled on click.
    pub fn selectable(mut self, selected: &'a mut bool) -> Self {
        self.selected = Some(selected);
        self.clickable = true;
        self
    }
    pub fn padding(mut self, p: f32) -> Self {
        self.padding = p;
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }
    pub fn min_height(mut self, h: f32) -> Self {
        self.min_height = h;
        self
    }
    /// Draw a 1px border (useful when the tile sits on the same layer color).
    pub fn border(mut self) -> Self {
        self.border = true;
        self
    }
    pub fn enabled(mut self, e: bool) -> Self {
        self.enabled = e;
        self
    }
    pub fn id(mut self, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id = Some(Id::NULL.with(id));
        self
    }

    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let l = ui.layer();
        let theme = ui.carbon();
        let t = &theme.t;
        let w = self.width.unwrap_or(crate::paint::avail_width(ui));
        let pad = self.padding as i8;
        let frame = Frame::new().inner_margin(Margin::same(pad)).fill(l.layer);
        let mut prep = frame.begin(ui);
        let inner_w = (w - self.padding * 2.0).max(10.0);
        prep.content_ui.set_width(inner_w);
        prep.content_ui.set_min_height((self.min_height - self.padding * 2.0).max(0.0));
        let level = prep.content_ui.ctx().carbon_level();
        let inner = prep.content_ui.with_level(level + 1, |ui| ui.vertical(add_contents).inner);
        let rect = prep.content_ui.min_rect().expand(self.padding);
        let id = self.id.unwrap_or_else(|| prep.content_ui.id().with("tile"));
        let enabled = ui.is_enabled() && self.enabled;
        let sense = if self.clickable && enabled { Sense::click() } else { Sense::hover() };
        let mut resp = ui.interact(rect, id, sense);
        let selected = self.selected.as_ref().map(|s| **s).unwrap_or(false);
        let it = Interaction::of(&resp);
        let mut fill = l.layer;
        if self.clickable && enabled {
            if it.active {
                fill = l.layer_active;
            } else if it.hovered {
                fill = l.layer_hover;
            }
        }
        if selected {
            fill = if it.hovered { l.layer_selected_hover } else { l.layer_selected };
        }
        prep.frame.fill = fill;
        let mut resp2 = prep.end(ui);
        resp2 = resp2.union(resp.clone());
        if self.border || selected {
            paint::outline(ui.painter(), rect, 1.0, if selected { t.border_interactive } else { l.border_tile });
        }
        if self.selected.is_some() {
            let icon = if selected { Icon::CheckmarkFilled } else { Icon::CheckmarkOutline };
            icon.paint(ui, Rect::from_min_size(egui::pos2(rect.right() - 16.0 - 16.0, rect.top() + 16.0), Vec2::splat(16.0)), if selected { t.icon_primary } else { t.icon_disabled });
        }
        if it.focused {
            paint::focus_outline(ui.painter(), rect, t);
        }
        if resp.clicked() {
            if let Some(s) = self.selected {
                *s = !*s;
            }
            resp.mark_changed();
        }
        InnerResponse::new(inner, resp.union(resp2))
    }
}

impl Default for Tile<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// Visual style of a [`CollapsibleSection`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SectionStyle {
    /// Filled header bar (inspector / property panel look).
    #[default]
    Panel,
    /// Flat Carbon accordion row with a bottom divider.
    Accordion,
}

/// Collapsible section header + body. State is stored in egui memory by `id`.
///
/// ```ignore
/// CollapsibleSection::new("transform", "Transform").icon(Icon::Move).show(ui, |ui| { /* controls */ });
/// ```
pub struct CollapsibleSection {
    id: Id,
    title: String,
    default_open: bool,
    style: SectionStyle,
    icon: Option<Icon>,
    padding: f32,
}

impl CollapsibleSection {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug, title: impl Into<String>) -> Self {
        Self { id: Id::NULL.with(id), title: title.into(), default_open: true, style: SectionStyle::Panel, icon: None, padding: 8.0 }
    }
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
    pub fn style(mut self, s: SectionStyle) -> Self {
        self.style = s;
        self
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Padding around the body content.
    pub fn padding(mut self, p: f32) -> Self {
        self.padding = p;
        self
    }

    /// Shows the section; returns the body's result when it is (partly) open.
    pub fn show<R>(self, ui: &mut Ui, add_body: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        self.show_with_actions(ui, |_| {}, add_body)
    }

    /// Like [`show`](Self::show) with extra widgets (icon buttons, ...) right-aligned in the header.
    pub fn show_with_actions<R>(self, ui: &mut Ui, add_actions: impl FnOnce(&mut Ui), add_body: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = ui.layer();
        let id = ui.id().with(self.id);
        let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, self.default_open);
        let h = theme.control_size().px().max(32.0).min(40.0);
        let w = crate::paint::avail_width(ui);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
        let it = Interaction::of(&resp);
        if resp.clicked() {
            state.toggle(ui);
        }
        let open_t = state.openness(ui.ctx());
        if ui.is_rect_visible(rect) {
            let bg = match self.style {
                SectionStyle::Panel => if it.hovered { l.layer_accent_hover } else { l.layer_accent },
                SectionStyle::Accordion => if it.hovered { l.layer_hover } else { egui::Color32::TRANSPARENT },
            };
            paint::fill(ui.painter(), rect, bg);
            if self.style == SectionStyle::Accordion {
                paint::bottom_border(ui.painter(), rect, 1.0, l.border_subtle);
            }
            let mut x = rect.left() + 8.0;
            let chevron = if state.is_open() { Icon::ChevronDown } else { Icon::ChevronRight };
            chevron.paint(ui, Rect::from_center_size(egui::pos2(x + 8.0, rect.center().y), Vec2::splat(16.0)), t.icon_primary);
            x += 24.0;
            if let Some(icon) = self.icon {
                icon.paint(ui, Rect::from_center_size(egui::pos2(x + 8.0, rect.center().y), Vec2::splat(16.0)), t.icon_secondary);
                x += 24.0;
            }
            let g = paint::layout(ui, &self.title, ty::HEADING_COMPACT_01);
            paint::text_left_center(ui.painter(), x, rect.center().y, g, t.text_primary);
            if it.focused {
                paint::focus_outline(ui.painter(), rect, t);
            }
        }
        // header actions (right-aligned)
        let mut actions_ui = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(4.0, 0.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
        actions_ui.spacing_mut().item_spacing.x = 0.0;
        add_actions(&mut actions_ui);
        let _ = open_t;
        let pad = self.padding;
        let out = state.show_body_unindented(ui, |ui| {
            ui.with_layer(|ui| {
                ui.vertical(|ui| {
                    Frame::new().inner_margin(Margin::same(pad as i8)).show(ui, |ui| {
                        ui.set_width((w - pad * 2.0).max(10.0));
                        add_body(ui)
                    })
                    .inner
                })
                .inner
            })
        });
        let _ = IconButton::new(Icon::Add);
        out.map(|o| o.inner)
    }
}
