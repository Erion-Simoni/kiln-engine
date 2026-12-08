#![cfg(feature = "physics")]
use kiln_core::{
    physics_data::{
        Collider2D, ColliderShape, Joint2D, JointType, PolygonVertices, RigidBody2D, RigidBodyType,
    },
    Component, Project, Transform,
};
use kiln_ir::Value;
use kiln_runtime::{
    physics::{sync_physics_with_ecs, PhysicsWorld},
    GameSave, GameWorld, GlobalTransform, PhysicsBody, SliceSession, SourceId, Sprite,
};
use rapier2d::prelude::RigidBodyHandle;

fn fixture(shape: ColliderShape, ccd: bool, sign: f32) -> (GameWorld, PhysicsWorld, hecs::Entity) {
    let mut world = GameWorld::new();
    let actor = world.world_mut().spawn((
        SourceId::new("shot"),
        Transform::new(-20.0 * sign, 0.0),
        RigidBody2D {
            linear_velocity: [6000.0 * sign, 0.0],
            gravity_scale: 0.0,
            ccd_enabled: ccd,
            ..Default::default()
        },
        Collider2D {
            shape,
            friction: 0.0,
            layer: 1,
            mask: 2,
            ..Default::default()
        },
    ));
    world.world_mut().spawn((
        SourceId::new("wall"),
        Transform::new(0.0, 0.0),
        RigidBody2D {
            body_type: RigidBodyType::Kinematic,
            linear_velocity: [0.0, 1.0],
            ccd_enabled: false,
            ..Default::default()
        },
        Collider2D {
            shape: ColliderShape::Rectangle {
                half_width: 0.1,
                half_height: 20.0,
            },
            friction: 0.0,
            layer: 2,
            mask: 1,
            ..Default::default()
        },
    ));
    (world, PhysicsWorld::new(), actor)
}
fn handle(world: &GameWorld, actor: hecs::Entity) -> RigidBodyHandle {
    let h = world.world_ref().get::<&PhysicsBody>(actor).unwrap();
    RigidBodyHandle::from_raw_parts(h.handle, h.generation)
}
fn position(world: &GameWorld, actor: hecs::Entity) -> kiln_core::Vec2 {
    world.world_ref().get::<&Transform>(actor).unwrap().position
}

#[test]
fn fast_solids_stop_at_thin_walls_in_both_directions_and_ordinary_controls_cross() {
    for shape in [
        ColliderShape::Circle { radius: 0.5 },
        ColliderShape::Capsule {
            half_height: 0.5,
            radius: 0.5,
        },
        ColliderShape::Rectangle {
            half_width: 0.5,
            half_height: 0.5,
        },
        ColliderShape::ConvexPolygon {
            vertices: PolygonVertices::new(&[[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]])
                .unwrap(),
        },
    ] {
        for sign in [-1.0, 1.0] {
            for ccd in [false, true] {
                let (mut world, mut physics, actor) = fixture(shape, ccd, sign);
                let events = sync_physics_with_ecs(&mut physics, &mut world);
                let x = position(&world, actor).x * sign;
                assert!(
                    if ccd {
                        (-20.0..0.0).contains(&x)
                    } else {
                        x > 20.0
                    },
                    "{shape:?} ccd={ccd} sign={sign}: {x}"
                );
                assert_eq!(
                    physics.rigid_body_set[handle(&world, actor)].is_ccd_enabled(),
                    ccd
                );
                if ccd {
                    let mut entered = events.iter().any(|e| e.started);
                    for _ in 0..20 {
                        entered |= sync_physics_with_ecs(&mut physics, &mut world)
                            .iter()
                            .any(|e| e.started);
                        assert!(position(&world, actor).x * sign < 0.0);
                    }
                    assert!(entered, "CCD impact must become a real contact");
                }
            }
        }
    }
}

