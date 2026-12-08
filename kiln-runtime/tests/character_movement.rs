#![cfg(feature = "physics")]
use kiln_core::{physics_data::*, Transform, Vec2};
use kiln_ir::Value;
use kiln_runtime::{
    character::{CharacterMovement, CharacterOptions},
    physics::{sync_physics_with_ecs, PhysicsWorld},
    GameWorld, GlobalTransform, ParentLink, SliceSession, SourceId, WorldOffset,
};

fn options() -> CharacterOptions {
    CharacterOptions {
        slope_degrees: 45.0,
        step_height: 0.0,
        snap_distance: 0.2,
        ..Default::default()
    }
}
fn session(source: &str) -> SliceSession {
    let mut project = kiln_core::Project::default();
    project.scenes.insert(
        "main".into(),
        kiln_core::Scene {
            id: "main".into(),
            name: "Main".into(),
            script: Some("main.ks".into()),
            entities: vec![],
            nested_scenes: vec![],
        },
    );
    SliceSession::with_scene_sources(&project, "main", |_| Ok(source.into())).unwrap()
}
fn capsule() -> ColliderShape {
    ColliderShape::Capsule {
        half_height: 0.5,
        radius: 0.5,
    }
}
fn rect(x: f32, y: f32) -> ColliderShape {
    ColliderShape::Rectangle {
        half_width: x,
        half_height: y,
    }
}
fn body(
    world: &mut GameWorld,
    id: &str,
    pos: [f32; 2],
    shape: ColliderShape,
    kind: RigidBodyType,
) -> hecs::Entity {
    world.world_mut().spawn((
        SourceId::new(id),
        Transform::new(pos[0], pos[1]),
        RigidBody2D {
            body_type: kind,
            gravity_scale: 0.0,
            ..Default::default()
        },
        Collider2D {
            shape,
            ..Default::default()
        },
    ))
}
fn fixture() -> (GameWorld, PhysicsWorld, hecs::Entity) {
    let mut world = GameWorld::new();
    let mut physics = PhysicsWorld::new();
    physics.set_gravity(0.0, 0.0);
    body(
        &mut world,
        "floor",
        [0.0, -0.5],
        rect(100.0, 0.5),
        RigidBodyType::Static,
    );
    let actor = body(
        &mut world,
        "actor",
        [0.0, 1.02],
        capsule(),
        RigidBodyType::Kinematic,
    );
    sync_physics_with_ecs(&mut physics, &mut world);
    (world, physics, actor)
}
fn advance(
    world: &mut GameWorld,
    physics: &mut PhysicsWorld,
    actor: hecs::Entity,
    delta: [f32; 2],
    options: CharacterOptions,
) -> CharacterMovement {
    let movement = physics.character_movement("actor", delta, options).unwrap();
    world
        .world_mut()
        .get::<&mut Transform>(actor)
        .unwrap()
        .position += Vec2::from_array(movement.translation);
    world
        .world_mut()
        .get::<&mut RigidBody2D>(actor)
        .unwrap()
        .linear_velocity = [0.0; 2];
    sync_physics_with_ecs(physics, world);
    movement
}
fn pos(world: &GameWorld, actor: hecs::Entity) -> Vec2 {
    world
        .world_ref()
        .get::<&GlobalTransform>(actor)
        .unwrap()
        .position
}

