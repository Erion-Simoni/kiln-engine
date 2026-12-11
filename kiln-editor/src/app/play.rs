//! Play lifecycle, stepping and logical game slots.
use super::*;
impl EditorApp {
    fn install_ui_resources(
        &mut self,
        doc: &kiln_core::ui::UiDocument,
        root: &Path,
        images: kiln_ui::authored::images::PreparedUiImages,
    ) {
        if let Some(gpu) = self.gpu.as_mut() {
            gpu.scene_view_overlay_renderer.clear_asset_textures();
            let (fonts, errors) = kiln_ui::authored::UiFonts::load(
                doc,
                |path| std::fs::read(root.join(path)).map_err(|e| e.to_string()),
                |id, size, rgba| {
                    gpu.scene_view_overlay_renderer
                        .create_texture_rgba_with_options(
                            gpu.renderer.device(),
                            gpu.renderer.queue(),
                            id,
                            size,
                            rgba,
                            [false, false],
                        )
                },
            );
            gpu.ui_fonts = fonts;
            gpu.ui_images = images.upload(|id, size, rgba| {
                gpu.scene_view_overlay_renderer
                    .create_texture_srgba_with_options(
                        gpu.renderer.device(),
                        gpu.renderer.queue(),
                        id,
                        size,
                        rgba,
                        self.current_project
                            .as_ref()
                            .map(|p| p.texture_options(id))
                            .unwrap_or([true, false]),
                    )
            });
            for error in errors {
                self.console_log.push(format!("[ERROR] {error}"));
            }
        }
    }
    /// Start playing the current project's scene.
    ///
    /// The game runs the scene's script against a fresh world, exactly like
    /// the standalone player does.
    pub(super) fn start_play(&mut self) -> Result<(), String> {
        let scene_id = self.scenes.active_id().ok_or("No active scene")?.to_owned();
        self.start_play_scene(&scene_id)
    }

    pub(super) fn start_play_scene(&mut self, scene_id: &str) -> Result<(), String> {
        self.shell.script_editor.save()?;
        self.shell.set_preview(false);
        self.finish_transform_edit();
        self.capture_active_scene()?;
        self.upload_scene_textures();
        let project = self
            .current_project
            .as_ref()
            .ok_or("No project loaded")?
            .clone();
        let root = self
            .project_path
            .as_ref()
            .and_then(|p| p.parent())
            .ok_or("The project has no directory")?
            .to_path_buf();

        let textures = self
            .gpu
            .as_ref()
            .map(|gpu| gpu.scene_textures.clone())
            .unwrap_or_default();
        self.audio_editor.stop_preview();
        let images = kiln_ui::authored::UiImages::prepare(&project.ui, |path| {
            kiln_ui::authored::images::read_project_file(&root, path)
        })?;
        self.install_ui_resources(&project.ui, &root, images);
        let (slice, scene_id, world) = start_play_session(&project, scene_id, &root, &textures)?;
        #[cfg(feature = "audio")]
        let slice = {
            let mut slice = slice;
            if !project.audio_assets.is_empty() {
                if let Err(error) = slice.host_mut().open_audio_output() {
                    self.console_log
                        .push(format!("[WARN] Audio output unavailable: {error}"));
                }
            }
            slice
        };
        let mut camera_controller = kiln_runtime::camera::CameraController::default();
        let settings = project.cameras.get(&scene_id).cloned().unwrap_or_default();
        let game_camera = camera_controller.update(
            &settings,
            &world,
            [project.window.width as f32, project.window.height as f32],
            0.0,
        )?;

        // The played scene replaces the edited one, so the scene view shows
        // the running game.
        self.world = world;
        self.selected_entity = None;
        self.hierarchy_panel.clear_selection();
        self.gizmo = GizmoState::default();
        self.play = Some(PlaySession {
            slice,
            scene_id,
            error: None,
            clock: kiln_runtime::play_clock::PlayClock::default(),
            last_tick: Instant::now(),
            camera_controller,
            game_camera,
        });
        self.is_playing = true;

        Ok(())
    }

