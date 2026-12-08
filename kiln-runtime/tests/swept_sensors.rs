#![cfg(feature = "physics")]
use kiln_core::{physics_data::*, Transform};
use kiln_runtime::{
    physics::{sync_physics_with_ecs, PhysicsWorld},
    GameWorld, PhysicsBody, SourceId,
};
use rapier2d::prelude::{ActiveEvents, ColliderBuilder, RigidBodyHandle};

fn rect(x: f32, y: f32) -> ColliderShape {
    ColliderShape::Rectangle {
        half_width: x,
        half_height: y,
    }
}
fn fixture(
    shape: ColliderShape,
    sign: f32,
) -> (GameWorld, PhysicsWorld, hecs::Entity, hecs::Entity) {
    let mut world = GameWorld::new();
    let actor = world.world_mut().spawn((
        SourceId::new("shot"),
        Transform::new(-20.0 * sign, 0.0),
        RigidBody2D {
            linear_velocity: [6000.0 * sign, 0.0],
            gravity_scale: 0.0,
            ..Default::default()
        },
        Collider2D {
            shape,
            layer: 1,
            mask: 2,
            ..Default::default()
        },
    ));
    let sensor = world.world_mut().spawn((
        SourceId::new("trigger"),
        Transform::new(0.0, 0.0),
        RigidBody2D {
            body_type: RigidBodyType::Static,
            gravity_scale: 0.0,
            ..Default::default()
        },
        Collider2D {
            shape: rect(0.1, 4.0),
            is_sensor: true,
            layer: 2,
            mask: 1,
            ..Default::default()
        },
    ));
    (world, PhysicsWorld::new(), actor, sensor)
}
fn events(physics: &mut PhysicsWorld, world: &mut GameWorld) -> Vec<(String, String, bool)> {
    sync_physics_with_ecs(physics, world)
        .into_iter()
        .map(|e| (e.entity_a, e.entity_b, e.started))
        .collect()
}
fn crossing() -> Vec<(String, String, bool)> {
    vec![
        ("shot".into(), "trigger".into(), true),
        ("shot".into(), "trigger".into(), false),
    ]
}

#[test]
fn fast_shapes_cross_thin_sensors_in_both_directions_without_blocking_or_replay() {
    for shape in [
        ColliderShape::Circle { radius: 0.5 },
        rect(0.5, 0.5),
        ColliderShape::Capsule {
            half_height: 0.5,
            radius: 0.5,
        },
        ColliderShape::ConvexPolygon {
            vertices: PolygonVertices::new(&[[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]])
                .unwrap(),
        },
    ] {
        for sign in [-1.0, 1.0] {
            let (mut world, mut physics, actor, _) = fixture(shape, sign);
            assert_eq!(
                events(&mut physics, &mut world),
                crossing(),
                "{shape:?} {sign}"
            );
            assert!(
                world
                    .world_ref()
                    .get::<&Transform>(actor)
                    .unwrap()
                    .position
                    .x
                    * sign
                    > 20.0
            );
            assert_eq!(
                world
                    .world_ref()
                    .get::<&RigidBody2D>(actor)
                    .unwrap()
                    .linear_velocity,
                [6000.0 * sign, 0.0]
            );
            assert!(events(&mut physics, &mut world).is_empty());
        }
    }
}

#[test]
fn sensor_sweeps_follow_full_ccd_tiers_and_collision_masks() {
    for (kind, full, expected) in [
        (RigidBodyType::Static, false, true),
        (RigidBodyType::Kinematic, true, true),
        (RigidBodyType::Kinematic, false, false),
        (RigidBodyType::Dynamic, true, true),
    ] {
        let (mut world, mut physics, actor, sensor) = fixture(rect(0.5, 0.5), 1.0);
        world
            .world_mut()
            .get::<&mut RigidBody2D>(actor)
            .unwrap()
            .ccd_enabled = full;
        {
            let mut body = world.world_mut().get::<&mut RigidBody2D>(sensor).unwrap();
            body.body_type = kind;
            body.ccd_enabled = false;
        }
        let got = events(&mut physics, &mut world);
        assert_eq!(
            got,
            if expected { crossing() } else { vec![] },
            "{kind:?} full={full}"
        );
    }
    let (mut world, mut physics, actor, _) = fixture(rect(0.5, 0.5), 1.0);
    world
        .world_mut()
        .get::<&mut Collider2D>(actor)
        .unwrap()
        .mask = 4;
    assert!(events(&mut physics, &mut world).is_empty());
}

#[test]
fn sensors_beyond_a_solid_impact_do_not_emit_crossings() {
    let (mut world, mut physics, actor, _) = fixture(rect(0.5, 0.5), 1.0);
    world.world_mut().spawn((
        SourceId::new("wall"),
        Transform::new(-10.0, 0.0),
        RigidBody2D {
            body_type: RigidBodyType::Static,
            ..Default::default()
        },
        Collider2D {
            shape: rect(0.1, 4.0),
            layer: 2,
            mask: 1,
            ..Default::default()
        },
    ));
    for _ in 0..4 {
        assert!(events(&mut physics, &mut world)
            .iter()
            .all(|(a, b, _)| a != "trigger" && b != "trigger"));
        assert!(
            world
                .world_ref()
                .get::<&Transform>(actor)
                .unwrap()
                .position
                .x
                < -10.0
        );
    }
}

