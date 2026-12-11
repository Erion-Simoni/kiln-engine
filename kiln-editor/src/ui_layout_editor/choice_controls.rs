//! Apply/Cancel drafts for bounded choice data and decorative numeric ranges.
use super::*;
use kiln_core::ui::{UiDropdown, UiOption, UiProgress};

#[derive(Clone, PartialEq)]
enum ControlData {
    Dropdown(UiDropdown),
    Scroll(kiln_core::ui::UiScroll),
    List(kiln_core::ui::UiList),
    Progress(UiProgress),
    Image {
        resource: String,
        fit: kiln_core::ui::UiImageFit,
    },
}
impl ControlData {
    fn read(w: &UiWidget) -> Option<Self> {
        match w.kind {
            UiKind::Scroll => Some(Self::Scroll(w.scroll.clone())),
            UiKind::List => Some(Self::List(w.list.clone())),
            UiKind::Dropdown => Some(Self::Dropdown(w.dropdown.clone())),
            UiKind::Progress => Some(Self::Progress(w.progress.clone())),
            UiKind::Image => Some(Self::Image {
                resource: w.image.clone(),
                fit: w.image_fit,
            }),
            _ => None,
        }
    }
    fn apply(&self, w: &mut UiWidget) {
        match self {
            Self::Scroll(data) => w.scroll = data.clone(),
            Self::List(data) => w.list = data.clone(),
            Self::Dropdown(data) => w.dropdown = data.clone(),
            Self::Progress(data) => w.progress = data.clone(),
            Self::Image { resource, fit } => {
                w.image = resource.clone();
                w.image_fit = *fit;
            }
        }
    }
}
pub(super) struct ControlDraft {
    screen: String,
    widget: String,
    baseline: ControlData,
    value: ControlData,
    error: Option<String>,
}
impl UiLayoutEditorState {
    pub(super) fn inspect_choice_control(
        &mut self,
        ui: &mut egui::Ui,
        w: &mut UiWidget,
        doc: &UiDocument,
    ) {
        let Some(data) = ControlData::read(w) else {
            self.control_draft = None;
            return;
        };
        if self.control_draft.as_ref().is_none_or(|d| {
            d.screen != self.selected_screen || d.widget != w.id || d.baseline != data
        }) {
            self.control_draft = Some(ControlDraft {
                screen: self.selected_screen.clone(),
                widget: w.id.clone(),
                baseline: data.clone(),
                value: data,
                error: None,
            });
        }
        let draft = self.control_draft.as_mut().unwrap();
        let name = match &mut draft.value {
            ControlData::Scroll(data) => {
                ui.label("Scroll draft: content height and initial position apply together");
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut data.content_height)
                            .prefix("Content height ")
                            .range(0.0..=1_000_000.0),
                    );
                    ui.add(
                        egui::DragValue::new(&mut data.offset)
                            .prefix("Position ")
                            .speed(0.01)
                            .range(0.0..=1.0),
                    );
                });
                "Scroll"
            }
            ControlData::List(data) => {
                super::list_editor::draft(ui, &w.id, data);
                "List"
            }
            ControlData::Image { resource, fit } => {
                ui.label("Image draft: Apply commits resource and fit together");
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt(("widget_image", &w.id))
                        .selected_text(format!("Resource: {resource}"))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(resource, String::new(), "Empty");
                            for id in doc.images.keys() {
                                ui.selectable_value(resource, id.clone(), id);
                            }
                        });
                    egui::ComboBox::from_id_salt(("widget_image_fit", &w.id))
                        .selected_text(format!("Fit: {fit:?}"))
                        .show_ui(ui, |ui| {
                            for value in [
                                kiln_core::ui::UiImageFit::Contain,
                                kiln_core::ui::UiImageFit::Cover,
                                kiln_core::ui::UiImageFit::Stretch,
                            ] {
                                ui.selectable_value(fit, value, format!("{value:?}"));
                            }
                        });
                });
                "Image"
            }
            ControlData::Progress(p) => {
                ui.label("Progress draft: Apply commits bounds and value together");
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut p.minimum)
                            .prefix("Min ")
                            .range(-1_000_000.0..=1_000_000.0),
                    );
                    ui.add(
                        egui::DragValue::new(&mut p.maximum)
                            .prefix("Max ")
                            .range(-1_000_000.0..=1_000_000.0),
                    );
                    ui.add(
                        egui::DragValue::new(&mut p.value)
                            .prefix("Value ")
                            .range(-1_000_000.0..=1_000_000.0),
                    );
                });
                "Progress"
            }
            ControlData::Dropdown(d) => {
                ui.label("Dropdown draft: stable IDs, labels and enabled choices (maximum 8)");
                let mut remove = None;
                egui::Grid::new(("dropdown_options", &w.id))
                    .num_columns(4)
                    .show(ui, |ui| {
                        ui.label("ID");
                        ui.label("Label");
                        ui.label("Enabled");
                        ui.end_row();
                        for (index, option) in d.options.iter_mut().enumerate() {
                            ui.add_sized(
                                [130.0, 24.0],
                                egui::TextEdit::singleline(&mut option.id)
                                    .id_salt(("option_id", index))
                                    .desired_width(130.0),
                            );
                            ui.add_sized(
                                [220.0, 24.0],
                                egui::TextEdit::singleline(&mut option.text)
                                    .id_salt(("option_label", index))
                                    .desired_width(220.0),
                            );
                            ui.checkbox(&mut option.enabled, "");
                            if ui.small_button("Remove").clicked() {
                                remove = Some(index);
                            }
                            ui.end_row();
                        }
                    });
                if let Some(index) = remove {
                    let removed = d.options.remove(index);
                    if d.selected == removed.id {
                        d.selected.clear();
                    }
                }
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(d.options.len() < 8, egui::Button::new("Add option"))
                        .clicked()
                    {
                        let id = (0..=8)
                            .map(|n| format!("option_{n}"))
                            .find(|id| !d.options.iter().any(|o| o.id == *id))
                            .unwrap();
                        d.options.push(UiOption {
                            id,
                            text: "New option".into(),
                            enabled: true,
                        });
                    }
                    egui::ComboBox::from_id_salt(("dropdown_selection", &w.id))
                        .selected_text(format!("Selected: {}", d.selected))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut d.selected, String::new(), "None");
                            for option in &d.options {
                                ui.selectable_value(&mut d.selected, option.id.clone(), &option.id);
                            }
                        });
                });
                "Dropdown"
            }
        };
        let mut cancel = false;
        ui.horizontal(|ui| {
            if ui.button(format!("Apply {name}")).clicked() {
                let mut candidate = doc.clone();
                let target = candidate
                    .screens
                    .get_mut(&draft.screen)
                    .unwrap()
                    .widgets
                    .iter_mut()
                    .find(|target| target.id == w.id)
                    .unwrap();
                *target = w.clone();
                draft.value.apply(target);
                match candidate.validate() {
                    Ok(()) => {
                        draft.value.apply(w);
                        draft.baseline = draft.value.clone();
                        draft.error = None;
                    }
                    Err(error) => draft.error = Some(error),
                }
            }
            cancel = ui.button(format!("Cancel {name} Edit")).clicked();
        });
        if let Some(error) = &draft.error {
            ui.colored_label(Color32::YELLOW, error);
        }
        if cancel {
            self.control_draft = None;
        }
    }
}