    /// Restart from saved source only after the replacement has fully prepared.
    pub(super) fn restart_play(&mut self) -> Result<(), String> {
        let Some(scene_id) = self.play.as_ref().map(|play| play.scene_id.clone()) else {
            return Ok(());
        };
        self.shell.script_editor.require_saved()?;
        let project = self.current_project.as_ref().ok_or("No project loaded")?;
        let root = self
            .project_root
            .as_ref()
            .ok_or("The project has no directory")?;
        let textures = self
            .gpu
            .as_ref()
            .map(|gpu| gpu.scene_textures.clone())
            .unwrap_or_default();
        let images = kiln_ui::authored::UiImages::prepare(&project.ui, |path| {
            kiln_ui::authored::images::read_project_file(root, path)
        })?;
        let ui_document = project.ui.clone();
        let ui_root = root.to_owned();
        let (mut replacement, world) = prepare_play_restart(project, &scene_id, root, &textures)?;
        if let Some(old) = self.play.as_ref() {
            for point in old.slice.source_breakpoints() {
                if let Err(error) = replacement
                    .slice
                    .add_source_breakpoint(&point.path, point.line)
                {
                    self.console_log.push(format!(
                        "[WARN] Unbound breakpoint {}:{}: {error}",
                        point.path, point.line
                    ));
                }
            }
        }
        self.stop_play();
        self.install_ui_resources(&ui_document, &ui_root, images);
        #[cfg(feature = "audio")]
        if self
            .current_project
            .as_ref()
            .is_some_and(|p| !p.audio_assets.is_empty())
        {
            if let Err(error) = replacement.slice.host_mut().open_audio_output() {
                self.console_log
                    .push(format!("[WARN] Audio output unavailable: {error}"));
            }
        }
        replacement.last_tick = Instant::now();
        self.world = world;
        self.selected_entity = None;
        self.hierarchy_panel.clear_selection();
        self.gizmo = GizmoState::default();
        self.play = Some(replacement);
        self.is_playing = true;
        self.console_log
            .push("[INFO] Restarted from saved source; runtime state reset".into());
        Ok(())
    }

    /// Stop playing and return to editing the scene.
    pub(super) fn stop_play(&mut self) {
        let _ = self.stop_play_with_progress();
    }

    pub(super) fn stop_play_with_progress(&mut self) -> Option<kiln_runtime::GameProgress> {
        if let Some(play) = self.play.as_mut() {
            if let Err(error) = play.slice.stop(&mut self.world) {
                self.console_log
                    .push(format!("[ERROR] Stop callback: {error}"));
            }
        }
        let progress = self.play.as_ref().map(|play| play.slice.game_progress());
        self.play = None;
        self.is_playing = false;
        self.reset_scene_view();
        progress
    }

    pub(super) fn apply_play_transforms(&mut self) -> Result<(), String> {
        let play = self.play.as_ref().ok_or("No running game")?;
        if !play.clock.paused() {
            return Err("Pause the game before applying runtime transforms".into());
        }
        if self.scenes.active_id() != Some(play.scene_id.as_str()) {
            return Err(
                "Runtime transforms can only be applied when playing the active scene".into(),
            );
        }
        let project = self.current_project.as_ref().ok_or("No project loaded")?;
        let authored = project
            .scenes
            .get(&play.scene_id)
            .ok_or("Authored scene is missing")?
            .clone();
        let runtime = crate::scene_document::snapshot_for_scene(
            &self.world,
            &self.entity_textures,
            &self.entity_roles,
            Some(project),
            Some(&play.scene_id),
        );
        let applied = crate::play_changes::apply_transforms(&authored, &runtime)?;
        self.stop_play();
        self.scenes.history.record(authored);
        self.apply_scene(applied)
    }

