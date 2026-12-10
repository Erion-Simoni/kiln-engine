//! Shared saved-screen scheduling; gameplay pauses independently from UI callbacks.
use super::*;
use kiln_ui::authored::{UiInput, UiRuntime, UiViewport};

impl SliceHost {
    /// Set a physical pointer/viewport pair. Letterbox bars never hit UI widgets.
    pub fn set_ui_pointer(&mut self, area: [f32; 4], pointer: Option<[f32; 2]>, down: bool) {
        let viewport = UiViewport::new(area, self.ui.document().reference_size);
        self.ui_pointer = pointer.and_then(|point| viewport.logical_point(point));
        self.ui_pointer_down = down;
        self.ui_size = viewport.logical_size;
    }
    /// Queue physical transitions before the next fixed tick (including rapid taps).
    pub fn queue_ui_pointer(&mut self, area: [f32; 4], point: [f32; 2], down: bool) {
        if self.ui_pointer_edges.len() < 64 {
            let point =
                UiViewport::new(area, self.ui.document().reference_size).logical_point(point);
            self.ui_pointer_edges.push((point, down));
        }
    }
    /// Preserve wheel position and bounded row steps until the next UI tick.
    pub fn queue_ui_scroll(&mut self, area: [f32; 4], point: [f32; 2], rows: i32) {
        if rows != 0 && self.ui_scroll_edges.len() < 64 {
            let point =
                UiViewport::new(area, self.ui.document().reference_size).logical_point(point);
            self.ui_scroll_edges.push((point, rows.clamp(-256, 256)));
        }
    }
    pub fn queue_ui_key(&mut self, key: &str) {
        if self.ui_key_edges.len() < 64 {
            self.ui_key_edges.push(key.into());
        }
    }
    pub fn reset_ui_input(&mut self) {
        self.cancel_input_rebind();
        self.ui.reset_input();
        self.ui_key_edges.clear();
        self.ui_pointer_edges.clear();
        self.ui_scroll_edges.clear();
    }
    pub fn ui_runtime(&self) -> &UiRuntime {
        &self.ui
    }
    pub fn ui_runtime_mut(&mut self) -> &mut UiRuntime {
        &mut self.ui
    }
    pub(super) fn call_ui(&mut self, id: u32, args: &[Value]) -> Result<Value, VmError> {
        match id {
            80 => {
                let screen = args[0].as_str().ok_or_else(|| {
                    VmError::HostCallError("ui_show_screen expects a string".into())
                })?;
                self.ui.show(screen).map_err(VmError::HostCallError)?;
                Ok(Value::Bool(true))
            }
            81 => {
                self.ui.close();
                Ok(Value::I64(0))
            }
            82 => Ok(Value::Str(self.ui.active_screen().into())),
            83 => Ok(Value::Str(
                self.ui_event
                    .as_ref()
                    .map(|e| e.name.clone())
                    .unwrap_or_default(),
            )),
            84 => Ok(Value::Str(
                self.ui_event
                    .as_ref()
                    .map(|e| e.widget.clone())
                    .unwrap_or_default(),
            )),
            85 => {
                let key = args[0].as_str().ok_or_else(|| {
                    VmError::HostCallError("ui_set_text expects a widget ID".into())
                })?;
                let text = describe(&args[1]);
                Ok(Value::Bool(self.ui.set_text(key, &text)))
            }
            86 | 87 => {
                let key = args[0]
                    .as_str()
                    .ok_or_else(|| VmError::HostCallError("UI flag expects a widget ID".into()))?;
                let value = args[1]
                    .as_bool()
                    .ok_or_else(|| VmError::HostCallError("UI flag expects a boolean".into()))?;
                Ok(Value::Bool(self.ui.set_flag(key, value, id == 86)))
            }
            88 => Ok(Value::Str(
                self.ui_event
                    .as_ref()
                    .map(|e| e.screen.clone())
                    .unwrap_or_default(),
            )),
            155 => {
                let id = args[0].as_str().ok_or_else(|| {
                    VmError::HostCallError("ui_set_options expects a widget ID".into())
                })?;
                let Value::Array(entries) = &args[1] else {
                    return Ok(Value::Bool(false));
                };
                if entries.len() > 256 {
                    return Ok(Value::Bool(false));
                }
                let mut options = Vec::new();
                for entry in entries {
                    let Value::Array(fields) = entry else {
                        return Ok(Value::Bool(false));
                    };
                    let [Value::Str(id), Value::Str(text), Value::Bool(enabled)] =
                        fields.as_slice()
                    else {
                        return Ok(Value::Bool(false));
                    };
                    options.push(kiln_core::ui::UiOption {
                        id: id.clone(),
                        text: text.clone(),
                        enabled: *enabled,
                    });
                }
                Ok(Value::Bool(self.ui.set_options(id, options)))
            }
            146 => {
                let key = args[0].as_str().ok_or_else(|| {
                    VmError::HostCallError("ui_get_value expects a widget ID".into())
                })?;
                Ok(control_value(self.ui.value(key)))
            }
            147 => {
                let key = args[0].as_str().ok_or_else(|| {
                    VmError::HostCallError("ui_set_value expects a widget ID".into())
                })?;
                let value = match &args[1] {
                    Value::Bool(value) => kiln_ui::authored::UiValue::Boolean(*value),
                    Value::Str(value) => kiln_ui::authored::UiValue::Text(value.clone()),
                    value => {
                        let Some(number) = value.to_f64() else {
                            return Ok(Value::Bool(false));
                        };
                        kiln_ui::authored::UiValue::Number(number)
                    }
                };
                Ok(Value::Bool(self.ui.set_value(key, value)))
            }
            148 => Ok(control_value(
                self.ui_event.as_ref().and_then(|event| event.value.clone()),
            )),
            _ => Err(VmError::HostCallError("Unknown saved UI builtin".into())),
        }
    }
}

