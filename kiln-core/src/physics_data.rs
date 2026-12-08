//! Serializable 2D body, collider and joint authoring data.
mod polygon;
pub use polygon::{PolygonVertices, MAX_POLYGON_COORDINATE, MAX_POLYGON_VERTICES};

/// Whether any authored scene or prefab needs a 2D physics-capable runtime.
pub fn project_uses_physics(project: &crate::Project) -> bool {
    project.features.iter().any(|feature| feature == "physics")
        || project
            .scenes
            .values()
            .flat_map(|scene| &scene.entities)
            .chain(project.prefabs.values().map(|prefab| &prefab.root_entity))
            .any(|entity| {
                entity.components.iter().any(|component| match component {
                    crate::Component::Physics { .. } | crate::Component::Joint { .. } => true,
                    crate::Component::Tilemap { map } => {
                        project.tilemaps.get(map).is_some_and(|map| {
                            map.layers.iter().any(|layer| {
                                project
                                    .tilesets
                                    .get(&layer.tileset)
                                    .is_some_and(|set| set.solid.iter().any(|solid| *solid))
                            })
                        })
                    }
                    _ => false,
                })
            })
}

/// 2D rigid body physics component.
///
/// When the `physics` feature is enabled, this component is synced with a
/// rapier2d rigid body each frame. When disabled, it is a plain data holder.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RigidBody2D {
    /// Body type: static, dynamic, or kinematic.
    pub body_type: RigidBodyType,
    /// Linear velocity (world units per second).
    pub linear_velocity: [f32; 2],
    /// Angular velocity (radians per second).
    pub angular_velocity: f32,
    /// Gravity scale multiplier (1.0 = normal gravity).
    pub gravity_scale: f32,
    /// Whether the body can sleep.
    pub can_sleep: bool,
    /// Extend automatic fixed-geometry CCD to kinematic/ordinary dynamic targets.
    /// Two full-CCD dynamic bodies do not sweep each other in the current solver.
    /// Old manifests/saves retain the previously always-enabled policy.
    #[serde(default = "default_ccd")]
    pub ccd_enabled: bool,
}

fn default_ccd() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RigidBodyType {
    Static,
    Dynamic,
    Kinematic,
}

impl Default for RigidBody2D {
    fn default() -> Self {
        Self {
            body_type: RigidBodyType::Dynamic,
            linear_velocity: [0.0, 0.0],
            angular_velocity: 0.0,
            gravity_scale: 1.0,
            can_sleep: true,
            ccd_enabled: true,
        }
    }
}

/// 2D collider component.
///
/// Defines the collision shape attached to a rigid body.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Collider2D {
    /// Collider shape.
    pub shape: ColliderShape,
    /// Whether the collider is a sensor (triggers events but no physical response).
    pub is_sensor: bool,
    /// Friction coefficient (0.0 = frictionless, 1.0 = high friction).
    pub friction: f32,
    /// Restitution / bounciness (0.0 = no bounce, 1.0 = super bouncy).
    pub restitution: f32,
    /// Density (used for mass calculation of dynamic bodies).
    pub density: f32,
    /// Collision membership bitset. Both colliders' membership/mask tests must
    /// pass for the pair to interact.
    pub layer: u16,
    /// Collision mask - which layers this collider will collide with.
    /// Bit i is set if this collider collides with layer i.
    pub mask: u16,
}

/// Collider shape variants. Uses `PartialEq` only (no `Eq`) because radii
/// are `f32`.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum ColliderShape {
    /// A circle with the given radius.
    Circle { radius: f32 },
    /// A rectangle with the given half-extents.
    Rectangle { half_width: f32, half_height: f32 },
    /// Vertical straight segment with round caps; half-height excludes the caps.
    Capsule { half_height: f32, radius: f32 },
    /// Strict convex boundary, in clockwise or counterclockwise order.
    ConvexPolygon { vertices: PolygonVertices },
}