    /// Advance the running game by one frame.
    pub(super) fn update_play(&mut self) {
        if !self.egui_winit.egui_ctx().input(|i| i.focused) {
            return;
        }
        let settings = self
            .play
            .as_ref()
            .and_then(|play| {
                self.current_project
                    .as_ref()
                    .and_then(|project| project.cameras.get(&play.scene_id))
            })
            .cloned()
            .unwrap_or_default();
        let size = self
            .current_project
            .as_ref()
            .map(|project| [project.window.width as f32, project.window.height as f32])
            .unwrap_or([1280.0, 720.0]);
        let axis = self.play_axis();
        let mouse_mapping = self.scene_view_rect.and_then(|rect| {
            let ppp = self.egui_winit.egui_ctx().pixels_per_point();
            let viewport = scene_view::camera_viewport(rect, ppp, &self.scene_camera());
            self.egui_winit
                .egui_ctx()
                .input(|input| input.pointer.hover_pos())
                .map(|point| {
                    (
                        [point.x * ppp, point.y * ppp],
                        [
                            viewport.x as f32,
                            viewport.y as f32,
                            viewport.width as f32,
                            viewport.height as f32,
                        ],
                    )
                })
        });
        let text_input = self.egui_winit.egui_ctx().wants_keyboard_input();
        let mut keys = self.egui_winit.egui_ctx().input(|input| {
            if text_input {
                Vec::new()
            } else {
                let mut keys = input
                    .keys_down
                    .iter()
                    .map(|key| format!("{key:?}"))
                    .collect::<Vec<_>>();
                if input.modifiers.shift {
                    keys.push("Shift".into());
                }
                if input.modifiers.ctrl {
                    keys.push("Control".into());
                }
                if input.modifiers.alt {
                    keys.push("Alt".into());
                }
                keys
            }
        });
        #[cfg(feature = "gamepad")]
        if !text_input {
            if let Some(gamepad) = &mut self.gamepad {
                let _ = gamepad.update();
                keys.extend(gamepad.pressed_tokens());
            }
        }
        // Egui names arrows Up/Down/Left/Right; scripts and UI use winit tokens.
        for key in &mut keys {
            *key = match key.as_str() {
                "Up" => "ArrowUp".into(),
                "Down" => "ArrowDown".into(),
                "Left" => "ArrowLeft".into(),
                "Right" => "ArrowRight".into(),
                _ => key.clone(),
            };
        }
        let pointer_down = self
            .egui_winit
            .egui_ctx()
            .input(|i| i.pointer.primary_down());
        let ui_area = self.scene_view_rect.map(|rect| {
            let ppp = self.egui_winit.egui_ctx().pixels_per_point();
            let view = scene_view::camera_viewport(rect, ppp, &self.scene_camera());
            [
                view.x as f32,
                view.y as f32,
                view.width as f32,
                view.height as f32,
            ]
        });
        // Context::input holds egui's context lock. Query display scale before
        // entering it; re-entering Context here freezes the first Play frame.
        let pixels_per_point = self.egui_winit.egui_ctx().pixels_per_point();
        let (key_edges, pointer_edges) = self
            .egui_winit
            .egui_ctx()
            .input(|input| play_input_edges(input, pixels_per_point, text_input));
        let scroll_edges: Vec<_> = self.egui_winit.egui_ctx().input(|i| {
            let point = i
                .pointer
                .hover_pos()
                .map(|p| [p.x * pixels_per_point, p.y * pixels_per_point]);
            i.events
                .iter()
                .filter_map(|event| {
                    if let egui::Event::MouseWheel { delta, unit, .. } = event {
                        let rows = -delta.y
                            / if *unit == egui::MouseWheelUnit::Point {
                                40.0
                            } else {
                                1.0
                            };
                        if rows.is_finite() && rows != 0.0 {
                            return point.map(|p| {
                                (p, (rows.abs().ceil().min(256.0) * rows.signum()) as i32)
                            });
                        }
                    }
                    None
                })
                .collect()
        });
        let EditorApp {
            world,
            play,
            project_requests,
            current_project,
            project_root,
            gpu,
            ..
        } = self;
        let Some(play) = play.as_mut() else {
            return;
        };
        if play.clock.paused() {
            play.slice.host_mut().reset_ui_input();
        } else {
            for key in key_edges {
                play.slice.host_mut().queue_ui_key(&key);
            }
            if let Some(area) = ui_area {
                for (point, rows) in scroll_edges {
                    play.slice.host_mut().queue_ui_scroll(area, point, rows);
                }
                for (point, down) in pointer_edges {
                    play.slice.host_mut().queue_ui_pointer(area, point, down);
                }
            }
        }
        let elapsed = play.last_tick.elapsed().as_secs_f64();
        play.last_tick = Instant::now();
        play.slice.host_mut().set_pressed_keys(&keys);
        for _ in 0..play.clock.advance(elapsed) {
            if let Some((point, viewport)) = mouse_mapping {
                play.slice
                    .host_mut()
                    .set_ui_pointer(viewport, Some(point), pointer_down);
                play.slice.host_mut().set_world_pointer(
                    play.game_camera
                        .pointer_to_world(point, viewport)
                        .map(|point| point.map(f64::from)),
                );
            } else {
                play.slice.host_mut().set_world_pointer(None);
                play.slice
                    .host_mut()
                    .set_ui_pointer([0.0, 0.0, size[0], size[1]], None, false);
            }
            if let Err(error) = play
                .slice
                .step(world, axis, kiln_runtime::play_clock::PLAY_STEP)
            {
                play.error = if matches!(error, kiln_ir::VmError::DebugSuspended) {
                    None
                } else {
                    Some(format!("Scene '{}': {error}", play.scene_id))
                };
                play.clock.set_paused(true);
                break;
            }
            if let (Some(project), Some(root), Some(gpu)) = (
                current_project.as_ref(),
                project_root.as_ref(),
                gpu.as_ref(),
            ) {
                match play.slice.service_saves(
                    world,
                    project,
                    |path| std::fs::read_to_string(root.join(path)).map_err(|e| e.to_string()),
                    |path| {
                        gpu.scene_textures
                            .get(path)
                            .map(|t| (t.id, [t.width, t.height]))
                    },
                ) {
                    Ok(true) => {
                        play.scene_id = play.slice.scene_id().unwrap_or(&play.scene_id).to_owned();
                        play.camera_controller = Default::default();
                        let settings = project
                            .cameras
                            .get(&play.scene_id)
                            .cloned()
                            .unwrap_or_default();
                        if let Ok(camera) =
                            play.camera_controller.update(&settings, world, size, 0.0)
                        {
                            play.game_camera = camera;
                        }
                        return;
                    }
                    Ok(false) => {}
                    Err(error) => log::warn!("Gameplay storage: {error}"),
                }
            }
            play.error = None;
            let _ = play.slice.take_ui_commands();
            let _ = kiln_runtime::scene::update_global_transforms(world);
            match play.slice.update_camera(
                &mut play.camera_controller,
                &settings,
                world,
                size,
                kiln_runtime::play_clock::PLAY_STEP as f32,
            ) {
                Ok(camera) => play.game_camera = camera,
                Err(error) => {
                    play.error = Some(error);
                    play.clock.set_paused(true);
                    break;
                }
            }
            if let Some(id) = play.slice.take_scene_request() {
                project_requests.push(ProjectRequest::TransitionPlay(id));
                play.clock.set_paused(true);
                break;
            }
        }
    }

