//! Direct collider geometry handles with preview-only drag state.
use egui::{Pos2, Rect};
use kiln_core::{
    physics_data::{Collider2D, ColliderShape, PolygonVertices, RigidBody2D},
    Component, Scene, Transform, Vec2,
};

#[cfg(test)]
mod tests;

/// Editable dimension or vertex selected when a gesture begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handle {
    /// Radial circle size or capsule thickness.
    Radius,
    /// Rectangle half-extents, symmetric around its origin.
    Corner,
    /// Capsule's straight half-segment, excluding its caps.
    Height,
    /// One convex boundary point in authored order.
    Vertex(usize),
}

/// Handle positions in world space, following the physics/debug scale convention.
pub fn handles(shape: ColliderShape, pose: Transform) -> Result<Vec<(Handle, Vec2)>, String> {
    if !pose.position.is_finite() || !pose.rotation.is_finite() {
        return Err("Invalid collider pose".into());
    }
    let points = match shape.scaled(pose.scale.to_array())? {
        ColliderShape::Circle { radius } => vec![
            (Handle::Radius, [radius, 0.0]),
            (Handle::Radius, [-radius, 0.0]),
            (Handle::Radius, [0.0, radius]),
            (Handle::Radius, [0.0, -radius]),
        ],
        ColliderShape::Rectangle {
            half_width,
            half_height,
        } => [
            [half_width, half_height],
            [-half_width, half_height],
            [-half_width, -half_height],
            [half_width, -half_height],
        ]
        .map(|p| (Handle::Corner, p))
        .to_vec(),
        ColliderShape::Capsule {
            half_height,
            radius,
        } => vec![
            (Handle::Radius, [radius, 0.0]),
            (Handle::Radius, [-radius, 0.0]),
            (Handle::Height, [0.0, half_height + radius]),
            (Handle::Height, [0.0, -half_height - radius]),
        ],
        ColliderShape::ConvexPolygon { vertices } => vertices
            .as_slice()
            .iter()
            .enumerate()
            .map(|(i, p)| (Handle::Vertex(i), *p))
            .collect(),
    };
    Ok(points
        .into_iter()
        .map(|(handle, point)| {
            (
                handle,
                pose.position + Vec2::from_array(point).rotate(Vec2::from_angle(pose.rotation)),
            )
        })
        .collect())
}

/// Sample a gesture from its original shape/pose; invalid polygons never publish.
pub fn edit(
    shape: ColliderShape,
    pose: Transform,
    handle: Handle,
    world: Vec2,
    grid: Option<f32>,
) -> Result<ColliderShape, String> {
    shape.scaled(pose.scale.to_array())?;
    if !world.is_finite() || !pose.position.is_finite() || !pose.rotation.is_finite() {
        return Err("Invalid collider drag point".into());
    }
    let point = (world - pose.position).rotate(Vec2::from_angle(-pose.rotation));
    let scale = pose.scale.abs();
    let snap = |value: f32| match grid {
        Some(step) if step.is_finite() && step > 0.0 => (value / step).round() * step,
        _ => value,
    };
    let shape = match (shape, handle) {
        (ColliderShape::Circle { .. }, Handle::Radius) => ColliderShape::Circle {
            radius: snap(point.length() / scale.max_element()).max(0.001),
        },
        (ColliderShape::Rectangle { .. }, Handle::Corner) => ColliderShape::Rectangle {
            half_width: snap(point.x.abs() / scale.x).max(0.001),
            half_height: snap(point.y.abs() / scale.y).max(0.001),
        },
        (ColliderShape::Capsule { half_height, .. }, Handle::Radius) => ColliderShape::Capsule {
            half_height,
            radius: snap(point.x.abs() / scale.max_element()).max(0.001),
        },
        (ColliderShape::Capsule { radius, .. }, Handle::Height) => ColliderShape::Capsule {
            radius,
            half_height: snap((point.y.abs() - radius * scale.max_element()) / scale.y).max(0.0),
        },
        (ColliderShape::ConvexPolygon { vertices }, Handle::Vertex(index)) => {
            let mut points = vertices.as_slice().to_vec();
            let target = points.get_mut(index).ok_or("Missing collider vertex")?;
            *target = [snap(point.x / pose.scale.x), snap(point.y / pose.scale.y)];
            ColliderShape::ConvexPolygon {
                vertices: PolygonVertices::new(&points)?,
            }
        }
        _ => return Err("Handle does not belong to collider shape".into()),
    };
    shape.scaled(pose.scale.to_array())?;
    Ok(shape)
}

