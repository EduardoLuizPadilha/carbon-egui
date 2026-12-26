//! Carbon themes (White, G10, G90, G100), density and the egui `Style` mapping.
use crate::layout::ControlSize;
use crate::typography;
pub use crate::generated::tokens_gen::Tokens;
use egui::{epaint::Shadow, Color32, Context, CornerRadius, Id, Margin, Stroke, Style, Vec2};
use std::sync::{Arc, OnceLock};

/// The four Carbon themes. `G100` (darkest) is the default and best suited to professional desktop tools.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ThemeKind {
    White,
    G10,
    G90,
    #[default]
    G100,
}

impl ThemeKind {
    pub const ALL: [ThemeKind; 4] = [ThemeKind::White, ThemeKind::G10, ThemeKind::G90, ThemeKind::G100];
    pub fn tokens(self) -> Tokens {
        match self {
            ThemeKind::White => Tokens::white(),
            ThemeKind::G10 => Tokens::g10(),
            ThemeKind::G90 => Tokens::g90(),
            ThemeKind::G100 => Tokens::g100(),
        }
    }
    pub fn is_dark(self) -> bool {
        matches!(self, ThemeKind::G90 | ThemeKind::G100)
    }
    /// Human readable label ("White", "Gray 10", ...).
    pub fn label(self) -> &'static str {
        match self {
            ThemeKind::White => "White",
            ThemeKind::G10 => "Gray 10",
            ThemeKind::G90 => "Gray 90",
            ThemeKind::G100 => "Gray 100",
        }
    }
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "white" => Some(Self::White),
            "g10" | "gray10" => Some(Self::G10),
            "g90" | "gray90" => Some(Self::G90),
            "g100" | "gray100" => Some(Self::G100),
            _ => None,
        }
    }
}

/// Default control height used by components when `.size()` is not given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Density {
    /// 24px controls — dense inspectors, tables, toolbars.
    Compact,
    /// 32px controls — recommended default for professional desktop software.
    #[default]
    Standard,
    /// 40px controls — Carbon web default.
    Comfortable,
}

impl Density {
    pub fn control_size(self) -> ControlSize {
        match self {
            Density::Compact => ControlSize::Xs,
            Density::Standard => ControlSize::Sm,
            Density::Comfortable => ControlSize::Md,
        }
    }
}

/// Tokens that depend on the layering level a component sits on (Carbon "layering").
///
/// Level 0 = on `background`, level 1 = on a `layer-01` surface (e.g. inside a Tile or panel), level 2 = on `layer-02`.
#[derive(Clone, Copy, Debug)]
pub struct LayerTokens {
    /// Color of the surface a component at this level sits on.
    pub surface: Color32,
    /// Fill for a container placed on this surface (`layer-0N`).
    pub layer: Color32,
    pub layer_hover: Color32,
    pub layer_active: Color32,
    pub layer_selected: Color32,
    pub layer_selected_hover: Color32,
    pub layer_accent: Color32,
    pub layer_accent_hover: Color32,
    pub layer_accent_active: Color32,
    pub field: Color32,
    pub field_hover: Color32,
    pub border_subtle: Color32,
    pub border_subtle_selected: Color32,
    pub border_strong: Color32,
    pub border_tile: Color32,
}

/// A complete Carbon theme: semantic tokens + density + precomputed layer tokens.
#[derive(Clone, Debug)]
pub struct Theme {
    pub kind: ThemeKind,
    /// All semantic color tokens, e.g. `theme.t.text_primary`, `theme.t.button_primary`.
    pub t: Tokens,
    pub density: Density,
    layers: [LayerTokens; 3],
}

impl Default for Theme {
    fn default() -> Self {
        Theme::new(ThemeKind::G100)
    }
}

