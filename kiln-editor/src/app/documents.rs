//! Project/scene documents, commands, persistence and recovery.
use super::*;
impl EditorApp {
    /// Save the current project to its file path.
    ///
    /// The scene of the world is written into the project first, so the
    /// edits of the inspector are not lost.
    pub fn save_project(&mut self) -> Result<(), String> {
        self.finish_transform_edit();
        let path = self
            .project_path
            .clone()
            .ok_or("No project file open. Use Save As first.")?;
        self.lifecycle.require_unchanged_disk(&path)?;
        let project = self.project_to_save()?;
        self.shell.script_editor.save()?;
        let path = crate::project_files::save(&project, &path)?;
        let _ = crate::recovery::clear(&path);
        self.project_path = Some(path);
        self.scenes.mark_saved(&project);
        self.lifecycle.mark_saved(&project);
        self.current_project = Some(project);
        self.last_autosave = Instant::now();
        self.project_error = None;
        Ok(())
    }

    pub(super) fn project_to_save(&self) -> Result<Project, String> {
        if self.play.is_some() {
            return Err("Stop play mode before saving scene edits".into());
        }
        let mut project = self.current_project.clone().ok_or("No project loaded")?;
        if self.scenes.active_id().is_some() {
            self.scenes.capture(&mut project, self.scene_from_world())?;
        }
        Ok(project)
    }

    /// Save a project copy while preserving relative assets, committing state only on success.
    pub fn save_project_as(&mut self, path: PathBuf) -> Result<(), String> {
        self.finish_transform_edit();
        self.shell.script_editor.require_saved()?;
        let source = self
            .project_path
            .as_ref()
            .ok_or("Open or create a project before Save As")?;
        if path.canonicalize().ok().as_ref() == Some(source) {
            self.lifecycle.require_unchanged_disk(source)?;
        }
        let project = self.project_to_save()?;
        let path = crate::project_files::save_as(&project, source, &path)?;
        let loaded = crate::project_files::load(&path)?;
        for message in loaded.messages {
            self.console_log.push(format!("[WARN] {message}"));
        }
        let project = loaded.project;
        self.shell.script_editor.reset();
        self.shell.entity_clipboard = None;
        self.shell.selection_origin = None;
        self.shell.asset_diagnostics = Default::default();
        self.hierarchy_panel = crate::hierarchy::HierarchyPanel::default();
        self.prefab_apply_undo.clear();
        self.prefab_apply_redo.clear();
        let _ = crate::recovery::clear(&path);
        self.project_path = Some(path.clone());
        self.project_path_input = path.to_string_lossy().into_owned();
        self.scenes.mark_saved(&project);
        self.lifecycle.mark_saved(&project);
        self.current_project = Some(project);
        if let Some(root) = path.parent() {
            self.audio_editor.stop_preview();
            self.project_root = Some(root.to_path_buf());
            self.asset_browser.scan(root);
        }
        if let Some(project) = self.current_project.as_ref() {
            self.project_hub
                .add_recent(path.clone(), project.name.clone());
            if let Some(scene_id) = self.scenes.active_id() {
                self.hierarchy_panel.rebuild(project, scene_id);
            }
        }
        self.selected_entity = None;
        self.upload_scene_textures();
        self.last_autosave = Instant::now();
        self.project_error = None;
        Ok(())
    }

    /// Load a project from a file path.
    pub fn load_project(&mut self, path: PathBuf) -> Result<(), String> {
        self.shell.script_editor.require_saved()?;
        let loaded = crate::project_files::load_recovering(&path)?;
        for message in &loaded.messages {
            self.console_log.push(format!("[WARN] {message}"));
        }
        self.shell.script_editor.reset();
        self.shell.entity_clipboard = None;
        self.shell.selection_origin = None;
        self.shell.asset_diagnostics = Default::default();
        self.hierarchy_panel = crate::hierarchy::HierarchyPanel::default();
        self.prefab_apply_undo.clear();
        self.prefab_apply_redo.clear();
        self.finish_transform_edit();
        if self.play.is_some() {
            self.stop_play();
        }
        self.is_playing = false;
        let project = loaded.project;
        let path = loaded.path;
        self.prefab_editor
            .state
            .replace_prefabs(project.prefabs.clone());
        let recovery = match crate::recovery::load_snapshot_if_newer(&path) {
            Ok(recovery) => recovery.map(|(_, snapshot)| Ok(snapshot)),
            Err(error) => {
                self.console_log.push(format!(
                    "[WARN] Keeping unreadable recovery snapshot: {error}"
                ));
                Some(Err(error))
            }
        };
        self.scenes = SceneWorkspace::open(&project);
        self.lifecycle.mark_saved(&project);
        self.selected_entity = None;
        self.project_path_input = path.to_string_lossy().into_owned();
        self.show_welcome = false;
        self.project_error = None;
        self.project_hub
            .add_recent(path.clone(), project.name.clone());
        self.project_path = Some(path.clone());
        self.current_project = Some(project);
        self.pending_recovery = recovery.map(|snapshot| RecoveryPrompt {
            project_path: path.clone(),
            snapshot,
        });
        self.last_autosave = Instant::now();

        // Scan the project directory so the asset browser lists its files.
        if let Some(dir) = path.parent() {
            self.audio_editor.stop_preview();
            self.project_root = Some(dir.to_path_buf());
            self.asset_browser.scan(dir);
        }

        // Upload the project's textures to the GPU, so the scene view can
        // draw the same art the player draws.
        self.upload_scene_textures();

        // Clear transient selection and project the active scene.
        self.reset_scene_view();

        Ok(())
    }

