#![cfg(feature = "physics")]
use kiln_core::{Component, Project};
use kiln_ir::Value;
use kiln_runtime::{
    GameSave, GameWorld, GlobalTransform, SaveValue, SliceSession, SourceId, Sprite,
};
use std::collections::HashMap;
const KEY: &str = "__kiln_platformer:player";
fn project() -> Project {
    Project::from_toml(include_str!("../../samples/platformer_jumps/kiln.toml")).unwrap()
}
fn scripts() -> HashMap<String, String> {
    HashMap::from([
        (
            "scripts/main.ks".into(),
            include_str!("../../samples/platformer_jumps/scripts/main.ks").into(),
        ),
        (
            "scripts/hero.ks".into(),
            include_str!("../../samples/platformer_jumps/scripts/hero.ks").into(),
        ),
        (
            "scripts/settings.ks".into(),
            include_str!("../../samples/platformer_jumps/scripts/settings.ks").into(),
        ),
    ])
}
fn launch(p: &Project, sources: &HashMap<String, String>) -> (SliceSession, GameWorld) {
    let session = SliceSession::with_scene_sources(p, "main", |path| {
        sources.get(path).cloned().ok_or(path.into())
    })
    .unwrap();
    let mut world = GameWorld::new();
    kiln_runtime::spawn_scene(&mut world, p, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    (session, world)
}
fn tick(session: &mut SliceSession, world: &mut GameWorld) {
    session.step(world, (0.0, 0.0), 1.0 / 60.0).unwrap();
}
fn position(world: &GameWorld, id: &str) -> [f32; 2] {
    let entity = world
        .world_ref()
        .query::<(hecs::Entity, &SourceId)>()
        .iter()
        .find(|(_, s)| s.0 == id)
        .unwrap()
        .0;
    world
        .world_ref()
        .get::<&GlobalTransform>(entity)
        .unwrap()
        .position
        .to_array()
}
fn field<'a>(value: Option<&'a Value>, key: &str) -> &'a Value {
    let Some(Value::Map(map)) = value else {
        panic!("Expected result dictionary: {value:?}")
    };
    map.get(key).unwrap()
}
fn minimal(source: &str) -> (Project, HashMap<String, String>) {
    let mut p = project();
    let scene = p.scenes.get_mut("main").unwrap();
    scene
        .entities
        .retain(|e| e.id == "player" || e.id == "floor");
    let actor = scene
        .entities
        .iter_mut()
        .find(|e| e.id == "player")
        .unwrap();
    actor
        .components
        .retain(|c| !matches!(c, Component::Script { .. }));
    for c in &mut actor.components {
        if let Component::Transform { y, .. } = c {
            *y = 28.16;
        }
    }
    (
        p,
        HashMap::from([("scripts/main.ks".into(), source.into())]),
    )
}
#[test]
fn platformer_course_coyote_buffer_cut_and_held_edges_at_30_60_144_render_hz() {
    let p = project();
    let sources = scripts();
    let mut finals = Vec::new();
    for fps in [30, 60, 144] {
        let (mut session, mut world) = launch(&p, &sources);
        let mut clock = kiln_runtime::play_clock::PlayClock::default();
        for _ in 0..fps * 6 {
            for _ in 0..clock.advance(1.0 / fps as f64) {
                tick(&mut session, &mut world);
            }
        }
        for flag in ["coyote_ok", "buffer_ok"] {
            assert_eq!(
                session.host_mut().game_value(flag),
                Some(&Value::Bool(true)),
                "{fps}: {flag}"
            );
        }
        for flag in ["passed", "variable_jump_ok", "held_edge_ok"] {
            assert_eq!(
                session.root_script_state(flag),
                Some(&Value::Bool(true)),
                "{fps}: {flag}"
            );
        }
        for id in ["coyote", "buffer", "held", "cut"] {
            assert_eq!(
                session.entity_script_state(id, "jumps"),
                Some(&Value::I64(1)),
                "{fps}: {id}"
            );
        }
        finals.push(["coyote", "buffer", "held", "cut", "player"].map(|id| position(&world, id)));
    }
    assert_eq!(finals[0], finals[1]);
    assert_eq!(finals[1], finals[2]);
}
#[test]
fn platformer_disabled_coyote_or_buffer_cannot_pass_their_course_probe() {
    for (actor, property, flag) in [
        ("coyote", "coyote_time", "coyote_ok"),
        ("buffer", "jump_buffer", "buffer_ok"),
    ] {
        let mut p = project();
        let entity = p
            .scenes
            .get_mut("main")
            .unwrap()
            .entities
            .iter_mut()
            .find(|e| e.id == actor)
            .unwrap();
        for c in &mut entity.components {
            if let Component::Script { properties, .. } = c {
                properties.insert(property.into(), 0.0);
            }
        }
        let (mut session, mut world) = launch(&p, &scripts());
        for _ in 0..360 {
            tick(&mut session, &mut world);
        }
        assert_ne!(
            session.host_mut().game_value(flag),
            Some(&Value::Bool(true)),
            "{property}"
        );
        assert_eq!(
            session.root_script_state("passed"),
            Some(&Value::Bool(false))
        );
    }
}
#[test]
fn platformer_manual_held_input_cannot_bunny_hop_and_release_rearms() {
    let (p,sources)=minimal("let m=platformer_move(\"player\",0.0,game_get(\"held\",false),dict_new());state_set(\"result\",m);");
    let (mut session, mut world) = launch(&p, &sources);
    session
        .host_mut()
        .set_game_value("held", Value::Bool(true))
        .unwrap();
    let mut count = 0;
    for _ in 0..120 {
        tick(&mut session, &mut world);
        count +=
            usize::from(field(session.root_script_state("result"), "jumped") == &Value::Bool(true));
    }
    assert_eq!(count, 1);
    // The solver gap is 1% of this capsule's full 16-unit height.
    assert!((position(&world, "player")[1] - 28.16).abs() < 0.01);
    session
        .host_mut()
        .set_game_value("held", Value::Bool(false))
        .unwrap();
    tick(&mut session, &mut world);
    session
        .host_mut()
        .set_game_value("held", Value::Bool(true))
        .unwrap();
    tick(&mut session, &mut world);
    assert_eq!(
        field(session.root_script_state("result"), "jumped"),
        &Value::Bool(true)
    );
}
#[test]
fn platformer_failed_callback_and_stale_start_never_publish_controller_state() {
    for source in [
        "let m=platformer_move(\"player\",1.0,true,dict_new());let bad=1/0;",
        "set_entity_pos(\"player\",100.0,28.08);let m=platformer_move(\"player\",1.0,true,dict_new());",
    ] {
        let (p,sources)=minimal(source);let (mut session,mut world)=launch(&p,&sources);
        let result=session.step(&mut world,(0.0,0.0),1.0/60.0);
        assert!(session.root_script_state(KEY).is_none());
        assert_eq!(position(&world,"player")[0],if result.is_err(){300.0}else{100.0});
    }
}
#[test]
fn platformer_and_lower_level_movement_share_duplicate_guard() {
    for reverse in [false, true] {
        let calls = if reverse {
            "let a=move_character(\"player\",5.0,0.0,45.0,0.0,0.0);let b=platformer_move(\"player\",1.0,false,dict_new());"
        } else {
            "let a=platformer_move(\"player\",1.0,false,dict_new());let b=move_character(\"player\",5.0,0.0,45.0,0.0,0.0);"
        };
        let (p, sources) = minimal(&format!("{calls}state_set(\"second\",b);"));
        let (mut session, mut world) = launch(&p, &sources);
        tick(&mut session, &mut world);
        assert_eq!(
            session.root_script_state("second"),
            Some(&Value::Bool(false))
        );
        assert!(
            (position(&world, "player")[0] - if reverse { 305.0 } else { 302.0 }).abs() < 0.001
        );
        assert_eq!(session.root_script_state(KEY).is_some(), !reverse);
    }
}
#[test]
fn platformer_reset_is_queued_and_failed_reset_preserves_state() {
    let source="if game_get(\"reset\",false) {platformer_reset(\"player\");if game_get(\"fail\",false) {let bad=1/0;}}else{let m=platformer_move(\"player\",0.0,false,dict_new());}";
    let (p, sources) = minimal(source);
    let (mut session, mut world) = launch(&p, &sources);
    tick(&mut session, &mut world);
    let old = session.root_script_state(KEY).cloned().unwrap();
    session
        .host_mut()
        .set_game_value("reset", Value::Bool(true))
        .unwrap();
    session
        .host_mut()
        .set_game_value("fail", Value::Bool(true))
        .unwrap();
    assert!(session.step(&mut world, (0.0, 0.0), 1.0 / 60.0).is_err());
    assert_eq!(session.root_script_state(KEY), Some(&old));
    // A fresh scene exercises the successful queue independently of the failed VM.
    let (mut session, mut world) = launch(&p, &sources);
    tick(&mut session, &mut world);
    session
        .host_mut()
        .set_game_value("reset", Value::Bool(true))
        .unwrap();
    tick(&mut session, &mut world);
    assert!(session.root_script_state(KEY).is_none());
}
#[test]
fn platformer_mid_jump_save_restores_edges_timers_and_future_kinematic_motion() {
    let p = project();
    let sources = scripts();
    let (mut original, mut world) = launch(&p, &sources);
    for _ in 0..40 {
        tick(&mut original, &mut world);
    }
    let saved = original.snapshot(&world).unwrap();
    let saved = GameSave::from_json(&saved.to_json().unwrap()).unwrap();
    let (mut restored, mut restored_world) = saved
        .restore(
            &p,
            |path| sources.get(path).cloned().ok_or(path.into()),
            |_| None,
        )
        .unwrap();
    for id in ["coyote", "buffer", "held", "cut", "player"] {
        let key = format!("__kiln_platformer:{id}");
        assert_eq!(
            original.entity_script_state(id, &key),
            restored.entity_script_state(id, &key)
        );
    }
    for _ in 0..90 {
        tick(&mut original, &mut world);
        tick(&mut restored, &mut restored_world);
        for id in ["coyote", "buffer", "held", "cut", "player"] {
            assert_eq!(position(&world, id), position(&restored_world, id), "{id}");
            let key = format!("__kiln_platformer:{id}");
            assert_eq!(
                original.entity_script_state(id, &key),
                restored.entity_script_state(id, &key),
                "{id}"
            );
        }
    }
}
#[test]
fn platformer_corrupt_saved_controller_refuses_candidate_restore() {
    let p = project();
    let sources = scripts();
    let (mut session, mut world) = launch(&p, &sources);
    tick(&mut session, &mut world);
    let before = position(&world, "player");
    let mut saved = session.snapshot(&world).unwrap();
    saved
        .attached
        .get_mut("player")
        .unwrap()
        .memory
        .values
        .insert(KEY.into(), SaveValue::Boolean(false));
    assert!(saved
        .restore(
            &p,
            |path| sources.get(path).cloned().ok_or(path.into()),
            |_| None
        )
        .is_err());
    assert_eq!(position(&world, "player"), before);
    let (p, sources) = minimal("state_set(\"__kiln_platformer:player\",false);");
    let (mut bad, mut world) = launch(&p, &sources);
    tick(&mut bad, &mut world);
    assert!(bad.snapshot(&world).is_err());
}

