#![cfg(feature = "physics")]
use kiln_core::Project;
use kiln_ir::{Value, VmError};
use kiln_runtime::{GameSave, GameWorld, GlobalTransform, SliceSession, SourceId, Sprite};

fn project() -> Project {
    Project::from_toml(include_str!("../../samples/swept_sensors_2d/kiln.toml")).unwrap()
}
fn read(path: &str) -> Result<String, String> {
    match path {
        "scripts/main.ks" => {
            Ok(include_str!("../../samples/swept_sensors_2d/scripts/main.ks").into())
        }
        "scripts/probe.ks" => {
            Ok(include_str!("../../samples/swept_sensors_2d/scripts/probe.ks").into())
        }
        "scripts/beam.ks" => {
            Ok(include_str!("../../samples/swept_sensors_2d/scripts/beam.ks").into())
        }
        _ => Err(path.into()),
    }
}
fn launch(p: &Project) -> (SliceSession, GameWorld) {
    let session = SliceSession::with_scene_sources(p, "main", read).unwrap();
    let mut world = GameWorld::new();
    kiln_runtime::spawn_scene(&mut world, p, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    (session, world)
}
fn tick(s: &mut SliceSession, w: &mut GameWorld) {
    s.step(w, (0.0, 0.0), 1.0 / 60.0).unwrap();
}
fn delivered(s: &SliceSession) {
    for id in ["circle", "capsule", "polygon", "beam"] {
        let count = if id == "beam" { 3 } else { 1 };
        assert_eq!(
            s.entity_script_state(id, "enters"),
            Some(&Value::I64(count)),
            "{id}"
        );
        assert_eq!(
            s.entity_script_state(id, "exits"),
            Some(&Value::I64(count)),
            "{id}"
        );
        assert_ne!(
            s.entity_script_state(id, "bad_order"),
            Some(&Value::Bool(true)),
            "{id}"
        );
    }
    for id in ["circle", "capsule", "polygon"] {
        assert_eq!(
            s.entity_script_state(id, "inside"),
            Some(&Value::Bool(false))
        );
    }
    for id in ["masked", "blocked"] {
        assert_eq!(s.entity_script_state(id, "enters"), None);
        assert_eq!(s.entity_script_state(id, "exits"), None);
    }
    assert_eq!(s.root_script_state("query_enters"), Some(&Value::I64(3)));
    assert_eq!(s.root_script_state("query_exits"), Some(&Value::I64(3)));
}

#[test]
fn both_bodies_receive_the_complete_crossing_before_update_in_the_same_tick() {
    let (mut s, mut w) = launch(&project());
    tick(&mut s, &mut w);
    assert_eq!(s.root_script_state("query_enters"), None);
    tick(&mut s, &mut w);
    delivered(&s);
    for id in [
        "circle",
        "capsule",
        "polygon",
        "masked",
        "blocked",
        "beam_passed",
    ] {
        assert_eq!(
            s.host_mut().game_value(id),
            Some(&Value::Bool(true)),
            "{id}"
        );
    }
    for _ in 0..30 {
        tick(&mut s, &mut w);
        delivered(&s);
    }
    assert_eq!(s.root_script_state("passed"), Some(&Value::Bool(true)));
}

#[test]
fn saved_sensor_course_has_equal_results_at_30_60_144_render_hz() {
    let mut finals = Vec::new();
    for fps in [30, 60, 144] {
        let (mut s, mut w) = launch(&project());
        let mut clock = kiln_runtime::play_clock::PlayClock::default();
        for _ in 0..fps {
            for _ in 0..clock.advance(1.0 / fps as f64) {
                tick(&mut s, &mut w);
            }
        }
        delivered(&s);
        assert_eq!(s.root_script_state("passed"), Some(&Value::Bool(true)));
        let mut poses: Vec<_> = w
            .world_ref()
            .query::<(&SourceId, &GlobalTransform)>()
            .iter()
            .map(|(id, p)| (id.0.clone(), p.position.to_array()))
            .collect();
        poses.sort_by(|a, b| a.0.cmp(&b.0));
        finals.push(poses);
    }
    assert_eq!(finals[0], finals[1]);
    assert_eq!(finals[0], finals[2]);
}

#[test]
fn completed_crossings_are_saved_without_replaying_sensor_callbacks_after_restore() {
    let p = project();
    let (mut s, mut w) = launch(&p);
    tick(&mut s, &mut w);
    tick(&mut s, &mut w);
    delivered(&s);
    let saved = GameSave::from_json(&s.snapshot(&w).unwrap().to_json().unwrap()).unwrap();
    let (mut loaded, mut lw) = saved.restore(&p, read, |_| None).unwrap();
    delivered(&loaded);
    for _ in 0..30 {
        tick(&mut s, &mut w);
        tick(&mut loaded, &mut lw);
        delivered(&s);
        delivered(&loaded);
    }
    assert_eq!(s.root_script_state("passed"), Some(&Value::Bool(true)));
    assert_eq!(loaded.root_script_state("passed"), Some(&Value::Bool(true)));
}

#[test]
fn source_stops_between_enter_and_exit_resume_the_crossing_without_another_physics_step() {
    let (mut s, mut w) = launch(&project());
    tick(&mut s, &mut w);
    s.add_source_breakpoint("scripts/probe.ks", 8).unwrap();
    let mut stopped = Vec::new();
    let mut complete = false;
    for _ in 0..6 {
        match s.step(
            &mut w,
            (0.0, 0.0),
            if stopped.is_empty() { 1.0 / 60.0 } else { 99.0 },
        ) {
            Err(VmError::DebugSuspended) => {
                let owner = s.source_stop().unwrap().owner;
                assert_eq!(
                    s.entity_script_state(&owner, "enters"),
                    Some(&Value::I64(1))
                );
                assert_eq!(
                    s.entity_script_state(&owner, "inside"),
                    Some(&Value::Bool(true))
                );
                stopped.push(owner);
                s.debug_continue();
            }
            Ok(()) => {
                complete = true;
                break;
            }
            other => panic!("{other:?}"),
        }
    }
    assert!(complete);
    stopped.sort();
    assert_eq!(stopped, ["capsule", "circle", "polygon"]);
    delivered(&s);
    assert_eq!(s.root_script_state("ticks"), Some(&Value::I64(2)));
    for (id, p) in w
        .world_ref()
        .query::<(&SourceId, &GlobalTransform)>()
        .iter()
    {
        if ["circle", "capsule", "polygon"].contains(&id.0.as_str()) {
            assert!((p.position.x - 240.0).abs() < 0.01);
        }
    }
}