    /// Create a new project from a template.
    pub fn create_project(
        &mut self,
        name: &str,
        path: &Path,
        template: &str,
    ) -> Result<(), String> {
        self.shell.script_editor.require_saved()?;
        let loaded = crate::project_files::create(name, path, template)?;
        self.load_project(loaded.path)
    }

    pub(super) fn finish_transform_edit(&mut self) {
        if let Some(edit) = self.transform_edit.take() {
            edit.commit(&mut self.scenes.history);
        }
        self.gizmo.drag = None;
    }

    pub(super) fn cancel_transform_edit(&mut self) {
        if let Some(edit) = self.transform_edit.take() {
            let (before, camera) = edit.cancel_document();
            self.restore_scene_camera(&before.id, camera);
            let _ = self.apply_scene(before);
        }
        self.gizmo.drag = None;
    }

    pub(super) fn authoring_document(&self) -> Result<Option<Project>, String> {
        if self.current_project.is_none() || self.play.is_some() {
            return Ok(self.current_project.clone());
        }
        self.project_to_save().map(Some)
    }

    pub(super) fn request_project_action(&mut self, action: ProjectAction) -> Result<(), String> {
        if self.lifecycle.pending().is_some() {
            return Ok(());
        }
        if self.play.is_some() {
            self.stop_play();
        }
        self.finish_transform_edit();
        self.gizmo.drag = None;
        let document = self.authoring_document()?;
        if let Some(action) = self.lifecycle.request_with_external_dirty(
            action,
            document.as_ref(),
            self.shell.script_editor.is_dirty(),
        )? {
            self.execute_project_action(action)?;
        }
        Ok(())
    }

    pub(super) fn resolve_project_action(&mut self, decision: SaveDecision) -> Result<(), String> {
        if self.lifecycle.pending().is_none() {
            return Ok(());
        }
        let saved = if decision == SaveDecision::Save {
            self.save_project()
        } else {
            Ok(())
        };
        if decision == SaveDecision::Discard {
            if let Some(path) = self.project_path.as_deref() {
                crate::recovery::clear(path)?;
            }
        }
        if let Some(action) = self.lifecycle.resolve(decision, saved)? {
            if decision == SaveDecision::Discard {
                self.shell.script_editor.reset();
                self.shell.entity_clipboard = None;
                self.shell.selection_origin = None;
                self.shell.asset_diagnostics = Default::default();
            }
            self.execute_project_action(action)?;
        }
        Ok(())
    }

    pub(super) fn execute_project_action(&mut self, action: ProjectAction) -> Result<(), String> {
        match action {
            ProjectAction::Open(path) => self.load_project(path),
            ProjectAction::Create {
                name,
                path,
                template,
            } => self.create_project(&name, &path, &template),
            ProjectAction::Exit => {
                self.exit_requested = true;
                Ok(())
            }
        }
    }

    pub(super) fn begin_new_project(&mut self) {
        self.show_welcome = false;
        self.project_hub.show_new_project_dialog = true;
        self.project_hub.new_project_name.clear();
        self.project_hub.new_project_dir =
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        self.project_hub.new_project_template = "empty_2d".into();
    }

