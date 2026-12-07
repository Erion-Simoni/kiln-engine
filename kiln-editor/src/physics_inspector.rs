//! Authored collider/joint/camera controls, separate from runtime preview tools.
use kiln_core::physics_data::*;

/// Closed world-space outline matching the collider scale/rotation convention.
pub fn collider_outline(pose: kiln_core::Transform, shape: ColliderShape) -> Vec<[f32; 2]> {
    use kiln_core::Vec2;
    if !pose.position.is_finite() || !pose.rotation.is_finite() {
        return Vec::new();
    }
    let Ok(shape) = shape.scaled(pose.scale.to_array()) else {
        return Vec::new();
    };
    let points: Vec<Vec2> = match shape {
        ColliderShape::Circle { radius } => (0..24)
            .map(|index| {
                let angle = index as f32 * std::f32::consts::TAU / 24.0;
                Vec2::new(angle.cos(), angle.sin()) * radius
            })
            .collect(),
        ColliderShape::Rectangle {
            half_width,
            half_height,
        } => [
            [-half_width, -half_height],
            [half_width, -half_height],
            [half_width, half_height],
            [-half_width, half_height],
        ]
        .into_iter()
        .map(Vec2::from_array)
        .collect(),
        ColliderShape::Capsule {
            half_height,
            radius,
        } => (0..=12)
            .map(|i| {
                let angle = i as f32 * std::f32::consts::PI / 12.0;
                Vec2::new(angle.cos() * radius, half_height + angle.sin() * radius)
            })
            .chain((0..=12).map(|i| {
                let angle = std::f32::consts::PI + i as f32 * std::f32::consts::PI / 12.0;
                Vec2::new(angle.cos() * radius, -half_height + angle.sin() * radius)
            }))
            .collect(),
        ColliderShape::ConvexPolygon { vertices } => vertices
            .as_slice()
            .iter()
            .copied()
            .map(Vec2::from_array)
            .collect(),
    };
    let mut outline: Vec<_> = points
        .into_iter()
        .map(|point| (pose.position + point.rotate(Vec2::from_angle(pose.rotation))).to_array())
        .collect();
    if let Some(first) = outline.first().copied() {
        outline.push(first);
    }
    outline
}

pub fn body_ui(ui: &mut egui::Ui, body: &mut RigidBody2D, collider: &mut Collider2D) -> bool {
    let before = (*body, *collider);
    egui::ComboBox::from_label("Body type")
        .selected_text(format!("{:?}", body.body_type))
        .show_ui(ui, |ui| {
            for (kind, name) in [
                (RigidBodyType::Static, "Static"),
                (RigidBodyType::Dynamic, "Dynamic"),
                (RigidBodyType::Kinematic, "Kinematic"),
            ] {
                ui.selectable_value(&mut body.body_type, kind, name);
            }
        });
    ui.horizontal(|ui| {
        ui.label("Velocity");
        for value in &mut body.linear_velocity {
            ui.add(egui::DragValue::new(value).speed(0.1));
        }
    });
    ui.horizontal(|ui| {
        ui.label("Angular velocity");
        ui.add(egui::DragValue::new(&mut body.angular_velocity).speed(0.01));
        ui.label("Gravity scale");
        ui.add(egui::DragValue::new(&mut body.gravity_scale).speed(0.01));
    });
    ui.checkbox(&mut body.can_sleep, "Allow sleeping");
    ui.horizontal_wrapped(|ui| {
        if ui
            .selectable_label(
                matches!(collider.shape, ColliderShape::Circle { .. }),
                "Circle",
            )
            .clicked()
            && !matches!(collider.shape, ColliderShape::Circle { .. })
        {
            collider.shape = ColliderShape::Circle { radius: 16.0 };
        }
        if ui
            .selectable_label(
                matches!(collider.shape, ColliderShape::Rectangle { .. }),
                "Rectangle",
            )
            .clicked()
            && !matches!(collider.shape, ColliderShape::Rectangle { .. })
        {
            collider.shape = ColliderShape::Rectangle {
                half_width: 16.0,
                half_height: 16.0,
            };
        }
        if ui
            .selectable_label(
                matches!(collider.shape, ColliderShape::Capsule { .. }),
                "Capsule",
            )
            .clicked()
            && !matches!(collider.shape, ColliderShape::Capsule { .. })
        {
            collider.shape = ColliderShape::Capsule {
                half_height: 16.0,
                radius: 8.0,
            };
        }
        if ui
            .selectable_label(
                matches!(collider.shape, ColliderShape::ConvexPolygon { .. }),
                "Convex Polygon",
            )
            .clicked()
            && !matches!(collider.shape, ColliderShape::ConvexPolygon { .. })
        {
            collider.shape = ColliderShape::ConvexPolygon {
                vertices: PolygonVertices::default(),
            };
        }
    });
    match &mut collider.shape {
        ColliderShape::Circle { radius } => {
            ui.add(
                egui::DragValue::new(radius)
                    .prefix("Radius ")
                    .range(0.001..=8192.0),
            );
        }
        ColliderShape::Rectangle {
            half_width,
            half_height,
        } => {
            ui.add(
                egui::DragValue::new(half_width)
                    .prefix("Half width ")
                    .range(0.001..=8192.0),
            );
            ui.add(
                egui::DragValue::new(half_height)
                    .prefix("Half height ")
                    .range(0.001..=8192.0),
            );
        }
        ColliderShape::Capsule {
            half_height,
            radius,
        } => {
            ui.add(
                egui::DragValue::new(radius)
                    .prefix("Radius ")
                    .range(0.001..=8192.0),
            );
            ui.add(
                egui::DragValue::new(half_height)
                    .prefix("Straight half height ")
                    .range(0.0..=8192.0),
            );
        }
        ColliderShape::ConvexPolygon { vertices } => {
            polygon_ui(ui, vertices);
        }
    }
    ui.checkbox(
        &mut collider.is_sensor,
        "Sensor / trigger (no collision response)",
    );
    ui.horizontal(|ui| {
        ui.label("Membership / mask bitsets");
        ui.add(egui::DragValue::new(&mut collider.layer));
        ui.add(egui::DragValue::new(&mut collider.mask));
    });
    ui.add(
        egui::DragValue::new(&mut collider.friction)
            .prefix("Friction ")
            .range(0.0..=10.0)
            .speed(0.01),
    );
    ui.add(
        egui::DragValue::new(&mut collider.restitution)
            .prefix("Restitution ")
            .range(0.0..=1.0)
            .speed(0.01),
    );
    ui.add(
        egui::DragValue::new(&mut collider.density)
            .prefix("Density ")
            .range(0.0..=10000.0)
            .speed(0.1),
    );
    ui.checkbox(&mut body.ccd_enabled, "Full CCD (moving bodies)")
        .on_hover_text("Sweep fast dynamic bodies against kinematic and ordinary dynamic targets. Fixed geometry is swept automatically. Two full-CCD dynamic bodies do not sweep each other.");
    before != (*body, *collider)
}

