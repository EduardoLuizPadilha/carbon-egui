//! Command palette (Ctrl/Cmd+K): fuzzy-searchable list of actions.
use crate::icons::Icon;
use crate::paint::{self, Interaction};
use crate::theme::ContextExt;
use crate::typography::styles as ty;
use crate::widgets::Kbd;
use egui::{Align2, Area, Color32, Context, Frame, Id, Key, Margin, Modifiers, Order, Rect, ScrollArea, Sense, TextEdit, Vec2};

/// An entry of the palette.
#[derive(Clone, Debug)]
pub struct Command {
    pub id: String,
    pub title: String,
    pub category: Option<String>,
    pub shortcut: Option<String>,
    pub icon: Option<Icon>,
}

impl Command {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self { id: id.into(), title: title.into(), category: None, shortcut: None, icon: None }
    }
    pub fn category(mut self, c: impl Into<String>) -> Self {
        self.category = Some(c.into());
        self
    }
    pub fn shortcut(mut self, s: impl Into<String>) -> Self {
        self.shortcut = Some(s.into());
        self
    }
    pub fn icon(mut self, i: Icon) -> Self {
        self.icon = Some(i);
        self
    }
}

/// Subsequence fuzzy score (higher is better); `None` when `query` does not match.
pub fn fuzzy_score(query: &str, text: &str) -> Option<i32> {
    if query.is_empty() {
        return Some(0);
    }
    let q: Vec<char> = query.to_lowercase().chars().collect();
    let tl: Vec<char> = text.to_lowercase().chars().collect();
    let mut qi = 0;
    let mut score = 0i32;
    let mut last: Option<usize> = None;
    for (i, ch) in tl.iter().enumerate() {
        if qi < q.len() && *ch == q[qi] {
            score += 10;
            if let Some(l) = last {
                if l + 1 == i {
                    score += 15;
                }
            }
            if i == 0 || tl[i - 1] == ' ' || tl[i - 1] == '_' || tl[i - 1] == '-' {
                score += 12;
            }
            last = Some(i);
            qi += 1;
        }
    }
    if qi == q.len() {
        Some(score - tl.len() as i32 / 4)
    } else {
        None
    }
}

/// Palette state; keep one in your app.
///
/// ```ignore
/// palette.handle_shortcut(ctx);
/// if let Some(id) = palette.show(ctx, &commands) { run(id); }
/// ```
#[derive(Default)]
pub struct CommandPalette {
    open: bool,
    query: String,
    selected: usize,
    just_opened: bool,
}

