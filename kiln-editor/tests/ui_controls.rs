use kiln_core::{ui::*, Project};
use kiln_editor::{
    project_files,
    ui_layout_editor::{add_screen, add_widget, UiLayoutEditorState},
};
fn project() -> Project {
    Project::from_toml(include_str!("../../samples/settings_controls_2d/kiln.toml")).unwrap()
}
#[test]
fn slider_range_edit_is_one_undo_exact_redo_and_roundtrips() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("kiln.toml");
    let mut project = project();
    let baseline = project.ui.clone();
    let mut editor = UiLayoutEditorState::new();
    editor
        .edit(&mut project, |doc| {
            let w = doc
                .screens
                .get_mut("settings")
                .unwrap()
                .widgets
                .iter_mut()
                .find(|w| w.id == "speed")
                .unwrap();
            w.slider.minimum = -10.0;
            w.slider.maximum = 150.0;
            w.slider.step = 5.0;
            w.slider.value = 90.0;
            Ok(())
        })
        .unwrap();
    let changed = project.ui.clone();
    assert!(editor.undo(&mut project));
    assert_eq!(project.ui, baseline);
    assert!(editor.redo(&mut project));
    assert_eq!(project.ui, changed);
    let before = project.ui.clone();
    assert!(editor
        .edit(&mut project, |doc| {
            doc.screens
                .get_mut("settings")
                .unwrap()
                .widgets
                .iter_mut()
                .find(|w| w.id == "speed")
                .unwrap()
                .slider
                .step = 0.0;
            Ok(())
        })
        .is_err());
    assert_eq!(project.ui, before);
    project_files::save(&project, &path).unwrap();
    assert_eq!(project_files::load(&path).unwrap().project.ui, changed);
}
#[test]
fn invalid_ui_save_and_save_as_leave_old_data_and_destination_untouched() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("kiln.toml");
    let mut project = project();
    project_files::save(&project, &path).unwrap();
    let before = std::fs::read(&path).unwrap();
    project
        .ui
        .screens
        .get_mut("settings")
        .unwrap()
        .widgets
        .iter_mut()
        .find(|w| w.id == "speed")
        .unwrap()
        .slider
        .maximum = -1.0;
    assert!(project_files::save(&project, &path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let destination = root.path().join("copy/kiln.toml");
    assert!(project_files::save_as(&project, &path, &destination).is_err());
    assert!(!destination.parent().unwrap().exists());
}
#[test]
fn normal_widget_creation_makes_both_controls_focusable_and_serializable() {
    let mut p = Project::default();
    let screen = add_screen(&mut p.ui, "Settings").unwrap();
    p.ui.initial_screen = screen.clone();
    let s = p.ui.screens.get_mut(&screen).unwrap();
    let slider = add_widget(s, UiKind::Slider);
    let toggle = add_widget(s, UiKind::Toggle);
    s.default_focus = slider.clone();
    s.widgets[0].navigation.insert("down".into(), toggle);
    s.widgets[1].checked = true;
    p.ui.validate().unwrap();
    let parsed = Project::from_toml(&p.to_toml().unwrap()).unwrap();
    assert_eq!(parsed.ui, p.ui);
}