#[test]
fn platformer_start_callback_cannot_advance_an_attached_controller() {
    let (mut p, mut sources) = minimal("");
    let actor = p
        .scenes
        .get_mut("main")
        .unwrap()
        .entities
        .iter_mut()
        .find(|e| e.id == "player")
        .unwrap();
    actor.components.push(Component::Script {
        path: "actor.ks".into(),
        properties: HashMap::new(),
    });
    sources.insert("actor.ks".into(),"if script_phase()==\"start\" {state_set(\"start_result\",platformer_move(self_entity(),1.0,true,dict_new()));}if script_phase()==\"update\" {state_set(\"update_result\",platformer_move(self_entity(),0.0,false,dict_new()));}".into());
    let (mut session, mut world) = launch(&p, &sources);
    tick(&mut session, &mut world);
    assert_eq!(
        session.entity_script_state("player", "start_result"),
        Some(&Value::Bool(false))
    );
    assert!(matches!(
        session.entity_script_state("player", "update_result"),
        Some(Value::Map(_))
    ));
}

#[test]
fn platformer_invalid_arguments_and_unsupported_bodies_never_create_state() {
    for source in [
        "let m=platformer_move(\"player\",2.0,false,dict_new());",
        "let m=platformer_move(\"player\",0.0,1,dict_new());",
        "let m=platformer_move(\"player\",0.0,false,dict_set(dict_new(),\"jump_buffer\",-1.0));",
    ] {
        let (p, sources) = minimal(source);
        let (mut session, mut world) = launch(&p, &sources);
        assert!(session.step(&mut world, (0.0, 0.0), 1.0 / 60.0).is_err());
        assert!(session.root_script_state(KEY).is_none());
        assert_eq!(position(&world, "player")[0], 300.0);
    }
    for sensor in [false, true] {
        let (mut p, sources) =
            minimal("state_set(\"result\",platformer_move(\"player\",0.0,true,dict_new()));");
        for c in &mut p
            .scenes
            .get_mut("main")
            .unwrap()
            .entities
            .iter_mut()
            .find(|e| e.id == "player")
            .unwrap()
            .components
        {
            if let Component::Physics { body, collider } = c {
                if sensor {
                    collider.is_sensor = true;
                } else {
                    body.body_type = kiln_core::physics_data::RigidBodyType::Dynamic;
                }
            }
        }
        let (mut session, mut world) = launch(&p, &sources);
        tick(&mut session, &mut world);
        assert_eq!(
            session.root_script_state("result"),
            Some(&Value::Bool(false))
        );
        assert!(session.root_script_state(KEY).is_none());
    }
}

