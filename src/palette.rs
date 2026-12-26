//! Raw Carbon palette (`BLUE_60`, `GRAY_100`, ...). Prefer semantic [`Tokens`](crate::Tokens) for UI chrome;
//! use palette colors for data visualisation, tags and domain-specific colors.
pub use crate::generated::palette_gen::*;
use egui::Color32;

/// Carbon's categorical data-visualisation palette (12 colors, in recommended order).
pub const DATA_VIZ: [Color32; 12] = [
    PURPLE_70, CYAN_50, TEAL_70, MAGENTA_70, RED_50, RED_90, GREEN_60, BLUE_80, MAGENTA_50, YELLOW_50, TEAL_50, CYAN_90,
];

/// Returns the n-th categorical data color (wraps around).
pub fn data_color(n: usize) -> Color32 {
    DATA_VIZ[n % DATA_VIZ.len()]
}

/// Axis colors used by 3D tools (X red, Y green, Z blue), tuned for Carbon dark & light surfaces.
pub const AXIS_X: Color32 = RED_50;
pub const AXIS_Y: Color32 = GREEN_40;
pub const AXIS_Z: Color32 = BLUE_50;