    /// Upload the open project's textures to the scene view renderer.
    ///
    /// Textures that are missing or cannot be decoded are logged, and the
    /// entities that use them fall back to the white texture.
    pub(super) fn upload_scene_textures(&mut self) {
        let Some(gpu) = self.gpu.as_mut() else {
            return;
        };
        let Some(project) = self.current_project.clone() else {
            gpu.scene_textures = SceneTextures::default();
            return;
        };
        let Some(root) = self.project_root.clone() else {
            gpu.scene_textures = SceneTextures::default();
            return;
        };

        let (textures, errors) = SceneTextures::upload_for_project(
            &mut gpu.scene_view_sprite_renderer,
            gpu.renderer.device(),
            gpu.renderer.queue(),
            &project,
            &root,
        );
        for error in &errors {
            log::warn!("{error}");
        }
        gpu.scene_textures = textures;
    }

    /// The size of the world the scene view shows, in world units.
    ///
    /// This is the size of the project's game window, so the editor frames
    /// the scene the same way the player does.
    pub(super) fn world_size(&self) -> (f32, f32) {
        let base = match &self.current_project {
            Some(project) => (project.window.width as f32, project.window.height as f32),
            None => (DEFAULT_WORLD_SIZE.0, DEFAULT_WORLD_SIZE.1),
        };
        if self.play.is_some() {
            return base;
        }
        let mut max_x = base.0;
        let mut max_y = base.1;
        for (_, tilemap) in self
            .world
            .world_ref()
            .query::<(&Transform, &Tilemap)>()
            .iter()
        {
            let [_, _, right, bottom] = tilemap.world_bounds();
            max_x = max_x.max(right);
            max_y = max_y.max(bottom);
        }
        (max_x, max_y)
    }

    pub(super) fn scene_camera(&self) -> kiln_render::camera::Camera {
        if let Some(play) = &self.play {
            return play.game_camera.clone();
        }
        let world = self.world_size();
        let mut camera = scene_view::world_camera(world.0, world.1);
        if let Some(target_id) = &self.camera.target {
            if let Some(&hecs_entity) = self.entity_id_to_hecs.get(target_id) {
                if let Ok(transform) = self
                    .world
                    .world_ref()
                    .get::<&kiln_runtime::GlobalTransform>(hecs_entity)
                {
                    camera.position = transform.position.into();
                }
            }
        }
        camera.position[0] += self.camera.position[0];
        camera.position[1] += self.camera.position[1];
        camera.zoom *= self.camera.zoom;
        // Apply bounds if set
        if let Some([min_x, min_y, max_x, max_y]) = self.camera.bounds {
            let view = camera.view_bounds();
            let mut pos = camera.position;
            if view[0] < min_x {
                pos[0] = min_x;
            }
            if view[1] < min_y {
                pos[1] = min_y;
            }
            if view[2] > max_x {
                pos[0] = max_x - (view[2] - view[0]);
            }
            if view[3] > max_y {
                pos[1] = max_y - (view[3] - view[1]);
            }
            camera.position = pos;
        }
        camera
    }

    /// Reload the edited scene into the editor world.
    pub(super) fn load_project_scene(&mut self) {
        let Some(project) = self.current_project.clone() else {
            self.world = GameWorld::new();
            self.entity_textures.clear();
            self.entity_roles.clear();
            self.entity_id_to_hecs.clear();
            self.hierarchy_panel.clear_selection();
            return;
        };
        let Some(scene_id) = self.scenes.active_id().map(str::to_owned) else {
            self.world = GameWorld::new();
            self.entity_textures.clear();
            self.entity_roles.clear();
            self.entity_id_to_hecs.clear();
            self.hierarchy_panel.clear_selection();
            return;
        };
        self.world = GameWorld::new();
        self.entity_textures.clear();
        self.entity_roles.clear();
        self.entity_id_to_hecs.clear();
        let textures = self
            .gpu
            .as_ref()
            .map(|gpu| gpu.scene_textures.clone())
            .unwrap_or_default();
        let (world, spawned) = spawn_editor_scene(&project, &scene_id, &textures);
        // Build mapping from project entity ID (SourceId) to hecs Entity.
        let world_ref = world.world_ref();
        let mut ambiguous = std::collections::HashSet::new();
        for entity in world_ref.iter() {
            let eid = entity.entity();
            if let Ok(source_id) = world_ref.get::<&SourceId>(eid) {
                if !ambiguous.contains(&source_id.0)
                    && self
                        .entity_id_to_hecs
                        .insert(source_id.0.clone(), eid)
                        .is_some()
                {
                    self.entity_id_to_hecs.remove(&source_id.0);
                    ambiguous.insert(source_id.0.clone());
                    let message = format!("Entity ID `{}` has multiple scene instances; its inspector/gizmo target is disabled to preserve authored data", source_id.0);
                    log::warn!("{message}");
                    self.console_log.push(format!("[ERROR] {message}"));
                }
            }
        }
        self.world = world;
        for entity in spawned {
            if let Some(texture) = entity.texture {
                self.entity_textures
                    .insert(entity.source_id.clone(), texture);
            }
            if let Some(role) = entity.role {
                self.entity_roles.insert(entity.source_id, role);
            }
        }
        // Rebuild hierarchy panel with the current scene.
        self.hierarchy_panel.rebuild(&project, &scene_id);
    }

