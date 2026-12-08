#![cfg(feature = "physics")]
use kiln_core::{physics_data::*, Component, Entity, Project, Scene, Transform};
use kiln_ir::Value;
use kiln_runtime::{GameSave, GameWorld, SliceSession, SourceId, Sprite};

const SOURCE: &str = r#"
if script_phase()=="collision_enter" {state_set("enters",state_get("enters",0)+1);}
if script_phase()=="collision_exit" {state_set("exits",state_get("exits",0)+1);}
"#;
fn project() -> Project {
    let mut p = Project {
        id: "contact-resume-test".into(),
        ..Default::default()
    };
    let entities = [("hero", false), ("zone", true)]
        .into_iter()
        .map(|(id, sensor)| Entity {
            id: id.into(),
            name: id.into(),
            components: vec![
                Component::Transform {
                    x: 0.0,
                    y: 0.0,
                    rotation: 0.0,
                    scale: 1.0,
                },
                Component::Physics {
                    body: RigidBody2D {
                        body_type: if sensor {
                            RigidBodyType::Static
                        } else {
                            RigidBodyType::Dynamic
                        },
                        gravity_scale: 0.0,
                        ..Default::default()
                    },
                    collider: Collider2D {
                        shape: if sensor {
                            ColliderShape::Rectangle {
                                half_width: 2.0,
                                half_height: 2.0,
                            }
                        } else {
                            ColliderShape::Circle { radius: 0.5 }
                        },
                        is_sensor: sensor,
                        layer: if sensor { 2 } else { 1 },
                        mask: if sensor { 1 } else { 2 },
                        ..Default::default()
                    },
                },
                Component::Script {
                    path: "contact.ks".into(),
                    properties: Default::default(),
                },
            ],
        })
        .collect();
    p.scenes.insert(
        "main".into(),
        Scene {
            id: "main".into(),
            name: "Save inside sensor".into(),
            script: Some("root.ks".into()),
            nested_scenes: vec![],
            entities,
        },
    );
    p
}
fn launch(p: &Project) -> (SliceSession, GameWorld) {
    let s = SliceSession::with_scene_sources(p, "main", read).unwrap();
    let mut w = GameWorld::new();
    kiln_runtime::spawn_scene(&mut w, p, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    (s, w)
}
fn read(path: &str) -> Result<String, String> {
    Ok(if path == "root.ks" {
        "state_set(\"last_events\",get_collision_events());".into()
    } else {
        SOURCE.into()
    })
}
fn tick(s: &mut SliceSession, w: &mut GameWorld) {
    s.step(w, (0.0, 0.0), 1.0 / 60.0).unwrap();
}
fn hero(w: &GameWorld) -> hecs::Entity {
    w.world_ref()
        .query::<(hecs::Entity, &SourceId)>()
        .iter()
        .find(|(_, id)| id.0 == "hero")
        .unwrap()
        .0
}

#[test]
fn save_while_inside_sensor_does_not_repeat_enter_and_retains_the_future_exit() {
    let p = project();
    let (mut s, mut w) = launch(&p);
    tick(&mut s, &mut w);
    tick(&mut s, &mut w);
    assert_eq!(
        s.entity_script_state("hero", "enters"),
        Some(&Value::I64(1))
    );
    let saved = GameSave::from_json(&s.snapshot(&w).unwrap().to_json().unwrap()).unwrap();
    let (mut loaded, mut lw) = saved.restore(&p, read, |_| None).unwrap();
    for _ in 0..4 {
        tick(&mut loaded, &mut lw);
    }
    for id in ["hero", "zone"] {
        assert_eq!(
            loaded.entity_script_state(id, "enters"),
            Some(&Value::I64(1)),
            "{id}"
        );
        assert_eq!(loaded.entity_script_state(id, "exits"), None);
    }
    let entity = hero(&lw);
    lw.world_mut()
        .get::<&mut Transform>(entity)
        .unwrap()
        .position
        .x = 10.0;
    tick(&mut loaded, &mut lw);
    tick(&mut loaded, &mut lw);
    for id in ["hero", "zone"] {
        assert_eq!(
            loaded.entity_script_state(id, "exits"),
            Some(&Value::I64(1)),
            "{id}"
        );
    }
}

#[test]
fn saves_before_any_contact_and_legacy_files_do_not_invent_contact_history() {
    let p = project();
    let (s, w) = launch(&p);
    let saved = s.snapshot(&w).unwrap();
    assert!(saved.collision_pairs.is_empty());
    for legacy in [false, true] {
        let mut json = serde_json::to_value(&saved).unwrap();
        if legacy {
            json.as_object_mut().unwrap().remove("collision_pairs");
        }
        let parsed = GameSave::from_json(&json.to_string()).unwrap();
        let (mut loaded, mut lw) = parsed.restore(&p, read, |_| None).unwrap();
        tick(&mut loaded, &mut lw);
        assert_eq!(
            loaded.entity_script_state("hero", "enters"),
            Some(&Value::I64(1))
        );
    }
}

#[test]
fn saved_contact_retains_exit_when_body_moved_before_the_next_physics_sync() {
    let p = project();
    let (mut s, mut w) = launch(&p);
    tick(&mut s, &mut w);
    let h = hero(&w);
    w.world_mut().get::<&mut Transform>(h).unwrap().position.x = 10.0;
    let saved = s.snapshot(&w).unwrap();
    assert_eq!(saved.collision_pairs, vec![("hero".into(), "zone".into())]);
    let (mut loaded, mut lw) = saved.restore(&p, read, |_| None).unwrap();
    tick(&mut loaded, &mut lw);
    assert_eq!(
        loaded.entity_script_state("hero", "enters"),
        Some(&Value::I64(1))
    );
    assert_eq!(
        loaded.entity_script_state("hero", "exits"),
        Some(&Value::I64(1))
    );
    assert!(loaded.snapshot(&lw).unwrap().collision_pairs.is_empty());
}

#[test]
fn removed_contact_endpoints_survive_as_pending_exit_ids_without_solver_handles() {
    let p = project();
    for remove_both in [false, true] {
        let (mut s, mut w) = launch(&p);
        tick(&mut s, &mut w);
        let zone = w
            .world_ref()
            .query::<(hecs::Entity, &SourceId)>()
            .iter()
            .find(|(_, id)| id.0 == "zone")
            .unwrap()
            .0;
        w.world_mut().despawn(zone).unwrap();
        if remove_both {
            let h = hero(&w);
            w.world_mut().despawn(h).unwrap();
        }
        let saved = GameSave::from_json(&s.snapshot(&w).unwrap().to_json().unwrap()).unwrap();
        let (mut loaded, mut lw) = saved.restore(&p, read, |_| None).unwrap();
        tick(&mut loaded, &mut lw);
        assert_eq!(
            loaded.root_script_state("last_events"),
            Some(&Value::Array(vec![Value::Array(vec![
                Value::Str("hero".into()),
                Value::Str("zone".into()),
                Value::Bool(false)
            ])]))
        );
        if !remove_both {
            assert_eq!(
                loaded.entity_script_state("hero", "exits"),
                Some(&Value::I64(1))
            );
        }
        tick(&mut loaded, &mut lw);
        assert_eq!(
            loaded.root_script_state("last_events"),
            Some(&Value::Array(vec![]))
        );
    }
}

#[test]
fn masked_contacts_exit_once_and_new_contacts_still_enter_after_restore() {
    let p = project();
    let (mut s, mut w) = launch(&p);
    tick(&mut s, &mut w);
    let saved = s.snapshot(&w).unwrap();
    let (mut loaded, mut lw) = saved.restore(&p, read, |_| None).unwrap();
    let h = hero(&lw);
    lw.world_mut().get::<&mut Collider2D>(h).unwrap().mask = 4;
    tick(&mut loaded, &mut lw);
    tick(&mut loaded, &mut lw);
    assert_eq!(
        loaded.entity_script_state("hero", "enters"),
        Some(&Value::I64(1))
    );
    assert_eq!(
        loaded.entity_script_state("hero", "exits"),
        Some(&Value::I64(1))
    );
    lw.world_mut().get::<&mut Collider2D>(h).unwrap().mask = 2;
    tick(&mut loaded, &mut lw);
    assert_eq!(
        loaded.entity_script_state("hero", "enters"),
        Some(&Value::I64(2))
    );
}

#[test]
fn resting_solid_contacts_do_not_repeat_enter_on_restore() {
    let mut p = project();
    let scene = p.scenes.get_mut("main").unwrap();
    if let Component::Transform { x, .. } = &mut scene.entities[0].components[0] {
        *x = -2.5;
    }
    if let Component::Physics { collider, .. } = &mut scene.entities[1].components[1] {
        collider.is_sensor = false;
    }
    let (mut s, mut w) = launch(&p);
    tick(&mut s, &mut w);
    tick(&mut s, &mut w);
    assert_eq!(
        s.entity_script_state("hero", "enters"),
        Some(&Value::I64(1))
    );
    let saved = s.snapshot(&w).unwrap();
    assert_eq!(saved.collision_pairs.len(), 1);
    let (mut loaded, mut lw) = saved.restore(&p, read, |_| None).unwrap();
    for _ in 0..4 {
        tick(&mut loaded, &mut lw);
    }
    assert_eq!(
        loaded.entity_script_state("hero", "enters"),
        Some(&Value::I64(1))
    );
}

#[test]
fn malformed_contact_history_refuses_before_reading_candidate_sources() {
    let p = project();
    let (mut s, mut w) = launch(&p);
    tick(&mut s, &mut w);
    let saved = s.snapshot(&w).unwrap();
    for pairs in [
        vec![("".into(), "zone".into())],
        vec![("x".repeat(257), "z".into())],
        vec![("zone".into(), "hero".into())],
        vec![("hero".into(), "hero".into())],
        vec![
            ("hero".into(), "zone".into()),
            ("hero".into(), "zone".into()),
        ],
        vec![("hero".into(), "zone".into()), ("a".into(), "b".into())],
        vec![("a".into(), "b".into()); 65_537],
    ] {
        let mut bad = saved.clone();
        bad.collision_pairs = pairs;
        assert!(bad.to_json().is_err());
        assert!(GameSave::from_json(&serde_json::to_string(&bad).unwrap()).is_err());
        let read_called = std::cell::Cell::new(false);
        assert!(bad
            .restore(
                &p,
                |path| {
                    read_called.set(true);
                    read(path)
                },
                |_| None
            )
            .is_err());
        assert!(!read_called.get());
        assert_eq!(
            s.entity_script_state("hero", "enters"),
            Some(&Value::I64(1))
        );
    }
}
