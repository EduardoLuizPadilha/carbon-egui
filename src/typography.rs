//! IBM Plex fonts and the Carbon type scale.
//!
//! egui has no font-weight concept, so each Plex weight is registered as its own [`FontFamily`].
//! Always obtain fonts through [`TypeStyle`] (or the helpers in [`text`](crate::text)) instead of `FontId::proportional`.
use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, RichText};
use std::sync::Arc;

/// A Carbon type token (size in px, weight 300..700, line-height ratio).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    pub size: f32,
    pub weight: u16,
    pub line_height: f32,
    pub letter_spacing: f32,
    pub mono: bool,
    pub italic: bool,
}

impl TypeStyle {
    pub const fn new(size: f32, weight: u16) -> Self {
        Self { size, weight, line_height: 1.3, letter_spacing: 0.0, mono: false, italic: false }
    }
    pub const fn weight(mut self, weight: u16) -> Self {
        self.weight = weight;
        self
    }
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    pub const fn mono(mut self) -> Self {
        self.mono = true;
        self
    }
    pub const fn italic(mut self) -> Self {
        self.italic = true;
        self
    }
    /// Line height in points.
    pub fn line_px(&self) -> f32 {
        (self.size * self.line_height).round()
    }
    /// The egui font family implementing this weight/italic/mono combination.
    pub fn family(&self) -> FontFamily {
        family(self.weight, self.mono, self.italic)
    }
    /// egui [`FontId`] for this style.
    pub fn font_id(&self) -> FontId {
        FontId::new(self.size, self.family())
    }
    /// Convenience: [`RichText`] with this style and color.
    pub fn rich(&self, text: impl Into<String>, color: Color32) -> RichText {
        RichText::new(text).font(self.font_id()).color(color)
    }
}

/// Named font family for a weight (`300|400|500|600|700`), monospace flag and italic flag.
pub fn family(weight: u16, mono: bool, italic: bool) -> FontFamily {
    if mono {
        return match (weight, italic) {
            (_, true) => FontFamily::Name(MONO_ITALIC.into()),
            (w, _) if w >= 600 => FontFamily::Name(MONO_SEMIBOLD.into()),
            (w, _) if w >= 500 => FontFamily::Name(MONO_MEDIUM.into()),
            _ => FontFamily::Monospace,
        };
    }
    if italic {
        return FontFamily::Name(SANS_ITALIC.into());
    }
    match weight {
        0..=349 => FontFamily::Name(SANS_LIGHT.into()),
        350..=449 => FontFamily::Proportional,
        450..=549 => FontFamily::Name(SANS_MEDIUM.into()),
        550..=649 => FontFamily::Name(SANS_SEMIBOLD.into()),
        _ => FontFamily::Name(SANS_BOLD.into()),
    }
}

pub const SANS_LIGHT: &str = "plex-sans-light";
pub const SANS_MEDIUM: &str = "plex-sans-medium";
pub const SANS_SEMIBOLD: &str = "plex-sans-semibold";
pub const SANS_BOLD: &str = "plex-sans-bold";
pub const SANS_ITALIC: &str = "plex-sans-italic";
pub const MONO_MEDIUM: &str = "plex-mono-medium";
pub const MONO_SEMIBOLD: &str = "plex-mono-semibold";
pub const MONO_ITALIC: &str = "plex-mono-italic";

macro_rules! font {
    ($file:literal) => {
        Arc::new(FontData::from_static(include_bytes!(concat!("../assets/fonts/", $file))))
    };
}

/// Builds egui [`FontDefinitions`] with every IBM Plex weight registered. egui's default fonts stay as fallbacks
/// (emoji, symbols, CJK-less glyph coverage).
pub fn font_definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let fallback_prop = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let fallback_mono = fonts.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();

    let data: [(&str, Arc<FontData>); 10] = [
        ("IBMPlexSans-Light", font!("IBMPlexSans-Light.ttf")),
        ("IBMPlexSans-Regular", font!("IBMPlexSans-Regular.ttf")),
        ("IBMPlexSans-Medium", font!("IBMPlexSans-Medium.ttf")),
        ("IBMPlexSans-SemiBold", font!("IBMPlexSans-SemiBold.ttf")),
        ("IBMPlexSans-Bold", font!("IBMPlexSans-Bold.ttf")),
        ("IBMPlexSans-Italic", font!("IBMPlexSans-Italic.ttf")),
        ("IBMPlexMono-Regular", font!("IBMPlexMono-Regular.ttf")),
        ("IBMPlexMono-Medium", font!("IBMPlexMono-Medium.ttf")),
        ("IBMPlexMono-SemiBold", font!("IBMPlexMono-SemiBold.ttf")),
        ("IBMPlexMono-Italic", font!("IBMPlexMono-Italic.ttf")),
    ];
    for (name, d) in data {
        fonts.font_data.insert(name.to_owned(), d);
    }

    let mut put = |family: FontFamily, primary: &str, fallback: &Vec<String>| {
        let mut list = vec![primary.to_owned()];
        list.extend(fallback.iter().filter(|f| f.as_str() != primary).cloned());
        fonts.families.insert(family, list);
    };
    put(FontFamily::Proportional, "IBMPlexSans-Regular", &fallback_prop);
    put(FontFamily::Monospace, "IBMPlexMono-Regular", &fallback_mono);
    put(FontFamily::Name(SANS_LIGHT.into()), "IBMPlexSans-Light", &fallback_prop);
    put(FontFamily::Name(SANS_MEDIUM.into()), "IBMPlexSans-Medium", &fallback_prop);
    put(FontFamily::Name(SANS_SEMIBOLD.into()), "IBMPlexSans-SemiBold", &fallback_prop);
    put(FontFamily::Name(SANS_BOLD.into()), "IBMPlexSans-Bold", &fallback_prop);
    put(FontFamily::Name(SANS_ITALIC.into()), "IBMPlexSans-Italic", &fallback_prop);
    put(FontFamily::Name(MONO_MEDIUM.into()), "IBMPlexMono-Medium", &fallback_mono);
    put(FontFamily::Name(MONO_SEMIBOLD.into()), "IBMPlexMono-SemiBold", &fallback_mono);
    put(FontFamily::Name(MONO_ITALIC.into()), "IBMPlexMono-Italic", &fallback_mono);
    fonts
}

/// Installs the Plex fonts into the egui context.
pub fn install_fonts(ctx: &egui::Context) {
    ctx.set_fonts(font_definitions());
}

/// The Carbon type scale (`BODY_SHORT_01`, `HEADING_03`, `LABEL_01`, `CODE_01`, ...). See `docs/GUIDE.md`.
pub mod styles {
    pub use crate::generated::typography_gen::*;
}
