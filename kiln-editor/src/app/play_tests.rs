use super::*;

#[test]
fn project_failure_stays_visible_above_raised_editor_panels() {
    let ctx = egui::Context::default();
    crate::editor_shell::apply_theme(&ctx);
    let parent = egui::Id::new("covering_editor_panel");
    for _ in 0..4 {
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0, 900.0),
                )),
                ..Default::default()
            },
            |ctx| {
                // The application draws error windows before the docking tree.
                project_error_window().show(ctx, |ui| {
                    ui.colored_label(
                        egui::Color32::RED,
                        "Entity is referenced; deletion was not applied",
                    );
                });
                egui::Window::new("Floating editor")
                    .id(parent)
                    .fixed_rect(egui::Rect::from_min_max(
                        egui::pos2(20.0, 20.0),
                        egui::pos2(1400.0, 880.0),
                    ))
                    .show(ctx, |ui| {
                        ui.allocate_space(egui::vec2(1300.0, 800.0));
                    });
                ctx.move_to_top(egui::LayerId::new(egui::Order::Middle, parent));
            },
        );
    }
    let layer = ctx.layer_id_at(egui::pos2(720.0, 450.0)).unwrap();
    assert_eq!(layer.id, egui::Id::new("Project operation failed"));
}

#[test]
fn play_input_reads_quick_edges_with_precomputed_display_scale() {
    let ctx = egui::Context::default();
    let pointer = |pressed| egui::Event::PointerButton {
        pos: egui::pos2(10.0, 20.0),
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    ctx.begin_pass(egui::RawInput {
        events: vec![
            pointer(true),
            pointer(false),
            egui::Event::Key {
                key: egui::Key::ArrowRight,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::SHIFT,
            },
        ],
        ..Default::default()
    });
    // The extractor runs inside the real context lock. It must use the
    // supplied scale rather than re-entering Context::pixels_per_point.
    let (keys, points) = ctx.input(|input| play_input_edges(input, 2.0, false));
    assert_eq!(keys, ["ArrowRight", "BackTab"]);
    assert_eq!(points, [([20.0, 40.0], true), ([20.0, 40.0], false)]);
    let (keys, points) = ctx.input(|input| play_input_edges(input, 2.0, true));
    assert!(keys.is_empty());
    assert_eq!(points.len(), 2);
    let _ = ctx.end_pass();
}

#[test]
fn reopening_default_or_floating_panels_preserves_one_instance() {
    let mut dock = default_dock_layout();
    for tab in [Tab::AnimationEditor, Tab::ScriptEditor, Tab::BuildPanel] {
        open_panel(&mut dock, tab);
        let original = dock.find_tab(&tab).unwrap();
        open_panel(&mut dock, tab);
        assert_eq!(dock.find_tab(&tab), Some(original));
        dock.remove_tab(original);
        assert!(dock.find_tab(&tab).is_none(), "Duplicate panel: {tab:?}");
        open_panel(&mut dock, tab);
        let reopened = dock.find_tab(&tab).unwrap();
        open_panel(&mut dock, tab);
        dock.remove_tab(reopened);
        assert!(dock.find_tab(&tab).is_none());
    }
}

#[test]
fn default_layout_keeps_scene_between_sidebars_and_above_full_width_shelf() {
    struct Probe(Vec<(Tab, egui::Rect)>);
    impl egui_dock::TabViewer for Probe {
        type Tab = Tab;
        fn title(&mut self, tab: &mut Tab) -> egui::WidgetText {
            format!("{tab:?}").into()
        }
        fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Tab) {
            self.0.push((*tab, ui.available_rect_before_wrap()));
        }
    }
    for width in [1000.0, 1440.0, 1920.0] {
        let ctx = egui::Context::default();
        crate::editor_shell::apply_theme(&ctx);
        let mut dock = default_dock_layout();
        let mut probe = Probe(Vec::new());
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 900.0));
        for _ in 0..3 {
            probe.0.clear();
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ctx| {
                    egui::TopBottomPanel::top("toolbar")
                        .exact_height(62.0)
                        .show(ctx, |_| {});
                    egui::TopBottomPanel::bottom("status")
                        .exact_height(22.0)
                        .show(ctx, |_| {});
                    egui::CentralPanel::default()
                        .frame(egui::Frame::none())
                        .show(ctx, |ui| {
                            egui_dock::DockArea::new(&mut dock).show_inside(ui, &mut probe);
                        });
                },
            );
        }
        let rect = |tab| probe.0.iter().find(|(t, _)| *t == tab).unwrap().1;
        let scene = rect(Tab::SceneView);
        let hierarchy = rect(Tab::Hierarchy);
        let inspector = rect(Tab::Inspector);
        let shelf = rect(Tab::Assets);
        assert!(hierarchy.right() < scene.left());
        assert!(scene.right() < inspector.left());
        assert!(scene.width() > width * 0.55);
        assert!(shelf.width() > width * 0.98);
        assert!(shelf.top() > scene.bottom());
        for (_, panel) in &probe.0 {
            assert!(screen.contains_rect(*panel), "{panel:?} outside {screen:?}");
            assert!(panel.top() >= 62.0 && panel.bottom() <= 878.0);
        }
    }
}