    /// Save the current world state as a scene.
    ///
    /// The scene keeps its id and script, so saving does not break the game.
    /// The scene is written into the project and the project is written to
    /// disk, so an edit survives closing the editor.
    pub fn save_scene(&mut self) -> Result<(), String> {
        if self.current_project.is_none() {
            return Err("No project loaded".to_string());
        }
        self.save_project()
    }

    /// Build the scene data of the current world.
    ///
    /// The source id keeps the entity's identity, so the roles and textures
    /// of the scene survive a save.
    pub(super) fn scene_from_world(&self) -> Scene {
        crate::scene_document::snapshot_for_scene(
            &self.world,
            &self.entity_textures,
            &self.entity_roles,
            self.current_project.as_ref(),
            self.scenes.active_id(),
        )
    }

    /// Pack the project into an archive the player can run.
    ///
    /// The archive holds the manifest and the assets of the project, so it is
    /// the exported game.
    pub(super) fn export_project(&mut self) {
        if let Err(error) = self.shell.script_editor.require_saved() {
            self.project_error = Some(error);
            return;
        }
        let Some(root) = self.project_root.clone() else {
            self.console_log
                .push("[ERROR] Open a project to export it".to_string());
            return;
        };
        let name = self
            .current_project
            .as_ref()
            .map(|p| p.id.clone())
            .unwrap_or_else(|| "game".to_string());
        let output = root.join(format!("{name}.kar"));
        match crate::editing::pack_project(&root, &output) {
            Ok(path) => self
                .console_log
                .push(format!("[INFO] Exported the project to {}", path.display())),
            Err(message) => self.console_log.push(format!("[ERROR] {message}")),
        }
    }

    /// Pack the project with its version, the way a release is built.
    pub(super) fn package_project(&mut self) {
        if let Err(error) = self.shell.script_editor.require_saved() {
            self.project_error = Some(error);
            return;
        }
        let Some(root) = self.project_root.clone() else {
            self.console_log
                .push("[ERROR] Open a project to package it".to_string());
            return;
        };
        let name = self
            .current_project
            .as_ref()
            .map(|p| p.id.clone())
            .unwrap_or_else(|| "game".to_string());
        let version = self
            .current_project
            .as_ref()
            .map(|p| p.version.clone())
            .unwrap_or_else(|| "0.1.0".to_string());
        let output = root.join(format!("{name}-{version}.kar"));
        match crate::editing::pack_project(&root, &output) {
            Ok(path) => self.console_log.push(format!(
                "[INFO] Packaged the project as {} (version {version})",
                path.display()
            )),
            Err(message) => self.console_log.push(format!("[ERROR] {message}")),
        }
    }

    /// Open the documentation of the project.
    ///
    /// The docs are part of the repository, so the editor shows where they
    /// are instead of opening a browser.
    pub(super) fn open_docs(&mut self) {
        let docs = self
            .project_root
            .as_ref()
            .map(|root| root.join("docs"))
            .unwrap_or_else(|| PathBuf::from("docs"));
        if docs.is_dir() {
            self.console_log
                .push(format!("[INFO] The documentation is in {}", docs.display()));
        } else {
            self.console_log.push(format!(
                "[INFO] The documentation is in {} (the folder does not exist yet)",
                docs.display()
            ));
        }
    }

    pub(super) fn restore_scene_camera(
        &mut self,
        scene_id: &str,
        camera: Option<Option<kiln_core::camera::CameraSettings>>,
    ) {
        if let (Some(project), Some(camera)) = (self.current_project.as_mut(), camera) {
            if let Some(camera) = camera {
                project.cameras.insert(scene_id.into(), camera);
            } else {
                project.cameras.remove(scene_id);
            }
        }
    }

