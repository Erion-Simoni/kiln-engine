use kiln_core::Project;
use kiln_ir::{HostContext, Value};
use kiln_runtime::{GameSave, GameWorld, SliceSession, Sprite};
fn project() -> Project {
    Project::from_toml(include_str!(
        "../../samples/inventory_dialogue_2d/kiln.toml"
    ))
    .unwrap()
}
fn read(path: &str) -> Result<String, String> {
    match path {
        "scripts/main.ks" => {
            Ok(include_str!("../../samples/inventory_dialogue_2d/scripts/main.ks").into())
        }
        "scripts/ui.ks" => {
            Ok(include_str!("../../samples/inventory_dialogue_2d/scripts/ui.ks").into())
        }
        _ => Err(path.into()),
    }
}
fn launch() -> (SliceSession, GameWorld) {
    let p = project();
    let mut s = SliceSession::with_scene_sources(&p, "main", read).unwrap();
    let mut w = GameWorld::new();
    kiln_runtime::spawn_scene(&mut w, &p, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    tick(&mut s, &mut w);
    (s, w)
}
fn tick(s: &mut SliceSession, w: &mut GameWorld) {
    s.step(w, (1.0, 0.0), 1.0 / 60.0).unwrap();
}
fn key(s: &mut SliceSession, w: &mut GameWorld, key: &str) {
    s.host_mut().queue_ui_key(key);
    tick(s, w);
}
fn click(s: &mut SliceSession, w: &mut GameWorld, x: f32, y: f32) {
    let h = s.host_mut();
    h.set_ui_pointer([0.0, 0.0, 320.0, 240.0], Some([x, y]), false);
    h.queue_ui_pointer([0.0, 0.0, 320.0, 240.0], [x, y], true);
    h.queue_ui_pointer([0.0, 0.0, 320.0, 240.0], [x, y], false);
    tick(s, w);
}
fn widget<'a>(s: &'a SliceSession, screen: &str, id: &str) -> &'a kiln_core::ui::UiWidget {
    s.host_ui().document().screens[screen]
        .widgets
        .iter()
        .find(|w| w.id == id)
        .unwrap()
}
#[test]
fn real_inventory_and_dialogue_scripts_consume_earn_equip_and_report_typed_values() {
    let (mut s, mut w) = launch();
    assert_eq!(widget(&s, "inventory", "health").progress.value, 40.0);
    assert_eq!(widget(&s, "inventory", "item_icon").image, "potion");
    // Popup must cover the underlying Dialogue button; disabled key remains unselectable.
    click(&mut s, &mut w, 120.0, 65.0);
    click(&mut s, &mut w, 200.0, 125.0);
    assert_eq!(s.host_ui().active_screen(), "inventory");
    assert_eq!(s.host_ui().open_dropdown_widget(), Some("item"));
    key(&mut s, &mut w, "Escape");
    assert_eq!(s.host_ui().active_screen(), "inventory");
    click(&mut s, &mut w, 80.0, 125.0);
    assert_eq!(widget(&s, "inventory", "health").progress.value, 60.0);
    assert_eq!(widget(&s, "inventory", "item").dropdown.options.len(), 2);
    assert_eq!(widget(&s, "inventory", "item").dropdown.selected, "");
    assert_eq!(widget(&s, "inventory", "item_icon").image, "");
    click(&mut s, &mut w, 120.0, 65.0);
    key(&mut s, &mut w, "End");
    key(&mut s, &mut w, "Enter");
    assert_eq!(widget(&s, "inventory", "item").dropdown.selected, "map");
    assert_eq!(widget(&s, "inventory", "item_icon").image, "map");
    assert_eq!(
        s.entity_script_state("ui", "item_events"),
        Some(&Value::I64(1))
    );
    click(&mut s, &mut w, 240.0, 125.0);
    assert_eq!(s.host_ui().active_screen(), "dialogue");
    key(&mut s, &mut w, "ArrowRight");
    assert_eq!(widget(&s, "dialogue", "reply").dropdown.selected, "leave");
    assert_eq!(
        s.host_mut().game_value("last_reply_event"),
        Some(&Value::Str("leave".into()))
    );
    key(&mut s, &mut w, "Home");
    click(&mut s, &mut w, 80.0, 165.0);
    assert_eq!(widget(&s, "dialogue", "portrait").image, "keeper_happy");
    click(&mut s, &mut w, 240.0, 165.0);
    assert_eq!(s.host_ui().active_screen(), "inventory");
    assert_eq!(widget(&s, "inventory", "health").progress.value, 100.0);
    assert_eq!(widget(&s, "inventory", "quest").progress.value, 1.0);
    click(&mut s, &mut w, 120.0, 65.0);
    key(&mut s, &mut w, "Home");
    key(&mut s, &mut w, "Enter");
    assert_eq!(widget(&s, "inventory", "item").dropdown.selected, "key");
    click(&mut s, &mut w, 80.0, 125.0);
    assert_eq!(
        s.host_mut().game_value("equipped"),
        Some(&Value::Bool(true))
    );
    click(&mut s, &mut w, 240.0, 220.0);
    assert_eq!(s.host_ui().active_screen(), "hud");
    assert_eq!(s.entity_script_state("ui", "starts"), Some(&Value::I64(1)));
}
#[test]
fn new_save_retains_dynamic_items_and_progress_and_legacy_fields_use_authored_defaults() {
    let (mut s, mut w) = launch();
    click(&mut s, &mut w, 80.0, 125.0);
    click(&mut s, &mut w, 120.0, 65.0);
    key(&mut s, &mut w, "End");
    key(&mut s, &mut w, "Enter");
    key(&mut s, &mut w, "Enter");
    assert_eq!(s.host_ui().open_dropdown_widget(), Some("item"));
    let saved = s.snapshot(&w).unwrap();
    let json = saved.to_json().unwrap();
    assert!(!json.contains("highlight") && !json.contains("dropdown_block_input"));
    let (mut restored, mut rw) = GameSave::from_json(&json)
        .unwrap()
        .restore(&project(), read, |_| None)
        .unwrap();
    tick(&mut restored, &mut rw);
    assert_eq!(
        widget(&restored, "inventory", "health").progress.value,
        60.0
    );
    assert_eq!(
        widget(&restored, "inventory", "item")
            .dropdown
            .options
            .len(),
        2
    );
    assert_eq!(
        widget(&restored, "inventory", "item").dropdown.selected,
        "map"
    );
    assert_eq!(restored.host_ui().open_dropdown_widget(), None);
    assert_eq!(
        restored.entity_script_state("ui", "starts"),
        Some(&Value::I64(1))
    );
    let mut invalid = serde_json::from_str::<serde_json::Value>(&json).unwrap();
    invalid["ui"]["widgets"]["inventory"][2]["dropdown_selected"] = "missing".into();
    assert!(GameSave::from_json(&invalid.to_string())
        .unwrap()
        .restore(&project(), read, |_| None)
        .is_err());
    let mut legacy = serde_json::from_str::<serde_json::Value>(&json).unwrap();
    for widgets in legacy["ui"]["widgets"]
        .as_object_mut()
        .unwrap()
        .values_mut()
    {
        for widget in widgets.as_array_mut().unwrap() {
            for field in ["progress_value", "dropdown_options", "dropdown_selected"] {
                widget.as_object_mut().unwrap().remove(field);
            }
        }
    }
    let (old, _) = GameSave::from_json(&legacy.to_string())
        .unwrap()
        .restore(&project(), read, |_| None)
        .unwrap();
    assert_eq!(widget(&old, "inventory", "health").progress.value, 40.0);
    assert_eq!(
        widget(&old, "inventory", "item").dropdown.selected,
        "potion"
    );
}
#[test]
fn script_options_builtin_refuses_bad_types_ids_budget_and_kind_without_mutation() {
    let (mut s, _) = launch();
    let before = s.host_ui().snapshot();
    for value in [
        Value::Bool(false),
        Value::Array(vec![Value::Str("wrong".into())]),
        Value::Array(vec![Value::Array(vec![
            Value::Str("x".into()),
            Value::Str("label".into()),
            Value::Str("not bool".into()),
        ])]),
    ] {
        assert_eq!(
            s.host_mut()
                .call_host(155, &[Value::Str("item".into()), value])
                .unwrap(),
            Value::Bool(false)
        );
        assert_eq!(s.host_ui().snapshot(), before);
    }
    let options = Value::Array(vec![Value::Array(vec![
        Value::Str("new".into()),
        Value::Str("A new item".into()),
        Value::Bool(true),
    ])]);
    assert_eq!(
        s.host_mut()
            .call_host(155, &[Value::Str("health".into()), options.clone()])
            .unwrap(),
        Value::Bool(false)
    );
    assert_eq!(
        s.host_mut()
            .call_host(155, &[Value::Str("item".into()), options])
            .unwrap(),
        Value::Bool(true)
    );
    assert_eq!(
        s.host_mut()
            .call_host(147, &[Value::Str("item".into()), Value::Str("new".into())])
            .unwrap(),
        Value::Bool(true)
    );
    assert_eq!(
        s.host_mut()
            .call_host(146, &[Value::Str("item".into())])
            .unwrap(),
        Value::Str("new".into())
    );
    assert_eq!(
        s.host_mut()
            .call_host(147, &[Value::Str("health".into()), Value::F64(66.125)])
            .unwrap(),
        Value::Bool(true)
    );
    assert_eq!(
        s.host_mut().call_host(148, &[]).unwrap(),
        Value::Bool(false)
    );
}

