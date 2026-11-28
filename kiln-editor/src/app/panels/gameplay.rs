//! Gameplay dock panel rendering.
use super::*;
impl TabViewer<'_> {
    pub(super) fn panel_gameplay_editor(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.heading("Gameplay Editor");
            ui.add_space(8.0);

            // Toolbar
            ui.horizontal(|ui| {
                if ui.button("New Dialogue").clicked() {
                    let dialogue = Dialogue::new("new_dialogue".to_string(), "start".to_string());
                    self.gameplay_editor.add_dialogue(dialogue);
                }
                if ui.button("New Quest").clicked() {
                    let quest = Quest::new(
                        "new_quest".to_string(),
                        "quest_name".to_string(),
                        "quest_desc".to_string(),
                    );
                    self.gameplay_editor.add_quest(quest);
                }
                if ui.button("New Data Table").clicked() {
                    let table = DataTable::new("new_table".to_string());
                    self.gameplay_editor.add_data_table(table);
                }
            });

            ui.add_space(8.0);

            // Split view: list panel and detail panel
            ui.horizontal(|ui| {
                // Left panel: list of all gameplay content
                ui.vertical(|ui| {
                    ui.label("Dialogues");
                    for id in self.gameplay_editor.dialogues.keys() {
                        let is_selected =
                            self.gameplay_editor.selected_dialogue.as_ref() == Some(id);
                        if ui.selectable_label(is_selected, id).clicked() {
                            self.gameplay_editor.selected_dialogue = Some(id.clone());
                        }
                    }

                    ui.add_space(8.0);
                    ui.label("Quests");
                    for id in self.gameplay_editor.quests.keys() {
                        let is_selected = self.gameplay_editor.selected_quest.as_ref() == Some(id);
                        if ui.selectable_label(is_selected, id).clicked() {
                            self.gameplay_editor.selected_quest = Some(id.clone());
                        }
                    }

                    ui.add_space(8.0);
                    ui.label("Data Tables");
                    for id in self.gameplay_editor.data_tables.keys() {
                        let is_selected = self.gameplay_editor.selected_table.as_ref() == Some(id);
                        if ui.selectable_label(is_selected, id).clicked() {
                            self.gameplay_editor.selected_table = Some(id.clone());
                        }
                    }
                });

                ui.add_space(8.0);

                // Right panel: detail view
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if let Some(id) = &self.gameplay_editor.selected_dialogue {
                        if let Some(dialogue) = self.gameplay_editor.dialogues.get(id) {
                            ui.heading(format!("Dialogue: {}", dialogue.id));
                            ui.label(format!("Start node: {}", dialogue.start_node));
                            ui.label(format!("Nodes: {}", dialogue.nodes.len()));
                            ui.add_space(8.0);
                            ui.label("Dialogue nodes are edited in the Graph Editor");
                            ui.label("with Dialogue, DialogueChoice, and variable nodes.");
                        }
                    } else if let Some(id) = &self.gameplay_editor.selected_quest {
                        if let Some(quest) = self.gameplay_editor.quests.get(id) {
                            ui.heading(format!("Quest: {}", quest.id));
                            ui.label(format!("Name key: {}", quest.name_key));
                            ui.label(format!("Objectives: {}", quest.objectives.len()));
                            ui.label(format!("Prerequisites: {:?}", quest.prerequisites));
                            ui.add_space(8.0);
                            ui.label("Quest objectives are managed via graph nodes");
                            ui.label("(QuestStart, QuestComplete, QuestObjectiveUpdate).");
                        }
                    } else if let Some(id) = &self.gameplay_editor.selected_table {
                        if let Some(table) = self.gameplay_editor.data_tables.get(id) {
                            ui.heading(format!("Data Table: {}", table.id));
                            ui.label(format!("Columns: {}", table.columns.len()));
                            ui.label(format!("Rows: {}", table.rows.len()));
                            ui.add_space(8.0);
                            ui.label("Import CSV format:");
                            ui.label("Row 1: Column names");
                            ui.label("Row 2: Data types (Integer, Float, String, Boolean)");
                            ui.label("Row 3+: Data values");
                        }
                    } else {
                        ui.label("Select a dialogue, quest, or data table to view details.");
                    }
                });
            });
        });
    }
}
