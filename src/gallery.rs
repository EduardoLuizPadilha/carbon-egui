//! Component gallery: every Carbon widget in every state. Run: `cargo run --release --example gallery`.
//! The source is the best living reference for how to use each widget.
#![allow(dead_code)]
use crate::app::{self, AppConfig};
use crate::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Solid,
    Wire,
    Shaded,
}

pub struct Gallery {
    page: usize,
    nav_expanded: bool,
    theme: ThemeKind,
    density: Density,
    // state
    name: String,
    query: String,
    password: String,
    notes: String,
    number: f64,
    int: i32,
    slider: f32,
    lo: f64,
    hi: f64,
    checks: [bool; 3],
    mode: Mode,
    toggle: bool,
    toggle2: bool,
    dd: usize,
    dd_mode: Mode,
    multi: Vec<usize>,
    tab: usize,
    tab2: usize,
    switcher: usize,
    vec3: [f32; 3],
    color: [f32; 4],
    tool: usize,
    date: Date,
    progress: f32,
    step: usize,
    table: TableState,
    rows: Vec<(String, f64, String)>,
    tree: TreeState,
    page_no: usize,
    page_size: usize,
    toasts: Toasts,
    modal: bool,
    palette: CommandPalette,
    logs: Vec<LogEntry>,
    log_filter: LogFilter,
    icon_query: String,
    tile_sel: bool,
    tags: Vec<String>,
}

