//! Compact scrolling-list drafts; the caller owns atomic Apply/Cancel/history.
use kiln_core::ui::{UiList, UiOption};
pub(super) fn draft(ui: &mut egui::Ui, id: &str, data: &mut UiList) {
    ui.label("List draft: stable choices and viewport apply together");
    ui.horizontal(|ui| {
        ui.add(
            egui::DragValue::new(&mut data.visible_rows)
                .prefix("Visible rows ")
                .range(1..=12),
        );
        ui.add(
            egui::DragValue::new(&mut data.first_visible)
                .prefix("First row ")
                .range(0..=256),
        );
        egui::ComboBox::from_id_salt(("list_selection", id))
            .selected_text(format!("Selected: {}", data.choices.selected))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut data.choices.selected, String::new(), "None");
                for option in &data.choices.options {
                    ui.selectable_value(&mut data.choices.selected, option.id.clone(), &option.id);
                }
            });
    });
    ui.collapsing(
        format!("List choices ({}/256)", data.choices.options.len()),
        |ui| {
            let mut remove = None;
            egui::ScrollArea::vertical()
                .id_salt(("list_choices", id))
                .max_height(100.0)
                .show(ui, |ui| {
                    egui::Grid::new(("list_options", id))
                        .num_columns(4)
                        .show(ui, |ui| {
                            for (index, option) in data.choices.options.iter_mut().enumerate() {
                                ui.add_sized(
                                    [130.0, 24.0],
                                    egui::TextEdit::singleline(&mut option.id)
                                        .id_salt(("list_id", index)),
                                );
                                ui.add_sized(
                                    [220.0, 24.0],
                                    egui::TextEdit::singleline(&mut option.text)
                                        .id_salt(("list_label", index)),
                                );
                                ui.checkbox(&mut option.enabled, "Enabled");
                                if ui.small_button("Remove").clicked() {
                                    remove = Some(index);
                                }
                                ui.end_row();
                            }
                        });
                });
            if let Some(index) = remove {
                let old = data.choices.options.remove(index);
                if data.choices.selected == old.id {
                    data.choices.selected.clear();
                }
                data.first_visible = data.first_visible.min(data.maximum_first());
            }
            if ui
                .add_enabled(
                    data.choices.options.len() < 256,
                    egui::Button::new("Add list choice"),
                )
                .clicked()
            {
                let name = (0..=256)
                    .map(|i| format!("item_{i}"))
                    .find(|id| !data.choices.options.iter().any(|o| o.id == *id))
                    .unwrap();
                data.choices.options.push(UiOption {
                    id: name,
                    text: "New item".into(),
                    enabled: true,
                });
            }
        },
    );
}
