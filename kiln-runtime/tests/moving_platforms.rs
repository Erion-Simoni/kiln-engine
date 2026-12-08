#![cfg(feature = "physics")]
use kiln_core::{physics_data::*, Component, Entity, Project, Scene, Transform};
use kiln_ir::Value;
use kiln_runtime::{
    GameSave, GameWorld, GlobalTransform, SaveValue, SliceSession, SourceId, Sprite,
};
const KEY: &str = "__kiln_platformer:rider";
const SOURCE: &str = r#"
let c=dict_new();c=dict_set(c,"speed",10.0);c=dict_set(c,"jump_speed",10.0);
c=dict_set(c,"gravity",20.0);c=dict_set(c,"max_fall_speed",20.0);
c=dict_set(c,"snap_distance",0.2);c=dict_set(c,"one_way_mask",4);
c=dict_set(c,"ignore_one_way",game_get("drop",false));
c=dict_set(c,"carry_platforms",game_get("carry",true));
state_set("motion",platformer_move("rider",game_get("axis",0.0),game_get("jump",false),c));
"#;
fn object(
    id: &str,
    pos: [f32; 2],
    shape: ColliderShape,
    kind: RigidBodyType,
    velocity: [f32; 2],
    layer: u16,
    mask: u16,
) -> Entity {
    Entity {
        id: id.into(),
        name: id.into(),
        components: vec![
            Component::Transform {
                x: pos[0],
                y: pos[1],
                rotation: 0.0,
                scale: 1.0,
            },
            Component::Physics {
                body: RigidBody2D {
                    body_type: kind,
                    linear_velocity: velocity,
                    gravity_scale: 0.0,
                    ..Default::default()
                },
                collider: Collider2D {
                    shape,
                    layer,
                    mask,
                    ..Default::default()
                },
            },
        ],
    }
}
fn rect(x: f32, y: f32) -> ColliderShape {
    ColliderShape::Rectangle {
        half_width: x,
        half_height: y,
    }
}
fn fixture(velocity: [f32; 2], one_way: bool) -> Project {
    let mut p = Project {
        id: "moving-platforms-test".into(),
        ..Default::default()
    };
    p.scenes.insert(
        "main".into(),
        Scene {
            id: "main".into(),
            name: "Platforms".into(),
            script: Some("main.ks".into()),
            nested_scenes: vec![],
            entities: vec![
                object(
                    "platform",
                    [0.0, 0.0],
                    rect(4.0, 1.0),
                    RigidBodyType::Kinematic,
                    velocity,
                    if one_way { 4 } else { 2 },
                    1,
                ),
                object(
                    "rider",
                    [0.0, 2.02],
                    ColliderShape::Capsule {
                        half_height: 0.5,
                        radius: 0.5,
                    },
                    RigidBodyType::Kinematic,
                    [0.0; 2],
                    1,
                    6,
                ),
                object(
                    "floor",
                    [0.0, -5.0],
                    rect(100.0, 0.5),
                    RigidBodyType::Static,
                    [0.0; 2],
                    2,
                    1,
                ),
            ],
        },
    );
    p
}
fn launch(p: &Project) -> (SliceSession, GameWorld) {
    let session = SliceSession::with_scene_sources(p, "main", |_| Ok(SOURCE.into())).unwrap();
    let mut world = GameWorld::new();
    kiln_runtime::spawn_scene(&mut world, p, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    (session, world)
}
fn entity(world: &GameWorld, id: &str) -> hecs::Entity {
    world
        .world_ref()
        .query::<(hecs::Entity, &SourceId)>()
        .iter()
        .find(|(_, s)| s.0 == id)
        .unwrap()
        .0
}
fn pos(world: &GameWorld, id: &str) -> [f32; 2] {
    world
        .world_ref()
        .get::<&GlobalTransform>(entity(world, id))
        .unwrap()
        .position
        .to_array()
}
fn tick(s: &mut SliceSession, w: &mut GameWorld) {
    s.step(w, (0.0, 0.0), 1.0 / 60.0).unwrap();
}
fn field<'a>(s: &'a SliceSession, key: &str) -> &'a Value {
    let Some(Value::Map(m)) = s.root_script_state("motion") else {
        panic!("No motion result")
    };
    m.get(key).unwrap()
}
fn number(s: &SliceSession, key: &str) -> f64 {
    field(s, key).to_f64().unwrap()
}
fn flag(s: &SliceSession, key: &str) -> bool {
    field(s, key) == &Value::Bool(true)
}
fn state_flag(s: &mut SliceSession, key: &str, value: bool) {
    s.host_mut()
        .set_game_value(key, Value::Bool(value))
        .unwrap();
}

