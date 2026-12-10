use kiln_core::{ui::*, Project};
use kiln_ui::authored::{UiFonts, UiInput, UiRuntime, UiValue, UiViewport};
fn doc(count: usize) -> UiDocument {
    let mut d = UiDocument {
        reference_size: [320.0, 240.0],
        initial_screen: "menu".into(),
        ..Default::default()
    };
    d.screens.insert(
        "menu".into(),
        UiScreen {
            pause_game: false,
            modal: false,
            default_focus: "items".into(),
            widgets: vec![
                UiWidget {
                    id: "behind".into(),
                    layout: UiLayout {
                        offset: [20.0, 20.0],
                        size: [200.0, 120.0],
                        ..Default::default()
                    },
                    ..Default::default()
                },
                UiWidget {
                    id: "items".into(),
                    kind: UiKind::List,
                    text: String::new(),
                    font_size: 10.0,
                    layout: UiLayout {
                        offset: [20.0, 20.0],
                        size: [200.0, 120.0],
                        ..Default::default()
                    },
                    list: UiList {
                        choices: UiDropdown {
                            selected: "item_0".into(),
                            options: (0..count)
                                .map(|i| UiOption {
                                    id: format!("item_{i}"),
                                    text: "Item".into(),
                                    enabled: i != 1,
                                })
                                .collect(),
                        },
                        ..Default::default()
                    },
                    ..Default::default()
                },
                UiWidget {
                    id: "after".into(),
                    layout: UiLayout {
                        offset: [230.0, 180.0],
                        size: [80.0, 30.0],
                        ..Default::default()
                    },
                    ..Default::default()
                },
            ],
            ..Default::default()
        },
    );
    d
}
fn list(ui: &UiRuntime) -> &UiList {
    &ui.document().screens["menu"].widgets[1].list
}
fn tick(ui: &mut UiRuntime, input: UiInput) -> Vec<kiln_ui::authored::UiEvent> {
    ui.update(input, [320.0, 240.0]).unwrap()
}
fn key(ui: &mut UiRuntime, key: &str) -> Vec<kiln_ui::authored::UiEvent> {
    tick(
        ui,
        UiInput {
            pressed_keys: vec![key.into()],
            ..Default::default()
        },
    )
}
fn click(ui: &mut UiRuntime, point: [f32; 2]) -> Vec<kiln_ui::authored::UiEvent> {
    tick(
        ui,
        UiInput {
            pointer: Some(point),
            pointer_events: vec![(Some(point), true), (Some(point), false)],
            ..Default::default()
        },
    )
}
#[test]
fn list_bounds_roundtrip_and_visible_window_budget_are_validated() {
    let d = doc(256);
    let p = Project {
        ui: d.clone(),
        ..Default::default()
    };
    assert_eq!(Project::from_toml(&p.to_toml().unwrap()).unwrap().ui, d);
    assert!(doc(257).validate().is_err());
    for rows in [0, 13, usize::MAX] {
        let mut d = doc(20);
        d.screens.get_mut("menu").unwrap().widgets[1]
            .list
            .visible_rows = rows;
        assert!(d.validate().is_err());
    }
    let mut d = doc(20);
    d.screens.get_mut("menu").unwrap().widgets[1]
        .list
        .first_visible = 17;
    assert!(d.validate().is_err());
    let w = &mut d.screens.get_mut("menu").unwrap().widgets[1];
    w.list.first_visible = 0;
    w.list.choices.options[2].id = "item_0".into();
    assert!(d.validate().is_err());
    let mut d = doc(256);
    for o in &mut d.screens.get_mut("menu").unwrap().widgets[1]
        .list
        .choices
        .options
    {
        o.text = "x".repeat(60);
    }
    assert!(d.validate().is_ok());
    d.screens.get_mut("menu").unwrap().widgets[1]
        .list
        .visible_rows = 12;
    assert!(d.validate().is_ok());
    for o in &mut d.screens.get_mut("menu").unwrap().widgets[1]
        .list
        .choices
        .options
    {
        o.text = "x".repeat(256);
    }
    assert!(d.validate().is_err());
}
#[test]
fn keyboard_skips_disabled_reveals_pages_and_does_not_repeat_held_state() {
    let mut ui = UiRuntime::new(&doc(20), "main").unwrap();
    let e = key(&mut ui, "ArrowDown");
    assert_eq!(e[0].value, Some(UiValue::Text("item_2".into())));
    assert_eq!(list(&ui).first_visible, 0);
    key(&mut ui, "End");
    assert_eq!(list(&ui).choices.selected, "item_19");
    assert_eq!(list(&ui).first_visible, 16);
    key(&mut ui, "PageUp");
    assert_eq!(list(&ui).choices.selected, "item_15");
    assert_eq!(list(&ui).first_visible, 15);
    key(&mut ui, "PageDown");
    assert_eq!(list(&ui).choices.selected, "item_19");
    let held = UiInput {
        up: true,
        ..Default::default()
    };
    assert_eq!(tick(&mut ui, held.clone()).len(), 1);
    assert!(tick(&mut ui, held).is_empty());
    key(&mut ui, "Home");
    assert_eq!(list(&ui).first_visible, 0);
    assert_eq!(list(&ui).choices.selected, "item_0");
    key(&mut ui, "Tab");
    assert_eq!(ui.focused(), Some("after"));
}
#[test]
fn wheel_scrolls_without_selection_and_clamps_and_restores_independent_position() {
    let mut ui = UiRuntime::new(&doc(20), "main").unwrap();
    let input = UiInput {
        scroll_events: vec![(Some([50.0, 50.0]), 8)],
        ..Default::default()
    };
    assert!(tick(&mut ui, input).is_empty());
    assert_eq!(list(&ui).first_visible, 8);
    assert_eq!(list(&ui).choices.selected, "item_0");
    let saved = ui.snapshot();
    assert!(tick(
        &mut ui,
        UiInput {
            scroll_events: vec![(Some([50.0, 50.0]), i32::MAX)],
            ..Default::default()
        }
    )
    .is_empty());
    assert_eq!(list(&ui).first_visible, 16);
    ui.restore_snapshot(&saved).unwrap();
    assert_eq!(list(&ui).first_visible, 8);
    tick(
        &mut ui,
        UiInput {
            scroll_events: vec![(Some([315.0, 230.0]), -99)],
            ..Default::default()
        },
    );
    assert_eq!(list(&ui).first_visible, 8);
}
#[test]
fn matching_release_selects_disabled_rows_and_outside_release_never_click_through() {
    let mut ui = UiRuntime::new(&doc(20), "main").unwrap();
    assert!(click(&mut ui, [50.0, 65.0]).is_empty());
    assert!(!ui.clicked("behind"));
    assert_eq!(
        click(&mut ui, [50.0, 95.0])[0].value,
        Some(UiValue::Text("item_2".into()))
    );
    tick(
        &mut ui,
        UiInput {
            pointer: Some([50.0, 95.0]),
            pointer_down: true,
            ..Default::default()
        },
    );
    assert!(tick(
        &mut ui,
        UiInput {
            pointer: Some([300.0, 200.0]),
            ..Default::default()
        }
    )
    .is_empty());
    assert!(!ui.clicked("after"));
}
#[test]
fn swipe_and_scrollbar_capture_scroll_without_row_or_gameplay_activation() {
    let mut ui = UiRuntime::new(&doc(20), "main").unwrap();
    tick(
        &mut ui,
        UiInput {
            pointer: Some([80.0, 120.0]),
            pointer_down: true,
            ..Default::default()
        },
    );
    assert!(ui.captures_input());
    assert!(tick(
        &mut ui,
        UiInput {
            pointer: Some([80.0, 30.0]),
            pointer_down: true,
            ..Default::default()
        }
    )
    .is_empty());
    assert_eq!(list(&ui).first_visible, 3);
    assert!(tick(
        &mut ui,
        UiInput {
            pointer: Some([80.0, 30.0]),
            ..Default::default()
        }
    )
    .is_empty());
    assert_eq!(list(&ui).choices.selected, "item_0");
    assert!(click(&mut ui, [216.0, 139.0]).is_empty());
    assert_eq!(list(&ui).first_visible, 16);
    tick(&mut ui, UiInput::default());
    assert!(!ui.captures_input());
}
#[test]
fn option_replacement_anchors_visible_id_clamps_and_invalid_changes_are_atomic() {
    let mut ui = UiRuntime::new(&doc(20), "main").unwrap();
    tick(
        &mut ui,
        UiInput {
            scroll_events: vec![(Some([50.0, 50.0]), 8)],
            ..Default::default()
        },
    );
    let mut options = list(&ui).choices.options.clone();
    options.remove(0);
    assert!(ui.set_options("items", options));
    assert_eq!(list(&ui).first_visible, 7);
    assert_eq!(list(&ui).choices.selected, "");
    let before = ui.snapshot();
    let mut bad = list(&ui).choices.options.clone();
    bad.push(bad[0].clone());
    assert!(!ui.set_options("items", bad));
    assert_eq!(ui.snapshot(), before);
    assert!(!ui.set_value("items", UiValue::Boolean(true)));
    assert!(!ui.set_value("items", UiValue::Text("missing".into())));
    assert_eq!(ui.snapshot(), before);
    assert!(ui.set_value("items", UiValue::Text("item_19".into())));
    assert_eq!(list(&ui).first_visible, 15);
    assert!(ui.set_options("items", Vec::new()));
    assert_eq!(list(&ui).first_visible, 0);
    assert_eq!(list(&ui).choices.selected, "");
}
#[test]
fn invalid_save_or_changed_kind_refuses_atomically_and_legacy_fields_use_authored_state() {
    let d = doc(20);
    let mut ui = UiRuntime::new(&d, "main").unwrap();
    key(&mut ui, "End");
    let before = ui.snapshot();
    let mut bad = before.clone();
    bad.widgets.get_mut("menu").unwrap()[1].list_first_visible = Some(999);
    assert!(ui.restore_snapshot(&bad).is_err());
    assert_eq!(ui.snapshot(), before);
    let mut legacy = before;
    let w = &mut legacy.widgets.get_mut("menu").unwrap()[1];
    w.list_options = None;
    w.list_selected = None;
    w.list_first_visible = None;
    let mut fresh = UiRuntime::new(&d, "main").unwrap();
    fresh.restore_snapshot(&legacy).unwrap();
    assert_eq!(list(&fresh).first_visible, 0);
    assert_eq!(list(&fresh).choices.selected, "item_0");
    let mut changed = d;
    changed.screens.get_mut("menu").unwrap().widgets[1].kind = UiKind::Button;
    let mut fresh = UiRuntime::new(&changed, "main").unwrap();
    assert!(fresh.restore_snapshot(&ui.snapshot()).is_err());
}
#[test]
fn reset_hide_and_option_changes_cancel_gestures_and_virtualized_draw_is_bounded() {
    let mut ui = UiRuntime::new(&doc(256), "main").unwrap();
    tick(
        &mut ui,
        UiInput {
            pointer: Some([80.0, 90.0]),
            pointer_down: true,
            ..Default::default()
        },
    );
    ui.reset_input();
    assert!(tick(
        &mut ui,
        UiInput {
            pointer: Some([80.0, 90.0]),
            ..Default::default()
        }
    )
    .is_empty());
    let vp = UiViewport::new([0.0, 0.0, 320.0, 240.0], [320.0, 240.0]);
    let count = ui.draw(&UiFonts::default(), vp).len();
    let small = UiRuntime::new(&doc(20), "main")
        .unwrap()
        .draw(&UiFonts::default(), vp)
        .len();
    assert_eq!(count, small);
    assert!(count < 1000);
    ui.set_flag("items", false, false);
    assert!(click(&mut ui, [80.0, 90.0]).is_empty());
    assert!(!ui.clicked("behind"));
}

