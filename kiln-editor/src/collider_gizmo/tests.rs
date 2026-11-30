use super::*;
use crate::{component_command::ComponentCommand, history::SceneHistory};
use kiln_core::{Entity, Project};

fn circle() -> ColliderShape {
    ColliderShape::Circle { radius: 20.0 }
}
fn polygon() -> ColliderShape {
    ColliderShape::ConvexPolygon {
        vertices: PolygonVertices::new(&[
            [-20.0, -20.0],
            [20.0, -20.0],
            [20.0, 20.0],
            [-20.0, 20.0],
        ])
        .unwrap(),
    }
}
fn fixture(shape: ColliderShape) -> (Project, Scene, Binding) {
    let mut p = Project::default();
    let scene = Scene {
        id: "main".into(),
        name: "Main".into(),
        script: None,
        nested_scenes: vec![],
        entities: vec![Entity {
            id: "actor".into(),
            name: "Actor".into(),
            components: vec![
                Component::Transform {
                    x: 100.0,
                    y: 100.0,
                    rotation: 0.0,
                    scale: 1.0,
                },
                Component::Physics {
                    body: RigidBody2D::default(),
                    collider: Collider2D {
                        shape,
                        friction: 0.75,
                        layer: 4,
                        mask: 8,
                        ..Default::default()
                    },
                },
            ],
        }],
    };
    p.scenes.insert("main".into(), scene.clone());
    let binding =
        Binding::new(p.id.clone(), &scene, "actor", Transform::new(100.0, 100.0)).unwrap();
    (p, scene, binding)
}
fn mapping() -> Mapping {
    Mapping {
        canvas: Rect::from_min_size(Pos2::ZERO, egui::vec2(600.0, 600.0)),
        origin: [0.0, 0.0],
        units: [1.0, 1.0],
    }
}
fn frame(
    ctx: &egui::Context,
    state: &mut State,
    binding: Option<&Binding>,
    map: Mapping,
    events: Vec<egui::Event>,
    focused: bool,
    grid: Option<f32>,
) -> Option<ComponentCommand> {
    state.begin_frame();
    let mut command = None;
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(900.0, 800.0))),
            events,
            focused,
            ..Default::default()
        },
        |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                command = state.show(ui, binding.cloned(), map, grid);
            });
        },
    );
    state.finish_frame();
    command
}
fn pointer(pos: Pos2, pressed: Option<bool>) -> Vec<egui::Event> {
    let mut events = vec![egui::Event::PointerMoved(pos)];
    if let Some(pressed) = pressed {
        events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
    }
    events
}
fn begin(
    ctx: &egui::Context,
    state: &mut State,
    binding: &Binding,
    map: Mapping,
    press: Pos2,
    moved: Pos2,
) {
    assert!(frame(ctx, state, Some(binding), map, vec![], true, None).is_none());
    assert!(frame(
        ctx,
        state,
        Some(binding),
        map,
        pointer(press, Some(true)),
        true,
        None
    )
    .is_none());
    assert!(frame(
        ctx,
        state,
        Some(binding),
        map,
        pointer(moved, None),
        true,
        None
    )
    .is_none());
    assert!(state.is_dragging());
}
fn close(a: Vec2, b: Vec2) {
    assert!(a.distance(b) < 0.001, "{a:?} != {b:?}");
}