    /// Undo the last scene edit.
    pub fn undo(&mut self) -> Result<(), String> {
        if self.shell.collider_gizmo.cancel() {
            return Ok(());
        }
        self.finish_transform_edit();
        self.require_edit_mode()?;
        let current = self.scene_from_world();
        let camera = self
            .current_project
            .as_ref()
            .and_then(|project| project.cameras.get(&current.id))
            .cloned();
        let Some((previous, camera)) = self.scenes.history.undo_document(current, camera) else {
            return Err("Nothing to undo".to_string());
        };
        self.restore_scene_camera(&previous.id, camera);
        self.apply_scene(previous)
    }

    /// Redo the last undone scene edit.
    pub fn redo(&mut self) -> Result<(), String> {
        if self.shell.collider_gizmo.cancel() {
            return Ok(());
        }
        self.finish_transform_edit();
        self.require_edit_mode()?;
        let current = self.scene_from_world();
        let camera = self
            .current_project
            .as_ref()
            .and_then(|project| project.cameras.get(&current.id))
            .cloned();
        let Some((next, camera)) = self.scenes.history.redo_document(current, camera) else {
            return Err("Nothing to redo".to_string());
        };
        self.restore_scene_camera(&next.id, camera);
        self.apply_scene(next)
    }

    pub(super) fn apply_component_command(
        &mut self,
        command: ComponentCommand,
    ) -> Result<(), String> {
        self.require_edit_mode()?;
        self.finish_transform_edit();
        if self.scenes.active_id() != Some(command.scene_id.as_str()) {
            return Err("Component command targets an inactive scene".into());
        }
        let count = self
            .world
            .world_ref()
            .query::<(hecs::Entity, &SourceId)>()
            .iter()
            .filter(|(_, source)| source.0 == command.entity_id)
            .count();
        if count != 1 {
            return Err("Entity identity is missing or ambiguous".into());
        }
        let mut scene = self.scene_from_world();
        let project = self.current_project.as_ref().ok_or("No project loaded")?;
        let refresh_textures = matches!(&command.edit, ComponentEdit::SetSpriteReferences { .. });
        if command.execute(&mut scene, project, &mut self.scenes.history)? {
            if refresh_textures {
                self.apply_scene_with_texture_refresh(scene)?;
            } else {
                self.apply_scene(scene)?;
            }
        }
        Ok(())
    }

    pub(super) fn apply_entity_command(
        &mut self,
        command: crate::entity_command::EntityCommand,
    ) -> Result<(), String> {
        self.require_edit_mode()?;
        self.finish_transform_edit();
        if self.scenes.active_id() != Some(command.scene_id.as_str()) {
            return Err("Hierarchy command targets an inactive scene".into());
        }
        let mut scene = self.scene_from_world();
        let project = self.current_project.as_ref().ok_or("No project loaded")?;
        let deleted = match &command.edit {
            crate::entity_command::EntityEdit::Delete { entity_id } => Some(entity_id.as_str()),
            _ => None,
        };
        let before_count = scene.entities.len();
        let selected = command.execute(&mut scene, project, &mut self.scenes.history)?;
        let pasted_ids = matches!(
            &command.edit,
            crate::entity_command::EntityEdit::Paste { .. }
        )
        .then(|| {
            scene.entities[before_count..]
                .iter()
                .map(|entity| entity.id.clone())
                .collect::<Vec<_>>()
        });
        if matches!(
            command.edit,
            crate::entity_command::EntityEdit::CreateSprite { .. }
        ) {
            self.apply_scene_with_texture_refresh(scene)?;
        } else {
            self.apply_scene(scene)?;
        }
        if deleted.is_some_and(|id| self.hierarchy_panel.selected_entity_id() == Some(id)) {
            self.hierarchy_panel.clear_selection();
        }
        if let Some(id) = selected {
            self.selected_entity = self.entity_id_to_hecs.get(&id).copied();
            self.hierarchy_panel.select(&id);
        }
        if let Some(ids) = pasted_ids {
            self.hierarchy_panel.select_many(&ids);
        }
        Ok(())
    }

    pub(super) fn prefab_apply_snapshot(&self) -> Result<PrefabApplySnapshot, String> {
        let project = self.current_project.as_ref().ok_or("No project loaded")?;
        let project_path = self
            .project_path
            .clone()
            .ok_or("Save or open a project before applying a prefab instance")?;
        Ok(PrefabApplySnapshot {
            project_path,
            prefabs: project.prefabs.clone(),
            scenes: project.scenes.clone(),
        })
    }

