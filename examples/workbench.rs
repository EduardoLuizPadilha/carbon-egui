//! Professional app skeleton: header + menu bar, toolbar, docking workspace (viewport / outliner / inspector /
//! console / assets), status bar, command palette, toasts. Run: `cargo run --release --example workbench`.
//!
//! Copy this file as the starting point for any CAD / editor / engineering tool.
use carbon_egui::app::{self, AppConfig};
use carbon_egui::dock::{self, DockState, TabViewer};
use carbon_egui::prelude::*;
use egui::{Align2, Color32, Pos2, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Tab {
    Viewport,
    Outliner,
    Inspector,
    Console,
    Assets,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shape {
    Box,
    Disc,
}

struct Object {
    id: u32,
    name: String,
    shape: Shape,
    visible: bool,
    pos: [f32; 3],
    size: [f32; 3],
    color: [f32; 4],
    material: usize,
    roughness: f32,
}

/// Everything the dock tabs can edit.
struct Scene {
    objects: Vec<Object>,
    tree: TreeState,
    selected: Option<u32>,
    tool: usize,
    logs: Vec<LogEntry>,
    log_filter: LogFilter,
    assets: Vec<(String, String, f64)>,
    asset_table: TableState,
    cam_origin: Pos2,
    cam_zoom: f32,
    yaw: f32,
    next_id: u32,
}

impl Scene {
    fn new() -> Self {
        let mut objects = Vec::new();
        for (i, (n, s)) in [("Bracket", Shape::Box), ("Bolt M8", Shape::Disc), ("Plate", Shape::Box), ("Washer", Shape::Disc)].into_iter().enumerate() {
            objects.push(Object {
                id: i as u32 + 1,
                name: n.into(),
                shape: s,
                visible: true,
                pos: [i as f32 * 2.2 - 3.0, (i % 2) as f32 * 1.6 - 0.8, 0.0],
                size: [1.6, 1.0, 1.0],
                color: [[0.06, 0.38, 1.0, 1.0], [0.1, 0.7, 0.3, 1.0], [0.9, 0.5, 0.1, 1.0], [0.6, 0.3, 0.9, 1.0]][i],
                material: i % 3,
                roughness: 0.4,
            });
        }
        let mut tree = TreeState::new();
        tree.expand("scene");
        Self {
            objects,
            tree,
            selected: Some(1),
            tool: 0,
            logs: vec![LogEntry::new(LogLevel::Info, "Workbench started").time("12:00:00").source("app"), LogEntry::new(LogLevel::Warn, "No GPU profile found, using defaults").time("12:00:01").source("render")],
            log_filter: LogFilter::default(),
            assets: (0..60).map(|i| (format!("asset_{i:02}.step"), ["STEP", "STL", "OBJ"][i % 3].to_string(), 0.2 + i as f64 * 0.37)).collect(),
            asset_table: TableState::new(),
            cam_origin: Pos2::new(300.0, 200.0),
            cam_zoom: 48.0,
            yaw: 0.6,
            next_id: 5,
        }
    }
    fn log(&mut self, level: LogLevel, msg: impl Into<String>) {
        let n = self.logs.len();
        self.logs.push(LogEntry::new(level, msg).time(format!("12:{:02}:{:02}", n / 60 % 60, n % 60)).source("app"));
    }
}

struct Viewer<'a> {
    s: &'a mut Scene,
}

impl TabViewer for Viewer<'_> {
    type Tab = Tab;
    fn id(&mut self, t: &mut Tab) -> egui::Id {
        egui::Id::new(*t)
    }
    fn title(&mut self, t: &mut Tab) -> egui::WidgetText {
        format!("{t:?}").into()
    }
    fn is_closeable(&self, _t: &Tab) -> bool {
        false
    }
    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Tab) {
        match tab {
            Tab::Viewport => self.viewport(ui),
            Tab::Outliner => self.outliner(ui),
            Tab::Inspector => self.inspector(ui),
            Tab::Console => {
                let s = &mut *self.s;
                ui.add_space(4.0);
                egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 0)).show(ui, |ui| {
                    LogView::new("console", &s.logs).show(ui, &mut s.log_filter);
                });
            }
            Tab::Assets => self.assets(ui),
        }
    }
}

