//! Bounded transient choice overlay, shared by rendering and input.
use super::*;
use kiln_core::ui::{UiDropdown, UiOption};

#[derive(Debug, Clone)]
pub(super) struct DropdownPopup {
    widget: String,
    highlight: Option<usize>,
    pressed: Option<usize>,
}
impl UiRuntime {
    /// Open widget ID for diagnostics; popup/highlight/capture are not saved.
    pub fn open_dropdown_widget(&self) -> Option<&str> {
        self.dropdown.as_ref().map(|p| p.widget.as_str())
    }
    pub(super) fn dismiss_dropdown(&mut self) {
        if self.dropdown.take().is_some() {
            self.dropdown_block_input = true;
        }
        self.pressed = None;
        self.list_capture = None;
        self.scroll_capture = None;
    }
    /// Atomically replace active-screen options; keep valid selection or clear it.
    pub fn set_options(&mut self, id: &str, options: Vec<UiOption>) -> bool {
        let mut candidate = self.document.clone();
        let Some(w) = candidate.screens.get_mut(&self.active).and_then(|s| {
            s.widgets
                .iter_mut()
                .find(|w| w.id == id && matches!(w.kind, UiKind::Dropdown | UiKind::List))
        }) else {
            return false;
        };
        if w.kind == UiKind::List {
            let anchor = w
                .list
                .choices
                .options
                .get(w.list.first_visible)
                .map(|o| o.id.clone());
            if !options.iter().any(|o| o.id == w.list.choices.selected) {
                w.list.choices.selected.clear();
            }
            w.list.first_visible = anchor
                .and_then(|id| options.iter().position(|o| o.id == id))
                .unwrap_or(w.list.first_visible)
                .min(options.len().saturating_sub(w.list.visible_rows));
            w.list.choices.options = options;
        } else {
            let selected = if options.iter().any(|o| o.id == w.dropdown.selected) {
                w.dropdown.selected.clone()
            } else {
                String::new()
            };
            w.dropdown = UiDropdown { options, selected };
        }
        if candidate.validate().is_err() {
            return false;
        }
        self.document = candidate;
        if self.list_capture.as_ref().is_some_and(|c| c.widget == id) {
            self.list_capture = None;
            self.dropdown_block_input = true;
        }
        if self.open_dropdown_widget() == Some(id) {
            self.dismiss_dropdown();
        }
        true
    }
    pub(super) fn repair_dropdown(&mut self) {
        if let Some(popup) = &self.dropdown {
            if self.focus.as_deref() != Some(&popup.widget) {
                self.dismiss_dropdown();
            }
        }
    }
    pub(super) fn open_dropdown(&mut self, id: &str) -> bool {
        let Some(w) = self.document.screens.get(&self.active).and_then(|s| {
            s.widgets
                .iter()
                .find(|w| w.id == id && w.kind == UiKind::Dropdown)
        }) else {
            return false;
        };
        if let Some(highlight) = w
            .dropdown
            .options
            .iter()
            .position(|o| o.enabled && o.id == w.dropdown.selected)
            .or_else(|| w.dropdown.options.iter().position(|o| o.enabled))
        {
            self.dropdown = Some(DropdownPopup {
                widget: id.into(),
                highlight: Some(highlight),
                pressed: None,
            });
            self.dropdown_block_input = true;
        }
        true
    }
    pub(super) fn adjust_choice(&mut self, direction: &str, events: &mut Vec<UiEvent>) -> bool {
        if !matches!(direction, "left" | "right" | "home" | "end") {
            return false;
        }
        let Some(id) = self.focus.clone() else {
            return false;
        };
        let Some(w) = self.document.screens.get(&self.active).and_then(|s| {
            s.widgets
                .iter()
                .find(|w| w.id == id && w.kind == UiKind::Dropdown)
        }) else {
            return false;
        };
        let choices: Vec<_> = w.dropdown.options.iter().filter(|o| o.enabled).collect();
        let current = choices.iter().position(|o| o.id == w.dropdown.selected);
        let next = choice_index(choices.len(), current, direction);
        let value = next.map(|i| choices[i].id.clone());
        if let Some(value) = value {
            self.change(&id, UiValue::Text(value), events);
        }
        self.reveal_focus();
        self.capture_scroll_focus_input();
        true
    }
    /// Popup rows stay within the logical viewport, independent of ancestor clipping.
    pub(super) fn dropdown_rows(&self) -> Vec<(usize, crate::Rect)> {
        let Some(p) = &self.dropdown else {
            return Vec::new();
        };
        let rows = self.resolved();
        let Some(row) = rows
            .iter()
            .find(|r| self.document.screens[&self.active].widgets[r.index].id == p.widget)
        else {
            return Vec::new();
        };
        let count = self.document.screens[&self.active].widgets[row.index]
            .dropdown
            .options
            .len();
        if count == 0 {
            return Vec::new();
        }
        let height = row.bounds.height.min(self.logical_size[1] / count as f32);
        let total = height * count as f32;
        let y = if row.bounds.bottom() + total <= self.logical_size[1] {
            row.bounds.bottom()
        } else if row.bounds.y >= total {
            row.bounds.y - total
        } else {
            row.bounds
                .bottom()
                .min(self.logical_size[1] - total)
                .max(0.0)
        };
        let width = row.bounds.width.min(self.logical_size[0]);
        let x = row
            .bounds
            .x
            .clamp(0.0, (self.logical_size[0] - width).max(0.0));
        (0..count)
            .map(|i| (i, crate::Rect::new(x, y + i as f32 * height, width, height)))
            .collect()
    }
    fn move_dropdown(&mut self, direction: &str) {
        let Some(p) = &self.dropdown else {
            return;
        };
        let w = self.document.screens[&self.active]
            .widgets
            .iter()
            .find(|w| w.id == p.widget)
            .unwrap();
        let choices: Vec<_> = w
            .dropdown
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, o)| o.enabled.then_some(i))
            .collect();
        let current = p
            .highlight
            .and_then(|v| choices.iter().position(|i| *i == v));
        let next = choice_index(choices.len(), current, direction).map(|i| choices[i]);
        self.dropdown.as_mut().unwrap().highlight = next;
    }
    fn choose_dropdown(&mut self, index: usize, events: &mut Vec<UiEvent>) {
        let Some(p) = &self.dropdown else {
            return;
        };
        let id = p.widget.clone();
        let value = self.document.screens[&self.active]
            .widgets
            .iter()
            .find(|w| w.id == id)
            .and_then(|w| w.dropdown.options.get(index))
            .filter(|o| o.enabled)
            .map(|o| o.id.clone());
        if let Some(value) = value {
            self.change(&id, UiValue::Text(value), events);
            self.dismiss_dropdown();
        }
    }
    pub(super) fn dropdown_input(
        &mut self,
        input: &UiInput,
        edges: &UiInput,
        events: &mut Vec<UiEvent>,
    ) -> bool {
        if self.dropdown.is_none() {
            return false;
        }
        self.dropdown_block_input = true;
        if (input.cancel && !self.previous.cancel) || edges.cancel {
            self.dismiss_dropdown();
            return true;
        }
        if (input.next && !self.previous.next)
            || edges.next
            || (input.previous && !self.previous.previous)
            || edges.previous
        {
            self.dismiss_dropdown();
            self.navigate(if input.previous || edges.previous {
                "previous"
            } else {
                "next"
            });
            return true;
        }
        for (direction, pressed) in [
            (
                "left",
                (input.up && !self.previous.up)
                    || (input.left && !self.previous.left)
                    || edges.up
                    || edges.left,
            ),
            (
                "right",
                (input.down && !self.previous.down)
                    || (input.right && !self.previous.right)
                    || edges.down
                    || edges.right,
            ),
            ("home", (input.home && !self.previous.home) || edges.home),
            ("end", (input.end && !self.previous.end) || edges.end),
        ] {
            if pressed {
                self.move_dropdown(direction);
                break;
            }
        }
        let rows = self.dropdown_rows();
        let hit = |point: Option<[f32; 2]>| {
            point.and_then(|p| {
                rows.iter()
                    .find(|(_, r)| r.contains_point(p[0], p[1]))
                    .map(|(i, _)| *i)
            })
        };
        let hovered = hit(input.pointer);
        if input.pointer != self.previous.pointer {
            if let Some(index) = hovered {
                let id = self.open_dropdown_widget().unwrap();
                let enabled = self.document.screens[&self.active]
                    .widgets
                    .iter()
                    .find(|w| w.id == id)
                    .unwrap()
                    .dropdown
                    .options[index]
                    .enabled;
                if enabled {
                    self.dropdown.as_mut().unwrap().highlight = Some(index);
                }
            }
        }
        let transitions = if input.pointer_events.is_empty() {
            if input.pointer_down != self.previous.pointer_down {
                vec![(input.pointer, input.pointer_down)]
            } else {
                Vec::new()
            }
        } else {
            input.pointer_events.clone()
        };
        for (point, down) in transitions {
            let target = hit(point);
            if down {
                if target.is_none() {
                    self.dismiss_dropdown();
                    return true;
                }
                self.dropdown.as_mut().unwrap().pressed = target;
            } else {
                let pressed = self.dropdown.as_mut().unwrap().pressed.take();
                if let Some(index) = pressed.filter(|p| Some(*p) == target) {
                    self.choose_dropdown(index, events);
                    if self.dropdown.is_none() {
                        return true;
                    }
                }
            }
        }
        if (input.accept && !self.previous.accept) || edges.accept {
            if let Some(index) = self.dropdown.as_ref().and_then(|p| p.highlight) {
                self.choose_dropdown(index, events);
            }
        }
        true
    }
    pub(super) fn dropdown_highlight(&self) -> Option<usize> {
        self.dropdown.as_ref().and_then(|p| p.highlight)
    }
}
fn choice_index(count: usize, current: Option<usize>, direction: &str) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(match direction {
        "home" => 0,
        "end" => count - 1,
        "left" => current.unwrap_or(0).saturating_sub(1),
        _ => current.map(|i| (i + 1).min(count - 1)).unwrap_or(0),
    })
}