    pub(super) fn apply_prefab_instance(&mut self, entity_id: &str) -> Result<(), String> {
        self.require_edit_mode()?;
        self.finish_transform_edit();
        let Some(scene_id) = self.scenes.active_id().map(str::to_owned) else {
            return Err("Open a scene before applying a prefab instance".into());
        };
        let scene = self.scene_from_world();
        let index = scene
            .entities
            .iter()
            .position(|entity| entity.id == entity_id)
            .ok_or("Prefab instance is missing from the active scene")?;
        if !scene.entities[index]
            .components
            .iter()
            .any(|component| matches!(component, kiln_core::Component::PrefabInstance { .. }))
        {
            return Err("Selected entity is not a prefab instance".into());
        }
        let mut before = self.prefab_apply_snapshot()?;
        before.scenes.insert(scene_id.clone(), scene);
        let project = self.current_project.as_mut().ok_or("No project loaded")?;
        let mut staged = project.clone();
        staged.scenes = before.scenes.clone();
        let updated_prefab =
            crate::editing::apply_prefab_instance_to_definition(&mut staged, &scene_id, entity_id)?;
        *project = staged;
        self.prefab_apply_redo.clear();
        self.prefab_editor
            .state
            .replace_prefabs(project.prefabs.clone());
        crate::editing::update_prefab_instances(&mut self.world, &updated_prefab);
        let updated_scene = project
            .scenes
            .get(&scene_id)
            .cloned()
            .ok_or("Active scene is missing")?;
        self.apply_scene(updated_scene)?;
        let after = self.prefab_apply_snapshot()?;
        self.prefab_apply_undo
            .push(PrefabApplyHistoryEntry { before, after });
        Ok(())
    }

    pub(super) fn restore_prefab_snapshot(
        &mut self,
        snapshot: PrefabApplySnapshot,
    ) -> Result<(), String> {
        if self.project_path.as_ref() != Some(&snapshot.project_path) {
            return Err("Prefab apply history belongs to a different project".into());
        }
        let Some(project) = self.current_project.as_mut() else {
            return Err("No project loaded".into());
        };
        project.prefabs = snapshot.prefabs;
        project.scenes = snapshot.scenes;
        self.prefab_editor
            .state
            .replace_prefabs(project.prefabs.clone());
        let scene_id = self.scenes.active_id().ok_or("No active scene")?;
        let scene = project
            .scenes
            .get(scene_id)
            .cloned()
            .ok_or("Active scene is missing")?;
        self.apply_scene(scene)
    }

    pub(super) fn undo_prefab_apply(&mut self) -> Result<(), String> {
        let entry = self
            .prefab_apply_undo
            .last()
            .cloned()
            .ok_or("No prefab apply to undo")?;
        let current = self.prefab_apply_snapshot()?;
        if !prefab_snapshots_match(&current, &entry.after) {
            return Err(
                "Project content changed after Apply Overrides; undo was not applied".into(),
            );
        }
        self.restore_prefab_snapshot(entry.before.clone())?;
        self.prefab_apply_undo.pop();
        self.prefab_apply_redo.push(entry);
        Ok(())
    }

    pub(super) fn redo_prefab_apply(&mut self) -> Result<(), String> {
        let entry = self
            .prefab_apply_redo
            .last()
            .cloned()
            .ok_or("No prefab apply to redo")?;
        let current = self.prefab_apply_snapshot()?;
        if !prefab_snapshots_match(&current, &entry.before) {
            return Err(
                "Project content changed after undoing Apply Overrides; redo was not applied"
                    .into(),
            );
        }
        self.restore_prefab_snapshot(entry.after.clone())?;
        self.prefab_apply_redo.pop();
        self.prefab_apply_undo.push(entry);
        Ok(())
    }

