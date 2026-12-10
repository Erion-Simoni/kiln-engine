use kiln_core::{ui::*, Project};
use kiln_ui::authored::{UiFonts, UiInput, UiRuntime, UiValue, UiViewport};
fn button(id: &str, parent: &str, y: f32) -> UiWidget {
    UiWidget {
        id: id.into(),
        parent: parent.into(),
        text: id.into(),
        font_size: 10.0,
        layout: UiLayout {
            offset: [0.0, y],
            size: [180.0, 30.0],
            ..Default::default()
        },
        ..Default::default()
    }
}
fn doc() -> UiDocument {
    let mut d = UiDocument {
        reference_size: [320.0, 240.0],
        initial_screen: "main".into(),
        ..Default::default()
    };
    let view = UiWidget {
        id: "view".into(),
        kind: UiKind::Scroll,
        text: String::new(),
        scroll: UiScroll {
            content_height: 500.0,
            offset: 0.0,
        },
        layout: UiLayout {
            offset: [20.0, 20.0],
            size: [220.0, 100.0],
            ..Default::default()
        },
        ..Default::default()
    };
    let mut behind = button("behind", "", 20.0);
    behind.layout.offset[0] = 20.0;
    behind.layout.size = [220.0, 100.0];
    let mut after = button("after", "", 200.0);
    after.layout.offset[0] = 20.0;
    d.screens.insert(
        "main".into(),
        UiScreen {
            pause_game: false,
            modal: false,
            default_focus: "b0".into(),
            widgets: vec![
                behind,
                view,
                button("b0", "view", 0.0),
                button("b1", "view", 120.0),
                button("b2", "view", 240.0),
                button("b3", "view", 360.0),
                after,
            ],
            ..Default::default()
        },
    );
    d
}
fn ui() -> UiRuntime {
    UiRuntime::new(&doc(), "main").unwrap()
}
fn offset(ui: &UiRuntime, id: &str) -> f64 {
    match ui.value(id) {
        Some(UiValue::Number(v)) => v,
        _ => panic!("not a Scroll"),
    }
}
fn row(ui: &UiRuntime, id: &str) -> kiln_ui::authored::layout::ResolvedWidget {
    ui.resolved()
        .into_iter()
        .find(|r| ui.document().screens[ui.active_screen()].widgets[r.index].id == id)
        .unwrap()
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
fn click(ui: &mut UiRuntime, p: [f32; 2]) -> Vec<kiln_ui::authored::UiEvent> {
    tick(
        ui,
        UiInput {
            pointer: Some(p),
            pointer_events: vec![(Some(p), true), (Some(p), false)],
            ..Default::default()
        },
    )
}
fn wheel(ui: &mut UiRuntime, p: [f32; 2], rows: i32) {
    assert!(tick(
        ui,
        UiInput {
            scroll_events: vec![(Some(p), rows)],
            ..Default::default()
        }
    )
    .is_empty());
}
#[test]
fn model_roundtrip_and_finite_scroll_bounds() {
    let p = Project {
        ui: doc(),
        ..Default::default()
    };
    assert_eq!(Project::from_toml(&p.to_toml().unwrap()).unwrap().ui, p.ui);
    for value in [-1.0, 1.1, f64::NAN, f64::INFINITY] {
        let mut d = doc();
        d.screens.get_mut("main").unwrap().widgets[1].scroll.offset = value;
        assert!(d.validate().is_err());
    }
    for value in [-1.0, 1_000_001.0, f32::NAN, f32::INFINITY] {
        let mut d = doc();
        d.screens.get_mut("main").unwrap().widgets[1]
            .scroll
            .content_height = value;
        assert!(d.validate().is_err());
    }
    let mut d = doc();
    d.screens.get_mut("main").unwrap().widgets[1].action = UiAction::Close;
    assert!(d.validate().is_err());
}
#[test]
fn wheel_transforms_child_bounds_and_preserves_focus_without_events() {
    let mut u = ui();
    assert!(!row(&u, "b1").visible);
    assert!(row(&u, "b1").navigable);
    wheel(&mut u, [80.0, 60.0], 3);
    assert!((offset(&u, "view") - 0.3).abs() < 1e-9);
    assert_eq!(u.focused(), Some("b0"));
    assert!(!row(&u, "b0").visible);
    assert!(row(&u, "b1").visible);
    assert_eq!(row(&u, "b1").bounds.y, 20.0);
    assert_eq!(click(&mut u, [80.0, 35.0])[0].widget, "b1");
    assert!(!u.clicked("behind"));
    wheel(&mut u, [310.0, 220.0], 100);
    assert!((offset(&u, "view") - 0.3).abs() < 1e-9);
}
#[test]
fn tab_directional_and_explicit_links_reveal_children_minimally() {
    let mut u = ui();
    key(&mut u, "Tab");
    assert_eq!(u.focused(), Some("b1"));
    assert!((offset(&u, "view") - 0.125).abs() < 1e-9);
    assert!(row(&u, "b1").visible);
    key(&mut u, "ArrowUp");
    assert_eq!(u.focused(), Some("b0"));
    assert_eq!(offset(&u, "view"), 0.0);
    let mut d = doc();
    d.screens.get_mut("main").unwrap().widgets[2]
        .navigation
        .insert("right".into(), "b3".into());
    let mut u = UiRuntime::new(&d, "main").unwrap();
    key(&mut u, "ArrowRight");
    assert_eq!(u.focused(), Some("b3"));
    assert!(row(&u, "b3").visible);
    assert!((offset(&u, "view") - 0.725).abs() < 1e-6);
    wheel(&mut u, [100.0, 100.0], -256);
    assert_eq!(offset(&u, "view"), 0.0);
    assert_eq!(key(&mut u, "Enter")[0].widget, "b3");
    assert!(row(&u, "b3").visible);
}
#[test]
fn focused_container_pages_endpoints_and_held_edges_scroll_without_child_events() {
    let mut u = ui();
    assert!(click(&mut u, [225.0, 100.0]).is_empty());
    assert_eq!(u.focused(), Some("view"));
    assert!(key(&mut u, "End").is_empty());
    assert_eq!(offset(&u, "view"), 1.0);
    assert!(key(&mut u, "Home").is_empty());
    assert_eq!(offset(&u, "view"), 0.0);
    let input = UiInput {
        page_down: true,
        ..Default::default()
    };
    assert!(tick(&mut u, input.clone()).is_empty());
    let value = offset(&u, "view");
    assert!(value > 0.0);
    tick(&mut u, input);
    assert_eq!(offset(&u, "view"), value);
}
#[test]
fn button_press_can_click_but_vertical_swipe_cancels_activation_and_gameplay() {
    let mut u = ui();
    assert_eq!(click(&mut u, [80.0, 35.0])[0].widget, "b0");
    tick(
        &mut u,
        UiInput {
            pointer: Some([80.0, 35.0]),
            pointer_down: true,
            ..Default::default()
        },
    );
    assert!(u.captures_input());
    assert!(tick(
        &mut u,
        UiInput {
            pointer: Some([80.0, 5.0]),
            pointer_down: true,
            ..Default::default()
        }
    )
    .is_empty());
    assert!(offset(&u, "view") > 0.0);
    assert!(tick(
        &mut u,
        UiInput {
            pointer: Some([80.0, 5.0]),
            ..Default::default()
        }
    )
    .is_empty());
    assert!(!u.clicked("b0"));
    tick(&mut u, UiInput::default());
    assert!(!u.captures_input());
}
#[test]
fn nested_wheel_bubbles_only_at_inner_boundaries_and_focus_reveals_inner_then_outer() {
    let mut d = doc();
    let screen = d.screens.get_mut("main").unwrap();
    screen
        .widgets
        .retain(|w| !w.id.starts_with('b') || w.id == "behind");
    let mut inner = screen.widgets[1].clone();
    inner.id = "inner".into();
    inner.parent = "view".into();
    inner.layout.offset = [0.0, 0.0];
    inner.layout.size = [190.0, 60.0];
    inner.scroll.content_height = 180.0;
    screen.widgets.push(inner);
    screen.widgets.push(button("child", "inner", 140.0));
    screen.default_focus = "view".into();
    let mut u = UiRuntime::new(&d, "main").unwrap();
    wheel(&mut u, [80.0, 40.0], 3);
    assert_eq!(offset(&u, "inner"), 1.0);
    assert_eq!(offset(&u, "view"), 0.0);
    wheel(&mut u, [80.0, 40.0], 1);
    assert!(offset(&u, "view") > 0.0);
    let mut d = doc();
    let screen = d.screens.get_mut("main").unwrap();
    let mut inner = screen.widgets[1].clone();
    inner.id = "inner".into();
    inner.parent = "view".into();
    inner.layout.offset = [0.0, 300.0];
    inner.layout.size = [190.0, 60.0];
    inner.scroll.content_height = 180.0;
    screen.widgets.push(inner);
    screen.widgets.push(button("deep", "inner", 140.0));
    screen.widgets[2]
        .navigation
        .insert("right".into(), "deep".into());
    let mut u = UiRuntime::new(&d, "main").unwrap();
    key(&mut u, "ArrowRight");
    assert_eq!(u.focused(), Some("deep"));
    assert!(row(&u, "deep").visible);
    assert!(offset(&u, "inner") > 0.0 && offset(&u, "view") > 0.0);
}
#[test]
fn typed_offsets_snapshots_restore_independently_and_fail_atomically() {
    let mut u = ui();
    for v in [
        UiValue::Text("bad".into()),
        UiValue::Boolean(true),
        UiValue::Number(f64::NAN),
        UiValue::Number(1.1),
    ] {
        assert!(!u.set_value("view", v));
    }
    assert!(u.set_value("view", UiValue::Number(0.5)));
    let saved = u.snapshot();
    assert_eq!(u.focused(), Some("b0"));
    let mut bad = saved.clone();
    bad.widgets.get_mut("main").unwrap()[1].scroll_offset = Some(-1.0);
    assert!(u.restore_snapshot(&bad).is_err());
    assert_eq!(u.snapshot(), saved);
    let mut fresh = ui();
    fresh.restore_snapshot(&saved).unwrap();
    assert_eq!(offset(&fresh, "view"), 0.5);
    assert_eq!(fresh.focused(), Some("b0"));
    assert!(!row(&fresh, "b0").visible);
    let mut legacy = saved;
    legacy.widgets.get_mut("main").unwrap()[1].scroll_offset = None;
    let mut fresh = ui();
    fresh.restore_snapshot(&legacy).unwrap();
    assert_eq!(offset(&fresh, "view"), 0.0);
}
#[test]
fn ordinary_clipping_disabled_ancestry_and_partial_viewports_limit_reachable_focus() {
    let mut d = doc();
    let screen = d.screens.get_mut("main").unwrap();
    let mut panel = button("mask", "view", 0.0);
    panel.kind = UiKind::Panel;
    panel.layout.size = [100.0, 30.0];
    screen.widgets.push(panel);
    screen.widgets.push(button("hidden", "mask", 60.0));
    let u = UiRuntime::new(&d, "main").unwrap();
    assert!(!row(&u, "hidden").navigable);
    let mut d = doc();
    let screen = d.screens.get_mut("main").unwrap();
    screen.widgets[1].layout.offset[1] = 200.0;
    screen.widgets[1].scroll.offset = 1.0;
    screen.default_focus = "view".into();
    screen.widgets.push(button("unreachable", "view", 470.0));
    let u = UiRuntime::new(&d, "main").unwrap();
    assert!(row(&u, "b3").navigable);
    assert!(!row(&u, "unreachable").navigable);
    let mut d = doc();
    d.screens.get_mut("main").unwrap().widgets[1].enabled = false;
    let u = UiRuntime::new(&d, "main").unwrap();
    assert_ne!(u.focused(), Some("b0"));
}
#[test]
fn parent_clips_text_and_offset_fraction_survives_resize() {
    let mut d = doc();
    let screen = d.screens.get_mut("main").unwrap();
    screen.widgets[1].layout.stretch[1] = true;
    screen.widgets[1].layout.size[1] = -140.0;
    for w in screen.widgets.iter_mut().filter(|w| w.parent == "view") {
        w.text_color = [0.2, 0.4, 0.6, 1.0];
    }
    let mut u = UiRuntime::new(&d, "main").unwrap();
    u.set_value("view", UiValue::Number(0.4));
    let quads = u.draw(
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
        i.position[1] - i.size[1] * 0.5 >= 20.0 && i.position[1] + i.size[1] * 0.5 <= 120.0
    }));
    u.update(UiInput::default(), [320.0, 300.0]).unwrap();
    assert_eq!(offset(&u, "view"), 0.4);
    assert_eq!(row(&u, "b0").bounds.y, 20.0 - 340.0 * 0.4);
}
#[test]
fn reset_hide_and_programmatic_scroll_cancel_child_press() {
    for mode in 0..3 {
        let mut u = ui();
        tick(
            &mut u,
            UiInput {
                pointer: Some([80.0, 35.0]),
                pointer_down: true,
                ..Default::default()
            },
        );
        match mode {
            0 => u.reset_input(),
            1 => {
                u.set_flag("view", false, true);
            }
            _ => {
                u.set_value("view", UiValue::Number(0.5));
            }
        }
        assert!(tick(
            &mut u,
            UiInput {
                pointer: Some([80.0, 35.0]),
                ..Default::default()
            }
        )
        .is_empty());
    }
}

