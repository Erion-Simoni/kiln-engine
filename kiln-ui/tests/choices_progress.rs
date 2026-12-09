use kiln_core::{ui::*, Project};
use kiln_ui::authored::{UiFonts, UiInput, UiRuntime, UiValue, UiViewport};
fn option(id: &str, enabled: bool) -> UiOption {
    UiOption {
        id: id.into(),
        text: id.into(),
        enabled,
    }
}
fn doc() -> UiDocument {
    let dropdown = UiWidget {
        id: "item".into(),
        kind: UiKind::Dropdown,
        text: "Select".into(),
        font_size: 12.0,
        dropdown: UiDropdown {
            selected: "a".into(),
            options: vec![option("a", true), option("b", false), option("c", true)],
        },
        layout: UiLayout {
            offset: [20.0, 20.0],
            size: [200.0, 30.0],
            ..Default::default()
        },
        ..Default::default()
    };
    let button = UiWidget {
        id: "behind".into(),
        layout: UiLayout {
            offset: [20.0, 50.0],
            size: [200.0, 140.0],
            ..Default::default()
        },
        ..Default::default()
    };
    let progress = UiWidget {
        id: "health".into(),
        kind: UiKind::Progress,
        progress: UiProgress {
            minimum: 0.0,
            maximum: 100.0,
            value: 40.0,
        },
        layout: UiLayout {
            offset: [20.0, 200.0],
            size: [200.0, 20.0],
            ..Default::default()
        },
        ..Default::default()
    };
    let mut doc = UiDocument {
        reference_size: [320.0, 240.0],
        initial_screen: "menu".into(),
        ..Default::default()
    };
    doc.screens.insert(
        "menu".into(),
        UiScreen {
            default_focus: "item".into(),
            pause_game: false,
            modal: false,
            widgets: vec![dropdown, button, progress],
            ..Default::default()
        },
    );
    doc
}
fn runtime() -> UiRuntime {
    UiRuntime::new(&doc(), "main").unwrap()
}
fn input(ui: &mut UiRuntime, i: UiInput) -> Vec<kiln_ui::authored::UiEvent> {
    ui.update(i, [320.0, 240.0]).unwrap()
}
fn key(ui: &mut UiRuntime, key: &str) -> Vec<kiln_ui::authored::UiEvent> {
    input(
        ui,
        UiInput {
            pressed_keys: vec![key.into()],
            ..Default::default()
        },
    )
}
fn click(ui: &mut UiRuntime, x: f32, y: f32) -> Vec<kiln_ui::authored::UiEvent> {
    input(
        ui,
        UiInput {
            pointer: Some([x, y]),
            pointer_events: vec![(Some([x, y]), true), (Some([x, y]), false)],
            ..Default::default()
        },
    )
}
#[test]
fn model_roundtrips_and_refuses_bad_options_ranges_actions_and_budgets() {
    let mut p = Project {
        ui: doc(),
        ..Default::default()
    };
    let parsed = Project::from_toml(&p.to_toml().unwrap()).unwrap();
    assert_eq!(parsed.ui, p.ui);
    for bad in [f64::NAN, f64::INFINITY, -1.0, 101.0] {
        let mut d = doc();
        d.screens.get_mut("menu").unwrap().widgets[2].progress.value = bad;
        assert!(d.validate().is_err());
    }
    for field in [
        "duplicate",
        "missing",
        "length",
        "count",
        "action",
        "budget",
    ] {
        let mut d = doc();
        let w = &mut d.screens.get_mut("menu").unwrap().widgets[0];
        match field {
            "duplicate" => w.dropdown.options[1].id = "a".into(),
            "missing" => w.dropdown.selected = "absent".into(),
            "length" => w.dropdown.options[0].id = "x".repeat(129),
            "count" => w.dropdown.options = (0..9).map(|i| option(&i.to_string(), true)).collect(),
            "action" => w.action = UiAction::Close,
            _ => {
                for o in &mut w.dropdown.options {
                    o.text = "a".repeat(256);
                }
            }
        }
        assert!(d.validate().is_err(), "{field}");
    }
    p.ui.screens.get_mut("menu").unwrap().default_focus = "health".into();
    assert!(p.ui.validate().is_err());
}
#[test]
fn typed_setters_are_atomic_unsnapped_and_options_preserve_or_clear_stable_ids() {
    let mut ui = runtime();
    assert!(ui.set_value("health", UiValue::Number(43.125)));
    assert_eq!(ui.value("health"), Some(UiValue::Number(43.125)));
    assert!(!ui.set_value("health", UiValue::Boolean(true)));
    assert!(!ui.set_value("health", UiValue::Number(f64::NAN)));
    assert!(ui.set_value("item", UiValue::Text("b".into())));
    assert_eq!(ui.value("item"), Some(UiValue::Text("b".into())));
    assert!(!ui.set_value("item", UiValue::Text("absent".into())));
    assert!(input(&mut ui, UiInput::default()).is_empty());
    key(&mut ui, "Enter");
    assert_eq!(ui.open_dropdown_widget(), Some("item"));
    let before = ui.snapshot();
    assert!(!ui.set_options("item", vec![option("b", true), option("b", true)]));
    assert_eq!(ui.snapshot(), before);
    assert_eq!(ui.open_dropdown_widget(), Some("item"));
    assert!(ui.set_options("item", vec![option("b", true), option("d", true)]));
    assert_eq!(ui.open_dropdown_widget(), None);
    assert_eq!(ui.value("item"), Some(UiValue::Text("b".into())));
    assert!(ui.set_options("item", vec![option("d", true)]));
    assert_eq!(ui.value("item"), Some(UiValue::Text(String::new())));
    assert!(ui.set_options("item", vec![]));
    key(&mut ui, "Enter");
    assert_eq!(ui.open_dropdown_widget(), None);
}
#[test]
fn keyboard_selection_skips_disabled_options_and_popup_cancel_does_not_close_screen() {
    let mut ui = runtime();
    let events = key(&mut ui, "ArrowRight");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].value, Some(UiValue::Text("c".into())));
    assert!(key(&mut ui, "ArrowRight").is_empty());
    key(&mut ui, "Home");
    assert_eq!(ui.value("item"), Some(UiValue::Text("a".into())));
    key(&mut ui, "Enter");
    assert!(ui.captures_input());
    key(&mut ui, "ArrowDown");
    assert_eq!(ui.value("item"), Some(UiValue::Text("a".into())));
    key(&mut ui, "Escape");
    assert_eq!(ui.active_screen(), "menu");
    assert_eq!(ui.value("item"), Some(UiValue::Text("a".into())));
    key(&mut ui, "Enter");
    key(&mut ui, "End");
    let events = key(&mut ui, "GamepadAccept");
    assert_eq!(events[0].value, Some(UiValue::Text("c".into())));
    assert_eq!(ui.open_dropdown_widget(), None);
    input(&mut ui, UiInput::default());
    assert!(!ui.captures_input());
    key(&mut ui, "Enter");
    key(&mut ui, "Tab");
    assert_eq!(ui.focused(), Some("behind"));
}
#[test]
fn held_opener_accept_and_cancel_cannot_leak_to_gameplay_until_release() {
    let mut ui = runtime();
    let accept = UiInput {
        accept: true,
        ..Default::default()
    };
    input(&mut ui, accept.clone());
    assert_eq!(ui.open_dropdown_widget(), Some("item"));
    input(&mut ui, accept.clone());
    assert_eq!(ui.open_dropdown_widget(), Some("item"));
    input(&mut ui, UiInput::default());
    input(&mut ui, accept.clone());
    assert_eq!(ui.open_dropdown_widget(), None);
    assert!(ui.captures_input());
    input(&mut ui, accept);
    assert!(ui.captures_input());
    input(&mut ui, UiInput::default());
    assert!(!ui.captures_input());
}
#[test]
fn popup_hits_override_ordinary_paint_order_and_outside_click_is_consumed() {
    let mut ui = runtime();
    click(&mut ui, 100.0, 30.0);
    assert_eq!(ui.open_dropdown_widget(), Some("item"));
    assert!(click(&mut ui, 100.0, 95.0).is_empty());
    assert_eq!(ui.open_dropdown_widget(), Some("item"));
    assert!(!ui.clicked("behind"));
    let events = click(&mut ui, 100.0, 125.0);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].widget, "item");
    assert_eq!(events[0].value, Some(UiValue::Text("c".into())));
    assert!(!ui.clicked("behind"));
    click(&mut ui, 100.0, 30.0);
    assert!(click(&mut ui, 100.0, 180.0).is_empty());
    assert_eq!(ui.open_dropdown_widget(), None);
    assert!(!ui.clicked("behind"));
}
#[test]
fn popup_is_viewport_bounded_above_ancestors_and_resets_on_hide_disable_focus_and_load() {
    let mut d = doc();
    d.screens.get_mut("menu").unwrap().widgets[0].layout.offset = [300.0, 220.0];
    let mut ui = UiRuntime::new(&d, "main").unwrap();
    key(&mut ui, "Enter");
    let viewport = UiViewport::new([0.0, 0.0, 320.0, 240.0], [320.0, 240.0]);
    let quads = ui.draw(&UiFonts::default(), viewport);
    assert!(!quads.is_empty());
    assert!(quads.len() < MAX_UI_QUADS);
    for q in quads {
        let i = q.instance;
        assert!(i.position[0] - i.size[0] / 2.0 >= -0.001);
        assert!(i.position[0] + i.size[0] / 2.0 <= 320.001);
        assert!(i.position[1] + i.size[1] / 2.0 <= 240.001);
    }
    ui.reset_input();
    assert_eq!(ui.open_dropdown_widget(), None);
    let mut ui = runtime();
    key(&mut ui, "Enter");
    ui.set_flag("item", false, false);
    assert_eq!(ui.open_dropdown_widget(), None);
    ui.set_flag("item", true, false);
    key(&mut ui, "ArrowUp");
    key(&mut ui, "Enter");
    ui.set_flag("item", false, true);
    assert_eq!(ui.open_dropdown_widget(), None);
}
#[test]
fn snapshots_keep_dynamic_options_and_values_but_never_open_state_and_restore_atomically() {
    let mut ui = runtime();
    ui.set_options("item", vec![option("new", true)]);
    ui.set_value("item", UiValue::Text("new".into()));
    ui.set_value("health", UiValue::Number(60.0));
    key(&mut ui, "Enter");
    let saved = ui.snapshot();
    let mut restored = runtime();
    restored.restore_snapshot(&saved).unwrap();
    assert_eq!(restored.value("item"), Some(UiValue::Text("new".into())));
    assert_eq!(restored.value("health"), Some(UiValue::Number(60.0)));
    assert_eq!(restored.open_dropdown_widget(), None);
    let before = restored.snapshot();
    let mut invalid = saved.clone();
    invalid.widgets.get_mut("menu").unwrap()[0].dropdown_selected = Some("missing".into());
    assert!(restored.restore_snapshot(&invalid).is_err());
    assert_eq!(restored.snapshot(), before);
    let mut legacy = saved.clone();
    for w in legacy.widgets.get_mut("menu").unwrap() {
        w.progress_value = None;
        w.dropdown_options = None;
        w.dropdown_selected = None;
    }
    let mut old = runtime();
    old.restore_snapshot(&legacy).unwrap();
    assert_eq!(old.value("item"), Some(UiValue::Text("a".into())));
    assert_eq!(old.value("health"), Some(UiValue::Number(40.0)));
}
#[test]
fn progress_fill_is_exact_and_never_receives_focus_or_input_events() {
    let mut ui = runtime();
    assert!(ui.set_value("health", UiValue::Number(50.0)));
    let quads = ui.draw(
        &UiFonts::default(),
        UiViewport::new([0.0, 0.0, 320.0, 240.0], [320.0, 240.0]),
    );
    assert!(quads
        .iter()
        .any(|q| q.instance.position == [70.0, 210.0] && q.instance.size == [100.0, 20.0]));
    assert!(click(&mut ui, 100.0, 210.0).is_empty());
    assert_ne!(ui.focused(), Some("health"));
}

