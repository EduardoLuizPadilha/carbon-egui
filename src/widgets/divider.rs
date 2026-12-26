//! Dividers.
use crate::theme::UiExt;
use egui::{Rect, Response, Sense, Ui, Vec2, Widget};

/// 1px divider using the subtle border token of the current layer.
pub struct Divider {
    vertical: bool,
    strong: bool,
    length: Option<f32>,
}

impl Divider {
    pub fn horizontal() -> Self {
        Self { vertical: false, strong: false, length: None }
    }
    pub fn vertical() -> Self {
        Self { vertical: true, strong: false, length: None }
    }
    /// Use the stronger border color.
    pub fn strong(mut self) -> Self {
        self.strong = true;
        self
    }
    /// Fixed length (default: fills the available width / height).
    pub fn length(mut self, len: f32) -> Self {
        self.length = Some(len);
        self
    }
}

impl Widget for Divider {
    fn ui(self, ui: &mut Ui) -> Response {
        let l = ui.layer();
        let color = if self.strong { l.border_strong } else { l.border_subtle };
        let size = if self.vertical { Vec2::new(1.0, self.length.unwrap_or(ui.available_height())) } else { Vec2::new(self.length.unwrap_or(crate::paint::avail_width(ui)), 1.0) };
        let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter().rect_filled(Rect::from_min_size(rect.min, size), 0.0, color);
        resp
    }
}