#[test]
fn high_speed_cast_stops_at_wall_and_ground_without_tunneling() {
    let (mut world, mut physics, actor) = fixture();
    body(
        &mut world,
        "wall",
        [5.0, 2.0],
        rect(0.1, 3.0),
        RigidBodyType::Static,
    );
    sync_physics_with_ecs(&mut physics, &mut world);
    let movement = advance(&mut world, &mut physics, actor, [100.0, -0.25], options());
    assert!(movement.wall_right && movement.grounded, "{movement:?}");
    assert!(
        pos(&world, actor).x > 4.3 && pos(&world, actor).x < 4.4,
        "{:?}",
        pos(&world, actor)
    );
    assert!(!movement.wall_left && !movement.ceiling);
}
#[test]
fn sensors_self_and_both_collision_group_masks_are_respected() {
    let (mut world, mut physics, actor) = fixture();
    let sensor = body(
        &mut world,
        "sensor",
        [2.0, 2.0],
        rect(0.2, 3.0),
        RigidBodyType::Static,
    );
    world
        .world_mut()
        .get::<&mut Collider2D>(sensor)
        .unwrap()
        .is_sensor = true;
    let filtered = body(
        &mut world,
        "filtered",
        [4.0, 2.0],
        rect(0.2, 3.0),
        RigidBodyType::Static,
    );
    world
        .world_mut()
        .get::<&mut Collider2D>(filtered)
        .unwrap()
        .layer = 4;
    let reverse = body(
        &mut world,
        "reverse",
        [6.0, 2.0],
        rect(0.2, 3.0),
        RigidBodyType::Static,
    );
    world
        .world_mut()
        .get::<&mut Collider2D>(reverse)
        .unwrap()
        .layer = 2;
    world
        .world_mut()
        .get::<&mut Collider2D>(reverse)
        .unwrap()
        .mask = 4;
    world
        .world_mut()
        .get::<&mut Collider2D>(actor)
        .unwrap()
        .mask = 3;
    world
        .world_mut()
        .get::<&mut Collider2D>(actor)
        .unwrap()
        .layer = 1;
    sync_physics_with_ecs(&mut physics, &mut world);
    let movement = advance(&mut world, &mut physics, actor, [10.0, -0.25], options());
    assert!(pos(&world, actor).x > 9.9, "{movement:?}");
    assert!(!movement.wall_left && !movement.wall_right);
}
#[test]
fn ceiling_and_left_wall_flags_follow_contact_normals() {
    let (mut world, mut physics, _) = fixture();
    body(
        &mut world,
        "left",
        [-4.0, 2.0],
        rect(0.1, 3.0),
        RigidBodyType::Static,
    );
    body(
        &mut world,
        "ceiling",
        [0.0, 4.0],
        rect(10.0, 0.1),
        RigidBodyType::Static,
    );
    sync_physics_with_ecs(&mut physics, &mut world);
    let left = physics
        .character_movement("actor", [-100.0, 0.0], options())
        .unwrap();
    assert!(left.wall_left && !left.wall_right, "{left:?}");
    let up = physics
        .character_movement("actor", [0.0, 100.0], options())
        .unwrap();
    assert!(up.ceiling && !up.grounded, "{up:?}");
    assert!(up.translation[1] < 2.0);
}
#[test]
fn maximum_slope_controls_real_convex_ramp_climbing() {
    let run = |slope_degrees, direction: f32| {
        let (mut world, mut physics, actor) = fixture();
        world
            .world_mut()
            .get::<&mut Transform>(actor)
            .unwrap()
            .position
            .x = -direction;
        let ramp = body(
            &mut world,
            "ramp",
            [0.0, 0.0],
            ColliderShape::ConvexPolygon {
                vertices: PolygonVertices::new(&[[0.0, 0.0], [10.0, 0.0], [10.0, 5.0]]).unwrap(),
            },
            RigidBodyType::Static,
        );
        world
            .world_mut()
            .get::<&mut Transform>(ramp)
            .unwrap()
            .scale
            .x = direction;
        sync_physics_with_ecs(&mut physics, &mut world);
        for _ in 0..60 {
            advance(
                &mut world,
                &mut physics,
                actor,
                [0.15 * direction, -0.05],
                CharacterOptions {
                    slope_degrees,
                    ..options()
                },
            );
        }
        let p = pos(&world, actor);
        Vec2::new(p.x * direction, p.y)
    };
    for direction in [1.0, -1.0] {
        let walkable = run(40.0, direction);
        let steep = run(10.0, direction);
        assert!(
            walkable.x > 5.0 && walkable.y > 3.0,
            "{direction}: {walkable:?}"
        );
        assert!(steep.x < 1.0 && steep.y < 2.0, "{direction}: {steep:?}");
    }
}
#[test]
fn autostep_climbs_small_stair_and_refuses_tall_stair() {
    let run = |step_height: f32, stair_height: f32, direction: f32| {
        let (mut world, mut physics, actor) = fixture();
        body(
            &mut world,
            "stair",
            [4.0 * direction, stair_height / 2.0],
            rect(2.0, stair_height / 2.0),
            RigidBodyType::Static,
        );
        sync_physics_with_ecs(&mut physics, &mut world);
        for _ in 0..30 {
            advance(
                &mut world,
                &mut physics,
                actor,
                [0.15 * direction, -0.05],
                CharacterOptions {
                    step_height,
                    ..options()
                },
            );
        }
        let p = pos(&world, actor);
        Vec2::new(p.x * direction, p.y)
    };
    for direction in [1.0, -1.0] {
        let on = run(0.6, 0.5, direction);
        let off = run(0.0, 0.5, direction);
        let tall = run(0.6, 1.0, direction);
        assert!(on.x > 3.5 && on.y > 1.45, "{direction}: {on:?}");
        assert!(off.x < 2.0, "{direction}: {off:?}");
        assert!(tall.x < 2.0, "{direction}: {tall:?}");
    }
}
#[test]
fn snap_follows_small_drop_but_preserves_jump_and_large_drop() {
    let run = |snap_distance: f32, delta, drop: f32| {
        let mut world = GameWorld::new();
        let mut physics = PhysicsWorld::new();
        body(
            &mut world,
            "upper",
            [-5.0, -0.5],
            rect(5.0, 0.5),
            RigidBodyType::Static,
        );
        body(
            &mut world,
            "lower",
            [5.0, -0.5 - drop],
            rect(5.0, 0.5),
            RigidBodyType::Static,
        );
        body(
            &mut world,
            "actor",
            [-0.6, 1.02],
            capsule(),
            RigidBodyType::Kinematic,
        );
        sync_physics_with_ecs(&mut physics, &mut world);
        physics
            .character_movement(
                "actor",
                delta,
                CharacterOptions {
                    snap_distance,
                    ..options()
                },
            )
            .unwrap()
    };
    let snap = run(0.5, [1.5, 0.0], 0.2);
    let off = run(0.0, [1.5, 0.0], 0.2);
    assert!(snap.grounded && snap.translation[1] < -0.15, "{snap:?}");
    assert!(off.translation[1] > -0.01, "{off:?}");
    let jump = run(0.5, [1.5, 0.5], 0.2);
    assert!(!jump.grounded && jump.translation[1] > 0.49, "{jump:?}");
    assert!(run(0.5, [1.5, 0.0], 1.0).translation[1] > -0.01);
}
#[test]
fn query_rejects_invalid_options_unsupported_and_ambiguous_targets_without_mutation() {
    let (mut world, mut physics, actor) = fixture();
    let before = pos(&world, actor);
    for delta in [[f32::NAN, 0.0], [f32::INFINITY, 0.0], [1_000_001.0, 0.0]] {
        assert!(physics
            .character_movement("actor", delta, options())
            .is_err());
    }
    for bad in [
        CharacterOptions {
            slope_degrees: 90.0,
            ..options()
        },
        CharacterOptions {
            step_height: -1.0,
            ..options()
        },
        CharacterOptions {
            snap_distance: f32::NAN,
            ..options()
        },
    ] {
        assert!(physics
            .character_movement("actor", [1.0, 0.0], bad)
            .is_err());
    }
    assert!(physics
        .character_movement("missing", [1.0, 0.0], options())
        .is_err());
    assert!(physics
        .character_movement("floor", [1.0, 0.0], options())
        .is_err());
    world
        .world_mut()
        .get::<&mut Collider2D>(actor)
        .unwrap()
        .is_sensor = true;
    sync_physics_with_ecs(&mut physics, &mut world);
    assert!(physics
        .character_movement("actor", [1.0, 0.0], options())
        .is_err());
    body(
        &mut world,
        "actor",
        [10.0, 2.0],
        capsule(),
        RigidBodyType::Kinematic,
    );
    sync_physics_with_ecs(&mut physics, &mut world);
    assert!(physics
        .character_movement("actor", [1.0, 0.0], options())
        .is_err());
    assert_eq!(pos(&world, actor), before);
}
#[test]
fn script_commit_converts_rotated_parent_and_scene_offset_and_clears_velocity() {
    for parented in [false, true] {
        let mut world = GameWorld::new();
        let actor = body(
            &mut world,
            "actor",
            [1.0, 0.0],
            capsule(),
            RigidBodyType::Kinematic,
        );
        if parented {
            let parent = world.world_mut().spawn((Transform::new(10.0, 20.0)
                .with_rotation(std::f32::consts::FRAC_PI_2)
                .with_scale(Vec2::splat(2.0)),));
            world
                .world_mut()
                .insert_one(actor, ParentLink(parent))
                .unwrap();
        } else {
            world
                .world_mut()
                .insert_one(actor, WorldOffset([10.0, 20.0]))
                .unwrap();
        }
        let mut session = session(
            "let m=move_character(\"actor\",1.0,0.0,45.0,0.0,0.0);state_set(\"movement\",m);",
        );
        kiln_runtime::update_global_transforms(&mut world).unwrap();
        let before = pos(&world, actor);
        for _ in 0..10 {
            session.step(&mut world, (0.0, 0.0), 1.0 / 60.0).unwrap();
        }
        assert!(
            (pos(&world, actor) - before - Vec2::new(10.0, 0.0)).length() < 0.001,
            "{:?} {before:?}",
            pos(&world, actor)
        );
        assert!(
            matches!(session.root_script_state("movement"), Some(Value::Array(v)) if v.len()==7)
        );
        assert_eq!(
            world
                .world_ref()
                .get::<&RigidBody2D>(actor)
                .unwrap()
                .linear_velocity,
            [0.0; 2]
        );
    }
}
#[test]
fn script_failure_is_atomic_and_duplicate_request_does_not_move_twice() {
    let mut world = GameWorld::new();
    let actor = body(
        &mut world,
        "actor",
        [0.0, 2.0],
        capsule(),
        RigidBodyType::Kinematic,
    );
    let mut failing = session("let m=move_character(\"actor\",1.0,0.0,45.0,0.0,0.0);let bad=1/0;");
    assert!(failing.step(&mut world, (0.0, 0.0), 1.0 / 60.0).is_err());
    assert_eq!(
        world.world_ref().get::<&Transform>(actor).unwrap().position,
        Vec2::new(0.0, 2.0)
    );
    let mut session = session("let a=move_character(\"actor\",1.0,0.0,45.0,0.0,0.0);let b=move_character(\"actor\",1.0,0.0,45.0,0.0,0.0);state_set(\"second\",b);");
    session.step(&mut world, (0.0, 0.0), 1.0 / 60.0).unwrap();
    assert_eq!(
        session.root_script_state("second"),
        Some(&Value::Bool(false))
    );
    assert!((pos(&world, actor).x - 1.0).abs() < 0.001);
}
#[test]
fn idle_or_blocked_script_cannot_reuse_inferred_kinematic_velocity() {
    let mut world = GameWorld::new();
    let actor = body(
        &mut world,
        "actor",
        [0.0, 2.0],
        capsule(),
        RigidBodyType::Kinematic,
    );
    let mut session=session("let dx=0.0;if get_frame_count()<3 {dx=1.0;}let m=move_character(\"actor\",dx,0.0,45.0,0.0,0.0);");
    for _ in 0..10 {
        session.step(&mut world, (0.0, 0.0), 1.0 / 60.0).unwrap();
    }
    assert!(
        (pos(&world, actor).x - 2.0).abs() < 0.001,
        "{:?}",
        pos(&world, actor)
    );
}

