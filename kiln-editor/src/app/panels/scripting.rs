//! Scripting dock panel rendering.
use super::*;
impl TabViewer<'_> {
    pub(super) fn panel_graph_editor(&mut self, ui: &mut egui::Ui) {
        if let Some(play) = self.play.as_ref() {
            ui.collapsing("Last executed node values (scene script)", |ui| {
                for id in self.graph.graph.nodes.keys() {
                    if let Some(value) = play.slice.root_script_state(&format!("__kiln_graph:{id}"))
                    {
                        ui.monospace(format!("{id}: {value:?}"));
                    }
                }
            });
        }
        let ready = self.play.is_none()
            && !self.project_blocked
            && !self.shell.script_editor.is_dirty()
            && kiln_graph::document::has_visual_header(&self.shell.script_editor.source);
        if ui
            .add_enabled(ready, egui::Button::new("Use for Active Scene"))
            .clicked()
        {
            if let (Some(project), Some(id)) =
                (self.current_project.as_mut(), self.scenes.active_id())
            {
                if let Some(scene) = project.scenes.get_mut(id) {
                    scene.script = Some(self.shell.script_editor.loaded_path().into());
                }
            }
        }
        if let Some(root) = self.asset_browser.root() {
            ui.add_enabled_ui(self.play.is_none() && !self.project_blocked, |ui| {
                crate::graph_editor::render_document(
                    ui,
                    self.graph,
                    &mut self.shell.script_editor,
                    root,
                );
            });
        } else {
            ui.label("Open a project to author gameplay graphs.");
        }
    }
    pub(super) fn panel_debugger_panel(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
                    if let Some(play) = &mut self.play {
                        ui.heading("Live Gameplay Debugger");
                        ui.label(format!("Scene: {}", play.scene_id));
                        let (used, limit) = play.slice.script_instruction_usage();
                        ui.label(format!("Script work this tick: {used} / {limit} instructions"));
                        ui.horizontal(|ui| {
                            if ui
                                .button(if play.clock.paused() {
                                    "Resume"
                                } else {
                                    "Pause"
                                })
                                .clicked()
                            {
                                self.project_requests.push(ProjectRequest::PausePlay);
                            }
                            if ui.button("Step Frame").clicked() {
                                self.project_requests.push(ProjectRequest::StepPlay);
                            }
                            if ui.button("Step Statement").clicked() {
                                play.slice.debug_step_statement();play.clock.request_step();
                            }
                            if ui.button("Restart").on_hover_text("Restart from saved scripts. Save or revert source edits first; compile errors keep the current run.").clicked() {
                                self.project_requests.push(ProjectRequest::RestartPlay);
                            }
                        });
                        if let Some(error) = &play.error {
                            ui.colored_label(egui::Color32::LIGHT_RED, error);
                        }
                        if let Some(stop)=play.slice.source_stop() {
                            ui.colored_label(egui::Color32::LIGHT_BLUE,format!("Source stop: {}:{} ({})",stop.source.path,stop.source.line,stop.owner));
                        }
                        self.debugger_panel.render_live_watches(ui, &play.slice, play.clock.paused() || play.error.is_some());
                        if self.debugger_panel.render_source_breakpoints(ui,&mut play.slice) {play.clock.set_paused(true);}
                        ui.checkbox(&mut self.debugger_panel.show_locals, "Inspect live state and locals");
                        if self.debugger_panel.show_locals {
                            if play.clock.paused() || play.error.is_some() {
                                ui.checkbox(&mut self.debugger_panel.active_locals_only, "Active lexical locals only");
                                ui.label(if self.debugger_panel.active_locals_only { "Current function frame: initialized lexical bindings" } else { "Allocated VM locals (slots may be outside their lexical scope)" });
                                ui.label("Inspection limit: 64 VMs, 128 locals each; containers show counts.");
                                for snapshot in play.slice.live_vm_debug_scoped(self.debugger_panel.active_locals_only) {
                                    ui.collapsing(format!("{} — instruction {}", snapshot.owner, snapshot.instruction), |ui| {
                                        if let Some(location) = snapshot.location { ui.monospace(location); }
                                        ui.label("Call frames: entry to current function");
                                        for frame in snapshot.frames {
                                            ui.monospace(format!("{} @ {}", frame.function, frame.location.unwrap_or_else(|| format!("instruction {}", frame.instruction))));
                                        }
                                        for local in snapshot.locals {
                                            ui.monospace(format!("[{}] {}::{} = {}", local.slot, local.function.as_deref().unwrap_or("<entry>"), local.name, local.value));
                                        }
                                        if snapshot.omitted_locals > 0 { ui.label(format!("{} locals omitted", snapshot.omitted_locals)); }
                                    });
                                }
                            } else {
                                ui.label("Pause to inspect VM locals.");
                            }
                            for entity in play.slice.entity_script_debug() {
                                ui.collapsing(
                                    format!(
                                        "{} — {} ({})",
                                        entity.entity_id, entity.path, entity.phase
                                    ),
                                    |ui| {
                                        for (name, value) in entity.values {
                                            ui.monospace(format!("{name} = {value:?}"));
                                        }
                                    },
                                );
                            }
                        }
                    } else {
                        ui.heading("KilnScript Debugger");
                        ui.add_space(8.0);
                        ui.label("Start a play session to use the debugger.");
                    }
                });
    }
    pub(super) fn panel_script_editor(&mut self, ui: &mut egui::Ui) {
        if self.editing_locked() {
            ui.disable();
        }
        if let Some(root) = self.asset_browser.root() {
            let path = self
                .current_project
                .as_ref()
                .and_then(|project| {
                    self.scenes
                        .active_id()
                        .and_then(|id| project.scenes.get(id))
                })
                .and_then(|scene| scene.script.as_deref())
                .unwrap_or("scripts/main.ks");
            self.shell.script_editor.render(ui, root, path);
        } else {
            ui.label("Open a project to edit gameplay scripts.");
        }
    }
}
