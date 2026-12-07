use super::*;
fn cfg() -> PlatformerConfig {
    PlatformerConfig::default()
}
fn ground() -> State {
    State {
        grounded: true,
        ..Default::default()
    }
}
fn movement(grounded: bool, ceiling: bool) -> CharacterMovement {
    CharacterMovement {
        start: [0.0; 2],
        translation: [0.0; 2],
        grounded,
        ceiling,
        wall_left: false,
        wall_right: false,
        sliding: false,
    }
}
#[test]
fn platformer_config_defaults_and_strict_numeric_settings() {
    assert_eq!(
        PlatformerConfig::from_value(&Value::Map(BTreeMap::new())).unwrap(),
        cfg()
    );
    for (key, value) in [
        ("unknown", Value::F64(1.0)),
        ("speed", Value::Bool(true)),
        ("gravity", Value::F64(f64::NAN)),
        ("jump_buffer", Value::F64(-1.0)),
        ("jump_cut", Value::F64(1.1)),
        ("slope_degrees", Value::F64(90.0)),
        ("one_way_mask", Value::F64(4.5)),
        ("one_way_mask", Value::F64(65536.0)),
        ("carry_platforms", Value::F64(1.0)),
        ("ignore_one_way", Value::Str("true".into())),
    ] {
        assert!(
            PlatformerConfig::from_value(&Value::Map(BTreeMap::from([(key.into(), value)])))
                .is_err(),
            "{key}"
        );
    }
    assert!(PlatformerConfig::from_value(&Value::Bool(false)).is_err());
    assert!(PlatformerConfig {
        coyote_time: 0.0,
        jump_buffer: 0.0,
        jump_cut: 0.0,
        ..cfg()
    }
    .validate()
    .is_ok());
}
#[test]
fn platformer_zero_windows_keep_grounded_edge_and_holding_never_repeats() {
    let cfg = PlatformerConfig {
        coyote_time: 0.0,
        jump_buffer: 0.0,
        ..cfg()
    };
    let (mut state, delta, jumped) = ground().prepare(cfg, 0.5, true);
    assert!(jumped);
    assert_eq!(delta[0], 1.0);
    assert_eq!(state.velocity_y, cfg.jump_speed);
    let mut count = 1;
    for _ in 0..100 {
        state.finish(movement(state.velocity_y <= 0.0, false));
        let (next, _, jumped) = state.prepare(cfg, 0.0, true);
        state = next;
        count += usize::from(jumped);
    }
    assert_eq!(count, 1);
    state.finish(movement(true, false));
    let released = state.prepare(cfg, 0.0, false).0;
    assert!(released.prepare(cfg, 0.0, true).2);
}
#[test]
fn platformer_coyote_window_expires_and_jump_consumes_it() {
    let (mut left, _, _) = ground().prepare(cfg(), 0.0, false);
    left.finish(movement(false, false));
    for _ in 0..2 {
        left = left.prepare(cfg(), 0.0, false).0;
    }
    let (jump, _, fired) = left.prepare(cfg(), 0.0, true);
    assert!(fired);
    assert_eq!(jump.coyote_remaining, 0.0);
    let released = jump.prepare(cfg(), 0.0, false).0;
    assert!(!released.prepare(cfg(), 0.0, true).2);
    for _ in 0..8 {
        left = left.prepare(cfg(), 0.0, false).0;
    }
    assert!(!left.prepare(cfg(), 0.0, true).2);
}
#[test]
fn platformer_released_buffer_fires_after_landing_once_and_expires() {
    let air = State {
        velocity_y: -10.0,
        ..Default::default()
    };
    let (pressed, _, fired) = air.prepare(cfg(), 0.0, true);
    assert!(!fired);
    let mut released = pressed.prepare(cfg(), 0.0, false).0;
    released.finish(movement(true, false));
    let (jump, _, fired) = released.prepare(cfg(), 0.0, false);
    assert!(fired);
    assert_eq!(jump.velocity_y, cfg().jump_speed * cfg().jump_cut);
    assert_eq!(jump.buffer_remaining, 0.0);
    let mut expired = pressed;
    for _ in 0..12 {
        expired = expired.prepare(cfg(), 0.0, false).0;
    }
    expired.finish(movement(true, false));
    assert!(!expired.prepare(cfg(), 0.0, false).2);
    let off = PlatformerConfig {
        jump_buffer: 0.0,
        ..cfg()
    };
    let mut unbuffered = air.prepare(off, 0.0, true).0;
    unbuffered.finish(movement(true, false));
    assert!(!unbuffered.prepare(off, 0.0, true).2);
}
#[test]
fn platformer_release_cut_ceiling_and_terminal_speed() {
    let launched = ground().prepare(cfg(), 0.0, true).0;
    let held = launched.prepare(cfg(), 0.0, true).0;
    let cut = launched.prepare(cfg(), 0.0, false).0;
    assert_eq!(cut.velocity_y, held.velocity_y * cfg().jump_cut);
    let next = cut.prepare(cfg(), 0.0, false).0;
    assert_eq!(
        next.velocity_y,
        cut.velocity_y - cfg().gravity * crate::play_clock::PLAY_STEP
    );
    let mut ceiling = held;
    ceiling.finish(movement(false, true));
    assert_eq!(ceiling.velocity_y, 0.0);
    let capped = PlatformerConfig {
        max_fall_speed: 100.0,
        ..cfg()
    };
    let mut falling = State::default();
    for _ in 0..120 {
        falling = falling.prepare(capped, 0.0, false).0;
    }
    assert_eq!(falling.velocity_y, -100.0);
}
#[test]
fn platformer_disabling_windows_discards_existing_grace() {
    let state = State {
        coyote_remaining: 0.5,
        buffer_remaining: 0.5,
        velocity_y: -10.0,
        ..Default::default()
    };
    let off = PlatformerConfig {
        coyote_time: 0.0,
        jump_buffer: 0.0,
        ..cfg()
    };
    let (next, _, jumped) = state.prepare(off, 0.0, false);
    assert!(!jumped);
    assert_eq!(next.coyote_remaining, 0.0);
    assert_eq!(next.buffer_remaining, 0.0);
}
#[test]
fn platformer_state_tagged_save_roundtrip_and_corruption_guards() {
    let state = State {
        velocity_y: 123.5,
        coyote_remaining: 0.05,
        buffer_remaining: 0.1,
        jump_held: true,
        grounded: false,
        ..Default::default()
    };
    let saved = crate::SaveValue::capture(&state.value()).unwrap();
    let json = serde_json::to_string(&saved).unwrap();
    let saved: crate::SaveValue = serde_json::from_str(&json).unwrap();
    assert_eq!(State::from_value(&saved.value().unwrap()).unwrap(), state);
    for (key, value) in [
        ("version", Value::I64(99)),
        ("velocity_y", Value::F64(f64::NAN)),
        ("coyote_remaining", Value::F64(-0.1)),
        ("grounded", Value::F64(1.0)),
    ] {
        let Value::Map(mut map) = state.value() else {
            unreachable!()
        };
        map.insert(key.into(), value);
        assert!(State::from_value(&Value::Map(map)).is_err(), "{key}");
    }
    assert!(state_key(&"x".repeat(201)).is_err());
    assert!(validate_saved("__kiln_platformer:actor", &Value::Bool(false)).is_err());
    assert!(validate_saved("normal_user_key", &Value::Bool(false)).is_ok());
}