impl Gallery {
    /// Creates the gallery app (call `carbon_egui::install` first, or use [`run`]).
    pub fn new() -> Self {
        let rows = (0..200).map(|i| (format!("Part {:03}", i), (i as f64 * 1.37) % 50.0, ["Steel", "Aluminium", "Titanium"][i % 3].to_string())).collect();
        let mut tree = TreeState::new();
        tree.expand("root");
        tree.expand("asm");
        Self {
            page: 1,
            nav_expanded: true,
            theme: ThemeKind::G100,
            density: Density::Standard,
            name: "Bracket v2".into(),
            query: String::new(),
            password: "secret".into(),
            notes: "Multi-line\nnotes".into(),
            number: 12.5,
            int: 4,
            slider: 45.0,
            lo: 20.0,
            hi: 70.0,
            checks: [true, false, false],
            mode: Mode::Solid,
            toggle: true,
            toggle2: false,
            dd: 1,
            dd_mode: Mode::Shaded,
            multi: vec![0, 2],
            tab: 0,
            tab2: 1,
            switcher: 0,
            vec3: [1.0, 2.5, -3.0],
            color: [0.06, 0.38, 1.0, 1.0],
            tool: 0,
            date: Date::new(2026, 11, 25),
            progress: 0.42,
            step: 1,
            table: TableState::new(),
            rows,
            tree,
            page_no: 0,
            page_size: 10,
            toasts: Toasts::new(),
            modal: false,
            palette: CommandPalette::new(),
            logs: (0..400).map(|i| LogEntry::new([LogLevel::Info, LogLevel::Debug, LogLevel::Warn, LogLevel::Error][i % 4], format!("Message number {i} from the solver")).time(format!("12:{:02}:{:02}", i / 60 % 60, i % 60)).source("solver")).collect(),
            log_filter: LogFilter::default(),
            icon_query: "save".into(),
            tile_sel: false,
            tags: vec!["Steel".into(), "Welded".into(), "Rev B".into()],
        }
    }
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(24.0);
    text::heading(ui, title);
    ui.add_space(8.0);
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.palette.handle_shortcut(&ctx);
        shell::Header::new("Carbon", "egui Gallery").show(
            ui,
            |ui| {
                ui.label(egui::RichText::new("Ctrl+K command palette").size(12.0).color(egui::Color32::GRAY));
            },
            |ui| {
                if shell::header_action(ui, Icon::Notification, "Notifications").clicked() {
                    self.toasts.info("Notification", "You pressed the bell.");
                }
                if shell::header_action(ui, Icon::Search, "Command palette").clicked() {
                    self.palette.open();
                }
            },
        );
        StatusBar::show(
            ui,
            |ui| {
                shell::status_item(ui, Some(Icon::CheckmarkFilled), "Ready");
                shell::status_item(ui, None, "Theme: ".to_owned().as_str());
            },
            |ui| {
                shell::status_item(ui, None, self.theme.label());
            },
        );
        let nav = vec![
            NavEntry::heading("Components"),
            NavEntry::item(Icon::CheckboxChecked, "Inputs"),
            NavEntry::item(Icon::Menu, "Selection & Menus"),
            NavEntry::item(Icon::Table, "Data"),
            NavEntry::item(Icon::Chat, "Feedback"),
            NavEntry::item(Icon::Layers, "Layout & Nav"),
            NavEntry::divider(),
            NavEntry::heading("Professional"),
            NavEntry::item(Icon::Settings, "Inspector"),
            NavEntry::item(Icon::Image, "Icons"),
        ];
        SideNav::new("nav", &nav, &mut self.page, &mut self.nav_expanded).show(ui);
        shell::central(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.set_max_width(980.0);
                ui.add_space(16.0);
                egui::Frame::new().inner_margin(egui::Margin::symmetric(32, 0)).show(ui, |ui| {
                    ui.set_max_width(940.0);
                    ui.horizontal(|ui| {
                        text::display(ui, "Carbon for egui");
                    });
                    ui.horizontal(|ui| {
                        ui.add(ContentSwitcher::new(&mut self.switcher, ["Gray 100", "Gray 90", "Gray 10", "White"]).width(380.0));
                        let kinds = [ThemeKind::G100, ThemeKind::G90, ThemeKind::G10, ThemeKind::White];
                        if kinds[self.switcher] != self.theme {
                            self.theme = kinds[self.switcher];
                            ctx.set_carbon_theme(Theme::with_density(self.theme, self.density));
                        }
                        let mut d = match self.density { Density::Compact => 0, Density::Standard => 1, Density::Comfortable => 2 };
                        if ui.add(Dropdown::from_labels("density", &mut d, ["Compact 24", "Standard 32", "Comfortable 40"]).width(180.0)).changed() {
                            self.density = [Density::Compact, Density::Standard, Density::Comfortable][d];
                            ctx.set_carbon_theme(Theme::with_density(self.theme, self.density));
                        }
                    });
                    match self.page {
                        1 => self.inputs(ui),
                        2 => self.selection(ui),
                        3 => self.data(ui),
                        4 => self.feedback(ui, &ctx),
                        5 => self.layout(ui),
                        8 => self.inspector(ui),
                        9 => self.icons(ui),
                        _ => self.inputs(ui),
                    }
                });
            });
        });
        let cmds = vec![
            Command::new("theme.dark", "Switch to Gray 100").category("View").icon(Icon::Asleep),
            Command::new("theme.light", "Switch to White").category("View").icon(Icon::Light),
            Command::new("toast", "Show toast").category("Debug").shortcut("Ctrl+T"),
            Command::new("modal", "Open modal").category("Debug"),
        ];
        if let Some(id) = self.palette.show(&ctx, &cmds) {
            match id.as_str() {
                "theme.dark" => { self.theme = ThemeKind::G100; self.switcher = 0; ctx.set_carbon_theme(Theme::with_density(self.theme, self.density)); }
                "theme.light" => { self.theme = ThemeKind::White; self.switcher = 3; ctx.set_carbon_theme(Theme::with_density(self.theme, self.density)); }
                "toast" => self.toasts.success("Done", "Toast from the palette"),
                "modal" => self.modal = true,
                _ => {}
            }
        }
        if self.modal {
            let out = Modal::new("demo").label("Confirm").title("Delete 3 parts?").danger().primary("Delete").secondary("Cancel").show(&ctx, |ui| {
                text::body(ui, "This action cannot be undone. The parts will be removed from every assembly that references them.");
            });
            if out.primary {
                self.toasts.error("Deleted", "3 parts removed");
            }
            if out.should_close() {
                self.modal = false;
            }
        }
        self.toasts.show(&ctx);
    }
}

