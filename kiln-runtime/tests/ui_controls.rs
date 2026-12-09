use kiln_core::{Project, Transform};
use kiln_ir::{HostContext, Value};
use kiln_runtime::{GameSave, GameWorld, SliceSession, SourceId, Sprite};
use kiln_ui::authored::UiValue;
use std::path::PathBuf;
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "kiln-ui-controls-{}-{}",
            std::process::id(),
            kiln_core::next_id()
        ));
        std::fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn project() -> Project {
    Project::from_toml(include_str!("../../samples/settings_controls_2d/kiln.toml")).unwrap()
}
fn read(path: &str) -> Result<String, String> {
    match path {
        "scripts/main.ks" => {
            Ok(include_str!("../../samples/settings_controls_2d/scripts/main.ks").into())
        }
        "scripts/ui.ks" => {
            Ok(include_str!("../../samples/settings_controls_2d/scripts/ui.ks").into())
        }
        _ => Err(path.into()),
    }
}
fn launch(dir: &Directory) -> (SliceSession, GameWorld) {
    let p = project();
    let mut s = SliceSession::with_scene_sources(&p, "main", read).unwrap();
    s.host_mut().set_save_dir(&dir.0);
    let mut w = GameWorld::new();
    kiln_runtime::spawn_scene(&mut w, &p, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    (s, w)
}
fn tick(s: &mut SliceSession, w: &mut GameWorld, axis: f64) {
    s.step(w, (axis, 0.0), 1.0 / 60.0).unwrap();
}
fn click(s: &mut SliceSession, w: &mut GameWorld, point: [f32; 2]) {
    let area = [0.0, 0.0, 320.0, 240.0];
    s.host_mut().set_ui_pointer(area, Some(point), false);
    for down in [true, false] {
        s.host_mut().queue_ui_pointer(area, point, down);
    }
    tick(s, w, 1.0);
}
fn x(w: &GameWorld) -> f32 {
    w.world_ref()
        .query::<(&SourceId, &Transform)>()
        .iter()
        .find(|(id, _)| id.0 == "hero")
        .unwrap()
        .1
        .position
        .x
}

#[test]
fn real_settings_script_receives_typed_coalesced_events_and_captures_gameplay() {
    let dir = Directory::new();
    let (mut s, mut w) = launch(&dir);
    tick(&mut s, &mut w, 1.0);
    assert_eq!(x(&w), 40.0);
    assert_eq!(s.entity_script_state("ui", "starts"), Some(&Value::I64(1)));
    s.host_mut().set_pressed_keys(&["Space".into()]);
    click(&mut s, &mut w, [170.0, 65.0]);
    click(&mut s, &mut w, [120.0, 110.0]);
    assert_eq!(s.host_ui().value("speed"), Some(UiValue::Number(90.0)));
    assert_eq!(s.host_ui().value("tint"), Some(UiValue::Boolean(true)));
    assert_eq!(
        s.entity_script_state("ui", "speed_events"),
        Some(&Value::I64(1))
    );
    assert_eq!(
        s.entity_script_state("ui", "tint_events"),
        Some(&Value::I64(1))
    );
    assert_eq!(
        s.host_mut().player_setting("control_speed"),
        Some(Value::F64(90.0))
    );
    assert_eq!(
        s.host_mut().player_setting("control_tint"),
        Some(Value::Bool(true))
    );
    assert_eq!(s.root_script_state("axis"), Some(&Value::F64(0.0)));
    assert_eq!(s.root_script_state("fire"), Some(&Value::Bool(false)));
    assert_eq!(x(&w), 40.0);
    s.host_mut().set_pressed_keys(&[]);
    click(&mut s, &mut w, [250.0, 180.0]);
    assert_eq!(s.host_ui().active_screen(), "hud");
    let before = x(&w);
    for _ in 0..60 {
        tick(&mut s, &mut w, 1.0);
    }
    assert!((x(&w) - before - 90.0).abs() < 0.001);
}

#[test]
fn fresh_session_reads_independent_preferences_and_save_load_does_not_restart_controller() {
    let dir = Directory::new();
    let (mut s, mut w) = launch(&dir);
    tick(&mut s, &mut w, 0.0);
    click(&mut s, &mut w, [170.0, 65.0]);
    click(&mut s, &mut w, [120.0, 110.0]);
    let (mut fresh, mut fw) = launch(&dir);
    tick(&mut fresh, &mut fw, 0.0);
    assert_eq!(fresh.host_ui().value("speed"), Some(UiValue::Number(90.0)));
    assert_eq!(fresh.host_ui().value("tint"), Some(UiValue::Boolean(true)));
    let saved = GameSave::from_json(&s.snapshot(&w).unwrap().to_json().unwrap()).unwrap();
    let (mut loaded, mut lw) = saved.restore(&project(), read, |_| None).unwrap();
    loaded.host_mut().set_save_dir(&dir.0);
    for _ in 0..3 {
        tick(&mut loaded, &mut lw, 0.0);
    }
    assert_eq!(loaded.host_ui().value("speed"), Some(UiValue::Number(90.0)));
    assert_eq!(
        loaded.entity_script_state("ui", "starts"),
        Some(&Value::I64(1))
    );
    assert_eq!(
        loaded.entity_script_state("ui", "speed_events"),
        Some(&Value::I64(1))
    );
    let before = loaded.snapshot(&lw).unwrap();
    let mut invalid = before.clone();
    invalid
        .ui
        .widgets
        .get_mut("settings")
        .unwrap()
        .iter_mut()
        .find(|w| w.id == "speed")
        .unwrap()
        .slider_value = Some(f64::NAN);
    assert!(invalid.restore(&project(), read, |_| None).is_err());
    assert_eq!(
        loaded.snapshot(&lw).unwrap().to_json().unwrap(),
        before.to_json().unwrap()
    );
}

#[test]
fn builtin_validation_does_not_publish_bad_values_or_make_synthetic_events() {
    let dir = Directory::new();
    let (mut s, mut w) = launch(&dir);
    tick(&mut s, &mut w, 0.0);
    for value in [
        Value::Bool(true),
        Value::F64(f64::NAN),
        Value::F64(999.0),
        Value::Str("bad".into()),
    ] {
        assert_eq!(
            s.host_mut()
                .call_host(147, &[Value::Str("speed".into()), value])
                .unwrap(),
            Value::Bool(false)
        );
    }
    assert_eq!(
        s.host_mut()
            .call_host(147, &[Value::Str("speed".into()), Value::F64(94.0)])
            .unwrap(),
        Value::Bool(true)
    );
    assert_eq!(
        s.host_mut()
            .call_host(146, &[Value::Str("speed".into())])
            .unwrap(),
        Value::F64(90.0)
    );
    tick(&mut s, &mut w, 0.0);
    assert_eq!(s.entity_script_state("ui", "speed_events"), None);
    assert_eq!(
        s.host_mut().call_host(148, &[]).unwrap(),
        Value::Bool(false)
    );
}

#[test]
fn legacy_json_without_control_fields_uses_authored_defaults_and_corrupt_values_refuse_restore() {
    let dir = Directory::new();
    let (mut s, mut w) = launch(&dir);
    tick(&mut s, &mut w, 0.0);
    let mut json = serde_json::to_value(s.snapshot(&w).unwrap()).unwrap();
    for row in json["ui"]["widgets"]["settings"].as_array_mut().unwrap() {
        row.as_object_mut().unwrap().remove("slider_value");
        row.as_object_mut().unwrap().remove("checked");
    }
    let saved = GameSave::from_json(&json.to_string()).unwrap();
    let (loaded, _) = saved.restore(&project(), read, |_| None).unwrap();
    assert_eq!(loaded.host_ui().value("speed"), Some(UiValue::Number(40.0)));
    assert_eq!(
        loaded.host_ui().value("tint"),
        Some(UiValue::Boolean(false))
    );
    let row = json["ui"]["widgets"]["settings"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["id"] == "speed")
        .unwrap();
    row["slider_value"] = serde_json::json!(999);
    assert!(GameSave::from_json(&json.to_string())
        .unwrap()
        .restore(&project(), read, |_| None)
        .is_err());
}