impl Theme {
    pub fn new(kind: ThemeKind) -> Self {
        Self::with_density(kind, Density::Standard)
    }
    pub fn with_density(kind: ThemeKind, density: Density) -> Self {
        let t = kind.tokens();
        let layers = [
            LayerTokens {
                surface: t.background,
                layer: t.layer_01,
                layer_hover: t.layer_hover_01,
                layer_active: t.layer_active_01,
                layer_selected: t.layer_selected_01,
                layer_selected_hover: t.layer_selected_hover_01,
                layer_accent: t.layer_accent_01,
                layer_accent_hover: t.layer_accent_hover_01,
                layer_accent_active: t.layer_accent_active_01,
                field: t.field_01,
                field_hover: t.field_hover_01,
                border_subtle: t.border_subtle_00,
                border_subtle_selected: t.border_subtle_selected_01,
                border_strong: t.border_strong_01,
                border_tile: t.border_tile_01,
            },
            LayerTokens {
                surface: t.layer_01,
                layer: t.layer_02,
                layer_hover: t.layer_hover_02,
                layer_active: t.layer_active_02,
                layer_selected: t.layer_selected_02,
                layer_selected_hover: t.layer_selected_hover_02,
                layer_accent: t.layer_accent_02,
                layer_accent_hover: t.layer_accent_hover_02,
                layer_accent_active: t.layer_accent_active_02,
                field: t.field_02,
                field_hover: t.field_hover_02,
                border_subtle: t.border_subtle_01,
                border_subtle_selected: t.border_subtle_selected_02,
                border_strong: t.border_strong_02,
                border_tile: t.border_tile_02,
            },
            LayerTokens {
                surface: t.layer_02,
                layer: t.layer_03,
                layer_hover: t.layer_hover_03,
                layer_active: t.layer_active_03,
                layer_selected: t.layer_selected_03,
                layer_selected_hover: t.layer_selected_hover_03,
                layer_accent: t.layer_accent_03,
                layer_accent_hover: t.layer_accent_hover_03,
                layer_accent_active: t.layer_accent_active_03,
                field: t.field_03,
                field_hover: t.field_hover_03,
                border_subtle: t.border_subtle_02,
                border_subtle_selected: t.border_subtle_selected_03,
                border_strong: t.border_strong_03,
                border_tile: t.border_tile_03,
            },
        ];
        Self { kind, t, density, layers }
    }
    pub fn white() -> Self {
        Self::new(ThemeKind::White)
    }
    pub fn g10() -> Self {
        Self::new(ThemeKind::G10)
    }
    pub fn g90() -> Self {
        Self::new(ThemeKind::G90)
    }
    pub fn g100() -> Self {
        Self::new(ThemeKind::G100)
    }
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }
    pub fn is_dark(&self) -> bool {
        self.kind.is_dark()
    }
    /// Layer tokens for a surface level (0..=2; larger values clamp to 2).
    pub fn layer(&self, level: u8) -> &LayerTokens {
        &self.layers[(level as usize).min(2)]
    }
    /// Default control size for the current density.
    pub fn control_size(&self) -> ControlSize {
        self.density.control_size()
    }
    /// The always-dark theme used by the UI shell header / side panels (Carbon keeps the header dark in light themes).
    pub fn shell(&self) -> Tokens {
        Tokens::g100()
    }

    /// Builds the egui [`Style`] that maps Carbon tokens onto every stock egui widget.
    pub fn build_style(&self) -> Style {
        let t = &self.t;
        let l0 = self.layer(0);
        let mut style = Style::default();
        let mut v = if self.is_dark() { egui::Visuals::dark() } else { egui::Visuals::light() };
        let r0 = CornerRadius::ZERO;
        v.dark_mode = self.is_dark();
        v.override_text_color = None;
        v.weak_text_color = Some(t.text_secondary);
        v.hyperlink_color = t.link_primary;
        v.faint_bg_color = l0.layer;
        v.extreme_bg_color = l0.field;
        v.text_edit_bg_color = Some(l0.field);
        v.code_bg_color = t.layer_02;
        v.warn_fg_color = t.support_warning;
        v.error_fg_color = t.support_error;
        v.window_fill = t.layer_01;
        v.window_stroke = Stroke::new(1.0, t.border_subtle_01);
        v.window_corner_radius = r0;
        v.menu_corner_radius = r0;
        v.panel_fill = t.background;
        let shadow = Shadow { offset: [0, 2], blur: 8, spread: 0, color: shadow_color(t) };
        v.window_shadow = shadow;
        v.popup_shadow = shadow;
        v.resize_corner_size = 8.0;
        v.text_cursor.stroke = Stroke::new(1.5, t.text_primary);
        v.text_cursor.blink = true;
        v.striped = false;
        v.slider_trailing_fill = true;
        v.indent_has_left_vline = false;
        v.collapsing_header_frame = false;
        v.disabled_alpha = 0.4;
        v.selection.bg_fill = t.highlight;
        v.selection.stroke = Stroke::new(2.0, t.focus);

        // Non-interactive: labels, separators, frames.
        v.widgets.noninteractive.bg_fill = l0.layer;
        v.widgets.noninteractive.weak_bg_fill = l0.layer;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, l0.border_subtle);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, t.text_primary);
        v.widgets.noninteractive.corner_radius = r0;
        v.widgets.noninteractive.expansion = 0.0;
        // Inactive: stock buttons act like Carbon "secondary" layer-accent buttons.
        v.widgets.inactive.bg_fill = l0.field;
        v.widgets.inactive.weak_bg_fill = l0.layer_accent;
        v.widgets.inactive.bg_stroke = Stroke::NONE;
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, t.text_primary);
        v.widgets.inactive.corner_radius = r0;
        v.widgets.inactive.expansion = 0.0;
        v.widgets.hovered.bg_fill = l0.field_hover;
        v.widgets.hovered.weak_bg_fill = l0.layer_accent_hover;
        v.widgets.hovered.bg_stroke = Stroke::NONE;
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, t.text_primary);
        v.widgets.hovered.corner_radius = r0;
        v.widgets.hovered.expansion = 0.0;
        v.widgets.active.bg_fill = l0.layer_active;
        v.widgets.active.weak_bg_fill = l0.layer_accent_active;
        v.widgets.active.bg_stroke = Stroke::NONE;
        v.widgets.active.fg_stroke = Stroke::new(1.0, t.text_primary);
        v.widgets.active.corner_radius = r0;
        v.widgets.active.expansion = 0.0;
        v.widgets.open.bg_fill = l0.layer_selected;
        v.widgets.open.weak_bg_fill = l0.layer_selected;
        v.widgets.open.bg_stroke = Stroke::NONE;
        v.widgets.open.fg_stroke = Stroke::new(1.0, t.text_primary);
        v.widgets.open.corner_radius = r0;
        v.widgets.open.expansion = 0.0;
        style.visuals = v;

        // Spacing.
        let cs = self.control_size().px();
        let sp = &mut style.spacing;
        sp.item_spacing = Vec2::new(8.0, 8.0);
        sp.window_margin = Margin::same(16);
        sp.button_padding = Vec2::new(16.0, 0.0);
        sp.menu_margin = Margin::ZERO;
        sp.indent = 16.0;
        sp.interact_size = Vec2::new(cs.max(24.0), cs);
        sp.slider_width = 160.0;
        sp.slider_rail_height = 2.0;
        sp.combo_width = 160.0;
        sp.text_edit_width = 200.0;
        sp.icon_width = 16.0;
        sp.icon_width_inner = 8.0;
        sp.icon_spacing = 8.0;
        sp.tooltip_width = 360.0;
        sp.menu_width = 240.0;
        sp.menu_spacing = 0.0;
        sp.combo_height = 300.0;
        sp.scroll = egui::style::ScrollStyle::solid();
        sp.scroll.bar_width = 8.0;
        sp.scroll.handle_min_length = 24.0;
        sp.scroll.bar_inner_margin = 0.0;
        sp.scroll.bar_outer_margin = 0.0;
        sp.scroll.foreground_color = false;

        style.interaction.selectable_labels = false;
        style.interaction.tooltip_delay = 0.35;
        style.interaction.show_tooltips_only_when_still = true;
        style.animation_time = crate::motion::FAST_02;
        style.explanation_tooltips = false;

        // Text styles from the Carbon type scale.
        use crate::typography::styles as ty;
        use egui::TextStyle;
        style.text_styles.insert(TextStyle::Small, ty::LABEL_01.font_id());
        style.text_styles.insert(TextStyle::Body, ty::BODY_SHORT_01.font_id());
        style.text_styles.insert(TextStyle::Button, ty::BODY_SHORT_01.font_id());
        style.text_styles.insert(TextStyle::Heading, ty::HEADING_03.font_id());
        style.text_styles.insert(TextStyle::Monospace, ty::CODE_02.font_id());
        style
    }
}