impl CommandPalette {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn open(&mut self) {
        self.open = true;
        self.query.clear();
        self.selected = 0;
        self.just_opened = true;
    }
    pub fn close(&mut self) {
        self.open = false;
    }
    pub fn toggle(&mut self) {
        if self.open {
            self.close()
        } else {
            self.open()
        }
    }
    /// Toggles on Ctrl/Cmd+K and Ctrl/Cmd+Shift+P.
    pub fn handle_shortcut(&mut self, ctx: &Context) {
        let hit = ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K) || i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::P));
        if hit {
            self.toggle();
        }
    }

    /// Draws the palette; returns the chosen command id when the user confirms one.
    pub fn show(&mut self, ctx: &Context, commands: &[Command]) -> Option<String> {
        if !self.open {
            return None;
        }
        let theme = ctx.carbon();
        let t = theme.t.clone();
        let l = *theme.layer(0);
        let mut matches: Vec<(i32, &Command)> = commands
            .iter()
            .filter_map(|c| {
                let hay = match &c.category {
                    Some(cat) => format!("{cat} {}", c.title),
                    None => c.title.clone(),
                };
                fuzzy_score(&self.query, &hay).map(|s| (s, c))
            })
            .collect();
        if !self.query.is_empty() {
            matches.sort_by(|a, b| b.0.cmp(&a.0));
        }
        self.selected = self.selected.min(matches.len().saturating_sub(1));
        let (down, up, enter, esc) = ctx.input_mut(|i| (i.consume_key(Modifiers::NONE, Key::ArrowDown), i.consume_key(Modifiers::NONE, Key::ArrowUp), i.consume_key(Modifiers::NONE, Key::Enter), i.consume_key(Modifiers::NONE, Key::Escape)));
        if down && self.selected + 1 < matches.len() {
            self.selected += 1;
        }
        if up && self.selected > 0 {
            self.selected -= 1;
        }
        let mut chosen: Option<String> = None;
        if enter {
            chosen = matches.get(self.selected).map(|(_, c)| c.id.clone());
        }
        // backdrop
        let screen = ctx.content_rect();
        let mut close = esc;
        Area::new(Id::new("carbon_palette_backdrop")).order(Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(r, 0.0, crate::paint::with_alpha(t.overlay, 0.6));
            if resp.clicked() {
                close = true;
            }
        });
        let width = 560.0f32.min(screen.width() - 32.0);
        Area::new(Id::new("carbon_palette")).order(Order::Tooltip).anchor(Align2::CENTER_TOP, Vec2::new(0.0, screen.height() * 0.15)).show(ctx, |ui| {
            Frame::new().fill(t.layer_01).stroke(egui::Stroke::new(1.0, t.border_subtle_01)).inner_margin(Margin::ZERO).shadow(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: crate::paint::with_alpha(t.shadow, 0.8) }).show(ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let (r, _) = ui.allocate_exact_size(Vec2::new(width, 48.0), Sense::hover());
                paint::fill(ui.painter(), r, t.field_01);
                Icon::Search.paint(ui, Rect::from_center_size(egui::pos2(r.left() + 24.0, r.center().y), Vec2::splat(16.0)), t.icon_secondary);
                let inner = Rect::from_min_max(egui::pos2(r.left() + 48.0, r.top()), egui::pos2(r.right() - 16.0, r.bottom()));
                let te = ui
                    .scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                        ui.add(TextEdit::singleline(&mut self.query).id(Id::new("carbon_palette_input")).frame(Frame::NONE).margin(Margin::ZERO).hint_text(egui::RichText::new("Type a command…").font(ty::BODY_02.font_id()).color(t.text_placeholder)).font(ty::BODY_02.font_id()).text_color(t.text_primary).min_size(inner.size()).desired_width(inner.width()).vertical_align(egui::Align::Center))
                    })
                    .inner;
                if self.just_opened {
                    te.request_focus();
                    self.just_opened = false;
                }
                if te.changed() {
                    self.selected = 0;
                }
                paint::bottom_border(ui.painter(), r, 1.0, t.border_strong_01);
                ScrollArea::vertical().max_height(32.0 * 9.0).auto_shrink([false, true]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    if matches.is_empty() {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(width, 48.0), Sense::hover());
                        let g = paint::layout(ui, "No matching commands", ty::BODY_COMPACT_01);
                        paint::text_left_center(ui.painter(), r.left() + 16.0, r.center().y, g, t.text_helper);
                    }
                    for (i, (_, c)) in matches.iter().enumerate() {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::hover());
                        let resp = ui.interact(r, Id::new(("palette_row", i)), Sense::click());
                        let it = Interaction::of(&resp);
                        let sel = i == self.selected;
                        if sel || it.hovered {
                            paint::fill(ui.painter(), r, if sel { l.layer_selected.gamma_multiply(1.0) } else { l.layer_hover });
                        }
                        if sel {
                            paint::left_border(ui.painter(), r, 2.0, t.border_interactive);
                            ui.scroll_to_rect(r, None);
                        }
                        let mut x = r.left() + 16.0;
                        if let Some(ic) = c.icon {
                            ic.paint(ui, paint::rect_at_left(r, x, Vec2::splat(16.0)), t.icon_secondary);
                            x += 24.0;
                        }
                        if let Some(cat) = &c.category {
                            let g = paint::layout(ui, &format!("{cat}:"), ty::BODY_COMPACT_01);
                            let w = g.size().x;
                            paint::text_left_center(ui.painter(), x, r.center().y, g, t.text_helper);
                            x += w + 6.0;
                        }
                        let g = paint::layout(ui, &c.title, ty::BODY_COMPACT_01);
                        paint::text_left_center(ui.painter(), x, r.center().y, g, t.text_primary);
                        if let Some(s) = &c.shortcut {
                            let kr = Rect::from_min_size(egui::pos2(r.right() - 16.0 - 80.0, r.top() + 6.0), Vec2::new(80.0, 20.0));
                            ui.scope_builder(egui::UiBuilder::new().max_rect(kr).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
                                ui.add(Kbd::new(s.clone()));
                            });
                        }
                        if resp.clicked() {
                            chosen = Some(c.id.clone());
                        }
                    }
                });
            });
        });
        let _ = Color32::WHITE;
        if chosen.is_some() || close {
            self.close();
        }
        chosen
    }
}
