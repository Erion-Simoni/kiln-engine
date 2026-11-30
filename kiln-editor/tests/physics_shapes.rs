use kiln_core::{
    physics_data::{Collider2D, ColliderShape, PolygonVertices, RigidBody2D},
    Project,
};
use kiln_editor::{
    component_command::{ComponentCommand, ComponentEdit},
    history::SceneHistory,
    physics_inspector,
};
fn project() -> Project {
    Project::from_toml(include_str!("../../samples/collider_shapes/kiln.toml")).unwrap()
}

#[test]
fn authored_new_shapes_undo_redo_and_disk_reopen_keep_geometry() {
    let mut p = project();
    let mut scene = p.scenes["main"].clone();
    let mut history = SceneHistory::new();
    let shape = ColliderShape::ConvexPolygon {
        vertices: PolygonVertices::new(&[[-3.0, -2.0], [4.0, -2.0], [3.0, 2.0], [-2.0, 3.0]])
            .unwrap(),
    };
    let command = |shape| ComponentCommand {
        scene_id: "main".into(),
        entity_id: "capsule".into(),
        edit: ComponentEdit::SetPhysics {
            body: RigidBody2D::default(),
            collider: Collider2D {
                shape,
                ..Default::default()
            },
        },
    };
    command(shape)
        .execute(&mut scene, &p, &mut history)
        .unwrap();
    let after = serde_json::to_value(&scene).unwrap();
    let old = history.undo(scene.clone()).unwrap();
    assert_eq!(
        serde_json::to_value(&old).unwrap(),
        serde_json::to_value(&p.scenes["main"]).unwrap()
    );
    scene = history.redo(old).unwrap();
    assert_eq!(serde_json::to_value(&scene).unwrap(), after);
    let before = serde_json::to_value(&scene).unwrap();
    assert!(command(ColliderShape::Capsule {
        half_height: 1.0,
        radius: 0.0
    })
    .execute(&mut scene, &p, &mut history)
    .is_err());
    assert_eq!(serde_json::to_value(&scene).unwrap(), before);
    p.scenes.insert("main".into(), scene);
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("kiln.toml");
    kiln_editor::project_files::save(&p, &path).unwrap();
    let reopened = kiln_editor::project_files::load(&path).unwrap().project;
    assert_eq!(
        serde_json::to_value(&reopened).unwrap(),
        serde_json::to_value(&p).unwrap()
    );
    let mut world = kiln_runtime::GameWorld::new();
    kiln_runtime::spawn_scene(&mut world, &reopened, "main", &mut |_, c, _| {
        kiln_runtime::Sprite::new(c[0], c[1], c[2], c[3])
    });
    let entity = kiln_runtime::tweens::handle(&world, "capsule").unwrap();
    assert_eq!(
        world.world_ref().get::<&Collider2D>(entity).unwrap().shape,
        shape
    );
}
#[test]
fn capsule_and_polygon_outlines_use_the_runtime_scale_and_rotation_contract() {
    let pose = kiln_core::Transform::new(10.0, 20.0)
        .with_scale(kiln_core::Vec2::new(-2.0, 3.0))
        .with_rotation(std::f32::consts::FRAC_PI_2);
    let cap = physics_inspector::collider_outline(
        pose,
        ColliderShape::Capsule {
            half_height: 1.0,
            radius: 0.5,
        },
    );
    assert_eq!(cap.first(), cap.last());
    let bounds = cap.iter().fold(
        [
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ],
        |b, p| {
            [
                b[0].min(p[0]),
                b[1].min(p[1]),
                b[2].max(p[0]),
                b[3].max(p[1]),
            ]
        },
    );
    for (value, expected) in bounds.into_iter().zip([5.5, 18.5, 14.5, 21.5]) {
        assert!((value - expected).abs() < 0.001);
    }
    let polygon = ColliderShape::ConvexPolygon {
        vertices: PolygonVertices::new(&[[-1.0, -1.0], [2.0, -1.0], [0.0, 1.0]]).unwrap(),
    };
    let outline = physics_inspector::collider_outline(pose, polygon);
    let expected = [[13.0, 22.0], [13.0, 16.0], [7.0, 20.0], [13.0, 22.0]];
    for (a, b) in outline.iter().zip(expected) {
        assert!((a[0] - b[0]).abs() < 0.001 && (a[1] - b[1]).abs() < 0.001);
    }
    let bad = pose.with_scale(kiln_core::Vec2::splat(f32::MAX));
    assert!(physics_inspector::collider_outline(bad, polygon).is_empty());
}

fn frame(
    ctx: &egui::Context,
    body: &mut RigidBody2D,
    collider: &mut Collider2D,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200.0, 1000.0),
            )),
            events,
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                physics_inspector::body_ui(ui, body, collider);
            });
        },
    )
}
fn click(ctx: &egui::Context, body: &mut RigidBody2D, collider: &mut Collider2D, label: &str) {
    let frame = frame(ctx, body, collider, vec![]);
    let pos = frame
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == label => Some(t.pos + t.galley.size() * 0.5),
            _ => None,
        })
        .expect("visible collider control");
    for pressed in [true, false] {
        let _ = self::frame(
            ctx,
            body,
            collider,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
}
#[test]
fn inspector_selects_new_shapes_and_edits_vertices_without_resetting_selected_dimensions() {
    let ctx = egui::Context::default();
    let mut body = RigidBody2D::default();
    let mut collider = Collider2D::default();
    click(&ctx, &mut body, &mut collider, "Capsule");
    assert!(matches!(collider.shape, ColliderShape::Capsule { .. }));
    collider.shape = ColliderShape::Capsule {
        half_height: 5.0,
        radius: 3.0,
    };
    click(&ctx, &mut body, &mut collider, "Capsule");
    assert_eq!(
        collider.shape,
        ColliderShape::Capsule {
            half_height: 5.0,
            radius: 3.0
        }
    );
    click(&ctx, &mut body, &mut collider, "Convex Polygon");
    let count = |c: &Collider2D| match c.shape {
        ColliderShape::ConvexPolygon { vertices } => vertices.as_slice().len(),
        _ => 0,
    };
    assert_eq!(count(&collider), 3);
    click(&ctx, &mut body, &mut collider, "Add vertex");
    assert_eq!(count(&collider), 4);
    click(&ctx, &mut body, &mut collider, "Remove vertex");
    assert_eq!(count(&collider), 3);
    kiln_core::physics_data::validate_body(&body, &collider).unwrap();
}
