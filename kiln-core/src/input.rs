//! Input action map stored on a project.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

/// Input binding type (keyboard or gamepad).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BindingType {
    /// Keyboard key binding (serialized as string).
    Key(String),
    /// Gamepad button binding (SDL button code).
    GamepadButton(u8),
    /// Gamepad axis binding (SDL axis code with threshold).
    GamepadAxis { axis: u8, threshold: f32 },
}

impl BindingType {
    /// Build a keyboard binding from a key name.
    pub fn from_key_string(key: &str) -> Self {
        Self::Key(key.to_string())
    }

    /// The keyboard key name, if this is a key binding.
    pub fn as_key_string(&self) -> Option<&str> {
        match self {
            BindingType::Key(s) => Some(s),
            _ => None,
        }
    }
}

impl fmt::Display for BindingType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BindingType::Key(key) => write!(f, "{key}"),
            BindingType::GamepadButton(btn) => write!(f, "GamepadBtn({btn})"),
            BindingType::GamepadAxis { axis, threshold } => {
                write!(f, "GamepadAxis({axis}, {threshold})")
            }
        }
    }
}

/// Input binding with binding type and modifiers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    pub binding_type: BindingType,
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub alt: bool,
}

impl Binding {
    /// A binding with no modifiers.
    pub fn new(binding_type: BindingType) -> Self {
        Self {
            binding_type,
            shift: false,
            ctrl: false,
            alt: false,
        }
    }

    /// Enable the shift modifier.
    pub fn with_shift(mut self) -> Self {
        self.shift = true;
        self
    }

    /// Enable the ctrl modifier.
    pub fn with_ctrl(mut self) -> Self {
        self.ctrl = true;
        self
    }

    /// Enable the alt modifier.
    pub fn with_alt(mut self) -> Self {
        self.alt = true;
        self
    }
}

/// Action identifier (e.g., "jump", "fire", "interact").
pub type ActionId = String;

/// Action that can be triggered by input bindings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Action {
    pub id: ActionId,
    pub name: String,
    #[serde(default)]
    pub bindings: Vec<Binding>,
}

impl Action {
    /// A new action with no bindings.
    pub fn new(id: impl Into<ActionId>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            bindings: Vec::new(),
        }
    }

    /// Append a binding and return self.
    pub fn with_binding(mut self, binding: Binding) -> Self {
        self.bindings.push(binding);
        self
    }

    /// Append a binding.
    pub fn add_binding(&mut self, binding: Binding) {
        self.bindings.push(binding);
    }

    /// Remove a matching binding.
    pub fn remove_binding(&mut self, binding: &Binding) {
        self.bindings.retain(|b| b != binding);
    }
}

/// Action map containing all actions for a game or context.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ActionMap {
    #[serde(default)]
    pub actions: HashMap<ActionId, Action>,
}

impl ActionMap {
    /// An empty action map.
    pub fn new() -> Self {
        Self {
            actions: HashMap::new(),
        }
    }

    /// Insert or replace an action.
    pub fn add_action(&mut self, action: Action) {
        self.actions.insert(action.id.clone(), action);
    }

    /// Look up an action by id.
    pub fn get_action(&self, id: &str) -> Option<&Action> {
        self.actions.get(id)
    }

    /// Look up an action by id, mutably.
    pub fn get_action_mut(&mut self, id: &str) -> Option<&mut Action> {
        self.actions.get_mut(id)
    }

    /// Remove an action by id.
    pub fn remove_action(&mut self, id: &str) -> Option<Action> {
        self.actions.remove(id)
    }

    /// Iterate all actions.
    pub fn actions(&self) -> impl Iterator<Item = &Action> {
        self.actions.values()
    }