#[test]
fn handle_geometry_and_drag_math_match_scaled_rotated_shapes() {
    let pose = Transform::new(10.0, 20.0)
        .with_scale(Vec2::new(-2.0, 3.0))
        .with_rotation(std::f32::consts::FRAC_PI_2);
    let cap = ColliderShape::Capsule {
        half_height: 1.0,
        radius: 0.5,
    };
    let h = handles(cap, pose).unwrap();
    close(h[0].1, Vec2::new(10.0, 21.5));
    close(h[2].1, Vec2::new(5.5, 20.0));
    assert_eq!(
        edit(cap, pose, Handle::Height, Vec2::new(4.0, 20.0), None).unwrap(),
        ColliderShape::Capsule {
            half_height: 1.5,
            radius: 0.5
        }
    );
    assert_eq!(
        edit(cap, pose, Handle::Radius, Vec2::new(10.0, 23.0), None).unwrap(),
        ColliderShape::Capsule {
            half_height: 1.0,
            radius: 1.0
        }
    );
    let rect = ColliderShape::Rectangle {
        half_width: 2.0,
        half_height: 1.0,
    };
    close(handles(rect, pose).unwrap()[0].1, Vec2::new(7.0, 24.0));
    let ColliderShape::Rectangle {
        half_width,
        half_height,
    } = edit(rect, pose, Handle::Corner, Vec2::new(4.0, 28.0), None).unwrap()
    else {
        panic!()
    };
    close(Vec2::new(half_width, half_height), Vec2::new(4.0, 2.0));
}
#[test]
fn mirrored_polygon_vertex_inverse_and_local_grid_preserve_other_points() {
    let shape = ColliderShape::ConvexPolygon {
        vertices: PolygonVertices::new(&[[-1.0, -1.0], [2.0, -1.0], [0.0, 1.0]]).unwrap(),
    };
    let pose = Transform::new(10.0, 20.0)
        .with_scale(Vec2::new(-2.0, 3.0))
        .with_rotation(std::f32::consts::FRAC_PI_2);
    let ColliderShape::ConvexPolygon { vertices } = edit(
        shape,
        pose,
        Handle::Vertex(2),
        Vec2::new(3.8, 20.1),
        Some(1.0),
    )
    .unwrap() else {
        panic!()
    };
    assert_eq!(
        vertices.as_slice(),
        &[[-1.0, -1.0], [2.0, -1.0], [-0.0, 2.0]]
    );
    assert!(edit(
        polygon(),
        Transform::default(),
        Handle::Vertex(0),
        Vec2::new(5.0, 5.0),
        None
    )
    .is_err());
    assert!(edit(shape, pose, Handle::Vertex(9), Vec2::ZERO, None).is_err());
}
#[test]
fn zero_extent_clamps_and_capsule_tip_excludes_rounded_caps() {
    let pose = Transform::default();
    assert_eq!(
        edit(circle(), pose, Handle::Radius, Vec2::ZERO, None).unwrap(),
        ColliderShape::Circle { radius: 0.001 }
    );
    let cap = ColliderShape::Capsule {
        half_height: 5.0,
        radius: 3.0,
    };
    assert_eq!(
        edit(cap, pose, Handle::Height, Vec2::new(0.0, 2.0), None).unwrap(),
        ColliderShape::Capsule {
            half_height: 0.0,
            radius: 3.0
        }
    );
    assert!(edit(
        cap,
        pose.with_scale(Vec2::ZERO),
        Handle::Radius,
        Vec2::ONE,
        None
    )
    .is_err());
}
#[test]
fn mapping_handles_camera_origin_fractional_dpi_units_and_letterbox_offset() {
    let map = Mapping {
        canvas: Rect::from_min_size(egui::pos2(37.6, 42.4), egui::vec2(640.8, 360.0)),
        origin: [-17.0, 29.0],
        units: [0.5, 0.25],
    };
    close(
        map.world(egui::pos2(
            map.canvas.left() + 40.0,
            map.canvas.bottom() - 80.0,
        )),
        Vec2::new(3.0, 49.0),
    );
    let screen = map.screen(Vec2::new(3.0, 49.0));
    close(map.world(screen), Vec2::new(3.0, 49.0));
    assert!(!Mapping {
        units: [0.0, 1.0],
        ..map
    }
    .valid());
}
#[test]
fn drag_is_preview_only_and_release_records_one_preserving_component_transaction() {
    let (mut project, mut scene, binding) = fixture(circle());
    let before = serde_json::to_value(&scene).unwrap();
    let mut history = SceneHistory::new();
    let ctx = egui::Context::default();
    let mut state = State::default();
    let map = mapping();
    begin(
        &ctx,
        &mut state,
        &binding,
        map,
        egui::pos2(124.0, 500.0),
        egui::pos2(144.0, 500.0),
    );
    assert_eq!(
        state.preview("main", "actor"),
        Some(ColliderShape::Circle { radius: 40.0 })
    );
    assert_eq!(serde_json::to_value(&scene).unwrap(), before);
    assert!(!history.can_undo());
    for x in [150.0, 154.0] {
        assert!(frame(
            &ctx,
            &mut state,
            Some(&binding),
            map,
            pointer(egui::pos2(x, 500.0), None),
            true,
            None
        )
        .is_none());
    }
    let command = frame(
        &ctx,
        &mut state,
        Some(&binding),
        map,
        pointer(egui::pos2(154.0, 500.0), Some(false)),
        true,
        None,
    )
    .unwrap();
    assert!(!state.is_dragging());
    command.execute(&mut scene, &project, &mut history).unwrap();
    let collider = scene.entities[0]
        .components
        .iter()
        .find_map(|c| match c {
            Component::Physics { collider, .. } => Some(collider),
            _ => None,
        })
        .unwrap();
    assert_eq!(collider.shape, ColliderShape::Circle { radius: 50.0 });
    assert_eq!(collider.friction, 0.75);
    assert_eq!((collider.layer, collider.mask), (4, 8));
    let after = serde_json::to_value(&scene).unwrap();
    let old = history.undo(scene.clone()).unwrap();
    assert_eq!(serde_json::to_value(&old).unwrap(), before);
    assert!(!history.can_undo());
    assert_eq!(
        serde_json::to_value(history.redo(old).unwrap()).unwrap(),
        after
    );
    project.scenes.insert("main".into(), scene);
    let loaded = Project::from_toml(&project.to_toml().unwrap()).unwrap();
    assert_eq!(
        serde_json::to_value(&loaded).unwrap(),
        serde_json::to_value(&project).unwrap()
    );
}
#[test]
fn release_outside_canvas_finishes_the_captured_drag_once() {
    let (_, _, binding) = fixture(circle());
    let ctx = egui::Context::default();
    let mut state = State::default();
    let map = mapping();
    begin(
        &ctx,
        &mut state,
        &binding,
        map,
        egui::pos2(120.0, 500.0),
        egui::pos2(140.0, 500.0),
    );
    let command = frame(
        &ctx,
        &mut state,
        Some(&binding),
        map,
        pointer(egui::pos2(700.0, 500.0), Some(false)),
        true,
        None,
    )
    .unwrap();
    assert!(matches!(
        command.edit,
        crate::component_command::ComponentEdit::SetPhysics {
            collider: Collider2D {
                shape: ColliderShape::Circle { radius: 600.0 },
                ..
            },
            ..
        }
    ));
    assert!(!state.is_dragging());
    assert!(frame(&ctx, &mut state, Some(&binding), map, vec![], true, None).is_none());
}

