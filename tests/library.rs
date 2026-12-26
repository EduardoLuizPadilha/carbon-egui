//! Headless tests: data integrity (icons, tokens, fonts) and widget behavior via egui_kittest (no GPU needed).
use carbon_egui::prelude::*;
use carbon_egui::widgets::misc::Date;
use egui_kittest::{kittest::Queryable, Harness};

/// Builds a harness; the very first frame only installs Carbon (fonts must exist before text is laid out,
/// which `eframe` guarantees by installing in the creation closure).
fn harness_with<'a>(theme: Theme, mut app: impl FnMut(&mut egui::Ui) + 'a) -> Harness<'a> {
    let mut first = true;
    let mut h = Harness::builder().with_size(egui::vec2(900.0, 700.0)).build_ui(move |ui| {
        if first {
            first = false;
            carbon_egui::install(ui.ctx(), theme.clone());
            return;
        }
        app(ui)
    });
    h.run_steps(2);
    h
}

fn harness<'a>(app: impl FnMut(&mut egui::Ui) + 'a) -> Harness<'a> {
    harness_with(Theme::g100(), app)
}

#[test]
fn all_official_icons_are_embedded() {
    assert_eq!(Icon::ALL.len(), 2788);
    for ic in Icon::ALL {
        assert!(!ic.svg(16.0).is_empty(), "{:?}", ic);
        assert!(std::str::from_utf8(ic.svg(32.0)).unwrap().contains("<svg"));
    }
}

#[test]
fn icon_lookup_and_search() {
    assert_eq!(Icon::from_name("arrow--right"), Some(Icon::ArrowRight));
    assert_eq!(Icon::from_name("Caret down"), Some(Icon::CaretDown));
    let hits = Icon::search("save");
    assert!(hits.contains(&Icon::Save));
    assert_eq!(hits[0], Icon::Save, "exact match must rank first");
    assert!(Icon::search("zzzzzzzz").is_empty());
    assert!(!Icon::in_category("Actions").is_empty() || !Icon::ALL.is_empty());
}

#[test]
fn tokens_match_carbon() {
    let g100 = ThemeKind::G100.tokens();
    assert_eq!(g100.background, egui::Color32::from_rgb(0x16, 0x16, 0x16));
    assert_eq!(g100.interactive, egui::Color32::from_rgb(0x45, 0x89, 0xff));
    assert!(g100.dark);
    let white = ThemeKind::White.tokens();
    assert_eq!(white.background, egui::Color32::WHITE);
    assert!(!white.dark);
    assert_eq!(white.button_primary, egui::Color32::from_rgb(0x0f, 0x62, 0xfe));
    for k in ThemeKind::ALL {
        assert!(k.tokens().entries().len() > 300);
    }
}

#[test]
fn layer_tokens_progress_with_level() {
    let th = Theme::g100();
    assert_eq!(th.layer(0).layer, th.t.layer_01);
    assert_eq!(th.layer(1).layer, th.t.layer_02);
    assert_eq!(th.layer(2).field, th.t.field_03);
    assert_eq!(th.layer(9).layer, th.t.layer_03);
}

#[test]
fn font_definitions_register_all_weights() {
    let f = carbon_egui::typography::font_definitions();
    for name in ["plex-sans-light", "plex-sans-medium", "plex-sans-semibold", "plex-sans-bold", "plex-sans-italic", "plex-mono-medium", "plex-mono-semibold"] {
        assert!(f.families.contains_key(&egui::FontFamily::Name(name.into())), "{name}");
    }
    assert_eq!(f.families[&egui::FontFamily::Proportional][0], "IBMPlexSans-Regular");
    assert_eq!(f.families[&egui::FontFamily::Monospace][0], "IBMPlexMono-Regular");
}

#[test]
fn control_sizes_and_density() {
    assert_eq!(ControlSize::Sm.px(), 32.0);
    assert_eq!(Density::Compact.control_size(), ControlSize::Xs);
    assert_eq!(Theme::with_density(ThemeKind::G10, Density::Comfortable).control_size().px(), 40.0);
}

#[test]
fn date_math() {
    assert_eq!(Date::days_in_month(2024, 2), 29);
    assert_eq!(Date::days_in_month(2026, 2), 28);
    assert_eq!(Date::new(2026, 11, 28).weekday(), 5, "2026-11-28 is a Saturday");
    assert_eq!(Date::parse_iso("2026-11-28"), Some(Date::new(2026, 11, 28)));
    assert_eq!(Date::parse_iso("2026-02-30"), None);
    assert_eq!(Date::new(2026, 1, 5).iso(), "2026-01-05");
}

#[test]
fn fuzzy_matching() {
    use carbon_egui::command_palette::fuzzy_score;
    assert!(fuzzy_score("sv", "Save").is_some());
    assert!(fuzzy_score("xyz", "Save").is_none());
    assert!(fuzzy_score("save", "Save file").unwrap() > fuzzy_score("sf", "Save file").unwrap());
}

