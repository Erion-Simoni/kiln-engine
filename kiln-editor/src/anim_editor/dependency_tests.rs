use super::*;
use kiln_core::{
    animation_graph::{AnimationGraph, BlendPoint, BlendTree},
    Component, Entity, Prefab, PrefabOverride, Project, Scene,
};

fn fixture(kind: &str) -> (Project, String) {
    let mut p = Project::default();
    let target = if kind == "generated" {
        kiln_core::atlas::clip_name("game", "hero")
    } else {
        "target".into()
    };
    for name in [&target, &"spare".to_owned()] {
        let mut clip = Clip::new(name.clone(), "white.png".into());
        clip.add_frame(Frame {
            rect: [0, 0, 1, 1],
            pivot: [0.5; 2],
            duration: 1.0,
            events: vec![],
        });
        p.animation_clips.insert(name.clone(), clip);
    }
    let mut components = vec![];
    match kind {
        "sprite" => components.push(Component::Sprite {
            color: [1.0; 4],
            width: 1.0,
            height: 1.0,
            texture: None,
            layer: 0.0,
            material: None,
            animation_clip: Some(target.clone()),
        }),
        "graph" | "prefab_graph" => components.push(Component::AnimationGraph {
            graph: AnimationGraph::idle(target.clone()),
        }),
        "tree" => {
            let mut graph = AnimationGraph::idle("spare".into());
            graph.parameters.insert("blend".into(), 0.0);
            graph.blend_trees.insert(
                "idle".into(),
                BlendTree {
                    parameter: "blend".into(),
                    points: vec![
                        BlendPoint {
                            threshold: 0.0,
                            clip: "spare".into(),
                        },
                        BlendPoint {
                            threshold: 1.0,
                            clip: target.clone(),
                        },
                    ],
                },
            );
            components.push(Component::AnimationGraph { graph });
        }
        "override" => {
            let mut overrides = PrefabOverride::new("actor".into());
            overrides.overrides.insert(
                "sprite_resources".into(),
                kiln_core::ComponentOverride::SpriteResources {
                    material: None,
                    animation_clip: Some(Some(target.clone())),
                },
            );
            components.push(Component::PrefabInstance {
                prefab_id: "base".into(),
                overrides,
            });
        }
        "next" => p.animation_clips.get_mut("spare").unwrap().next = Some(target.clone()),
        "generated" => {
            p.atlases.insert(
                "game".into(),
                kiln_core::atlas::AtlasRecipe {
                    built_regions: [("hero".into(), [0, 0, 1, 1])].into(),
                    ..Default::default()
                },
            );
        }
        _ => {}
    }
    let entity = Entity {
        id: "actor".into(),
        name: "Actor".into(),
        components,
    };
    if kind == "prefab_graph" || kind == "override" {
        p.prefabs.insert(
            "actor".into(),
            Prefab {
                id: "actor".into(),
                name: "Actor".into(),
                root_entity: entity,
            },
        );
    } else {
        p.scenes.insert(
            "main".into(),
            Scene {
                id: "main".into(),
                name: "Main".into(),
                entities: vec![entity],
                script: None,
                nested_scenes: vec![],
            },
        );
    }
    (p, target)
}

fn draw(
    ctx: &egui::Context,
    state: &mut AnimationEditorState,
    project: &mut Project,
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
                AnimationEditorState::render_project(ui, state, project, 0.0, None)
            });
        },
    )
}
fn click(
    ctx: &egui::Context,
    state: &mut AnimationEditorState,
    project: &mut Project,
    label: &str,
) {
    let frame = draw(ctx, state, project, vec![]);
    let pos = frame
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(s) if s.galley.text() == label => Some(s.pos + s.galley.size() * 0.5),
            _ => None,
        })
        .expect("visible clip editor control");
    for pressed in [true, false] {
        let _ = draw(
            ctx,
            state,
            project,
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
fn project_delete_control_protects_all_authored_users_and_generated_clips() {
    for kind in [
        "sprite",
        "graph",
        "tree",
        "prefab_graph",
        "override",
        "next",
        "generated",
        "unused",
    ] {
        let (mut p, target) = fixture(kind);
        let mut state = AnimationEditorState::new();
        state.selected_clip = Some(target.clone());
        let before = serde_json::to_value(&p).unwrap();
        click(&egui::Context::default(), &mut state, &mut p, "Delete Clip");
        if kind == "unused" {
            assert!(!p.animation_clips.contains_key(&target));
            assert_eq!(state.undo.len(), 1);
        } else {
            assert_eq!(serde_json::to_value(&p).unwrap(), before, "{kind}");
            assert!(state.undo.is_empty(), "{kind}");
        }
    }
}

#[test]
fn project_undo_cannot_strand_new_graph_users_or_remove_generated_clips() {
    for kind in ["graph", "generated"] {
        let (mut p, target) = fixture(kind);
        let mut state = AnimationEditorState::new();
        state.selected_clip = Some(target.clone());
        let mut previous = p.animation_clips.clone();
        previous.remove(&target);
        state.record_edit(previous);
        let before = serde_json::to_value(&p).unwrap();
        let ctx = egui::Context::default();
        click(&ctx, &mut state, &mut p, "Undo Clip Edit");
        assert_eq!(serde_json::to_value(&p).unwrap(), before);
        assert_eq!(state.undo.len(), 1);
        p.scenes.clear();
        p.atlases.clear();
        click(&ctx, &mut state, &mut p, "Undo Clip Edit");
        assert!(!p.animation_clips.contains_key(&target));
    }
}

#[test]
fn project_redo_cannot_remove_a_clip_with_new_users() {
    let (mut p, target) = fixture("graph");
    let mut state = AnimationEditorState::new();
    state.selected_clip = Some(target.clone());
    state.record_edit(p.animation_clips.clone());
    p.animation_clips.remove(&target);
    state.undo_clips(&mut p.animation_clips);
    let ctx = egui::Context::default();
    let before = serde_json::to_value(&p).unwrap();
    click(&ctx, &mut state, &mut p, "Redo Clip Edit");
    assert_eq!(serde_json::to_value(&p).unwrap(), before);
    assert_eq!(state.redo.len(), 1);
    p.scenes.clear();
    click(&ctx, &mut state, &mut p, "Redo Clip Edit");
    assert!(!p.animation_clips.contains_key(&target));
}

#[test]
fn undo_can_remove_unused_clips_together_with_their_internal_next_link() {
    let (mut p, _) = fixture("next");
    let mut state = AnimationEditorState::new();
    state.record_edit(HashMap::new());
    click(
        &egui::Context::default(),
        &mut state,
        &mut p,
        "Undo Clip Edit",
    );
    assert!(p.animation_clips.is_empty());
}