#[test]
fn clipped_image_uvs_follow_the_same_scrolled_content_transform() {
    use kiln_render::TextureId;
    use kiln_ui::authored::UiImages;
    let mut d = doc();
    d.images.insert(
        "tile".into(),
        UiImage {
            path: "tile.png".into(),
            uv: [0.0, 0.0, 1.0 / 3.0, 1.0],
        },
    );
    d.screens.get_mut("main").unwrap().widgets.push(UiWidget {
        id: "icon".into(),
        parent: "view".into(),
        kind: UiKind::Image,
        image: "tile".into(),
        image_fit: UiImageFit::Stretch,
        color: [1.0; 4],
        text: String::new(),
        layout: UiLayout {
            offset: [0.0, 160.0],
            size: [100.0, 80.0],
            ..Default::default()
        },
        ..Default::default()
    });
    let images = UiImages::load(
        &d,
        |_| Ok(include_bytes!("../../samples/inventory_dialogue_2d/assets/ui/items.png").to_vec()),
        |_, _, _| TextureId(7),
    )
    .unwrap();
    let mut u = UiRuntime::new(&d, "main").unwrap();
    u.set_value("view", UiValue::Number(0.5));
    let out = u.draw_with_images(
        &UiFonts::default(),
        &images,
        UiViewport::new([0.0, 0.0, 320.0, 240.0], [320.0, 240.0]),
    );
    let image = out
        .iter()
        .find(|q| q.texture == TextureId(7))
        .unwrap()
        .instance;
    assert_eq!(image.position, [70.0, 40.0]);
    assert_eq!(image.size, [100.0, 40.0]);
    assert!(image
        .uv_rect
        .iter()
        .zip([0.0, 0.5, 1.0 / 3.0, 1.0])
        .all(|(a, b)| (*a - b).abs() < 1e-6));
}