/// Authored target captured before preview; nested or protected data is ineligible.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Binding {
    scope: String,
    scene: String,
    entity: String,
    body: RigidBody2D,
    collider: Collider2D,
    pose: Transform,
}
impl Binding {
    pub(crate) fn new(
        scope: String,
        scene: &Scene,
        entity: &str,
        pose: Transform,
    ) -> Result<Self, String> {
        let matches: Vec<_> = scene.entities.iter().filter(|e| e.id == entity).collect();
        let [owner] = matches.as_slice() else {
            return Err("Select one authored scene collider".into());
        };
        if crate::scene_controls::resolved_flags(scene)
            .get(entity)
            .is_none_or(|f| f.locked || f.hidden)
        {
            return Err("Collider handles require a visible, unlocked target".into());
        }
        let components: Vec<_> = owner
            .components
            .iter()
            .filter_map(|c| match c {
                Component::Physics { body, collider } => Some((*body, *collider)),
                _ => None,
            })
            .collect();
        let [(body, collider)] = components.as_slice() else {
            return Err("Select one unambiguous Physics component".into());
        };
        kiln_core::physics_data::validate_body(body, collider)?;
        handles(collider.shape, pose)?;
        Ok(Self {
            scope,
            scene: scene.id.clone(),
            entity: entity.into(),
            body: *body,
            collider: *collider,
            pose,
        })
    }
    fn command(&self, shape: ColliderShape) -> crate::component_command::ComponentCommand {
        crate::component_command::ComponentCommand {
            scene_id: self.scene.clone(),
            entity_id: self.entity.clone(),
            edit: crate::component_command::ComponentEdit::SetPhysics {
                body: self.body,
                collider: Collider2D {
                    shape,
                    ..self.collider
                },
            },
        }
    }
}

/// Scene mapping in egui points, including letterboxing and DPI conversion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Mapping {
    pub canvas: Rect,
    pub origin: [f32; 2],
    pub units: [f32; 2],
}
impl Mapping {
    fn screen(self, point: Vec2) -> Pos2 {
        egui::pos2(
            self.canvas.left() + (point.x - self.origin[0]) / self.units[0],
            self.canvas.bottom() - (point.y - self.origin[1]) / self.units[1],
        )
    }
    fn world(self, point: Pos2) -> Vec2 {
        Vec2::new(
            self.origin[0] + (point.x - self.canvas.left()) * self.units[0],
            self.origin[1] + (self.canvas.bottom() - point.y) * self.units[1],
        )
    }
    fn valid(self) -> bool {
        self.canvas.is_finite()
            && self.canvas.is_positive()
            && self.origin.iter().all(|v| v.is_finite())
            && self.units.iter().all(|v| v.is_finite() && *v > 0.0)
    }
}

#[derive(Debug)]
struct Drag {
    binding: Binding,
    mapping: Mapping,
    handle: Handle,
    offset: Vec2,
    press: Pos2,
    preview: ColliderShape,
    valid: bool,
}
/// Transient preview state. It never mutates scene/ECS data during dragging.
#[derive(Debug, Default)]
pub(crate) struct State {
    drag: Option<Drag>,
    owner: Option<Binding>,
    seen: bool,
    error: String,
}
impl State {
    pub(crate) fn begin_frame(&mut self) {
        self.seen = false;
    }
    pub(crate) fn finish_frame(&mut self) {
        if !self.seen {
            self.cancel();
        }
    }
    pub(crate) fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub(crate) fn cancel(&mut self) -> bool {
        self.error.clear();
        self.drag.take().is_some()
    }
    pub(crate) fn preview(&self, scene: &str, entity: &str) -> Option<ColliderShape> {
        self.drag
            .as_ref()
            .filter(|d| d.binding.scene == scene && d.binding.entity == entity)
            .map(|d| d.preview)
    }

