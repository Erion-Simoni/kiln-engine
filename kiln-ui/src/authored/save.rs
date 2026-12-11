//! Logical menu state without pointer captures or device input.
use super::UiRuntime;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiSnapshot {
    pub active: String,
    pub stack: Vec<(String, Option<String>)>,
    pub focus: Option<String>,
    pub widgets: BTreeMap<String, Vec<WidgetSnapshot>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WidgetSnapshot {
    pub id: String,
    pub text: String,
    pub visible: bool,
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slider_value: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress_value: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropdown_options: Option<Vec<kiln_core::ui::UiOption>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropdown_selected: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_options: Option<Vec<kiln_core::ui::UiOption>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_selected: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_first_visible: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scroll_offset: Option<f64>,
}

impl UiRuntime {
    /// Capture screen navigation and supported dynamic widget overrides.
    pub fn snapshot(&self) -> UiSnapshot {
        UiSnapshot {
            active: self.active.clone(),
            stack: self.stack.clone(),
            focus: self.focus.clone(),
            widgets: self
                .document
                .screens
                .iter()
                .map(|(id, screen)| {
                    (
                        id.clone(),
                        screen
                            .widgets
                            .iter()
                            .map(|w| WidgetSnapshot {
                                list_options: (w.kind == super::UiKind::List)
                                    .then(|| w.list.choices.options.clone()),
                                list_selected: (w.kind == super::UiKind::List)
                                    .then(|| w.list.choices.selected.clone()),
                                list_first_visible: (w.kind == super::UiKind::List)
                                    .then_some(w.list.first_visible),
                                scroll_offset: (w.kind == super::UiKind::Scroll)
                                    .then_some(w.scroll.offset),
                                id: w.id.clone(),
                                text: w.text.clone(),
                                visible: w.visible,
                                enabled: w.enabled,
                                slider_value: (w.kind == super::UiKind::Slider)
                                    .then_some(w.slider.value),
                                checked: (w.kind == super::UiKind::Toggle).then_some(w.checked),
                                image: (w.kind == super::UiKind::Image).then(|| w.image.clone()),
                                progress_value: (w.kind == super::UiKind::Progress)
                                    .then_some(w.progress.value),
                                dropdown_options: (w.kind == super::UiKind::Dropdown)
                                    .then(|| w.dropdown.options.clone()),
                                dropdown_selected: (w.kind == super::UiKind::Dropdown)
                                    .then(|| w.dropdown.selected.clone()),
                            })
                            .collect(),
                    )
                })
                .collect(),
        }
    }

    /// Validate all overrides before installing them. Held input never survives load.
    pub fn restore_snapshot(&mut self, saved: &UiSnapshot) -> Result<(), String> {
        let mut candidate = self.clone();
        for (screen_id, screen) in &mut candidate.document.screens {
            for widget in &mut screen.widgets {
                if widget.kind == super::UiKind::Scroll {
                    if let Some(value) = candidate
                        .authored_scroll
                        .get(&(screen_id.clone(), widget.id.clone()))
                    {
                        widget.scroll.offset = *value;
                    }
                }
            }
        }
        if saved.stack.len() > 32 || saved.widgets.len() > candidate.document.screens.len() {
            return Err("Saved UI exceeds navigation/screen limits".into());
        }
        let valid_focus = |screen: &str, focus: &Option<String>| {
            (screen.is_empty() && focus.is_none())
                || candidate.document.screens.get(screen).is_some_and(|s| {
                    focus
                        .as_ref()
                        .is_none_or(|id| s.widgets.iter().any(|w| &w.id == id))
                })
        };
        if !valid_focus(&saved.active, &saved.focus)
            || saved.stack.iter().any(|(s, f)| !valid_focus(s, f))
        {
            return Err("Saved UI references a missing screen or widget".into());
        }
        for (id, widgets) in &saved.widgets {
            let screen = candidate
                .document
                .screens
                .get_mut(id)
                .ok_or("Saved UI screen is missing")?;
            if widgets.len() > screen.widgets.len() {
                return Err("Saved UI widget limit exceeded".into());
            }
            let mut seen = std::collections::HashSet::new();
            for saved in widgets {
                if !seen.insert(&saved.id) {
                    return Err("Duplicate saved UI widget".into());
                }
                let widget = screen
                    .widgets
                    .iter_mut()
                    .find(|w| w.id == saved.id)
                    .ok_or("Saved UI widget is missing")?;
                widget.text.clone_from(&saved.text);
                widget.visible = saved.visible;
                widget.enabled = saved.enabled;
                if let Some(value) = saved.slider_value {
                    if widget.kind != super::UiKind::Slider {
                        return Err("Saved slider kind changed".into());
                    }
                    widget.slider.value = value;
                }
                if saved.list_options.is_some()
                    || saved.list_selected.is_some()
                    || saved.list_first_visible.is_some()
                {
                    if widget.kind != super::UiKind::List {
                        return Err("Saved list kind changed".into());
                    }
                    if let Some(value) = &saved.list_options {
                        widget.list.choices.options = value.clone();
                    }
                    if let Some(value) = &saved.list_selected {
                        widget.list.choices.selected = value.clone();
                    }
                    if let Some(value) = saved.list_first_visible {
                        widget.list.first_visible = value;
                    }
                }
                if let Some(value) = saved.scroll_offset {
                    if widget.kind != super::UiKind::Scroll {
                        return Err("Saved Scroll kind changed".into());
                    }
                    widget.scroll.offset = value;
                }
                if let Some(image) = &saved.image {
                    if widget.kind != super::UiKind::Image {
                        return Err("Saved UI image kind changed".into());
                    }
                    widget.image = image.clone();
                }
                if let Some(value) = saved.progress_value {
                    if widget.kind != super::UiKind::Progress {
                        return Err("Saved progress kind changed".into());
                    }
                    widget.progress.value = value;
                }
                if let Some(options) = &saved.dropdown_options {
                    if widget.kind != super::UiKind::Dropdown {
                        return Err("Saved dropdown kind changed".into());
                    }
                    widget.dropdown.options = options.clone();
                }
                if let Some(selected) = &saved.dropdown_selected {
                    if widget.kind != super::UiKind::Dropdown {
                        return Err("Saved dropdown kind changed".into());
                    }
                    widget.dropdown.selected = selected.clone();
                }
                if let Some(value) = saved.checked {
                    if widget.kind != super::UiKind::Toggle {
                        return Err("Saved toggle kind changed".into());
                    }
                    widget.checked = value;
                }
            }
        }
        candidate.document.validate()?;
        candidate.active.clone_from(&saved.active);
        candidate.stack.clone_from(&saved.stack);
        candidate.focus.clone_from(&saved.focus);
        candidate.hovered = None;
        candidate.pressed = None;
        candidate.clicked.clear();
        candidate.reset_input();
        candidate.repair_focus();
        *self = candidate;
        Ok(())
    }
}
