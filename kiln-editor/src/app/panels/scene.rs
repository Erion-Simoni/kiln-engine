//! Scene dock panel rendering.
use super::*;
impl TabViewer<'_> {
    pub(super) fn panel_scene_view(&mut self, ui: &mut egui::Ui, tab: &mut Tab) {
        if self.anim_editor.cutscene.scene_preview && !*self.is_playing {
            ui.horizontal(|ui| {
                ui.label("Cutscene preview · scene poses are unchanged");
                if ui.button("Stop Scene Preview").clicked() {
                    self.anim_editor.cutscene.scene_preview = false;
                }
            });
        }
        if matches!(tab, Tab::GameView) {
            self.shell.set_preview(false);
        }
        if self.shell.preview_3d && matches!(tab, Tab::SceneView) && !*self.is_playing {
            ui.horizontal(|ui| {
                ui.toggle_value(&mut self.shell.gizmos, "Gizmos");
                ui.toggle_value(&mut self.shell.grid, "Grid");
                ui.weak("3D preview · 2D project unchanged");
            });
            self.shell
                .preview
                .viewport(ui, self.shell.grid, self.shell.gizmos);
            return;
        }
        ui.horizontal(|ui| {
                    ui.toggle_value(&mut self.shell.gizmos, "Gizmos");
                    ui.toggle_value(&mut self.shell.grid, "Grid");
                    if ui
                        .add_enabled(!self.editing_locked(), egui::Button::new("+ Entity"))
                        .clicked()
                    {
                        self.add_entity();
                    }
                    ui.checkbox(&mut self.physics_editor.show_scene_colliders, "Colliders");
                    if matches!(tab, Tab::SceneView) {
                        let enabled = !self.editing_locked() && !self.project_blocked && !self.anim_editor.cutscene.scene_preview;
                        if ui.add_enabled(enabled, egui::SelectableLabel::new(self.shell.edit_colliders, "Edit Collider")).clicked() {
                            self.finish_transform_edit();
                            self.shell.edit_colliders = !self.shell.edit_colliders;
                            self.shell.collider_gizmo.cancel();
                            if self.shell.edit_colliders {
                                self.shell.gizmos = true;
                                self.physics_editor.show_scene_colliders = true;
                            }
                        }
                    }
                    if ui.button("Frame (F)").clicked()
                        || (ui.input(|i| i.key_pressed(egui::Key::F))
                            && !ui.ctx().wants_keyboard_input())
                    {
                        self.frame_selection();
                    }
                    if *self.is_playing {
                        ui.menu_button("Play", |ui| {
                            if ui.button("Restart").on_hover_text("Restart from saved scripts. Save or revert source edits first; compile errors keep the current run.").clicked() {
                                self.project_requests.push(ProjectRequest::RestartPlay);
                                ui.close_menu();
                            }
                            if ui
                                .add_enabled(
                                    self.play.as_ref().is_some_and(|p| p.clock.paused()),
                                    egui::Button::new("Apply Runtime Transforms and Stop"),
                                )
                                .clicked()
                            {
                                self.project_requests
                                    .push(ProjectRequest::ApplyPlayTransforms);
                                ui.close_menu();
                            }
                        });
                    } else if ui.button("Play Project Start").clicked() {
                        self.project_requests.push(ProjectRequest::PlayProject);
                    }
                });

        // Requests apply next frame, after dock UI borrows are released.
        if self.current_project.is_some() {
            ui.add_space(4.0);
            ui.add_enabled_ui(!self.editing_locked(), |ui| {
                ui.horizontal(|ui| {
                    if ui.button("+").on_hover_text("Create scene").clicked() {
                        self.project_requests
                            .push(ProjectRequest::Scene(SceneAction::Create));
                    }
                    ui.menu_button("Scenes", |ui| {
                        if let Some(project) = self.current_project.as_ref() {
                            let mut ids: Vec<_> = project.scenes.keys().collect();
                            ids.sort();
                            for id in ids {
                                if ui.button(id).clicked() {
                                    self.project_requests
                                        .push(ProjectRequest::Scene(SceneAction::Open(id.clone())));
                                    ui.close_menu();
                                }
                            }
                        }
                    });
                    if ui.button("Duplicate Scene").clicked() {
                        self.project_requests
                            .push(ProjectRequest::Scene(SceneAction::Duplicate));
                    }
                    for (index, tab) in self.scenes.tabs.iter().enumerate() {
                        let response = ui
                            .selectable_label(
                                self.scenes.active == Some(index),
                                format!("{}{}", if tab.dirty { "*" } else { "" }, tab.scene_id),
                            )
                            .on_hover_text("Click to switch; right-click to close a saved tab");
                        if response.clicked() {
                            self.project_requests
                                .push(ProjectRequest::Scene(SceneAction::Switch(index)));
                        }
                        if response.secondary_clicked() {
                            self.project_requests
                                .push(ProjectRequest::Scene(SceneAction::Close(index)));
                        }
                    }
                });
            });
        }

        let rect = ui
            .available_rect_before_wrap()
            .intersect(ui.clip_rect())
            .intersect(ui.ctx().screen_rect());

        // The engine draws the scene here, so the panel must not
        // paint over it. The rectangle is handed to the render
        // loop, which converts it to pixels and draws the scene
        // with the engine's sprite renderer.
        *self.scene_view_rect = Some(rect);
        if !self.shell.gizmos || !self.physics_editor.show_scene_colliders {
            self.shell.edit_colliders = false;
        }
        if self.shell.edit_colliders {
            if matches!(tab, Tab::SceneView) {
                self.collider_canvas(ui, rect);
            }
        } else {
            self.translation_canvas(ui, rect);
        }
        ui.painter().with_clip_rect(rect).text(
            rect.right_top() + egui::vec2(-10.0, 8.0),
            egui::Align2::RIGHT_TOP,
            "2D · Orthographic",
            egui::FontId::proportional(11.0),
            egui::Color32::from_gray(154),
        );
        if self.physics_editor.show_scene_colliders {
            let ppp = ui.ctx().pixels_per_point();
            let viewport = scene_view::camera_viewport(rect, ppp, self.scene_camera);
            let canvas = egui::Rect::from_min_size(
                egui::pos2(viewport.x as f32 / ppp, viewport.y as f32 / ppp),
                egui::vec2(viewport.width as f32 / ppp, viewport.height as f32 / ppp),
            );
            let painter = ui.painter().with_clip_rect(canvas);
            for (source, collider, pose) in self
                .world
                .world_ref()
                .query::<(
                    Option<&SourceId>,
                    &kiln_runtime::world::Collider2D,
                    &kiln_runtime::GlobalTransform,
                )>()
                .iter()
            {
                if !*self.is_playing
                    && source
                        .and_then(|id| self.authoring_flags.get(&id.0))
                        .is_some_and(|f| f.hidden)
                {
                    continue;
                }
                let shape = if matches!(tab, Tab::SceneView) {
                    source
                        .and_then(|id| {
                            self.scenes
                                .active_id()
                                .and_then(|scene| self.shell.collider_gizmo.preview(scene, &id.0))
                        })
                        .unwrap_or(collider.shape)
                } else {
                    collider.shape
                };
                let points: Vec<_> = crate::physics_inspector::collider_outline(pose.0, shape)
                    .into_iter()
                    .filter_map(|point| {
                        self.scene_camera.world_to_screen(
                            point,
                            [canvas.left(), canvas.top(), canvas.width(), canvas.height()],
                        )
                    })
                    .map(|point| egui::pos2(point[0], point[1]))
                    .collect();
                let color = if collider.is_sensor {
                    egui::Color32::YELLOW
                } else {
                    egui::Color32::LIGHT_GREEN
                };
                painter.add(egui::Shape::line(points, egui::Stroke::new(1.5_f32, color)));
            }
        }

        // Draw gizmo mode indicator in the top-left of the scene view
        if self.shell.gizmos
            && !self.shell.edit_colliders
            && !self.anim_editor.cutscene.scene_preview
            && self.gizmo.mode != GizmoMode::None
            && !self.selected_flags().hidden
            && !self.selected_flags().locked
        {
            if let Some(entity) = self.selected_entity {
                let gizmo_color = match self.gizmo.mode {
                    GizmoMode::Translate => egui::Color32::from_rgb(255, 0, 0),
                    GizmoMode::Rotate => egui::Color32::from_rgb(0, 255, 0),
                    GizmoMode::Scale => egui::Color32::from_rgb(0, 0, 255),
                    GizmoMode::None => egui::Color32::from_rgb(128, 128, 128),
                };
                if let Ok(transform) = self
                    .world
                    .world_ref()
                    .get::<&kiln_runtime::GlobalTransform>(*entity)
                {
                    let ppp = ui.ctx().pixels_per_point();
                    let viewport = scene_view::camera_viewport(rect, ppp, self.scene_camera);
                    if let Some(units) =
                        scene_view::units_per_point(viewport, ppp, self.scene_camera)
                    {
                        let canvas = egui::Rect::from_min_size(
                            egui::pos2(viewport.x as f32 / ppp, viewport.y as f32 / ppp),
                            egui::vec2(viewport.width as f32 / ppp, viewport.height as f32 / ppp),
                        );
                        let center = egui::pos2(
                            canvas.left()
                                + (transform.position.x - self.scene_camera.position[0]) / units[0],
                            canvas.bottom()
                                - (transform.position.y - self.scene_camera.position[1]) / units[1],
                        );
                        match self.gizmo.mode {
                            GizmoMode::Translate => {
                                let handles = translation_handles(
                                    self.shell.gizmo_space,
                                    transform.rotation,
                                    center,
                                    units,
                                );
                                ui.painter().line_segment(
                                    [center, handles[0]],
                                    egui::Stroke::new(
                                        2.0_f32,
                                        egui::Color32::from_rgb(255, 80, 80),
                                    ),
                                );
                                ui.painter().line_segment(
                                    [center, handles[1]],
                                    egui::Stroke::new(
                                        2.0_f32,
                                        egui::Color32::from_rgb(80, 255, 100),
                                    ),
                                );
                            }
                            GizmoMode::Rotate => {
                                ui.painter().circle_stroke(
                                    center,
                                    38.0,
                                    egui::Stroke::new(2.0_f32, gizmo_color),
                                );
                            }
                            GizmoMode::Scale => {
                                let handle = center + egui::vec2(54.0, 0.0);
                                ui.painter().line_segment(
                                    [center, handle],
                                    egui::Stroke::new(2.0_f32, gizmo_color),
                                );
                                ui.painter().rect_filled(
                                    egui::Rect::from_center_size(handle, egui::vec2(12.0, 12.0)),
                                    2.0,
                                    gizmo_color,
                                );
                            }
                            GizmoMode::None => {}
                        }
                    }
                }
            }
        }

        // The grid is drawn by the engine as world-space quads, so
        // it lines up with the world instead of the panel.

        // The sprites and the HUD are drawn by the engine too, so
        // the editor shows the same pixels the player shows. The
        // panel itself draws nothing over the canvas.
    }
    pub(super) fn panel_scene_editor(&mut self, ui: &mut egui::Ui) {
        let settings_before = self.current_project.as_ref().and_then(|project| {
            let id = self.scenes.active_id()?;
            Some((
                project.scenes.get(id)?.clone(),
                project.cameras.get(id).cloned(),
            ))
        });
        let nested_error_id = ui.id().with((
            "nested_scene_error",
            self.asset_browser.root(),
            self.scenes.active_id(),
        ));
        let locked = self.editing_locked() || self.project_blocked;
        ui.add_enabled_ui(!locked, |ui| {
            ui.vertical(|ui| {
                ui.heading("Scene Editor");
                ui.add_space(8.0);

                // Toolbar
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);

                    if ui.button("Create New Scene").clicked() {
                        self.create_scene();
                    }

                    ui.separator();

                    ui.menu_button("Add Nested Scene", |ui| {
                        let mut candidates: Vec<_> = self
                            .current_project
                            .as_ref()
                            .map(|project| {
                                project
                                    .scenes
                                    .keys()
                                    .filter(|id| Some(id.as_str()) != self.scenes.active_id())
                                    .cloned()
                                    .collect()
                            })
                            .unwrap_or_default();
                        candidates.sort();
                        if candidates.is_empty() {
                            ui.label("Create another scene first.");
                        }
                        for child_id in candidates {
                            if ui.button(&child_id).clicked() {
                                match self.nest_scene(&child_id) {
                                    Ok(()) => {
                                        ui.data_mut(|data| data.remove::<String>(nested_error_id));
                                    }
                                    Err(error) => {
                                        log::warn!("Nested scene rejected: {error}");
                                        self.log(&format!("[ERROR] {error}"));
                                        ui.data_mut(|data| {
                                            data.insert_temp(nested_error_id, error)
                                        });
                                    }
                                }
                                ui.close_menu();
                            }
                        }
                    });
                });

                if let Some(error) = ui.data(|data| data.get_temp::<String>(nested_error_id)) {
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(egui::Color32::LIGHT_RED, error);
                        if ui.small_button("Dismiss").clicked() {
                            ui.data_mut(|data| data.remove::<String>(nested_error_id));
                        }
                    });
                }

                let locked = self.editing_locked();
                let scene_id = self.scenes.active_id().map(str::to_owned);
                if let (Some(project), Some(id)) = (self.current_project.as_mut(), scene_id) {
                    if let Some(scene) = project.scenes.get_mut(&id) {
                        ui.add_enabled_ui(!locked, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Scene name");
                                ui.text_edit_singleline(&mut scene.name);
                            });
                            let mut path = scene.script.clone().unwrap_or_default();
                            ui.horizontal(|ui| {
                                ui.label("Gameplay script");
                                if ui.text_edit_singleline(&mut path).changed() {
                                    scene.script =
                                        (!path.trim().is_empty()).then(|| path.trim().to_string());
                                }
                            });
                        });
                    }
                    let mut settings = project.cameras.get(&id).cloned().unwrap_or_default();
                    let mut ids: Vec<_> = project
                        .scenes
                        .get(&id)
                        .map(|scene| {
                            scene
                                .entities
                                .iter()
                                .map(|entity| entity.id.clone())
                                .collect()
                        })
                        .unwrap_or_default();
                    ids.sort();
                    ui.collapsing("Gameplay Camera", |ui| {
                        ui.add_enabled_ui(!locked, |ui| {
                            if crate::physics_inspector::camera_ui(
                                ui,
                                &mut settings,
                                &ids,
                                [project.window.width as f32, project.window.height as f32],
                            ) && settings.validate().is_ok()
                            {
                                project.cameras.insert(id, settings);
                            }
                        });
                    });
                }

                ui.add_space(8.0);

                // Scene composition info
                egui::Frame::none()
                    .fill(egui::Color32::from_gray(38))
                    .rounding(4.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.strong("Nested Scenes");
                        ui.add_space(8.0);

                        let active_id = self.scenes.active_id().map(str::to_owned);
                        if let (Some(project), Some(parent_id)) =
                            (self.current_project.as_mut(), active_id)
                        {
                            let nested = project
                                .scenes
                                .get(&parent_id)
                                .map(|scene| scene.nested_scenes.clone())
                                .unwrap_or_default();
                            if nested.is_empty() {
                                ui.label(
                                    "No nested scenes. Use Add Nested Scene to compose scenes.",
                                );
                            }
                            for link in nested {
                                let name = project
                                    .scenes
                                    .get(&link.scene_id)
                                    .map(|scene| scene.name.as_str())
                                    .unwrap_or("Missing scene");
                                let mut offset = [link.offset.x, link.offset.y];
                                let mut additive = link.additive;
                                let mut remove = false;
                                let mut changed = false;
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(format!("{} ({})", name, link.scene_id));
                                    changed |= ui
                                        .add(egui::DragValue::new(&mut offset[0]).prefix("X "))
                                        .changed();
                                    changed |= ui
                                        .add(egui::DragValue::new(&mut offset[1]).prefix("Y "))
                                        .changed();
                                    changed |= ui.checkbox(&mut additive, "Additive").changed();
                                    remove = ui.small_button("Remove").clicked();
                                });
                                if changed {
                                    if let Err(error) = crate::editing::configure_nested_scene(
                                        project,
                                        &parent_id,
                                        &link.scene_id,
                                        offset,
                                        additive,
                                    ) {
                                        self.console_log.push(format!("[ERROR] {error}"));
                                    }
                                }
                                if remove {
                                    if let Err(error) = crate::editing::unnest_scene(
                                        project,
                                        &parent_id,
                                        &link.scene_id,
                                    ) {
                                        self.console_log.push(format!("[ERROR] {error}"));
                                    }
                                }
                            }
                        } else {
                            ui.label("Open a project scene to edit its composition.");
                        }
                    });
            });
        });
        if !locked {
            if let Some((before, before_camera)) = settings_before {
                let after = self
                    .current_project
                    .as_ref()
                    .and_then(|project| project.scenes.get(&before.id))
                    .cloned();
                let after_camera = self
                    .current_project
                    .as_ref()
                    .and_then(|project| project.cameras.get(&before.id))
                    .cloned();
                if let Some(after) = after {
                    let changed = serde_json::to_value(&before).ok()
                        != serde_json::to_value(&after).ok()
                        || before_camera != after_camera;
                    if changed {
                        let widget = ui
                            .ctx()
                            .memory(|memory| memory.focused())
                            .or_else(|| ui.ctx().dragged_id());
                        if self.transform_edit.as_ref().is_some_and(|edit| {
                            !edit.targets(&before.id, "__scene_settings")
                                || widget.is_some_and(|id| !edit.owns_widget(id))
                        }) {
                            self.finish_transform_edit();
                        }
                        let nested_changed = serde_json::to_value(&before.nested_scenes).ok()
                            != serde_json::to_value(&after.nested_scenes).ok();
                        let edit = self.transform_edit.get_or_insert_with(|| {
                            SceneTransaction::new_document(before, before_camera)
                        });
                        if let Some(widget) = widget {
                            edit.set_widget(widget);
                        }
                        edit.update(after);
                        edit.update_camera(after_camera);
                        if nested_changed {
                            self.project_requests.push(ProjectRequest::RefreshVisuals);
                        }
                    }
                }
            }
        }
    }
    pub(super) fn panel_hierarchy(&mut self, ui: &mut egui::Ui) {
        if self.shell.preview_3d && !*self.is_playing {
            self.shell.preview.hierarchy(ui);
            return;
        }
        let hierarchy_size = self.world_size();
        ui.vertical(|ui| {
            if let Some(project) = self.current_project.as_mut() {
                let scene_id = self.scenes.active_id().unwrap_or_default().to_owned();
                // Render hierarchy panel and handle actions.
                if let Some(action) = crate::hierarchy::render_hierarchy_panel(
                    ui,
                    self.hierarchy_panel,
                    project,
                    &scene_id,
                ) {
                    if let Some(edit) = self.transform_edit.take() {
                        edit.commit(&mut self.scenes.history);
                    }
                    self.gizmo.drag = None;
                    match action {
                        crate::hierarchy::HierarchyAction::SetEditorFlags {
                            entity_id,
                            locked,
                            hidden,
                        } => {
                            self.project_requests.push(ProjectRequest::Entity(
                                crate::entity_command::EntityCommand {
                                    scene_id: scene_id.clone(),
                                    edit: crate::entity_command::EntityEdit::SetEditorFlags {
                                        entity_id,
                                        locked,
                                        hidden,
                                    },
                                },
                            ));
                        }
                        crate::hierarchy::HierarchyAction::SelectEntity(_) => {
                            // Sync selection: project entity ID -> hecs Entity
                            *self.selected_entity = self
                                .hierarchy_panel
                                .selected_entity_id()
                                .and_then(|id| self.entity_id_to_hecs.get(id))
                                .copied();
                        }
                        crate::hierarchy::HierarchyAction::RemoveEntity(source_id) => {
                            self.project_requests.push(ProjectRequest::Entity(
                                crate::entity_command::EntityCommand {
                                    scene_id: scene_id.clone(),
                                    edit: crate::entity_command::EntityEdit::Delete {
                                        entity_id: source_id,
                                    },
                                },
                            ));
                        }
                        crate::hierarchy::HierarchyAction::AddEntity(name) => {
                            let size = hierarchy_size;
                            self.project_requests.push(ProjectRequest::Entity(
                                crate::entity_command::EntityCommand {
                                    scene_id: scene_id.clone(),
                                    edit: crate::entity_command::EntityEdit::Create {
                                        name,
                                        position: [size.0 / 2.0, size.1 / 2.0],
                                    },
                                },
                            ));
                        }
                        crate::hierarchy::HierarchyAction::Reparent {
                            child_id,
                            parent_id,
                        } => {
                            self.project_requests.push(ProjectRequest::Entity(
                                crate::entity_command::EntityCommand {
                                    scene_id: scene_id.clone(),
                                    edit: crate::entity_command::EntityEdit::Reparent {
                                        entity_id: child_id,
                                        parent_id,
                                    },
                                },
                            ));
                        }
                        crate::hierarchy::HierarchyAction::DuplicateEntity(source_id) => {
                            self.project_requests.push(ProjectRequest::Entity(
                                crate::entity_command::EntityCommand {
                                    scene_id: scene_id.clone(),
                                    edit: crate::entity_command::EntityEdit::Duplicate {
                                        entity_id: source_id,
                                    },
                                },
                            ));
                        }
                    }
                }
            } else {
                ui.heading("Hierarchy");
                ui.add_space(8.0);
                ui.label("Open a project to view entities.");
            }
        });
    }
}