#[test]
fn parent_clipping_applies_to_list_rows_text_and_pointer_hits() {
    let mut d = doc(20);
    let list = &mut d.screens.get_mut("menu").unwrap().widgets[1];
    list.parent = "frame".into();
    list.text_color = [0.2, 0.4, 0.6, 1.0];
    d.screens.get_mut("menu").unwrap().widgets.push(UiWidget {
        id: "frame".into(),
        kind: UiKind::Panel,
        layout: UiLayout {
            offset: [0.0, 0.0],
            size: [100.0, 70.0],
            ..Default::default()
        },
        ..Default::default()
    });
    let mut ui = UiRuntime::new(&d, "main").unwrap();
    let clip = ui
        .resolved()
        .into_iter()
        .find(|r| d.screens["menu"].widgets[r.index].id == "items")
        .unwrap()
        .clip;
    assert_eq!(
        [clip.x, clip.y, clip.width, clip.height],
        [20.0, 20.0, 80.0, 50.0]
    );
    let quads = ui.draw(
        &UiFonts::default(),
        UiViewport::new([0.0, 0.0, 320.0, 240.0], [320.0, 240.0]),
    );
    let glyphs: Vec<_> = quads
        .iter()
        .filter(|q| q.instance.color == [0.2, 0.4, 0.6, 1.0])
        .collect();
    assert!(!glyphs.is_empty());
    assert!(glyphs.iter().all(|q| {
        let i = q.instance;
        i.position[0] - i.size[0] * 0.5 >= 20.0
            && i.position[0] + i.size[0] * 0.5 <= 100.0
            && i.position[1] + i.size[1] * 0.5 <= 70.0
    }));
    assert_eq!(click(&mut ui, [80.0, 95.0])[0].widget, "behind");
}
#[test]
fn replacing_options_or_hiding_a_pressed_list_cancels_release_selection() {
    for hide in [false, true] {
        let mut ui = UiRuntime::new(&doc(20), "main").unwrap();
        tick(
            &mut ui,
            UiInput {
                pointer: Some([80.0, 95.0]),
                pointer_down: true,
                ..Default::default()
            },
        );
        if hide {
            ui.set_flag("items", false, true);
        } else {
            let options = list(&ui).choices.options.clone();
            assert!(ui.set_options("items", options));
        }
        assert!(tick(
            &mut ui,
            UiInput {
                pointer: Some([80.0, 95.0]),
                ..Default::default()
            }
        )
        .is_empty());
        assert!(!ui.clicked("behind"));
    }
}