#[test]
fn slider_and_list_children_keep_their_own_gestures() {
    let mut d = doc();
    let screen = d.screens.get_mut("main").unwrap();
    screen.widgets[2].kind = UiKind::Slider;
    let mut u = UiRuntime::new(&d, "main").unwrap();
    let events = tick(
        &mut u,
        UiInput {
            pointer: Some([100.0, 35.0]),
            pointer_down: true,
            ..Default::default()
        },
    );
    assert_eq!(events[0].widget, "b0");
    assert!(u.captures_input());
    assert_eq!(offset(&u, "view"), 0.0);
    let mut d = doc();
    let screen = d.screens.get_mut("main").unwrap();
    screen.widgets[2].kind = UiKind::List;
    screen.widgets[2].layout.size = [180.0, 80.0];
    screen.widgets[2].list = UiList {
        choices: UiDropdown {
            options: (0..20)
                .map(|i| UiOption {
                    id: format!("id{i}"),
                    text: "Row".into(),
                    enabled: true,
                })
                .collect(),
            selected: "id0".into(),
        },
        ..Default::default()
    };
    let mut u = UiRuntime::new(&d, "main").unwrap();
    wheel(&mut u, [100.0, 40.0], 3);
    assert_eq!(offset(&u, "view"), 0.0);
    assert_eq!(
        u.document().screens["main"].widgets[2].list.first_visible,
        3
    );
}
#[test]
fn scroll_does_not_remove_hidden_child_quad_budget_validation() {
    let mut d = doc();
    let child = &mut d.screens.get_mut("main").unwrap().widgets[5];
    child.text = "x".repeat(4096);
    child.layout.offset[1] = 10000.0;
    assert!(d.validate().unwrap_err().contains("quad budget"));
}

#[test]
fn legacy_restore_uses_authored_fraction_even_after_initial_focus_reveal() {
    let mut d = doc();
    d.screens.get_mut("main").unwrap().default_focus = "b3".into();
    let u = UiRuntime::new(&d, "main").unwrap();
    assert!(offset(&u, "view") > 0.0);
    let mut legacy = u.snapshot();
    legacy.widgets.get_mut("main").unwrap()[1].scroll_offset = None;
    let mut restored = UiRuntime::new(&d, "main").unwrap();
    restored.restore_snapshot(&legacy).unwrap();
    assert_eq!(offset(&restored, "view"), 0.0);
    assert_eq!(restored.focused(), Some("b3"));
}