impl Viewer<'_> {
    fn viewport(&mut self, ui: &mut egui::Ui) {
        let s = &mut *self.s;
        let out = Viewport::new("main").show(ui);
        s.cam_origin += out.input.pan;
        s.yaw += out.input.orbit.x * 0.01;
        if out.input.zoom != 0.0 {
            s.cam_zoom = (s.cam_zoom * (1.0 + out.input.zoom)).clamp(8.0, 400.0);
        }
        let origin = out.rect.min + s.cam_origin.to_vec2();
        viewport::grid_2d(ui.painter(), out.rect, origin, s.cam_zoom);
        let th = ui.carbon();
        let painter = ui.painter().with_clip_rect(out.rect);
        let mut picked = None;
        for o in s.objects.iter().filter(|o| o.visible) {
            let c = origin + Vec2::new(o.pos[0], -o.pos[1]) * s.cam_zoom;
            let sz = Vec2::new(o.size[0], o.size[1]) * s.cam_zoom * 0.5;
            let col = Color32::from_rgba_unmultiplied((o.color[0] * 255.0) as u8, (o.color[1] * 255.0) as u8, (o.color[2] * 255.0) as u8, (o.color[3] * 255.0) as u8);
            let rect = egui::Rect::from_center_size(c, sz * 2.0);
            match o.shape {
                Shape::Box => {
                    painter.rect_filled(rect, 0.0, col);
                }
                Shape::Disc => {
                    painter.circle_filled(c, sz.y, col);
                }
            }
            if s.selected == Some(o.id) {
                painter.rect_stroke(rect.expand(3.0), 0.0, egui::Stroke::new(2.0, th.t.focus), egui::StrokeKind::Outside);
            }
            if out.input.clicked && out.input.pointer.is_some_and(|p| rect.contains(p)) {
                picked = Some(o.id);
            }
        }
        if let Some(id) = picked {
            s.selected = Some(id);
            s.tree.select(id);
        }
        viewport::hud_text(ui.painter(), out.rect, Align2::LEFT_TOP, "Top  |  Orthographic");
        viewport::hud_text(ui.painter(), out.rect, Align2::LEFT_BOTTOM, "MMB orbit · Shift+MMB pan · Wheel zoom");
        let (sy, cy) = s.yaw.sin_cos();
        viewport::axis_gizmo(ui.painter(), out.rect.right_top() + Vec2::new(-56.0, 56.0), 28.0, [cy, sy, 0.0], [-sy * 0.3, cy * 0.3, 1.0], [sy, -cy, 0.2]);
    }

    fn outliner(&mut self, ui: &mut egui::Ui) {
        let s = &mut *self.s;
        ui.add_space(4.0);
        let mut query = String::new();
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.add(TextInput::new(&mut query).search().fill_width().size(ControlSize::Xs).id("outliner_search"));
            ui.add_space(8.0);
        });
        ui.add_space(4.0);
        let Scene { objects, tree, selected, .. } = s;
        let out = TreeView::new("outliner").show(ui, tree, |t| {
            t.branch(Node::new("scene", "Scene").icon(Icon::Folder), |t| {
                for o in objects.iter_mut() {
                    let vis = &mut o.visible;
                    t.leaf(Node::new(o.id, &o.name).icon(if o.shape == Shape::Box { Icon::Cube } else { Icon::CircleFilled }).dim(!*vis).actions(move |ui| {
                        let icon = if *vis { Icon::View } else { Icon::ViewOff };
                        if ui.add(IconButton::new(icon).size(ControlSize::Xs).tooltip("Toggle visibility")).clicked() {
                            *vis = !*vis;
                        }
                    }));
                }
            });
        });
        if out.selection_changed {
            *selected = objects.iter().find(|o| tree.is_selected(o.id)).map(|o| o.id);
        }
    }

    fn inspector(&mut self, ui: &mut egui::Ui) {
        let s = &mut *self.s;
        let Some(id) = s.selected else {
            ui.add_space(16.0);
            ui.vertical_centered(|ui| text::secondary(ui, "Nothing selected"));
            return;
        };
        let Some(o) = s.objects.iter_mut().find(|o| o.id == id) else { return };
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            CollapsibleSection::new("insp_transform", "Transform").icon(Icon::Move).show(ui, |ui| {
                PropertyGrid::new("tr").label_width(84.0).show(ui, |g| {
                    g.row("Name", |ui| { ui.add(TextInput::new(&mut o.name).fill_width().id(("name", id))); });
                    g.row("Position", |ui| { ui.add(Vec3Field::new(&mut o.pos).decimals(2).speed(0.02).id(("pos", id))); });
                    g.row("Size", |ui| { ui.add(Vec3Field::new(&mut o.size).decimals(2).speed(0.02).range(0.1..=50.0).id(("size", id))); });
                    g.row("Visible", |ui| { ui.add(Toggle::new(&mut o.visible, "")); });
                });
            });
            CollapsibleSection::new("insp_material", "Material").icon(Icon::ColorPalette).show(ui, |ui| {
                PropertyGrid::new("mat").label_width(84.0).show(ui, |g| {
                    g.row("Color", |ui| { ui.add(ColorField::new(&mut o.color)); });
                    g.row("Type", |ui| { ui.add(Dropdown::from_labels(("mat", id), &mut o.material, ["Steel", "Aluminium", "Plastic"]).width(ui.available_width())); });
                    g.row("Roughness", |ui| { ui.add(Slider::new(&mut o.roughness, 0.0..=1.0).step(0.01).decimals(2).width(ui.available_width()).id(("rough", id))); });
                });
            });
        });
    }

    fn assets(&mut self, ui: &mut egui::Ui) {
        let s = &mut *self.s;
        let rows = &s.assets;
        DataTable::new("assets")
            .columns([Column::new("Name").flex(2.0).sortable(), Column::new("Type").fixed(90.0), Column::new("Size (MB)").fixed(130.0).right().sortable()])
            .selection(TableSelection::Single)
            .size(ControlSize::Xs)
            .show(ui, &mut s.asset_table, rows.len(), |ui, row, col| match col {
                0 => { ui.label(rows[row].0.clone()); }
                1 => { ui.add(Tag::new(rows[row].1.clone()).size(TagSize::Sm)); }
                _ => { ui.label(format!("{:.2}", rows[row].2)); }
            });
    }
}