fn polygon_ui(ui: &mut egui::Ui, vertices: &mut PolygonVertices) {
    let mut points = vertices.as_slice().to_vec();
    let mut remove = None;
    for (i, point) in points.iter_mut().enumerate() {
        ui.push_id(i, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("Vertex {i}"));
                ui.add(egui::DragValue::new(&mut point[0]).prefix("X ").speed(0.1));
                ui.add(egui::DragValue::new(&mut point[1]).prefix("Y ").speed(0.1));
                if ui
                    .add_enabled(
                        vertices.as_slice().len() > 3,
                        egui::Button::new("Remove vertex"),
                    )
                    .clicked()
                {
                    remove = Some(i);
                }
            });
        });
    }
    if let Some(i) = remove {
        points.remove(i);
    }
    if ui
        .add_enabled(
            points.len() < MAX_POLYGON_VERTICES,
            egui::Button::new("Add vertex"),
        )
        .clicked()
    {
        let center = points.iter().fold(kiln_core::Vec2::ZERO, |sum, p| {
            sum + kiln_core::Vec2::from_array(*p)
        }) / points.len() as f32;
        for edge in 0..points.len() {
            let midpoint = (kiln_core::Vec2::from_array(points[edge])
                + kiln_core::Vec2::from_array(points[(edge + 1) % points.len()]))
                * 0.5;
            let mut candidate = points.clone();
            candidate.insert(edge + 1, (midpoint + (midpoint - center) * 0.1).to_array());
            if PolygonVertices::new(&candidate).is_ok() {
                points = candidate;
                break;
            }
        }
    }
    match PolygonVertices::new(&points) {
        Ok(value) => *vertices = value,
        Err(error) => {
            ui.colored_label(egui::Color32::YELLOW, error);
        }
    }
    ui.small("3..16 strictly convex vertices; either winding. Invalid edits are not applied.");
}