#[test]
fn stair_checks_refuse_a_low_ceiling_and_do_not_climb_or_push_dynamic_obstacles() {
    for dynamic in [false, true] {
        let (mut world, mut physics, actor) = fixture();
        let obstacle = body(
            &mut world,
            "stair",
            [4.0, 0.25],
            rect(2.0, 0.25),
            if dynamic {
                RigidBodyType::Dynamic
            } else {
                RigidBodyType::Static
            },
        );
        if !dynamic {
            body(
                &mut world,
                "ceiling",
                [4.0, 2.1],
                rect(4.0, 0.1),
                RigidBodyType::Static,
            );
        }
        sync_physics_with_ecs(&mut physics, &mut world);
        for _ in 0..30 {
            advance(
                &mut world,
                &mut physics,
                actor,
                [0.15, -0.05],
                CharacterOptions {
                    step_height: 0.6,
                    ..options()
                },
            );
        }
        assert!(
            pos(&world, actor).x < 2.0,
            "{dynamic}: {:?}",
            pos(&world, actor)
        );
        assert!((pos(&world, obstacle).x - 4.0).abs() < 0.001);
    }
}

#[test]
fn every_authored_shape_can_cast_against_solid_geometry() {
    for shape in [
        capsule(),
        ColliderShape::Circle { radius: 0.5 },
        rect(0.5, 1.0),
        ColliderShape::ConvexPolygon {
            vertices: PolygonVertices::new(&[[-0.5, -1.0], [0.5, -1.0], [0.0, 1.0]]).unwrap(),
        },
    ] {
        let (mut world, mut physics, actor) = fixture();
        world
            .world_mut()
            .get::<&mut Collider2D>(actor)
            .unwrap()
            .shape = shape;
        body(
            &mut world,
            "wall",
            [5.0, 2.0],
            rect(0.1, 4.0),
            RigidBodyType::Static,
        );
        sync_physics_with_ecs(&mut physics, &mut world);
        let movement = physics
            .character_movement("actor", [100.0, -10.0], options())
            .unwrap();
        assert!(movement.wall_right, "{shape:?}: {movement:?}");
        assert!(movement.translation[0] < 4.9);
    }
}