impl Gallery {
    fn inputs(&mut self, ui: &mut egui::Ui) {
        section(ui, "Buttons");
        ui.horizontal_wrapped(|ui| {
            ui.add(Button::primary("Primary").icon(Icon::Add));
            ui.add(Button::secondary("Secondary"));
            ui.add(Button::tertiary("Tertiary"));
            ui.add(Button::ghost("Ghost").icon(Icon::ArrowRight));
            ui.add(Button::danger("Danger").icon(Icon::TrashCan));
            ui.add(Button::primary("Disabled").enabled(false));
            ui.add(Button::tertiary("Danger outline").kind(ButtonKind::DangerTertiary));
        });
        ui.horizontal(|ui| {
            for s in [ControlSize::Xs, ControlSize::Sm, ControlSize::Md, ControlSize::Lg] {
                ui.add(Button::primary(format!("Size {}", s.name())).size(s));
            }
        });
        ui.horizontal(|ui| {
            ui.add(IconButton::new(Icon::Settings).tooltip("Settings"));
            ui.add(IconButton::new(Icon::Edit).tooltip("Edit").selected(true));
            ui.add(IconButton::new(Icon::Add).kind(ButtonKind::Primary).tooltip("Add"));
            ui.add(IconButton::new(Icon::Notification).badge(true).tooltip("Alerts"));
            ui.add(IconButton::new(Icon::TrashCan).kind(ButtonKind::DangerGhost).tooltip("Delete"));
            ui.add(Link::new("Carbon design system").href("https://carbondesignsystem.com").icon(Icon::Launch));
        });
        section(ui, "Text inputs");
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.add(TextInput::new(&mut self.name).label("Name").helper("Shown in the title bar").width(280.0));
                ui.add_space(8.0);
                ui.add(TextInput::new(&mut self.password).label("Password").password().width(280.0));
                ui.add_space(8.0);
                let mut bad = String::from("abc");
                ui.add(TextInput::new(&mut bad).label("Invalid").invalid("Must be at least 6 characters").width(280.0).id("bad"));
            });
            ui.vertical(|ui| {
                ui.add(TextInput::new(&mut self.query).search().width(280.0));
                ui.add_space(8.0);
                ui.add(TextInput::new(&mut self.notes).label("Notes").multiline(3).width(280.0));
                ui.add_space(8.0);
                let mut ro = String::from("read only value");
                ui.add(TextInput::new(&mut ro).label("Read only").read_only(true).width(280.0).id("ro"));
            });
            ui.vertical(|ui| {
                ui.add(NumberInput::new(&mut self.number).label("Radius").range(0.0..=100.0).step(0.5).suffix(" mm").width(200.0));
                ui.add_space(8.0);
                ui.add(NumberInput::new(&mut self.int).label("Count").range(0..=20).width(200.0));
                ui.add_space(8.0);
                ui.add(Slider::new(&mut self.slider, 0.0..=100.0).label("Opacity").suffix("%").width(300.0));
                ui.add_space(8.0);
                ui.add(RangeSlider::new(&mut self.lo, &mut self.hi, 0.0..=100.0).label("Range").width(300.0));
            });
        });
    }

    fn selection(&mut self, ui: &mut egui::Ui) {
        section(ui, "Checkbox, radio, toggle");
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.add(Checkbox::new(&mut self.checks[0], "Snap to grid"));
                ui.add(Checkbox::new(&mut self.checks[1], "Show dimensions"));
                let mut mixed = true;
                ui.add(Checkbox::new(&mut mixed, "Indeterminate").indeterminate(true));
                let mut off = true;
                ui.add(Checkbox::new(&mut off, "Disabled").enabled(false));
            });
            ui.add_space(32.0);
            ui.vertical(|ui| {
                ui.add(RadioGroup::new(&mut self.mode, [(Mode::Solid, "Solid"), (Mode::Wire, "Wireframe"), (Mode::Shaded, "Shaded")]).legend("Display mode"));
            });
            ui.add_space(32.0);
            ui.vertical(|ui| {
                ui.add(Toggle::new(&mut self.toggle, "Auto-save").state_labels("On", "Off"));
                ui.add(Toggle::new(&mut self.toggle2, "Compact").small(true));
            });
        });
        section(ui, "Dropdowns");
        ui.horizontal_top(|ui| {
            ui.add(Dropdown::new("mode", &mut self.dd_mode, [(Mode::Solid, "Solid"), (Mode::Wire, "Wireframe"), (Mode::Shaded, "Shaded")]).label("Dropdown").width(220.0));
            ui.add(Dropdown::from_labels("units", &mut self.dd, (0..30).map(|i| format!("Option {i}"))).label("Searchable").searchable().width(220.0));
            ui.add(MultiSelect::new("layers", &mut self.multi, [(0, "Base"), (1, "Dimensions"), (2, "Annotations"), (3, "Hidden")]).label("Multi-select").width(220.0));
        });
        section(ui, "Tags & status");
        ui.horizontal_wrapped(|ui| {
            for k in TagKind::ALL {
                ui.add(Tag::new(format!("{k:?}")).kind(k));
            }
        });
        ui.horizontal_wrapped(|ui| {
            let mut remove = None;
            for (i, t) in self.tags.iter().enumerate() {
                if Tag::new(t.clone()).kind(TagKind::Blue).dismissible().show(ui).dismissed {
                    remove = Some(i);
                }
            }
            if let Some(i) = remove {
                self.tags.remove(i);
            }
            ui.add(Tag::new("Operational").kind(TagKind::Teal).clickable());
            ui.add(Tag::new("Small").size(TagSize::Sm));
        });
        ui.horizontal(|ui| {
            for (k, l) in [(StatusKind::Success, "Passed"), (StatusKind::Error, "Failed"), (StatusKind::Warning, "Warning"), (StatusKind::Info, "Info"), (StatusKind::Running, "Running"), (StatusKind::Pending, "Pending")] {
                ui.add(StatusIndicator::new(k, l));
                ui.add_space(8.0);
            }
            ui.add(Badge::new(7));
        });
        section(ui, "Menus");
        ui.horizontal(|ui| {
            let r = ui.add(Button::tertiary("Right-click me"));
            menu::context(&r, |ui| {
                ui.add(MenuItem::new("Rename").icon(Icon::Edit).shortcut("F2"));
                ui.add(MenuItem::new("Duplicate").icon(Icon::Copy).shortcut("Ctrl+D"));
                ui.add(MenuItem::new("Show grid").checked(self.checks[0]));
                menu::separator(ui);
                ui.add(MenuItem::new("Delete").icon(Icon::TrashCan).danger());
            });
            menu::overflow(ui, |ui| {
                ui.add(MenuItem::new("Export…"));
                ui.add(MenuItem::new("Import…"));
            });
            menu::bar(ui, |ui| {
                menu::menu(ui, "File", |ui| {
                    ui.add(MenuItem::new("New").shortcut("Ctrl+N"));
                    ui.add(MenuItem::new("Open…").shortcut("Ctrl+O"));
                });
                menu::menu(ui, "Edit", |ui| {
                    ui.add(MenuItem::new("Undo").shortcut("Ctrl+Z"));
                });
            });
        });
    }

    fn data(&mut self, ui: &mut egui::Ui) {
        section(ui, "Data table");
        let rows = &self.rows;
        let out = DataTable::new("parts")
            .columns([Column::new("Name").flex(2.0).sortable(), Column::new("Mass (kg)").fixed(140.0).right().sortable(), Column::new("Material").flex(1.0)])
            .selection(TableSelection::Multi)
            .max_height(300.0)
            .context_menu(|ui, row| {
                ui.add(MenuItem::new(format!("Open row {row}")));
                ui.add(MenuItem::new("Delete").danger());
            })
            .show(ui, &mut self.table, rows.len(), |ui, row, col| match col {
                0 => { ui.label(rows[row].0.clone()); }
                1 => { ui.label(format!("{:.2}", rows[row].1)); }
                _ => { ui.add(Tag::new(rows[row].2.clone()).kind(TagKind::Gray).size(TagSize::Sm)); }
            });
        if out.sort_changed {
            if let Some((c, asc)) = self.table.sort {
                self.rows.sort_by(|a, b| {
                    let o = match c { 0 => a.0.cmp(&b.0), 1 => a.1.partial_cmp(&b.1).unwrap(), _ => a.2.cmp(&b.2) };
                    if asc { o } else { o.reverse() }
                });
            }
        }
        ui.add_space(8.0);
        ui.add(Pagination::new(&mut self.page_no, &mut self.page_size, self.rows.len()));
        section(ui, "Tree view");
        let out = TreeView::new("scene").show(ui, &mut self.tree, |t| {
            t.branch(Node::new("root", "Scene").icon(Icon::Folder), |t| {
                t.branch(Node::new("asm", "Assembly 1").icon(Icon::Cube), |t| {
                    t.leaf(Node::new("p1", "Bracket").icon(Icon::Cube));
                    t.leaf(Node::new("p2", "Bolt M8").icon(Icon::Cube).dim(true));
                });
                t.leaf(Node::new("cam", "Camera").icon(Icon::Camera));
                t.leaf(Node::new("light", "Sun").icon(Icon::Light));
            });
        });
        if let Some(k) = out.clicked {
            let _ = k;
        }
    }

    fn feedback(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        section(ui, "Notifications");
        Notification::new(NotificationKind::Info, "Update available").subtitle("Version 2.4 is ready to install.").action("Install").show(ui);
        ui.add_space(8.0);
        Notification::new(NotificationKind::Success, "Export complete").subtitle("12 files written.").show(ui);
        ui.add_space(8.0);
        Notification::new(NotificationKind::Warning, "Low disk space").subtitle("Only 2 GB left on drive C:.").show(ui);
        ui.add_space(8.0);
        Notification::new(NotificationKind::Error, "Solver diverged").subtitle("Residual exceeded tolerance after 200 iterations.").show(ui);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.add(Button::secondary("Show toast")).clicked() {
                self.toasts.success("Saved", "project.cds");
            }
            if ui.add(Button::danger("Open modal")).clicked() {
                self.modal = true;
            }
            if ui.add(Button::tertiary("Command palette")).clicked() {
                self.palette.open();
            }
        });
        section(ui, "Progress & loading");
        self.progress = (self.progress + 0.0015) % 1.0;
        ui.add(ProgressBar::new(Some(self.progress)).label("Meshing").helper("Elements: 128 450").width(480.0));
        ui.add_space(8.0);
        ui.add(ProgressBar::new(None).label("Indeterminate").width(480.0).small());
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add(Spinner::new().size(16.0));
            ui.add(Spinner::new().size(32.0));
            ui.add(Spinner::new().size(64.0));
        });
        ui.add_space(8.0);
        ui.add(Skeleton::text(3));
        ui.add_space(8.0);
        if let Some(i) = ProgressSteps::new(["Import", "Mesh", "Solve", "Report"], self.step).show(ui) {
            self.step = i;
        }
        ui.add_space(8.0);
        ui.add(CodeSnippet::new("cargo add carbon-egui\ncargo run --release"));
    }

    fn layout(&mut self, ui: &mut egui::Ui) {
        section(ui, "Tabs");
        Tabs::new(&mut self.tab, [TabItem::new("Overview").icon(Icon::Dashboard), TabItem::new("Materials"), TabItem::new("History").closable(), TabItem::new("Disabled").disabled()]).show(ui);
        ui.add_space(16.0);
        Tabs::new(&mut self.tab2, ["One", "Two", "Three"]).contained().show(ui);
        section(ui, "Tiles");
        ui.horizontal(|ui| {
            ui.set_height(110.0);
            Tile::new().width(240.0).show(ui, |ui| {
                text::section(ui, "Material");
                text::secondary(ui, "AISI 304 stainless");
                ui.add(TextInput::new(&mut self.name).width(200.0).id("tilefield"));
            });
            let r = Tile::new().clickable().width(240.0).show(ui, |ui| {
                text::section(ui, "Clickable tile");
                text::secondary(ui, "Hover and click me");
            });
            if r.response.clicked() {
                self.toasts.info("Tile", "clicked");
            }
            Tile::new().selectable(&mut self.tile_sel).width(240.0).show(ui, |ui| {
                text::section(ui, "Selectable tile");
                text::secondary(ui, "Click to toggle");
            });
        });
        section(ui, "Sections & breadcrumb");
        Breadcrumb::new(["Projects", "Bracket", "Part 3"]).show(ui);
        ui.add_space(8.0);
        CollapsibleSection::new("sec1", "Panel section").icon(Icon::Settings).show(ui, |ui| {
            text::body(ui, "Body content of the section.");
        });
        CollapsibleSection::new("sec2", "Accordion section").style(SectionStyle::Accordion).show(ui, |ui| {
            text::body(ui, "Flat accordion style.");
        });
        section(ui, "Date picker");
        ui.add(DatePicker::new(&mut self.date).label("Due date"));
        section(ui, "Logs");
        ui.allocate_ui(egui::vec2(ui.available_width(), 240.0), |ui| {
            LogView::new("log", &self.logs).max_height(190.0).show(ui, &mut self.log_filter);
        });
    }

    fn inspector(&mut self, ui: &mut egui::Ui) {
        section(ui, "Inspector");
        ui.set_max_width(420.0);
        CollapsibleSection::new("insp_t", "Transform").icon(Icon::Move).show(ui, |ui| {
            PropertyGrid::new("tr").show(ui, |g| {
                g.row("Name", |ui| { ui.add(TextInput::new(&mut self.name).fill_width().id("insp_name")); });
                g.row("Position", |ui| { ui.add(Vec3Field::new(&mut self.vec3).decimals(2)); });
                g.row("Color", |ui| { ui.add(ColorField::new(&mut self.color)); });
                g.row("Opacity", |ui| { ui.add(Slider::new(&mut self.slider, 0.0..=100.0).width(220.0).id("insp_op")); });
                g.separator();
                g.row("Visible", |ui| { ui.add(Toggle::new(&mut self.toggle, "")); });
                g.row("Mode", |ui| { ui.add(ToolPalette::new(&mut self.tool, [Tool::new(Icon::Cursor1, "Select").shortcut("Q"), Tool::new(Icon::Move, "Move").shortcut("W"), Tool::new(Icon::Rotate, "Rotate").shortcut("E")])); });
            });
        });
    }

    fn icons(&mut self, ui: &mut egui::Ui) {
        section(ui, "Icons (all 2,788 are available)");
        ui.add(TextInput::new(&mut self.icon_query).search().width(320.0).id("iconq"));
        ui.add_space(8.0);
        let found = Icon::search(&self.icon_query);
        text::helper(ui, format!("{} matches", found.len()));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            for ic in found.iter().take(150) {
                ui.add(IconButton::new(*ic).tooltip(format!("Icon::{:?}", ic)).size(ControlSize::Md));
            }
        });
    }
}

impl Gallery {
    /// Selects a page: 1 Inputs, 2 Selection & Menus, 3 Data, 4 Feedback, 5 Layout, 8 Inspector, 9 Icons.
    pub fn set_page(&mut self, page: usize) {
        self.page = page;
    }
    pub fn set_theme(&mut self, ctx: &egui::Context, kind: ThemeKind) {
        self.theme = kind;
        self.switcher = match kind { ThemeKind::G100 => 0, ThemeKind::G90 => 1, ThemeKind::G10 => 2, ThemeKind::White => 3 };
        ctx.set_carbon_theme(Theme::with_density(kind, self.density));
    }
}

impl Default for Gallery {
    fn default() -> Self {
        Self::new()
    }
}

/// Runs the gallery as a standalone window.
pub fn run() -> eframe::Result {
    app::run(AppConfig::new("Carbon egui gallery").size(1360.0, 860.0), |_cc| Ok(Box::new(Gallery::new())))
}
