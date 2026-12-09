use kiln_core::{ui::*, Project};
use kiln_ui::authored::{UiFonts, UiInput, UiRuntime, UiValue, UiViewport};
use std::collections::BTreeMap;

fn widget(id: &str, kind: UiKind, y: f32) -> UiWidget {
    UiWidget {
        id: id.into(),
        kind,
        text: id.into(),
        layout: UiLayout {
            offset: [20.0, y],
            size: [200.0, 40.0],
            ..Default::default()
        },
        ..Default::default()
    }
}
fn document() -> UiDocument {
    let mut slider = widget("volume", UiKind::Slider, 20.0);
    slider.slider.value = 0.5;
    slider.slider.step = 0.25;
    let mut close = widget("close", UiKind::Button, 140.0);
    close.action = UiAction::Close;
    UiDocument {
        initial_screen: "menu".into(),
        screens: BTreeMap::from([(
            "menu".into(),
            UiScreen {
                default_focus: "volume".into(),
                widgets: vec![slider, widget("mute", UiKind::Toggle, 80.0), close],
                ..Default::default()
            },
        )]),
        ..Default::default()
    }
}
fn runtime() -> UiRuntime {
    UiRuntime::new(&document(), "main").unwrap()
}
fn update(ui: &mut UiRuntime, input: UiInput) -> Vec<kiln_ui::authored::UiEvent> {
    ui.update(input, [640.0, 360.0]).unwrap()
}
fn key(ui: &mut UiRuntime, key: &str) -> Vec<kiln_ui::authored::UiEvent> {
    update(
        ui,
        UiInput {
            pressed_keys: vec![key.into()],
            ..Default::default()
        },
    )
}

#[test]
fn authored_values_roundtrip_and_invalid_ranges_actions_focus_or_geometry_refuse() {
    let doc = document();
    doc.validate().unwrap();
    let project = Project {
        ui: doc.clone(),
        ..Default::default()
    };
    let parsed = Project::from_toml(&project.to_toml().unwrap()).unwrap();
    assert_eq!(parsed.ui, doc);
    for bad in [f64::NAN, f64::INFINITY, -1.0, 2.0] {
        let mut candidate = doc.clone();
        candidate.screens.get_mut("menu").unwrap().widgets[0]
            .slider
            .value = bad;
        assert!(candidate.validate().is_err());
    }
    for field in ["bounds", "step", "action"] {
        let mut candidate = doc.clone();
        let w = &mut candidate.screens.get_mut("menu").unwrap().widgets[0];
        match field {
            "bounds" => w.slider.maximum = w.slider.minimum,
            "step" => w.slider.step = 0.0,
            _ => w.action = UiAction::Close,
        }
        assert!(candidate.validate().is_err());
    }
    let mut expensive = doc;
    let screen = expensive.screens.get_mut("menu").unwrap();
    screen.widgets[0].text = "a".repeat(1000);
    assert!(expensive.validate().is_err());
}

#[test]
fn typed_script_setters_snap_preserve_endpoints_and_never_emit_input_events() {
    let mut ui = runtime();
    assert!(ui.set_value("volume", UiValue::Number(0.61)));
    assert_eq!(ui.value("volume"), Some(UiValue::Number(0.5)));
    for invalid in [
        UiValue::Boolean(true),
        UiValue::Number(-1.0),
        UiValue::Number(2.0),
        UiValue::Number(f64::NAN),
    ] {
        assert!(!ui.set_value("volume", invalid));
    }
    assert!(ui.set_value("volume", UiValue::Number(1.0)));
    assert_eq!(ui.value("volume"), Some(UiValue::Number(1.0)));
    assert!(ui.set_value("mute", UiValue::Boolean(true)));
    assert!(!ui.set_value("mute", UiValue::Number(1.0)));
    assert!(!ui.set_value("close", UiValue::Boolean(true)));
    assert!(!ui.set_value("missing", UiValue::Boolean(true)));
    assert!(update(&mut ui, UiInput::default()).is_empty());
    assert!(!ui.clicked("volume"));
}