    pub(super) fn rename_project_asset(
        &mut self,
        old_path: &str,
        new_path: &str,
    ) -> Result<(), String> {
        if old_path != new_path
            && self
                .current_project
                .as_ref()
                .is_some_and(|p| p.asset_ids.contains_key(new_path))
        {
            return Err(
                "The destination is already registered to an asset; choose an unused path".into(),
            );
        }
        self.finish_transform_edit();
        if self.current_project.is_none() {
            return Err("Open a project before moving an asset".into());
        }
        let active = self.scenes.active_id().map(str::to_owned);
        let current_scene = active.as_deref().map(|_| self.scene_from_world());
        let root = self
            .asset_browser
            .root()
            .ok_or("No project asset root")?
            .to_path_buf();
        let old_cached_path = root.join(old_path).canonicalize().ok();
        let new_full_path = root.join(new_path);
        let source_move = std::path::Path::new(old_path)
            .extension()
            .is_some_and(|e| e == "ks")
            || std::path::Path::new(new_path)
                .extension()
                .is_some_and(|e| e == "ks");
        if source_move {
            self.shell.script_editor.require_saved()?;
        }
        let loaded_source = self.shell.script_editor.loaded_path().to_owned();
        let source_updates =
            crate::source_move::move_asset(&mut self.asset_browser, old_path, new_path)?;
        if source_move && !loaded_source.is_empty() {
            let path = if loaded_source == old_path {
                new_path
            } else {
                &loaded_source
            };
            if let Err(error) = self.shell.script_editor.open(&root, path) {
                self.console_log.push(format!(
                    "[WARN] Source moved, but open script could not reload: {error}"
                ));
            }
        }
        let mut cache = kiln_assets::AssetCache::new(root.join(".kiln-cache"));
        if let Err(error) = cache.load() {
            self.console_log.push(format!(
                "[WARN] Asset moved, but import cache could not be loaded: {error}"
            ));
        } else {
            if let Some(old) = old_cached_path {
                if let Err(error) = cache.rename_cached_path(&old, &new_full_path) {
                    self.console_log.push(format!(
                        "[WARN] Asset moved, but cache tracking could not be updated: {error}"
                    ));
                }
            }
            let _ = cache.import(&new_full_path);
            if let Err(error) = cache.save() {
                self.console_log.push(format!(
                    "[WARN] Asset moved, but import cache could not be saved: {error}"
                ));
            }
        }
        let project = self.current_project.as_mut().ok_or("No project loaded")?;
        if let (Some(scene_id), Some(scene)) = (active.as_ref(), current_scene) {
            project.scenes.insert(scene_id.clone(), scene);
        }
        let updated = crate::editing::rewrite_asset_references(project, old_path, new_path);
        self.prefab_editor
            .state
            .replace_prefabs(project.prefabs.clone());
        if let Some(scene_id) = active {
            if let Some(scene) = project.scenes.get(&scene_id).cloned() {
                self.apply_scene_with_texture_refresh(scene)?;
            }
        } else {
            self.upload_scene_textures();
        }
        self.console_log.push(format!(
            "[INFO] Moved asset {old_path} to {new_path} and updated {updated} references and {source_updates} source files"
        ));
        Ok(())
    }

    /// Apply a scene to the project and the editor world.
    pub(super) fn apply_scene(&mut self, scene: Scene) -> Result<(), String> {
        let selected_source = self.selected_entity.and_then(|entity| {
            self.world
                .world_ref()
                .get::<&SourceId>(entity)
                .ok()
                .map(|id| id.0.clone())
        });
        let scene_id = scene.id.clone();
        if let Some(project) = &mut self.current_project {
            project.scenes.insert(scene_id, scene);
        }
        self.load_project_scene();
        self.selected_entity =
            selected_source.and_then(|id| self.entity_id_to_hecs.get(&id).copied());
        Ok(())
    }

    pub(super) fn apply_scene_with_texture_refresh(&mut self, scene: Scene) -> Result<(), String> {
        let selected_source = self.selected_entity.and_then(|entity| {
            self.world
                .world_ref()
                .get::<&SourceId>(entity)
                .ok()
                .map(|id| id.0.clone())
        });
        let scene_id = scene.id.clone();
        if let Some(project) = &mut self.current_project {
            project.scenes.insert(scene_id, scene);
        }
        self.upload_scene_textures();
        self.load_project_scene();
        self.selected_entity =
            selected_source.and_then(|id| self.entity_id_to_hecs.get(&id).copied());
        Ok(())
    }

    /// Load a scene into the current world.
    pub fn load_scene(&mut self) -> Result<(), String> {
        self.finish_transform_edit();
        self.require_edit_mode()?;
        self.capture_active_scene()?;
        self.reset_scene_view();
        Ok(())
    }

    pub(super) fn require_edit_mode(&self) -> Result<(), String> {
        if self.play.is_some() {
            return Err("Stop play mode before changing scene documents".into());
        }
        Ok(())
    }

    pub(super) fn capture_active_scene(&mut self) -> Result<(), String> {
        let scene = self.scene_from_world();
        let project = self.current_project.as_mut().ok_or("No project loaded")?;
        self.scenes.capture(project, scene)
    }

