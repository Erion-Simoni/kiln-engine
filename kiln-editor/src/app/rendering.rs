//! Window frame orchestration and GPU submission.
use super::*;
impl EditorApp {
    pub(super) fn render_frame(&mut self) {
        self.shell.collider_gizmo.begin_frame();
        self.build_panel.poll();
        if self.shell.asset_diagnostics.poll() {
            for line in &self.shell.asset_diagnostics.lines {
                log::info!("Asset diagnostics: {line}");
                self.console_log.push(format!("[INFO] {line}"));
            }
        }
        if self.play.is_none() && self.pending_recovery.is_none() {
            let changed = self.asset_browser.poll_changes();
            if changed
                .iter()
                .any(|path| path.to_ascii_lowercase().ends_with(".png"))
            {
                self.upload_scene_textures();
            }
            if !changed.is_empty() {
                self.console_log.push(format!(
                    "[INFO] Refreshed {} changed project assets",
                    changed.len()
                ));
            }
        }
        if !self
            .project_requests
            .iter()
            .any(|request| matches!(request, ProjectRequest::CancelTransform))
            && self.gizmo.drag.is_none()
            && !self.egui_winit.egui_ctx().wants_keyboard_input()
            && !self
                .egui_winit
                .egui_ctx()
                .input(|input| input.pointer.primary_down())
        {
            self.finish_transform_edit();
        }
        for request in std::mem::take(&mut self.project_requests) {
            if self.lifecycle.pending().is_some() && !matches!(request, ProjectRequest::Resolve(_))
            {
                continue;
            }
            if self.scene_close_prompt.is_some()
                && !matches!(request, ProjectRequest::ResolveSceneClose(_))
            {
                continue;
            }
            if self.pending_recovery.is_some()
                && !matches!(request, ProjectRequest::ResolveRecovery(_))
            {
                continue;
            }
            let result = match request {
                ProjectRequest::Export(config) => {
                    let result = self.save_project().and_then(|_| {
                        let path = self.project_path.as_ref().ok_or("Save the project first")?;
                        let project = self
                            .current_project
                            .as_ref()
                            .ok_or("Open a project first")?;
                        self.build_panel.start(config, path, &project.id)
                    });
                    if let Err(error) = &result {
                        self.build_panel.fail(error.clone());
                    }
                    result
                }
                ProjectRequest::RefreshVisuals => self.require_edit_mode().and_then(|_| {
                    let scene = self
                        .scenes
                        .active_id()
                        .and_then(|id| self.current_project.as_ref()?.scenes.get(id))
                        .cloned();
                    if let Some(scene) = scene {
                        let refresh = self
                            .gpu
                            .as_ref()
                            .zip(self.current_project.as_ref())
                            .is_some_and(|(gpu, project)| {
                                gpu.scene_textures.needs_refresh(project)
                            });
                        if refresh {
                            self.apply_scene_with_texture_refresh(scene)
                        } else {
                            self.apply_scene(scene)
                        }
                    } else {
                        Ok(())
                    }
                }),
                ProjectRequest::ApplyPlayTransforms => self.apply_play_transforms(),
                ProjectRequest::TransitionPlay(id) => {
                    if self
                        .current_project
                        .as_ref()
                        .is_some_and(|project| project.scenes.contains_key(&id))
                    {
                        let progress = self.stop_play_with_progress();
                        self.start_play_scene(&id).and_then(|_| {
                            if let (Some(progress), Some(play)) = (progress, self.play.as_mut()) {
                                play.slice.set_game_progress(progress)?;
                            }
                            Ok(())
                        })
                    } else {
                        Err(format!("Unknown scene transition '{id}'"))
                    }
                }
                ProjectRequest::PausePlay => {
                    if let Some(play) = self.play.as_mut() {
                        if play.clock.paused() {
                            play.slice.debug_continue();
                        }
                        play.clock.set_paused(!play.clock.paused());
                        play.last_tick = Instant::now();
                    }
                    Ok(())
                }
                ProjectRequest::StepPlay => {
                    if let Some(play) = self.play.as_mut() {
                        play.slice.debug_continue();
                        play.clock.request_step();
                    }
                    Ok(())
                }
                ProjectRequest::RestartPlay => self.restart_play(),
                ProjectRequest::PlayProject => {
                    if self.play.is_some() {
                        self.stop_play();
                    }
                    match self
                        .current_project
                        .as_ref()
                        .and_then(Project::default_scene_id)
                    {
                        Some(id) => self.start_play_scene(&id),
                        None => Err("The project has no startup scene".into()),
                    }
                }
                ProjectRequest::ScriptError(error) => Err(error),
                ProjectRequest::FocusScriptEditor => {
                    open_panel(&mut self.dock_state, Tab::ScriptEditor);
                    Ok(())
                }
                ProjectRequest::OpenScript(path) => {
                    let result = self
                        .asset_browser
                        .root()
                        .ok_or("Open a project first".to_owned())
                        .and_then(|root| self.shell.script_editor.open(root, &path));
                    if let Some(location) = self.dock_state.find_tab(&Tab::ScriptEditor) {
                        self.dock_state.set_active_tab(location);
                    } else {
                        self.dock_state.push_to_focused_leaf(Tab::ScriptEditor);
                    }
                    result
                }
                ProjectRequest::Component(command) => self.apply_component_command(command),
                ProjectRequest::Entity(command) => self.apply_entity_command(command),
                ProjectRequest::ApplyPrefabInstance(entity_id) => {
                    self.apply_prefab_instance(&entity_id)
                }
                ProjectRequest::UndoPrefabApply => self.undo_prefab_apply(),
                ProjectRequest::RedoPrefabApply => self.redo_prefab_apply(),
                ProjectRequest::RenameAsset { old_path, new_path } => {
                    self.rename_project_asset(&old_path, &new_path)
                }
                ProjectRequest::CancelTransform => {
                    self.cancel_transform_edit();
                    Ok(())
                }
                ProjectRequest::Leave(action) => self.request_project_action(action),
                ProjectRequest::Resolve(decision) => self.resolve_project_action(decision),
                ProjectRequest::ResolveSceneClose(decision) => self.resolve_scene_close(decision),
                ProjectRequest::ResolveRecovery(restore) => self.resolve_recovery(restore),
                ProjectRequest::Scene(action) => self.change_scene(action),
                ProjectRequest::Open(path) => {
                    self.request_project_action(ProjectAction::Open(path))
                }
                ProjectRequest::SaveAs(path) => {
                    let result = self.save_project_as(path);
                    if result.is_ok() {
                        self.show_save_as = false;
                    }
                    result
                }
                ProjectRequest::CreateDialog => {
                    self.begin_new_project();
                    Ok(())
                }
                ProjectRequest::Create(name, path, template) => {
                    self.request_project_action(ProjectAction::Create {
                        name,
                        path,
                        template,
                    })
                }
            };
            if let Err(error) = result {
                log::warn!("Project operation rejected: {error}");
                self.console_log.push(format!("[ERROR] {error}"));
                if self.lifecycle.pending().is_none() {
                    self.project_error = Some(error);
                }
            }
            if self.lifecycle.pending().is_some() || self.exit_requested {
                break;
            }
        }

        if self.play.is_none() {
            let current = self.scenes.active_id().map(|_| self.scene_from_world());
            if let Some(project) = &self.current_project {
                self.scenes.refresh_dirty(project, current.as_ref());
            }
        }

        let authoring_flags = self
            .current_project
            .as_ref()
            .and_then(|p| self.scenes.active_id().and_then(|id| p.scenes.get(id)))
            .map(crate::scene_controls::resolved_flags)
            .unwrap_or_default();
        let project_blocked = self.lifecycle.pending().is_some();
        let project_dirty = self
            .authoring_document()
            .and_then(|document| self.lifecycle.is_dirty(document.as_ref()))
            .unwrap_or(true)
            || self.shell.script_editor.is_dirty();
        if self.pending_recovery.is_none() {
            if let Some(path) = self.project_path.clone() {
                if self.play.is_none() && project_dirty {
                    if self.last_autosave.elapsed() >= std::time::Duration::from_secs(30) {
                        if let Ok(Some(project)) = self.authoring_document() {
                            if let Err(error) = crate::recovery::save_with_script(
                                &path,
                                &project,
                                self.shell.script_editor.recovery_draft(),
                            ) {
                                self.console_log.push(format!(
                                    "[WARN] Could not write recovery snapshot: {error}"
                                ));
                            }
                        }
                        self.last_autosave = Instant::now();
                    }
                } else if !project_dirty {
                    let _ = crate::recovery::clear(&path);
                }
            }
        }

        // Collect status bar data before any mutable borrows

        let entity_count = self.world.world().len();
        let tier = self.render_tier;
        let is_playing = self.is_playing;
        let pass_timings: Vec<PassTiming> = self
            .gpu
            .as_ref()
            .map(|g| g.renderer.pass_timings().to_vec())
            .unwrap_or_default();
        let profiler_supported = self
            .gpu
            .as_ref()
            .map(|g| g.renderer.profiler().supported())
            .unwrap_or(false);

        // Advance the running game, if the editor is in play mode.
        if self.play.is_some() {
            self.update_play();
        }

        let preview_scope = format!(
            "{}:{}",
            self.asset_browser
                .root()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            self.scenes.active_id().unwrap_or_default()
        );
        self.anim_editor.cutscene.sync_scope(&preview_scope);
        if self.play.is_none()
            && self
                .anim_editor
                .cutscene
                .advance(self.egui_winit.egui_ctx().input(|i| i.stable_dt))
        {
            self.egui_winit.egui_ctx().request_repaint();
        }
        // The world size and the scene view rectangle are read before the GPU
        // state is borrowed, so the scene can be drawn into the panel.
        let world = self.world_size();
        let scene_camera = self.scene_camera();
        self.scene_view_rect = None;

        let gpu = self.gpu.as_mut().unwrap();
        let size = gpu.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }

