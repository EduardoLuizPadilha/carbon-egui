//! Tree view for hierarchies (scene outliner, file explorer, layer lists).
use crate::icons::Icon;
use crate::paint::{self, Interaction};
use crate::theme::UiExt;
use crate::typography::styles as ty;
use egui::{Align, Color32, Id, Key, Layout, Rect, Sense, Ui, UiBuilder, Vec2};
use std::collections::HashSet;

/// Stable numeric key for a node id (use the same value you pass to [`Node::new`]).
pub fn key(id: impl std::hash::Hash + std::fmt::Debug) -> u64 {
    Id::NULL.with(id).value()
}

/// Persistent tree state (selection + expansion). Keep it in your app state.
#[derive(Clone, Debug, Default)]
pub struct TreeState {
    pub selected: HashSet<u64>,
    pub expanded: HashSet<u64>,
    anchor: Option<u64>,
    had_focus: bool,
    visible_prev: Vec<u64>,
}

impl TreeState {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_selected(&self, id: impl std::hash::Hash + std::fmt::Debug) -> bool {
        self.selected.contains(&key(id))
    }
    pub fn select(&mut self, id: impl std::hash::Hash + std::fmt::Debug) {
        self.selected.clear();
        self.selected.insert(key(id));
    }
    pub fn expand(&mut self, id: impl std::hash::Hash + std::fmt::Debug) {
        self.expanded.insert(key(id));
    }
    pub fn collapse(&mut self, id: impl std::hash::Hash + std::fmt::Debug) {
        self.expanded.remove(&key(id));
    }
    pub fn expand_all(&mut self, ids: impl IntoIterator<Item = u64>) {
        self.expanded.extend(ids);
    }
}

/// Events from a [`TreeView`].
#[derive(Clone, Debug, Default)]
pub struct TreeOutput {
    /// Row clicked (key).
    pub clicked: Option<u64>,
    pub double_clicked: Option<u64>,
    /// Row right-clicked (key).
    pub context: Option<u64>,
    pub selection_changed: bool,
    /// Enter / F2 pressed on a selected row.
    pub activated: Option<u64>,
}

/// Description of one tree row.
pub struct Node<'a> {
    id: u64,
    label: &'a str,
    icon: Option<Icon>,
    icon_color: Option<Color32>,
    dim: bool,
    actions: Option<Box<dyn FnOnce(&mut Ui) + 'a>>,
}

impl<'a> Node<'a> {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug, label: &'a str) -> Self {
        Self { id: key(id), label, icon: None, icon_color: None, dim: false, actions: None }
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn icon_color(mut self, c: Color32) -> Self {
        self.icon_color = Some(c);
        self
    }
    /// Dimmed label (hidden / disabled item).
    pub fn dim(mut self, d: bool) -> Self {
        self.dim = d;
        self
    }
    /// Widgets drawn right-aligned inside the row (visibility eye, lock, ...).
    pub fn actions(mut self, f: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.actions = Some(Box::new(f));
        self
    }
}

/// Tree view widget.
///
/// ```ignore
/// let out = TreeView::new("scene").show(ui, &mut state.tree, |t| {
///     t.branch(Node::new("root", "Assembly").icon(Icon::Folder), |t| {
///         t.leaf(Node::new("p1", "Bracket").icon(Icon::Cube));
///         t.leaf(Node::new("p2", "Bolt M8").icon(Icon::Cube).dim(true));
///     });
/// });
/// ```
pub struct TreeView {
    id: Id,
    row_height: Option<f32>,
    indent: f32,
    multi: bool,
}

