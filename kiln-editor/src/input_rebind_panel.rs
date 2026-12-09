//! Project input defaults with fresh-key capture and owner-scoped document history.
use egui::{Color32, RichText, ScrollArea, Ui};
use kiln_core::Project;
use kiln_input::{Action, ActionMap, Binding, BindingType};

/// Transient capture and bounded history for authored project input defaults.
#[derive(Debug, Default)]
pub struct InputRebindPanel {
    owner: String,
    last: Option<ActionMap>,
    undo: Vec<ActionMap>,
    redo: Vec<ActionMap>,
    capture: Option<(String, usize)>,
    error: Option<String>,
}
impl InputRebindPanel {
    /// Start with no selected project or pending capture.
    pub fn new() -> Self {
        Self::default()
    }
    /// Capture owns keyboard shortcuts until a fresh key or cancellation.
    pub fn is_capturing(&self) -> bool {
        self.capture.is_some()
    }
    fn remember(&mut self, before: ActionMap) {
        self.undo.push(before);
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
    /// Atomic project-default edit, shared with validation/history acceptance tests.
    pub fn edit(
        &mut self,
        project: &mut Project,
        apply: impl FnOnce(&mut ActionMap),
    ) -> Result<(), String> {
        let before = project.action_map.clone();
        let mut candidate = before.clone();
        apply(&mut candidate);
        candidate.validate()?;
        if candidate != before {
            self.remember(before);
            project.action_map = candidate;
        }
        self.last = Some(project.action_map.clone());
        Ok(())
    }
    /// Restore one complete input-map edit and cancel pending capture.
    pub fn undo(&mut self, project: &mut Project) -> bool {
        self.capture = None;
        if let Some(map) = self.undo.pop() {
            self.redo
                .push(std::mem::replace(&mut project.action_map, map));
            self.last = Some(project.action_map.clone());
            true
        } else {
            false
        }
    }
    /// Reapply one undone input-map edit.
    pub fn redo(&mut self, project: &mut Project) -> bool {
        self.capture = None;
        if let Some(map) = self.redo.pop() {
            self.undo
                .push(std::mem::replace(&mut project.action_map, map));
            self.last = Some(project.action_map.clone());
            true
        } else {
            false
        }
    }
    /// Both input panels edit the project; these defaults are not player overrides.
    pub fn render(&mut self, ui: &mut Ui, project: &mut Project) {
        if self.owner != project.id
            || self
                .last
                .as_ref()
                .is_some_and(|map| *map != project.action_map)
        {
            self.capture = None;
            self.undo.clear();
            self.redo.clear();
            self.error = None;
        }
        self.owner.clone_from(&project.id);
        ui.heading("Input Rebinding");
        ui.label("Project defaults. Save Project preserves bindings.");
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!self.undo.is_empty(), egui::Button::new("Undo Bindings"))
                .clicked()
            {
                self.undo(project);
            }
            if ui
                .add_enabled(!self.redo.is_empty(), egui::Button::new("Redo Bindings"))
                .clicked()
            {
                self.redo(project);
            }
        });
        let before = project.action_map.clone();
        if self.capture.is_some() {
            self.wait_for_key(ui, &mut project.action_map);
        } else {
            self.actions(ui, &mut project.action_map);
        }
        if let Err(error) = project.action_map.validate() {
            project.action_map = before.clone();
            self.error = Some(error);
        }
        if before != project.action_map {
            self.remember(before);
        }
        if let Some(error) = &self.error {
            ui.colored_label(Color32::YELLOW, error);
        }
        self.last = Some(project.action_map.clone());
    }
    fn actions(&mut self, ui: &mut Ui, map: &mut ActionMap) {
        let mut actions: Vec<Action> = map.actions().cloned().collect();
        actions.sort_by(|a, b| a.id.cmp(&b.id));
        ScrollArea::vertical().show(ui, |ui| {
            for action in actions {
                ui.separator();
                ui.horizontal(|ui| {
                    ui.strong(&action.name);
                    ui.label(format!("({})", action.id));
                });
                for (index, binding) in action.bindings.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.button(binding.label()).clicked() {
                            self.capture = Some((action.id.clone(), index));
                        }
                        if ui.small_button("Remove").clicked() {
                            if let Some(action) = map.get_action_mut(&action.id) {
                                action.bindings.remove(index);
                            }
                        }
                    });
                }
                if ui
                    .add_enabled(
                        action.bindings.len() < kiln_core::input::MAX_ACTION_BINDINGS,
                        egui::Button::new("+ Add Binding"),
                    )
                    .clicked()
                {
                    self.capture = Some((action.id.clone(), action.bindings.len()));
                }
            }
            ui.separator();
            if ui
                .add_enabled(
                    map.actions.len() < kiln_core::input::MAX_INPUT_ACTIONS,
                    egui::Button::new("Add New Action"),
                )
                .clicked()
            {
                if let Some(id) = (0..=kiln_core::input::MAX_INPUT_ACTIONS)
                    .map(|n| format!("action_{n}"))
                    .find(|id| !map.actions.contains_key(id))
                {
                    map.add_action(Action::new(&id, &id));
                }
            }
        });
    }
    fn wait_for_key(&mut self, ui: &mut Ui, map: &mut ActionMap) {
        ui.label(RichText::new("Press a key combination...").color(Color32::YELLOW));
        ui.label("Escape cancels. Release held keys before pressing a new key.");
        let (focused, events) = ui.input(|i| (i.focused, i.events.clone()));
        if !focused
            || ui.button("Cancel Binding").clicked()
            || events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::Key {
                        key: egui::Key::Escape,
                        pressed: true,
                        ..
                    }
                )
            })
        {
            self.capture = None;
            return;
        }
        for event in events {
            if let egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } = event
            {
                if matches!(key, egui::Key::F5 | egui::Key::F9) {
                    continue;
                }
                ui.input_mut(|input| {
                    input.consume_key(modifiers, key);
                });
                let binding = Binding {
                    binding_type: BindingType::Key(kiln_core::input::normalized_key(&format!(
                        "{key:?}"
                    ))),
                    ctrl: modifiers.ctrl,
                    shift: modifiers.shift,
                    alt: modifiers.alt,
                };
                if let Err(error) = binding.validate() {
                    self.error = Some(error);
                    return;
                }
                if let Some((id, index)) = self.capture.take() {
                    if let Some(action) = map.get_action_mut(&id) {
                        if index == action.bindings.len() {
                            action.bindings.push(binding);
                        } else if let Some(old) = action.bindings.get_mut(index) {
                            *old = binding;
                        }
                    }
                }
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn project() -> Project {
        let mut p = Project::default();
        p.action_map.add_action(
            Action::new("fire", "Fire")
                .with_binding(Binding::new(BindingType::Key("Space".into()))),
        );
        p
    }
    fn frame(
        ctx: &egui::Context,
        panel: &mut InputRebindPanel,
        p: &mut Project,
        events: Vec<egui::Event>,
    ) {
        let _ = ctx.run(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| panel.render(ui, p));
            },
        );
    }
    fn key(key: egui::Key, repeat: bool) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat,
            modifiers: egui::Modifiers::CTRL,
        }
    }
    #[test]
    fn fresh_chord_is_one_undo_and_escape_never_rebinds() {
        let mut p = project();
        let before = p.action_map.clone();
        let mut panel = InputRebindPanel::new();
        let ctx = egui::Context::default();
        frame(&ctx, &mut panel, &mut p, vec![]);
        panel.capture = Some(("fire".into(), 0));
        frame(
            &ctx,
            &mut panel,
            &mut p,
            vec![key(egui::Key::Escape, false)],
        );
        assert_eq!(p.action_map, before);
        assert!(panel.capture.is_none());
        assert!(!panel.undo(&mut p));
        frame(&ctx, &mut panel, &mut p, vec![key(egui::Key::J, false)]);
        panel.capture = Some(("fire".into(), 0));
        frame(&ctx, &mut panel, &mut p, vec![key(egui::Key::J, true)]);
        assert_eq!(p.action_map, before);
        assert!(panel.capture.is_some());
        let mut released = key(egui::Key::J, false);
        if let egui::Event::Key { pressed, .. } = &mut released {
            *pressed = false;
        }
        frame(&ctx, &mut panel, &mut p, vec![released]);
        frame(&ctx, &mut panel, &mut p, vec![key(egui::Key::J, false)]);
        assert_eq!(p.action_map.actions["fire"].bindings[0].label(), "Ctrl + J");
        let after = p.action_map.clone();
        assert!(panel.undo(&mut p));
        assert_eq!(p.action_map, before);
        assert!(panel.redo(&mut p));
        assert_eq!(p.action_map, after);
        p.id = "another".into();
        frame(&ctx, &mut panel, &mut p, vec![]);
        assert!(!panel.undo(&mut p));
    }
}