        // Apply tier change if needed
        if gpu.renderer.tier() != tier {
            gpu.renderer.set_tier(tier);
        }

        let frame = match gpu.surface.get_current_texture() {
            Ok(f) => f,
            Err(e) => {
                log::warn!("frame error: {e}");
                return;
            }
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder =
            gpu.renderer
                .device()
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("frame_encoder"),
                });

        // egui UI pass
        let raw_input = self.egui_winit.take_egui_input(&gpu.window);
        let ctx = self.egui_winit.egui_ctx();

        ctx.begin_pass(raw_input);

        // Track menu actions to execute after UI pass
        let mut menu_actions = Vec::new();
        // Track the save and load requests from the keyboard.
        let mut save_requested = false;
        let mut load_requested = false;

        if !project_blocked
            && !self.input_rebind.is_capturing()
            && ctx.input_mut(|input| {
                input.consume_shortcut(&egui::KeyboardShortcut::new(
                    egui::Modifiers::COMMAND,
                    egui::Key::K,
                ))
            })
        {
            self.shell.quick_actions.toggle();
        }
        if project_blocked {
            self.shell.quick_actions.open = false;
        }

        if !project_blocked
            && self.play.is_none()
            && !self.input_rebind.is_capturing()
            && !ctx.wants_keyboard_input()
        {
            let events = ctx.input(|i| i.events.clone());
            for event in events {
                match event {
                    egui::Event::Copy => menu_actions.push(MenuAction::CopyEntities),
                    egui::Event::Paste(text)
                        if text.starts_with(crate::entity_clipboard::PREFIX) =>
                    {
                        self.shell.entity_clipboard = Some(text);
                        menu_actions.push(MenuAction::PasteEntities);
                    }
                    _ => {}
                }
            }
        }

        // Top menu bar
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            if project_blocked {
                ui.disable();
            }
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New Project").clicked() {
                        menu_actions.push(MenuAction::NewProject);
                        ui.close_menu();
                    }
                    if ui.button("Open Project...").clicked() {
                        menu_actions.push(MenuAction::OpenProject);
                        ui.close_menu();
                    }
                    if ui.button("Save Project").clicked() {
                        menu_actions.push(MenuAction::SaveProject);
                        ui.close_menu();
                    }
                    if ui.button("Save Project As...").clicked() {
                        menu_actions.push(MenuAction::SaveProjectAs);
                        ui.close_menu();
                    }
                    if ui.button("Save Scene").clicked() {
                        menu_actions.push(MenuAction::SaveScene);
                        ui.close_menu();
                    }
                    if ui.button("Load Scene").clicked() {
                        menu_actions.push(MenuAction::LoadScene);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Export...").clicked() {
                        menu_actions.push(MenuAction::ExportProject);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Exit").clicked() {
                        menu_actions.push(MenuAction::Exit);
                        ui.close_menu();
                    }
                });

                ui.menu_button("Edit", |ui| {
                    if ui
                        .add_enabled(
                            !self.hierarchy_panel.selected_ids.is_empty() && self.play.is_none(),
                            egui::Button::new("Copy Entities"),
                        )
                        .clicked()
                    {
                        menu_actions.push(MenuAction::CopyEntities);
                        ui.close_menu();
                    }
                    if ui
                        .add_enabled(
                            self.shell.entity_clipboard.is_some() && self.play.is_none(),
                            egui::Button::new("Paste Entities"),
                        )
                        .clicked()
                    {
                        menu_actions.push(MenuAction::PasteEntities);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(
                            self.scenes.history.can_undo()
                                || self.shell.collider_gizmo.is_dragging(),
                            egui::Button::new("Undo"),
                        )
                        .clicked()
                    {
                        menu_actions.push(MenuAction::Undo);
                        ui.close_menu();
                    }
                    if ui
                        .add_enabled(self.scenes.history.can_redo(), egui::Button::new("Redo"))
                        .clicked()
                    {
                        menu_actions.push(MenuAction::Redo);
                        ui.close_menu();
                    }
                    ui.separator();
                    ui.add_enabled_ui(
                        self.play.is_none() && self.hierarchy_panel.selected_ids.len() > 1,
                        |ui| {
                            ui.menu_button("Align World Positions", |ui| {
                                for (mode, label) in crate::scene_controls::Alignment::ALL {
                                    if ui.button(label).clicked() {
                                        menu_actions.push(MenuAction::Align(mode));
                                        ui.close_menu();
                                    }
                                }
                            });
                        },
                    );
                    if ui.button("Preferences...").clicked() {
                        open_panel(&mut self.dock_state, Tab::Preferences);
                        ui.close_menu();
                    }
                });

                ui.menu_button("View", |ui| {
                    if ui.button("Scene View").clicked() {
                        open_panel(&mut self.dock_state, Tab::SceneView);
                        ui.close_menu();
                    }
                    if ui.button("Inspector").clicked() {
                        open_panel(&mut self.dock_state, Tab::Inspector);
                        ui.close_menu();
                    }
                    if ui.button("Assets").clicked() {
                        open_panel(&mut self.dock_state, Tab::Assets);
                        ui.close_menu();
                    }
                    if ui.button("Console").clicked() {
                        open_panel(&mut self.dock_state, Tab::Console);
                        ui.close_menu();
                    }
                    if ui.button("Script Editor").clicked() {
                        menu_actions.push(MenuAction::FocusPanel(Tab::ScriptEditor));
                        ui.close_menu();
                    }
                    if ui.button("Graph Editor").clicked() {
                        open_panel(&mut self.dock_state, Tab::GraphEditor);
                        ui.close_menu();
                    }
                    if ui.button("Animation Editor").clicked() {
                        open_panel(&mut self.dock_state, Tab::AnimationEditor);
                        ui.close_menu();
                    }
                    if ui.button("Build / Export").clicked() {
                        open_panel(&mut self.dock_state, Tab::BuildPanel);
                        ui.close_menu();
                    }
                    if ui.button("Project Hub").clicked() {
                        if let Some(location) = self.dock_state.find_tab(&Tab::ProjectHub) {
                            self.dock_state.set_active_tab(location);
                        } else {
                            open_panel(&mut self.dock_state, Tab::ProjectHub);
                        }
                        ui.close_menu();
                    }
                    if ui.button("Profiler").clicked() {
                        open_panel(&mut self.dock_state, Tab::ProfilerPanel);
                        ui.close_menu();
                    }
                    if ui.button("Debugger").clicked() {
                        open_panel(&mut self.dock_state, Tab::DebuggerPanel);
                        ui.close_menu();
                    }
                    if ui.button("VFX Editor").clicked() {
                        open_panel(&mut self.dock_state, Tab::VfxEditor);
                        ui.close_menu();
                    }
                    if ui.button("Audio Editor").clicked() {
                        open_panel(&mut self.dock_state, Tab::AudioEditor);
                        ui.close_menu();
                    }
                    if ui.button("Physics Editor").clicked() {
                        open_panel(&mut self.dock_state, Tab::PhysicsEditor);
                        ui.close_menu();
                    }
                    if ui.button("Shader Editor").clicked() {
                        open_panel(&mut self.dock_state, Tab::ShaderEditor);
                        ui.close_menu();
                    }
                    if ui.button("UI Layout Editor").clicked() {
                        open_panel(&mut self.dock_state, Tab::UiLayoutEditor);
                        ui.close_menu();
                    }
                    if ui.button("Preferences").clicked() {
                        open_panel(&mut self.dock_state, Tab::Preferences);
                        ui.close_menu();
                    }
                    if ui.button("Version Control").clicked() {
                        open_panel(&mut self.dock_state, Tab::VersionControl);
                        ui.close_menu();
                    }
                    if ui.button("Input Rebinding").clicked() {
                        open_panel(&mut self.dock_state, Tab::InputRebind);
                        ui.close_menu();
                    }
                    if ui.button("Sprite Editor").clicked() {
                        open_panel(&mut self.dock_state, Tab::SpriteEditor);
                        ui.close_menu();
                    }
                    if ui.button("Plugin Manager").clicked() {
                        open_panel(&mut self.dock_state, Tab::PluginManagerPanel);
                        ui.close_menu();
                    }
                    if ui.button("UI Designer").clicked() {
                        open_panel(&mut self.dock_state, Tab::UIDesigner);
                        ui.close_menu();
                    }
                    if ui.button("Prefab Editor").clicked() {
                        open_panel(&mut self.dock_state, Tab::PrefabEditor);
                        ui.close_menu();
                    }
                    if ui.button("Scene Editor").clicked() {
                        open_panel(&mut self.dock_state, Tab::SceneEditor);
                        ui.close_menu();
                    }
                    if ui.button("Gameplay Editor").clicked() {
                        open_panel(&mut self.dock_state, Tab::GameplayEditor);
                        ui.close_menu();
                    }
                    if ui.button("Tilemap Editor").clicked() {
                        open_panel(&mut self.dock_state, Tab::TilemapEditor);
                        ui.close_menu();
                    }
                    if ui.button("Hierarchy").clicked() {
                        open_panel(&mut self.dock_state, Tab::Hierarchy);
                        ui.close_menu();
                    }
                    if ui.button("Inspector").clicked() {
                        open_panel(&mut self.dock_state, Tab::Inspector);
                        ui.close_menu();
                    }
                });

                ui.menu_button("Project", |ui| {
                    if ui.button("Build Settings").clicked() {
                        open_panel(&mut self.dock_state, Tab::Settings);
                        ui.close_menu();
                    }
                    if ui.button("Script Editor").clicked() {
                        open_panel(&mut self.dock_state, Tab::ScriptEditor);
                        ui.close_menu();
                    }
                    if ui.button("Package").clicked() {
                        menu_actions.push(MenuAction::PackageProject);
                        ui.close_menu();
                    }
                });

                ui.menu_button("Window", |ui| {
                    if ui.button("Reset Layout").clicked() {
                        self.dock_state = default_dock_layout();
                        ui.close_menu();
                    }
                });

                if ui
                    .button("Quick Actions  Ctrl+K")
                    .on_hover_text("Find commands and jump to panels")
                    .clicked()
                {
                    self.shell.quick_actions.toggle();
                }
                ui.menu_button("Help", |ui| {
                    if ui.button("Documentation").clicked() {
                        menu_actions.push(MenuAction::OpenDocs);
                        ui.close_menu();
                    }
                    if ui.button("About Kiln").clicked() {
                        menu_actions.push(MenuAction::About);
                        ui.close_menu();
                    }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.weak(format!(
                        "Kiln — {}",
                        self.current_project
                            .as_ref()
                            .map(|p| p.name.as_str())
                            .unwrap_or("Untitled")
                    ));
                    if project_dirty {
                        ui.label("Unsaved changes");
                    }
                });
            });
        });

        if !self.show_welcome {
            egui::TopBottomPanel::top("authoring_toolbar")
                .exact_height(38.0)
                .frame(
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(31, 34, 40))
                        .inner_margin(egui::Margin::symmetric(8.0, 4.0)),
                )
                .show(ctx, |ui| {
                    if project_blocked {
                        ui.disable();
                    }
                    let previous_mode = self.gizmo.mode;
                    let previous_space = self.shell.gizmo_space;
                    let actions = self.shell.toolbar(
                        ui,
                        &mut self.gizmo.mode,
                        &mut self.grid_snap_enabled,
                        &mut self.grid_snap_size,
                        self.is_playing,
                        self.play.as_ref().is_some_and(|play| play.clock.paused()),
                    );
                    if self.gizmo.mode != previous_mode || self.shell.gizmo_space != previous_space
                    {
                        self.shell.edit_colliders = false;
                        self.shell.collider_gizmo.cancel();
                        if let Some(edit) = self.transform_edit.take() {
                            edit.commit(&mut self.scenes.history);
                        }
                        self.gizmo.drag = None;
                    }
                    if actions.toggle_play {
                        self.play_toggle_requested = true;
                    }
                    if actions.pause {
                        self.project_requests.push(ProjectRequest::PausePlay);
                    }
                    if actions.step {
                        self.project_requests.push(ProjectRequest::StepPlay);
                    }
                    if actions.reset_layout {
                        self.dock_state = default_dock_layout();
                    }
                    if actions.show_scene {
                        if let Some(location) = self.dock_state.find_tab(&Tab::SceneView) {
                            self.dock_state.set_active_tab(location);
                        } else {
                            self.dock_state.push_to_focused_leaf(Tab::SceneView);
                        }
                    }
                });
            show_status_bar(
                ctx,
                entity_count,
                tier,
                is_playing,
                project_dirty || self.shell.script_editor.dirty(),
                gpu.scene_view_sprite_renderer.frame_stats().warning(),
            );
        }

        // Welcome screen overlay
        if self.show_welcome {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.centered_and_justified(|ui| {
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgba_premultiplied(0, 0, 0, 200))
                        .rounding(8.0)
                        .inner_margin(32.0)
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.add_space(16.0);
                                ui.heading("Welcome to Kiln");
                                ui.label("Lightweight game engine for indie developers");
                                ui.add_space(24.0);

                                ui.horizontal(|ui| {
                                    if ui
                                        .add_sized([200.0, 40.0], egui::Button::new("New Project"))
                                        .clicked()
                                    {
                                        self.project_requests.push(ProjectRequest::CreateDialog);
                                    }
                                    ui.add_space(16.0);
                                    if ui
                                        .add_sized([200.0, 40.0], egui::Button::new("Open Project"))
                                        .clicked()
                                    {
                                        self.play_toggle_requested = false;
                                        self.open_project_requested = true;
                                    }
                                });

                                ui.add_space(16.0);
                                ui.horizontal(|ui| {
                                    ui.label("Project file:");
                                    ui.add_sized(
                                        [320.0, 24.0],
                                        egui::TextEdit::singleline(&mut self.project_path_input),
                                    );
                                });
                                ui.add_space(8.0);
                                ui.label("Recent Projects:");
                                ui.add_space(8.0);
                                ui.label("(No recent projects)");
                                ui.add_space(16.0);
                                if ui.button("Start with Demo Scene").clicked() {
                                    self.show_welcome = false;
                                }
                            });
                        });
                });
            });
        }

        let requests = std::cell::RefCell::new(Vec::new());
        if !project_blocked {
            crate::project_hub::render_project_dialogs(
                ctx,
                &mut self.project_hub,
                &mut |path| requests.borrow_mut().push(ProjectRequest::Open(path)),
                &mut |name, path, template| {
                    requests
                        .borrow_mut()
                        .push(ProjectRequest::Create(name, path, template));
                },
            );
        }
        self.project_requests.extend(requests.into_inner());

        if self.show_save_as
            && !project_blocked
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.show_save_as = false;
            self.project_error = None;
        }
        if self.show_save_as && !project_blocked {
            egui::Window::new("Save Project As")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label("Project file:");
                    ui.text_edit_singleline(&mut self.save_as_path).on_hover_text(
                        "A new or empty directory copies the project and relative assets. A new filename in the current directory shares its assets.",
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            self.show_save_as = false;
                            self.project_error = None;
                        }
                        if ui.button("Save").clicked() {
                            self.project_requests
                                .push(ProjectRequest::SaveAs(PathBuf::from(
                                    self.save_as_path.trim(),
                                )));
                        }
                    });
                    if let Some(error) = &self.project_error {
                        ui.colored_label(ui.visuals().error_fg_color, error);
                    }
                });
        }
        if !self.show_save_as
            && !project_blocked
            && self.project_error.is_some()
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.project_error = None;
        }
        if let Some(error) = self
            .project_error
            .clone()
            .filter(|_| !project_blocked && !self.show_save_as)
        {
            let mut open = true;
            project_error_window().open(&mut open).show(ctx, |ui| {
                ui.colored_label(ui.visuals().error_fg_color, error);
            });
            if !open {
                self.project_error = None;
            }
        }

        // The about window tells what the editor is and which version it is.
        if self.show_about {
            egui::Window::new("About Kiln")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.heading("Kiln");
                    ui.label("A lightweight game engine for indie developers.");
                    ui.add_space(8.0);
                    ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
                    ui.label("Renderer: wgpu");
                    ui.add_space(8.0);
                    if ui.button("Close").clicked() {
                        self.show_about = false;
                    }
                });
        }

        if !self.show_welcome {
            // Scene pixels render below the dock UI; leave its canvas transparent.
            egui::CentralPanel::default()
                .frame(egui::Frame::none())
                .show(ctx, |ui| {
                    let mut dock_style = egui_dock::Style::from_egui(ui.style());
                    dock_style.tab_bar.bg_fill = egui::Color32::from_gray(36);
                    dock_style.tab_bar.height = 28.0;
                    dock_style.tab.tab_body.bg_fill = egui::Color32::from_gray(43);
                    dock_style.dock_area_padding = Some(egui::Margin::same(0.0));
                    dock_style.tab_bar.hline_color = egui::Color32::from_gray(23);
                    dock_style.separator.color_idle = egui::Color32::from_gray(23);
                    dock_style.separator.width = 1.0;
                    dock_style.separator.color_hovered = egui::Color32::from_rgb(80, 80, 90);
                    dock_style.separator.color_dragged = egui::Color32::from_rgb(100, 100, 110);
                    dock_style.separator.extra = 4.0;

                    let tree = egui_dock::DockArea::new(&mut self.dock_state).style(dock_style);

                    let mut tab_viewer = TabViewer {
                        world: &mut self.world,
                        shell: &mut self.shell,
                        selected_entity: &mut self.selected_entity,
                        rename_input: &mut self.rename_input,
                        role_input: &mut self.role_input,
                        sprite_reference_input: &mut self.sprite_reference_input,
                        is_playing: &mut self.is_playing,
                        graph: &mut self.graph,
                        render_tier: &mut self.render_tier,
                        pass_timings: &pass_timings,
                        profiler_supported,
                        prefab_editor: &mut self.prefab_editor,
                        gameplay_editor: &mut self.gameplay_editor,
                        asset_browser: &mut self.asset_browser,
                        tilemap_editor: &mut self.tilemap_editor,
                        hierarchy_panel: &mut self.hierarchy_panel,
                        camera_state: &mut self.camera,
                        current_project: &mut self.current_project,
                        project_requests: &mut self.project_requests,
                        project_blocked,
                        authoring_flags: &authoring_flags,
                        play: self.play.as_mut(),
                        scenes: &mut self.scenes,
                        entity_textures: &self.entity_textures,
                        entity_roles: &self.entity_roles,
                        console_log: &mut self.console_log,
                        scene_view_rect: &mut self.scene_view_rect,
                        gizmo: &mut self.gizmo,
                        transform_edit: &mut self.transform_edit,
                        scene_camera: &scene_camera,
                        scene_world_size: world,
                        entity_id_to_hecs: &mut self.entity_id_to_hecs,
                        grid_snap_enabled: &mut self.grid_snap_enabled,
                        audio_editor: &mut self.audio_editor,
                        asset_filter: &mut self.asset_filter,
                        asset_rename: &mut self.asset_rename,
                        project_hub: &mut self.project_hub,
                        profiler_panel: &mut self.profiler_panel,
                        vfx_editor: &mut self.vfx_editor,
                        version_control: &mut self.version_control,
                        ui_layout_editor: &mut self.ui_layout_editor,
                        sprite_editor: &mut self.sprite_editor,
                        shader_editor: &mut self.shader_editor,
                        preferences: &mut self.preferences,
                        plugin_manager: &mut self.plugin_manager,
                        physics_editor: &mut self.physics_editor,
                        input_rebind: &mut self.input_rebind,
                        grid_snap_size: &mut self.grid_snap_size,
                        gpu: &*gpu,
                        debugger_panel: &mut self.debugger_panel,
                        build_panel: &mut self.build_panel,
                        anim_editor: &mut self.anim_editor,
                    };
                    tree.show_inside(ui, &mut tab_viewer);
                });
        }

        if let Some(action) = self.lifecycle.pending() {
            let intent = match action {
                ProjectAction::Open(_) => "opening another project",
                ProjectAction::Create { .. } => "creating another project",
                ProjectAction::Exit => "exiting the editor",
            };
            egui::Window::new("Unsaved project changes")
                .id(egui::Id::new("unsaved_project_prompt"))
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(format!("Save your project before {intent}?"));
                    ui.label("Discard continues without saving your changes.");
                    if let Some(error) = self.lifecycle.save_error() {
                        ui.colored_label(egui::Color32::LIGHT_RED, format!("Save failed: {error}"));
                    }
                    ui.horizontal(|ui| {
                        for (label, decision) in [
                            ("Save", SaveDecision::Save),
                            ("Discard", SaveDecision::Discard),
                            ("Cancel", SaveDecision::Cancel),
                        ] {
                            if ui.button(label).clicked() {
                                self.project_requests
                                    .push(ProjectRequest::Resolve(decision));
                            }
                        }
                    });
                });
            if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                self.project_requests
                    .push(ProjectRequest::Resolve(SaveDecision::Cancel));
            }
        }

        if let Some(prompt) = &self.scene_close_prompt {
            let scene_name = self
                .scenes
                .tabs
                .get(prompt.index)
                .map(|tab| tab.scene_id.as_str())
                .unwrap_or("scene");
            egui::Window::new("Unsaved scene changes")
                .id(egui::Id::new("unsaved_scene_close_prompt"))
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(format!(
                        "Save changes to scene `{scene_name}` before closing it?"
                    ));
                    ui.label("Discard restores this scene to its last saved version.");
                    if let Some(error) = &prompt.save_error {
                        ui.colored_label(egui::Color32::LIGHT_RED, format!("Save failed: {error}"));
                    }
                    ui.horizontal(|ui| {
                        for (label, decision) in [
                            ("Save", SaveDecision::Save),
                            ("Discard", SaveDecision::Discard),
                            ("Cancel", SaveDecision::Cancel),
                        ] {
                            if ui.button(label).clicked() {
                                self.project_requests
                                    .push(ProjectRequest::ResolveSceneClose(decision));
                            }
                        }
                    });
                });
            if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                self.project_requests
                    .push(ProjectRequest::ResolveSceneClose(SaveDecision::Cancel));
            }
        }

        if self.pending_recovery.is_some() {
            egui::Window::new("Recover unsaved project changes?")
                .id(egui::Id::new("project_recovery_prompt"))
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Unsaved changes were found for this project.");
                    ui.label("Restore it to continue from your last autosave.");
                    let snapshot = self.pending_recovery.as_ref().map(|p| &p.snapshot);
                    if let Some(Err(error)) = snapshot {
                        ui.colored_label(egui::Color32::LIGHT_RED, error);
                        ui.label("The recovery file is kept until you explicitly discard it.");
                    }
                    if snapshot
                        .and_then(|s| s.as_ref().ok())
                        .is_some_and(|s| s.script.is_some())
                    {
                        ui.label("Your unsaved script text is included.");
                    }
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(
                                snapshot.is_some_and(Result::is_ok),
                                egui::Button::new("Restore"),
                            )
                            .clicked()
                        {
                            self.project_requests
                                .push(ProjectRequest::ResolveRecovery(true));
                        }
                        if ui.button("Discard Recovery").clicked() {
                            self.project_requests
                                .push(ProjectRequest::ResolveRecovery(false));
                        }
                    });
                });
            // Recovery is discarded only by the explicit button, never Escape.
        }

        self.shell.collider_gizmo.finish_frame();
        // A hidden canvas or a release outside its bounds must still end the drag.
        if self.gizmo.drag.is_some()
            && !ctx.input(|input| input.pointer.primary_down())
            && !self
                .project_requests
                .iter()
                .any(|request| matches!(request, ProjectRequest::CancelTransform))
        {
            if let Some(edit) = self.transform_edit.take() {
                edit.commit(&mut self.scenes.history);
            }
            self.gizmo.drag = None;
        }

        use crate::quick_actions::QuickAction;
        let can_save = self.current_project.is_some() && self.play.is_none();
        let can_undo = (self.scenes.history.can_undo() || self.shell.collider_gizmo.is_dragging())
            && self.play.is_none();
        let can_redo = self.scenes.history.can_redo() && self.play.is_none();
        if let Some(action) = self.shell.quick_actions.show(ctx, |action| match action {
            QuickAction::Save => can_save,
            QuickAction::Undo => can_undo,
            QuickAction::Redo => can_redo,
            _ => true,
        }) {
            menu_actions.push(match action {
                QuickAction::OpenProject => MenuAction::OpenProject,
                QuickAction::Save => MenuAction::SaveProject,
                QuickAction::Undo => MenuAction::Undo,
                QuickAction::Redo => MenuAction::Redo,
                QuickAction::Scene => MenuAction::FocusPanel(Tab::SceneView),
                QuickAction::Game => MenuAction::FocusPanel(Tab::GameView),
                QuickAction::Hierarchy => MenuAction::FocusPanel(Tab::Hierarchy),
                QuickAction::Inspector => MenuAction::FocusPanel(Tab::Inspector),
                QuickAction::Assets => MenuAction::FocusPanel(Tab::Assets),
                QuickAction::Console => MenuAction::FocusPanel(Tab::Console),
                QuickAction::Animation => MenuAction::FocusPanel(Tab::AnimationEditor),
                QuickAction::Graph => MenuAction::FocusPanel(Tab::GraphEditor),
                QuickAction::Script => MenuAction::FocusPanel(Tab::ScriptEditor),
                QuickAction::Export => MenuAction::FocusPanel(Tab::BuildPanel),
                QuickAction::Preferences => MenuAction::FocusPanel(Tab::Preferences),
                QuickAction::ResetLayout => MenuAction::ResetLayout,
            });
        }

        // Text fields retain their own editing shortcuts. Scene shortcuts apply
        // after widgets have had a chance to consume keyboard input.
        if !project_blocked
            && !self.shell.quick_actions.open
            && !ctx.wants_keyboard_input()
            && self.play.is_none()
        {
            ctx.input_mut(|input| {
                for (key, action) in [
                    (egui::Key::S, MenuAction::SaveProject),
                    (egui::Key::Z, MenuAction::Undo),
                    (egui::Key::Y, MenuAction::Redo),
                ] {
                    if input.consume_shortcut(&egui::KeyboardShortcut::new(
                        egui::Modifiers::COMMAND,
                        key,
                    )) {
                        menu_actions.push(action);
                    }
                }
            });
        }

        let full_output = ctx.end_pass();
        let paint_jobs = ctx.tessellate(full_output.shapes, full_output.pixels_per_point);
        self.egui_winit
            .handle_platform_output(&gpu.window, full_output.platform_output);

        let screen_descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [size.width, size.height],
            pixels_per_point: full_output.pixels_per_point,
        };

        for (id, image_delta) in &full_output.textures_delta.set {
            gpu.egui_renderer.update_texture(
                gpu.renderer.device(),
                gpu.renderer.queue(),
                *id,
                image_delta,
            );
        }

        gpu.egui_renderer.update_buffers(
            gpu.renderer.device(),
            gpu.renderer.queue(),
            &mut encoder,
            &paint_jobs,
            &screen_descriptor,
        );

        // M28: default 2D frame graph (tier-filtered) with GPU timestamps, then egui.
        let (w, h) = gpu.renderer.size();
        let frame_graph = Frame2dGraph::build(w, h, tier, gpu.renderer.pass_config());
        let compiled = frame_graph.compile().expect("frame graph");
        {
            let profiler = gpu.renderer.profiler_mut();
            execute_passes(
                &compiled,
                &mut encoder,
                &view,
                tier,
                Some(profiler),
                |ctx| match ctx.name {
                    "main" => clear_view(
                        ctx.encoder,
                        ctx.output_view,
                        wgpu::Color {
                            r: 0.01,
                            g: 0.01,
                            b: 0.01,
                            a: 1.0,
                        },
                    ),
                    _ => {
                        let _ = ctx.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: Some(ctx.name),
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: ctx.output_view,
                                resolve_target: None,
                                ops: wgpu::Operations {
                                    load: wgpu::LoadOp::Load,
                                    store: wgpu::StoreOp::Store,
                                },
                            })],
                            depth_stencil_attachment: None,
                            timestamp_writes: None,
                            occlusion_query_set: None,
                        });
                    }
                },
            );
        }

        // Render the scene view with the engine's sprite renderer.
        //
        // The scene is drawn into the scene-view panel: the panel's rectangle
        // becomes a viewport, the world is projected with the same camera the
        // player uses, and the HUD is drawn on top in screen space. The
        // engine owns every pixel of the panel, so the editor shows what the
        // player shows.
        if let Some(panel) = self.scene_view_rect {
            let viewport =
                scene_view::camera_viewport(panel, full_output.pixels_per_point, &scene_camera);
            if !viewport.is_empty() {
                let queue = gpu.renderer.queue();
                let origin_x = viewport.x;
                let origin_y = viewport.y;

                if let Some(project) = &self.current_project {
                    let previous = gpu
                        .scene_view_sprite_renderer
                        .material_error()
                        .map(str::to_owned);
                    if let Err(error) = pollster::block_on(
                        gpu.scene_view_sprite_renderer.prepare_project_materials(
                            gpu.renderer.device(),
                            project,
                            |p| gpu.scene_textures.get(p).map(|t| t.id),
                        ),
                    ) {
                        if previous.as_ref() != Some(&error) {
                            log::warn!("{error}");
                        }
                    }
                }
                // Queue the world: background, grid, tilemaps, sprites.
                gpu.scene_view_sprite_renderer.begin_frame();
                gpu.scene_view_sprite_renderer.push(scene_view::background(
                    world.0,
                    world.1,
                    BACKGROUND_COLOR,
                ));
                if self.shell.grid && !self.is_playing {
                    for line in scene_view::grid_lines(world.0, world.1, GRID_SPACING, GRID_COLOR) {
                        gpu.scene_view_sprite_renderer.push(line);
                    }
                }
                let camera = &scene_camera;
                let view_bounds = camera.view_bounds();
                let _ = kiln_runtime::update_global_transforms(&mut self.world);
                let draws = crate::cutscene_preview::collect(
                    &mut self.world,
                    (!self.is_playing && self.anim_editor.cutscene.scene_preview).then_some((
                        &self.anim_editor.cutscene.draft,
                        self.anim_editor.cutscene.time,
                    )),
                    |draw_world| {
                        kiln_runtime::visual::collect_scene_draws_filtered_mode(
                            draw_world,
                            view_bounds,
                            |name| gpu.scene_view_sprite_renderer.material_id(name),
                            |source| {
                                self.is_playing
                                    || !source
                                        .and_then(|id| authoring_flags.get(id))
                                        .is_some_and(|f| f.hidden)
                            },
                            self.is_playing,
                        )
                    },
                );
                for (texture, instance) in draws {
                    gpu.scene_view_sprite_renderer
                        .push_textured(texture, instance);
                }

                // Determine render target: post framebuffer if available, else main view.
                let (scene_target_view, use_post) =
                    if let Some(fb) = gpu.scene_view_post_framebuffer.as_ref() {
                        (fb.color_view(), true)
                    } else {
                        (&view, false)
                    };

                // Render scene to target (post framebuffer or main view).
                {
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("scene_view_pass"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: scene_target_view,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: if use_post {
                                    wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)
                                } else {
                                    wgpu::LoadOp::Load
                                },
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                    });
                    pass.set_viewport(
                        origin_x as f32,
                        origin_y as f32,
                        viewport.width as f32,
                        viewport.height as f32,
                        0.0,
                        1.0,
                    );
                    pass.set_scissor_rect(origin_x, origin_y, viewport.width, viewport.height);
                    gpu.scene_view_sprite_renderer.flush(
                        &mut pass,
                        camera,
                        queue,
                        gpu.renderer.device(),
                    );
                }

                // Apply post-processing if available.
                if use_post {
                    if let Some(pipeline) = gpu.scene_view_post_pipeline.as_mut() {
                        if let Some(fb) = gpu.scene_view_post_framebuffer.as_ref() {
                            pipeline.apply(
                                gpu.renderer.device(),
                                gpu.renderer.queue(),
                                &mut encoder,
                                fb,
                                &view,
                            );
                        }
                    }
                }

                // Render HUD overlay on top.
                gpu.scene_view_overlay_renderer.begin_frame();
                if let Some(play) = &self.play {
                    let ui_runtime = play.slice.host_ui();
                    let ui_viewport = kiln_ui::authored::UiViewport::new(
                        [0.0, 0.0, viewport.width as f32, viewport.height as f32],
                        ui_runtime.document().reference_size,
                    );
                    for quad in
                        ui_runtime.draw_with_images(&gpu.ui_fonts, &gpu.ui_images, ui_viewport)
                    {
                        gpu.scene_view_overlay_renderer
                            .push_textured(quad.texture, quad.instance);
                    }
                    let text = kiln_ui::TextRenderer::new();
                    let mut lines = if ui_runtime.document().screens.is_empty() {
                        play.slice.hud_lines()
                    } else {
                        Vec::new()
                    };
                    if let Some(error) = &play.error {
                        lines.push(format!("ERROR: {error}"));
                    }
                    for (index, line) in lines.iter().enumerate() {
                        let y = 16.0 + index as f32 * 20.0;
                        let color = if line.starts_with("ERROR:") {
                            [1.0, 0.35, 0.35, 1.0]
                        } else {
                            [1.0, 1.0, 1.0, 1.0]
                        };
                        let quads = text.render(line, 16.0, y, 16.0, color);
                        for quad in quads {
                            gpu.scene_view_overlay_renderer.push(quad);
                        }
                    }
                }

                let overlay_camera = scene_view::overlay_camera(ViewportRect {
                    x: origin_x,
                    y: origin_y,
                    width: viewport.width,
                    height: viewport.height,
                });
                {
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("scene_view_overlay_pass"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &view,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Load,
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                    });
                    pass.set_viewport(
                        origin_x as f32,
                        origin_y as f32,
                        viewport.width as f32,
                        viewport.height as f32,
                        0.0,
                        1.0,
                    );
                    pass.set_scissor_rect(origin_x, origin_y, viewport.width, viewport.height);
                    gpu.scene_view_overlay_renderer.flush(
                        &mut pass,
                        &overlay_camera,
                        queue,
                        gpu.renderer.device(),
                    );
                }
            }
        }

        let egui_begin = gpu.renderer.profiler_mut().begin_pass(&mut encoder, "egui");
        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            let mut pass = pass.forget_lifetime();
            gpu.egui_renderer
                .render(&mut pass, &paint_jobs, &screen_descriptor);
            drop(pass);
        }
        gpu.renderer
            .profiler_mut()
            .end_pass(&mut encoder, egui_begin);
        gpu.renderer.profiler_mut().resolve(&mut encoder);

        gpu.renderer.queue().submit([encoder.finish()]);
        gpu.window.pre_present_notify();
        frame.present();
        // Free egui handles only after commands referencing them were submitted.
        for id in &full_output.textures_delta.free {
            gpu.egui_renderer.free_texture(id);
        }

        // Execute menu actions after UI pass (borrows are released)
        for action in menu_actions {
            match action {
                MenuAction::Align(alignment) => {
                    if let Some(scene_id) = self.scenes.active_id().map(str::to_owned) {
                        let command = crate::entity_command::EntityCommand {
                            scene_id,
                            edit: crate::entity_command::EntityEdit::Align {
                                entity_ids: self.hierarchy_panel.selected_ids.clone(),
                                alignment,
                            },
                        };
                        if let Err(error) = self.apply_entity_command(command) {
                            self.project_error = Some(error);
                        }
                    }
                }
                MenuAction::CopyEntities => {
                    let result = self
                        .current_project
                        .as_ref()
                        .ok_or("No project loaded".to_string())
                        .and_then(|project| {
                            crate::entity_clipboard::copy(
                                project,
                                &self.scene_from_world(),
                                &self.hierarchy_panel.selected_ids,
                            )
                        });
                    match result {
                        Ok(text) => {
                            self.egui_winit.set_clipboard_text(text.clone());
                            self.shell.entity_clipboard = Some(text);
                        }
                        Err(error) => self.project_error = Some(error),
                    }
                }
                MenuAction::PasteEntities => {
                    if let (Some(scene_id), Some(document)) = (
                        self.scenes.active_id().map(str::to_owned),
                        self.shell.entity_clipboard.clone(),
                    ) {
                        let command = crate::entity_command::EntityCommand {
                            scene_id,
                            edit: crate::entity_command::EntityEdit::Paste { document },
                        };
                        if let Err(error) = self.apply_entity_command(command) {
                            self.project_error = Some(error);
                        }
                    }
                }
                MenuAction::FocusPanel(tab) => {
                    if let Some(location) = self.dock_state.find_tab(&tab) {
                        self.dock_state.set_active_tab(location);
                    } else {
                        self.dock_state.push_to_focused_leaf(tab);
                    }
                    self.show_welcome = false;
                }
                MenuAction::ResetLayout => self.dock_state = default_dock_layout(),
                MenuAction::Exit => self
                    .project_requests
                    .push(ProjectRequest::Leave(ProjectAction::Exit)),
                MenuAction::NewProject => self.begin_new_project(),
                MenuAction::OpenProject => {
                    self.show_welcome = false;
                    self.project_hub.show_open_project_dialog = true;
                    self.project_hub.open_project_path = self.project_path_input.clone();
                }
                MenuAction::SaveProject => {
                    if let Err(e) = self.save_project() {
                        self.project_error = Some(e);
                    }
                }
                MenuAction::SaveProjectAs => {
                    self.project_error = None;
                    self.save_as_path = self
                        .project_path
                        .as_ref()
                        .map(|path| path.with_file_name("kiln-copy.toml"))
                        .unwrap_or_else(|| PathBuf::from("kiln-copy.toml"))
                        .to_string_lossy()
                        .into_owned();
                    self.show_save_as = true;
                }
                MenuAction::SaveScene => {
                    if let Err(e) = self.save_scene() {
                        self.project_error = Some(e);
                    }
                }
                MenuAction::LoadScene => {
                    if let Err(e) = self.load_scene() {
                        self.project_error = Some(e);
                    }
                }
                MenuAction::Undo => {
                    if let Err(e) = self.undo() {
                        self.console_log.push(format!("[INFO] {e}"));
                    }
                }
                MenuAction::Redo => {
                    if let Err(e) = self.redo() {
                        self.console_log.push(format!("[INFO] {e}"));
                    }
                }
                MenuAction::ExportProject => {
                    self.export_project();
                }
                MenuAction::PackageProject => {
                    self.package_project();
                }
                MenuAction::OpenDocs => {
                    self.open_docs();
                }
                MenuAction::About => {
                    self.show_about = true;
                }
            }
        }

        // Save and load the running game, like the standalone player does.
        if self.play.is_some() {
            let ctx = self.egui_winit.egui_ctx();
            ctx.input(|i| {
                if i.key_pressed(egui::Key::F5) {
                    save_requested = true;
                }
                if i.key_pressed(egui::Key::F9) {
                    load_requested = true;
                }
            });
        }
        if save_requested {
            self.save_game();
        }
        if load_requested {
            self.load_game();
        }

        // Handle the open-project request from the welcome screen.
        if std::mem::take(&mut self.open_project_requested) {
            let path = PathBuf::from(self.project_path_input.trim());
            self.project_requests.push(ProjectRequest::Open(path));
        }

        // Handle the play/pause request from the scene toolbar.
        if std::mem::take(&mut self.play_toggle_requested) {
            if self.is_playing {
                self.is_playing = false;
                self.stop_play();
            } else {
                // Playing needs a project with a scripted scene.
                match self.start_play() {
                    Ok(()) => self.is_playing = true,
                    Err(message) => {
                        self.project_error = Some(message.clone());
                        log::error!("Could not start Play: {message}");
                        self.console_log.push(format!("[ERROR] {message}"));
                    }
                }
            }
        }

        // Handle scene save/load requests
        if std::mem::take(&mut self.scene_save_requested) {
            if let Err(e) = self.save_scene() {
                self.project_error = Some(e);
            }
        }
        if std::mem::take(&mut self.scene_load_requested) {
            if let Err(e) = self.load_scene() {
                self.project_error = Some(e);
            }
        }

        // Standalone function for status bar (no self borrow issues)
        fn show_status_bar(
            ctx: &egui::Context,
            entity_count: u32,
            tier: kiln_render::RenderTier,
            is_playing: bool,
            project_dirty: bool,
            render_warning: Option<String>,
        ) {
            egui::TopBottomPanel::bottom("status_bar")
                .exact_height(22.0)
                .frame(
                    egui::Frame::none()
                        .fill(egui::Color32::from_gray(36))
                        .inner_margin(egui::Margin::symmetric(10.0, 2.0)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let (status, color) = if is_playing {
                            ("Playing", egui::Color32::from_rgb(111, 204, 155))
                        } else if project_dirty {
                            ("Unsaved changes", egui::Color32::from_rgb(236, 187, 105))
                        } else {
                            ("All changes saved", egui::Color32::from_rgb(152, 166, 184))
                        };
                        ui.colored_label(color, status);
                        if let Some(warning) = &render_warning {
                            ui.colored_label(egui::Color32::LIGHT_RED, warning);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.weak(format!(
                                "{} · {} entities · {:?}",
                                if is_playing { "Play mode" } else { "Edit mode" },
                                entity_count,
                                tier
                            ));
                        });
                    });
                });
        }
    }
}
