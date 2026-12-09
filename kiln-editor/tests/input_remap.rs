use kiln_core::{input::*, Project};
use kiln_editor::{input_rebind_panel::InputRebindPanel, project_files};
fn project() -> Project {
    Project::from_toml(include_str!("../../samples/input_remapping_2d/kiln.toml")).unwrap()
}
#[test]
fn chord_history_roundtrips_and_invalid_save_never_publishes() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("kiln.toml");
    let mut p = project();
    let original = p.action_map.clone();
    let mut editor = InputRebindPanel::new();
    editor
        .edit(&mut p, |m| {
            m.actions.get_mut("fire").unwrap().bindings[0] =
                Binding::new(BindingType::Key("j".into())).with_ctrl()
        })
        .unwrap();
    let changed = p.action_map.clone();
    assert!(editor.undo(&mut p));
    assert_eq!(p.action_map, original);
    assert!(editor.redo(&mut p));
    assert_eq!(p.action_map, changed);
    project_files::save(&p, &path).unwrap();
    assert_eq!(
        project_files::load(&path).unwrap().project.action_map,
        changed
    );
    let bytes = std::fs::read(&path).unwrap();
    assert!(editor
        .edit(&mut p, |m| m.actions.get_mut("fire").unwrap().bindings[0] =
            Binding::new(BindingType::GamepadAxis {
                axis: 0,
                threshold: f32::INFINITY
            }))
        .is_err());
    assert_eq!(p.action_map, changed);
    p.action_map.actions.get_mut("fire").unwrap().bindings[0] =
        Binding::new(BindingType::GamepadButton(99));
    assert!(project_files::save(&p, &path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let copy = root.path().join("copy/kiln.toml");
    assert!(project_files::save_as(&p, &path, &copy).is_err());
    assert!(!copy.parent().unwrap().exists());
}
