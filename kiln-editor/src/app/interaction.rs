//! Scene interaction and document-command helpers for dock panels.
use super::*;
impl TabViewer<'_> {
    pub(super) fn finish_transform_edit(&mut self) {
        if let Some(edit) = self.transform_edit.take() {
            edit.commit(&mut self.scenes.history);
        }
        self.gizmo.drag = None;
    }

    pub(super) fn preview_transform(&mut self, source_id: &str, value: Transform) {
        if self.editing_locked() || self.project_blocked {
            return;
        }
        let before = crate::scene_document::snapshot_for_scene(
            self.world,
            self.entity_textures,
            self.entity_roles,
            self.current_project.as_ref(),
            self.scenes.active_id(),
        );
        if self
            .transform_edit
            .as_ref()
            .is_some_and(|edit| !edit.targets(&before.id, source_id))
        {
            self.finish_transform_edit();
        }
        let mut after = before.clone();
        let scene_id = after.id.clone();
        let result = SetTransform {
            scene_id: &scene_id,
            entity_id: source_id,
            value,
        }
        .apply(&mut after, self.world);
        match result {
            Ok(true) => {
                let edit = self
                    .transform_edit
                    .get_or_insert_with(|| SceneTransaction::new(before, source_id.into()));
                edit.update(after.clone());
                if let Some(project) = self.current_project.as_mut() {
                    project.scenes.insert(scene_id, after);
                }
            }
            Ok(false) => {}
            Err(error) => self.log(&format!("[ERROR] {error}")),
        }
    }

    pub(super) fn preview_group_transforms(
        &mut self,
        source_id: &str,
        targets: &[(String, Transform)],
    ) {
        if self.editing_locked() || self.project_blocked {
            return;
        }
        let before = crate::scene_document::snapshot_for_scene(
            self.world,
            self.entity_textures,
            self.entity_roles,
            self.current_project.as_ref(),
            self.scenes.active_id(),
        );
        if self
            .transform_edit
            .as_ref()
            .is_some_and(|edit| !edit.targets(&before.id, source_id))
        {
            self.finish_transform_edit();
        }
        let mut after = before.clone();
        let scene_id = after.id.clone();
        let mut updated = false;
        let roots = crate::transform_gizmo::group_root_targets(&after, targets);
        let ordered_targets = crate::transform_gizmo::order_group_targets(&after, &roots);
        for (entity_id, target) in &ordered_targets {
            let Ok(local) =
                kiln_core::hierarchy_transform::local_from_world(&after, entity_id, *target)
            else {
                continue;
            };
            match (SetTransform {
                scene_id: &scene_id,
                entity_id,
                value: local,
            })
            .apply(&mut after, self.world)
            {
                Ok(changed) => updated |= changed,
                Err(error) => self.log(&format!("[ERROR] {error}")),
            }
        }
        if updated {
            let edit = self
                .transform_edit
                .get_or_insert_with(|| SceneTransaction::new(before, source_id.into()));
            edit.update(after.clone());
            if let Some(project) = self.current_project.as_mut() {
                project.scenes.insert(scene_id, after);
            }
        }
    }

    pub(super) fn preview_sprite_visual(&mut self, source_id: &str, sprite: &Sprite) {
        if self.editing_locked() || self.project_blocked {
            return;
        }
        let before = crate::scene_document::snapshot_for_scene(
            self.world,
            self.entity_textures,
            self.entity_roles,
            self.current_project.as_ref(),
            self.scenes.active_id(),
        );
        if self
            .transform_edit
            .as_ref()
            .is_some_and(|edit| !edit.targets(&before.id, source_id))
        {
            self.finish_transform_edit();
        }
        let mut after = before.clone();
        let scene_id = after.id.clone();
        match (SetSpriteVisual {
            scene_id: &scene_id,
            entity_id: source_id,
            color: sprite.color,
            layer: sprite.layer,
            size: sprite.size,
        })
        .apply(&mut after, self.world)
        {
            Ok(true) => {
                let edit = self
                    .transform_edit
                    .get_or_insert_with(|| SceneTransaction::new(before, source_id.into()));
                edit.update(after.clone());
                if let Some(project) = self.current_project.as_mut() {
                    project.scenes.insert(scene_id, after);
                }
            }
            Ok(false) => {}
            Err(error) => self.log(&format!("[ERROR] {error}")),
        }
    }

    pub(super) fn transform_response(
        &mut self,
        entity: hecs::Entity,
        value: Transform,
        response: &egui::Response,
    ) {
        if response.changed() {
            if self
                .transform_edit
                .as_ref()
                .is_some_and(|edit| !edit.owns_widget(response.id))
            {
                self.finish_transform_edit();
            }
            let source = self
                .world
                .world_ref()
                .get::<&SourceId>(entity)
                .ok()
                .map(|id| id.0.clone());
            if let Some(source) = source {
                self.preview_transform(&source, value);
            }
            if let Some(edit) = self.transform_edit.as_mut() {
                edit.set_widget(response.id);
            }
        }
        if self
            .transform_edit
            .as_ref()
            .is_some_and(|edit| edit.owns_widget(response.id))
            && (response.drag_stopped()
                || response.lost_focus()
                || (response.changed() && !response.dragged() && !response.has_focus()))
        {
            self.finish_transform_edit();
        }
    }

    pub(super) fn sprite_visual_response(
        &mut self,
        entity: hecs::Entity,
        sprite: &Sprite,
        response: &egui::Response,
    ) {
        if response.changed() {
            if self
                .transform_edit
                .as_ref()
                .is_some_and(|edit| !edit.owns_widget(response.id))
            {
                self.finish_transform_edit();
            }
            let source = self
                .world
                .world_ref()
                .get::<&SourceId>(entity)
                .ok()
                .map(|id| id.0.clone());
            if let Some(source) = source {
                self.preview_sprite_visual(&source, sprite);
            }
            if let Some(edit) = self.transform_edit.as_mut() {
                edit.set_widget(response.id);
            }
        }
        if self
            .transform_edit
            .as_ref()
            .is_some_and(|edit| edit.owns_widget(response.id))
            && (response.drag_stopped()
                || response.lost_focus()
                || (response.changed() && !response.dragged() && !response.has_focus()))
        {
            self.finish_transform_edit();
        }
    }

    pub(super) fn translation_canvas(&mut self, ui: &mut egui::Ui, panel: egui::Rect) {
        if self.anim_editor.cutscene.scene_preview && !*self.is_playing {
            return;
        }
        if self.editing_locked() || self.project_blocked {
            return;
        }
        let ppp = ui.ctx().pixels_per_point();
        let viewport = scene_view::camera_viewport(panel, ppp, self.scene_camera);
        let Some(units) = scene_view::units_per_point(viewport, ppp, self.scene_camera) else {
            return;
        };
        let canvas = egui::Rect::from_min_size(
            egui::pos2(viewport.x as f32 / ppp, viewport.y as f32 / ppp),
            egui::vec2(viewport.width as f32 / ppp, viewport.height as f32 / ppp),
        );
        let response = ui.interact(
            canvas,
            ui.id().with("transform_gizmo_canvas"),
            egui::Sense::click_and_drag(),
        );
        if let Some(asset) = response.dnd_release_payload::<crate::assets::SpriteAssetPayload>() {
            let point = ui.input(|input| input.pointer.interact_pos());
            let image = self
                .asset_browser
                .root()
                .ok_or("Open a project")
                .and_then(|root| {
                    std::fs::read(root.join(&asset.path)).map_err(|_| "Cannot read dropped image")
                })
                .and_then(|bytes| {
                    kiln_assets::decode_png(&bytes).map_err(|_| "Cannot decode dropped image")
                });
            match (point, self.scenes.active_id(), image) {
                (Some(point), Some(scene_id), Ok(image)) => {
                    let position = scene_view::pointer_to_world(
                        [point.x, point.y],
                        [canvas.left(), canvas.top(), canvas.right(), canvas.bottom()],
                        self.scene_camera.position,
                        units,
                    );
                    self.project_requests.push(ProjectRequest::Entity(
                        crate::entity_command::EntityCommand {
                            scene_id: scene_id.into(),
                            edit: crate::entity_command::EntityEdit::CreateSprite {
                                texture: asset.path.clone(),
                                position,
                                size: [image.width, image.height],
                            },
                        },
                    ));
                }
                (_, _, Err(error)) => self.console_log.push(format!("[ERROR] {error}")),
                _ => {}
            }
        }
        if let Some(prefab_id) = response.dnd_release_payload::<String>() {
            let pointer = ui.input(|input| input.pointer.interact_pos());
            if let (Some(pointer), Some(scene_id)) = (pointer, self.scenes.active_id()) {
                let position = scene_view::pointer_to_world(
                    [pointer.x, pointer.y],
                    [canvas.left(), canvas.top(), canvas.right(), canvas.bottom()],
                    self.scene_camera.position,
                    units,
                );
                self.project_requests.push(ProjectRequest::Entity(
                    crate::entity_command::EntityCommand {
                        scene_id: scene_id.to_owned(),
                        edit: crate::entity_command::EntityEdit::InstantiatePrefab {
                            prefab_id: prefab_id.as_str().to_owned(),
                            position,
                        },
                    },
                ));
            }
        }
        let to_world = |point: egui::Pos2| {
            kiln_core::Vec2::new(
                self.scene_camera.position[0] + (point.x - canvas.left()) * units[0],
                self.scene_camera.position[1] + (canvas.bottom() - point.y) * units[1],
            )
        };
        if response.clicked() {
            if let Some(point) = response.interact_pointer_pos() {
                let id =
                    crate::scene_selection::pick(self.world, self.authoring_flags, to_world(point));
                let additive =
                    ui.input(|i| i.modifiers.command || i.modifiers.ctrl || i.modifiers.shift);
                match id {
                    Some(id) if additive => self.hierarchy_panel.toggle_select(&id),
                    Some(id) => self.hierarchy_panel.select(&id),
                    None if !additive => self.hierarchy_panel.clear_selection(),
                    None => {}
                }
                *self.selected_entity = self
                    .hierarchy_panel
                    .selected_entity_id()
                    .and_then(|id| self.entity_id_to_hecs.get(id))
                    .copied();
            }
        }
        if self.gizmo.mode == GizmoMode::None {
            if response.drag_started() {
                self.shell.selection_origin = ui.input(|i| i.pointer.press_origin());
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.shell.selection_origin = None;
            }
            if let (Some(origin), Some(pointer)) =
                (self.shell.selection_origin, response.interact_pointer_pos())
            {
                let rect = egui::Rect::from_two_pos(origin, pointer);
                ui.painter().rect_stroke(
                    rect,
                    0.0,
                    egui::Stroke::new(1.0_f32, egui::Color32::LIGHT_BLUE),
                );
                if response.drag_stopped() {
                    let ids = crate::scene_selection::rectangle(
                        self.world,
                        self.authoring_flags,
                        to_world(origin),
                        to_world(pointer),
                    );
                    if ui.input(|i| i.modifiers.command || i.modifiers.ctrl || i.modifiers.shift) {
                        for id in ids {
                            if !self.hierarchy_panel.selected_ids.contains(&id) {
                                self.hierarchy_panel.toggle_select(&id);
                            }
                        }
                    } else {
                        self.hierarchy_panel.select_many(&ids);
                    }
                    *self.selected_entity = self
                        .hierarchy_panel
                        .selected_entity_id()
                        .and_then(|id| self.entity_id_to_hecs.get(id))
                        .copied();
                    self.shell.selection_origin = None;
                }
            }
            return;
        }
        if !self.shell.gizmos {
            return;
        }
        if response.drag_started() {
            self.finish_transform_edit();
            if let Some(entity) = *self.selected_entity {
                let source = self
                    .world
                    .world_ref()
                    .get::<&SourceId>(entity)
                    .ok()
                    .map(|id| id.0.clone());
                let initial = self
                    .world
                    .world_ref()
                    .get::<&kiln_runtime::GlobalTransform>(entity)
                    .ok()
                    .map(|t| t.0);
                let origin = ui.input(|input| input.pointer.press_origin());
                if let (Some(source), Some(initial), Some(origin)) = (source, initial, origin) {
                    if self
                        .authoring_flags
                        .get(&source)
                        .is_some_and(|f| f.locked || f.hidden)
                    {
                        return;
                    }
                    let canvas = egui::Rect::from_min_size(
                        egui::pos2(viewport.x as f32 / ppp, viewport.y as f32 / ppp),
                        egui::vec2(viewport.width as f32 / ppp, viewport.height as f32 / ppp),
                    );
                    let center = egui::pos2(
                        canvas.left()
                            + (initial.position.x - self.scene_camera.position[0]) / units[0],
                        canvas.bottom()
                            - (initial.position.y - self.scene_camera.position[1]) / units[1],
                    );
                    if !hits_handle(self.gizmo.mode, origin, center) {
                        return;
                    }
                    let pointer_world = kiln_core::Vec2::new(
                        self.scene_camera.position[0] + (origin.x - canvas.left()) * units[0],
                        self.scene_camera.position[1] + (canvas.bottom() - origin.y) * units[1],
                    );
                    if let Some(drag) =
                        GizmoDrag::new(self.gizmo.mode, origin, initial, units, pointer_world)
                    {
                        let handles = translation_handles(
                            self.shell.gizmo_space,
                            initial.rotation,
                            center,
                            units,
                        );
                        let drag = drag.in_space(
                            self.shell.gizmo_space,
                            translation_axis(origin, center, handles),
                        );
                        let mut selected: Vec<(String, Transform)> = self
                            .hierarchy_panel
                            .selected_ids
                            .iter()
                            .filter(|id| {
                                !self
                                    .authoring_flags
                                    .get(id.as_str())
                                    .is_some_and(|f| f.locked || f.hidden)
                            })
                            .filter_map(|id| {
                                let entity = *self.entity_id_to_hecs.get(id)?;
                                let transform = self
                                    .world
                                    .world_ref()
                                    .get::<&kiln_runtime::GlobalTransform>(entity)
                                    .ok()?
                                    .0;
                                Some((id.clone(), transform))
                            })
                            .collect();
                        if !selected.iter().any(|(id, _)| id == &source) {
                            selected.push((source.clone(), initial));
                        }
                        self.gizmo.drag = Some(GizmoDragSession {
                            source,
                            drag,
                            selected,
                        });
                    }
                }
            }
        }
        if self.gizmo.drag.is_some()
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.project_requests.push(ProjectRequest::CancelTransform);
            self.gizmo.drag = None;
            return;
        }
        if response.dragged() || response.drag_stopped() {
            if let (Some(session), Some(pointer)) = (
                self.gizmo.drag.clone(),
                ui.input(|input| input.pointer.interact_pos()),
            ) {
                let grid = (*self.grid_snap_enabled).then_some(*self.grid_snap_size);
                let world_value = session.drag.at(pointer, grid);
                if session.selected.len() > 1 {
                    let targets = crate::transform_gizmo::apply_group_transform(
                        self.gizmo.mode,
                        &session.source,
                        world_value,
                        &session.selected,
                    );
                    self.preview_group_transforms(&session.source, &targets);
                } else {
                    let local_value = crate::scene_document::snapshot_for_scene(
                        self.world,
                        self.entity_textures,
                        self.entity_roles,
                        self.current_project.as_ref(),
                        self.scenes.active_id(),
                    );
                    if let Ok(local) = kiln_core::hierarchy_transform::local_from_world(
                        &local_value,
                        &session.source,
                        world_value,
                    ) {
                        self.preview_transform(&session.source, local);
                    } else {
                        self.log(
                            "[ERROR] Could not convert dragged world transform to local space",
                        );
                    }
                }
            }
        }
        if response.drag_stopped() {
            self.finish_transform_edit();
        }
    }

    /// Queue creation through the validated scene document command path.
    pub(super) fn add_entity(&mut self) {
        if self.editing_locked() {
            return;
        }
        self.finish_transform_edit();
        let Some(scene_id) = self.scenes.active_id().map(str::to_owned) else {
            return;
        };
        let size = self.world_size();
        let position = [size.0 / 2.0, size.1 / 2.0];
        self.project_requests.push(ProjectRequest::Entity(
            crate::entity_command::EntityCommand {
                scene_id,
                edit: crate::entity_command::EntityEdit::Create {
                    name: "Entity".into(),
                    position,
                },
            },
        ));
    }

    /// The size of the world the scene view shows, in world units.
    pub(super) fn world_size(&self) -> (f32, f32) {
        self.scene_world_size
    }

    pub(super) fn authored_entity(&self, entity: hecs::Entity) -> Option<kiln_core::Entity> {
        let source = self
            .world
            .world_ref()
            .get::<&SourceId>(entity)
            .ok()?
            .0
            .clone();
        crate::scene_document::snapshot_for_scene(
            self.world,
            self.entity_textures,
            self.entity_roles,
            self.current_project.as_ref(),
            self.scenes.active_id(),
        )
        .entities
        .into_iter()
        .find(|entity| entity.id == source)
    }

    pub(super) fn queue_component(&mut self, entity: hecs::Entity, edit: ComponentEdit) {
        if self.editing_locked() || self.project_blocked {
            return;
        }
        let Some(scene_id) = self.scenes.active_id().map(str::to_owned) else {
            return;
        };
        let source = self
            .world
            .world_ref()
            .get::<&SourceId>(entity)
            .ok()
            .map(|id| id.0.clone());
        if let Some(entity_id) = source {
            self.project_requests
                .push(ProjectRequest::Component(ComponentCommand {
                    scene_id,
                    entity_id,
                    edit,
                }));
        }
    }

    /// Remove an authored component, including unresolved resource references.
    pub(super) fn remove_component(&mut self, entity: hecs::Entity, kind: ComponentKind) {
        self.queue_component(entity, ComponentEdit::Remove(kind));
    }

    /// Add an explicit authored component, independent of projection defaults.
    pub(super) fn add_component(&mut self, entity: hecs::Entity, kind: ComponentKind) {
        if let Some(component) = kind.default_component() {
            self.queue_component(entity, ComponentEdit::Add(component));
        }
    }

    /// Whether the scene may not be edited right now.
    ///
    /// While the game is playing the world belongs to the running game, so
    /// editing it would change the game instead of the scene.
    pub(super) fn selected_flags(&self) -> crate::scene_controls::Flags {
        self.selected_entity
            .and_then(|entity| self.world.world_ref().get::<&SourceId>(entity).ok())
            .and_then(|id| self.authoring_flags.get(&id.0))
            .copied()
            .unwrap_or_default()
    }

    pub(super) fn editing_locked(&self) -> bool {
        *self.is_playing
    }

    /// Create a prefab from the selected entity.
    ///
    /// The prefab keeps the entity's components, so an instance of it looks
    /// like the entity it was made from.
    pub(super) fn create_prefab_from_selection(&mut self) {
        let Some(entity) = *self.selected_entity else {
            self.log("[INFO] Select an entity to make a prefab of");
            return;
        };

        // The source id is the identity of the entity in the scene data, so
        // the prefab is made from the entity the scene holds.
        let source_id = {
            let world = self.world.world();
            world.get::<&SourceId>(entity).ok().map(|id| id.0.clone())
        };
        let Some(source_id) = source_id else {
            self.log("[INFO] The selected entity has no scene data");
            return;
        };

        let scene = crate::scene_document::snapshot_for_scene(
            self.world,
            self.entity_textures,
            self.entity_roles,
            self.current_project.as_ref(),
            self.scenes.active_id(),
        );
        let Some(source) = scene.entities.iter().find(|e| e.id == source_id).cloned() else {
            self.log("[INFO] The selected entity has no scene data");
            return;
        };

        let name = format!("Prefab_{}", source.id);
        let prefab = crate::editing::prefab_from_entity(&source, &name);
        let id = prefab.id.clone();
        if let Some(project) = self.current_project.as_mut() {
            project.prefabs.insert(id.clone(), prefab.clone());
        }
        self.prefab_editor.state.add_prefab(prefab);
        self.prefab_editor.state.select_prefab(&id);
        self.log(&format!("[INFO] Created the prefab {name}"));
    }

    /// Add an instance of the selected prefab to the scene.
    pub(super) fn instantiate_selected_prefab(&mut self) {
        self.finish_transform_edit();
        if self.editing_locked() || self.project_blocked {
            return;
        }
        let Some(prefab) = self.prefab_editor.state.selected_prefab().cloned() else {
            self.log("[INFO] Select a prefab to instantiate it");
            return;
        };
        let Some(scene_id) = self.scenes.active_id().map(str::to_owned) else {
            self.log("[INFO] Open a scene before instantiating a prefab");
            return;
        };
        if !self
            .current_project
            .as_ref()
            .is_some_and(|project| project.prefabs.contains_key(&prefab.id))
        {
            self.log("[ERROR] The selected prefab is not stored in the current project");
            return;
        }
        let size = self.world_size();
        self.project_requests.push(ProjectRequest::Entity(
            crate::entity_command::EntityCommand {
                scene_id,
                edit: crate::entity_command::EntityEdit::InstantiatePrefab {
                    prefab_id: prefab.id,
                    position: [size.0 / 2.0, size.1 / 2.0],
                },
            },
        ));
    }

    /// Create and activate a real scene after this UI pass.
    pub(super) fn create_scene(&mut self) {
        if !self.editing_locked() {
            self.project_requests
                .push(ProjectRequest::Scene(SceneAction::Create));
        }
    }

    /// Add another scene as a nested scene of the current one.
    pub(super) fn nest_scene(&mut self, child_id: &str) -> Result<(), String> {
        if self.editing_locked() || self.project_blocked {
            return Err(
                "Stop Play and finish the pending project operation before nesting a scene".into(),
            );
        }
        self.finish_transform_edit();
        let project = self
            .current_project
            .as_mut()
            .ok_or("Open a project before nesting a scene")?;
        let parent_id = self
            .scenes
            .active_id()
            .ok_or("Open a parent scene first")?
            .to_owned();
        crate::editing::nest_scene(project, &parent_id, child_id)?;
        self.log(&format!(
            "[INFO] Nested the scene {child_id} in {parent_id}"
        ));
        Ok(())
    }

    /// Import the assets of the project into the asset cache.
    ///
    /// The cache holds the hash of every imported file, so a later import
    /// only picks up the files that changed.
    pub(super) fn import_assets(&mut self) {
        let Some(dir) = self.asset_browser.root().map(|p| p.to_path_buf()) else {
            self.log("[INFO] Open a project to import its assets");
            return;
        };
        let cache_dir = dir.join(".kiln-cache");
        let mut cache = kiln_assets::AssetCache::new(cache_dir);
        if let Err(e) = cache.load() {
            self.log(&format!("[ERROR] The asset cache could not be read: {e}"));
            return;
        }
        let entries = self.asset_browser.entries().to_vec();
        let Some(project) = self.current_project.as_mut() else {
            return;
        };
        let identities = project.ensure_asset_ids(entries.iter().map(|entry| entry.path.as_str()));
        let mut results = Vec::new();
        for (entry, asset_id) in entries.into_iter().zip(identities) {
            let Some(project) = self.current_project.as_mut() else {
                return;
            };

            let path = dir.join(&entry.path);
            let settings = *project.asset_import_settings.entry(asset_id).or_default();
            let settings = kiln_assets::ImportSettings {
                filtering: if settings.nearest_filter {
                    kiln_assets::TextureFilter::Nearest
                } else {
                    kiln_assets::TextureFilter::Linear
                },
                generate_mipmaps: settings.generate_mipmaps,
                compress: !settings.is_sprite,
                max_size: 0,
                is_sprite: settings.is_sprite,
            };
            cache.set_import_settings(&path, settings);
            match cache.import(&path) {
                Ok(result) => results.push(result),
                Err(error) => {
                    self.log(&format!(
                        "[ERROR] Asset '{}' could not be imported: {error}",
                        entry.path
                    ));
                    return;
                }
            }
        }
        if let Err(e) = cache.save() {
            self.log(&format!("[ERROR] The asset cache could not be saved: {e}"));
            return;
        }

        let imported = results
            .iter()
            .filter(|r| matches!(r, kiln_assets::ImportResult::Imported { .. }))
            .count();
        let skipped = results.len() - imported;
        self.log(&format!(
            "[INFO] Imported {imported} assets, {skipped} were unchanged"
        ));
    }

    /// Add a line to the console.
    pub(super) fn log(&mut self, message: &str) {
        self.console_log.push(message.to_string());
    }
}

