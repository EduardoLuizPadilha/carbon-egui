# Instructions for Claude working in or with this repository

1. **Read `docs/GUIDE.md` completely before writing any code.** It defines versions, the project template, golden rules and the full widget API.
2. Build UIs only with `carbon_egui::prelude::*`. Colors from tokens (`ui.carbon().t.*`, `ui.layer()`), icons from `Icon`, text from `text::*` / `type_styles`.
3. `eframe::App` has **`ui(&mut self, ui, frame)`** in eframe 0.36 (not `update`). Panels are `egui::Panel::{top,bottom,left,right}(..).show(ui, ..)`.
4. Never guess icon variants — use `Icon::search("…")` or grep `docs/ICONS.md`. Never guess token names — grep `docs/TOKENS.md`.
5. After changes run `cargo check --examples --tests` and `cargo test`. UI reference: `src/gallery.rs`, `examples/workbench.rs`, `examples/wgpu_viewport.rs`.
6. Do not upgrade egui/egui_dock/wgpu without upgrading them together (see versions table in the guide).
