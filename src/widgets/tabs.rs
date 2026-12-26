//! Tabs (line & contained) and content switcher.
use crate::icons::Icon;
use crate::layout::ControlSize;
use crate::paint::{self, Interaction};
use crate::theme::UiExt;
use crate::typography::styles as ty;
use egui::{Rect, Response, Sense, Ui, Vec2, Widget};

/// One tab definition.
#[derive(Clone, Debug)]
pub struct TabItem {
    pub label: String,
    pub icon: Option<Icon>,
    pub closable: bool,
    pub disabled: bool,
}

impl TabItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), icon: None, closable: false, disabled: false }
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn closable(mut self) -> Self {
        self.closable = true;
        self
    }
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

impl<S: Into<String>> From<S> for TabItem {
    fn from(s: S) -> Self {
        TabItem::new(s)
    }
}

/// Result of [`Tabs::show`].
pub struct TabsOutput {
    pub response: Response,
    /// Index of the tab whose close button was clicked.
    pub closed: Option<usize>,
}

/// Tab strip bound to a selected index. Render the content yourself with `match selected {..}`.
///
/// ```ignore
/// Tabs::new(&mut state.tab, ["Overview", "Materials", "History"]).show(ui);
/// match state.tab { 0 => {}, 1 => {}, _ => {} }
/// ```
pub struct Tabs<'a> {
    selected: &'a mut usize,
    items: Vec<TabItem>,
    contained: bool,
    size: Option<ControlSize>,
    fill: bool,
}

impl<'a> Tabs<'a> {
    pub fn new<I: Into<TabItem>>(selected: &'a mut usize, items: impl IntoIterator<Item = I>) -> Self {
        Self { selected, items: items.into_iter().map(Into::into).collect(), contained: false, size: None, fill: false }
    }
    /// Contained (filled) style instead of line style.
    pub fn contained(mut self) -> Self {
        self.contained = true;
        self
    }
    pub fn size(mut self, s: ControlSize) -> Self {
        self.size = Some(s);
        self
    }
    /// Tabs share the full width equally.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }

    pub fn show(self, ui: &mut Ui) -> TabsOutput {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = ui.layer();
        let h = self.size.unwrap_or(theme.control_size()).px().max(32.0);
        let avail = crate::paint::avail_width(ui);
        let n = self.items.len().max(1);
        let (bar, response) = ui.allocate_exact_size(Vec2::new(avail, h), Sense::hover());
        let mut closed = None;
        if ui.is_rect_visible(bar) {
            if !self.contained {
                paint::bottom_border(ui.painter(), bar, 1.0, l.border_subtle);
            } else {
                paint::fill(ui.painter(), bar, l.layer_accent);
            }
        }
        let mut x = bar.left();
        for (i, item) in self.items.iter().enumerate() {
            let selected = *self.selected == i;
            let galley = paint::layout(ui, &item.label, if selected { ty::HEADING_COMPACT_01 } else { ty::BODY_COMPACT_01 });
            let mut w = 32.0 + galley.size().x + if item.icon.is_some() { 24.0 } else { 0.0 } + if item.closable { 24.0 } else { 0.0 };
            if self.fill {
                w = avail / n as f32;
            }
            w = w.max(if self.contained { 96.0 } else { 0.0 });
            let rect = Rect::from_min_size(egui::pos2(x, bar.top()), Vec2::new(w, h));
            x += w;
            let tid = ui.id().with(("tab", i));
            let enabled = ui.is_enabled() && !item.disabled;
            let resp = ui.interact(rect, tid, if enabled { Sense::click() } else { Sense::hover() });
            let it = Interaction::of(&resp);
            let close_rect = Rect::from_center_size(egui::pos2(rect.right() - 20.0, rect.center().y), Vec2::splat(16.0));
            let over_close = item.closable && it.hovered && ui.input(|inp| inp.pointer.hover_pos()).is_some_and(|p| close_rect.expand(4.0).contains(p));
            if resp.clicked() && !over_close {
                *self.selected = i;
            }
            if ui.is_rect_visible(rect) {
                let p = ui.painter();
                let fg = if !enabled {
                    t.text_disabled
                } else if selected {
                    t.text_primary
                } else {
                    t.text_secondary
                };
                if self.contained {
                    let bg = if selected { l.surface } else if it.hovered { l.layer_accent_hover } else { l.layer_accent };
                    paint::fill(p, rect, bg);
                    if selected {
                        p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(rect.width(), 2.0)), 0.0, t.border_interactive);
                    }
                } else {
                    if it.hovered && enabled {
                        paint::fill(p, rect, l.layer_hover);
                    }
                    if selected {
                        paint::bottom_border(p, rect, 2.0, t.border_interactive);
                    } else if it.hovered && enabled {
                        paint::bottom_border(p, rect, 2.0, l.border_strong);
                    }
                }
                let mut tx = rect.left() + 16.0;
                if let Some(icon) = item.icon {
                    icon.paint(ui, Rect::from_center_size(egui::pos2(tx + 8.0, rect.center().y), Vec2::splat(16.0)), fg);
                    tx += 24.0;
                }
                paint::text_left_center(ui.painter(), tx, rect.center().y, galley, fg);
                if item.closable {
                    if over_close {
                        paint::fill(ui.painter(), close_rect.expand(2.0), l.layer_hover);
                    }
                    if selected || it.hovered {
                        Icon::Close.paint(ui, close_rect, fg);
                    }
                    if resp.clicked() && over_close {
                        closed = Some(i);
                    }
                }
                if it.focused {
                    paint::focus_outline(ui.painter(), rect, t);
                }
            }
        }
        TabsOutput { response, closed }
    }
}

