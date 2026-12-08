#![cfg(feature = "physics")]
use kiln_core::{Component, Project};
use kiln_ir::Value;
use kiln_runtime::{GameSave, GameWorld, GlobalTransform, SliceSession, SourceId, Sprite};

fn project() -> Project {
    Project::from_toml(include_str!("../../samples/platforms_2d/kiln.toml")).unwrap()
}
fn read(path: &str) -> Result<String, String> {
    match path {
        "scripts/main.ks" => Ok(include_str!("../../samples/platforms_2d/scripts/main.ks").into()),
        "scripts/hero.ks" => Ok(include_str!("../../samples/platforms_2d/scripts/hero.ks").into()),
        "scripts/settings.ks" => {
            Ok(include_str!("../../samples/platforms_2d/scripts/settings.ks").into())
        }
        _ => Err(path.into()),
    }
}
fn launch(p: &Project) -> (SliceSession, GameWorld) {
    let s = SliceSession::with_scene_sources(p, "main", read).unwrap();
    let mut w = GameWorld::new();
    kiln_runtime::spawn_scene(&mut w, p, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    (s, w)
}
fn tick(s: &mut SliceSession, w: &mut GameWorld) {
    s.step(w, (0.0, 0.0), 1.0 / 60.0).unwrap();
}
fn poses(w: &GameWorld) -> Vec<(String, [f32; 2])> {
    let mut poses: Vec<_> = w
        .world_ref()
        .query::<(&SourceId, &GlobalTransform)>()
        .iter()
        .map(|(id, p)| (id.0.clone(), p.0.position.to_array()))
        .collect();
    poses.sort_by(|a, b| a.0.cmp(&b.0));
    poses
}
fn passed(s: &mut SliceSession, w: &GameWorld) {
    for key in [
        "horizontal_carried",
        "lift_carried",
        "lift_dropped",
        "one_way_landed",
        "shelf_dropped",
        "stair_climbed",
        "slope_climbed",
        "joint_moved",
        "sensor_query",
        "removed_query",
        "floor_query",
        "listener_counts_ok",
    ] {
        assert_eq!(
            s.host_mut().game_value(key),
            Some(&Value::Bool(true)),
            "{key}"
        );
    }
    for key in ["passed", "course_passed"] {
        assert_eq!(s.root_script_state(key), Some(&Value::Bool(true)), "{key}");
    }
    for key in ["course_enters", "course_exits"] {
        assert_eq!(
            s.root_script_state(key),
            Some(&Value::I64(1)),
            "query {key}"
        );
        assert_eq!(
            s.entity_script_state("rider", key),
            Some(&Value::I64(1)),
            "rider {key}"
        );
    }
    let poses = poses(w);
    assert!(!poses.iter().any(|(id, _)| id == "checkpoint"));
    let gate = poses.iter().find(|(id, _)| id == "gate").unwrap().1;
    assert!(
        (49.9..=50.5).contains(&gate[0]) && (gate[1] - 170.0).abs() < 0.001,
        "{gate:?}"
    );
}

#[test]
fn combined_stairs_slope_platform_sensor_removal_and_joint_course_matches_render_rates() {
    let p = project();
    let mut finals = Vec::new();
    for fps in [30, 60, 144] {
        let (mut s, mut w) = launch(&p);
        let mut clock = kiln_runtime::play_clock::PlayClock::default();
        for _ in 0..fps * 6 {
            for _ in 0..clock.advance(1.0 / fps as f64) {
                tick(&mut s, &mut w);
            }
        }
        passed(&mut s, &w);
        finals.push(poses(&w));
    }
    assert_eq!(finals[0], finals[1]);
    assert_eq!(finals[1], finals[2]);
}

#[test]
fn combined_course_saves_inside_trigger_before_removal_and_after_completion() {
    let p = project();
    for checkpoint in [100, 200, 260] {
        let (mut s, mut w) = launch(&p);
        for _ in 0..checkpoint {
            tick(&mut s, &mut w);
        }
        let saved = GameSave::from_json(&s.snapshot(&w).unwrap().to_json().unwrap()).unwrap();
        if checkpoint == 100 {
            assert!(saved
                .collision_pairs
                .contains(&("checkpoint".into(), "rider".into())));
            assert_eq!(
                s.entity_script_state("rider", "course_enters"),
                Some(&Value::I64(1))
            );
            assert_eq!(s.entity_script_state("rider", "course_exits"), None);
        }
        let (mut loaded, mut lw) = saved.restore(&p, read, |_| None).unwrap();
        for _ in checkpoint..360 {
            tick(&mut s, &mut w);
            tick(&mut loaded, &mut lw);
            let a_poses = poses(&w);
            let b_poses = poses(&lw);
            assert_eq!(a_poses.len(), b_poses.len());
            for (a, b) in a_poses.iter().zip(b_poses) {
                assert_eq!(a.0, b.0);
                assert!(
                    (a.1[0] - b.1[0]).abs() < 0.005 && (a.1[1] - b.1[1]).abs() < 0.005,
                    "checkpoint {checkpoint}: {a:?} vs {b:?}"
                );
            }
        }
        passed(&mut s, &w);
        passed(&mut loaded, &lw);
    }
}

#[test]
fn combined_live_proof_refuses_missing_motor_sensor_or_stair_support() {
    for broken in ["motor", "sensor", "stairs"] {
        let mut p = project();
        for e in &mut p.scenes.get_mut("main").unwrap().entities {
            for c in &mut e.components {
                match c {
                    Component::Joint { joint } if e.id == "gate" && broken == "motor" => {
                        joint.motor_speed = 0.0
                    }
                    Component::Physics { collider, .. }
                        if e.id == "checkpoint" && broken == "sensor" =>
                    {
                        collider.mask = 0
                    }
                    Component::Transform { y, .. }
                        if e.id == "course_step" && broken == "stairs" =>
                    {
                        *y = 154.0
                    }
                    _ => {}
                }
            }
        }
        let (mut s, mut w) = launch(&p);
        for _ in 0..360 {
            tick(&mut s, &mut w);
        }
        assert_eq!(
            s.root_script_state("passed"),
            Some(&Value::Bool(false)),
            "{broken}"
        );
    }
}

#[test]
fn live_joint_motor_limit_edits_and_endpoint_recreation_retain_one_constraint() {
    use kiln_runtime::physics::{sync_physics_with_ecs, PhysicsWorld};
    use kiln_runtime::world::{Collider2D, Joint2D, PhysicsBody};
    let (_, mut w) = launch(&project());
    let entity = |w: &GameWorld, id: &str| {
        w.world_ref()
            .query::<(hecs::Entity, &SourceId)>()
            .iter()
            .find(|(_, s)| s.0 == id)
            .unwrap()
            .0
    };
    let gate = entity(&w, "gate");
    let anchor = entity(&w, "gate_anchor");
    let x = |w: &GameWorld| {
        w.world_ref()
            .get::<&GlobalTransform>(gate)
            .unwrap()
            .0
            .position
            .x
    };
    let mut physics = PhysicsWorld::new();
    physics.set_gravity(0.0, 0.0);
    for _ in 0..120 {
        sync_physics_with_ecs(&mut physics, &mut w);
    }
    let forward = x(&w);
    assert!(
        forward > 30.0 && forward < 50.5,
        "Motor did not advance: {forward}"
    );
    let handle = *w.world_ref().get::<&PhysicsBody>(gate).unwrap();
    w.world_mut().get::<&mut Joint2D>(gate).unwrap().motor_speed = -12.0;
    for _ in 0..180 {
        sync_physics_with_ecs(&mut physics, &mut w);
    }
    assert!(x(&w) < 21.0, "Motor did not reverse: {}", x(&w));
    assert_eq!(physics.joint_set.len(), 1);
    assert_eq!(*w.world_ref().get::<&PhysicsBody>(gate).unwrap(), handle);
    {
        let mut joint = w.world_mut().get::<&mut Joint2D>(gate).unwrap();
        joint.motor_speed = 12.0;
        joint.lower_translation = 10.0;
        joint.upper_translation = 10.0;
    }
    for _ in 0..60 {
        sync_physics_with_ecs(&mut physics, &mut w);
    }
    assert!((x(&w) - 30.0).abs() < 0.1, "Edited limits: {}", x(&w));
    let collider = w.world_mut().remove_one::<Collider2D>(anchor).unwrap();
    sync_physics_with_ecs(&mut physics, &mut w);
    assert_eq!(physics.joint_set.len(), 0);
    w.world_mut().insert_one(anchor, collider).unwrap();
    sync_physics_with_ecs(&mut physics, &mut w);
    assert_eq!(physics.joint_set.len(), 1);
    let config = w.world_mut().remove_one::<Joint2D>(gate).unwrap();
    sync_physics_with_ecs(&mut physics, &mut w);
    assert_eq!(physics.joint_set.len(), 0);
    w.world_mut().insert_one(gate, config).unwrap();
    for _ in 0..60 {
        sync_physics_with_ecs(&mut physics, &mut w);
    }
    assert_eq!(physics.joint_set.len(), 1);
    assert!((x(&w) - 30.0).abs() < 0.1);
    assert_eq!(*w.world_ref().get::<&PhysicsBody>(gate).unwrap(), handle);
}