#[test]
fn rider_acquires_first_tick_and_tracks_horizontal_up_and_down_supports() {
    for velocity in [[6.0, 0.0], [-6.0, 0.0], [0.0, 6.0], [0.0, -1.0]] {
        for one_way in [false, true] {
            let p = fixture(velocity, one_way);
            let (mut s, mut w) = launch(&p);
            for _ in 0..60 {
                tick(&mut s, &mut w);
                let rider = pos(&w, "rider");
                let platform = pos(&w, "platform");
                assert!(
                    (rider[0] - platform[0]).abs() < 0.001,
                    "{velocity:?} {one_way}: {rider:?} {platform:?}"
                );
                assert!(
                    (rider[1] - platform[1] - 2.02).abs() < 0.001,
                    "{velocity:?} {one_way}: {rider:?} {platform:?}"
                );
                assert!(flag(&s, "grounded"));
                assert_eq!(field(&s, "support_entity"), &Value::Str("platform".into()));
            }
        }
    }
}
#[test]
fn one_way_upward_pass_landing_drop_and_default_solid_policy_use_real_geometry() {
    use kiln_runtime::character::CharacterOptions;
    use kiln_runtime::physics::{sync_physics_with_ecs, PhysicsWorld};
    let mut p = fixture([0.0; 2], true);
    let (_, mut w) = launch(&p);
    let hero = entity(&w, "rider");
    w.world_mut()
        .get::<&mut Transform>(hero)
        .unwrap()
        .position
        .y = -2.0;
    let mut physics = PhysicsWorld::new();
    sync_physics_with_ecs(&mut physics, &mut w);
    let opts = CharacterOptions {
        one_way_mask: 4,
        ..Default::default()
    };
    let up = physics
        .character_movement("rider", [0.0, 8.0], opts)
        .unwrap();
    assert!(up.translation[1] > 7.99 && !up.ceiling);
    let solid = physics
        .character_movement("rider", [0.0, 8.0], CharacterOptions::default())
        .unwrap();
    assert!(solid.ceiling && solid.translation[1] < 0.01);
    w.world_mut()
        .get::<&mut Transform>(hero)
        .unwrap()
        .position
        .y = 4.0;
    sync_physics_with_ecs(&mut physics, &mut w);
    let landing = physics
        .character_movement("rider", [0.0, -8.0], opts)
        .unwrap();
    assert!(landing.grounded);
    assert!((4.0 + landing.translation[1] - 2.02).abs() < 0.001);
    let drop = physics
        .character_movement(
            "rider",
            [0.0, -10.0],
            CharacterOptions {
                ignore_one_way: true,
                ..opts
            },
        )
        .unwrap();
    assert!(drop.grounded);
    assert!((4.0 + drop.translation[1] + 3.48).abs() < 0.001);
    assert_eq!(
        physics
            .raycast_hit([0.0, -3.0], [0.0, 1.0], 10.0, 4, None, false)
            .unwrap()
            .source_id,
        "platform"
    );
    // Layer selection remains an authored, serializable property.
    p.scenes.get_mut("main").unwrap().name = "roundtrip".into();
    assert!(Project::from_toml(&p.to_toml().unwrap()).is_ok());
}
#[test]
fn jump_applies_current_support_motion_then_detaches_and_drop_does_not_reacquire() {
    for dropping in [false, true] {
        let p = fixture([6.0, 0.0], dropping);
        let (mut s, mut w) = launch(&p);
        for _ in 0..3 {
            tick(&mut s, &mut w);
        }
        let before = pos(&w, "rider");
        state_flag(&mut s, if dropping { "drop" } else { "jump" }, true);
        tick(&mut s, &mut w);
        let detached = pos(&w, "rider");
        assert_eq!(field(&s, "support_entity"), &Value::Str(String::new()));
        if dropping {
            assert!((detached[0] - before[0]).abs() < 0.001);
        } else {
            assert!(flag(&s, "jumped"));
            assert!(detached[0] > before[0] + 0.09);
        }
        for _ in 0..12 {
            tick(&mut s, &mut w);
            assert!((pos(&w, "rider")[0] - detached[0]).abs() < 0.001);
        }
        if dropping {
            state_flag(&mut s, "drop", false);
            for _ in 0..60 {
                tick(&mut s, &mut w);
            }
            assert!((pos(&w, "rider")[1] + 3.48).abs() < 0.001);
        }
    }
}
#[test]
fn horizontal_carry_clips_at_walls_without_losing_usable_platform_ground() {
    let mut p = fixture([60.0, 0.0], false);
    if let Component::Physics { collider, .. } =
        &mut p.scenes.get_mut("main").unwrap().entities[0].components[1]
    {
        collider.shape = rect(50.0, 1.0);
    }
    p.scenes.get_mut("main").unwrap().entities.push(object(
        "wall",
        [3.0, 3.0],
        rect(0.2, 5.0),
        RigidBodyType::Static,
        [0.0; 2],
        2,
        1,
    ));
    let (mut s, mut w) = launch(&p);
    for _ in 0..12 {
        tick(&mut s, &mut w);
        assert!(pos(&w, "rider")[0] < 2.29);
    }
    assert!(flag(&s, "wall_right") && flag(&s, "grounded"));
    assert_eq!(field(&s, "support_entity"), &Value::Str("platform".into()));
    assert!(number(&s, "carry_dx") < 0.01);
}
#[test]
fn upward_carry_cannot_push_rider_through_ceiling_and_detaches_until_separated() {
    let mut p = fixture([0.0, 6.0], false);
    p.scenes.get_mut("main").unwrap().entities.push(object(
        "ceiling",
        [0.0, 4.0],
        rect(10.0, 0.1),
        RigidBodyType::Static,
        [0.0; 2],
        2,
        1,
    ));
    let (mut s, mut w) = launch(&p);
    let mut ceiling = false;
    for _ in 0..120 {
        tick(&mut s, &mut w);
        ceiling |= flag(&s, "ceiling");
        assert!(pos(&w, "rider")[1] < 2.89, "{:?}", pos(&w, "rider"));
    }
    assert!(ceiling);
    assert!((pos(&w, "rider")[1] + 3.48).abs() < 0.001);
    assert_eq!(field(&s, "support_entity"), &Value::Str(String::new()));
}
#[test]
fn removing_support_or_changing_masks_or_sensor_status_stops_carrying() {
    for change in ["remove", "mask", "sensor"] {
        let p = fixture([6.0, 0.0], false);
        let (mut s, mut w) = launch(&p);
        for _ in 0..3 {
            tick(&mut s, &mut w);
        }
        let before = pos(&w, "rider");
        let platform = entity(&w, "platform");
        let rider = entity(&w, "rider");
        match change {
            "remove" => {
                w.world_mut().despawn(platform).unwrap();
            }
            "mask" => w.world_mut().get::<&mut Collider2D>(rider).unwrap().mask = 0,
            _ => {
                w.world_mut()
                    .get::<&mut Collider2D>(platform)
                    .unwrap()
                    .is_sensor = true
            }
        }
        tick(&mut s, &mut w);
        assert_eq!(field(&s, "support_entity"), &Value::Str(String::new()));
        assert!((pos(&w, "rider")[0] - before[0]).abs() < 0.001, "{change}");
    }
}
#[test]
fn carry_toggle_and_render_cadence_preserve_fixed_tick_results() {
    let p = fixture([6.0, 0.0], true);
    let mut finals = Vec::new();
    for fps in [30, 60, 144] {
        let (mut s, mut w) = launch(&p);
        let mut clock = kiln_runtime::play_clock::PlayClock::default();
        for _ in 0..fps * 2 {
            for _ in 0..clock.advance(1.0 / fps as f64) {
                tick(&mut s, &mut w);
            }
        }
        finals.push((pos(&w, "rider"), pos(&w, "platform")));
        assert!(flag(&s, "grounded"));
    }
    assert_eq!(finals[0], finals[1]);
    assert_eq!(finals[1], finals[2]);
    let (mut s, mut w) = launch(&p);
    state_flag(&mut s, "carry", false);
    for _ in 0..10 {
        tick(&mut s, &mut w);
    }
    assert!(pos(&w, "rider")[0].abs() < 0.001);
}
#[test]
fn moving_support_save_and_legacy_state_reacquire_match_future_positions() {
    let p = fixture([6.0, 0.0], true);
    let (mut original, mut w) = launch(&p);
    for _ in 0..30 {
        tick(&mut original, &mut w);
    }
    let saved = GameSave::from_json(&original.snapshot(&w).unwrap().to_json().unwrap()).unwrap();
    let (mut restored, mut rw) = saved.restore(&p, |_| Ok(SOURCE.into()), |_| None).unwrap();
    let mut old = saved.clone();
    let Some(SaveValue::Dictionary(fields)) = old.root.values.get_mut(KEY) else {
        unreachable!()
    };
    fields.insert("version".into(), SaveValue::Integer(1));
    fields.remove("support_source");
    fields.remove("ignored_support");
    let (mut legacy, mut lw) = old.restore(&p, |_| Ok(SOURCE.into()), |_| None).unwrap();
    for _ in 0..60 {
        tick(&mut original, &mut w);
        tick(&mut restored, &mut rw);
        tick(&mut legacy, &mut lw);
        for id in ["rider", "platform"] {
            assert_eq!(pos(&w, id), pos(&rw, id));
            assert_eq!(pos(&w, id), pos(&lw, id));
        }
        assert_eq!(
            original.root_script_state(KEY),
            restored.root_script_state(KEY)
        );
        assert_eq!(
            original.root_script_state(KEY),
            legacy.root_script_state(KEY)
        );
    }
}