pub struct Workbench {
    dock: DockState<Tab>,
    scene: Scene,
    palette: CommandPalette,
    toasts: Toasts,
    show_about: bool,
    theme: ThemeKind,
}

impl Workbench {
    pub fn new() -> Self {
        let mut dock = dock::workbench_layout(Tab::Viewport, Tab::Outliner, Tab::Inspector, Tab::Console);
        dock.push_to_focused_leaf(Tab::Assets);
        Self { dock, scene: Scene::new(), palette: CommandPalette::new(), toasts: Toasts::new(), show_about: false, theme: ThemeKind::G100 }
    }

    fn run(&mut self, ctx: &egui::Context, id: &str) {
        match id {
            "file.new" => { self.scene = Scene::new(); self.toasts.info("New scene", "Scene reset"); }
            "file.save" => { self.scene.log(LogLevel::Info, "Saved scene.cds"); self.toasts.success("Saved", "scene.cds"); }
            "edit.add" => {
                let id = self.scene.next_id;
                self.scene.next_id += 1;
                self.scene.objects.push(Object { id, name: format!("Object {id}"), shape: Shape::Box, visible: true, pos: [0.0, 0.0, 0.0], size: [1.0, 1.0, 1.0], color: [0.8, 0.8, 0.8, 1.0], material: 0, roughness: 0.5 });
                self.scene.selected = Some(id);
                self.scene.tree.select(id);
                self.scene.log(LogLevel::Info, format!("Added object {id}"));
            }
            "edit.delete" => {
                if let Some(sel) = self.scene.selected.take() {
                    self.scene.objects.retain(|o| o.id != sel);
                    self.scene.log(LogLevel::Warn, format!("Deleted object {sel}"));
                }
            }
            "view.dark" => { self.theme = ThemeKind::G100; ctx.set_carbon_theme(Theme::new(self.theme)); }
            "view.light" => { self.theme = ThemeKind::White; ctx.set_carbon_theme(Theme::new(self.theme)); }
            "help.about" => self.show_about = true,
            _ => {}
        }
    }
}

