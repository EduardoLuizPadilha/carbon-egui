//! Breadcrumb and pagination.
use super::button::IconButton;
use super::dropdown::Dropdown;
use crate::icons::Icon;
use crate::theme::UiExt;
use crate::typography::styles as ty;
use egui::{Ui, Widget};

/// Breadcrumb trail; `show` returns the index of the clicked ancestor.
///
/// ```ignore
/// if let Some(i) = Breadcrumb::new(["Projects", "Bracket", "Part 3"]).show(ui) { state.navigate_to(i); }
/// ```
pub struct Breadcrumb {
    items: Vec<String>,
}

impl Breadcrumb {
    pub fn new<S: Into<String>>(items: impl IntoIterator<Item = S>) -> Self {
        Self { items: items.into_iter().map(Into::into).collect() }
    }
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        let theme = ui.carbon();
        let t = &theme.t;
        let mut clicked = None;
        let n = self.items.len();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for (i, item) in self.items.iter().enumerate() {
                if i + 1 == n {
                    ui.label(ty::BODY_COMPACT_01.rich(item, t.text_primary));
                } else {
                    if ui.add(super::link::Link::new(item.clone())).clicked() {
                        clicked = Some(i);
                    }
                    ui.label(ty::BODY_COMPACT_01.rich("/", t.text_secondary));
                }
            }
        });
        clicked
    }
}

/// Pagination bar bound to `page` (0-based) and `page_size`.
///
/// ```ignore
/// ui.add(Pagination::new(&mut state.page, &mut state.page_size, total_items));
/// ```
pub struct Pagination<'a> {
    page: &'a mut usize,
    page_size: &'a mut usize,
    total: usize,
    sizes: Vec<usize>,
}

impl<'a> Pagination<'a> {
    pub fn new(page: &'a mut usize, page_size: &'a mut usize, total: usize) -> Self {
        Self { page, page_size, total, sizes: vec![10, 20, 30, 40, 50] }
    }
    pub fn page_sizes(mut self, sizes: Vec<usize>) -> Self {
        self.sizes = sizes;
        self
    }
}

impl Widget for Pagination<'_> {
    fn ui(self, ui: &mut Ui) -> egui::Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let ps = (*self.page_size).max(1);
        let pages = self.total.div_ceil(ps).max(1);
        *self.page = (*self.page).min(pages - 1);
        let first = if self.total == 0 { 0 } else { *self.page * ps + 1 };
        let last = ((*self.page + 1) * ps).min(self.total);
        let mut changed = false;
        let mut resp = ui
            .horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(ty::BODY_COMPACT_01.rich("Items per page:", t.text_secondary));
                let mut idx = self.sizes.iter().position(|s| *s == ps).unwrap_or(0);
                let before = idx;
                ui.add(Dropdown::from_labels("pagination_size", &mut idx, self.sizes.iter().map(|s| s.to_string())).width(72.0));
                if idx != before {
                    *self.page_size = self.sizes[idx];
                    *self.page = 0;
                    changed = true;
                }
                ui.label(ty::BODY_COMPACT_01.rich(format!("{first}–{last} of {} items", self.total), t.text_secondary));
                ui.add_space(16.0);
                let mut p = *self.page;
                ui.add(Dropdown::from_labels("pagination_page", &mut p, (1..=pages).map(|i| i.to_string())).width(72.0));
                ui.label(ty::BODY_COMPACT_01.rich(format!("of {pages} pages"), t.text_secondary));
                if p != *self.page {
                    *self.page = p;
                    changed = true;
                }
                if ui.add(IconButton::new(Icon::CaretLeft).enabled(*self.page > 0).tooltip("Previous page")).clicked() {
                    *self.page -= 1;
                    changed = true;
                }
                if ui.add(IconButton::new(Icon::CaretRight).enabled(*self.page + 1 < pages).tooltip("Next page")).clicked() {
                    *self.page += 1;
                    changed = true;
                }
            })
            .response;
        if changed {
            resp.mark_changed();
        }
        resp
    }
}