impl TreeView {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self { id: Id::NULL.with(id), row_height: None, indent: 16.0, multi: true }
    }
    pub fn row_height(mut self, h: f32) -> Self {
        self.row_height = Some(h);
        self
    }
    pub fn indent(mut self, i: f32) -> Self {
        self.indent = i;
        self
    }
    /// Allow ctrl/shift multi-selection (default true).
    pub fn multi(mut self, m: bool) -> Self {
        self.multi = m;
        self
    }

    pub fn show(self, ui: &mut Ui, state: &mut TreeState, add_nodes: impl FnOnce(&mut TreeCtx)) -> TreeOutput {
        let theme = ui.carbon();
        let row_h = self.row_height.unwrap_or(theme.control_size().px().min(32.0));
        let mut out = TreeOutput::default();
        let id = ui.id().with(self.id);
        // keyboard navigation (based on last frame's visible rows)
        if state.had_focus {
            let (up, down, left, right, enter) = ui.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown), i.key_pressed(Key::ArrowLeft), i.key_pressed(Key::ArrowRight), i.key_pressed(Key::Enter) || i.key_pressed(Key::F2)));
            let cur = state.anchor.or_else(|| state.selected.iter().next().copied());
            if let Some(cur) = cur {
                let pos = state.visible_prev.iter().position(|k| *k == cur);
                if let Some(p) = pos {
                    let target = if up && p > 0 { Some(state.visible_prev[p - 1]) } else if down && p + 1 < state.visible_prev.len() { Some(state.visible_prev[p + 1]) } else { None };
                    if let Some(k) = target {
                        state.selected.clear();
                        state.selected.insert(k);
                        state.anchor = Some(k);
                        out.selection_changed = true;
                        out.clicked = Some(k);
                    }
                }
                if left {
                    state.expanded.remove(&cur);
                }
                if right {
                    state.expanded.insert(cur);
                }
                if enter {
                    out.activated = Some(cur);
                }
            }
        }
        let mods = ui.input(|i| (i.modifiers.command || i.modifiers.ctrl, i.modifiers.shift));
        let mut visible = Vec::new();
        let mut any_focus = false;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let mut ctx = TreeCtx { ui, state, out: &mut out, depth: 0, id, row_h, indent: self.indent, multi: self.multi, mods, visible: &mut visible, any_focus: &mut any_focus };
            add_nodes(&mut ctx);
        });
        state.visible_prev = visible;
        state.had_focus = any_focus;
        out
    }
}

/// Handle passed to the [`TreeView::show`] closure.
pub struct TreeCtx<'a> {
    ui: &'a mut Ui,
    state: &'a mut TreeState,
    out: &'a mut TreeOutput,
    depth: usize,
    id: Id,
    row_h: f32,
    indent: f32,
    multi: bool,
    mods: (bool, bool),
    visible: &'a mut Vec<u64>,
    any_focus: &'a mut bool,
}

