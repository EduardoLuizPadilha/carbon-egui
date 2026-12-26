//! Data table: sortable header, selection, zebra rows, virtualised body.
use super::menu;
use crate::icons::Icon;
use crate::layout::ControlSize;
use crate::paint::{self, Interaction};
use crate::theme::UiExt;
use crate::typography::styles as ty;
use egui::{Align, Id, Layout, Rect, ScrollArea, Sense, Ui, UiBuilder, Vec2};
use std::collections::BTreeSet;

/// Column width policy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColumnWidth {
    Fixed(f32),
    /// Shares the remaining width by weight.
    Flex(f32),
}

/// Table column definition.
#[derive(Clone, Debug)]
pub struct Column {
    pub title: String,
    pub width: ColumnWidth,
    pub sortable: bool,
    pub align_right: bool,
}

impl Column {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), width: ColumnWidth::Flex(1.0), sortable: false, align_right: false }
    }
    pub fn fixed(mut self, w: f32) -> Self {
        self.width = ColumnWidth::Fixed(w);
        self
    }
    pub fn flex(mut self, weight: f32) -> Self {
        self.width = ColumnWidth::Flex(weight);
        self
    }
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }
    /// Right-align header and cell content (numbers).
    pub fn right(mut self) -> Self {
        self.align_right = true;
        self
    }
}

/// Row selection mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TableSelection {
    #[default]
    None,
    Single,
    /// Checkbox column; ctrl/cmd toggles, shift selects a range.
    Multi,
}

/// Persistent table state; keep it in your app struct.
#[derive(Clone, Debug, Default)]
pub struct TableState {
    /// `(column, ascending)`.
    pub sort: Option<(usize, bool)>,
    pub selected: BTreeSet<usize>,
    anchor: Option<usize>,
}

impl TableState {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn clear_selection(&mut self) {
        self.selected.clear();
        self.anchor = None;
    }
}

/// What happened in the table this frame.
#[derive(Clone, Debug, Default)]
pub struct TableOutput {
    pub clicked: Option<usize>,
    pub double_clicked: Option<usize>,
    pub sort_changed: bool,
    pub selection_changed: bool,
}

/// Carbon data table. Rows are provided lazily through a cell callback, so very large tables stay fast.
///
/// ```ignore
/// let out = DataTable::new("parts")
///     .columns([Column::new("Name").flex(2.0).sortable(), Column::new("Mass (kg)").fixed(120.0).right().sortable()])
///     .selection(TableSelection::Multi)
///     .max_height(320.0)
///     .show(ui, &mut state.table, rows.len(), |ui, row, col| match col {
///         0 => { ui.label(&rows[row].name); }
///         _ => { ui.label(format!("{:.2}", rows[row].mass)); }
///     });
/// if out.sort_changed { /* re-sort `rows` using state.table.sort */ }
/// ```
pub struct DataTable<'a> {
    id: Id,
    columns: Vec<Column>,
    size: Option<ControlSize>,
    zebra: bool,
    selection: TableSelection,
    max_height: Option<f32>,
    show_header: bool,
    context: Option<Box<dyn FnMut(&mut Ui, usize) + 'a>>,
}

