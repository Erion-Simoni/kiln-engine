#![cfg(feature = "physics")]
use kiln_core::{physics_data::*, Component, Entity, Project, Scene, Vec2};
use kiln_ir::Value;
use kiln_runtime::{
    GameSave, GameWorld, GlobalTransform, SaveValue, SliceSession, SourceId, Sprite,
};

const KEY: &str = "__kiln_platformer:rider";
const SOURCE: &str = r#"
let c=dict_new();c=dict_set(c,"speed",10.0);c=dict_set(c,"jump_speed",10.0);
c=dict_set(c,"gravity",20.0);c=dict_set(c,"max_fall_speed",20.0);
c=dict_set(c,"snap_distance",0.2);c=dict_set(c,"one_way_mask",4);
c=dict_set(c,"carry_platforms",game_get("carry",true));
state_set("motion",platformer_move("rider",0.0,game_get("jump",false),c));
if game_get("fail",false) {let bad=1/0;}
"#;
fn object(id: &str, p: [f32; 2], shape: ColliderShape, kind: RigidBodyType) -> Entity {
    Entity {
        id: id.into(),
        name: id.into(),
        components: vec![
            Component::Transform {
                x: p[0],
                y: p[1],
                rotation: 0.0,
                scale: 1.0,
            },
            Component::Physics {
                body: RigidBody2D {
                    body_type: kind,
                    gravity_scale: 0.0,
                    ..Default::default()
                },
                collider: Collider2D {
                    shape,
                    layer: if id == "rider" { 1 } else { 2 },
                    mask: if id == "rider" { 6 } else { 1 },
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
fn project(rate: f32, capsule: bool) -> Project {
    let mut platform = object(
        "platform",
        [0.0, 0.0],
        rect(4.0, 1.0),
        RigidBodyType::Kinematic,
    );
    if let Component::Physics { body, .. } = &mut platform.components[1] {
        body.angular_velocity = rate;
    }
    let rider = object(
        "rider",
        [2.0, if capsule { 2.02 } else { 1.52 }],
        if capsule {
            ColliderShape::Capsule {
                half_height: 0.5,
                radius: 0.5,
            }
        } else {
            ColliderShape::Circle { radius: 0.5 }
        },
        RigidBodyType::Kinematic,
    );
    let mut p = Project {
        id: "angular-platform-tests".into(),
        ..Default::default()
    };
    p.scenes.insert(
        "main".into(),
        Scene {
            id: "main".into(),
            name: "Angular support".into(),
            script: Some("main.ks".into()),
            nested_scenes: vec![],
            entities: vec![
                platform,
                rider,
                object(
                    "floor",
                    [0.0, -5.0],
                    rect(100.0, 0.5),
                    RigidBodyType::Static,
                ),
            ],
        },
    );
    p
}
fn launch(p: &Project) -> (SliceSession, GameWorld) {
    let s = SliceSession::with_scene_sources(p, "main", |_| Ok(SOURCE.into())).unwrap();
    let mut w = GameWorld::new();
    kiln_runtime::spawn_scene(&mut w, p, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    (s, w)
}
fn entity(w: &GameWorld, id: &str) -> hecs::Entity {
    w.world_ref()
        .query::<(hecs::Entity, &SourceId)>()
        .iter()
        .find(|(_, s)| s.0 == id)
        .unwrap()
        .0
}
fn position(w: &GameWorld, id: &str) -> Vec2 {
    w.world_ref()
        .get::<&GlobalTransform>(entity(w, id))
        .unwrap()
        .position
}
fn angle(w: &GameWorld, id: &str) -> f32 {
    w.world_ref()
        .get::<&GlobalTransform>(entity(w, id))
        .unwrap()
        .rotation
}
fn tick(s: &mut SliceSession, w: &mut GameWorld) {
    s.step(w, (0.0, 0.0), 1.0 / 60.0).unwrap();
}
fn field<'a>(s: &'a SliceSession, key: &str) -> &'a Value {
    let Some(Value::Map(m)) = s.root_script_state("motion") else {
        panic!("No movement")
    };
    m.get(key).unwrap()
}
fn number(s: &SliceSession, key: &str) -> f32 {
    field(s, key).to_f64().unwrap() as f32
}

#[test]
fn initial_angular_carry_matches_the_support_transform_in_both_directions() {
    for rate in [-0.3, 0.3] {
        let (mut s, mut w) = launch(&project(rate, false));
        let start = position(&w, "rider");
        tick(&mut s, &mut w);
        let expected = start.rotate(Vec2::from_angle(angle(&w, "platform"))) - start;
        assert!((number(&s, "carry_dx") - expected.x).abs() < 0.00001);
        assert!((number(&s, "carry_dy") - expected.y).abs() < 0.00001);
        assert_eq!(field(&s, "support_entity"), &Value::Str("platform".into()));
        assert_eq!(field(&s, "grounded"), &Value::Bool(true));
        assert_eq!(angle(&w, "rider"), 0.0);
    }
}

#[test]
fn upright_circle_and_capsule_remain_supported_on_walkable_rotation() {
    for rate in [-0.3, 0.3] {
        for capsule in [false, true] {
            let (mut s, mut w) = launch(&project(rate, capsule));
            for _ in 0..60 {
                tick(&mut s, &mut w);
                assert_eq!(field(&s, "grounded"), &Value::Bool(true));
                assert_eq!(field(&s, "support_entity"), &Value::Str("platform".into()));
                assert_eq!(angle(&w, "rider"), 0.0);
            }
            let local = position(&w, "rider").rotate(Vec2::from_angle(-angle(&w, "platform")));
            assert!(
                (local.x - 2.0).abs() < 0.3,
                "{rate} capsule={capsule}: {local:?}"
            );
        }
    }
}

#[test]
fn jumping_detaches_and_carry_opt_out_or_rotating_one_way_do_not_transport() {
    let p = project(0.3, false);
    let (mut s, mut w) = launch(&p);
    tick(&mut s, &mut w);
    s.host_mut()
        .set_game_value("jump", Value::Bool(true))
        .unwrap();
    tick(&mut s, &mut w);
    assert!(number(&s, "carry_dy") > 0.0);
    assert_eq!(field(&s, "jumped"), &Value::Bool(true));
    assert_eq!(field(&s, "support_entity"), &Value::Str(String::new()));
    tick(&mut s, &mut w);
    assert_eq!(number(&s, "carry_dx"), 0.0);
    assert_eq!(number(&s, "carry_dy"), 0.0);
    let (mut s, mut w) = launch(&p);
    s.host_mut()
        .set_game_value("carry", Value::Bool(false))
        .unwrap();
    tick(&mut s, &mut w);
    assert_eq!(number(&s, "carry_dx"), 0.0);
    assert_eq!(number(&s, "carry_dy"), 0.0);
    let mut p = project(0.3, false);
    if let Component::Physics { collider, .. } =
        &mut p.scenes.get_mut("main").unwrap().entities[0].components[1]
    {
        collider.layer = 4;
    }
    let (mut s, mut w) = launch(&p);
    tick(&mut s, &mut w);
    assert_eq!(number(&s, "carry_dx"), 0.0);
    assert_eq!(number(&s, "carry_dy"), 0.0);
    assert_eq!(field(&s, "support_entity"), &Value::Str(String::new()));
}

#[test]
fn rotating_ceiling_compression_detaches_without_teleporting_through_the_ceiling() {
    let mut p = project(6.0, false);
    p.scenes.get_mut("main").unwrap().entities.push(object(
        "ceiling",
        [0.0, 2.2],
        rect(10.0, 0.1),
        RigidBodyType::Static,
    ));
    let (mut s, mut w) = launch(&p);
    let mut ceiling = false;
    for _ in 0..60 {
        tick(&mut s, &mut w);
        ceiling |= field(&s, "ceiling") == &Value::Bool(true);
        assert!(position(&w, "rider").y < 1.61);
    }
    assert!(ceiling);
}

#[test]
fn curved_carry_checks_an_obstacle_outside_the_direct_start_end_chord() {
    let mut p = project(6.0, false);
    let scene = p.scenes.get_mut("main").unwrap();
    if let Component::Physics { collider, .. } = &mut scene.entities[0].components[1] {
        collider.shape = rect(30.0, 1.0);
    }
    if let Component::Transform { x, .. } = &mut scene.entities[1].components[0] {
        *x = 20.0;
    }
    let mid = Vec2::new(20.0, 1.52).rotate(Vec2::from_angle(0.05));
    let obstacle = mid + mid.normalize() * 0.5;
    scene.entities.push(object(
        "arc_obstacle",
        obstacle.to_array(),
        rect(0.001, 0.001),
        RigidBodyType::Static,
    ));
    let (mut s, mut w) = launch(&p);
    tick(&mut s, &mut w);
    assert_eq!(field(&s, "support_entity"), &Value::Str(String::new()));
    assert_eq!(field(&s, "wall_right"), &Value::Bool(true));
    assert!(position(&w, "rider").distance(obstacle) > 0.49);
    assert!(number(&s, "carry_dy") < 1.9, "Arc obstacle was skipped");
}

#[test]
fn rotating_support_save_continues_pose_and_support_state_within_float_tolerance() {
    let p = project(0.3, true);
    let (mut s, mut w) = launch(&p);
    for _ in 0..30 {
        tick(&mut s, &mut w);
    }
    let saved = GameSave::from_json(&s.snapshot(&w).unwrap().to_json().unwrap()).unwrap();
    let (mut loaded, mut lw) = saved.restore(&p, |_| Ok(SOURCE.into()), |_| None).unwrap();
    let mut legacy = saved.clone();
    let Some(SaveValue::Dictionary(fields)) = legacy.root.values.get_mut(KEY) else {
        unreachable!()
    };
    fields.insert("version".into(), SaveValue::Integer(1));
    fields.remove("support_source");
    fields.remove("ignored_support");
    let (mut old, mut ow) = legacy.restore(&p, |_| Ok(SOURCE.into()), |_| None).unwrap();
    for _ in 0..30 {
        tick(&mut s, &mut w);
        tick(&mut loaded, &mut lw);
        tick(&mut old, &mut ow);
        for id in ["rider", "platform"] {
            assert!(position(&w, id).distance(position(&lw, id)) < 0.001);
            assert!((angle(&w, id) - angle(&lw, id)).abs() < 0.0001);
            assert!(position(&w, id).distance(position(&ow, id)) < 0.001);
        }
        assert_eq!(s.root_script_state(KEY), loaded.root_script_state(KEY));
        assert_eq!(s.root_script_state(KEY), old.root_script_state(KEY));
    }
}

#[test]
fn failed_callback_does_not_commit_prepared_rotating_carry() {
    let (mut s, mut w) = launch(&project(0.3, false));
    tick(&mut s, &mut w);
    let before = position(&w, "rider");
    let state = s.root_script_state(KEY).cloned();
    s.host_mut()
        .set_game_value("fail", Value::Bool(true))
        .unwrap();
    assert!(s.step(&mut w, (0.0, 0.0), 1.0 / 60.0).is_err());
    assert_eq!(position(&w, "rider"), before);
    assert_eq!(s.root_script_state(KEY), state.as_ref());
}

#[test]
fn steepening_rotation_loses_walkable_support() {
    let (mut s, mut w) = launch(&project(1.0, false));
    let mut detached = false;
    for _ in 0..60 {
        tick(&mut s, &mut w);
        if angle(&w, "platform") > 0.85 {
            detached |= field(&s, "support_entity") == &Value::Str(String::new());
        }
    }
    assert!(
        detached,
        "Rotation beyond the slope limit must not stay walkable"
    );
}

#[test]
fn removed_masked_or_sensor_rotating_supports_stop_carrying() {
    for change in ["remove", "mask", "sensor"] {
        let (mut s, mut w) = launch(&project(0.3, false));
        tick(&mut s, &mut w);
        let platform = entity(&w, "platform");
        match change {
            "remove" => {
                w.world_mut().despawn(platform).unwrap();
            }
            "mask" => {
                w.world_mut().get::<&mut Collider2D>(platform).unwrap().mask = 4;
            }
            _ => {
                w.world_mut()
                    .get::<&mut Collider2D>(platform)
                    .unwrap()
                    .is_sensor = true;
            }
        }
        tick(&mut s, &mut w);
        assert_eq!(number(&s, "carry_dx"), 0.0, "{change}");
        assert_eq!(number(&s, "carry_dy"), 0.0, "{change}");
        assert_eq!(field(&s, "support_entity"), &Value::Str(String::new()));
    }
}
