//! Inspector building blocks: property rows, vector fields, color field, toolbar and tool groups.
use super::button::IconButton;
use super::number::ScrubField;
use crate::icons::Icon;
use crate::layout::ControlSize;
use crate::paint::{self, Interaction};
use crate::palette;
use crate::theme::UiExt;
use crate::typography::styles as ty;
use egui::emath::Numeric;
use egui::{Align, Color32, Id, Layout, Rect, Response, Sense, Ui, UiBuilder, Vec2};

/// Two-column inspector grid: label on the left, control on the right. Label width is shared by all rows.
///
/// ```ignore
/// PropertyGrid::new("transform").show(ui, |g| {
///     g.row("Name", |ui| { ui.add(TextInput::new(&mut s.name).fill_width()); });
///     g.row("Position", |ui| { ui.add(Vec3Field::new(&mut s.pos)); });
///     g.separator();
/// });
/// ```
pub struct PropertyGrid {
    id: Id,
    label_width: f32,
    row_height: Option<f32>,
}

impl PropertyGrid {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self { id: Id::NULL.with(id), label_width: 120.0, row_height: None }
    }
    /// Width of the label column (default 120).
    pub fn label_width(mut self, w: f32) -> Self {
        self.label_width = w;
        self
    }
    pub fn row_height(mut self, h: f32) -> Self {
        self.row_height = Some(h);
        self
    }
    pub fn show<R>(self, ui: &mut Ui, add_rows: impl FnOnce(&mut PropertyRows) -> R) -> R {
        let theme = ui.carbon();
        let rh = self.row_height.unwrap_or(theme.control_size().px());
        let width = crate::paint::avail_width(ui);
        let label_w = self.label_width.min(width * 0.5);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            let mut rows = PropertyRows { ui, label_w, row_h: rh, width, _id: self.id };
            add_rows(&mut rows)
        })
        .inner
    }
}

/// Row builder handed to [`PropertyGrid::show`].
pub struct PropertyRows<'a> {
    ui: &'a mut Ui,
    label_w: f32,
    row_h: f32,
    width: f32,
    _id: Id,
}

impl PropertyRows<'_> {
    /// Adds a row with a text label and a control area filling the rest of the width.
    pub fn row<R>(&mut self, label: &str, add_control: impl FnOnce(&mut Ui) -> R) -> R {
        self.row_with_tooltip(label, None, add_control)
    }

    /// Like [`row`](Self::row) with a tooltip on the label.
    pub fn row_with_tooltip<R>(&mut self, label: &str, tip: Option<&str>, add_control: impl FnOnce(&mut Ui) -> R) -> R {
        let theme = self.ui.carbon();
        let t = &theme.t;
        let (rect, resp) = self.ui.allocate_exact_size(Vec2::new(self.width, self.row_h), Sense::hover());
        let g = paint::layout_truncated(self.ui, label, ty::BODY_COMPACT_01, self.label_w - 8.0);
        paint::text_left_center(self.ui.painter(), rect.left(), rect.center().y, g, t.text_secondary);
        if let Some(tip) = tip {
            let _ = crate::tooltip::text(resp, tip);
        }
        let ctrl = Rect::from_min_max(egui::pos2(rect.left() + self.label_w, rect.top()), rect.right_bottom());
        self.ui
            .scope_builder(UiBuilder::new().max_rect(ctrl).layout(Layout::left_to_right(Align::Center)), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                add_control(ui)
            })
            .inner
    }

    /// A full-width row without a label.
    pub fn full<R>(&mut self, add: impl FnOnce(&mut Ui) -> R) -> R {
        let w = self.width;
        self.ui.scope(|ui| {
            ui.set_width(w);
            add(ui)
        })
        .inner
    }

    /// Thin divider between groups of rows.
    pub fn separator(&mut self) {
        let l = self.ui.layer();
        let (rect, _) = self.ui.allocate_exact_size(Vec2::new(self.width, 9.0), Sense::hover());
        self.ui.painter().hline(rect.x_range(), rect.center().y, egui::Stroke::new(1.0, l.border_subtle));
    }

    /// Small group caption.
    pub fn caption(&mut self, text: &str) {
        let t = self.ui.carbon();
        self.ui.add_space(4.0);
        self.ui.label(ty::LABEL_01.rich(text, t.t.text_helper));
    }

    /// Direct access to the underlying `Ui`.
    pub fn ui(&mut self) -> &mut Ui {
        self.ui
    }
}

/// 2/3/4-component vector editor with colored axis prefixes (X red, Y green, Z blue, W gray).
///
/// ```ignore
/// ui.add(Vec3Field::new(&mut transform.position).speed(0.05).decimals(3));
/// ui.add(VecField::new(&mut uv));            // [f32; 2]
/// ```
pub struct VecField<'a, N: Numeric, const D: usize> {
    values: &'a mut [N; D],
    speed: f64,
    decimals: Option<usize>,
    min: f64,
    max: f64,
    suffix: String,
    size: Option<ControlSize>,
    enabled: bool,
    id: Option<Id>,
}

