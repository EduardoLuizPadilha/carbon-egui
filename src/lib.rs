//! # carbon-egui
//!
//! IBM **Carbon Design System** for [`egui`]: official tokens (4 themes), IBM Plex fonts, all ~2,800 Carbon icons,
//! ~50 widgets, docking (`egui_dock`), app shell and a wgpu bootstrap — built for professional desktop software
//! (CAD, DCC, game editors, engineering tools).
//!
//! ```ignore
//! use carbon_egui::prelude::*;
//!
//! struct MyApp { name: String }
//! impl eframe::App for MyApp {
//!     fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
//!         shell::central(ui, |ui| {
//!             ui.add(TextInput::new(&mut self.name).label("Name"));
//!             if ui.add(Button::primary("Save").icon(Icon::Save)).clicked() {}
//!         });
//!     }
//! }
//! fn main() -> eframe::Result {
//!     carbon_egui::app::run(carbon_egui::app::AppConfig::new("Demo"), |_cc| Ok(Box::new(MyApp { name: String::new() })))
//! }
//! ```
//!
//! Read `docs/GUIDE.md` for the complete usage guide.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

pub mod generated;
pub mod icons;
pub mod layout;
pub mod motion;
pub mod paint;
pub mod palette;
pub mod text;
pub mod theme;
pub mod tooltip;
pub mod typography;
pub mod widgets;

pub mod command_palette;
pub mod dock;
pub mod shell;
pub mod viewport;

#[cfg(feature = "app")]
pub mod app;
#[cfg(feature = "app")]
pub mod gallery;

pub mod prelude;

pub use egui_dock;
pub use icons::Icon;
pub use theme::{install, ContextExt, Density, LayerTokens, Theme, ThemeKind, Tokens, UiExt};
