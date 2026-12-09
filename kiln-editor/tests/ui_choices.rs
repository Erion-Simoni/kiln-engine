use kiln_core::{ui::*, Project};
use kiln_editor::{
    project_files,
    ui_layout_editor::{add_widget, UiLayoutEditorState},
};
fn project() -> Project {
    Project::from_toml(include_str!(
        "../../samples/inventory_dialogue_2d/kiln.toml"
    ))
    .unwrap()
}
#[test]
fn choice_and_progress_edits_are_single_transactions_and_roundtrip_without_leaking_invalid_data() {
    let mut p = project();
    let original = p.ui.clone();
    let mut ui = UiLayoutEditorState::new();
    ui.edit(&mut p, |d| {
        let screen = d.screens.get_mut("inventory").unwrap();
        let w = screen.widgets.iter_mut().find(|w| w.id == "item").unwrap();
        w.dropdown.options[0].text = "Large potion".into();
        w.dropdown.selected = "map".into();
        let w = screen
            .widgets
            .iter_mut()
            .find(|w| w.id == "health")
            .unwrap();
        w.progress.maximum = 150.0;
        w.progress.value = 75.125;
        Ok(())
    })
    .unwrap();
    let changed = p.ui.clone();
    assert!(ui.undo(&mut p));
    assert_eq!(p.ui, original);
    assert!(ui.redo(&mut p));
    assert_eq!(p.ui, changed);
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("kiln.toml");
    project_files::save(&p, &path).unwrap();
    assert_eq!(project_files::load(&path).unwrap().project.ui, changed);
    let bytes = std::fs::read(&path).unwrap();
    assert!(ui
        .edit(&mut p, |d| {
            let w = d
                .screens
                .get_mut("inventory")
                .unwrap()
                .widgets
                .iter_mut()
                .find(|w| w.id == "item")
                .unwrap();
            w.dropdown.options[1].id = w.dropdown.options[0].id.clone();
            Ok(())
        })
        .is_err());
    assert_eq!(p.ui, changed);
    p.ui.screens
        .get_mut("inventory")
        .unwrap()
        .widgets
        .iter_mut()
        .find(|w| w.id == "health")
        .unwrap()
        .progress
        .minimum = 200.0;
    assert!(project_files::save(&p, &path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let copy = root.path().join("copy/kiln.toml");
    assert!(project_files::save_as(&p, &path, &copy).is_err());
    assert!(!copy.parent().unwrap().exists());
}
#[test]
fn ordinary_add_buttons_create_valid_controls_and_progress_does_not_enter_focus_navigation() {
    let mut p = project();
    let screen = p.ui.screens.get_mut("inventory").unwrap();
    let choice = add_widget(screen, UiKind::Dropdown);
    let progress = add_widget(screen, UiKind::Progress);
    assert_eq!(
        screen
            .widgets
            .iter()
            .find(|w| w.id == choice)
            .unwrap()
            .dropdown
            .options
            .len(),
        2
    );
    assert!(!screen
        .widgets
        .iter()
        .find(|w| w.id == progress)
        .unwrap()
        .kind
        .interactive());
    p.ui.validate().unwrap();
    let restored = Project::from_toml(&p.to_toml().unwrap()).unwrap();
    assert_eq!(restored.ui, p.ui);
}