#[test]
fn ordinary_overlaps_emit_one_enter_and_one_exit_without_duplicate_sweeps() {
    let (mut world, mut physics, actor, _) = fixture(rect(0.5, 0.5), 1.0);
    world
        .world_mut()
        .get::<&mut Transform>(actor)
        .unwrap()
        .position
        .x = -1.5;
    world
        .world_mut()
        .get::<&mut RigidBody2D>(actor)
        .unwrap()
        .linear_velocity = [60.0, 0.0];
    let mut all = Vec::new();
    for _ in 0..6 {
        all.extend(events(&mut physics, &mut world));
    }
    assert_eq!(all, crossing());
}

#[test]
fn multiple_collider_hits_are_deduplicated_by_source_pair() {
    let (mut world, mut physics, actor, sensor) = fixture(rect(0.5, 0.5), 1.0);
    world
        .world_mut()
        .get::<&mut RigidBody2D>(actor)
        .unwrap()
        .linear_velocity = [0.0; 2];
    assert!(events(&mut physics, &mut world).is_empty());
    let body = *world.world_ref().get::<&PhysicsBody>(sensor).unwrap();
    physics.create_collider(
        ColliderBuilder::cuboid(0.2, 3.0)
            .sensor(true)
            .active_events(ActiveEvents::COLLISION_EVENTS),
        RigidBodyHandle::from_raw_parts(body.handle, body.generation),
    );
    world
        .world_mut()
        .get::<&mut RigidBody2D>(actor)
        .unwrap()
        .linear_velocity = [6000.0, 0.0];
    assert_eq!(events(&mut physics, &mut world), crossing());
}

#[test]
fn repeated_crossings_removal_and_teleports_leave_no_stale_events() {
    let (mut world, mut physics, actor, sensor) = fixture(rect(0.5, 0.5), 1.0);
    assert_eq!(events(&mut physics, &mut world), crossing());
    world
        .world_mut()
        .get::<&mut RigidBody2D>(actor)
        .unwrap()
        .linear_velocity = [-6000.0, 0.0];
    assert_eq!(events(&mut physics, &mut world), crossing());
    world
        .world_mut()
        .get::<&mut RigidBody2D>(actor)
        .unwrap()
        .linear_velocity = [0.0; 2];
    world
        .world_mut()
        .get::<&mut Transform>(actor)
        .unwrap()
        .position
        .x = 40.0;
    assert!(
        events(&mut physics, &mut world).is_empty(),
        "Teleport must not infer a swept trigger path"
    );
    world.world_mut().despawn(sensor).unwrap();
    assert!(events(&mut physics, &mut world).is_empty());
}

#[test]
fn multiple_sensors_have_stable_source_order_with_enter_before_exit() {
    let (mut world, mut physics, _, sensor) = fixture(rect(0.5, 0.5), 1.0);
    world.world_mut().get::<&mut SourceId>(sensor).unwrap().0 = "z-trigger".into();
    world.world_mut().spawn((
        SourceId::new("a-trigger"),
        Transform::new(20.0, 0.0),
        RigidBody2D {
            body_type: RigidBodyType::Static,
            ..Default::default()
        },
        Collider2D {
            shape: rect(0.1, 4.0),
            is_sensor: true,
            layer: 2,
            mask: 1,
            ..Default::default()
        },
    ));
    assert_eq!(
        events(&mut physics, &mut world),
        vec![
            ("a-trigger".into(), "shot".into(), true),
            ("a-trigger".into(), "shot".into(), false),
            ("shot".into(), "z-trigger".into(), true),
            ("shot".into(), "z-trigger".into(), false),
        ]
    );
}

#[test]
fn ending_an_ordinary_overlap_then_crossing_back_keeps_exit_enter_exit_order() {
    let (mut world, mut physics, actor, _) = fixture(rect(0.5, 0.5), 1.0);
    world
        .world_mut()
        .get::<&mut Transform>(actor)
        .unwrap()
        .position
        .x = -1.5;
    world
        .world_mut()
        .get::<&mut RigidBody2D>(actor)
        .unwrap()
        .linear_velocity = [60.0, 0.0];
    let mut prior = Vec::new();
    for _ in 0..3 {
        prior.extend(events(&mut physics, &mut world));
    }
    assert_eq!(prior, vec![("shot".into(), "trigger".into(), true)]);
    world
        .world_mut()
        .get::<&mut RigidBody2D>(actor)
        .unwrap()
        .linear_velocity = [-6000.0, 0.0];
    assert_eq!(
        events(&mut physics, &mut world),
        vec![
            ("shot".into(), "trigger".into(), false),
            ("shot".into(), "trigger".into(), true),
            ("shot".into(), "trigger".into(), false),
        ]
    );
    assert!(events(&mut physics, &mut world).is_empty());
}