    pub(super) fn reset_scene_view(&mut self) {
        self.selected_entity = None;
        self.rename_input = None;
        self.role_input = None;
        self.sprite_reference_input = None;
        self.hierarchy_panel.clear_selection();
        self.gizmo = GizmoState::default();
        self.load_project_scene();
    }

    pub(super) fn change_scene(&mut self, action: SceneAction) -> Result<(), String> {
        self.finish_transform_edit();
        self.require_edit_mode()?;
        let current = self.scenes.active_id().map(|_| self.scene_from_world());
        if let SceneAction::Close(index) = &action {
            if *index >= self.scenes.tabs.len() {
                return Err("Unknown scene tab".into());
            }
            if self.scenes.tabs.len() == 1 {
                return Err("Keep at least one scene tab open".into());
            }
            if let Some(project) = self.current_project.as_ref() {
                self.scenes.refresh_dirty(project, current.as_ref());
            }
            if self.scenes.tabs[*index].dirty {
                self.scene_close_prompt = Some(SceneClosePrompt {
                    index: *index,
                    save_error: None,
                });
                return Ok(());
            }
        }
        let project = self.current_project.as_mut().ok_or("No project loaded")?;
        match action {
            SceneAction::Open(id) => {
                self.scenes
                    .open_scene(project, current.ok_or("No active scene")?, &id)?
            }
            SceneAction::Create => self.scenes.create(project, current)?,
            SceneAction::Duplicate => self
                .scenes
                .duplicate(project, current.ok_or("No active scene")?)?,
            SceneAction::Switch(index) => {
                self.scenes
                    .switch(project, current.ok_or("No active scene")?, index)?
            }
            SceneAction::Close(index) => {
                self.scenes
                    .close(project, current.ok_or("No active scene")?, index)?
            }
        }
        self.reset_scene_view();
        Ok(())
    }

    pub(super) fn resolve_scene_close(&mut self, decision: SaveDecision) -> Result<(), String> {
        let Some(prompt) = self.scene_close_prompt.clone() else {
            return Ok(());
        };
        match decision {
            SaveDecision::Cancel => {
                self.scene_close_prompt = None;
                Ok(())
            }
            SaveDecision::Save => {
                if let Err(error) = self.save_project() {
                    if let Some(prompt) = self.scene_close_prompt.as_mut() {
                        prompt.save_error = Some(error);
                    }
                    return Ok(());
                }
                self.scene_close_prompt = None;
                self.change_scene(SceneAction::Close(prompt.index))
            }
            SaveDecision::Discard => {
                self.finish_transform_edit();
                self.require_edit_mode()?;
                let current = self.scene_from_world();
                let project = self.current_project.as_mut().ok_or("No project loaded")?;
                self.scenes
                    .discard_and_close(project, current, prompt.index)?;
                self.scene_close_prompt = None;
                self.reset_scene_view();
                Ok(())
            }
        }
    }

    pub(super) fn resolve_recovery(&mut self, restore: bool) -> Result<(), String> {
        let Some(prompt) = self.pending_recovery.as_ref() else {
            return Ok(());
        };
        if !restore {
            crate::recovery::clear(&prompt.project_path)?;
            self.pending_recovery = None;
            self.last_autosave = Instant::now();
            return Ok(());
        }
        let snapshot = prompt.snapshot.as_ref().map_err(Clone::clone)?;
        let mut recovered_project = snapshot.project.clone();
        let root = prompt
            .project_path
            .parent()
            .ok_or("Missing project directory")?;
        for message in kiln_assets::atlas_project::recover(&mut recovered_project, root) {
            log::warn!("{message}");
            self.console_log.push(format!("[WARN] {message}"));
        }
        let saved_project = self.current_project.clone().ok_or("No project loaded")?;
        let recovered_script = snapshot
            .script
            .as_ref()
            .map(|draft| {
                crate::script_editor::ScriptEditor::from_recovery(
                    prompt
                        .project_path
                        .parent()
                        .ok_or("Missing project directory")?,
                    draft,
                )
            })
            .transpose()?;
        self.pending_recovery = None;
        {
            self.current_project = Some(recovered_project.clone());
            self.scenes = SceneWorkspace::open(&recovered_project);
            self.scenes.set_saved_baselines(&saved_project);
            self.lifecycle.mark_saved(&saved_project);
            self.upload_scene_textures();
            self.reset_scene_view();
            if let Some(editor) = recovered_script {
                self.shell.script_editor = editor;
            }
            self.console_log
                .push("[INFO] Recovered unsaved project changes".into());
        }
        Ok(())
    }
}