impl ColliderShape {
    /// Validate local dimensions before publishing an authored collider.
    pub fn validate(self) -> Result<(), String> {
        let positive = |v: f32| v.is_finite() && v > 0.0;
        let valid = match self {
            Self::Circle { radius } => positive(radius),
            Self::Rectangle {
                half_width,
                half_height,
            } => positive(half_width) && positive(half_height),
            Self::Capsule {
                half_height,
                radius,
            } => {
                positive(radius)
                    && half_height.is_finite()
                    && half_height >= 0.0
                    && (half_height + radius).is_finite()
            }
            Self::ConvexPolygon { .. } => true, // Constructor/deserializer enforce the private invariant.
        };
        if valid {
            Ok(())
        } else {
            Err("Collider dimensions must be finite and non-degenerate".into())
        }
    }

    /// Shared runtime/debug scale convention, rejecting overflow or singular axes.
    pub fn scaled(self, scale: [f32; 2]) -> Result<Self, String> {
        self.validate()?;
        if scale.iter().any(|v| !v.is_finite() || v.abs() <= 0.000001) {
            return Err("Collider scale must be finite and non-singular".into());
        }
        let sx = scale[0].abs();
        let sy = scale[1].abs();
        let shape = match self {
            Self::Circle { radius } => Self::Circle {
                radius: radius * sx.max(sy),
            },
            Self::Rectangle {
                half_width,
                half_height,
            } => Self::Rectangle {
                half_width: half_width * sx,
                half_height: half_height * sy,
            },
            Self::Capsule {
                half_height,
                radius,
            } => Self::Capsule {
                half_height: half_height * sy,
                radius: radius * sx.max(sy),
            },
            Self::ConvexPolygon { vertices } => Self::ConvexPolygon {
                vertices: PolygonVertices::new(
                    &vertices
                        .as_slice()
                        .iter()
                        .map(|p| [p[0] * scale[0], p[1] * scale[1]])
                        .collect::<Vec<_>>(),
                )?,
            },
        };
        shape.validate()?;
        Ok(shape)
    }
}

impl Default for Collider2D {
    fn default() -> Self {
        Self {
            shape: ColliderShape::Rectangle {
                half_width: 16.0,
                half_height: 16.0,
            },
            is_sensor: false,
            friction: 0.5,
            restitution: 0.0,
            density: 1.0,
            layer: 0xFFFF,
            mask: 0xFFFF,
        }
    }
}

/// Joint type for 2D physics joints.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum JointType {
    /// Keeps two bodies at a fixed distance from each other.
    Distance,
    /// Revolute joint (hinge) - allows rotation around a point.
    Revolute,
    /// Prismatic joint (slider) - allows linear motion along an axis.
    Prismatic,
}

/// A 2D joint component connecting two entities via their physics bodies.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Joint2D {
    /// First entity in the joint.
    pub entity_a: String,
    /// Second entity in the joint.
    pub entity_b: String,
    /// Type of joint.
    pub joint_type: JointType,
    /// Anchor point on entity A (local coordinates).
    pub anchor_a: [f32; 2],
    /// Anchor point on entity B (local coordinates).
    pub anchor_b: [f32; 2],
    /// Reference angle (radians) - relative angle between bodies.
    pub reference_angle: f32,
    /// For distance joints: target distance.
    pub length: f32,
    /// For prismatic joints: translation limits.
    pub lower_translation: f32,
    pub upper_translation: f32,
    /// Enable translation limits.
    pub enable_limit: bool,
    /// Motor speed (for revolute/prismatic joints).
    pub motor_speed: f32,
    /// Maximum motor force/torque.
    pub max_motor_torque: f32,
    /// Enable motor.
    pub enable_motor: bool,
}

