//! All ~2,800 official Carbon icons, embedded as SVG and rasterised crisply at any size.
//!
//! ```ignore
//! ui.add(IconButton::new(Icon::Settings).tooltip("Settings"));
//! Icon::Add.show(ui, 16.0, theme.t.icon_primary);
//! let hits = Icon::search("save");
//! ```
use egui::{load::Bytes, Color32, Image, ImageSource, Rect, Response, Sense, Ui, Vec2};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

pub use crate::generated::icons_gen::{Icon, ICON_COUNT};
pub(crate) use crate::generated::icons_gen::ICON_DATA;

/// One embedded SVG file of an icon. `size == 0` marks a "glyph" asset.
pub struct IconAsset {
    pub size: u16,
    pub svg: &'static [u8],
}

/// Static metadata + SVG assets of one icon.
pub struct IconData {
    pub name: &'static str,
    pub namespace: &'static str,
    pub friendly: &'static str,
    pub category: &'static str,
    pub subcategory: &'static str,
    pub aliases: &'static [&'static str],
    pub assets: &'static [IconAsset],
}

impl Icon {
    pub fn data(self) -> &'static IconData {
        &ICON_DATA[self as usize]
    }
    /// Official Carbon name, e.g. `"caret--down"`.
    pub fn name(self) -> &'static str {
        self.data().name
    }
    /// Friendly name, e.g. `"Caret down"`.
    pub fn friendly_name(self) -> &'static str {
        self.data().friendly
    }
    pub fn category(self) -> &'static str {
        self.data().category
    }
    pub fn subcategory(self) -> &'static str {
        self.data().subcategory
    }
    /// Search keywords from the Carbon metadata.
    pub fn aliases(self) -> &'static [&'static str] {
        self.data().aliases
    }
    /// Looks an icon up by official name (`"arrow--right"`), friendly name, or `"namespace/name"`.
    pub fn from_name(name: &str) -> Option<Icon> {
        static MAP: OnceLock<HashMap<String, Icon>> = OnceLock::new();
        let map = MAP.get_or_init(|| {
            let mut m = HashMap::with_capacity(ICON_COUNT * 2);
            for ic in Icon::ALL {
                let d = ic.data();
                if d.namespace.is_empty() {
                    m.insert(d.name.to_owned(), ic);
                    m.entry(d.friendly.to_lowercase()).or_insert(ic);
                } else {
                    m.insert(format!("{}/{}", d.namespace, d.name), ic);
                }
            }
            m
        });
        map.get(name).or_else(|| map.get(&name.to_lowercase())).copied()
    }
    /// Ranked full-text search over names, friendly names and aliases.
    pub fn search(query: &str) -> Vec<Icon> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let words: Vec<&str> = q.split_whitespace().collect();
        let mut scored: Vec<(u32, Icon)> = Vec::new();
        for ic in Icon::ALL {
            let d = ic.data();
            let name = d.name.to_lowercase();
            let friendly = d.friendly.to_lowercase();
            let mut total = 0u32;
            let mut all = true;
            for w in &words {
                let mut s = 0u32;
                if name == *w || friendly == *w {
                    s = 100;
                } else if name.starts_with(w) || friendly.starts_with(w) {
                    s = 60;
                } else if name.contains(w) || friendly.contains(w) {
                    s = 40;
                } else if d.aliases.iter().any(|a| a.to_lowercase() == *w) {
                    s = 25;
                } else if d.aliases.iter().any(|a| a.to_lowercase().contains(w)) {
                    s = 10;
                }
                if s == 0 {
                    all = false;
                    break;
                }
                total += s;
            }
            if all {
                if !d.namespace.is_empty() {
                    total = total.saturating_sub(5);
                }
                scored.push((total, ic));
            }
        }
        scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.name().len().cmp(&b.1.name().len())).then(a.1.cmp(&b.1)));
        scored.into_iter().map(|(_, i)| i).collect()
    }
    /// Icons of a category (e.g. `"Actions"`).
    pub fn in_category(category: &str) -> Vec<Icon> {
        Icon::ALL.iter().copied().filter(|i| i.category().eq_ignore_ascii_case(category)).collect()
    }

    fn asset(self, px: f32) -> &'static IconAsset {
        let assets = self.data().assets;
        let want = px.round().max(1.0) as u16;
        assets
            .iter()
            .filter(|a| a.size != 0)
            .find(|a| a.size >= want)
            .or_else(|| assets.iter().filter(|a| a.size != 0).last())
            .unwrap_or(&assets[0])
    }

    /// Raw (unmodified) SVG bytes best matching `px`.
    pub fn svg(self, px: f32) -> &'static [u8] {
        self.asset(px).svg
    }

    /// egui image source for this icon (white-filled so it can be tinted with any color).
    pub fn source(self, px: f32) -> ImageSource<'static> {
        let asset = self.asset(px);
        let key = (self as u16, asset.size);
        static CACHE: OnceLock<RwLock<HashMap<(u16, u16), Arc<[u8]>>>> = OnceLock::new();
        let cache = CACHE.get_or_init(|| RwLock::new(HashMap::new()));
        let bytes = {
            let read = cache.read().unwrap();
            read.get(&key).cloned()
        }
        .unwrap_or_else(|| {
            let prepared: Arc<[u8]> = Arc::from(whiten(asset.svg).into_boxed_slice());
            cache.write().unwrap().insert(key, prepared.clone());
            prepared
        });
        ImageSource::Bytes { uri: Cow::Owned(format!("bytes://carbon-icon/{}-{}.svg", key.0, key.1)), bytes: Bytes::Shared(bytes) }
    }

    /// An egui [`Image`] of this icon at `px` (tint it with `.tint(color)`).
    pub fn image(self, px: f32) -> Image<'static> {
        Image::new(self.source(px)).fit_to_exact_size(Vec2::splat(px))
    }

    /// Paints the icon into `rect` with `color`.
    pub fn paint(self, ui: &Ui, rect: Rect, color: Color32) {
        if rect.width() < 1.0 || rect.height() < 1.0 {
            return;
        }
        let px = rect.width().min(rect.height());
        let target = Rect::from_center_size(rect.center(), Vec2::splat(px));
        self.image(px * ui.ctx().pixels_per_point().max(1.0)).tint(color).paint_at(ui, target);
    }

    /// Allocates a `size`×`size` square and paints the icon.
    pub fn show(self, ui: &mut Ui, size: f32, color: Color32) -> Response {
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        if ui.is_rect_visible(rect) {
            self.paint(ui, rect, color);
        }
        resp
    }
}

/// Makes the SVG paint white by default so `Image::tint` yields the exact requested color.
fn whiten(svg: &[u8]) -> Vec<u8> {
    let s = String::from_utf8_lossy(svg).replace("currentColor", "#fff");
    if let Some(start) = s.find("<svg") {
        if let Some(end_rel) = s[start..].find('>') {
            let tag = &s[start..start + end_rel];
            if !tag.contains(" fill=") {
                let mut out = String::with_capacity(s.len() + 16);
                out.push_str(&s[..start + 4]);
                out.push_str(" fill=\"#fff\"");
                out.push_str(&s[start + 4..]);
                return out.into_bytes();
            }
        }
    }
    s.into_bytes()
}