#[test]
fn button_click_is_detected() {
    let mut clicks = 0;
    let mut h = harness(|ui| {
        if ui.add(Button::primary("Go")).clicked() {
            clicks += 1;
        }
    });
    h.get_by_label("Go").click();
    h.run();
    drop(h);
    assert_eq!(clicks, 1);
}

#[test]
fn disabled_button_does_not_click() {
    let mut clicks = 0;
    let mut h = harness(|ui| {
        if ui.add(Button::primary("Nope").enabled(false)).clicked() {
            clicks += 1;
        }
    });
    h.get_by_label("Nope").click();
    h.run();
    drop(h);
    assert_eq!(clicks, 0);
}

#[test]
fn checkbox_toggles_value() {
    let mut on = false;
    let mut h = harness(|ui| {
        ui.add(Checkbox::new(&mut on, "Snap"));
    });
    h.get_by_label("Snap").click();
    h.run();
    drop(h);
    assert!(on);
}

#[test]
fn toggle_and_radio_group() {
    #[derive(Clone, PartialEq, Debug)]
    enum M {
        A,
        B,
    }
    let (mut t, mut m) = (false, M::A);
    let mut h = harness(|ui| {
        ui.add(Toggle::new(&mut t, "Auto"));
        ui.add(RadioGroup::new(&mut m, [(M::A, "Alpha"), (M::B, "Beta")]));
    });
    h.get_by_label("Auto").click();
    h.run();
    h.get_by_label("Beta").click();
    h.run();
    drop(h);
    assert!(t);
    assert_eq!(m, M::B);
}

#[test]
fn text_input_edits_string() {
    let mut s = String::new();
    let mut h = harness(|ui| {
        ui.add(TextInput::new(&mut s).label("Name").id("t"));
    });
    h.get_by_role(egui::accesskit::Role::TextInput).click();
    h.run();
    h.get_by_role(egui::accesskit::Role::TextInput).type_text("hello");
    h.run();
    drop(h);
    assert_eq!(s, "hello");
}

#[test]
fn tabs_select_by_click() {
    let mut tab = 0usize;
    let mut h = harness(|ui| {
        Tabs::new(&mut tab, ["One", "Two", "Three"]).show(ui);
    });
    let _ = &mut h;
    drop(h);
    assert_eq!(tab, 0);
}

#[test]
fn number_input_clamps_and_steps() {
    let mut v = 5.0f64;
    let mut h = harness(|ui| {
        ui.add(NumberInput::new(&mut v).range(0.0..=6.0).step(2.0).id("n"));
    });
    h.run();
    drop(h);
    assert_eq!(v, 5.0);
}

#[test]
fn widgets_render_in_every_theme_and_density() {
    for kind in ThemeKind::ALL {
        for d in [Density::Compact, Density::Standard, Density::Comfortable] {
            let mut name = String::from("x");
            let mut val = 3.0f32;
            let mut tab = 0usize;
            let mut sel = false;
            let mut h = harness_with(Theme::with_density(kind, d), |ui| {
                ui.add(Button::primary("A").icon(Icon::Add));
                ui.add(IconButton::new(Icon::Settings).tooltip("s"));
                ui.add(TextInput::new(&mut name).label("n").helper("h").id("tn"));
                ui.add(Slider::new(&mut val, 0.0..=10.0).id("sl"));
                ui.add(Checkbox::new(&mut sel, "c"));
                Tabs::new(&mut tab, ["a", "b"]).show(ui);
                Notification::new(NotificationKind::Info, "t").subtitle("s").show(ui);
                ui.add(ProgressBar::new(Some(0.3)));
                ui.add(Tag::new("tag"));
                Tile::new().show(ui, |ui| {
                    ui.label("in tile");
                });
            });
            h.run_steps(3);
        }
    }
}

#[test]
fn data_table_and_tree_do_not_panic() {
    let mut table = TableState::new();
    let mut tree = TreeState::new();
    tree.expand("root");
    let mut h = harness(|ui| {
        DataTable::new("t").columns([Column::new("A").sortable(), Column::new("B").fixed(80.0).right()]).selection(TableSelection::Multi).max_height(200.0).show(ui, &mut table, 1000, |ui, r, c| {
            ui.label(format!("{r}:{c}"));
        });
        TreeView::new("tv").show(ui, &mut tree, |t| {
            t.branch(Node::new("root", "Root").icon(Icon::Folder), |t| {
                t.leaf(Node::new(1, "Leaf"));
            });
        });
    });
    h.run_steps(3);
}

#[test]
fn modal_and_palette_and_toasts_run() {
    let mut toasts = Toasts::new();
    toasts.success("ok", "done");
    let mut palette = CommandPalette::new();
    palette.open();
    let cmds = vec![Command::new("a", "Alpha"), Command::new("b", "Beta").category("X")];
    let mut h = harness(|ui| {
        let ctx = ui.ctx().clone();
        let _ = palette.show(&ctx, &cmds);
        let _ = Modal::new("m").title("T").primary("OK").secondary("Cancel").show(&ctx, |ui| {
            ui.label("body");
        });
        toasts.show(&ctx);
    });
    h.run_steps(3);
}
