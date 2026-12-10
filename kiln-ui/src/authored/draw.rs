use super::*;
use crate::{Rect, TextRenderer, UiQuad};
use kiln_render::TextureId;

/// Stay within the existing sprite renderer's 16384-quad budget.
pub use kiln_core::ui::MAX_UI_QUADS;

/// Clip geometry and UVs together; clipping a textured glyph must not stretch it.
pub fn clip_quad(mut q: UiQuad, clip: Rect) -> Option<UiQuad> {
    let i = &mut q.instance;
    let rect = Rect::new(
        i.position[0] - i.size[0] * 0.5,
        i.position[1] - i.size[1] * 0.5,
        i.size[0],
        i.size[1],
    );
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return None;
    }
    let cut = layout::intersect(rect, clip);
    if cut.width <= 0.0 || cut.height <= 0.0 {
        return None;
    }
    let uv = i.uv_rect;
    i.uv_rect = [
        uv[0] + (uv[2] - uv[0]) * (cut.x - rect.x) / rect.width,
        uv[1] + (uv[3] - uv[1]) * (cut.y - rect.y) / rect.height,
        uv[0] + (uv[2] - uv[0]) * (cut.right() - rect.x) / rect.width,
        uv[1] + (uv[3] - uv[1]) * (cut.bottom() - rect.y) / rect.height,
    ];
    i.position = [cut.center_x(), cut.center_y()];
    i.size = [cut.width, cut.height];
    Some(q)
}