impl Widget for Tabs<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui).response
    }
}

/// Segmented control (Carbon "content switcher").
///
/// ```ignore
/// ui.add(ContentSwitcher::new(&mut state.view, ["Top", "Front", "Right"]));
/// ```
pub struct ContentSwitcher<'a> {
    selected: &'a mut usize,
    labels: Vec<String>,
    size: Option<ControlSize>,
    width: Option<f32>,
}

impl<'a> ContentSwitcher<'a> {
    pub fn new<S: Into<String>>(selected: &'a mut usize, labels: impl IntoIterator<Item = S>) -> Self {
        Self { selected, labels: labels.into_iter().map(Into::into).collect(), size: None, width: None }
    }
    pub fn size(mut self, s: ControlSize) -> Self {
        self.size = Some(s);
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }
}

impl Widget for ContentSwitcher<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let h = self.size.unwrap_or(theme.control_size()).px();
        let n = self.labels.len().max(1);
        let item_w = match self.width {
            Some(w) => w / n as f32,
            None => {
                let mut m: f32 = 72.0;
                for l in &self.labels {
                    m = m.max(paint::text_width(ui, l, ty::BODY_COMPACT_01) + 32.0);
                }
                m
            }
        };
        let (rect, mut response) = ui.allocate_exact_size(Vec2::new(item_w * n as f32, h), Sense::hover());
        let mut changed = false;
        if ui.is_rect_visible(rect) {
            paint::fill(ui.painter(), rect, t.content_switcher_background);
        }
        for (i, label) in self.labels.iter().enumerate() {
            let r = Rect::from_min_size(egui::pos2(rect.left() + item_w * i as f32, rect.top()), Vec2::new(item_w, h));
            let resp = ui.interact(r, ui.id().with(("cs", i)), Sense::click());
            if resp.clicked() && *self.selected != i {
                *self.selected = i;
                changed = true;
            }
            let selected = *self.selected == i;
            let it = Interaction::of(&resp);
            let bg = if selected { t.content_switcher_selected } else if it.hovered { t.content_switcher_background_hover } else { t.content_switcher_background };
            paint::fill(ui.painter(), r, bg);
            let g = paint::layout(ui, label, if selected { ty::HEADING_COMPACT_01 } else { ty::BODY_COMPACT_01 });
            paint::text_center(ui.painter(), r.center(), g, if selected { t.text_primary } else { t.text_secondary });
            if it.focused {
                paint::focus_outline(ui.painter(), r, t);
            }
        }
        paint::outline(ui.painter(), rect, 1.0, t.border_strong_01);
        if changed {
            response.mark_changed();
        }
        response
    }
}