#[test]
fn image_builtins_are_strict_text_values_without_synthetic_events() {
    let (mut s, mut w) = launch();
    assert_eq!(
        s.host_mut()
            .call_host(
                147,
                &[
                    Value::Str("portrait".into()),
                    Value::Str("keeper_happy".into())
                ]
            )
            .unwrap(),
        Value::Bool(false)
    );
    click(&mut s, &mut w, 240.0, 125.0);
    tick(&mut s, &mut w);
    for value in [
        Value::Bool(true),
        Value::F64(1.0),
        Value::Str("absent".into()),
    ] {
        let before = s.host_ui().snapshot();
        assert_eq!(
            s.host_mut()
                .call_host(147, &[Value::Str("portrait".into()), value])
                .unwrap(),
            Value::Bool(false)
        );
        assert_eq!(s.host_ui().snapshot(), before);
    }
    for name in ["keeper_happy", "", "keeper"] {
        assert_eq!(
            s.host_mut()
                .call_host(
                    147,
                    &[Value::Str("portrait".into()), Value::Str(name.into())]
                )
                .unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            s.host_mut()
                .call_host(146, &[Value::Str("portrait".into())])
                .unwrap(),
            Value::Str(name.into())
        );
        assert_eq!(
            s.host_mut().call_host(148, &[]).unwrap(),
            Value::Bool(false)
        );
    }
}
#[test]
fn image_save_uses_named_ids_survives_asset_moves_and_legacy_restore_is_atomic() {
    let (mut s, mut w) = launch();
    click(&mut s, &mut w, 240.0, 125.0);
    tick(&mut s, &mut w);
    assert_eq!(
        s.host_mut()
            .call_host(
                147,
                &[
                    Value::Str("portrait".into()),
                    Value::Str("keeper_happy".into())
                ]
            )
            .unwrap(),
        Value::Bool(true)
    );
    let json = s.snapshot(&w).unwrap().to_json().unwrap();
    let saved = GameSave::from_json(&json).unwrap();
    let mut moved = project();
    assert!(moved.rewrite_resource_path("assets/ui/portraits.png", "assets/ui/moved.png") > 0);
    let (restored, _) = saved.restore(&moved, read, |_| None).unwrap();
    assert_eq!(
        widget(&restored, "dialogue", "portrait").image,
        "keeper_happy"
    );
    assert_eq!(
        restored.entity_script_state("ui", "starts"),
        Some(&Value::I64(1))
    );
    let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
    for rows in value["ui"]["widgets"].as_object_mut().unwrap().values_mut() {
        for row in rows.as_array_mut().unwrap() {
            row.as_object_mut().unwrap().remove("image");
        }
    }
    let (legacy, _) = GameSave::from_json(&value.to_string())
        .unwrap()
        .restore(&project(), read, |_| None)
        .unwrap();
    assert_eq!(widget(&legacy, "dialogue", "portrait").image, "keeper");
    let mut bad: serde_json::Value = serde_json::from_str(&json).unwrap();
    let row = bad["ui"]["widgets"]["dialogue"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|r| r["id"] == "portrait")
        .unwrap();
    row["image"] = "absent".into();
    assert!(GameSave::from_json(&bad.to_string())
        .unwrap()
        .restore(&project(), read, |_| None)
        .is_err());
    assert_eq!(s.snapshot(&w).unwrap().to_json().unwrap(), json);
}