fn control_value(value: Option<kiln_ui::authored::UiValue>) -> Value {
    match value {
        Some(kiln_ui::authored::UiValue::Number(value)) => Value::F64(value),
        Some(kiln_ui::authored::UiValue::Boolean(value)) => Value::Bool(value),
        Some(kiln_ui::authored::UiValue::Text(value)) => Value::Str(value),
        None => Value::Bool(false),
    }
}

impl SliceSession {
    /// Read the saved UI state used by the shared renderer.
    pub fn host_ui(&self) -> &UiRuntime {
        &self.vm.host().ui
    }

    /// Update screen input/start/UI callbacks before deciding whether to advance gameplay.
    pub(super) fn dispatch_saved_ui(&mut self, world: &mut GameWorld) -> Result<(), VmError> {
        let host = self.vm.host_mut();
        let capture_keys = host.prepare_input_rebind();
        // Process one queued key edge per UI tick. Combining Cancel/Up/Accept
        // loses their order across screen transitions. Suppress held state for
        // keys still waiting in the queue so it cannot overtake those edges.
        let next_key = if host.ui_key_edges.is_empty() {
            None
        } else {
            Some(host.ui_key_edges.remove(0))
        };
        let mut held = if capture_keys {
            Default::default()
        } else {
            host.pressed_keys.clone()
        };
        for pending in &host.ui_key_edges {
            held.remove(if pending == "BackTab" { "Tab" } else { pending });
        }
        let mut input = UiInput::from_keys(held.iter().map(String::as_str));
        if input.next && host.pressed_keys.contains("Shift") {
            input.next = false;
            input.previous = true;
        }
        input.pressed_keys = if capture_keys {
            Vec::new()
        } else {
            next_key.into_iter().collect()
        };
        input.pointer_events = std::mem::take(&mut host.ui_pointer_edges);
        input.scroll_events = std::mem::take(&mut host.ui_scroll_edges);
        input.pointer = host.ui_pointer;
        input.pointer_down = host.ui_pointer_down;
        let size = if host.ui_size[0] > 0.0 {
            host.ui_size
        } else {
            host.ui.document().reference_size
        };
        let mut events = host
            .ui
            .update(input, size)
            .map_err(VmError::HostCallError)?;
        if host.ui.document().screens.is_empty() {
            return Ok(());
        }
        events.extend(
            std::mem::take(&mut host.storage_events)
                .into_iter()
                .map(|name| kiln_ui::authored::UiEvent {
                    screen: host.ui.active_screen().into(),
                    widget: String::new(),
                    name,
                    value: None,
                }),
        );
        let frame = host.frame_count.saturating_add(1);
        let keys = host.pressed_keys.clone();
        let mouse_world = host.mouse_world;
        // Start UI controllers even on an initially paused title screen.
        if self.vm.host().ui.pauses_game() || !events.is_empty() {
            for attached in &mut self.attached {
                if !world
                    .world_ref()
                    .query::<&SourceId>()
                    .iter()
                    .any(|id| id.0 == attached.entity_id)
                {
                    continue;
                }
                attached.frame = frame;
                attached
                    .session
                    .vm
                    .host_mut()
                    .pressed_keys
                    .clone_from(&keys);
                attached.session.vm.host_mut().mouse_world = mouse_world;
                if !attached.started {
                    attached.run(self.vm.host_mut(), "start", world, (0.0, 0.0), 0.0, &[])?;
                    attached.started = true;
                    self.signals
                        .append(&mut attached.session.vm.host_mut().emitted_signals);
                }
            }
        }
        for event in events {
            log::debug!(target:"kiln_runtime::ui","screen={} widget={} event={}",event.screen,event.widget,event.name);
            let host = self.vm.host_mut();
            let old_frame = host.frame_count;
            let old_phase = host.phase.clone();
            host.phase = "ui_event".into();
            host.ui_event = Some(event.clone());
            let result = self.step_program(world, (0.0, 0.0), 0.0, false, Vec::new());
            let host = self.vm.host_mut();
            host.phase = old_phase;
            host.frame_count = old_frame;
            host.ui_event = None;
            result?;
            self.signals.append(&mut self.vm.host_mut().emitted_signals);
            for attached in &mut self.attached {
                if !attached.started
                    || !world
                        .world_ref()
                        .query::<&SourceId>()
                        .iter()
                        .any(|id| id.0 == attached.entity_id)
                {
                    continue;
                }
                attached
                    .session
                    .vm
                    .host_mut()
                    .pressed_keys
                    .clone_from(&keys);
                attached.session.vm.host_mut().mouse_world = mouse_world;
                attached.session.vm.host_mut().ui_event = Some(event.clone());
                let result =
                    attached.run(self.vm.host_mut(), "ui_event", world, (0.0, 0.0), 0.0, &[]);
                attached.session.vm.host_mut().ui_event = None;
                result?;
                self.ui_commands.append(&mut attached.session.ui_commands);
                self.signals
                    .append(&mut attached.session.vm.host_mut().emitted_signals);
            }
        }
        Ok(())
    }
}