fn shadow_color(t: &Tokens) -> Color32 {
    t.shadow
}

// ---------------------------------------------------------------------------------------------
// Context / Ui integration
// ---------------------------------------------------------------------------------------------

fn theme_id() -> Id {
    Id::new("carbon_egui::theme")
}
fn level_id() -> Id {
    Id::new("carbon_egui::level")
}

fn default_theme() -> Arc<Theme> {
    static DEFAULT: OnceLock<Arc<Theme>> = OnceLock::new();
    DEFAULT.get_or_init(|| Arc::new(Theme::default())).clone()
}

/// Installs Carbon into an egui context: IBM Plex fonts, SVG image loaders and the given theme.
/// Call once at startup (inside `eframe`'s creation closure).
pub fn install(ctx: &Context, theme: Theme) {
    typography::install_fonts(ctx);
    egui_extras::install_image_loaders(ctx);
    ctx.set_carbon_theme(theme);
}

/// Extension methods on [`egui::Context`].
pub trait ContextExt {
    /// Current Carbon theme (falls back to G100 if [`install`] was not called).
    fn carbon(&self) -> Arc<Theme>;
    /// Applies a theme: updates tokens and the egui `Style` of every stock widget.
    fn set_carbon_theme(&self, theme: Theme);
    /// Current layering level (0 = on background).
    fn carbon_level(&self) -> u8;
    /// Sets the level and returns the previous one. Prefer [`UiExt::with_layer`].
    fn set_carbon_level(&self, level: u8) -> u8;
}

