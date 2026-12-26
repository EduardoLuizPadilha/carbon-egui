//! Renders gallery pages to PNG with wgpu (works headless with a software Vulkan driver such as lavapipe).
//! Usage: `cargo run --release --example screenshots -- [out_dir]`
use carbon_egui::gallery::Gallery;
use carbon_egui::{install, Theme, ThemeKind};
use egui_kittest::Harness;

#[allow(dead_code, unused_imports)]
#[path = "workbench.rs"]
mod workbench;

#[allow(dead_code, unused_imports)]
#[path = "wgpu_viewport.rs"]
mod wgpu_viewport;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "target/screenshots".into());
    std::fs::create_dir_all(&out).unwrap();
    let pages: [(usize, &str); 7] = [(1, "inputs"), (2, "selection"), (3, "data"), (4, "feedback"), (5, "layout"), (8, "inspector"), (9, "icons")];
    let themes = [(ThemeKind::G100, "g100"), (ThemeKind::White, "white")];
    {
        let mut h = Harness::builder().with_size(egui::vec2(1200.0, 760.0)).wgpu().build_eframe(|cc| {
            install(&cc.egui_ctx, Theme::new(ThemeKind::G100));
            wgpu_viewport::Demo::new(cc)
        });
        h.run_steps(8);
        if let Ok(img) = h.render() {
            img.save(format!("{out}/wgpu_viewport.png")).unwrap();
            println!("wrote wgpu_viewport.png");
        }
    }
    for (kind, name) in [(ThemeKind::G100, "workbench_g100"), (ThemeKind::White, "workbench_white")] {
        let mut h = Harness::builder().with_size(egui::vec2(1500.0, 920.0)).wgpu().build_eframe(|cc| {
            install(&cc.egui_ctx, Theme::new(kind));
            workbench::Workbench::new()
        });
        h.run_steps(8);
        if let Ok(img) = h.render() {
            let path = format!("{out}/{name}.png");
            img.save(&path).unwrap();
            println!("wrote {path}");
        }
    }
    for (kind, tname) in themes {
        for (page, name) in pages {
            if kind == ThemeKind::White && !matches!(page, 1 | 2) {
                continue;
            }
            let mut h = Harness::builder().with_size(egui::vec2(1360.0, 900.0)).wgpu().build_eframe(|cc| {
                install(&cc.egui_ctx, Theme::new(kind));
                let mut g = Gallery::new();
                g.set_page(page);
                g.set_theme(&cc.egui_ctx, kind);
                g
            });
            h.run_steps(6);
            match h.render() {
                Ok(img) => {
                    let path = format!("{out}/{tname}_{name}.png");
                    img.save(&path).unwrap();
                    println!("wrote {path}");
                }
                Err(e) => eprintln!("render failed: {e}"),
            }
        }
    }
}