impl eframe::App for Workbench {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.palette.handle_shortcut(&ctx);
        let mut action: Option<&'static str> = None;
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            action = Some("file.save");
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Delete)) && !ctx.egui_wants_keyboard_input() {
            action = Some("edit.delete");
        }

        shell::Header::new("Acme", "Workbench").show(
            ui,
            |ui| {
                menu::bar(ui, |ui| {
                    menu::menu(ui, "File", |ui| {
                        if ui.add(MenuItem::new("New").icon(Icon::DocumentAdd).shortcut("Ctrl+N")).clicked() { action = Some("file.new"); }
                        if ui.add(MenuItem::new("Save").icon(Icon::Save).shortcut("Ctrl+S")).clicked() { action = Some("file.save"); }
                        menu::separator(ui);
                        if ui.add(MenuItem::new("Quit").icon(Icon::Exit)).clicked() { ctx.send_viewport_cmd(egui::ViewportCommand::Close); }
                    });
                    menu::menu(ui, "Edit", |ui| {
                        if ui.add(MenuItem::new("Add object").icon(Icon::Add)).clicked() { action = Some("edit.add"); }
                        if ui.add(MenuItem::new("Delete").icon(Icon::TrashCan).shortcut("Del").enabled(self.scene.selected.is_some())).clicked() { action = Some("edit.delete"); }
                    });
                    menu::menu(ui, "View", |ui| {
                        if ui.add(MenuItem::new("Dark theme").checked(self.theme == ThemeKind::G100)).clicked() { action = Some("view.dark"); }
                        if ui.add(MenuItem::new("Light theme").checked(self.theme == ThemeKind::White)).clicked() { action = Some("view.light"); }
                    });
                    menu::menu(ui, "Help", |ui| {
                        if ui.add(MenuItem::new("About")).clicked() { action = Some("help.about"); }
                    });
                });
            },
            |ui| {
                if shell::header_action(ui, Icon::Search, "Command palette (Ctrl+K)").clicked() {
                    self.palette.open();
                }
            },
        );
        egui::Panel::top("toolbar").exact_size(40.0).show_separator_line(false).frame(egui::Frame::new().fill(ui.carbon().t.layer_01)).show(ui, |ui| {
            Toolbar::new().height(40.0).show(ui, |ui| {
                ui.add(ToolPalette::new(&mut self.scene.tool, [Tool::new(Icon::Cursor1, "Select").shortcut("Q"), Tool::new(Icon::Move, "Move").shortcut("W"), Tool::new(Icon::Rotate, "Rotate").shortcut("E"), Tool::new(Icon::Maximize, "Scale").shortcut("R")]).size(ControlSize::Sm));
                toolbar_separator(ui);
                if ui.add(IconButton::new(Icon::Add).size(ControlSize::Sm).tooltip("Add object").shortcut("Shift+A")).clicked() { action = Some("edit.add"); }
                if ui.add(IconButton::new(Icon::TrashCan).size(ControlSize::Sm).tooltip("Delete")).clicked() { action = Some("edit.delete"); }
                toolbar_separator(ui);
                if ui.add(IconButton::new(Icon::Save).size(ControlSize::Sm).tooltip("Save").shortcut("Ctrl+S")).clicked() { action = Some("file.save"); }
            });
        });
        let n = self.scene.objects.len();
        StatusBar::show(
            ui,
            |ui| {
                shell::status_item(ui, Some(Icon::CheckmarkFilled), "Ready");
                shell::status_item(ui, Some(Icon::Cube), &format!("{n} objects"));
            },
            |ui| {
                shell::status_item(ui, None, &format!("Theme: {}", self.theme.label()));
            },
        );
        let scene = &mut self.scene;
        shell::central(ui, |ui| dock::show(ui, &mut self.dock, &mut Viewer { s: scene }));

        let cmds = vec![
            Command::new("file.new", "New scene").category("File").icon(Icon::DocumentAdd),
            Command::new("file.save", "Save").category("File").shortcut("Ctrl+S").icon(Icon::Save),
            Command::new("edit.add", "Add object").category("Edit").icon(Icon::Add),
            Command::new("edit.delete", "Delete selection").category("Edit").shortcut("Del").icon(Icon::TrashCan),
            Command::new("view.dark", "Dark theme").category("View").icon(Icon::Asleep),
            Command::new("view.light", "Light theme").category("View").icon(Icon::Light),
            Command::new("help.about", "About").category("Help"),
        ];
        if let Some(id) = self.palette.show(&ctx, &cmds) {
            action = Some(Box::leak(id.into_boxed_str()));
        }
        if let Some(a) = action {
            self.run(&ctx, a);
        }
        if self.show_about {
            let out = Modal::new("about").title("About Workbench").size(ModalSize::Xs).primary("Close").show(&ctx, |ui| {
                text::body(ui, "Built with carbon-egui: IBM Carbon for egui + egui_dock + wgpu.");
            });
            if out.should_close() {
                self.show_about = false;
            }
        }
        self.toasts.show(&ctx);
    }
}

#[allow(dead_code)]
fn main() -> eframe::Result {
    app::run(AppConfig::new("Carbon Workbench").size(1500.0, 920.0), |_cc| Ok(Box::new(Workbench::new())))
}
