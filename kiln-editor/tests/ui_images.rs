use kiln_core::{ui::*, Project};
use kiln_editor::{
    project_files,
    ui_layout_editor::{add_screen, add_widget, import_image, remove_image, UiLayoutEditorState},
};
const ICON: &[u8] = include_bytes!("../../samples/inventory_dialogue_2d/assets/ui/items.png");
#[test]
fn importing_external_images_has_history_and_never_overwrites_conflicting_files() {
    let root = tempfile::tempdir().unwrap();
    let source = tempfile::tempdir().unwrap();
    let path = source.path().join("items.png");
    std::fs::write(&path, ICON).unwrap();
    let mut p = Project::default();
    let mut editor = UiLayoutEditorState::new();
    editor
        .edit(&mut p, |doc| import_image(doc, root.path(), &path, "icon"))
        .unwrap();
    let after = p.ui.clone();
    assert_eq!(
        std::fs::read(root.path().join("assets/ui/items.png")).unwrap(),
        ICON
    );
    assert!(editor.undo(&mut p));
    assert!(p.ui.images.is_empty());
    assert!(root.path().join("assets/ui/items.png").exists());
    assert!(editor.redo(&mut p));
    assert_eq!(p.ui, after);
    std::fs::write(
        &path,
        include_bytes!("../../samples/inventory_dialogue_2d/assets/ui/portraits.png"),
    )
    .unwrap();
    assert!(import_image(&mut p.ui, root.path(), &path, "conflict").is_err());
    assert_eq!(p.ui, after);
    assert_eq!(
        std::fs::read(root.path().join("assets/ui/items.png")).unwrap(),
        ICON
    );
    let bad = tempfile::tempdir().unwrap();
    std::fs::write(&path, b"bad").unwrap();
    assert!(import_image(&mut p.ui, bad.path(), &path, "invalid").is_err());
    assert!(!bad.path().join("assets").exists());
    assert_eq!(p.ui, after);
}
#[test]
fn crop_widget_drafts_guarded_removal_and_save_reopen_preserve_exact_data() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("icon.png"), ICON).unwrap();
    let mut p = Project::default();
    import_image(
        &mut p.ui,
        root.path(),
        std::path::Path::new("icon.png"),
        "icon",
    )
    .unwrap();
    let screen = add_screen(&mut p.ui, "Menu").unwrap();
    p.ui.initial_screen = screen.clone();
    let id = add_widget(p.ui.screens.get_mut(&screen).unwrap(), UiKind::Image);
    p.ui.screens.get_mut(&screen).unwrap().widgets[0].image = "icon".into();
    let original = p.ui.clone();
    let mut editor = UiLayoutEditorState::new();
    editor
        .edit(&mut p, |doc| {
            doc.images.get_mut("icon").unwrap().uv = [0.0, 0.0, 0.5, 1.0];
            doc.screens.get_mut(&screen).unwrap().widgets[0].image_fit = UiImageFit::Cover;
            Ok(())
        })
        .unwrap();
    let changed = p.ui.clone();
    assert!(editor.undo(&mut p));
    assert_eq!(p.ui, original);
    assert!(editor.redo(&mut p));
    assert_eq!(p.ui, changed);
    assert!(remove_image(&mut p.ui, "icon").is_err());
    assert_eq!(p.ui, changed);
    let path = root.path().join("kiln.toml");
    project_files::save(&p, &path).unwrap();
    assert_eq!(project_files::load(&path).unwrap().project.ui, changed);
    let bytes = std::fs::read(&path).unwrap();
    p.ui.images.get_mut("icon").unwrap().uv[2] = 0.0;
    assert!(project_files::save(&p, &path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    p.ui = changed;
    p.ui.screens
        .get_mut(&screen)
        .unwrap()
        .widgets
        .iter_mut()
        .find(|w| w.id == id)
        .unwrap()
        .image
        .clear();
    remove_image(&mut p.ui, "icon").unwrap();
    assert!(root.path().join("icon.png").exists());
}
#[test]
fn resource_moves_keep_ui_names_asset_identity_and_save_roundtrips() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("icon.png"), ICON).unwrap();
    let mut p = Project::default();
    import_image(
        &mut p.ui,
        root.path(),
        std::path::Path::new("icon.png"),
        "icon",
    )
    .unwrap();
    p.ui.images.insert(
        "crop".into(),
        UiImage {
            path: "icon.png".into(),
            uv: [0.0, 0.0, 0.5, 1.0],
        },
    );
    p.asset_ids.insert("icon.png".into(), "stable-image".into());
    assert_eq!(
        p.resource_dependencies()["icon.png"],
        vec!["ui-image:crop", "ui-image:icon"]
    );
    assert_eq!(p.rewrite_resource_path("icon.png", "moved.png"), 2);
    std::fs::rename(root.path().join("icon.png"), root.path().join("moved.png")).unwrap();
    assert_eq!(p.asset_ids["moved.png"], "stable-image");
    assert_eq!(p.ui.images["crop"].path, "moved.png");
    let manifest = root.path().join("kiln.toml");
    project_files::save(&p, &manifest).unwrap();
    let loaded = project_files::load(&manifest).unwrap().project;
    assert_eq!(loaded.ui, p.ui);
    kiln_ui::authored::UiImages::prepare(&loaded.ui, |path| {
        kiln_ui::authored::images::read_project_file(root.path(), path)
    })
    .ok()
    .unwrap();
}
#[cfg(unix)]
#[test]
fn import_and_reader_refuse_symlink_destinations_and_project_escapes() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let path = outside.path().join("image.png");
    std::fs::write(&path, ICON).unwrap();
    std::fs::create_dir(root.path().join("assets")).unwrap();
    std::os::unix::fs::symlink(outside.path(), root.path().join("assets/ui")).unwrap();
    let mut doc = UiDocument::default();
    assert!(import_image(&mut doc, root.path(), &path, "image").is_err());
    assert!(doc.images.is_empty());
    assert_eq!(std::fs::read(path).unwrap(), ICON);
    let other = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), other.path().join("assets")).unwrap();
    assert!(import_image(
        &mut doc,
        other.path(),
        &outside.path().join("image.png"),
        "image"
    )
    .is_err());
    assert!(!outside.path().join("ui").exists());
    std::os::unix::fs::symlink(outside.path(), root.path().join("escape")).unwrap();
    assert!(kiln_ui::authored::images::read_project_file(root.path(), "escape/image.png").is_err());
}
