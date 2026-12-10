//! Bounded row virtualization, selection, scrolling and transient list gestures.
use super::*;
use crate::{Rect, UiQuad};
use kiln_core::ui::UiWidget;

#[derive(Debug, Clone)]
pub(super) struct ListCapture {
    pub(super) widget: String,
    option: Option<usize>,
    start_y: f32,
    first: usize,
    moved: bool,
    scrollbar: bool,
}
fn row_bounds(w: &UiWidget, b: Rect, index: usize) -> Rect {
    let height = b.height / w.list.visible_rows as f32;
    Rect::new(
        b.x,
        b.y + (index - w.list.first_visible) as f32 * height,
        (b.width - 12.0).max(0.0),
        height,
    )
}
impl UiRuntime {
    fn list_at(&self, point: Option<[f32; 2]>) -> Option<String> {
        let id = self.hit(point?)?;
        self.document.screens[&self.active]
            .widgets
            .iter()
            .any(|w| w.id == id && w.kind == UiKind::List)
            .then_some(id)
    }
    fn list_widget(&self, id: &str) -> Option<(&UiWidget, Rect, Rect)> {
        let screen = self.document.screens.get(&self.active)?;
        let row = self
            .resolved()
            .into_iter()
            .find(|r| screen.widgets[r.index].id == id && r.visible && r.enabled)?;
        let w = &screen.widgets[row.index];
        (w.kind == UiKind::List).then_some((w, row.bounds, row.clip))
    }
    fn scroll_list(&mut self, id: &str, first: usize) {
        if let Some(w) = self.document.screens.get_mut(&self.active).and_then(|s| {
            s.widgets
                .iter_mut()
                .find(|w| w.id == id && w.kind == UiKind::List)
        }) {
            w.list.first_visible = first.min(w.list.maximum_first());
        }
    }
    fn adjust_list(&mut self, direction: &str, events: &mut Vec<UiEvent>) -> bool {
        let Some(id) = self.focus.clone() else {
            return false;
        };
        let Some((w, _, _)) = self.list_widget(&id) else {
            return false;
        };
        let enabled: Vec<_> = w
            .list
            .choices
            .options
            .iter()
            .filter(|o| o.enabled)
            .collect();
        let current = enabled.iter().position(|o| o.id == w.list.choices.selected);
        let last = enabled.len().saturating_sub(1);
        let next = match direction {
            "up" => current.unwrap_or(0).saturating_sub(1),
            "down" => current.map(|i| (i + 1).min(last)).unwrap_or(0),
            "home" => 0,
            "end" => last,
            "page_up" => current.unwrap_or(0).saturating_sub(w.list.visible_rows),
            "page_down" => current
                .map(|i| (i + w.list.visible_rows).min(last))
                .unwrap_or(0),
            _ => current.unwrap_or(0),
        };
        let value = enabled.get(next).map(|o| o.id.clone());
        if let Some(value) = value {
            self.change(&id, UiValue::Text(value), events);
        }
        self.reveal_focus();
        self.dropdown_block_input = true;
        self.list_capture = None;
        true
    }
    fn move_list_capture(&mut self, point: Option<[f32; 2]>) {
        let Some(point) = point else {
            return;
        };
        let Some(capture) = self.list_capture.clone() else {
            return;
        };
        let Some((w, bounds, _)) = self.list_widget(&capture.widget) else {
            self.list_capture = None;
            return;
        };
        let delta = capture.start_y - point[1];
        let maximum = w.list.maximum_first();
        let first = if capture.scrollbar {
            (((point[1] - bounds.y) / bounds.height.max(0.0001)).clamp(0.0, 1.0) * maximum as f32)
                .round()
        } else {
            if delta.abs() < 6.0 && !capture.moved {
                return;
            }
            capture.first as f32 + delta / (bounds.height / w.list.visible_rows as f32).max(0.0001)
        };
        self.scroll_list(
            &capture.widget,
            first.round().clamp(0.0, maximum as f32) as usize,
        );
        if let Some(capture) = self.list_capture.as_mut() {
            capture.moved = true;
        }
    }
    pub(super) fn list_input(
        &mut self,
        input: &UiInput,
        edges: &UiInput,
        events: &mut Vec<UiEvent>,
    ) -> bool {
        for (direction, pressed, before, edge) in [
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
            ("accept", input.accept, self.previous.accept, edges.accept),
        ] {
            if ((pressed && !before) || edge) && self.adjust_list(direction, events) {
                return true;
            }
        }
        if input.next
            || input.previous
            || input.left
            || input.right
            || edges.next
            || edges.previous
            || edges.left
            || edges.right
        {
            self.list_capture = None;
        }
        let mut consumed = false;
        for (point, rows) in &input.scroll_events {
            if *rows == 0 {
                continue;
            }
            if let Some(id) = self.list_at(*point) {
                let first = self
                    .list_widget(&id)
                    .unwrap()
                    .0
                    .list
                    .first_visible
                    .saturating_add_signed((*rows).clamp(-256, 256) as isize);
                self.scroll_list(&id, first);
                self.list_capture = None;
                self.pressed = None;
                consumed = true;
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
            if down {
                if let Some(id) = self.list_at(point) {
                    let (w, bounds, _) = self.list_widget(&id).unwrap();
                    let p = point.unwrap();
                    let scrollbar = p[0] >= bounds.right() - 12.0;
                    let option = (w.list.first_visible
                        ..w.list
                            .choices
                            .options
                            .len()
                            .min(w.list.first_visible + w.list.visible_rows))
                        .find(|i| row_bounds(w, bounds, *i).contains_point(p[0], p[1]));
                    self.list_capture = Some(ListCapture {
                        widget: id.clone(),
                        option,
                        start_y: p[1],
                        first: w.list.first_visible,
                        moved: scrollbar,
                        scrollbar,
                    });
                    self.focus = Some(id.clone());
                    self.hovered = Some(id);
                    self.pressed = None;
                    if scrollbar {
                        self.move_list_capture(point);
                    }
                    consumed = true;
                }
            } else if self.list_capture.is_some() {
                self.move_list_capture(point);
                let capture = self.list_capture.take().unwrap();
                if !capture.moved && self.list_at(point).as_deref() == Some(&capture.widget) {
                    let (w, bounds, clip) = self.list_widget(&capture.widget).unwrap();
                    let value = capture.option.and_then(|index| {
                        w.list
                            .choices
                            .options
                            .get(index)
                            .filter(|o| {
                                o.enabled
                                    && point.is_some_and(|p| {
                                        clip.contains_point(p[0], p[1])
                                            && row_bounds(w, bounds, index)
                                                .contains_point(p[0], p[1])
                                    })
                            })
                            .map(|o| o.id.clone())
                    });
                    if let Some(value) = value {
                        self.change(&capture.widget, UiValue::Text(value), events);
                    }
                }
                consumed = true;
            }
        }
        if self.list_capture.is_some() {
            self.move_list_capture(input.pointer);
            consumed = true;
        }
        if consumed {
            self.dropdown_block_input = true;
        }
        consumed
    }
    pub(super) fn list_quads(
        &self,
        w: &UiWidget,
        bounds: Rect,
        enabled: bool,
        fonts: &UiFonts,
    ) -> Vec<UiQuad> {
        let mut out = Vec::new();
        for index in w.list.first_visible
            ..w.list
                .choices
                .options
                .len()
                .min(w.list.first_visible + w.list.visible_rows)
        {
            let option = &w.list.choices.options[index];
            let row = row_bounds(w, bounds, index);
            let mut color = if option.id == w.list.choices.selected {
                w.focus_color
            } else {
                w.color
            };
            let mut text = w.text_color;
            if !enabled || !option.enabled {
                color[3] *= 0.4;
                text[3] *= 0.4;
            }
            out.push(UiQuad::rect(row.x, row.y, row.width, row.height, color));
            out.extend(
                draw::text_quads(fonts, w, &option.text, row, text)
                    .into_iter()
                    .filter_map(|q| draw::clip_quad(q, row)),
            );
        }
        if w.list.maximum_first() > 0 {
            let width = 8.0f32.min(bounds.width);
            out.push(UiQuad::rect(
                bounds.right() - width,
                bounds.y,
                width,
                bounds.height,
                [0.08, 0.08, 0.1, if enabled { 1.0 } else { 0.4 }],
            ));
            let height =
                bounds.height * w.list.visible_rows as f32 / w.list.choices.options.len() as f32;
            let y = bounds.y
                + (bounds.height - height) * w.list.first_visible as f32
                    / w.list.maximum_first() as f32;
            let mut color = w.focus_color;
            if !enabled {
                color[3] *= 0.4;
            }
            out.push(UiQuad::rect(
                bounds.right() - width,
                y,
                width,
                height,
                color,
            ));
        }
        out
    }
}