    /// The movement axis from the keys held down in the editor.
    pub(super) fn play_axis(&self) -> (f64, f64) {
        let ctx = self.egui_winit.egui_ctx();
        if ctx.wants_keyboard_input() {
            return (0.0, 0.0);
        }
        let mut x = 0.0;
        let mut y = 0.0;
        ctx.input(|i| {
            for key in &i.keys_down {
                match key {
                    egui::Key::ArrowLeft => x -= 1.0,
                    egui::Key::ArrowRight => x += 1.0,
                    egui::Key::ArrowUp => y += 1.0,
                    egui::Key::ArrowDown => y -= 1.0,
                    egui::Key::A => x -= 1.0,
                    egui::Key::D => x += 1.0,
                    egui::Key::W => y += 1.0,
                    egui::Key::S => y -= 1.0,
                    _ => {}
                }
            }
        });
        (x, y)
    }

    /// Save the running game to its save slot.
    pub(super) fn save_game(&mut self) {
        let Some(play) = self.play.as_mut() else {
            return;
        };
        match play.slice.save_game(&self.world, 0) {
            Ok(()) => self.console_log.push("[INFO] Game saved".into()),
            Err(error) => self
                .console_log
                .push(format!("[ERROR] Could not save game: {error}")),
        }
    }

    /// Restore a validated candidate world without modifying authored project data.
    pub(super) fn load_game(&mut self) {
        let (Some(play), Some(project), Some(root), Some(gpu)) = (
            self.play.as_mut(),
            self.current_project.as_ref(),
            self.project_root.as_ref(),
            self.gpu.as_ref(),
        ) else {
            return;
        };
        match play.slice.load_game(
            &mut self.world,
            0,
            project,
            |path| std::fs::read_to_string(root.join(path)).map_err(|e| e.to_string()),
            |path| {
                gpu.scene_textures
                    .get(path)
                    .map(|t| (t.id, [t.width, t.height]))
            },
        ) {
            Ok(()) => {
                play.scene_id = play.slice.scene_id().unwrap_or(&play.scene_id).to_owned();
                play.camera_controller = Default::default();
                let settings = project
                    .cameras
                    .get(&play.scene_id)
                    .cloned()
                    .unwrap_or_default();
                if let Ok(camera) = play.camera_controller.update(
                    &settings,
                    &self.world,
                    [project.window.width as f32, project.window.height as f32],
                    0.0,
                ) {
                    play.game_camera = camera;
                }
                self.console_log.push("[INFO] Game loaded".into());
            }
            Err(error) => self
                .console_log
                .push(format!("[ERROR] Could not load game: {error}")),
        }
    }
}