/// Alias for 3-component vectors.
pub type Vec3Field<'a, N> = VecField<'a, N, 3>;
/// Alias for 2-component vectors.
pub type Vec2Field<'a, N> = VecField<'a, N, 2>;
/// Alias for 4-component vectors.
pub type Vec4Field<'a, N> = VecField<'a, N, 4>;

impl<'a, N: Numeric, const D: usize> VecField<'a, N, D> {
    pub fn new(values: &'a mut [N; D]) -> Self {
        Self { values, speed: if N::INTEGRAL { 0.25 } else { 0.01 }, decimals: None, min: f64::NEG_INFINITY, max: f64::INFINITY, suffix: String::new(), size: None, enabled: true, id: None }
    }
    pub fn speed(mut self, s: f64) -> Self {
        self.speed = s;
        self
    }
    pub fn decimals(mut self, d: usize) -> Self {
        self.decimals = Some(d);
        self
    }
    pub fn range(mut self, r: std::ops::RangeInclusive<N>) -> Self {
        self.min = r.start().to_f64();
        self.max = r.end().to_f64();
        self
    }
    pub fn suffix(mut self, s: impl Into<String>) -> Self {
        self.suffix = s.into();
        self
    }
    pub fn size(mut self, s: ControlSize) -> Self {
        self.size = Some(s);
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
}

impl<N: Numeric, const D: usize> egui::Widget for VecField<'_, N, D> {
    fn ui(self, ui: &mut Ui) -> Response {
        let names = ["X", "Y", "Z", "W"];
        let colors = [palette::AXIS_X, palette::AXIS_Y, palette::AXIS_Z, ui.carbon().t.text_secondary];
        let total = crate::paint::avail_width(ui);
        let gap = 4.0;
        let each = ((total - gap * (D as f32 - 1.0)) / D as f32).max(40.0);
        let base_id = ui.id().with(self.id.unwrap_or_else(|| Id::NULL.with(self.values.as_ptr() as usize)));
        let mut changed = false;
        let mut resp = ui
            .horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for i in 0..D {
                    let mut f = ScrubField::new(&mut self.values[i]).prefix(names[i]).prefix_color(colors[i.min(3)]).speed(self.speed).width(each).enabled(self.enabled).id((base_id, i)).suffix(self.suffix.clone());
                    if let Some(d) = self.decimals {
                        f = f.decimals(d);
                    }
                    if self.min.is_finite() && self.max.is_finite() {
                        f = f.range(N::from_f64(self.min)..=N::from_f64(self.max));
                    }
                    if let Some(s) = self.size {
                        f = f.size(s);
                    }
                    changed |= ui.add(f).changed();
                }
            })
            .response;
        if changed {
            resp.mark_changed();
        }
        resp
    }
}

/// Color swatch + hex field; click the swatch for a full color picker popup.
///
/// ```ignore
/// ui.add(ColorField::new(&mut material.albedo));   // [f32; 4] sRGB RGBA, 0..1
/// ```
pub struct ColorField<'a> {
    rgba: &'a mut [f32; 4],
    alpha: bool,
    size: Option<ControlSize>,
    width: Option<f32>,
}

impl<'a> ColorField<'a> {
    pub fn new(rgba: &'a mut [f32; 4]) -> Self {
        Self { rgba, alpha: true, size: None, width: None }
    }
    pub fn alpha(mut self, a: bool) -> Self {
        self.alpha = a;
        self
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

impl egui::Widget for ColorField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = ui.carbon();
        let t = &theme.t;
        let l = ui.layer();
        let h = self.size.unwrap_or(theme.control_size()).px();
        let w = self.width.unwrap_or(crate::paint::avail_width(ui).min(160.0));
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
        let id = ui.id().with(("colorfield", self.rgba.as_ptr() as usize));
        let sw = Rect::from_min_size(rect.min, Vec2::new(h, h));
        let mut resp = ui.interact(sw, id, Sense::click());
        let c = Color32::from_rgba_unmultiplied((self.rgba[0].clamp(0.0, 1.0) * 255.0) as u8, (self.rgba[1].clamp(0.0, 1.0) * 255.0) as u8, (self.rgba[2].clamp(0.0, 1.0) * 255.0) as u8, (self.rgba[3].clamp(0.0, 1.0) * 255.0) as u8);
        paint::fill(ui.painter(), rect, l.field);
        paint::bottom_border(ui.painter(), rect, 1.0, l.border_strong);
        // checker under alpha
        let inner = sw.shrink(6.0);
        paint::fill(ui.painter(), inner, Color32::from_gray(90));
        let half = inner.width() / 2.0;
        paint::fill(ui.painter(), Rect::from_min_size(inner.min, Vec2::splat(half)), Color32::from_gray(150));
        paint::fill(ui.painter(), Rect::from_min_size(inner.center(), Vec2::splat(half)), Color32::from_gray(150));
        paint::fill(ui.painter(), inner, c);
        paint::outline(ui.painter(), inner, 1.0, t.border_strong_01);
        let hex = if self.alpha { format!("#{:02X}{:02X}{:02X}{:02X}", c.r(), c.g(), c.b(), c.a()) } else { format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b()) };
        let g = paint::layout(ui, &hex, ty::CODE_01);
        paint::text_left_center(ui.painter(), rect.left() + h + 4.0, rect.center().y, g, t.text_primary);
        if resp.hovered() {
            paint::outline(ui.painter(), rect, 1.0, l.border_strong);
        }
        let mut changed = false;
        egui::Popup::from_toggle_button_response(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(8.0);
            let mode = if self.alpha { egui::color_picker::Alpha::OnlyBlend } else { egui::color_picker::Alpha::Opaque };
            let mut c32 = c;
            if egui::color_picker::color_picker_color32(ui, &mut c32, mode) {
                let [r, g, b, a] = c32.to_srgba_unmultiplied();
                *self.rgba = [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0];
                changed = true;
            }
        });
        if changed {
            resp.mark_changed();
        }
        resp
    }
}

