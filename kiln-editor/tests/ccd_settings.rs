use kiln_core::{Component, Project};
use kiln_editor::{
    component_command::{ComponentCommand, ComponentEdit},
    project_files, SceneHistory,
};

#[test]
fn ccd_opt_out_is_one_undo_and_survives_project_reopen() {
    let mut p = Project::from_toml(include_str!("../../samples/ccd_2d/kiln.toml")).unwrap();
    let mut scene = p.scenes["main"].clone();
    let baseline = serde_json::to_value(&scene).unwrap();
    let (mut body, collider) = scene.entities[0]
        .components
        .iter()
        .find_map(|c| {
            if let Component::Physics { body, collider } = c {
                Some((*body, *collider))
            } else {
                None
            }
        })
        .unwrap();
    assert!(body.ccd_enabled);
    body.ccd_enabled = false;
    let mut history = SceneHistory::new();
    let command = ComponentCommand {
        scene_id: "main".into(),
        entity_id: "circle".into(),
        edit: ComponentEdit::SetPhysics { body, collider },
    };
    assert!(command.execute(&mut scene, &p, &mut history).unwrap());
    let changed = serde_json::to_value(&scene).unwrap();
    assert!(!command.execute(&mut scene, &p, &mut history).unwrap());
    scene = history.undo(scene).unwrap();
    assert_eq!(serde_json::to_value(&scene).unwrap(), baseline);
    assert!(history.undo(scene.clone()).is_none());
    scene = history.redo(scene).unwrap();
    assert_eq!(serde_json::to_value(&scene).unwrap(), changed);
    p.scenes.insert("main".into(), scene);
    let root = tempfile::tempdir().unwrap();
    project_files::save(&p, &root.path().join("kiln.toml")).unwrap();
    let reloaded = project_files::load(root.path()).unwrap().project;
    assert_eq!(
        serde_json::to_value(&reloaded.scenes["main"]).unwrap(),
        changed
    );
}