#[test]
fn keyboard_steps_include_a_partial_endpoint_and_fully_clipped_controls_cannot_focus() {
    let mut doc = document();
    let w = &mut doc.screens.get_mut("menu").unwrap().widgets[0];
    w.slider.step = 0.3;
    w.slider.value = 1.0;
    let mut ui = UiRuntime::new(&doc, "main").unwrap();
    key(&mut ui, "ArrowLeft");
    let Some(UiValue::Number(value)) = ui.value("volume") else {
        panic!("Missing slider");
    };
    assert!((value - 0.9).abs() < 1e-12);
    key(&mut ui, "ArrowRight");
    assert_eq!(ui.value("volume"), Some(UiValue::Number(1.0)));
    doc.screens.get_mut("menu").unwrap().widgets[0]
        .layout
        .offset = [1000.0, 20.0];
    let ui = UiRuntime::new(&doc, "main").unwrap();
    assert_eq!(ui.focused(), Some("mute"));
}

#[test]
fn slider_drag_captures_clamps_and_coalesces_quick_pointer_transitions() {
    let mut ui = runtime();
    let events = update(
        &mut ui,
        UiInput {
            pointer: Some([70.0, 30.0]),
            pointer_down: true,
            ..Default::default()
        },
    );
    assert_eq!(events[0].value, Some(UiValue::Number(0.25)));
    assert_eq!(ui.focused(), Some("volume"));
    let events = update(
        &mut ui,
        UiInput {
            pointer: Some([900.0, 200.0]),
            pointer_down: true,
            ..Default::default()
        },
    );
    assert_eq!(events[0].value, Some(UiValue::Number(1.0)));
    assert!(update(
        &mut ui,
        UiInput {
            pointer: None,
            pointer_down: true,
            ..Default::default()
        }
    )
    .is_empty());
    update(
        &mut ui,
        UiInput {
            pointer: Some([-50.0, 300.0]),
            pointer_down: true,
            ..Default::default()
        },
    );
    assert_eq!(ui.value("volume"), Some(UiValue::Number(0.0)));
    assert!(update(&mut ui, UiInput::default()).is_empty());
    let events = update(
        &mut ui,
        UiInput {
            pointer_events: vec![(Some([70.0, 30.0]), true), (Some([170.0, 30.0]), false)],
            ..Default::default()
        },
    );
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].value, Some(UiValue::Number(0.75)));
    assert!(ui.clicked("volume"));
    assert!(update(&mut ui, UiInput::default()).is_empty());
}

#[test]
fn keyboard_gamepad_navigation_slider_endpoints_and_toggle_edges_remain_distinct() {
    let mut ui = runtime();
    let right = UiInput {
        right: true,
        ..Default::default()
    };
    assert_eq!(
        update(&mut ui, right.clone())[0].value,
        Some(UiValue::Number(0.75))
    );
    assert!(update(&mut ui, right).is_empty());
    key(&mut ui, "End");
    assert_eq!(ui.value("volume"), Some(UiValue::Number(1.0)));
    key(&mut ui, "Home");
    assert_eq!(ui.value("volume"), Some(UiValue::Number(0.0)));
    key(&mut ui, "ArrowDown");
    assert_eq!(ui.focused(), Some("mute"));
    assert_eq!(
        key(&mut ui, "GamepadAccept")[0].value,
        Some(UiValue::Boolean(true))
    );
    let held = UiInput {
        accept: true,
        ..Default::default()
    };
    update(&mut ui, held.clone());
    assert!(update(&mut ui, held).is_empty());
    update(&mut ui, UiInput::default());
    key(&mut ui, "Space");
    assert_eq!(ui.value("mute"), Some(UiValue::Boolean(true)));
    key(&mut ui, "Tab");
    assert_eq!(ui.focused(), Some("close"));
    key(&mut ui, "Enter");
    assert_eq!(ui.active_screen(), "");
}

