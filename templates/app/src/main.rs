//! Starter app: header, side navigation, status bar, a form and toasts.
//! Copy this folder, rename the package, and replace the pages. See ../../docs/GUIDE.md.
use carbon_egui::app::{self, AppConfig};
use carbon_egui::prelude::*;

struct MyApp {
    page: usize,
    nav_expanded: bool,
    name: String,
    quality: f32,
    autosave: bool,
    toasts: Toasts,
}

impl MyApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self { page: 1, nav_expanded: true, name: "Untitled".into(), quality: 70.0, autosave: true, toasts: Toasts::new() }
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        shell::Header::new("Acme", "Studio").show(ui, |_ui| {}, |ui| {
            if shell::header_action(ui, Icon::Help, "Help").clicked() {
                self.toasts.info("Help", "Hook this up to your docs.");
            }
        });
        StatusBar::show(ui, |ui| { shell::status_item(ui, Some(Icon::CheckmarkFilled), "Ready"); }, |_ui| {});
        let nav = [NavEntry::heading("Workspace"), NavEntry::item(Icon::Home, "Home"), NavEntry::item(Icon::Settings, "Settings")];
        SideNav::new("nav", &nav, &mut self.page, &mut self.nav_expanded).show(ui);

        shell::central(ui, |ui| {
            egui::Frame::new().inner_margin(egui::Margin::same(24)).show(ui, |ui| {
                text::heading(ui, if self.page == 1 { "Home" } else { "Settings" });
                ui.add_space(16.0);
                PropertyGrid::new("form").label_width(140.0).show(ui, |g| {
                    g.row("Name", |ui| { ui.add(TextInput::new(&mut self.name).width(280.0)); });
                    g.row("Quality", |ui| { ui.add(Slider::new(&mut self.quality, 0.0..=100.0).suffix("%").width(320.0)); });
                    g.row("Autosave", |ui| { ui.add(Toggle::new(&mut self.autosave, "").state_labels("On", "Off")); });
                });
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui.add(Button::primary("Save").icon(Icon::Save)).clicked() {
                        self.toasts.success("Saved", self.name.clone());
                    }
                    ui.add(Button::tertiary("Cancel"));
                });
            });
        });
        self.toasts.show(&ctx);
    }
}

fn main() -> eframe::Result {
    app::run(AppConfig::new("My App"), |cc| Ok(Box::new(MyApp::new(cc))))
}