#[test]
fn platformer_v1_state_migrates_without_losing_jump_timers_or_edges() {
    let state = State {
        velocity_y: 120.0,
        coyote_remaining: 0.04,
        buffer_remaining: 0.08,
        jump_held: true,
        ..Default::default()
    };
    let Value::Map(mut old) = state.value() else {
        unreachable!()
    };
    old.insert("version".into(), Value::I64(1));
    old.remove("support_source");
    old.remove("ignored_support");
    let restored = State::from_value(&Value::Map(old)).unwrap();
    assert!(restored.legacy_support);
    assert_eq!(restored.velocity_y, state.velocity_y);
    assert_eq!(restored.jump_held, state.jump_held);
    assert_eq!(restored.coyote_remaining, state.coyote_remaining);
    assert_eq!(restored.buffer_remaining, state.buffer_remaining);
    assert!(restored.support_source.is_empty());
    let Value::Map(current) = restored.value() else {
        unreachable!()
    };
    assert_eq!(current["version"], Value::I64(2));
}

#[test]
fn platformer_support_fields_roundtrip_and_reject_invalid_saved_ids() {
    let state = State {
        support_source: "lift".into(),
        ignored_support: "blocked".into(),
        ..Default::default()
    };
    assert_eq!(State::from_value(&state.value()).unwrap(), state);
    for bad in [Value::Bool(false), Value::Str("x".repeat(201))] {
        let Value::Map(mut fields) = state.value() else {
            unreachable!()
        };
        fields.insert("support_source".into(), bad);
        assert!(State::from_value(&Value::Map(fields)).is_err());
    }
    let config = PlatformerConfig::from_value(&Value::Map(BTreeMap::from([
        ("one_way_mask".into(), Value::I64(4)),
        ("carry_platforms".into(), Value::Bool(false)),
        ("ignore_one_way".into(), Value::Bool(true)),
    ])))
    .unwrap();
    assert_eq!(config.movement.one_way_mask, 4);
    assert!(config.movement.ignore_one_way);
    assert!(!config.carry_platforms);
}
