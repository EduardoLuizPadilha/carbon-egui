//! Docking workspace (`egui_dock`) themed with Carbon tokens.
//!
//! ```ignore
//! enum Tab { Viewport, Outliner, Inspector, Console }
//! struct Viewer<'a> { app: &'a mut AppState }
//! impl TabViewer for Viewer<'_> {
//!     type Tab = Tab;
//!     fn title(&mut self, t: &mut Tab) -> egui::WidgetText { match t { Tab::Viewport => "Viewport".into(), /* ... */ } }
//!     fn ui(&mut self, ui: &mut egui::Ui, t: &mut Tab) { /* draw tab */ }
//! }
//! carbon_egui::dock::show(ui, &mut state.dock, &mut Viewer { app: &mut state.app });
//! ```
use crate::paint::with_alpha;
use crate::theme::{Theme, UiExt};
pub use egui_dock::{self, DockArea, DockState, NodeIndex, SurfaceIndex, TabViewer};
use egui_dock::tab_viewer::OnCloseResponse;
use egui_dock::Style;

/// Builds an `egui_dock` style from the Carbon theme.
pub fn style(theme: &Theme) -> Style {
    let t = &theme.t;
    let l = theme.layer(0);
    let mut s = Style::default();
    s.dock_area_padding = Some(egui::Margin::ZERO);
    s.main_surface_border_stroke = egui::Stroke::NONE;
    s.main_surface_border_rounding = egui::CornerRadius::ZERO;
    s.separator.width = 1.0;
    s.separator.extra_interact_width = 6.0;
    s.separator.color_idle = l.border_subtle;
    s.separator.color_hovered = t.border_interactive;
    s.separator.color_dragged = t.border_interactive;
    s.tab_bar.bg_fill = t.background;
    s.tab_bar.height = 32.0;
    s.tab_bar.hline_color = l.border_subtle;
    s.tab_bar.corner_radius = egui::CornerRadius::ZERO;
    s.tab_bar.inner_margin = egui::Margin::ZERO;
    s.tab_bar.fill_tab_bar = true;
    s.tab.hline_below_active_tab_name = false;
    let mk = |bg, fg, outline| egui_dock::TabInteractionStyle { outline_color: outline, corner_radius: egui::CornerRadius::ZERO, bg_fill: bg, text_color: fg };
    s.tab.inactive = mk(t.background, t.text_secondary, l.border_subtle);
    s.tab.inactive_with_kb_focus = mk(t.background, t.text_secondary, t.focus);
    s.tab.hovered = mk(l.layer_hover, t.text_primary, l.border_subtle);
    s.tab.active = mk(t.layer_01, t.text_primary, l.border_subtle);
    s.tab.active_with_kb_focus = mk(t.layer_01, t.text_primary, t.focus);
    s.tab.focused = mk(t.layer_01, t.text_primary, t.border_interactive);
    s.tab.focused_with_kb_focus = mk(t.layer_01, t.text_primary, t.focus);
    s.tab.tab_body.bg_fill = t.layer_01;
    s.tab.tab_body.stroke = egui::Stroke::new(1.0, l.border_subtle);
    s.tab.tab_body.inner_margin = egui::Margin::ZERO;
    s.tab.tab_body.corner_radius = egui::CornerRadius::ZERO;
    s.buttons.collapse_tabs_color = t.icon_secondary;
    s.buttons.collapse_tabs_active_color = t.icon_primary;
    s.buttons.collapse_tabs_bg_fill = l.layer_hover;
    s.buttons.close_all_tabs_color = t.icon_secondary;
    s.buttons.close_all_tabs_active_color = t.icon_primary;
    s.buttons.close_tab_color = t.icon_secondary;
    s.buttons.close_tab_active_color = t.icon_primary;
    s.buttons.close_tab_bg_fill = l.layer_hover;
    s.buttons.add_tab_color = t.icon_secondary;
    s.buttons.add_tab_active_color = t.icon_primary;
    s.buttons.add_tab_bg_fill = l.layer_hover;
    s.buttons.add_tab_border_color = l.border_subtle;
    s.overlay.selection_color = with_alpha(t.interactive, 0.35);
    s.overlay.button_color = t.icon_primary;
    s.overlay.button_border_stroke = egui::Stroke::new(1.0, t.border_interactive);
    s.overlay.surface_fade_opacity = 0.4;
    s
}

