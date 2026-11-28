//! Animation dock panel rendering.
use super::*;
impl TabViewer<'_> {
    pub(super) fn panel_tilemap_editor(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            if self.editing_locked() {
                ui.disable();
            }
            if let Some(project) = self.current_project.as_mut() {
                let before =
                    serde_json::to_value((&project.tilemaps, &project.tilesets, &project.terrains))
                        .ok();
                crate::tilemap_editor::show_with_root(
                    ui,
                    self.tilemap_editor,
                    project,
                    self.asset_browser.root(),
                );
                if before
                    != serde_json::to_value((
                        &project.tilemaps,
                        &project.tilesets,
                        &project.terrains,
                    ))
                    .ok()
                {
                    self.project_requests.push(ProjectRequest::RefreshVisuals);
                }
            } else {
                ui.heading("Tilemap Editor");
                ui.add_space(8.0);
                ui.label("Open a project to author tilemaps.");
            }
        });
    }
    pub(super) fn panel_animation_editor(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().id_salt("animation_workspace_scroll").show(ui, |ui| {
                    if self.editing_locked() {
                        ui.disable();
                    }
                    if let Some(project) = self.current_project.as_mut() {
                        if ui.button("Create Two-Bone Cutout Rig").clicked() {
                            if let Some(scene_id)=self.scenes.active_id(){self.project_requests.push(ProjectRequest::Entity(crate::entity_command::EntityCommand{scene_id:scene_id.into(),edit:crate::entity_command::EntityEdit::CreateCutoutRig{position:[80.0,120.0],length:64.0}}));}
                        }
                        let before = serde_json::to_value(&project.animation_clips).ok();
                        AnimationEditorState::render_with_root(
                            ui,
                            self.anim_editor,
                            &mut project.animation_clips,
                            ui.input(|input| input.stable_dt),
                            self.asset_browser.root(),
                        );
                        if before != serde_json::to_value(&project.animation_clips).ok() {
                            self.project_requests.push(ProjectRequest::RefreshVisuals);
                        }
                        if let Some(scene) = self.scenes.active_id().and_then(|id| project.scenes.get(id)) {
                            let scope = format!("{}:{}", self.asset_browser.root().map(|p|p.display().to_string()).unwrap_or_default(), scene.id);
                            if let Some(source) = self.anim_editor.cutscene.render(ui, scene, (&self.shell.script_editor.source,self.shell.script_editor.loaded_path()), &scope, ui.input(|i|i.stable_dt)) {
                                let result = self.anim_editor.cutscene.draft.validate_assets(project).and_then(|_|self.asset_browser.root().ok_or_else(||"Open a project first".to_owned())).and_then(|root|self.shell.script_editor.stage_cutscene(root,&self.anim_editor.cutscene.path,source));
                                match result {
                                    Ok(()) => {self.anim_editor.cutscene.message="Generated source staged; Save Script, then attach it to one director entity.".into();self.project_requests.push(ProjectRequest::FocusScriptEditor);},
                                    Err(error) => self.anim_editor.cutscene.message=error,
                                }
                            }
                        }
                    } else {
                        ui.heading("Animation Editor");
                        ui.add_space(8.0);
                        ui.label("Open a project to author animations.");
                    }
                });
    }
}