    /// Serialize to pretty JSON.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Deserialize from JSON.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

/// Canonical logical key shared by authoring, native/browser input and preferences.
pub fn normalized_key(key: &str) -> String {
    let key = match key {
        "Ctrl" => "Control",
        " " => "Space",
        _ => key,
    };
    let candidate = key.strip_prefix("Key").unwrap_or(key);
    if candidate.len() == 1 && candidate.as_bytes()[0].is_ascii_alphabetic() {
        return candidate.to_ascii_lowercase();
    }
    for prefix in ["Digit", "Num"] {
        if let Some(n) = key
            .strip_prefix(prefix)
            .filter(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit())
        {
            return n.into();
        }
    }
    key.into()
}

/// Maximum authored actions or independently stored action overrides.
pub const MAX_INPUT_ACTIONS: usize = 256;
/// Maximum alternative bindings for one action.
pub const MAX_ACTION_BINDINGS: usize = 16;

impl Binding {
    /// Reject malformed/unsupported bindings before storing or publishing them.
    pub fn validate(&self) -> Result<(), String> {
        match &self.binding_type {
            BindingType::Key(key)
                if !key.is_empty()
                    && key.len() <= 64
                    && !key.chars().any(char::is_control)
                    && !key.starts_with("Gamepad") =>
            {
                Ok(())
            }
            BindingType::GamepadButton(button)
                if *button <= 16 && !self.ctrl && !self.shift && !self.alt =>
            {
                Ok(())
            }
            BindingType::GamepadAxis { axis, threshold }
                if *axis <= 5
                    && threshold.is_finite()
                    && (0.1..=1.0).contains(threshold)
                    && !self.ctrl
                    && !self.shift
                    && !self.alt =>
            {
                Ok(())
            }
            _ => Err("Invalid input binding/key/modifiers or gamepad button/axis threshold".into()),
        }
    }
    /// Plain text label, using the same canonical key names as action evaluation.
    pub fn label(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".into());
        }
        if self.shift {
            parts.push("Shift".into());
        }
        if self.alt {
            parts.push("Alt".into());
        }
        parts.push(match &self.binding_type {
            BindingType::Key(key) => {
                let key = normalized_key(key);
                if key.len() == 1 {
                    key.to_ascii_uppercase()
                } else {
                    key
                }
            }
            other => other.to_string(),
        });
        parts.join(" + ")
    }
    /// Exact modifier chords; a modifier used as the primary key counts itself.
    pub fn modifiers_match(&self, keys: &std::collections::HashSet<String>) -> bool {
        let BindingType::Key(key) = &self.binding_type else {
            return true;
        };
        let key = normalized_key(key);
        [
            ("Shift", self.shift),
            ("Control", self.ctrl),
            ("Alt", self.alt),
        ]
        .into_iter()
        .all(|(modifier, required)| keys.contains(modifier) == (required || key == modifier))
    }
}
impl ActionMap {
    /// Validate bounded project defaults without changing their IDs/order/content.
    pub fn validate(&self) -> Result<(), String> {
        if self.actions.len() > MAX_INPUT_ACTIONS {
            return Err("Too many input actions".into());
        }
        for (id, action) in &self.actions {
            if id.is_empty()
                || id.len() > 128
                || id != &action.id
                || action.name.len() > 256
                || action.bindings.len() > MAX_ACTION_BINDINGS
            {
                return Err(format!("Invalid input action '{id}'"));
            }
            for binding in &action.bindings {
                binding.validate()?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aliases_modifiers_and_bounds_are_shared() {
        for (input, expected) in [
            ("KeyJ", "j"),
            ("J", "j"),
            ("Digit3", "3"),
            ("Num3", "3"),
            ("Ctrl", "Control"),
            ("ArrowLeft", "ArrowLeft"),
        ] {
            assert_eq!(normalized_key(input), expected);
        }
        let binding = Binding::new(BindingType::Key("KeyJ".into())).with_ctrl();
        assert_eq!(binding.label(), "Ctrl + J");
        assert!(!binding.modifiers_match(&["j".into()].into()));
        assert!(binding.modifiers_match(&["j".into(), "Control".into()].into()));
        assert!(!binding.modifiers_match(&["j".into(), "Control".into(), "Shift".into()].into()));
        for binding in [
            Binding::new(BindingType::Key("".into())),
            Binding::new(BindingType::GamepadButton(17)),
            Binding::new(BindingType::GamepadAxis {
                axis: 0,
                threshold: f32::NAN,
            }),
            Binding::new(BindingType::GamepadAxis {
                axis: 6,
                threshold: 0.5,
            }),
            Binding::new(BindingType::GamepadButton(0)).with_ctrl(),
        ] {
            assert!(binding.validate().is_err());
        }
        let mut map = ActionMap::new();
        map.add_action(Action::new("fire", "Fire").with_binding(binding));
        map.validate().unwrap();
        map.actions.get_mut("fire").unwrap().id = "other".into();
        assert!(map.validate().is_err());
    }
}
