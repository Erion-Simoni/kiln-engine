//! Tools dock panel rendering.
use super::*;
impl TabViewer<'_> {
    pub(super) fn panel_ui_designer(&mut self, ui: &mut egui::Ui) {
        if self.editing_locked() {
            ui.disable();
        }
        if let Some(project) = self.current_project.as_mut() {
            let fonts = project.ui.fonts.len();
            let images = project.ui.images.len();
            self.ui_layout_editor
                .render(ui, project, self.asset_browser.root());
            if fonts != project.ui.fonts.len() || images != project.ui.images.len() {
                if let Some(root) = self.asset_browser.root().map(Path::to_path_buf) {
                    self.asset_browser.scan(&root);
                }
            }
        } else {
            ui.label("Open a project to author saved UI screens.");
        }
    }
    pub(super) fn panel_prefab_editor(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.heading("Prefab Editor");
            ui.add_space(8.0);

            // Toolbar
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);

                if ui.button("Create Prefab from Selection").clicked() {
                    self.create_prefab_from_selection();
                }

                ui.separator();

                if ui.button("Instantiate Prefab").clicked() {
                    self.instantiate_selected_prefab();
                }

                if ui.button("Undo Prefab Apply").clicked() {
                    self.project_requests.push(ProjectRequest::UndoPrefabApply);
                }
                if ui.button("Redo Prefab Apply").clicked() {
                    self.project_requests.push(ProjectRequest::RedoPrefabApply);
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!(
                        "Prefabs: {}",
                        self.prefab_editor.state.prefab_list().len()
                    ));
                });
            });

            ui.add_space(8.0);

            ui.add_space(8.0);

            // Render the prefab editor panel (list + override editor).
            // Returns true if overrides were applied, in which case we
            // update all ECS instances to match the edited prefab.
            let applied = self.prefab_editor.render(ui);
            if applied {
                let prefabs = self.prefab_editor.state.prefabs().clone();
                let result = self
                    .current_project
                    .as_ref()
                    .ok_or("No project loaded".to_owned())
                    .and_then(|project| {
                        let mut staged = project.clone();
                        staged.prefabs = prefabs.clone();
                        let mut counts = Vec::new();
                        for prefab in prefabs.values() {
                            let count =
                                crate::editing::propagate_prefab_in_scenes(&mut staged, prefab)?;
                            counts.push((prefab.clone(), count));
                        }
                        Ok((staged, counts))
                    });
                match result {
                    Ok((staged, counts)) => {
                        *self.current_project = Some(staged);
                        for (prefab, saved) in counts {
                            let updated =
                                crate::editing::update_prefab_instances(self.world, &prefab);
                            if updated > 0 || saved > 0 {
                                self.log(&format!(
                                    "[INFO] Updated {} live and {} saved instances of prefab '{}'",
                                    updated, saved, prefab.name
                                ));
                            }
                        }
                    }
                    Err(error) => {
                        if let Some(project) = self.current_project.as_ref() {
                            self.prefab_editor
                                .state
                                .replace_prefabs(project.prefabs.clone());
                        }
                        self.log(&format!("[ERROR] Prefab propagation refused: {error}"));
                    }
                }
            } else if let Some(project) = self.current_project.as_mut() {
                project.prefabs = self.prefab_editor.state.prefabs().clone();
            }
        });
    }
    pub(super) fn panel_profiler_panel(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            let gpu = self.gpu;
            self.profiler_panel.update(gpu.renderer.profiler());
            self.profiler_panel.render(ui, gpu.renderer.profiler());
        });
    }
    pub(super) fn panel_vfx_editor(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            if self.editing_locked() {
                ui.disable();
            }
            if let Some(entity) = *self.selected_entity {
                if let Some(authored) = self.authored_entity(entity) {
                    let mut effect = authored
                        .components
                        .iter()
                        .find_map(|component| match component {
                            kiln_core::Component::Particles { effect } => Some(effect.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    let attached = authored.components.iter().any(|component| {
                        matches!(component, kiln_core::Component::Particles { .. })
                    });
                    let changed = self.vfx_editor.render_effect(ui, &authored.id, &mut effect);
                    if changed || (!attached && ui.button("Attach Effect to Entity").clicked()) {
                        self.queue_component(
                            entity,
                            ComponentEdit::SetVisual(kiln_core::Component::Particles { effect }),
                        );
                    }
                }
            } else {
                ui.label("Select a scene entity to author a saved particle effect.");
            }
        });
    }
    pub(super) fn panel_audio_editor(&mut self, ui: &mut egui::Ui) {
        if self.editing_locked() {
            ui.disable();
        }
        if let Some(project) = self.current_project.as_mut() {
            let before = project.audio_assets.len();
            self.audio_editor
                .render(ui, project, self.asset_browser.root());
            if before != project.audio_assets.len() {
                if let Some(root) = self.asset_browser.root().map(Path::to_path_buf) {
                    self.asset_browser.scan(&root);
                }
            }
        } else {
            ui.label("Open a project to author audio.");
        }
    }
    pub(super) fn panel_physics_editor(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            self.physics_editor.render(ui);
        });
    }
    pub(super) fn panel_shader_editor(&mut self, ui: &mut egui::Ui) {
        if self.editing_locked() {
            ui.disable();
        }
        ui.vertical(|ui| {
            if let Some(project) = self.current_project.as_mut() {
                let before = serde_json::to_value((&project.shaders, &project.materials)).ok();
                crate::shader_editor::render_shader_editor(ui, self.shader_editor, project);
                if before != serde_json::to_value((&project.shaders, &project.materials)).ok() {
                    self.project_requests.push(ProjectRequest::RefreshVisuals);
                }
                if let Some(error) = self.gpu.scene_view_sprite_renderer.material_error() {
                    ui.colored_label(egui::Color32::RED, error);
                }
            } else {
                ui.heading("Shader Editor");
                ui.add_space(8.0);
                ui.label("Open a project to edit shaders.");
            }
        });
    }
    pub(super) fn panel_preferences(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            self.preferences.render(ui);
        });
    }
    pub(super) fn panel_plugin_manager_panel(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            let mut context = kiln_plugin_api::PluginContext {
                project: self.current_project.clone(),
                ui: None,
                world: None,
                slice_session: None,
                config: Default::default(),
                project_root: std::env::current_dir().unwrap_or_default(),
                temp_dir: std::env::temp_dir(),
            };
            self.plugin_manager.render(ui, &mut context);
        });
    }
    pub(super) fn panel_version_control(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            self.version_control.render(ui);
        });
    }
    pub(super) fn panel_input_rebind(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            if let Some(project) = self.current_project.as_mut() {
                self.input_rebind.render(ui, project);
            } else {
                ui.heading("Input Rebinding");
                ui.add_space(8.0);
                ui.label("Open a project to rebind inputs.");
            }
        });
    }
    pub(super) fn panel_sprite_editor(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            if self.editing_locked() {
                ui.disable();
            }
            if let Some(project) = self.current_project.as_mut() {
                let before = project.scenes.clone();
                let resources = serde_json::to_value(&project.animation_clips).ok();
                self.sprite_editor
                    .render_with_root(ui, project, self.asset_browser.root());
                let changed = serde_json::to_value(&before).ok()
                    != serde_json::to_value(&project.scenes).ok();
                if changed {
                    for (id, scene) in before {
                        if serde_json::to_value(&scene).ok()
                            != project
                                .scenes
                                .get(&id)
                                .and_then(|scene| serde_json::to_value(scene).ok())
                        {
                            self.scenes.record_external_edit(scene);
                        }
                    }
                }
                let atlas_built = self.sprite_editor.atlas.take_built();
                if changed
                    || atlas_built
                    || resources != serde_json::to_value(&project.animation_clips).ok()
                {
                    self.project_requests.push(ProjectRequest::RefreshVisuals);
                }
            } else {
                ui.heading("Sprite Editor");
                ui.add_space(8.0);
                ui.label("Open a project to edit sprites.");
            }
        });
    }
}