impl TreeCtx<'_> {
    /// Adds a leaf row. Returns its response.
    pub fn leaf(&mut self, node: Node) -> egui::Response {
        self.row(node, false)
    }

    /// Adds a branch row; `children` is only run while the branch is expanded.
    pub fn branch(&mut self, node: Node, children: impl FnOnce(&mut TreeCtx)) -> egui::Response {
        let k = node.id;
        let resp = self.row(node, true);
        if self.state.expanded.contains(&k) {
            let mut inner = TreeCtx {
                ui: &mut *self.ui,
                state: &mut *self.state,
                out: &mut *self.out,
                depth: self.depth + 1,
                id: self.id,
                row_h: self.row_h,
                indent: self.indent,
                multi: self.multi,
                mods: self.mods,
                visible: &mut *self.visible,
                any_focus: &mut *self.any_focus,
            };
            children(&mut inner);
        }
        resp
    }

    fn row(&mut self, node: Node, is_branch: bool) -> egui::Response {
        let theme = self.ui.carbon();
        let t = &theme.t;
        let l = self.ui.layer();
        let k = node.id;
        self.visible.push(k);
        let w = crate::paint::avail_width(self.ui);
        let (rect, _) = self.ui.allocate_exact_size(Vec2::new(w, self.row_h), Sense::hover());
        let resp = self.ui.interact(rect, self.id.with(("row", k)), Sense::click());
        if resp.has_focus() {
            *self.any_focus = true;
        }
        let it = Interaction::of(&resp);
        let selected = self.state.selected.contains(&k);
        let expanded = self.state.expanded.contains(&k);
        if self.ui.is_rect_visible(rect) {
            let bg = if selected { if it.hovered { l.layer_selected_hover } else { l.layer_selected } } else if it.hovered { l.layer_hover } else { Color32::TRANSPARENT };
            paint::fill(self.ui.painter(), rect, bg);
            if selected {
                paint::left_border(self.ui.painter(), rect, 2.0, t.border_interactive);
            }
            let mut x = rect.left() + 8.0 + self.depth as f32 * self.indent;
            if is_branch {
                let chev = Rect::from_center_size(egui::pos2(x + 8.0, rect.center().y), Vec2::splat(16.0));
                (if expanded { Icon::ChevronDown } else { Icon::ChevronRight }).paint(self.ui, chev, t.icon_secondary);
                let cr = self.ui.interact(chev.expand(2.0), self.id.with(("chev", k)), Sense::click());
                if cr.clicked() {
                    if expanded {
                        self.state.expanded.remove(&k);
                    } else {
                        self.state.expanded.insert(k);
                    }
                }
            }
            x += 20.0;
            if let Some(icon) = node.icon {
                icon.paint(self.ui, Rect::from_center_size(egui::pos2(x + 8.0, rect.center().y), Vec2::splat(16.0)), node.icon_color.unwrap_or(if node.dim { t.icon_disabled } else { t.icon_secondary }));
                x += 24.0;
            }
            let g = paint::layout_truncated(self.ui, node.label, ty::BODY_COMPACT_01, (rect.right() - x - 8.0).max(10.0));
            paint::text_left_center(self.ui.painter(), x, rect.center().y, g, if node.dim { t.text_disabled } else if selected { t.text_primary } else { t.text_secondary });
            if let Some(actions) = node.actions {
                let ar = Rect::from_min_max(egui::pos2(rect.left() + 40.0, rect.top()), egui::pos2(rect.right() - 4.0, rect.bottom()));
                self.ui.scope_builder(UiBuilder::new().max_rect(ar).layout(Layout::right_to_left(Align::Center)), |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    actions(ui);
                });
            }
            if it.focused {
                paint::focus_outline(self.ui.painter(), rect, t);
            }
        }
        if resp.clicked() {
            let (ctrl, shift) = self.mods;
            if self.multi && ctrl {
                if !self.state.selected.insert(k) {
                    self.state.selected.remove(&k);
                }
                self.state.anchor = Some(k);
            } else if self.multi && shift {
                let a = self.state.anchor.unwrap_or(k);
                let ia = self.state.visible_prev.iter().position(|x| *x == a);
                let ib = self.state.visible_prev.iter().position(|x| *x == k);
                if let (Some(ia), Some(ib)) = (ia, ib) {
                    let (lo, hi) = (ia.min(ib), ia.max(ib));
                    self.state.selected = self.state.visible_prev[lo..=hi].iter().copied().collect();
                } else {
                    self.state.selected = [k].into_iter().collect();
                }
            } else {
                self.state.selected.clear();
                self.state.selected.insert(k);
                self.state.anchor = Some(k);
            }
            self.out.selection_changed = true;
            self.out.clicked = Some(k);
        }
        if resp.double_clicked() {
            self.out.double_clicked = Some(k);
            if is_branch {
                if expanded {
                    self.state.expanded.remove(&k);
                } else {
                    self.state.expanded.insert(k);
                }
            }
        }
        if resp.secondary_clicked() {
            if !self.state.selected.contains(&k) {
                self.state.selected.clear();
                self.state.selected.insert(k);
                self.out.selection_changed = true;
            }
            self.out.context = Some(k);
        }
        resp
    }
}