#[test]
fn escape_and_hidden_canvas_discard_draft_without_a_command() {
    let (_, _, binding) = fixture(circle());
    for hide in [false, true] {
        let ctx = egui::Context::default();
        let mut state = State::default();
        let map = mapping();
        begin(
            &ctx,
            &mut state,
            &binding,
            map,
            egui::pos2(120.0, 500.0),
            egui::pos2(145.0, 500.0),
        );
        if hide {
            state.begin_frame();
            state.finish_frame();
        } else {
            assert!(frame(
                &ctx,
                &mut state,
                Some(&binding),
                map,
                vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default()
                }],
                true,
                None
            )
            .is_none());
        }
        assert!(!state.is_dragging());
        assert!(state.preview("main", "actor").is_none());
        assert!(frame(
            &ctx,
            &mut state,
            Some(&binding),
            map,
            pointer(egui::pos2(145.0, 500.0), Some(false)),
            true,
            None
        )
        .is_none());
    }
}
#[test]
fn focus_scope_pose_and_mapping_changes_cancel_inflight_drag() {
    let (_, _, binding) = fixture(circle());
    for change in ["focus", "scope", "pose", "canvas", "selection"] {
        let ctx = egui::Context::default();
        let mut state = State::default();
        let map = mapping();
        begin(
            &ctx,
            &mut state,
            &binding,
            map,
            egui::pos2(120.0, 500.0),
            egui::pos2(140.0, 500.0),
        );
        let mut other = binding.clone();
        let mut newmap = map;
        match change {
            "scope" => other.scope.push('x'),
            "pose" => other.pose.rotation = 0.5,
            "canvas" => newmap.origin[0] += 1.0,
            _ => {}
        }
        let target = if change == "selection" {
            None
        } else {
            Some(&other)
        };
        assert!(frame(
            &ctx,
            &mut state,
            target,
            newmap,
            vec![],
            change != "focus",
            None
        )
        .is_none());
        assert!(!state.is_dragging(), "{change}");
        assert!(frame(
            &ctx,
            &mut state,
            target,
            newmap,
            pointer(egui::pos2(140.0, 500.0), Some(false)),
            true,
            None
        )
        .is_none());
    }
}
#[test]
fn invalid_polygon_release_discards_last_valid_draft() {
    let (_, _, binding) = fixture(polygon());
    let ctx = egui::Context::default();
    let mut state = State::default();
    let map = mapping();
    // Original vertex 0 is world (80,80), screen (80,520).
    begin(
        &ctx,
        &mut state,
        &binding,
        map,
        egui::pos2(80.0, 520.0),
        egui::pos2(70.0, 530.0),
    );
    assert_ne!(state.preview("main", "actor"), Some(binding.collider.shape));
    assert!(frame(
        &ctx,
        &mut state,
        Some(&binding),
        map,
        pointer(egui::pos2(105.0, 495.0), Some(false)),
        true,
        None
    )
    .is_none());
    assert!(!state.is_dragging());
    assert!(!state.error.is_empty());
}
#[test]
fn click_without_movement_does_not_snap_or_create_history() {
    let (_, _, binding) = fixture(circle());
    let ctx = egui::Context::default();
    let mut state = State::default();
    let map = mapping();
    let pos = egui::pos2(124.0, 500.0);
    let _ = frame(
        &ctx,
        &mut state,
        Some(&binding),
        map,
        vec![],
        true,
        Some(8.0),
    );
    for pressed in [true, false] {
        assert!(frame(
            &ctx,
            &mut state,
            Some(&binding),
            map,
            pointer(pos, Some(pressed)),
            true,
            Some(8.0)
        )
        .is_none());
    }
    assert!(!state.is_dragging());
}
#[test]
fn press_outside_letterboxed_canvas_cannot_capture_a_handle() {
    let (_, _, binding) = fixture(circle());
    let ctx = egui::Context::default();
    let mut state = State::default();
    let map = Mapping {
        canvas: Rect::from_min_size(egui::pos2(100.0, 50.0), egui::vec2(400.0, 400.0)),
        ..mapping()
    };
    let _ = frame(&ctx, &mut state, Some(&binding), map, vec![], true, None);
    let _ = frame(
        &ctx,
        &mut state,
        Some(&binding),
        map,
        pointer(egui::pos2(10.0, 50.0), Some(true)),
        true,
        None,
    );
    assert!(frame(
        &ctx,
        &mut state,
        Some(&binding),
        map,
        pointer(egui::pos2(220.0, 350.0), Some(false)),
        true,
        None
    )
    .is_none());
    assert!(!state.is_dragging());
}
#[test]
fn hidden_locked_nested_and_ambiguous_bindings_are_ineligible() {
    let (_, mut scene, binding) = fixture(circle());
    for (locked, hidden) in [(true, false), (false, true)] {
        scene.entities[0]
            .components
            .push(Component::EditorFlags { locked, hidden });
        assert!(Binding::new("scope".into(), &scene, "actor", binding.pose).is_err());
        scene.entities[0].components.pop();
    }
    assert!(Binding::new("scope".into(), &scene, "nested", binding.pose).is_err());
    scene.entities[0].components.push(Component::Physics {
        body: binding.body,
        collider: binding.collider,
    });
    assert!(Binding::new("scope".into(), &scene, "actor", binding.pose).is_err());
}