#[test]
fn failed_callback_never_publishes_prepared_platform_carry_or_support_state() {
    let p = fixture([6.0, 0.0], false);
    let (_, mut w) = launch(&p);
    let source = format!("{SOURCE}if game_get(\"fail\",false) {{let bad=1/0;}}");
    let mut s = SliceSession::with_scene_sources(&p, "main", |_| Ok(source.clone())).unwrap();
    for _ in 0..3 {
        tick(&mut s, &mut w);
    }
    let before = pos(&w, "rider");
    let memory = s.root_script_state(KEY).cloned();
    state_flag(&mut s, "fail", true);
    assert!(s.step(&mut w, (0.0, 0.0), 1.0 / 60.0).is_err());
    assert_eq!(pos(&w, "rider"), before);
    assert_eq!(s.root_script_state(KEY), memory.as_ref());
    assert!(pos(&w, "platform")[0] > before[0]);
}

#[test]
fn ambiguous_support_identity_does_not_attach_a_rider_to_a_different_body() {
    let p = fixture([6.0, 0.0], false);
    let (mut s, mut w) = launch(&p);
    for _ in 0..3 {
        tick(&mut s, &mut w);
    }
    let before = pos(&w, "rider");
    w.world_mut().spawn((
        SourceId::new("platform"),
        Transform::new(40.0, 0.0),
        RigidBody2D {
            body_type: RigidBodyType::Kinematic,
            gravity_scale: 0.0,
            ..Default::default()
        },
        Collider2D {
            shape: rect(4.0, 1.0),
            layer: 2,
            mask: 1,
            ..Default::default()
        },
    ));
    tick(&mut s, &mut w);
    assert_eq!(field(&s, "support_entity"), &Value::Str(String::new()));
    assert!((pos(&w, "rider")[0] - before[0]).abs() < 0.001);
}