#[test]
fn platformer_real_ceiling_cancels_ascent_and_fall_speed_is_capped() {
    use kiln_core::{physics_data::*, Entity};
    let (mut p,sources)=minimal("let c=dict_set(dict_new(),\"max_fall_speed\",20.0);state_set(\"result\",platformer_move(\"player\",0.0,true,c));");
    p.scenes.get_mut("main").unwrap().entities.push(Entity {
        id: "ceiling".into(),
        name: "Ceiling".into(),
        components: vec![
            Component::Transform {
                x: 300.0,
                y: 60.0,
                rotation: 0.0,
                scale: 1.0,
            },
            Component::Physics {
                body: RigidBody2D {
                    body_type: RigidBodyType::Static,
                    ..Default::default()
                },
                collider: Collider2D {
                    shape: ColliderShape::Rectangle {
                        half_width: 10.0,
                        half_height: 1.0,
                    },
                    layer: 2,
                    mask: 1,
                    ..Default::default()
                },
            },
        ],
    });
    let (mut session, mut world) = launch(&p, &sources);
    let mut hit = false;
    let mut peak = 0.0f32;
    for _ in 0..240 {
        tick(&mut session, &mut world);
        peak = peak.max(position(&world, "player")[1]);
        hit |= field(session.root_script_state("result"), "ceiling") == &Value::Bool(true);
        let speed = field(session.root_script_state("result"), "velocity_y")
            .to_f64()
            .unwrap();
        if hit {
            assert!((-20.0..=0.0).contains(&speed), "{speed}");
        }
    }
    assert!(hit);
    assert!(peak < 51.0);
    assert!((position(&world, "player")[1] - 28.16).abs() < 0.01);
}