    pub(crate) fn show(
        &mut self,
        ui: &mut egui::Ui,
        binding: Option<Binding>,
        mapping: Mapping,
        grid: Option<f32>,
    ) -> Option<crate::component_command::ComponentCommand> {
        self.seen = true;
        let Some(binding) = binding.filter(|_| mapping.valid()) else {
            self.cancel();
            return None;
        };
        if self.owner.as_ref() != Some(&binding) {
            self.cancel();
            self.owner = Some(binding.clone());
        }
        if !ui.input(|i| i.focused) {
            self.cancel();
            return None;
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.cancel();
            return None;
        }
        if self
            .drag
            .as_ref()
            .is_some_and(|d| d.binding != binding || d.mapping != mapping)
        {
            self.cancel();
            self.error.clear();
        }
        let shape = self
            .drag
            .as_ref()
            .map_or(binding.collider.shape, |d| d.preview);
        let painter = ui.painter().with_clip_rect(mapping.canvas);
        let points = handles(shape, binding.pose).ok()?;
        for (index, (handle, world)) in points.into_iter().enumerate() {
            let center = mapping.screen(world);
            if !mapping.canvas.contains(center) {
                continue;
            }
            let hit =
                Rect::from_center_size(center, egui::vec2(16.0, 16.0)).intersect(mapping.canvas);
            let response = ui
                .interact(
                    hit,
                    ui.id().with(("collider_handle", &binding.entity, index)),
                    egui::Sense::click_and_drag(),
                )
                .on_hover_cursor(egui::CursorIcon::Crosshair);
            let color = if self.drag.as_ref().is_some_and(|d| !d.valid) {
                egui::Color32::LIGHT_RED
            } else {
                egui::Color32::LIGHT_BLUE
            };
            painter.rect_filled(
                Rect::from_center_size(center, egui::vec2(8.0, 8.0)),
                1.0,
                color,
            );
            painter.rect_stroke(
                Rect::from_center_size(center, egui::vec2(8.0, 8.0)),
                1.0,
                egui::Stroke::new(1.0_f32, egui::Color32::BLACK),
            );
            if response.drag_started() && self.drag.is_none() {
                if let Some(press) = ui.input(|i| i.pointer.press_origin()) {
                    self.error.clear();
                    self.drag = Some(Drag {
                        binding: binding.clone(),
                        mapping,
                        handle,
                        offset: world - mapping.world(press),
                        press,
                        preview: shape,
                        valid: true,
                    });
                }
            }
        }
        if let Some(drag) = &mut self.drag {
            if let Some(pointer) = ui.input(|i| i.pointer.interact_pos()) {
                let sampled = if pointer.distance(drag.press) <= 0.5 {
                    Ok(drag.binding.collider.shape)
                } else {
                    edit(
                        drag.binding.collider.shape,
                        drag.binding.pose,
                        drag.handle,
                        mapping.world(pointer) + drag.offset,
                        grid,
                    )
                };
                match sampled {
                    Ok(shape) => {
                        drag.preview = shape;
                        drag.valid = true;
                        self.error.clear();
                    }
                    Err(error) => {
                        drag.valid = false;
                        self.error = error;
                    }
                }
            }
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
            if !ui.input(|i| i.pointer.primary_down()) {
                let drag = self.drag.take()?;
                if drag.valid && drag.preview != drag.binding.collider.shape {
                    return Some(drag.binding.command(drag.preview));
                }
            }
        }
        let hint = if self.error.is_empty() {
            "Drag collider handles. Escape cancels. Snap uses local collider units."
        } else {
            &self.error
        };
        painter.text(
            mapping.canvas.left_bottom() + egui::vec2(8.0, -8.0),
            egui::Align2::LEFT_BOTTOM,
            hint,
            egui::FontId::proportional(11.0),
            egui::Color32::LIGHT_BLUE,
        );
        None
    }
}