#[test]
fn ccd_keeps_sensors_and_collision_masks_nonblocking() {
    for sensor in [false, true] {
        let (mut world, mut physics, actor) =
            fixture(ColliderShape::Circle { radius: 0.5 }, true, 1.0);
        {
            let mut collider = world.world_mut().get::<&mut Collider2D>(actor).unwrap();
            if sensor {
                collider.is_sensor = true;
            } else {
                collider.mask = 4;
            }
        }
        sync_physics_with_ecs(&mut physics, &mut world);
        assert!(position(&world, actor).x > 20.0);
        assert_eq!(
            world
                .world_ref()
                .get::<&RigidBody2D>(actor)
                .unwrap()
                .linear_velocity,
            [6000.0, 0.0]
        );
    }
}

#[test]
fn ccd_tiers_keep_fixed_sweeps_and_exclude_full_ccd_dynamic_pairs() {
    for (kind, target_ccd, blocked) in [
        (RigidBodyType::Static, false, true),
        (RigidBodyType::Dynamic, false, true),
        (RigidBodyType::Dynamic, true, false),
    ] {
        let ccd = kind != RigidBodyType::Static;
        let (mut world, mut physics, actor) =
            fixture(ColliderShape::Circle { radius: 0.5 }, ccd, 1.0);
        for (id, body) in world
            .world_mut()
            .query::<(&SourceId, &mut RigidBody2D)>()
            .iter()
        {
            if id.0 == "wall" {
                body.body_type = kind;
                body.ccd_enabled = target_ccd;
                body.linear_velocity = [0.0; 2];
                body.gravity_scale = 0.0;
            }
        }
        sync_physics_with_ecs(&mut physics, &mut world);
        let x = position(&world, actor).x;
        assert!(
            if blocked { x < 0.0 } else { x > 20.0 },
            "{kind:?}, target full CCD={target_ccd}: {x}"
        );
    }
}

#[test]
fn dynamic_speeds_use_the_explicit_engine_bound_instead_of_rapiers_default() {
    let (mut world, mut physics, actor) =
        fixture(ColliderShape::Circle { radius: 0.5 }, false, 1.0);
    {
        let mut body = world.world_mut().get::<&mut RigidBody2D>(actor).unwrap();
        body.linear_velocity = [15_000.0, 0.0];
    }
    world
        .world_mut()
        .get::<&mut Collider2D>(actor)
        .unwrap()
        .mask = 4;
    sync_physics_with_ecs(&mut physics, &mut world);
    let body = world.world_ref().get::<&RigidBody2D>(actor).unwrap();
    assert_eq!(
        body.linear_velocity,
        [kiln_runtime::physics::MAX_LINEAR_SPEED, 0.0]
    );
}

#[test]
fn live_ccd_toggles_keep_body_velocity_contacts_and_handles() {
    let (mut world, mut physics, actor) = fixture(ColliderShape::Circle { radius: 0.5 }, true, 1.0);
    world
        .world_mut()
        .get::<&mut Transform>(actor)
        .unwrap()
        .position
        .x = -0.6;
    world
        .world_mut()
        .get::<&mut RigidBody2D>(actor)
        .unwrap()
        .linear_velocity = [0.0; 2];
    assert!(sync_physics_with_ecs(&mut physics, &mut world)
        .iter()
        .any(|e| e.started));
    let original = handle(&world, actor);
    for ccd in [false, true, false] {
        world
            .world_mut()
            .get::<&mut RigidBody2D>(actor)
            .unwrap()
            .ccd_enabled = ccd;
        let events = sync_physics_with_ecs(&mut physics, &mut world);
        assert!(
            events.is_empty(),
            "Toggling CCD created artificial transitions: {events:?}"
        );
        assert_eq!(handle(&world, actor), original);
        assert_eq!(physics.rigid_body_set[original].is_ccd_enabled(), ccd);
        assert_eq!(
            physics.rigid_body_set[original].linvel().to_array(),
            [0.0; 2]
        );
    }
}

