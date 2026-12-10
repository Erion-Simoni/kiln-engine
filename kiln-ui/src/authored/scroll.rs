//! Shared vertical child scrolling, gesture ownership and keyboard focus reveal.
use super::*;
use crate::{Rect, UiQuad};
use kiln_core::ui::UiWidget;

#[derive(Debug, Clone)]
pub(super) struct ScrollCapture {
    widget: String,
    start: [f32; 2],
    offset: f64,
    dragging: bool,
    thumb: bool,
    grab: f32,
}
fn thumb(w: &UiWidget, b: Rect) -> Rect {
    let height = (b.height * b.height / w.scroll.content_height.max(b.height).max(0.0001))
        .max(8.0)
        .min(b.height);
    Rect::new(
        b.right() - 8.0f32.min(b.width),
        b.y + (b.height - height) * w.scroll.offset as f32,
        8.0f32.min(b.width),
        height,
    )
}
impl UiRuntime {
    pub(super) fn scroll_ancestors(&self, id: &str) -> Vec<String> {
        let Some(screen) = self.document.screens.get(&self.active) else {
            return Vec::new();
        };
        let mut id = id;
        let mut out = Vec::new();
        for _ in 0..=32 {
            let Some(w) = screen.widgets.iter().find(|w| w.id == id) else {
                break;
            };
            if w.kind == UiKind::Scroll {
                out.push(w.id.clone());
            }
            id = &w.parent;
        }
        out
    }
    fn scroll_row(&self, id: &str) -> Option<(&UiWidget, ResolvedWidget)> {
        let screen = self.document.screens.get(&self.active)?;
        let row = self
            .resolved()
            .into_iter()
            .find(|r| screen.widgets[r.index].id == id && r.navigable && r.enabled)?;
        let w = &screen.widgets[row.index];
        (w.kind == UiKind::Scroll).then_some((w, row))
    }
    fn set_scroll_fraction(&mut self, id: &str, value: f64) {
        if let Some(w) = self.document.screens.get_mut(&self.active).and_then(|s| {
            s.widgets
                .iter_mut()
                .find(|w| w.id == id && w.kind == UiKind::Scroll)
        }) {
            w.scroll.offset = value.clamp(0.0, 1.0);
        }
    }
    /// Keep child input captures from surviving a programmatic viewport move.
    pub(super) fn cancel_scrolled_child(&mut self, id: &str) {
        let within = |child: &str| {
            self.scroll_ancestors(child)
                .iter()
                .any(|parent| parent == id)
        };
        let popup = self.open_dropdown_widget().is_some_and(within);
        let pressed = self.pressed.as_deref().is_some_and(within);
        let list = self
            .list_capture
            .as_ref()
            .is_some_and(|c| within(&c.widget));
        let scroll = self
            .scroll_capture
            .as_ref()
            .is_some_and(|c| within(&c.widget));
        if popup {
            self.dismiss_dropdown();
        }
        if pressed {
            self.pressed = None;
        }
        if list {
            self.list_capture = None;
        }
        if scroll {
            self.scroll_capture = None;
        }
        if pressed || list || scroll || popup {
            self.dropdown_block_input = true;
        }
    }
    pub(super) fn repair_scroll_capture(&mut self) {
        if self
            .scroll_capture
            .as_ref()
            .is_some_and(|c| self.scroll_row(&c.widget).is_none_or(|(_, r)| !r.visible))
        {
            self.scroll_capture = None;
            self.pressed = None;
            self.dropdown_block_input = true;
        }
    }
    /// Reveal inner content first, then each enclosing viewport; ordinary clips stay intact.
    pub(super) fn reveal_focus(&mut self) {
        let Some(id) = self.focus.clone() else {
            return;
        };
        let ancestors = self
            .document
            .screens
            .get(&self.active)
            .and_then(|s| s.widgets.iter().find(|w| w.id == id))
            .map(|w| self.scroll_ancestors(&w.parent))
            .unwrap_or_default();
        for parent in ancestors {
            let Some((w, row)) = self.scroll_row(&parent) else {
                continue;
            };
            let screen = &self.document.screens[&self.active];
            let Some(target) = self
                .resolved()
                .into_iter()
                .find(|r| screen.widgets[r.index].id == id)
            else {
                continue;
            };
            let area = row.focus_clip;
            let delta = if target.bounds.height > area.height || target.bounds.y < area.y {
                target.bounds.y - area.y
            } else if target.bounds.bottom() > area.bottom() {
                target.bounds.bottom() - area.bottom()
            } else {
                0.0
            };
            let maximum = w.scroll.maximum(row.bounds.height);
            if maximum > 0.0 {
                let value = (w.scroll.offset + f64::from(delta / maximum)).clamp(0.0, 1.0);
                if value != w.scroll.offset {
                    self.cancel_scrolled_child(&parent);
                    self.set_scroll_fraction(&parent, value);
                }
            }
        }
    }
    pub(super) fn capture_scroll_focus_input(&mut self) {
        if self
            .focus
            .as_deref()
            .is_some_and(|id| !self.scroll_ancestors(id).is_empty())
        {
            self.dropdown_block_input = true;
        }
    }
    fn scroll_keys(&mut self, input: &UiInput, edges: &UiInput) -> bool {
        let Some(id) = self.focus.clone() else {
            return false;
        };
        let Some((w, row)) = self.scroll_row(&id) else {
            return false;
        };
        for (key, pressed, before, edge) in [
            ("up", input.up, self.previous.up, edges.up),
            ("down", input.down, self.previous.down, edges.down),
            ("home", input.home, self.previous.home, edges.home),
            ("end", input.end, self.previous.end, edges.end),
            (
                "page_up",
                input.page_up,
                self.previous.page_up,
                edges.page_up,
            ),
            (
                "page_down",
                input.page_down,
                self.previous.page_down,
                edges.page_down,
            ),
        ] {
            if (pressed && !before) || edge {
                let maximum = w.scroll.maximum(row.bounds.height);
                let pixels = match key {
                    "up" => -40.0,
                    "down" => 40.0,
                    "page_up" => -row.bounds.height * 0.9,
                    _ => row.bounds.height * 0.9,
                };
                let offset = match key {
                    "home" => 0.0,
                    "end" => 1.0,
                    _ => {
                        if maximum > 0.0 {
                            w.scroll.offset + f64::from(pixels / maximum)
                        } else {
                            w.scroll.offset
                        }
                    }
                };
                self.set_scroll_fraction(&id, offset);
                self.reveal_focus();
                self.pressed = None;
                self.scroll_capture = None;
                self.dropdown_block_input = true;
                return true;
            }
        }
        false
    }
    fn scroll_wheel(&mut self, input: &UiInput) -> bool {
        let mut consumed = false;
        for (point, rows) in &input.scroll_events {
            if *rows == 0 {
                continue;
            }
            let Some((owner, _)) = point.and_then(|p| self.pointer_owner(p)) else {
                continue;
            };
            for id in self.scroll_ancestors(&owner) {
                let Some((w, row)) = self.scroll_row(&id) else {
                    continue;
                };
                consumed = true;
                let maximum = w.scroll.maximum(row.bounds.height);
                let offset = if maximum > 0.0 {
                    (w.scroll.offset
                        + f64::from((*rows).clamp(-256, 256)) * 40.0 / f64::from(maximum))
                    .clamp(0.0, 1.0)
                } else {
                    w.scroll.offset
                };
                let changed = (offset - w.scroll.offset).abs() > f64::EPSILON;
                self.cancel_scrolled_child(&id);
                self.set_scroll_fraction(&id, offset);
                if changed {
                    break;
                }
            }
        }
        consumed
    }
    fn begin_scroll(&mut self, point: Option<[f32; 2]>) -> bool {
        let Some(point) = point else {
            return false;
        };
        let Some((owner, _)) = self.pointer_owner(point) else {
            return false;
        };
        let ancestors = self.scroll_ancestors(&owner);
        if ancestors.is_empty() {
            return false;
        }
        self.dropdown_block_input = true;
        // These controls own their own immediate/vertical gestures.
        if self.document.screens[&self.active]
            .widgets
            .iter()
            .any(|w| w.id == owner && matches!(w.kind, UiKind::Slider | UiKind::List))
        {
            return false;
        }
        let Some(id) = self
            .scroll_ancestors(&owner)
            .into_iter()
            .find(|id| self.scroll_row(id).is_some())
        else {
            return false;
        };
        let (w, row) = self.scroll_row(&id).unwrap();
        let is_thumb = owner == id
            && w.scroll.maximum(row.bounds.height) > 0.0
            && point[0] >= row.bounds.right() - 12.0;
        let t = thumb(w, row.bounds);
        self.scroll_capture = Some(ScrollCapture {
            widget: id.clone(),
            start: point,
            offset: w.scroll.offset,
            dragging: is_thumb,
            thumb: is_thumb,
            grab: if t.contains_point(point[0], point[1]) {
                point[1] - t.y
            } else {
                t.height / 2.0
            },
        });
        if is_thumb {
            self.focus = Some(id);
            self.pressed = None;
            self.move_scroll(Some(point));
        }
        is_thumb
    }
    fn move_scroll(&mut self, point: Option<[f32; 2]>) -> bool {
        let Some(capture) = self.scroll_capture.clone() else {
            return false;
        };
        let Some(point) = point else {
            return capture.dragging;
        };
        let Some((w, row)) = self.scroll_row(&capture.widget) else {
            self.scroll_capture = None;
            return false;
        };
        let delta = capture.start[1] - point[1];
        if !capture.dragging
            && (delta.abs() < 6.0 || delta.abs() < (capture.start[0] - point[0]).abs())
        {
            return false;
        }
        let maximum = w.scroll.maximum(row.bounds.height);
        let offset = if capture.thumb {
            let t = thumb(w, row.bounds);
            f64::from(
                (point[1] - row.bounds.y - capture.grab)
                    / (row.bounds.height - t.height).max(0.0001),
            )
        } else if maximum > 0.0 {
            capture.offset + f64::from(delta / maximum)
        } else {
            capture.offset
        };
        self.set_scroll_fraction(&capture.widget, offset);
        self.scroll_capture.as_mut().unwrap().dragging = true;
        self.pressed = None;
        true
    }
    pub(super) fn scroll_input(&mut self, input: &UiInput, edges: &UiInput) -> bool {
        if self.scroll_keys(input, edges) {
            return true;
        }
        if (input.next
            || input.previous
            || input.left
            || input.right
            || edges.next
            || edges.previous
            || edges.left
            || edges.right)
            && self.scroll_capture.take().is_some()
        {
            self.pressed = None;
        }
        let mut consumed = self.scroll_wheel(input);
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
            if down {
                consumed |= self.begin_scroll(point);
            } else if self.scroll_capture.is_some() {
                consumed |= self.move_scroll(point);
                self.scroll_capture = None;
            }
        }
        if input.pointer_down {
            consumed |= self.move_scroll(input.pointer);
        }
        if consumed {
            self.dropdown_block_input = true;
        }
        consumed
    }
    pub(super) fn scroll_quads(&self, w: &UiWidget, b: Rect, enabled: bool) -> Vec<UiQuad> {
        if w.scroll.maximum(b.height) <= 0.0 {
            return Vec::new();
        }
        let mut color = w.focus_color;
        if !enabled {
            color[3] *= 0.4;
        }
        let t = thumb(w, b);
        vec![
            UiQuad::rect(
                t.x,
                b.y,
                t.width,
                b.height,
                [0.04, 0.04, 0.05, if enabled { 1.0 } else { 0.4 }],
            ),
            UiQuad::rect(t.x, t.y, t.width, t.height, color),
        ]
    }
}