#[test]
fn disabling_hiding_or_focus_reset_cancels_capture_and_suppresses_held_reentry() {
    let mut ui = runtime();
    update(
        &mut ui,
        UiInput {
            pointer: Some([70.0, 30.0]),
            pointer_down: true,
            ..Default::default()
        },
    );
    ui.set_flag("volume", false, false);
    assert!(update(
        &mut ui,
        UiInput {
            pointer: Some([200.0, 30.0]),
            pointer_down: true,
            ..Default::default()
        }
    )
    .is_empty());
    assert_eq!(ui.value("volume"), Some(UiValue::Number(0.25)));
    ui.set_flag("volume", true, false);
    ui.set_flag("volume", false, true);
    assert_ne!(ui.focused(), Some("volume"));
    ui.set_flag("volume", true, true);
    key(&mut ui, "ArrowUp");
    key(&mut ui, "Home");
    ui.reset_input();
    assert!(update(
        &mut ui,
        UiInput {
            right: true,
            accept: true,
            pointer_down: true,
            ..Default::default()
        }
    )
    .is_empty());
    update(&mut ui, UiInput::default());
    assert_eq!(
        key(&mut ui, "ArrowRight")[0].value,
        Some(UiValue::Number(0.25))
    );
}

#[test]
fn snapshot_values_restore_atomically_legacy_defaults_and_held_release_are_preserved() {
    let mut ui = runtime();
    ui.set_value("volume", UiValue::Number(0.75));
    ui.set_value("mute", UiValue::Boolean(true));
    let saved = ui.snapshot();
    let mut fresh = runtime();
    fresh.restore_snapshot(&saved).unwrap();
    assert_eq!(fresh.value("mute"), Some(UiValue::Boolean(true)));
    assert!(update(
        &mut fresh,
        UiInput {
            right: true,
            accept: true,
            pointer_down: true,
            ..Default::default()
        }
    )
    .is_empty());
    let before = fresh.snapshot();
    for bad in [Some(f64::NAN), Some(2.0)] {
        let mut invalid = saved.clone();
        invalid.widgets.get_mut("menu").unwrap()[0].slider_value = bad;
        assert!(fresh.restore_snapshot(&invalid).is_err());
        assert_eq!(fresh.snapshot(), before);
    }
    let mut invalid = saved.clone();
    invalid.widgets.get_mut("menu").unwrap()[0].checked = Some(true);
    assert!(fresh.restore_snapshot(&invalid).is_err());
    let mut legacy = saved;
    for w in legacy.widgets.get_mut("menu").unwrap() {
        w.slider_value = None;
        w.checked = None;
    }
    let mut old = runtime();
    old.restore_snapshot(&legacy).unwrap();
    assert_eq!(old.value("volume"), Some(UiValue::Number(0.5)));
    assert_eq!(old.value("mute"), Some(UiValue::Boolean(false)));
}

#[test]
fn new_geometry_is_clipped_budgeted_and_toggle_pixels_reflect_state() {
    let mut ui = runtime();
    let viewport = UiViewport::new([40.0, 30.0, 320.0, 180.0], [640.0, 360.0]);
    let before = ui.draw(&UiFonts::default(), viewport);
    ui.set_value("mute", UiValue::Boolean(true));
    let after = ui.draw(&UiFonts::default(), viewport);
    assert_eq!(before.len(), after.len());
    assert!(before
        .iter()
        .zip(&after)
        .any(|(a, b)| a.instance.color != b.instance.color));
    assert!(after.len() < MAX_UI_QUADS);
    assert!(after.iter().all(|q| q
        .instance
        .position
        .iter()
        .chain(&q.instance.size)
        .all(|v| v.is_finite())));
    let mut doc = document();
    let mut cover = widget("cover", UiKind::Panel, 20.0);
    cover.blocks_pointer = true;
    doc.screens.get_mut("menu").unwrap().widgets.push(cover);
    let mut blocked = UiRuntime::new(&doc, "main").unwrap();
    assert!(update(
        &mut blocked,
        UiInput {
            pointer: Some([70.0, 30.0]),
            pointer_down: true,
            ..Default::default()
        }
    )
    .is_empty());
}