impl<'a> TabViewer<'a> {
    pub(super) fn frame_selection(&mut self) {
        let mut bounds: Option<[f32; 4]> = None;
        for id in self.hierarchy_panel.selected_ids.clone() {
            let Some(entity) = self.entity_id_to_hecs.get(&id).copied() else {
                continue;
            };
            let Ok(transform) = self
                .world
                .world_ref()
                .get::<&kiln_runtime::GlobalTransform>(entity)
            else {
                continue;
            };
            let collider_bounds = self
                .shell
                .edit_colliders
                .then(|| {
                    let collider = self
                        .world
                        .world_ref()
                        .get::<&kiln_core::physics_data::Collider2D>(entity)
                        .ok()?;
                    let points =
                        crate::physics_inspector::collider_outline(transform.0, collider.shape);
                    points
                        .into_iter()
                        .map(|p| [p[0], p[1], p[0], p[1]])
                        .reduce(|a, b| {
                            [
                                a[0].min(b[0]),
                                a[1].min(b[1]),
                                a[2].max(b[2]),
                                a[3].max(b[3]),
                            ]
                        })
                })
                .flatten();
            let entity_bounds = if let Some(bounds) = collider_bounds {
                bounds
            } else if let Ok(sprite) = self.world.world_ref().get::<&Sprite>(entity) {
                sprite.world_bounds(transform.0)
            } else {
                [
                    transform.0.position.x,
                    transform.0.position.y,
                    transform.0.position.x,
                    transform.0.position.y,
                ]
            };
            bounds = Some(match bounds {
                Some([min_x, min_y, max_x, max_y]) => [
                    min_x.min(entity_bounds[0]),
                    min_y.min(entity_bounds[1]),
                    max_x.max(entity_bounds[2]),
                    max_y.max(entity_bounds[3]),
                ],
                None => entity_bounds,
            });
        }
        let Some([min_x, min_y, max_x, max_y]) = bounds else {
            return;
        };
        self.camera_state.target = None;
        let base = scene_view::world_camera(self.scene_world_size.0, self.scene_world_size.1);
        let width = (max_x - min_x).max(1.0) * 1.2;
        let height = (max_y - min_y).max(1.0) * 1.2;
        self.camera_state.zoom = (base.viewport_size[0] / width)
            .min(base.viewport_size[1] / height)
            .clamp(0.1, 10.0);
        self.camera_state.position = [
            (min_x + max_x) * 0.5 - base.viewport_size[0] / self.camera_state.zoom * 0.5,
            (min_y + max_y) * 0.5 - base.viewport_size[1] / self.camera_state.zoom * 0.5,
        ];
    }
}