#[test]
fn play_launch_uses_requested_scene_and_reports_script_location() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("first.ks"), "add_score(1);").unwrap();
    std::fs::write(root.path().join("second.ks"), "add_score(7);").unwrap();
    let mut project = Project::default();
    for (id, script) in [("a", "first.ks"), ("b", "second.ks")] {
        project.scenes.insert(
            id.into(),
            Scene {
                id: id.into(),
                name: id.into(),
                script: Some(script.into()),
                entities: vec![],
                nested_scenes: vec![],
            },
        );
    }
    let (mut session, id, mut world) =
        start_play_session(&project, "b", root.path(), &SceneTextures::default()).unwrap();
    assert_eq!(id, "b");
    session
        .step(&mut world, (0.0, 0.0), kiln_runtime::play_clock::PLAY_STEP)
        .unwrap();
    assert_eq!(session.state().score, 7);
    std::fs::write(root.path().join("second.ks"), "\nunknown_call();").unwrap();
    let error = match start_play_session(&project, "b", root.path(), &SceneTextures::default()) {
        Ok(_) => panic!("Expected a compiler error"),
        Err(error) => error,
    };
    assert!(error.contains("second.ks:2:1:"), "{error}");
}
#[test]
fn staged_restart_keeps_old_run_on_import_failure_and_uses_fresh_saved_source_on_success() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(
        root.path().join("main.ks"),
        "import \"logic.ks\";\nadd_score(points());",
    )
    .unwrap();
    std::fs::write(root.path().join("logic.ks"), "fn points() { return 1; }").unwrap();
    let mut project = Project::default();
    project.scenes.insert(
        "main".into(),
        Scene {
            id: "main".into(),
            name: "Main".into(),
            script: Some("main.ks".into()),
            entities: vec![],
            nested_scenes: vec![],
        },
    );
    let authored = serde_json::to_value(&project).unwrap();
    let textures = SceneTextures::default();
    let (mut old, mut world) =
        prepare_play_restart(&project, "main", root.path(), &textures).unwrap();
    old.slice
        .step(&mut world, (0.0, 0.0), kiln_runtime::play_clock::PLAY_STEP)
        .unwrap();
    old.clock.set_paused(true);
    old.error = Some("retained error".into());
    std::fs::create_dir_all(root.path().join(".kiln-save")).unwrap();
    let slot = root.path().join(".kiln-save/keep.txt");
    std::fs::write(&slot, "persistent slot").unwrap();
    std::fs::write(
        root.path().join("logic.ks"),
        "fn points() { unknown_restart_call(); return 1; }",
    )
    .unwrap();
    let error = match prepare_play_restart(&project, "main", root.path(), &textures) {
        Ok(_) => panic!("Invalid imported source must reject replacement"),
        Err(error) => error,
    };
    assert!(error.contains("logic.ks"), "{error}");
    assert!(old.clock.paused());
    assert_eq!(old.error.as_deref(), Some("retained error"));
    old.slice
        .step(&mut world, (0.0, 0.0), kiln_runtime::play_clock::PLAY_STEP)
        .unwrap();
    assert_eq!(old.slice.state().score, 2);
    std::fs::write(root.path().join("logic.ks"), "fn points() { return 7; }").unwrap();
    let (mut replacement, mut fresh_world) =
        prepare_play_restart(&project, "main", root.path(), &textures).unwrap();
    assert_eq!(replacement.slice.state().score, 0);
    assert!(!replacement.clock.paused());
    assert!(replacement.error.is_none());
    replacement
        .slice
        .step(
            &mut fresh_world,
            (0.0, 0.0),
            kiln_runtime::play_clock::PLAY_STEP,
        )
        .unwrap();
    assert_eq!(replacement.slice.state().score, 7);
    assert_eq!(old.slice.state().score, 2);
    assert_eq!(serde_json::to_value(&project).unwrap(), authored);
    assert_eq!(std::fs::read_to_string(slot).unwrap(), "persistent slot");
}

#[test]
fn restart_preparation_rejects_missing_source_and_invalid_camera() {
    let root = tempfile::tempdir().unwrap();
    let mut project = Project::default();
    project.scenes.insert(
        "main".into(),
        Scene {
            id: "main".into(),
            name: "Main".into(),
            script: Some("main.ks".into()),
            entities: vec![],
            nested_scenes: vec![],
        },
    );
    assert!(
        prepare_play_restart(&project, "main", root.path(), &SceneTextures::default()).is_err()
    );
    std::fs::write(root.path().join("main.ks"), "add_score(1);").unwrap();
    project.cameras.insert(
        "main".into(),
        kiln_core::camera::CameraSettings {
            zoom: 0.0,
            ..Default::default()
        },
    );
    assert!(
        prepare_play_restart(&project, "main", root.path(), &SceneTextures::default()).is_err()
    );
}