/// One tool in a [`ToolPalette`].
#[derive(Clone, Debug)]
pub struct Tool {
    pub icon: Icon,
    pub label: String,
    pub shortcut: Option<String>,
}

impl Tool {
    pub fn new(icon: Icon, label: impl Into<String>) -> Self {
        Self { icon, label: label.into(), shortcut: None }
    }
    pub fn shortcut(mut self, s: impl Into<String>) -> Self {
        self.shortcut = Some(s.into());
        self
    }
}

/// Mutually exclusive tool buttons (select / move / rotate / scale ...), horizontal or vertical.
///
/// ```ignore
/// ToolPalette::new(&mut state.tool, [Tool::new(Icon::Cursor1, "Select").shortcut("Q"), Tool::new(Icon::Move, "Move").shortcut("W")]).vertical().show(ui);
/// ```
pub struct ToolPalette<'a> {
    selected: &'a mut usize,
    tools: Vec<Tool>,
    vertical: bool,
    size: Option<ControlSize>,
}

impl<'a> ToolPalette<'a> {
    pub fn new(selected: &'a mut usize, tools: impl IntoIterator<Item = Tool>) -> Self {
        Self { selected, tools: tools.into_iter().collect(), vertical: false, size: None }
    }
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }
    pub fn size(mut self, s: ControlSize) -> Self {
        self.size = Some(s);
        self
    }
    pub fn show(self, ui: &mut Ui) -> Response {
        let size = self.size.unwrap_or(ui.carbon().control_size());
        let mut changed = false;
        let body = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(2.0);
            for (i, tool) in self.tools.iter().enumerate() {
                let mut b = IconButton::new(tool.icon).size(size).selected(*self.selected == i).tooltip(tool.label.clone());
                if let Some(s) = &tool.shortcut {
                    b = b.shortcut(s.clone());
                }
                if ui.add(b).clicked() && *self.selected != i {
                    *self.selected = i;
                    changed = true;
                }
            }
        };
        let mut resp = if self.vertical { ui.vertical(body).response } else { ui.horizontal(body).response };
        if changed {
            resp.mark_changed();
        }
        resp
    }
}

impl egui::Widget for ToolPalette<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui)
    }
}

/// Horizontal toolbar strip with a bottom border; children are laid out left-to-right and vertically centered.
///
/// ```ignore
/// Toolbar::new().show(ui, |ui| { ui.add(IconButton::new(Icon::Save)); toolbar_separator(ui); });
/// ```
pub struct Toolbar {
    height: Option<f32>,
    border: bool,
}

impl Toolbar {
    pub fn new() -> Self {
        Self { height: None, border: true }
    }
    pub fn height(mut self, h: f32) -> Self {
        self.height = Some(h);
        self
    }
    pub fn border(mut self, b: bool) -> Self {
        self.border = b;
        self
    }
    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
        let theme = ui.carbon();
        let l = ui.layer();
        let h = self.height.unwrap_or(theme.control_size().px() + 8.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(crate::paint::avail_width(ui), h), Sense::hover());
        paint::fill(ui.painter(), rect, l.layer);
        if self.border {
            paint::bottom_border(ui.painter(), rect, 1.0, l.border_subtle);
        }
        ui.scope_builder(UiBuilder::new().max_rect(rect.shrink2(Vec2::new(8.0, 0.0))).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            add_contents(ui)
        })
        .inner
    }
}

impl Default for Toolbar {
    fn default() -> Self {
        Self::new()
    }
}

/// Vertical separator for toolbars.
pub fn toolbar_separator(ui: &mut Ui) {
    let l = ui.layer();
    ui.add_space(4.0);
    let h = ui.available_height().min(24.0).max(16.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, h), Sense::hover());
    paint::fill(ui.painter(), rect, l.border_subtle);
    ui.add_space(4.0);
}

#[allow(dead_code)]
fn _i(_: Interaction) {}
