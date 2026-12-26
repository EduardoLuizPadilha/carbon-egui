//! Modal dialogs.
use super::button::{Button, ButtonKind, IconButton};
use crate::icons::Icon;
use crate::layout::ControlSize;
use crate::paint;
use crate::theme::{ContextExt, UiExt};
use crate::typography::styles as ty;
use egui::{Context, Frame, Id, Margin, ScrollArea, Stroke, Ui, Vec2};

/// Modal widths: Xs 320, Sm 480, Md 600, Lg 768.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ModalSize {
    Xs,
    #[default]
    Sm,
    Md,
    Lg,
}

impl ModalSize {
    pub fn width(self) -> f32 {
        match self {
            Self::Xs => 320.0,
            Self::Sm => 480.0,
            Self::Md => 600.0,
            Self::Lg => 768.0,
        }
    }
}

/// What the user did with the modal this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModalOutput {
    pub primary: bool,
    pub secondary: bool,
    /// Closed via X, Esc or backdrop click.
    pub dismissed: bool,
}

impl ModalOutput {
    /// `true` if the modal should be closed (any button or dismissal).
    pub fn should_close(&self) -> bool {
        self.primary || self.secondary || self.dismissed
    }
}

/// Carbon modal with header, scrollable body and footer buttons.
///
/// ```ignore
/// if state.show_delete {
///     let out = Modal::new("delete").title("Delete part?").danger().primary("Delete").secondary("Cancel")
///         .show(ctx, |ui| { text::body(ui, "This cannot be undone."); });
///     if out.primary { /* delete */ }
///     if out.should_close() { state.show_delete = false; }
/// }
/// ```
pub struct Modal {
    id: Id,
    title: String,
    label: Option<String>,
    size: ModalSize,
    primary: Option<String>,
    secondary: Option<String>,
    danger: bool,
    primary_enabled: bool,
    closable: bool,
}

impl Modal {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self { id: Id::NULL.with(id), title: String::new(), label: None, size: ModalSize::Sm, primary: None, secondary: None, danger: false, primary_enabled: true, closable: true }
    }
    pub fn title(mut self, t: impl Into<String>) -> Self {
        self.title = t.into();
        self
    }
    /// Small label above the title.
    pub fn label(mut self, l: impl Into<String>) -> Self {
        self.label = Some(l.into());
        self
    }
    pub fn size(mut self, s: ModalSize) -> Self {
        self.size = s;
        self
    }
    pub fn primary(mut self, text: impl Into<String>) -> Self {
        self.primary = Some(text.into());
        self
    }
    pub fn secondary(mut self, text: impl Into<String>) -> Self {
        self.secondary = Some(text.into());
        self
    }
    /// Primary button becomes the red danger button.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
    pub fn primary_enabled(mut self, e: bool) -> Self {
        self.primary_enabled = e;
        self
    }
    pub fn closable(mut self, c: bool) -> Self {
        self.closable = c;
        self
    }

    pub fn show(self, ctx: &Context, add_body: impl FnOnce(&mut Ui)) -> ModalOutput {
        let theme = ctx.carbon();
        let t = theme.t.clone();
        let width = self.size.width().min(ctx.content_rect().width() - 32.0);
        let frame = Frame::new()
            .fill(t.layer_01)
            .stroke(Stroke::NONE)
            .inner_margin(Margin::ZERO)
            .shadow(egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: paint::with_alpha(t.shadow, 0.7) });
        let mut out = ModalOutput::default();
        let max_body = (ctx.content_rect().height() * 0.6).max(120.0);
        let resp = egui::Modal::new(self.id).backdrop_color(t.overlay).frame(frame).show(ctx, |ui| {
            ui.set_width(width);
            let th = ui.carbon();
            ui.with_level(1, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                // header
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        if let Some(l) = &self.label {
                            ui.label(ty::LABEL_01.rich(l, th.t.text_secondary));
                            ui.add_space(4.0);
                        }
                        ui.label(ty::HEADING_03.rich(&self.title, th.t.text_primary));
                    });
                });
                if self.closable {
                    let r = egui::Rect::from_min_size(egui::pos2(ui.min_rect().right() - 48.0, ui.min_rect().top()), Vec2::splat(48.0));
                    if ui.put(r, IconButton::new(Icon::Close).size(ControlSize::Lg).tooltip("Close")).clicked() {
                        out.dismissed = true;
                    }
                }
                ui.add_space(16.0);
                // body
                ScrollArea::vertical().max_height(max_body).auto_shrink([false, true]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    egui::Frame::new().inner_margin(Margin::symmetric(16, 0)).show(ui, |ui| {
                        ui.set_width(width - 32.0);
                        add_body(ui);
                    });
                });
                ui.add_space(24.0);
                // footer
                if self.primary.is_some() || self.secondary.is_some() {
                    let n = self.primary.is_some() as usize + self.secondary.is_some() as usize;
                    let w = width / n as f32;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        if let Some(s) = &self.secondary {
                            if ui.add(Button::secondary(s.clone()).size(ControlSize::Lg).min_width(w)).clicked() {
                                out.secondary = true;
                            }
                        }
                        if let Some(p) = &self.primary {
                            let kind = if self.danger { ButtonKind::Danger } else { ButtonKind::Primary };
                            if ui.add(Button::new(p.clone()).kind(kind).size(ControlSize::Lg).min_width(w).enabled(self.primary_enabled)).clicked() {
                                out.primary = true;
                            }
                        }
                    });
                }
            });
        });
        if resp.should_close() && self.closable {
            out.dismissed = true;
        }
        out
    }
}
