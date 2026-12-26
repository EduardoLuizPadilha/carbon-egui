//! Carbon spacing, sizing and grid constants (all values in egui points == CSS px).

/// Spacing scale (`$spacing-01` ... `$spacing-13`).
pub const SPACING_01: f32 = 2.0;
pub const SPACING_02: f32 = 4.0;
pub const SPACING_03: f32 = 8.0;
pub const SPACING_04: f32 = 12.0;
pub const SPACING_05: f32 = 16.0;
pub const SPACING_06: f32 = 24.0;
pub const SPACING_07: f32 = 32.0;
pub const SPACING_08: f32 = 40.0;
pub const SPACING_09: f32 = 48.0;
pub const SPACING_10: f32 = 64.0;
pub const SPACING_11: f32 = 80.0;
pub const SPACING_12: f32 = 96.0;
pub const SPACING_13: f32 = 160.0;

/// Control (container) heights: `Xs`=24, `Sm`=32, `Md`=40, `Lg`=48, `Xl`=64, `Xxl`=80.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub enum ControlSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
    Xxl,
}

impl ControlSize {
    /// Height in points.
    pub const fn px(self) -> f32 {
        match self {
            ControlSize::Xs => 24.0,
            ControlSize::Sm => 32.0,
            ControlSize::Md => 40.0,
            ControlSize::Lg => 48.0,
            ControlSize::Xl => 64.0,
            ControlSize::Xxl => 80.0,
        }
    }
    /// Horizontal padding inside a control of this size.
    pub const fn padding_x(self) -> f32 {
        match self {
            ControlSize::Xs => 8.0,
            _ => 16.0,
        }
    }
    /// Short name: `xs`, `sm`, `md`, `lg`, `xl`, `2xl`.
    pub const fn name(self) -> &'static str {
        match self {
            ControlSize::Xs => "xs",
            ControlSize::Sm => "sm",
            ControlSize::Md => "md",
            ControlSize::Lg => "lg",
            ControlSize::Xl => "xl",
            ControlSize::Xxl => "2xl",
        }
    }
    pub const ALL: [ControlSize; 6] = [Self::Xs, Self::Sm, Self::Md, Self::Lg, Self::Xl, Self::Xxl];
}

/// Icon pixel sizes used by Carbon components.
pub const ICON_16: f32 = 16.0;
pub const ICON_20: f32 = 20.0;
pub const ICON_24: f32 = 24.0;
pub const ICON_32: f32 = 32.0;

/// UI shell dimensions.
pub const HEADER_HEIGHT: f32 = 48.0;
pub const SIDE_NAV_WIDTH: f32 = 256.0;
pub const SIDE_NAV_RAIL_WIDTH: f32 = 48.0;
pub const STATUS_BAR_HEIGHT: f32 = 24.0;
pub const TOOLBAR_HEIGHT: f32 = 48.0;

/// Carbon grid breakpoints (px): sm, md, lg, xlg, max.
pub const BREAKPOINTS: [f32; 5] = [320.0, 672.0, 1056.0, 1312.0, 1584.0];

/// Minimum hit target for pointer interaction.
pub const MIN_HIT: f32 = 24.0;