#[test]
fn stale_start_position_refuses_to_overwrite_an_earlier_transform_command() {
    let mut world = GameWorld::new();
    let actor = body(
        &mut world,
        "actor",
        [0.0, 2.0],
        capsule(),
        RigidBodyType::Kinematic,
    );
    let mut session = session(
        "set_entity_pos(\"actor\",50.0,2.0);let m=move_character(\"actor\",1.0,0.0,45.0,0.0,0.0);",
    );
    session.step(&mut world, (0.0, 0.0), 1.0 / 60.0).unwrap();
    assert_eq!(pos(&world, actor).x, 50.0);
}

#[test]
fn saved_course_runs_at_varied_render_rates_through_the_shared_fixed_clock() {
    let project =
        kiln_core::Project::from_toml(include_str!("../../samples/character_course/kiln.toml"))
            .unwrap();
    let mut finals = Vec::new();
    for fps in [30, 60, 144] {
        let mut session = SliceSession::with_scene_sources(&project, "main", |_| {
            Ok(include_str!("../../samples/character_course/scripts/main.ks").into())
        })
        .unwrap();
        let mut world = GameWorld::new();
        kiln_runtime::spawn_scene(&mut world, &project, "main", &mut |_, c, _| {
            kiln_runtime::Sprite::new(c[0], c[1], c[2], c[3])
        });
        let actor = world
            .world_ref()
            .query::<(hecs::Entity, &SourceId)>()
            .iter()
            .find(|(_, id)| id.0 == "actor")
            .unwrap()
            .0;
        let mut clock = kiln_runtime::play_clock::PlayClock::default();
        for _ in 0..fps * 6 {
            for _ in 0..clock.advance(1.0 / fps as f64) {
                session.step(&mut world, (0.0, 0.0), 1.0 / 60.0).unwrap();
            }
        }
        for flag in ["stairs", "ramp", "grounded", "right_wall", "passed"] {
            assert_eq!(
                session.root_script_state(flag),
                Some(&Value::Bool(true)),
                "{fps}fps {flag} at {:?}",
                pos(&world, actor)
            );
        }
        finals.push(pos(&world, actor));
    }
    assert_eq!(finals[0], finals[1]);
    assert_eq!(finals[1], finals[2]);
}