pub fn joint_ui(ui: &mut egui::Ui, joint: &mut Joint2D) -> bool {
    let before = joint.clone();
    for (label, endpoint) in [
        ("Endpoint A", &mut joint.entity_a),
        ("Endpoint B", &mut joint.entity_b),
    ] {
        ui.horizontal_wrapped(|ui| {
            ui.label(label);
            ui.add(egui::TextEdit::singleline(endpoint).desired_width(160.0));
        });
    }
    egui::ComboBox::from_label("Joint type")
        .selected_text(format!("{:?}", joint.joint_type))
        .show_ui(ui, |ui| {
            for (kind, name) in [
                (JointType::Distance, "Distance"),
                (JointType::Revolute, "Revolute"),
                (JointType::Prismatic, "Prismatic"),
            ] {
                ui.selectable_value(&mut joint.joint_type, kind, name);
            }
        });
    ui.horizontal_wrapped(|ui| {
        ui.label("Local anchors A / B");
        for value in joint.anchor_a.iter_mut().chain(joint.anchor_b.iter_mut()) {
            ui.add(egui::DragValue::new(value).speed(0.1));
        }
    });
    ui.add(
        egui::DragValue::new(&mut joint.length)
            .prefix("Distance ")
            .range(0.001..=100000.0),
    );
    ui.add(
        egui::DragValue::new(&mut joint.reference_angle)
            .prefix("Slider axis angle ")
            .speed(0.01),
    );
    ui.checkbox(&mut joint.enable_limit, "Slider limits");
    ui.horizontal_wrapped(|ui| {
        ui.add(egui::DragValue::new(&mut joint.lower_translation));
        ui.add(egui::DragValue::new(&mut joint.upper_translation));
    });
    ui.checkbox(&mut joint.enable_motor, "Enable motor");
    ui.add(egui::DragValue::new(&mut joint.motor_speed).prefix("Motor speed "));
    ui.add(
        egui::DragValue::new(&mut joint.max_motor_torque)
            .prefix("Maximum motor force ")
            .range(0.0..=100000.0),
    );
    *joint != before
}

pub fn camera_ui(
    ui: &mut egui::Ui,
    camera: &mut kiln_core::camera::CameraSettings,
    ids: &[String],
    size: [f32; 2],
) -> bool {
    let before = camera.clone();
    egui::ComboBox::from_label("Follow entity")
        .selected_text(camera.target.as_deref().unwrap_or("Stationary"))
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut camera.target, None, "Stationary");
            for id in ids {
                ui.selectable_value(&mut camera.target, Some(id.clone()), id);
            }
        });
    ui.horizontal(|ui| {
        ui.label("Origin / follow offset");
        for value in &mut camera.position {
            ui.add(egui::DragValue::new(value).speed(0.1));
        }
    });
    ui.add(
        egui::DragValue::new(&mut camera.zoom)
            .prefix("Zoom ")
            .speed(0.01)
            .range(0.05..=32.0),
    );
    ui.add(
        egui::DragValue::new(&mut camera.smoothing)
            .prefix("Follow response ")
            .speed(0.1)
            .range(0.0..=100.0),
    );
    ui.horizontal(|ui| {
        ui.label("Dead zone (world width / height)");
        for value in &mut camera.dead_zone {
            ui.add(
                egui::DragValue::new(value)
                    .speed(0.5)
                    .range(0.0..=1_000_000.0),
            );
        }
    });
    ui.checkbox(&mut camera.pixel_perfect, "Pixel-perfect (integer zoom)");
    ui.add(
        egui::DragValue::new(&mut camera.pixels_per_unit)
            .prefix("Pixels per world unit ")
            .range(0.01..=10000.0),
    );
    let mut bounded = camera.bounds.is_some();
    if ui.checkbox(&mut bounded, "Clamp to world bounds").changed() {
        camera.bounds = bounded.then_some([0.0, 0.0, size[0], size[1]]);
    }
    if let Some(bounds) = &mut camera.bounds {
        ui.horizontal(|ui| {
            for (value, name) in bounds
                .iter_mut()
                .zip(["Left ", "Bottom ", "Right ", "Top "])
            {
                ui.add(egui::DragValue::new(value).prefix(name));
            }
        });
    }
    if let Err(error) = camera.validate() {
        ui.colored_label(egui::Color32::YELLOW, error);
    }
    *camera != before
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn debug_outlines_match_scaled_rotated_body_geometry() {
        let pose = kiln_core::Transform::new(10.0, 20.0)
            .with_scale(kiln_core::Vec2::new(-2.0, 3.0))
            .with_rotation(std::f32::consts::FRAC_PI_2);
        let rectangle = collider_outline(
            pose,
            ColliderShape::Rectangle {
                half_width: 2.0,
                half_height: 1.0,
            },
        );
        assert_eq!(rectangle.len(), 5);
        assert_eq!(rectangle.first(), rectangle.last());
        assert!((rectangle[0][0] - 13.0).abs() < 0.0001 && (rectangle[0][1] - 16.0).abs() < 0.0001);
        let circle = collider_outline(pose, ColliderShape::Circle { radius: 2.0 });
        assert_eq!(circle.len(), 25);
        assert_eq!(circle.first(), circle.last());
        for point in circle {
            let distance = kiln_core::Vec2::from_array(point).distance(pose.position);
            assert!((distance - 6.0).abs() < 0.0001);
        }
    }
}