impl UiRuntime {
    /// Draw into physical viewport coordinates, using the same layout as interaction.
    pub fn draw(&self, fonts: &UiFonts, viewport: UiViewport) -> Vec<UiQuad> {
        self.draw_with_images(fonts, &UiImages::default(), viewport)
    }
    /// Draw named images with handles owned by the same overlay renderer.
    pub fn draw_with_images(
        &self,
        fonts: &UiFonts,
        images: &UiImages,
        viewport: UiViewport,
    ) -> Vec<UiQuad> {
        let Some(screen) = self.document.screens.get(&self.active) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for row in layout::resolve(screen, viewport.logical_size)
            .iter()
            .filter(|r| r.visible)
        {
            let w = &screen.widgets[row.index];
            let b = row.bounds;
            let mut quads = Vec::new();
            if w.kind == UiKind::Image {
                let mut tint = w.color;
                if !row.enabled {
                    tint[3] *= 0.4;
                }
                quads.extend(images.quads(&w.image, b, w.image_fit, tint));
            }
            if !matches!(w.kind, UiKind::Label | UiKind::Image) {
                let active =
                    self.focus.as_deref() == Some(&w.id) || self.hovered.as_deref() == Some(&w.id);
                let mut color = if active
                    && matches!(w.kind, UiKind::Button | UiKind::Toggle | UiKind::Dropdown)
                {
                    w.focus_color
                } else {
                    w.color
                };
                if !row.enabled {
                    color[3] *= 0.4;
                }
                quads.push(UiQuad::rect(b.x, b.y, b.width, b.height, color));
            }
            if w.kind == UiKind::Scroll {
                quads.extend(self.scroll_quads(w, b, row.enabled));
            }
            if w.kind == UiKind::List {
                quads.extend(self.list_quads(w, b, row.enabled, fonts));
            }
            if w.kind == UiKind::Slider {
                let fraction = ((w.slider.value - w.slider.minimum)
                    / (w.slider.maximum - w.slider.minimum)) as f32;
                let mut fill = w.focus_color;
                let mut thumb = if self.focus.as_deref() == Some(&w.id) {
                    w.text_color
                } else {
                    w.focus_color
                };
                if !row.enabled {
                    fill[3] *= 0.4;
                    thumb[3] *= 0.4;
                }
                quads.push(UiQuad::rect(
                    b.x,
                    b.y + b.height * 0.72,
                    b.width * fraction,
                    b.height * 0.2,
                    fill,
                ));
                let width = (b.width * 0.04).max(8.0).min(b.width);
                quads.push(UiQuad::rect(
                    b.x + (b.width - width) * fraction,
                    b.y + b.height * 0.6,
                    width,
                    b.height * 0.4,
                    thumb,
                ));
            }
            let indicator = b.height.min(b.width).min(24.0);
            if w.kind == UiKind::Toggle {
                let mut color = if w.checked {
                    w.text_color
                } else {
                    [0.04, 0.04, 0.04, w.color[3]]
                };
                if !row.enabled {
                    color[3] *= 0.4;
                }
                quads.push(UiQuad::rect(
                    b.x + 4.0,
                    b.y + (b.height - indicator) * 0.5,
                    indicator,
                    indicator,
                    color,
                ));
            }
            if w.kind == UiKind::Progress {
                let fraction = ((w.progress.value - w.progress.minimum)
                    / (w.progress.maximum - w.progress.minimum))
                    as f32;
                let mut color = w.focus_color;
                if !row.enabled {
                    color[3] *= 0.4;
                }
                quads.push(UiQuad::rect(b.x, b.y, b.width * fraction, b.height, color));
            }
            if !matches!(w.kind, UiKind::Panel | UiKind::List | UiKind::Scroll) {
                let label = if w.kind == UiKind::Dropdown {
                    w.dropdown
                        .options
                        .iter()
                        .find(|o| o.id == w.dropdown.selected)
                        .map(|o| o.text.as_str())
                        .unwrap_or(&w.text)
                } else {
                    &w.text
                };
                let start = if w.kind == UiKind::Toggle {
                    indicator + 12.0
                } else {
                    0.0
                };
                let right = if w.kind == UiKind::Dropdown {
                    b.height.min(b.width) * 0.7
                } else {
                    0.0
                };
                let height = if w.kind == UiKind::Slider {
                    b.height * 0.6
                } else {
                    b.height
                };
                quads.extend(text_quads(
                    fonts,
                    w,
                    label,
                    Rect::new(b.x + start, b.y, (b.width - start - right).max(0.0), height),
                    w.text_color,
                ));
                if w.kind == UiKind::Dropdown {
                    quads.extend(text_quads(
                        fonts,
                        w,
                        "v",
                        Rect::new(b.right() - right, b.y, right, b.height),
                        w.text_color,
                    ));
                }
            }
            for mut q in quads.into_iter().filter_map(|q| clip_quad(q, row.clip)) {
                if out.len() >= MAX_UI_QUADS {
                    return out;
                }
                q.instance.position = [
                    viewport.area[0] + q.instance.position[0] * viewport.scale,
                    viewport.area[1] + q.instance.position[1] * viewport.scale,
                ];
                q.instance.size = q.instance.size.map(|v| v * viewport.scale);
                out.push(q);
            }
        }
        if let Some(id) = self.open_dropdown_widget() {
            if let Some(w) = screen.widgets.iter().find(|w| w.id == id) {
                let rows = self.dropdown_rows();
                let clip = Rect::new(0.0, 0.0, viewport.logical_size[0], viewport.logical_size[1]);
                let mut quads = Vec::new();
                if let (Some((_, first)), Some((_, last))) = (rows.first(), rows.last()) {
                    quads.push(UiQuad::rect(
                        first.x - 1.0,
                        first.y - 1.0,
                        first.width + 2.0,
                        last.bottom() - first.y + 2.0,
                        [0.02, 0.02, 0.03, 1.0],
                    ));
                }
                for (index, bounds) in rows {
                    let option = &w.dropdown.options[index];
                    let mut color = if self.dropdown_highlight() == Some(index) && option.enabled {
                        w.focus_color
                    } else {
                        w.color
                    };
                    color[3] = 1.0;
                    let mut text = w.text_color;
                    if !option.enabled {
                        text[3] *= 0.4;
                    }
                    quads.push(UiQuad::rect(
                        bounds.x,
                        bounds.y,
                        bounds.width,
                        bounds.height,
                        color,
                    ));
                    quads.extend(text_quads(fonts, w, &option.text, bounds, text));
                }
                for mut q in quads.into_iter().filter_map(|q| clip_quad(q, clip)) {
                    if out.len() >= MAX_UI_QUADS {
                        return out;
                    }
                    q.instance.position = [
                        viewport.area[0] + q.instance.position[0] * viewport.scale,
                        viewport.area[1] + q.instance.position[1] * viewport.scale,
                    ];
                    q.instance.size = q.instance.size.map(|v| v * viewport.scale);
                    out.push(q);
                }
            }
        }
        out
    }
}
pub(super) fn text_quads(
    fonts: &UiFonts,
    w: &kiln_core::ui::UiWidget,
    text: &str,
    bounds: Rect,
    color: [f32; 4],
) -> Vec<UiQuad> {
    let font = fonts.fonts.get(&w.font);
    let measure = font
        .map(|f| f.measure(text, w.font_size))
        .unwrap_or_else(|| TextRenderer::new().measure(text, w.font_size).into());
    let origin = [
        bounds.x + (bounds.width - measure[0]) * w.text_align[0],
        bounds.y + (bounds.height - measure[1]) * w.text_align[1],
    ];
    let quads = if let Some(font) = font {
        font.render(text, origin, w.font_size, color)
    } else {
        TextRenderer::new()
            .render(text, origin[0], origin[1], w.font_size, color)
            .into_iter()
            .map(|instance| UiQuad {
                texture: TextureId::WHITE,
                instance,
            })
            .collect()
    };
    quads
        .into_iter()
        .filter_map(|q| clip_quad(q, bounds))
        .collect()
}