#[test]
fn saved_platform_scene_proves_carry_jump_landing_and_drop_at_varied_render_rates() {
    let p = Project::from_toml(include_str!("../../samples/platforms_2d/kiln.toml")).unwrap();
    let mut finals = Vec::new();
    let read = |path: &str| match path {
        "scripts/main.ks" => Ok(include_str!("../../samples/platforms_2d/scripts/main.ks").into()),
        "scripts/hero.ks" => Ok(include_str!("../../samples/platforms_2d/scripts/hero.ks").into()),
        "scripts/settings.ks" => {
            Ok(include_str!("../../samples/platforms_2d/scripts/settings.ks").into())
        }
        _ => Err(path.to_owned()),
    };
    for fps in [30, 60, 144] {
        let mut s = SliceSession::with_scene_sources(&p, "main", read).unwrap();
        let mut w = GameWorld::new();
        kiln_runtime::spawn_scene(&mut w, &p, "main", &mut |_, c, _| {
            Sprite::new(c[0], c[1], c[2], c[3])
        });
        let mut clock = kiln_runtime::play_clock::PlayClock::default();
        for _ in 0..fps * 6 {
            for _ in 0..clock.advance(1.0 / fps as f64) {
                tick(&mut s, &mut w);
            }
        }
        for key in [
            "horizontal_carried",
            "lift_carried",
            "lift_dropped",
            "one_way_landed",
            "shelf_dropped",
        ] {
            assert_eq!(
                s.host_mut().game_value(key),
                Some(&Value::Bool(true)),
                "{fps}: {key}; lift={:?}, jumper={:?}",
                pos(&w, "lift_rider"),
                pos(&w, "jumper")
            );
        }
        assert_eq!(s.root_script_state("passed"), Some(&Value::Bool(true)));
        finals.push(
            [
                "rider",
                "lift_rider",
                "jumper",
                "player",
                "transport",
                "lift",
            ]
            .map(|id| pos(&w, id)),
        );
    }
    assert_eq!(finals[0], finals[1]);
    assert_eq!(finals[1], finals[2]);
}
