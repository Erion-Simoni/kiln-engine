#![cfg(feature = "physics")]
use kiln_core::{
    physics_data::{Collider2D, ColliderShape, PolygonVertices, RigidBody2D, RigidBodyType},
    Transform, Vec2,
};
use kiln_runtime::physics::{sync_physics_with_ecs, PhysicsWorld};
use kiln_runtime::{GameWorld, SourceId};
fn body(
    world: &mut GameWorld,
    id: &str,
    pos: [f32; 2],
    shape: ColliderShape,
    kind: RigidBodyType,
    sensor: bool,
) -> hecs::Entity {
    world.world_mut().spawn((
        SourceId::new(id),
        Transform::new(pos[0], pos[1]),
        RigidBody2D {
            body_type: kind,
            ..Default::default()
        },
        Collider2D {
            shape,
            is_sensor: sensor,
            ..Default::default()
        },
    ))
}
fn collisions(physics: &mut PhysicsWorld, world: &mut GameWorld) -> Vec<(String, String, bool)> {
    sync_physics_with_ecs(physics, world)
        .into_iter()
        .map(|e| (e.entity_a, e.entity_b, e.started))
        .collect()
}
fn triangle() -> ColliderShape {
    ColliderShape::ConvexPolygon {
        vertices: PolygonVertices::new(&[[-1.0, -1.0], [1.0, -1.0], [0.0, 1.0]]).unwrap(),
    }
}
#[test]
fn capsule_and_polygon_queries_use_real_geometry_not_bounding_boxes() {
    let mut world = GameWorld::new();
    let mut physics = PhysicsWorld::new();
    physics.set_gravity(0.0, 0.0);
    body(
        &mut world,
        "capsule",
        [0.0, 0.0],
        ColliderShape::Capsule {
            half_height: 1.0,
            radius: 0.5,
        },
        RigidBodyType::Static,
        false,
    );
    body(
        &mut world,
        "triangle",
        [4.0, 0.0],
        triangle(),
        RigidBodyType::Static,
        false,
    );
    sync_physics_with_ecs(&mut physics, &mut world);
    let hit = physics
        .raycast_hit([-2.0, 1.4], [1.0, 0.0], 3.0, u16::MAX, None, true)
        .unwrap();
    assert_eq!(hit.source_id, "capsule");
    assert!((hit.distance - 1.7).abs() < 0.001);
    assert!(physics
        .overlap_circle([0.49, 1.49], 0.001, u16::MAX)
        .is_empty());
    assert!(physics
        .overlap_circle([4.9, 0.9], 0.01, u16::MAX)
        .is_empty());
    assert_eq!(
        physics.overlap_circle([4.0, 0.0], 0.1, u16::MAX),
        ["triangle"]
    );
    let hit = physics
        .raycast_hit([4.0, 3.0], [0.0, -1.0], 4.0, u16::MAX, None, true)
        .unwrap();
    assert_eq!(hit.source_id, "triangle");
    assert!((hit.distance - 2.0).abs() < 0.001);
}
#[test]
fn capsule_scales_rotates_and_zero_height_matches_circle() {
    let mut world = GameWorld::new();
    let mut physics = PhysicsWorld::new();
    physics.set_gravity(0.0, 0.0);
    let h = body(
        &mut world,
        "capsule",
        [10.0, 20.0],
        ColliderShape::Capsule {
            half_height: 1.0,
            radius: 0.5,
        },
        RigidBodyType::Static,
        false,
    );
    *world.world_mut().get::<&mut Transform>(h).unwrap() = Transform::new(10.0, 20.0)
        .with_scale(Vec2::new(-2.0, 3.0))
        .with_rotation(std::f32::consts::FRAC_PI_2);
    sync_physics_with_ecs(&mut physics, &mut world);
    let hit = physics
        .raycast_hit([0.0, 20.0], [1.0, 0.0], 20.0, u16::MAX, None, false)
        .unwrap();
    assert!((hit.distance - 5.5).abs() < 0.001);
    world.world_mut().get::<&mut Collider2D>(h).unwrap().shape = ColliderShape::Capsule {
        half_height: 0.0,
        radius: 0.5,
    };
    sync_physics_with_ecs(&mut physics, &mut world);
    assert_eq!(physics.rigid_body_set.len(), 1);
    assert_eq!(physics.collider_set.len(), 1);
    let hit = physics
        .raycast_hit([0.0, 20.0], [1.0, 0.0], 20.0, u16::MAX, None, false)
        .unwrap();
    assert!((hit.distance - 8.5).abs() < 0.001);
}
#[test]
fn shape_changes_and_overflow_remove_old_geometry_without_leaking_bodies() {
    let mut world = GameWorld::new();
    let mut physics = PhysicsWorld::new();
    physics.set_gravity(0.0, 0.0);
    let h = body(
        &mut world,
        "body",
        [0.0, 0.0],
        ColliderShape::Capsule {
            half_height: 1.0,
            radius: 0.5,
        },
        RigidBodyType::Static,
        false,
    );
    sync_physics_with_ecs(&mut physics, &mut world);
    world.world_mut().get::<&mut Collider2D>(h).unwrap().shape = triangle();
    sync_physics_with_ecs(&mut physics, &mut world);
    assert_eq!(physics.rigid_body_set.len(), 1);
    assert_eq!(physics.collider_set.len(), 1);
    assert_eq!(
        physics.overlap_circle([0.75, -0.75], 0.01, u16::MAX),
        ["body"]
    );
    world.world_mut().get::<&mut Transform>(h).unwrap().scale = Vec2::splat(f32::MAX);
    sync_physics_with_ecs(&mut physics, &mut world);
    assert_eq!(physics.rigid_body_set.len(), 0);
    assert_eq!(physics.collider_set.len(), 0);
    assert!(world
        .world_ref()
        .get::<&kiln_runtime::world::PhysicsBody>(h)
        .is_err());
    world.world_mut().get::<&mut Transform>(h).unwrap().scale = Vec2::new(-2.0, 1.0);
    sync_physics_with_ecs(&mut physics, &mut world);
    assert_eq!(physics.rigid_body_set.len(), 1);
    assert_eq!(
        physics.overlap_circle([-1.5, -0.75], 0.01, u16::MAX),
        ["body"]
    );
}
#[test]
fn new_shapes_preserve_sensor_enter_exit_and_removal_events() {
    let mut world = GameWorld::new();
    let mut physics = PhysicsWorld::new();
    physics.set_gravity(0.0, 0.0);
    let cap = body(
        &mut world,
        "actor",
        [0.0, 0.0],
        ColliderShape::Capsule {
            half_height: 0.25,
            radius: 0.25,
        },
        RigidBodyType::Dynamic,
        false,
    );
    body(
        &mut world,
        "sensor",
        [0.0, 0.0],
        triangle(),
        RigidBodyType::Static,
        true,
    );
    let enters = collisions(&mut physics, &mut world);
    assert_eq!(enters, [("actor".into(), "sensor".into(), true)]);
    assert!(collisions(&mut physics, &mut world).is_empty());
    world
        .world_mut()
        .get::<&mut Transform>(cap)
        .unwrap()
        .position
        .x = 10.0;
    assert_eq!(
        collisions(&mut physics, &mut world),
        [("actor".into(), "sensor".into(), false)]
    );
    world
        .world_mut()
        .get::<&mut Transform>(cap)
        .unwrap()
        .position
        .x = 0.0;
    assert_eq!(
        collisions(&mut physics, &mut world),
        [("actor".into(), "sensor".into(), true)]
    );
    world.world_mut().remove_one::<Collider2D>(cap).unwrap();
    assert_eq!(
        collisions(&mut physics, &mut world),
        [("actor".into(), "sensor".into(), false)]
    );
}
#[test]
fn dynamic_capsule_settles_on_a_convex_polygon_solid() {
    let mut world = GameWorld::new();
    let mut physics = PhysicsWorld::new();
    body(
        &mut world,
        "floor",
        [0.0, -1.0],
        ColliderShape::ConvexPolygon {
            vertices: PolygonVertices::new(&[[-10.0, -0.5], [10.0, -0.5], [8.0, 0.5], [-8.0, 0.5]])
                .unwrap(),
        },
        RigidBodyType::Static,
        false,
    );
    let cap = body(
        &mut world,
        "actor",
        [0.0, 4.0],
        ColliderShape::Capsule {
            half_height: 1.0,
            radius: 0.5,
        },
        RigidBodyType::Dynamic,
        false,
    );
    for _ in 0..240 {
        sync_physics_with_ecs(&mut physics, &mut world);
    }
    let pose = world.world_ref().get::<&Transform>(cap).unwrap();
    assert!((pose.position.y - 1.0).abs() < 0.05, "{pose:?}");
}