impl<'a> DataTable<'a> {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self { id: Id::NULL.with(id), columns: vec![], size: None, zebra: false, selection: TableSelection::None, max_height: None, show_header: true, context: None }
    }
    pub fn columns(mut self, cols: impl IntoIterator<Item = Column>) -> Self {
        self.columns = cols.into_iter().collect();
        self
    }
    /// Row height (default: theme density).
    pub fn size(mut self, s: ControlSize) -> Self {
        self.size = Some(s);
        self
    }
    pub fn zebra(mut self, z: bool) -> Self {
        self.zebra = z;
        self
    }
    pub fn selection(mut self, s: TableSelection) -> Self {
        self.selection = s;
        self
    }
    /// Body scrolls when taller than this.
    pub fn max_height(mut self, h: f32) -> Self {
        self.max_height = Some(h);
        self
    }
    pub fn header(mut self, show: bool) -> Self {
        self.show_header = show;
        self
    }
    /// Right-click menu for rows: `|ui, row| { ui.add(MenuItem::new("Delete")); }`.
    pub fn context_menu(mut self, f: impl FnMut(&mut Ui, usize) + 'a) -> Self {
        self.context = Some(Box::new(f));
        self
    }

    pub fn show(mut self, ui: &mut Ui, state: &mut TableState, rows: usize, mut cell: impl FnMut(&mut Ui, usize, usize)) -> TableOutput {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = ui.layer();
        let row_h = self.size.unwrap_or(theme.control_size()).px();
        let mut out = TableOutput::default();
        let id = ui.id().with(self.id);
        let multi = self.selection == TableSelection::Multi;
        let sel_w = if multi { 40.0 } else { 0.0 };
        let bar = ui.spacing().scroll.bar_width + ui.spacing().scroll.bar_inner_margin + ui.spacing().scroll.bar_outer_margin;
        let needs_scroll = self.max_height.is_some_and(|m| rows as f32 * row_h > m);
        let total_w = crate::paint::avail_width(ui) - if needs_scroll { bar } else { 0.0 };
        let fixed: f32 = self.columns.iter().map(|c| if let ColumnWidth::Fixed(w) = c.width { w } else { 0.0 }).sum();
        let flex_total: f32 = self.columns.iter().map(|c| if let ColumnWidth::Flex(w) = c.width { w } else { 0.0 }).sum();
        let remain = (total_w - sel_w - fixed).max(0.0);
        let widths: Vec<f32> = self.columns.iter().map(|c| match c.width {
            ColumnWidth::Fixed(w) => w,
            ColumnWidth::Flex(w) => if flex_total > 0.0 { remain * w / flex_total } else { 0.0 },
        }).collect();

        ui.spacing_mut().item_spacing.y = 0.0;
        // ---- header
        if self.show_header {
            let (hr, _) = ui.allocate_exact_size(Vec2::new(total_w + if needs_scroll { bar } else { 0.0 }, row_h), Sense::hover());
            paint::fill(ui.painter(), hr, l.layer_accent);
            let mut x = hr.left();
            if multi {
                let r = Rect::from_min_size(hr.min, Vec2::new(sel_w, row_h));
                let resp = ui.interact(r, id.with("sel_all"), Sense::click());
                let all = rows > 0 && state.selected.len() == rows;
                let some = !state.selected.is_empty();
                let bx = paint::rect_at_left(r, r.left() + 12.0, Vec2::splat(16.0));
                if all || some {
                    paint::fill(ui.painter(), bx, t.icon_primary);
                    if all {
                        paint::check_mark(ui.painter(), bx.shrink(1.0), t.icon_inverse, 1.6);
                    } else {
                        ui.painter().rect_filled(Rect::from_center_size(bx.center(), Vec2::new(8.0, 2.0)), 0.0, t.icon_inverse);
                    }
                } else {
                    paint::outline(ui.painter(), bx, 1.0, t.icon_primary);
                }
                if resp.clicked() {
                    if all {
                        state.selected.clear();
                    } else {
                        state.selected = (0..rows).collect();
                    }
                    out.selection_changed = true;
                }
                x += sel_w;
            }
            for (ci, col) in self.columns.iter().enumerate() {
                let r = Rect::from_min_size(egui::pos2(x, hr.top()), Vec2::new(widths[ci], row_h));
                x += widths[ci];
                let sorted = state.sort.filter(|(c, _)| *c == ci);
                let resp = ui.interact(r, id.with(("h", ci)), if col.sortable { Sense::click() } else { Sense::hover() });
                let it = Interaction::of(&resp);
                if col.sortable && it.hovered {
                    paint::fill(ui.painter(), r, l.layer_accent_hover);
                }
                let g = paint::layout_truncated(ui, &col.title, ty::HEADING_COMPACT_01, (r.width() - 32.0 - if col.sortable { 20.0 } else { 0.0 }).max(8.0));
                let gw = g.size().x;
                let icon_slot = if col.sortable { 20.0 } else { 0.0 };
                if col.align_right {
                    let tx = r.right() - 16.0 - icon_slot;
                    paint::text_right_center(ui.painter(), tx, r.center().y, g, t.text_primary);
                    if col.sortable && (sorted.is_some() || it.hovered) {
                        let ic = match sorted { Some((_, true)) => Icon::ArrowUp, Some((_, false)) => Icon::ArrowDown, None => Icon::ArrowsVertical };
                        ic.paint(ui, Rect::from_center_size(egui::pos2(tx + 4.0 + 8.0, r.center().y), Vec2::splat(16.0)), t.icon_primary);
                    }
                } else {
                    paint::text_left_center(ui.painter(), r.left() + 16.0, r.center().y, g, t.text_primary);
                    if col.sortable && (sorted.is_some() || it.hovered) {
                        let ic = match sorted { Some((_, true)) => Icon::ArrowUp, Some((_, false)) => Icon::ArrowDown, None => Icon::ArrowsVertical };
                        ic.paint(ui, Rect::from_center_size(egui::pos2(r.left() + 16.0 + gw + 12.0, r.center().y), Vec2::splat(16.0)), t.icon_primary);
                    }
                }
                if resp.clicked() && col.sortable {
                    state.sort = match state.sort {
                        Some((c, true)) if c == ci => Some((ci, false)),
                        Some((c, false)) if c == ci => None,
                        _ => Some((ci, true)),
                    };
                    out.sort_changed = true;
                }
            }
        }
        // ---- body
        let mut area = ScrollArea::vertical().id_salt(id.with("scroll")).auto_shrink([false, true]);
        if let Some(m) = self.max_height {
            area = area.max_height(m);
        }
        let mut clicked_row = None;
        let mut dbl_row = None;
        let ctrl_shift = ui.input(|i| (i.modifiers.command || i.modifiers.ctrl, i.modifiers.shift));
        area.show_rows(ui, row_h, rows, |ui, range| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for row in range {
                let (rr, _) = ui.allocate_exact_size(Vec2::new(total_w, row_h), Sense::hover());
                let resp = ui.interact(rr, id.with(("r", row)), if self.selection == TableSelection::None { Sense::hover() } else { Sense::click() });
                let it = Interaction::of(&resp);
                let selected = state.selected.contains(&row);
                let mut bg = if self.zebra && row % 2 == 1 { paint::with_alpha(l.layer_hover, 0.5) } else { egui::Color32::TRANSPARENT };
                if it.hovered {
                    bg = l.layer_hover;
                }
                if selected {
                    bg = if it.hovered { l.layer_selected_hover } else { l.layer_selected };
                }
                paint::fill(ui.painter(), rr, bg);
                paint::bottom_border(ui.painter(), rr, 1.0, l.border_subtle);
                if selected {
                    paint::left_border(ui.painter(), rr, 2.0, t.border_interactive);
                }
                let mut x = rr.left();
                if multi {
                    let r = Rect::from_min_size(rr.min, Vec2::new(sel_w, row_h));
                    let bx = paint::rect_at_left(r, r.left() + 12.0, Vec2::splat(16.0));
                    if selected {
                        paint::fill(ui.painter(), bx, t.icon_primary);
                        paint::check_mark(ui.painter(), bx.shrink(1.0), t.icon_inverse, 1.6);
                    } else {
                        paint::outline(ui.painter(), bx, 1.0, t.icon_primary);
                    }
                    let cr = ui.interact(r, id.with(("c", row)), Sense::click());
                    if cr.clicked() {
                        if !state.selected.insert(row) {
                            state.selected.remove(&row);
                        }
                        state.anchor = Some(row);
                        out.selection_changed = true;
                    }
                    x += sel_w;
                }
                for (ci, col) in self.columns.iter().enumerate() {
                    let r = Rect::from_min_size(egui::pos2(x, rr.top()), Vec2::new(widths[ci], row_h));
                    x += widths[ci];
                    let inner = r.shrink2(Vec2::new(16.0, 0.0));
                    let layout = if col.align_right { Layout::right_to_left(Align::Center) } else { Layout::left_to_right(Align::Center) };
                    ui.scope_builder(UiBuilder::new().max_rect(inner).layout(layout), |ui| {
                        ui.set_clip_rect(r.intersect(ui.clip_rect()));
                        ui.spacing_mut().item_spacing.x = 8.0;
                        cell(ui, row, ci);
                    });
                }
                if resp.clicked() {
                    clicked_row = Some(row);
                    match self.selection {
                        TableSelection::Single => {
                            state.selected.clear();
                            state.selected.insert(row);
                            out.selection_changed = true;
                        }
                        TableSelection::Multi => {
                            if ctrl_shift.0 {
                                if !state.selected.insert(row) {
                                    state.selected.remove(&row);
                                }
                            } else if ctrl_shift.1 {
                                let a = state.anchor.unwrap_or(row);
                                let (lo, hi) = (a.min(row), a.max(row));
                                state.selected = (lo..=hi).collect();
                            } else {
                                state.selected.clear();
                                state.selected.insert(row);
                            }
                            if !ctrl_shift.1 {
                                state.anchor = Some(row);
                            }
                            out.selection_changed = true;
                        }
                        TableSelection::None => {}
                    }
                }
                if resp.double_clicked() {
                    dbl_row = Some(row);
                }
                if resp.secondary_clicked() && self.selection != TableSelection::None && !state.selected.contains(&row) {
                    state.selected.clear();
                    state.selected.insert(row);
                    out.selection_changed = true;
                }
                if let Some(cb) = self.context.as_mut() {
                    menu::context(&resp, |ui| cb(ui, row));
                }
            }
        });
        out.clicked = clicked_row;
        out.double_clicked = dbl_row;
        out
    }
}
