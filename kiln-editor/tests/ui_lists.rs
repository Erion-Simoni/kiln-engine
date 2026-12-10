use kiln_core::{ui::*, Project};
use kiln_editor::{
    project_files,
    ui_layout_editor::{add_screen, add_widget, UiLayoutEditorState},
};
#[test]
fn list_authoring_history_save_reopen_and_invalid_publication_are_atomic() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("kiln.toml");
    let mut p = Project::default();
    let mut editor = UiLayoutEditorState::new();
    editor
        .edit(&mut p, |doc| {
            let screen = add_screen(doc, "Inventory")?;
            let widget = add_widget(doc.screens.get_mut(&screen).unwrap(), UiKind::List);
            doc.screens.get_mut(&screen).unwrap().default_focus = widget;
            Ok(())
        })
        .unwrap();
    let before = p.ui.clone();
    let screen = before.screens.keys().next().unwrap().clone();
    assert_eq!(
        before.screens[&screen].widgets[0]
            .list
            .choices
            .options
            .len(),
        12
    );
    editor
        .edit(&mut p, |doc| {
            let data = &mut doc.screens.get_mut(&screen).unwrap().widgets[0].list;
            data.visible_rows = 3;
            data.first_visible = 9;
            data.choices.selected = "item_11".into();
            Ok(())
        })
        .unwrap();
    let changed = p.ui.clone();
    assert!(editor.undo(&mut p));
    assert_eq!(p.ui, before);
    assert!(editor.redo(&mut p));
    assert_eq!(p.ui, changed);
    project_files::save(&p, &path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let reopened = project_files::load(&path).unwrap().project;
    assert_eq!(reopened.ui, changed);
    p.ui.screens.get_mut(&screen).unwrap().widgets[0]
        .list
        .first_visible = 999;
    assert!(project_files::save(&p, &path).is_err());
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