#[test]
fn live_ccd_changes_preserve_joint_associations() {
    let (mut world, mut physics, actor) = fixture(ColliderShape::Circle { radius: 0.5 }, true, 1.0);
    world
        .world_mut()
        .get::<&mut RigidBody2D>(actor)
        .unwrap()
        .linear_velocity = [0.0; 2];
    world
        .world_mut()
        .insert_one(
            actor,
            Joint2D {
                entity_a: "shot".into(),
                entity_b: "wall".into(),
                joint_type: JointType::Distance,
                anchor_a: [0.0; 2],
                anchor_b: [0.0; 2],
                reference_angle: 0.0,
                length: 20.0,
                lower_translation: 0.0,
                upper_translation: 0.0,
                enable_limit: false,
                motor_speed: 0.0,
                max_motor_torque: 0.0,
                enable_motor: false,
            },
        )
        .unwrap();
    sync_physics_with_ecs(&mut physics, &mut world);
    let original = handle(&world, actor);
    let joint = physics.joint_set.iter().next().unwrap().0;
    world
        .world_mut()
        .get::<&mut RigidBody2D>(actor)
        .unwrap()
        .ccd_enabled = false;
    sync_physics_with_ecs(&mut physics, &mut world);
    assert_eq!(handle(&world, actor), original);
    assert_eq!(physics.joint_set.iter().next().unwrap().0, joint);
    assert_eq!(physics.joint_set.len(), 1);
    assert_eq!(physics.joint_set.get(joint).unwrap().body1(), original);
}

fn project() -> Project {
    Project::from_toml(include_str!("../../samples/ccd_2d/kiln.toml")).unwrap()
}
const SOURCE: &str = include_str!("../../samples/ccd_2d/scripts/main.ks");
fn launch(p: &Project) -> (SliceSession, GameWorld) {
    let session = SliceSession::with_scene_sources(p, "main", |_| Ok(SOURCE.into())).unwrap();
    let mut world = GameWorld::new();
    kiln_runtime::spawn_scene(&mut world, p, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    (session, world)
}

#[test]
fn saved_ccd_course_proves_real_contacts_at_30_60_144_render_hz() {
    let p = project();
    let mut finals = Vec::new();
    for fps in [30, 60, 144] {
        let (mut session, mut world) = launch(&p);
        let mut clock = kiln_runtime::play_clock::PlayClock::default();
        for _ in 0..fps {
            for _ in 0..clock.advance(1.0 / fps as f64) {
                session.step(&mut world, (0.0, 0.0), 1.0 / 60.0).unwrap();
            }
        }
        assert_eq!(
            session.root_script_state("passed"),
            Some(&Value::Bool(true))
        );
        let mut positions: Vec<_> = world
            .world_ref()
            .query::<(&SourceId, &GlobalTransform)>()
            .iter()
            .map(|(id, pose)| (id.0.clone(), pose.position.to_array()))
            .collect();
        positions.sort_by(|a, b| a.0.cmp(&b.0));
        finals.push(positions);
    }
    assert_eq!(finals[0], finals[1]);
    assert_eq!(finals[0], finals[2]);
}

#[test]
fn logical_saves_keep_ccd_flags_and_legacy_body_fields_default_enabled() {
    let p = project();
    let (session, world) = launch(&p);
    let saved = session.snapshot(&world).unwrap();
    let saved = GameSave::from_json(&saved.to_json().unwrap()).unwrap();
    let (_, restored) = saved.restore(&p, |_| Ok(SOURCE.into()), |_| None).unwrap();
    for (source, body) in restored
        .world_ref()
        .query::<(&SourceId, &RigidBody2D)>()
        .iter()
    {
        assert_eq!(
            body.ccd_enabled,
            !["ordinary", "wall"].contains(&source.0.as_str())
        );
    }
    let mut legacy = saved;
    for entity in &mut legacy.scene.entities {
        for component in &mut entity.components {
            if let Component::Physics { body, .. } = component {
                body.ccd_enabled = true;
            }
        }
    }
    let json = legacy
        .to_json()
        .unwrap()
        .replace(",\"ccd_enabled\":true", "");
    assert!(!json.contains("ccd_enabled"));
    let legacy = GameSave::from_json(&json).unwrap();
    let (_, restored) = legacy.restore(&p, |_| Ok(SOURCE.into()), |_| None).unwrap();
    for body in restored.world_ref().query::<&RigidBody2D>().iter() {
        assert!(body.ccd_enabled);
    }
}
