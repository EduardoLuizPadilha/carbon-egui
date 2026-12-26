//! Carbon tooltips: dark inverse popups with optional keyboard-shortcut hint.
use crate::paint::{self, R0};
use crate::theme::{ContextExt, UiExt};
use crate::typography::styles as ty;
use egui::containers::Tooltip;
use egui::{Frame, Margin, Response, Stroke, Ui};

/// Shows a Carbon-styled tooltip for `resp` while hovered. Returns `resp` for chaining.
pub fn show(resp: Response, add_contents: impl FnOnce(&mut Ui)) -> Response {
    let ctx = resp.ctx.clone();
    let inverse = ctx.carbon().t.text_inverse;
    let fr = {
        let th = ctx.carbon();
        Frame::new()
            .fill(th.t.background_inverse)
            .stroke(Stroke::NONE)
            .corner_radius(R0)
            .inner_margin(Margin::symmetric(12, 6))
            .shadow(egui::epaint::Shadow { offset: [0, 2], blur: 6, spread: 0, color: paint::with_alpha(th.t.shadow, 0.6) })
    };
    let mut tip = if resp.enabled() { Tooltip::for_enabled(&resp) } else { Tooltip::for_disabled(&resp) };
    tip.popup = tip.popup.frame(fr);
    tip.show(|ui| {
        ui.set_max_width(288.0);
        ui.visuals_mut().override_text_color = Some(inverse);
        add_contents(ui);
    });
    resp
}

/// Plain text tooltip.
pub fn text(resp: Response, text: &str) -> Response {
    show(resp, |ui| {
        let t = ui.carbon();
        ui.label(ty::BODY_COMPACT_01.rich(text, t.t.text_inverse));
    })
}

/// Tooltip with a keyboard shortcut hint rendered on the right ("Move  W").
pub fn with_shortcut(resp: Response, text: &str, shortcut: &str) -> Response {
    show(resp, |ui| {
        let t = ui.carbon();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            ui.label(ty::BODY_COMPACT_01.rich(text, t.t.text_inverse));
            ui.label(ty::CODE_01.rich(shortcut, paint::with_alpha(t.t.text_inverse, 0.7)));
        });
    })
}

/// Extension methods for tooltips on any [`Response`].
pub trait TooltipExt: Sized {
    /// Carbon tooltip with text.
    fn tooltip(self, text: &str) -> Self;
    /// Carbon tooltip with text and shortcut hint.
    fn tooltip_shortcut(self, text: &str, shortcut: &str) -> Self;
    /// Carbon tooltip with custom content.
    fn tooltip_ui(self, add_contents: impl FnOnce(&mut Ui)) -> Self;
}

impl TooltipExt for Response {
    fn tooltip(self, t: &str) -> Self {
        text(self, t)
    }
    fn tooltip_shortcut(self, t: &str, shortcut: &str) -> Self {
        with_shortcut(self, t, shortcut)
    }
    fn tooltip_ui(self, add_contents: impl FnOnce(&mut Ui)) -> Self {
        show(self, add_contents)
    }
}
