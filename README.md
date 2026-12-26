# carbon-egui

**IBM Carbon Design System for [egui](https://github.com/emilk/egui)** — tokens, themes, fonts, ~2,800 icons, ~50 widgets,
docking (`egui_dock`), app shell and a **wgpu** bootstrap, built for professional desktop software (CAD, DCC, game editors, engineering tools).

| | |
|---|---|
| egui / eframe / egui_extras | **0.36.2** (latest patched line) |
| egui_dock | **0.21.1** |
| wgpu | **30** (eframe `wgpu` backend) |
| Rust | ≥ 1.95 |
| Carbon | tokens `@carbon/themes 11.86`, icons `@carbon/icons 11.92` |

![workbench](docs/screenshots/workbench_g100.png)

## Quick start
```bash
cargo run --release --example gallery        # every widget, 4 themes, 3 densities
cargo run --release --example workbench      # pro app: menu, toolbar, dock, outliner, inspector, console, palette
cargo run --release --example wgpu_viewport  # real wgpu rendering in a Carbon viewport
```
Start a new app from `templates/app/`, or:
```toml
[dependencies]
carbon-egui = { path = "../carbon-egui" }
egui   = "0.36.2"
eframe = { version = "0.36.2", default-features = false, features = ["wgpu", "default_fonts", "x11", "wayland", "accesskit"] }
```
```rust
use carbon_egui::{app::{self, AppConfig}, prelude::*};
struct App { name: String }
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _f: &mut eframe::Frame) {      // eframe 0.36: `ui`, not `update`
        shell::central(ui, |ui| {
            ui.add(TextInput::new(&mut self.name).label("Name"));
            if ui.add(Button::primary("Save").icon(Icon::Save)).clicked() {}
        });
    }
}
fn main() -> eframe::Result { app::run(AppConfig::new("Demo"), |_| Ok(Box::new(App { name: String::new() }))) }
```

## What is inside
- **Foundations** — 312 semantic color tokens × 4 themes (White, G10, G90, **G100** default), Carbon layering, density (24/32/40 px), spacing, motion, IBM Plex Sans/Mono (all weights), the Carbon type scale.
- **Icons** — all 2,788 official icons as `Icon::Variant`, embedded SVG, tintable, searchable (`Icon::search`).
- **Widgets** — Button/IconButton/Link, TextInput (search/password/multiline), NumberInput, ScrubField, Slider/RangeSlider, Checkbox/Radio/Toggle, Dropdown/searchable/MultiSelect, Tag/Status/Badge, Notification + Toasts, Modal, Tabs/ContentSwitcher, Tile, CollapsibleSection/Accordion, Progress/Spinner/Skeleton/Steps, Breadcrumb/Pagination, Menus (bar, context, overflow), DataTable (virtualised), TreeView, DatePicker, CodeSnippet, Kbd, LogView, Command palette, Tooltips.
- **Pro-app kit** — PropertyGrid, Vec2/3/4 fields (X/Y/Z colors), ColorField, ToolPalette, Toolbar, Viewport (CAD camera input, HUD, axis gizmo, wgpu callback helper), docking layout presets.
- **Shell** — Header (always dark), SideNav (expanded/rail), StatusBar, central area.

## Using this with Claude
Send `docs/GUIDE.md` (and optionally `docs/ICONS.md`) with your request, e.g. *"Using the attached guide, build a desktop app that …"*.
The guide is written as instructions for an LLM: versions, project template, golden rules, complete API reference, patterns and pitfalls.

## Regenerating from Carbon
```bash
cd tools && npm install
node gen_tokens.cjs   # src/generated/{palette,tokens,typography}_gen.rs + docs/TOKENS.md
node gen_icons.cjs    # assets/icons/** + src/generated/icons_gen.rs + docs/ICONS.md
```

## Tests & screenshots
```bash
cargo test                                  # headless
cargo run --release --example screenshots   # PNGs via wgpu (headless: use a software Vulkan driver such as lavapipe)
```

## Licenses
Code: Apache-2.0. IBM Carbon tokens & icons: Apache-2.0 (© IBM). IBM Plex fonts: SIL OFL 1.1 (`assets/fonts/OFL-IBM-Plex.txt`). See `THIRD_PARTY.md`.