#[cfg(feature = "fonts")]
#[test]
fn custom_font_bakes_authored_option_characters_and_popup_uses_the_same_atlas() {
    let mut d = doc();
    d.fonts.insert(
        "choice".into(),
        UiFont {
            path: "font.ttf".into(),
            extra_chars: String::new(),
        },
    );
    d.screens.get_mut("menu").unwrap().widgets[0].font = "choice".into();
    d.screens.get_mut("menu").unwrap().widgets[0]
        .dropdown
        .options[0]
        .text = "Çelës".into();
    let (fonts, errors) = UiFonts::load(
        &d,
        |_| {
            Ok(
                include_bytes!("../../samples/ui2d_editor/assets/fonts/KilnSampleSans.ttf")
                    .to_vec(),
            )
        },
        |_, _, _| kiln_render::TextureId(73),
    );
    assert!(errors.is_empty(), "{errors:?}");
    assert!(fonts.fonts["choice"].glyphs.contains_key(&'Ç'));
    assert!(fonts.fonts["choice"].glyphs.contains_key(&'ë'));
    let mut ui = UiRuntime::new(&d, "main").unwrap();
    key(&mut ui, "Enter");
    let quads = ui.draw(
        &fonts,
        UiViewport::new([0.0, 0.0, 320.0, 240.0], [320.0, 240.0]),
    );
    assert!(quads
        .iter()
        .any(|q| q.texture == kiln_render::TextureId(73)));
}

#[test]
fn invalid_viewports_refuse_without_mutating_values_or_transient_popup() {
    let mut ui = runtime();
    key(&mut ui, "Enter");
    let before = ui.snapshot();
    for size in [[f32::NAN, 240.0], [320.0, 0.0], [f32::INFINITY, 240.0]] {
        assert!(ui.update(UiInput::default(), size).is_err());
        assert_eq!(ui.snapshot(), before);
        assert_eq!(ui.open_dropdown_widget(), Some("item"));
    }
}