impl ContextExt for Context {
    fn carbon(&self) -> Arc<Theme> {
        self.data(|d| d.get_temp::<Arc<Theme>>(theme_id())).unwrap_or_else(default_theme)
    }
    fn set_carbon_theme(&self, theme: Theme) {
        let style = Arc::new(theme.build_style());
        let dark = theme.is_dark();
        self.set_theme(if dark { egui::ThemePreference::Dark } else { egui::ThemePreference::Light });
        self.set_style_of(if dark { egui::Theme::Dark } else { egui::Theme::Light }, style);
        self.data_mut(|d| d.insert_temp(theme_id(), Arc::new(theme)));
    }
    fn carbon_level(&self) -> u8 {
        self.data(|d| d.get_temp::<u8>(level_id())).unwrap_or(0)
    }
    fn set_carbon_level(&self, level: u8) -> u8 {
        let prev = self.carbon_level();
        self.data_mut(|d| d.insert_temp(level_id(), level.min(2)));
        prev
    }
}

/// Extension methods on [`egui::Ui`].
pub trait UiExt {
    /// Current Carbon theme.
    fn carbon(&self) -> Arc<Theme>;
    /// Layer tokens for the current layering level.
    fn layer(&self) -> LayerTokens;
    /// Runs `add_contents` one layering level deeper (use inside panels/tiles so fields & hovers pick the right tokens).
    fn with_layer<R>(&mut self, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R;
    /// Runs `add_contents` at an explicit layering level.
    fn with_level<R>(&mut self, level: u8, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R;
    /// Runs `add_contents` with a different Carbon theme (e.g. the always-dark UI shell header inside a light theme).
    fn with_theme<R>(&mut self, theme: &Theme, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R;
}

impl UiExt for egui::Ui {
    fn carbon(&self) -> Arc<Theme> {
        self.ctx().carbon()
    }
    fn layer(&self) -> LayerTokens {
        let ctx = self.ctx();
        *ctx.carbon().layer(ctx.carbon_level())
    }
    fn with_layer<R>(&mut self, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let level = self.ctx().carbon_level();
        self.with_level(level + 1, add_contents)
    }
    fn with_level<R>(&mut self, level: u8, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let ctx = self.ctx().clone();
        let prev = ctx.set_carbon_level(level);
        let r = add_contents(self);
        ctx.set_carbon_level(prev);
        r
    }
    fn with_theme<R>(&mut self, theme: &Theme, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let ctx = self.ctx().clone();
        let prev = ctx.carbon();
        let prev_style = self.style().clone();
        ctx.data_mut(|d| d.insert_temp(theme_id(), Arc::new(theme.clone())));
        self.set_style(Arc::new(theme.build_style()));
        let r = add_contents(self);
        ctx.data_mut(|d| d.insert_temp(theme_id(), prev));
        self.set_style(prev_style);
        r
    }
}
