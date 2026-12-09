//! Shared capture, preferences and actual authored settings-script acceptance.
use kiln_core::{input::*, Project};
use kiln_ir::{HostContext, Value};
use kiln_runtime::{GameWorld, SliceSession, Sprite};
use std::sync::{Arc, Mutex};
#[derive(Default)]
struct Memory {
    preferences: Mutex<Option<String>>,
    slot: Mutex<Option<String>>,
    fail: Mutex<bool>,
}
impl kiln_runtime::storage::PlayerStorage for Memory {
    fn read_slot(&self, _: u32) -> Result<Option<String>, String> {
        Ok(self.slot.lock().unwrap().clone())
    }
    fn write_slot(&self, _: u32, data: &str) -> Result<(), String> {
        *self.slot.lock().unwrap() = Some(data.into());
        Ok(())
    }
    fn read_preferences(&self) -> Result<Option<String>, String> {
        Ok(self.preferences.lock().unwrap().clone())
    }
    fn write_preferences(&self, data: &str) -> Result<(), String> {
        if *self.fail.lock().unwrap() {
            Err("quota".into())
        } else {
            *self.preferences.lock().unwrap() = Some(data.into());
            Ok(())
        }
    }
}
fn project() -> Project {
    Project::from_toml(include_str!("../../samples/input_remapping_2d/kiln.toml")).unwrap()
}
fn read(path: &str) -> Result<String, String> {
    match path {
        "scripts/main.ks" => {
            Ok(include_str!("../../samples/input_remapping_2d/scripts/main.ks").into())
        }
        "scripts/ui.ks" => {
            Ok(include_str!("../../samples/input_remapping_2d/scripts/ui.ks").into())
        }
        _ => Err(path.into()),
    }
}
fn launch(storage: Arc<Memory>) -> (SliceSession, GameWorld) {
    let p = project();
    let mut s = SliceSession::with_scene_sources(&p, "main", read).unwrap();
    s.host_mut().set_storage(storage);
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
fn keys(s: &mut SliceSession, w: &mut GameWorld, keys: &[&str]) {
    s.host_mut()
        .set_pressed_keys(&keys.iter().map(|k| k.to_string()).collect::<Vec<_>>());
    tick(s, w);
}
fn edge(s: &mut SliceSession, w: &mut GameWorld, key: &str) {
    s.host_mut().queue_ui_key(key);
    keys(s, w, &[key]);
}
fn click(s: &mut SliceSession, w: &mut GameWorld, y: f32) {
    let h = s.host_mut();
    h.set_ui_pointer([0.0, 0.0, 320.0, 240.0], Some([160.0, y]), false);
    h.queue_ui_pointer([0.0, 0.0, 320.0, 240.0], [160.0, y], true);
    h.queue_ui_pointer([0.0, 0.0, 320.0, 240.0], [160.0, y], false);
    tick(s, w);
}
fn capture(s: &mut SliceSession, w: &mut GameWorld, key: &str) {
    keys(s, w, &[]);
    assert!(s.host_mut().start_input_rebind("fire", 0));
    edge(s, w, key);
    assert_eq!(s.host_mut().input_rebind_status(), "saved");
    keys(s, w, &[]);
}
fn action(s: &mut SliceSession) -> Value {
    s.host_mut()
        .call_host(50, &[Value::Str("fire".into())])
        .unwrap()
}
#[test]
fn actual_settings_capture_consumes_opening_keys_and_updates_shared_callbacks() {
    let storage = Arc::new(Memory::default());
    let (mut s, mut w) = launch(storage.clone());
    edge(&mut s, &mut w, "Enter");
    assert_eq!(s.host_mut().input_rebind_status(), "waiting");
    keys(&mut s, &mut w, &["Enter"]);
    assert_eq!(s.host_mut().input_rebind_status(), "waiting");
    keys(&mut s, &mut w, &[]);
    edge(&mut s, &mut w, "j");
    assert_eq!(s.host_mut().input_binding("fire", 0), "J");
    assert_eq!(s.host_mut().input_rebind_status(), "saved");
    assert_eq!(action(&mut s), Value::Bool(false));
    assert_eq!(s.root_script_state("fire"), Some(&Value::Bool(false)));
    assert_eq!(s.host_ui().active_screen(), "settings");
    keys(&mut s, &mut w, &[]);
    click(&mut s, &mut w, 190.0);
    assert_eq!(s.host_ui().active_screen(), "hud");
    keys(&mut s, &mut w, &["Space"]);
    assert_eq!(s.root_script_state("fire"), Some(&Value::Bool(false)));
    keys(&mut s, &mut w, &["KeyJ"]);
    assert_eq!(s.root_script_state("fire"), Some(&Value::Bool(true)));
    let (mut fresh, mut fw) = launch(storage);
    assert_eq!(fresh.host_mut().input_binding("fire", 0), "J");
    click(&mut fresh, &mut fw, 190.0);
    keys(&mut fresh, &mut fw, &["J"]);
    assert_eq!(fresh.root_script_state("fire"), Some(&Value::Bool(true)));
}
#[test]
fn chords_cancel_focus_quick_taps_and_gamepad_semantics_do_not_escape_capture() {
    let (mut s, mut w) = launch(Arc::new(Memory::default()));
    assert!(s.host_mut().start_input_rebind("fire", 0));
    keys(&mut s, &mut w, &["Control"]);
    s.host_mut().queue_ui_key("J");
    keys(&mut s, &mut w, &["Control", "J"]);
    assert_eq!(s.host_mut().input_binding("fire", 0), "Ctrl + J");
    keys(&mut s, &mut w, &[]);
    assert!(s.host_mut().start_input_rebind("fire", 0));
    edge(&mut s, &mut w, "Escape");
    assert_eq!(s.host_ui().active_screen(), "settings");
    assert_eq!(s.host_mut().input_rebind_status(), "cancelled");
    keys(&mut s, &mut w, &[]);
    assert!(s.host_mut().start_input_rebind("fire", 0));
    s.host_mut().reset_ui_input();
    assert_eq!(s.host_mut().input_rebind_status(), "cancelled");
    assert_eq!(s.host_mut().input_binding("fire", 0), "Ctrl + J");
    assert!(s.host_mut().start_input_rebind("fire", 0));
    s.host_mut().queue_ui_key("k");
    keys(&mut s, &mut w, &[]);
    assert_eq!(s.host_mut().input_binding("fire", 0), "K");
    assert!(s.host_mut().start_input_rebind("fire", 0));
    keys(&mut s, &mut w, &["GamepadAxis0:0.2"]);
    assert_eq!(s.host_mut().input_rebind_status(), "waiting");
    keys(&mut s, &mut w, &["GamepadBtn3", "GamepadAccept"]);
    assert_eq!(s.host_mut().input_binding("fire", 0), "GamepadBtn(3)");
    assert_eq!(s.host_ui().active_screen(), "settings");
    assert_eq!(action(&mut s), Value::Bool(false));
    keys(&mut s, &mut w, &[]);
    click(&mut s, &mut w, 190.0);
    keys(&mut s, &mut w, &["GamepadBtn3"]);
    assert_eq!(s.root_script_state("fire"), Some(&Value::Bool(true)));
}
#[test]
fn failed_writes_corrupt_overrides_and_reset_preserve_previous_bindings_and_bytes() {
    let storage = Arc::new(Memory::default());
    let (mut s, mut w) = launch(storage.clone());
    capture(&mut s, &mut w, "j");
    let old = storage.preferences.lock().unwrap().clone();
    *storage.fail.lock().unwrap() = true;
    assert!(s.host_mut().start_input_rebind("fire", 0));
    edge(&mut s, &mut w, "k");
    assert_eq!(s.host_mut().input_rebind_status(), "error");
    assert!(s.host_mut().input_rebind_error().contains("quota"));
    assert_eq!(s.host_mut().input_binding("fire", 0), "J");
    assert_eq!(*storage.preferences.lock().unwrap(), old);
    assert!(!s.host_mut().reset_input_bindings("fire"));
    assert_eq!(s.host_mut().input_binding("fire", 0), "J");
    *storage.fail.lock().unwrap() = false;
    *storage.preferences.lock().unwrap()=Some(r#"{"version":1,"input_bindings":{"fire":[{"binding_type":{"GamepadAxis":{"axis":0,"threshold":2.0}}}]}}"#.into());
    s.host_mut().set_storage(storage.clone());
    assert!(s.host_mut().preferences_error().is_some());
    assert!(!s.host_mut().reset_input_bindings("fire"));
    assert_eq!(s.host_mut().input_binding("fire", 0), "J");
    *storage.preferences.lock().unwrap() = old;
    s.host_mut().set_storage(storage.clone());
    s.host_mut()
        .set_player_setting("language", Value::Str("sq".into()))
        .unwrap();
    assert!(s.host_mut().reset_input_bindings("fire"));
    assert_eq!(s.host_mut().input_binding("fire", 0), "Space");
    assert_eq!(
        s.host_mut().player_setting("language"),
        Some(Value::Str("sq".into()))
    );
    let (mut fresh, _) = launch(storage);
    assert_eq!(fresh.host_mut().input_binding("fire", 0), "Space");
}
#[test]
fn gameplay_load_scene_transfer_and_repeated_default_install_do_not_roll_back_preferences() {
    let storage = Arc::new(Memory::default());
    let (mut s, mut w) = launch(storage.clone());
    capture(&mut s, &mut w, "j");
    s.save_game(&w, 0).unwrap();
    capture(&mut s, &mut w, "k");
    assert!(s.host_mut().start_input_rebind("fire", 0));
    s.load_game(&mut w, 0, &project(), read, |_| None).unwrap();
    tick(&mut s, &mut w);
    assert_eq!(s.host_mut().input_binding("fire", 0), "K");
    assert_eq!(s.host_mut().input_rebind_status(), "idle");
    assert_eq!(s.entity_script_state("ui", "starts"), Some(&Value::I64(1)));
    for _ in 0..3 {
        s.host_mut().set_action_map(project().action_map);
        tick(&mut s, &mut w);
        assert_eq!(s.host_mut().input_binding("fire", 0), "K");
    }
    let (mut next, mut nw) = launch(Arc::new(Memory::default()));
    s.transfer_game_data_to(&mut next);
    tick(&mut next, &mut nw);
    assert_eq!(next.host_mut().input_binding("fire", 0), "K");
    let legacy = Arc::new(Memory::default());
    *legacy.preferences.lock().unwrap() =
        Some(r#"{"version":1,"values":{"language":"sq"}}"#.into());
    let (mut fresh, _) = launch(legacy);
    assert_eq!(fresh.host_mut().input_binding("fire", 0), "Space");
}
#[test]
fn modifiers_axes_and_unknown_indices_are_deterministic_and_validated() {
    let mut map = ActionMap::new();
    map.add_action(
        Action::new("fire", "Fire")
            .with_binding(Binding::new(BindingType::Key("KeyJ".into())).with_ctrl()),
    );
    map.add_action(Action::new("move", "Move").with_binding(Binding::new(
        BindingType::GamepadAxis {
            axis: 0,
            threshold: 0.5,
        },
    )));
    let mut s = SliceSession::with_action_map("return 0;", map.clone()).unwrap();
    s.host_mut().set_pressed_keys(&["J".into()]);
    assert_eq!(action(&mut s), Value::Bool(false));
    s.host_mut()
        .set_pressed_keys(&["J".into(), "Control".into()]);
    assert_eq!(action(&mut s), Value::Bool(true));
    s.host_mut().set_pressed_keys(&[
        "GamepadAxis0:NaN".into(),
        "GamepadAxis0:0.2".into(),
        "GamepadAxis01:1.0".into(),
    ]);
    assert_eq!(
        s.host_mut()
            .call_host(51, &[Value::Str("move".into())])
            .unwrap(),
        Value::F64(0.0)
    );
    s.host_mut()
        .set_pressed_keys(&["GamepadAxis0:0.9".into(), "GamepadAxis0:-0.9".into()]);
    assert_eq!(
        s.host_mut()
            .call_host(51, &[Value::Str("move".into())])
            .unwrap(),
        Value::F64(1.0)
    );
    map.actions.get_mut("move").unwrap().bindings[0] = Binding::new(BindingType::GamepadAxis {
        axis: 0,
        threshold: f32::NAN,
    });
    assert!(!s.host_mut().set_action_map(map));
    assert!(!s.host_mut().start_input_rebind("unknown", 0));
    assert!(!s.host_mut().start_input_rebind("fire", 16));
    assert_eq!(s.host_mut().input_binding("unknown", 0), "");
    assert!(s
        .host_mut()
        .call_host(150, &[Value::Bool(false), Value::I64(0)])
        .is_err());
}

#[test]
fn capture_and_preferences_return_to_parent_after_attached_vm_failure() {
    let p = project();
    let mut s = SliceSession::with_scene_sources(&p, "main", |path| {
        if path == "scripts/ui.ks" {
            Ok(
                r#"if script_phase()=="start" {input_rebind("fire",0);array_get(array_new(),1);}"#
                    .into(),
            )
        } else {
            read(path)
        }
    })
    .unwrap();
    let storage = Arc::new(Memory::default());
    s.host_mut().set_storage(storage);
    let mut w = GameWorld::new();
    kiln_runtime::spawn_scene(&mut w, &p, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    assert!(s.step(&mut w, (0.0, 0.0), 1.0 / 60.0).is_err());
    assert_eq!(s.host_mut().input_rebind_status(), "waiting");
    edge(&mut s, &mut w, "j");
    assert_eq!(s.host_mut().input_binding("fire", 0), "J");
}

#[test]
fn paused_settings_receive_completion_events_without_running_gameplay() {
    let mut p = project();
    p.ui.screens.get_mut("settings").unwrap().pause_game = true;
    let mut s=SliceSession::with_scene_sources(&p,"main",|path| {
        if path=="scripts/ui.ks" {Ok(format!("{}\nif script_phase()==\"ui_event\" && ui_event_name()==\"input_rebind_saved\" {{state_set(\"completed\",true);}}",read(path)?))}else{read(path)}
    }).unwrap();
    s.host_mut().set_storage(Arc::new(Memory::default()));
    let mut w = GameWorld::new();
    kiln_runtime::spawn_scene(&mut w, &p, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    tick(&mut s, &mut w);
    click(&mut s, &mut w, 70.0);
    edge(&mut s, &mut w, "j");
    assert_eq!(
        s.entity_script_state("ui", "completed"),
        Some(&Value::Bool(true))
    );
    assert_eq!(s.host_mut().input_binding("fire", 0), "J");
    assert_eq!(s.root_script_state("ticks"), None);
    assert_eq!(s.entity_script_state("ui", "starts"), Some(&Value::I64(1)));
}
#[test]
fn capture_blocks_gameplay_axes_and_actions_without_a_modal_screen_until_release() {
    let mut s = SliceSession::with_action_map(
        "state_set(\"fire\",get_action(\"fire\"));state_set(\"axis\",get_input_x());",
        project().action_map,
    )
    .unwrap();
    s.host_mut().set_storage(Arc::new(Memory::default()));
    let mut w = GameWorld::new();
    assert!(s.host_mut().start_input_rebind("fire", 0));
    edge(&mut s, &mut w, "j");
    for _ in 0..2 {
        keys(&mut s, &mut w, &["j"]);
        assert_eq!(s.root_script_state("fire"), Some(&Value::Bool(false)));
        assert_eq!(s.root_script_state("axis"), Some(&Value::F64(0.0)));
    }
    keys(&mut s, &mut w, &[]);
    keys(&mut s, &mut w, &["j"]);
    assert_eq!(s.root_script_state("fire"), Some(&Value::Bool(true)));
    assert_eq!(s.root_script_state("axis"), Some(&Value::F64(1.0)));
}