#[test]
fn authored_shape_sample_runs_and_preserves_shapes_through_logical_save_load() {
    use kiln_render::TextureId;
    use kiln_runtime::{GameSave, SliceSession, Sprite};
    let project =
        kiln_core::Project::from_toml(include_str!("../../samples/collider_shapes/kiln.toml"))
            .unwrap();
    let source = include_str!("../../samples/collider_shapes/scripts/main.ks");
    let mut session =
        SliceSession::with_scene_sources(&project, "main", |_| Ok(source.into())).unwrap();
    let mut world = GameWorld::new();
    kiln_runtime::spawn_scene(&mut world, &project, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    for _ in 0..240 {
        session.step(&mut world, (0.0, 0.0), 1.0 / 60.0).unwrap();
    }
    for flag in [
        "capsule_ok",
        "polygon_ok",
        "corners_ok",
        "interiors_ok",
        "settled",
        "passed",
    ] {
        assert_eq!(
            session.root_script_state(flag),
            Some(&kiln_ir::Value::Bool(true)),
            "{flag}"
        );
    }
    let saved = session.snapshot(&world).unwrap();
    let decoded = GameSave::from_json(&saved.to_json().unwrap()).unwrap();
    for id in ["capsule", "polygon", "falling"] {
        let original = project.scenes["main"]
            .entities
            .iter()
            .find(|e| e.id == id)
            .unwrap();
        let saved = decoded.scene.entities.iter().find(|e| e.id == id).unwrap();
        let shape = |entity: &kiln_core::Entity| {
            entity
                .components
                .iter()
                .find_map(|c| match c {
                    kiln_core::Component::Physics { collider, .. } => Some(collider.shape),
                    _ => None,
                })
                .unwrap()
        };
        assert_eq!(shape(original), shape(saved));
    }
    let (mut restored, mut other) = decoded
        .restore(
            &project,
            |_| Ok(source.into()),
            |_| Some((TextureId::WHITE, [1, 1])),
        )
        .unwrap();
    for _ in 0..30 {
        restored.step(&mut other, (0.0, 0.0), 1.0 / 60.0).unwrap();
    }
    assert_eq!(
        restored.root_script_state("passed"),
        Some(&kiln_ir::Value::Bool(true))
    );
}
