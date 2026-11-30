use super::*;
use crate::{
    entity_command::{EntityCommand, EntityEdit},
    history::SceneHistory,
};
use kiln_core::skin::SkinMesh;

fn fixture() -> (Project, Scene) {
    let project = Project::from_toml(include_str!(
        "../../../samples/advanced_animation/kiln.toml"
    ))
    .unwrap();
    let scene = project.scenes["main"].clone();
    (project, scene)
}

fn skin(scene: &Scene, id: &str) -> SkinMesh {
    scene
        .entities
        .iter()
        .find(|e| e.id == id)
        .unwrap()
        .components
        .iter()
        .find_map(|c| match c {
            Component::SkinnedMesh { mesh } => Some(mesh.clone()),
            _ => None,
        })
        .unwrap()
}

fn paste_command(scene: &Scene, document: String) -> EntityCommand {
    EntityCommand {
        scene_id: scene.id.clone(),
        edit: EntityEdit::Paste { document },
    }
}

#[test]
fn copied_rig_binds_to_copied_bones_and_survives_reopen_and_history() {
    let (mut project, mut scene) = fixture();
    let before = scene.clone();
    let original = skin(&scene, "skin");
    let document = copy(&project, &scene, &["upper".into(), "skin".into()]).unwrap();
    let mut history = SceneHistory::new();
    paste_command(&scene, document)
        .execute(&mut scene, &project, &mut history)
        .unwrap();
    let copied = &scene.entities[before.entities.len()..];
    let mesh_id = &copied.iter().find(|e| e.name == "skin Copy").unwrap().id;
    let mesh = skin(&scene, mesh_id);
    for bone in &mesh.bones {
        assert!(copied.iter().any(|e| e.id == bone.entity));
    }
    // Stored world binds stay unchanged: translated copied bones move the result
    // once, rather than baking a second clipboard offset into the mesh.
    assert_eq!(mesh.bind, original.bind);
    for (a, b) in mesh.bones.iter().zip(&original.bones) {
        assert_eq!(a.pose, b.pose);
    }
    let mut poses = kiln_core::hierarchy_transform::world_transforms(&scene).unwrap();
    let expected: Vec<_> = original
        .deform(&poses)
        .unwrap()
        .into_iter()
        .map(|p| [p[0] + 16.0, p[1] + 16.0])
        .collect();
    assert_eq!(mesh.deform(&poses).unwrap(), expected);
    poses.get_mut("lower").unwrap().position.x += 100.0;
    assert_eq!(mesh.deform(&poses).unwrap(), expected);
    poses.get_mut(&mesh.bones[1].entity).unwrap().position.x += 32.0;
    let deformed = mesh.deform(&poses).unwrap();
    assert_eq!(deformed[0], expected[0]);
    assert_eq!(deformed[2][0], expected[2][0] + 16.0);
    assert_eq!(deformed[4][0], expected[4][0] + 32.0);
    project.scenes.insert("main".into(), scene.clone());
    let reopened = Project::from_toml(&project.to_toml().unwrap()).unwrap();
    assert_eq!(skin(&reopened.scenes["main"], mesh_id), mesh);
    let undone = history.undo(scene.clone()).unwrap();
    assert_eq!(
        serde_json::to_value(&undone).unwrap(),
        serde_json::to_value(&before).unwrap()
    );
    assert!(!history.can_undo());
    assert_eq!(skin(&history.redo(undone).unwrap(), mesh_id), mesh);
}

#[test]
fn complete_rig_pastes_into_an_empty_scene_without_original_bones() {
    let (mut project, scene) = fixture();
    let document = copy(&project, &scene, &["upper".into(), "skin".into()]).unwrap();
    let mut other = Scene {
        id: "other".into(),
        name: "Other".into(),
        entities: vec![],
        nested_scenes: vec![],
        script: None,
    };
    project.scenes.insert(other.id.clone(), other.clone());
    paste_command(&other, document)
        .execute(&mut other, &project, &mut SceneHistory::new())
        .unwrap();
    assert_eq!(other.entities.len(), 3);
    let mesh_id = &other
        .entities
        .iter()
        .find(|e| e.name == "skin Copy")
        .unwrap()
        .id;
    let mesh = skin(&other, mesh_id);
    mesh.validate_scene(&other).unwrap();
    let poses = kiln_core::hierarchy_transform::world_transforms(&other).unwrap();
    assert_eq!(mesh.deform(&poses).unwrap()[0], [96.0, 120.0]);
}

#[test]
fn mesh_only_paste_keeps_existing_bones_and_missing_bones_reject_atomically() {
    let (mut project, mut scene) = fixture();
    let document = copy(&project, &scene, &["skin".into()]).unwrap();
    let mut history = SceneHistory::new();
    let id = paste_command(&scene, document.clone())
        .execute(&mut scene, &project, &mut history)
        .unwrap()
        .unwrap();
    assert_eq!(skin(&scene, &id), skin(&scene, "skin"));
    let mut other = Scene {
        id: "other".into(),
        name: "Other".into(),
        entities: vec![],
        nested_scenes: vec![],
        script: None,
    };
    project.scenes.insert(other.id.clone(), other.clone());
    let mut history = SceneHistory::new();
    let before = serde_json::to_value(&other).unwrap();
    assert!(paste_command(&other, document)
        .execute(&mut other, &project, &mut history)
        .is_err());
    assert_eq!(serde_json::to_value(&other).unwrap(), before);
    assert!(!history.can_undo());
}