/// Shows a dock area filling `ui` with Carbon styling. Tab contents are drawn one layering level deep
/// (on `layer-01`), so fields/hover tokens match the panel surface.
pub fn show<V: TabViewer>(ui: &mut egui::Ui, state: &mut DockState<V::Tab>, viewer: &mut V) {
    let theme = ui.carbon();
    let mut layered = Layered { inner: viewer };
    DockArea::new(state).style(style(&theme)).show_inside(ui, &mut layered);
}

struct Layered<'a, V: TabViewer> {
    inner: &'a mut V,
}

impl<V: TabViewer> TabViewer for Layered<'_, V> {
    type Tab = V::Tab;
    fn id(&mut self, tab: &mut Self::Tab) -> egui::Id {
        self.inner.id(tab)
    }
    fn title(&mut self, tab: &mut Self::Tab) -> egui::WidgetText {
        self.inner.title(tab)
    }
    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Self::Tab) {
        let inner = &mut *self.inner;
        ui.with_level(1, |ui| inner.ui(ui, tab));
    }
    fn context_menu(&mut self, ui: &mut egui::Ui, tab: &mut Self::Tab, path: egui_dock::NodePath) {
        self.inner.context_menu(ui, tab, path)
    }
    fn on_tab_button(&mut self, tab: &mut Self::Tab, response: &egui::Response) {
        self.inner.on_tab_button(tab, response)
    }
    fn on_close(&mut self, tab: &mut Self::Tab) -> OnCloseResponse {
        self.inner.on_close(tab)
    }
    fn is_closeable(&self, tab: &Self::Tab) -> bool {
        self.inner.is_closeable(tab)
    }
    #[allow(deprecated)]
    fn closeable(&mut self, tab: &mut Self::Tab) -> bool {
        self.inner.closeable(tab)
    }
    fn force_close(&mut self, tab: &mut Self::Tab) -> bool {
        self.inner.force_close(tab)
    }
    fn on_rect_changed(&mut self, tab: &mut Self::Tab) {
        self.inner.on_rect_changed(tab)
    }
    fn tab_style_override(&self, tab: &Self::Tab, global_style: &egui_dock::TabStyle) -> Option<egui_dock::TabStyle> {
        self.inner.tab_style_override(tab, global_style)
    }
    fn allowed_in_windows(&self, tab: &mut Self::Tab) -> bool {
        self.inner.allowed_in_windows(tab)
    }
    fn clear_background(&self, tab: &Self::Tab) -> bool {
        self.inner.clear_background(tab)
    }
    fn scroll_bars(&self, tab: &Self::Tab) -> [bool; 2] {
        self.inner.scroll_bars(tab)
    }
    fn on_add(&mut self, path: egui_dock::NodePath) {
        self.inner.on_add(path)
    }
    fn add_popup(&mut self, ui: &mut egui::Ui, path: egui_dock::NodePath) {
        self.inner.add_popup(ui, path)
    }
}

/// A typical professional layout: viewport in the center, hierarchy left, inspector right, console bottom.
///
/// Returns a `DockState` with the given tabs placed in that arrangement.
pub fn workbench_layout<T: Clone>(viewport: T, left: T, right: T, bottom: T) -> DockState<T> {
    let mut state = DockState::new(vec![viewport]);
    let surface = state.main_surface_mut();
    let [center, _right] = surface.split_right(NodeIndex::root(), 0.78, vec![right]);
    let [center, _left] = surface.split_left(center, 0.22, vec![left]);
    let [_center, _bottom] = surface.split_below(center, 0.72, vec![bottom]);
    state
}
