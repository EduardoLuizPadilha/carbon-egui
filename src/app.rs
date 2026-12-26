//! eframe + wgpu bootstrap with Carbon pre-installed.
//!
//! ```ignore
//! fn main() -> eframe::Result {
//!     carbon_egui::app::run(AppConfig::new("My App"), |cc| Ok(Box::new(MyApp::new(cc))))
//! }
//! ```
use crate::theme::{self, Density, Theme, ThemeKind};

/// Window / theme options for [`run`].
#[derive(Clone, Debug)]
pub struct AppConfig {
    pub title: String,
    pub size: [f32; 2],
    pub min_size: [f32; 2],
    pub theme: ThemeKind,
    pub density: Density,
    pub maximized: bool,
    /// Remember window size/position between runs.
    pub persist_window: bool,
    pub vsync: bool,
}

impl AppConfig {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), size: [1440.0, 900.0], min_size: [960.0, 600.0], theme: ThemeKind::G100, density: Density::Standard, maximized: false, persist_window: true, vsync: true }
    }
    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.size = [w, h];
        self
    }
    pub fn min_size(mut self, w: f32, h: f32) -> Self {
        self.min_size = [w, h];
        self
    }
    pub fn theme(mut self, t: ThemeKind) -> Self {
        self.theme = t;
        self
    }
    pub fn density(mut self, d: Density) -> Self {
        self.density = d;
        self
    }
    pub fn maximized(mut self, m: bool) -> Self {
        self.maximized = m;
        self
    }
    pub fn vsync(mut self, v: bool) -> Self {
        self.vsync = v;
        self
    }
}

/// Native options using the **wgpu** renderer.
pub fn native_options(cfg: &AppConfig) -> eframe::NativeOptions {
    let mut wgpu_options = eframe::egui_wgpu::WgpuConfiguration::default();
    wgpu_options.surface.present_mode = if cfg.vsync { eframe::wgpu::PresentMode::AutoVsync } else { eframe::wgpu::PresentMode::AutoNoVsync };
    eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default().with_title(cfg.title.clone()).with_inner_size(cfg.size).with_min_inner_size(cfg.min_size).with_maximized(cfg.maximized),
        persist_window: cfg.persist_window,
        wgpu_options,
        ..Default::default()
    }
}

/// Installs fonts, image loaders and the theme into a fresh creation context. Called by [`run`].
pub fn setup(cc: &eframe::CreationContext<'_>, cfg: &AppConfig) {
    theme::install(&cc.egui_ctx, Theme::with_density(cfg.theme, cfg.density));
}

/// Starts the application: wgpu backend + Carbon fonts, icons and theme.
pub fn run<A: eframe::App + 'static>(cfg: AppConfig, create: impl FnOnce(&eframe::CreationContext<'_>) -> Result<Box<A>, Box<dyn std::error::Error + Send + Sync>> + 'static) -> eframe::Result {
    let options = native_options(&cfg);
    let title = cfg.title.clone();
    eframe::run_native(
        &title,
        options,
        Box::new(move |cc| {
            setup(cc, &cfg);
            let app: Box<A> = create(cc)?;
            Ok(app as Box<dyn eframe::App>)
        }),
    )
}
