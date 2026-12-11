//! Typed value access and bounded control input on the shared authored runtime.
use super::*;

/// Typed control value, including stable dropdown option IDs.
#[derive(Debug, Clone, PartialEq)]
pub enum UiValue {
    Number(f64),
    Boolean(bool),
    Text(String),
}

impl UiRuntime {
    /// Read a control on the active screen; other widget kinds return None.
    pub fn value(&self, id: &str) -> Option<UiValue> {
        let w = self
            .document
            .screens
            .get(&self.active)?
            .widgets
            .iter()
            .find(|w| w.id == id)?;
        match w.kind {
            UiKind::Slider => Some(UiValue::Number(w.slider.value)),
            UiKind::Toggle => Some(UiValue::Boolean(w.checked)),
            UiKind::Progress => Some(UiValue::Number(w.progress.value)),
            UiKind::Dropdown => Some(UiValue::Text(w.dropdown.selected.clone())),
            UiKind::Scroll => Some(UiValue::Number(w.scroll.offset)),
            UiKind::List => Some(UiValue::Text(w.list.choices.selected.clone())),
            UiKind::Image => Some(UiValue::Text(w.image.clone())),
            _ => None,
        }
    }
    /// Validate and atomically set a typed value without emitting input events.
    pub fn set_value(&mut self, id: &str, value: UiValue) -> bool {
        if let UiValue::Text(value) = &value {
            if self.document.screens.get(&self.active).is_some_and(|s| {
                s.widgets
                    .iter()
                    .any(|w| w.id == id && w.kind == UiKind::Image)
            }) && !value.is_empty()
                && !self.document.images.contains_key(value)
            {
                return false;
            }
        }
        let Some(w) = self
            .document
            .screens
            .get_mut(&self.active)
            .and_then(|s| s.widgets.iter_mut().find(|w| w.id == id))
        else {
            return false;
        };
        let scroll_before = (w.kind == UiKind::Scroll).then_some(w.scroll.offset);
        match (w.kind, value) {
            (UiKind::Slider, UiValue::Number(value))
                if value.is_finite() && (w.slider.minimum..=w.slider.maximum).contains(&value) =>
            {
                w.slider.value = w.slider.snap(value)
            }
            (UiKind::Toggle, UiValue::Boolean(value)) => w.checked = value,
            (UiKind::Scroll, UiValue::Number(value))
                if value.is_finite() && (0.0..=1.0).contains(&value) =>
            {
                w.scroll.offset = value
            }
            (UiKind::List, UiValue::Text(value))
                if value.is_empty() || w.list.choices.options.iter().any(|o| o.id == value) =>
            {
                w.list.choices.selected = value;
                w.list.reveal_selection();
            }
            (UiKind::Image, UiValue::Text(value)) => w.image = value,
            (UiKind::Progress, UiValue::Number(value))
                if value.is_finite()
                    && (w.progress.minimum..=w.progress.maximum).contains(&value) =>
            {
                w.progress.value = value
            }
            (UiKind::Dropdown, UiValue::Text(value))
                if value.is_empty() || w.dropdown.options.iter().any(|o| o.id == value) =>
            {
                w.dropdown.selected = value
            }
            _ => return false,
        }
        let moved_scroll = scroll_before.is_some_and(|before| before != w.scroll.offset);
        if moved_scroll {
            self.cancel_scrolled_child(id);
        }
        if self.document.screens[&self.active]
            .widgets
            .iter()
            .any(|w| w.id == id && w.kind == UiKind::Dropdown)
            && self.open_dropdown_widget() == Some(id)
        {
            self.dismiss_dropdown();
        }
        true
    }
    pub(super) fn change(&mut self, id: &str, value: UiValue, events: &mut Vec<UiEvent>) {
        let before = self.value(id);
        if !self.set_value(id, value) || self.value(id) == before {
            return;
        }
        let Some(w) = self.document.screens[&self.active]
            .widgets
            .iter()
            .find(|w| w.id == id)
        else {
            return;
        };
        let event = UiEvent {
            screen: self.active.clone(),
            widget: id.into(),
            name: if w.event.is_empty() {
                id.into()
            } else {
                w.event.clone()
            },
            value: self.value(id),
        };
        if let Some(previous) = events
            .iter_mut()
            .find(|e| e.screen == event.screen && e.widget == id)
        {
            *previous = event;
        } else {
            events.push(event);
        }
        if !self.clicked.iter().any(|key| key == id) {
            self.clicked.push(id.into());
        }
    }
    pub(super) fn adjust_slider(&mut self, direction: &str, events: &mut Vec<UiEvent>) -> bool {
        let Some(id) = self.focus.clone() else {
            return false;
        };
        let Some(w) = self.document.screens.get(&self.active).and_then(|s| {
            s.widgets
                .iter()
                .find(|w| w.id == id && w.kind == UiKind::Slider)
        }) else {
            return false;
        };
        let value = match direction {
            "left" => w.slider.stepped(false),
            "right" => w.slider.stepped(true),
            "home" => w.slider.minimum,
            "end" => w.slider.maximum,
            _ => return false,
        };
        self.change(&id, UiValue::Number(value), events);
        self.reveal_focus();
        self.capture_scroll_focus_input();
        true
    }
    pub(super) fn slider(&self, id: &str) -> bool {
        self.document.screens.get(&self.active).is_some_and(|s| {
            s.widgets
                .iter()
                .any(|w| w.id == id && w.kind == UiKind::Slider)
        })
    }
    pub(super) fn drag_slider(
        &mut self,
        id: &str,
        point: Option<[f32; 2]>,
        events: &mut Vec<UiEvent>,
    ) {
        let Some(point) = point.filter(|p| p.iter().all(|v| v.is_finite())) else {
            return;
        };
        let Some(row) = self
            .resolved()
            .into_iter()
            .find(|r| self.document.screens[&self.active].widgets[r.index].id == id)
        else {
            return;
        };
        if !row.visible || !row.enabled || row.bounds.width <= 0.0 {
            return;
        }
        let w = &self.document.screens[&self.active].widgets[row.index];
        if w.kind != UiKind::Slider {
            return;
        }
        let fraction = ((point[0] - row.bounds.x) / row.bounds.width).clamp(0.0, 1.0) as f64;
        let value = w.slider.minimum + (w.slider.maximum - w.slider.minimum) * fraction;
        self.change(id, UiValue::Number(value), events);
    }
    pub(super) fn activate_control(&mut self, id: &str, events: &mut Vec<UiEvent>) -> bool {
        if self.open_dropdown(id) {
            return true;
        }
        match self.value(id) {
            Some(UiValue::Boolean(value)) => {
                self.change(id, UiValue::Boolean(!value), events);
                true
            }
            Some(UiValue::Number(_) | UiValue::Text(_)) => true,
            None => false,
        }
    }
}
