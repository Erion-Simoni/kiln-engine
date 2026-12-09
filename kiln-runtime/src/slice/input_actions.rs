//! Effective player bindings and transient keyboard/gamepad-button capture.
use super::*;
use kiln_core::input::{Binding, BindingType, MAX_ACTION_BINDINGS};
use std::collections::HashSet;

#[derive(Debug, Clone)]
struct Capture {
    action: String,
    index: usize,
    blocked: HashSet<String>,
}
#[derive(Debug, Clone, Default)]
pub(super) struct RebindState {
    capture: Option<Capture>,
    previous: HashSet<String>,
    pub(super) suppressed: HashSet<String>,
    status: String,
    error: String,
}
impl RebindState {
    pub(super) fn blocks_gameplay(&self) -> bool {
        self.capture.is_some() || !self.suppressed.is_empty()
    }
}
impl SliceHost {
    fn action_bindings(&self, action: &str) -> Option<&[Binding]> {
        let defaults = self.action_map.get_action(action)?;
        Some(
            self.preferences
                .input_bindings
                .get(action)
                .map(Vec::as_slice)
                .unwrap_or(&defaults.bindings),
        )
    }
    /// Current effective label; unknown actions/indices return an empty string.
    pub fn input_binding(&self, action: &str, index: usize) -> String {
        self.action_bindings(action)
            .and_then(|b| b.get(index))
            .map(Binding::label)
            .unwrap_or_default()
    }
    /// Start capturing a fresh key/chord or gamepad button, including an appended binding.
    pub fn start_input_rebind(&mut self, action: &str, index: usize) -> bool {
        if self.input_remap.capture.is_some() {
            return false;
        }
        if self
            .action_bindings(action)
            .is_none_or(|b| index > b.len() || index >= MAX_ACTION_BINDINGS)
        {
            self.input_remap.status = "error".into();
            self.input_remap.error = "Unknown action or invalid binding index".into();
            return false;
        }
        self.input_remap.capture = Some(Capture {
            action: action.into(),
            index,
            blocked: self.pressed_keys.clone(),
        });
        self.input_remap.status = "waiting".into();
        self.input_remap.error.clear();
        self.ui_key_edges.clear();
        self.ui.reset_input();
        true
    }
    /// Cancel without writing preferences; held keys must release before gameplay.
    pub fn cancel_input_rebind(&mut self) -> bool {
        if self.input_remap.capture.take().is_none() {
            return false;
        }
        self.finish_input_rebind("cancelled", None);
        true
    }
    fn finish_input_rebind(&mut self, status: &str, error: Option<String>) {
        self.input_remap.status = status.into();
        self.input_remap.error = error.unwrap_or_default();
        self.input_remap.suppressed = self
            .pressed_keys
            .iter()
            .filter(|k| !k.starts_with("GamepadAxis"))
            .cloned()
            .collect();
        self.ui_key_edges.clear();
        self.ui.reset_input();
        if self.storage_events.len() < 64 {
            self.storage_events.push(format!("input_rebind_{status}"));
        }
    }
    /// Status is session-local and never stored in gameplay slots/preferences.
    pub fn input_rebind_status(&self) -> &str {
        if self.input_remap.status.is_empty() {
            "idle"
        } else {
            &self.input_remap.status
        }
    }
    /// Most recent capture/reset failure, empty after a successful operation.
    pub fn input_rebind_error(&self) -> &str {
        &self.input_remap.error
    }
    /// Atomically restore this action's authored defaults, retaining all other settings.
    pub fn reset_input_bindings(&mut self, action: &str) -> bool {
        if self.action_map.get_action(action).is_none() {
            return false;
        }
        let mut candidate = self.preferences.clone();
        candidate.input_bindings.remove(action);
        if let Err(error) = self.write_preferences(candidate) {
            self.input_remap.capture = None;
            self.finish_input_rebind("error", Some(error.to_string()));
            return false;
        }
        self.input_remap.capture = None;
        self.finish_input_rebind("saved", None);
        true
    }
    /// Process input once per UI tick, before UI navigation/gameplay sees the capture key.
    pub(super) fn prepare_input_rebind(&mut self) -> bool {
        self.input_remap
            .suppressed
            .retain(|key| self.pressed_keys.contains(key));
        let mut capture = self.input_remap.capture.take();
        let capturing = capture.is_some();
        if let Some(capture) = capture.as_mut() {
            capture
                .blocked
                .retain(|key| self.pressed_keys.contains(key));
            let mut keys = self.ui_key_edges.clone();
            let mut fresh: Vec<_> = self
                .pressed_keys
                .difference(&self.input_remap.previous)
                .cloned()
                .collect();
            fresh.sort();
            keys.extend(fresh);
            let keys: Vec<_> = keys
                .into_iter()
                .map(|k| Self::normalized_key(&k))
                .filter(|k| !capture.blocked.contains(k))
                .collect();
            if keys.iter().any(|k| k == "Escape") {
                self.finish_input_rebind("cancelled", None);
                capture.action.clear();
            } else if let Some(mut binding) = keys.iter().find_map(|key| capture_binding(key)) {
                if matches!(binding.binding_type, BindingType::Key(_)) {
                    binding.ctrl = self.pressed_keys.contains("Control");
                    binding.shift = self.pressed_keys.contains("Shift");
                    binding.alt = self.pressed_keys.contains("Alt");
                }
                let result = (|| {
                    let mut bindings = self
                        .action_bindings(&capture.action)
                        .ok_or_else(|| {
                            VmError::HostCallError("Captured action no longer exists".into())
                        })?
                        .to_vec();
                    if capture.index > bindings.len() || capture.index >= MAX_ACTION_BINDINGS {
                        return Err(VmError::HostCallError(
                            "Captured binding index no longer exists".into(),
                        ));
                    }
                    if capture.index == bindings.len() {
                        bindings.push(binding);
                    } else {
                        bindings[capture.index] = binding;
                    }
                    let mut candidate = self.preferences.clone();
                    candidate
                        .input_bindings
                        .insert(capture.action.clone(), bindings);
                    self.write_preferences(candidate)
                })();
                match result {
                    Ok(()) => self.finish_input_rebind("saved", None),
                    Err(error) => self.finish_input_rebind("error", Some(error.to_string())),
                }
                capture.action.clear();
            }
        }
        if let Some(capture) = capture.filter(|c| !c.action.is_empty()) {
            self.input_remap.capture = Some(capture);
        }
        self.input_remap.previous = self.pressed_keys.clone();
        if capturing {
            self.ui_key_edges.clear();
        }
        capturing || self.input_remap.blocks_gameplay()
    }
    fn binding_axis(&self, binding: &Binding) -> f64 {
        if !binding.modifiers_match(&self.pressed_keys) {
            return 0.0;
        }
        match &binding.binding_type {
            BindingType::Key(key) if self.pressed_keys.contains(&Self::normalized_key(key)) => {
                match Self::normalized_key(key).as_str() {
                    "a" | "ArrowLeft" | "s" | "ArrowDown" => -1.0,
                    "d" | "ArrowRight" | "w" | "ArrowUp" => 1.0,
                    _ => 0.0,
                }
            }
            BindingType::GamepadAxis { axis, threshold } => {
                let prefix = format!("GamepadAxis{axis}:");
                // Merged devices are deterministic: choose greatest magnitude, then positive.
                self.pressed_keys
                    .iter()
                    .filter_map(|s| s.strip_prefix(&prefix)?.parse::<f64>().ok())
                    .filter(|v| v.is_finite() && v.abs() <= 1.0 && v.abs() >= f64::from(*threshold))
                    .max_by(|a, b| a.abs().total_cmp(&b.abs()).then(a.total_cmp(b)))
                    .map_or(0.0, f64::signum)
            }
            _ => 0.0,
        }
    }
    pub(super) fn is_action_pressed(&self, action: &str) -> bool {
        if self.input_remap.blocks_gameplay() {
            return false;
        }
        self.action_bindings(action).is_some_and(|bindings| {
            bindings.iter().any(|b| {
                b.modifiers_match(&self.pressed_keys)
                    && match &b.binding_type {
                        BindingType::Key(key) => {
                            self.pressed_keys.contains(&Self::normalized_key(key))
                        }
                        BindingType::GamepadButton(button) => {
                            self.pressed_keys.contains(&format!("GamepadBtn{button}"))
                        }
                        BindingType::GamepadAxis { .. } => self.binding_axis(b) != 0.0,
                    }
            })
        })
    }
    pub(super) fn get_action_axis(&self, action: &str) -> f64 {
        if self.input_remap.blocks_gameplay() {
            return 0.0;
        }
        self.action_bindings(action)
            .map(|b| {
                b.iter()
                    .map(|b| self.binding_axis(b))
                    .sum::<f64>()
                    .clamp(-1.0, 1.0)
            })
            .unwrap_or(0.0)
    }
    pub(super) fn call_input_actions(&mut self, id: u32, args: &[Value]) -> Result<Value, VmError> {
        let action = || {
            args.first()
                .and_then(Value::as_str)
                .ok_or_else(|| VmError::HostCallError("Input action must be a string".into()))
        };
        match id {
            149 | 150 => {
                let action = action()?.to_owned();
                let index = args[1]
                    .as_i64()
                    .filter(|n| *n >= 0)
                    .and_then(|n| usize::try_from(n).ok());
                if id == 149 {
                    Ok(Value::Str(
                        index
                            .map(|i| self.input_binding(&action, i))
                            .unwrap_or_default(),
                    ))
                } else {
                    Ok(Value::Bool(
                        index.is_some_and(|i| self.start_input_rebind(&action, i)),
                    ))
                }
            }
            151 => Ok(Value::Bool(self.cancel_input_rebind())),
            152 => Ok(Value::Str(self.input_rebind_status().into())),
            153 => Ok(Value::Bool(self.reset_input_bindings(action()?))),
            154 => Ok(Value::Str(self.input_rebind_error().into())),
            _ => Err(VmError::HostCallError(
                "Unknown input action builtin".into(),
            )),
        }
    }
}
fn capture_binding(key: &str) -> Option<Binding> {
    if let Some(button) = key
        .strip_prefix("GamepadBtn")
        .and_then(|s| s.parse::<u8>().ok())
        .filter(|b| *b <= 16)
    {
        return Some(Binding::new(BindingType::GamepadButton(button)));
    }
    if key.starts_with("Gamepad")
        || matches!(
            key,
            "Shift"
                | "Control"
                | "Alt"
                | "Super"
                | "Meta"
                | "F5"
                | "F9"
                | "Escape"
                | "Unidentified"
                | "Dead"
        )
    {
        return None;
    }
    let binding = Binding::new(BindingType::Key(if key == "BackTab" {
        "Tab".into()
    } else {
        key.into()
    }));
    binding.validate().ok().map(|()| binding)
}