/// Validate finite, non-degenerate body/collider data before authoring or spawn.
pub fn validate_body(body: &RigidBody2D, collider: &Collider2D) -> Result<(), String> {
    if !body.linear_velocity.iter().all(|value| value.is_finite())
        || !body.angular_velocity.is_finite()
        || !body.gravity_scale.is_finite()
    {
        return Err("Body values must be finite".into());
    }
    if ![collider.friction, collider.restitution, collider.density]
        .iter()
        .all(|value| value.is_finite() && *value >= 0.0)
        || collider.restitution > 1.0
    {
        return Err("Collider material values must be valid".into());
    }
    collider.shape.validate()
}

/// Validate joint endpoints and constraint parameters.
pub fn validate_joint(joint: &Joint2D) -> Result<(), String> {
    if joint.entity_a.is_empty() || joint.entity_b.is_empty() || joint.entity_a == joint.entity_b {
        return Err("Joint endpoints must be different entities".into());
    }
    if !joint
        .anchor_a
        .iter()
        .chain(joint.anchor_b.iter())
        .chain([
            &joint.reference_angle,
            &joint.length,
            &joint.lower_translation,
            &joint.upper_translation,
            &joint.motor_speed,
            &joint.max_motor_torque,
        ])
        .all(|value| value.is_finite())
        || joint.length <= 0.0
        || joint.max_motor_torque < 0.0
        || (joint.enable_limit && joint.lower_translation > joint.upper_translation)
    {
        return Err("Joint parameters must be finite and limits ordered".into());
    }
    Ok(())
}

#[cfg(test)]
mod capability_tests {
    use super::*;
    #[test]
    fn legacy_bodies_keep_ccd_and_explicit_opt_out_roundtrips() {
        let legacy = r#"{"body_type":"Dynamic","linear_velocity":[0.0,0.0],"angular_velocity":0.0,"gravity_scale":1.0,"can_sleep":true}"#;
        let body: RigidBody2D = serde_json::from_str(legacy).unwrap();
        assert!(body.ccd_enabled);
        assert!(RigidBody2D::default().ccd_enabled);
        let disabled = RigidBody2D {
            ccd_enabled: false,
            ..body
        };
        let json = serde_json::to_string(&disabled).unwrap();
        assert_eq!(
            serde_json::from_str::<RigidBody2D>(&json).unwrap(),
            disabled
        );
        assert!(serde_json::from_str::<RigidBody2D>(
            &legacy.replace("\"can_sleep\":true", "\"can_sleep\":true,\"ccd_enabled\":1")
        )
        .is_err());
    }
    #[test]
    fn body_joint_prefab_and_solid_tilemap_capabilities_are_detected() {
        let mut project =
            crate::Project::from_toml(include_str!("../../samples/browser_physics2d/kiln.toml"))
                .unwrap();
        assert!(project_uses_physics(&project));
        project.features.clear();
        assert!(project_uses_physics(&project));
        let joint = project.scenes["main"]
            .entities
            .iter()
            .find(|entity| entity.id == "rope")
            .unwrap()
            .clone();
        for scene in project.scenes.values_mut() {
            for entity in &mut scene.entities {
                entity.components.retain(|component| {
                    !matches!(
                        component,
                        crate::Component::Physics { .. } | crate::Component::Joint { .. }
                    )
                });
            }
        }
        assert!(
            project_uses_physics(&project),
            "solid tilemaps require a capable runtime"
        );
        project
            .tilesets
            .values_mut()
            .for_each(|set| set.solid.clear());
        assert!(!project_uses_physics(&project));
        project.prefabs.insert(
            "joint".into(),
            crate::prefab::Prefab {
                id: "joint".into(),
                name: "joint".into(),
                root_entity: joint,
            },
        );
        assert!(
            project_uses_physics(&project),
            "uninstantiated prefab joints also require capability"
        );
        project.prefabs.clear();
        project.features.push("physics".into());
        assert!(
            project_uses_physics(&project),
            "explicit scripted physics intent requires capability"
        );
    }
}
