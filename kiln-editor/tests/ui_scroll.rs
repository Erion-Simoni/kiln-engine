use kiln_core::{ui::*, Project};
use kiln_editor::{
    project_files,
    ui_layout_editor::{add_screen, add_widget, UiLayoutEditorState},
};
#[test]
fn scroll_children_history_parent_validation_and_save_reopen_preserve_exact_data() {
    let root = tempfile::tempdir().unwrap();
    let manifest = root.path().join("kiln.toml");
    let mut p = Project::default();
    let mut editor = UiLayoutEditorState::new();
    editor
        .edit(&mut p, |doc| {
            let screen = add_screen(doc, "Cards")?;
            let screen = doc.screens.get_mut(&screen).unwrap();
            let scroll = add_widget(screen, UiKind::Scroll);
            let child = add_widget(screen, UiKind::Button);
            let w = screen.widgets.iter_mut().find(|w| w.id == child).unwrap();
            w.parent = scroll;
            w.layout.offset = [8.0, 300.0];
            screen.default_focus = child;
            Ok(())
        })
        .unwrap();
    let original = p.ui.clone();
    let screen = original.screens.keys().next().unwrap().clone();
    editor
        .edit(&mut p, |doc| {
            let data = &mut doc.screens.get_mut(&screen).unwrap().widgets[0].scroll;
            data.content_height = 800.0;
            data.offset = 0.5;
            Ok(())
        })
        .unwrap();
    let changed = p.ui.clone();
    assert!(editor.undo(&mut p));
    assert_eq!(p.ui, original);
    assert!(editor.redo(&mut p));
    assert_eq!(p.ui, changed);
    project_files::save(&p, &manifest).unwrap();
    let bytes = std::fs::read(&manifest).unwrap();
    assert_eq!(project_files::load(&manifest).unwrap().project.ui, changed);
    let result = editor.edit(&mut p, |doc| {
        let screen = doc.screens.get_mut(&screen).unwrap();
        screen.widgets[0].parent = screen.widgets[1].id.clone();
        Ok(())
    });
    assert!(result.is_err());
    assert_eq!(p.ui, changed);
    p.ui.screens.get_mut(&screen).unwrap().widgets[0]
        .scroll
        .offset = f64::NAN;
    assert!(project_files::save(&p, &manifest).is_err());
    assert_eq!(std::fs::read(manifest).unwrap(), bytes);
}
