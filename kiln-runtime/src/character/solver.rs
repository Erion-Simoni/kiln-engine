//! Bounded Rapier shape casts with symmetric slopes and clearance-checked stairs.
use super::{CharacterMovement, CharacterOptions};
use rapier2d::parry::query::ShapeCastOptions;
use rapier2d::{control::KinematicCharacterController, prelude::*};

pub(super) struct Solution {
    pub movement: CharacterMovement,
    pub ground: Option<ColliderHandle>,
}

fn cast(
    query: &QueryPipeline<'_>,
    collider: &Collider,
    pose: &rapier2d::math::Pose,
    direction: Vec2,
    distance: f32,
    skin: f32,
) -> Option<(ColliderHandle, ShapeCastHit)> {
    query.cast_shape(
        pose,
        direction,
        collider.shape(),
        ShapeCastOptions {
            target_distance: skin,
            stop_at_penetration: false,
            max_time_of_impact: distance,
            compute_impact_geometry_on_penetration: true,
        },
    )
}

fn stair(
    query: &QueryPipeline<'_>,
    collider: &Collider,
    desired: Vec2,
    options: CharacterOptions,
    skin: f32,
) -> Option<Vec2> {
    let pose = *collider.position();
    let height = options.step_height + skin;
    if cast(query, collider, &pose, Vec2::Y, height, skin).is_some() {
        return None;
    }
    let raised = rapier2d::math::Pose::from_translation(Vec2::Y * height) * pose;
    let direction = Vec2::new(desired.x.signum(), 0.0);
    let min_width = collider.shape().compute_local_aabb().extents().x * 0.5 + skin;
    let distance = desired.x.abs().max(min_width);
    if cast(query, collider, &raised, direction, distance, skin).is_some() {
        return None;
    }
    let ahead = rapier2d::math::Pose::from_translation(direction * distance) * raised;
    let (handle, hit) = cast(query, collider, &ahead, -Vec2::Y, height, skin)?;
    if hit.normal1.y < options.slope_degrees.to_radians().cos() - 0.0001 {
        return None;
    }
    if query.colliders[handle]
        .parent()
        .and_then(|h| query.bodies.get(h))
        .is_some_and(|b| b.is_dynamic())
    {
        return None;
    }
    let rise = height - hit.time_of_impact;
    if rise <= skin || rise > height {
        return None;
    }
    let lifted = rapier2d::math::Pose::from_translation(Vec2::Y * rise) * pose;
    if cast(query, collider, &lifted, direction, desired.x.abs(), skin).is_some() {
        return None;
    }
    Some(Vec2::new(desired.x, rise))
}

pub(super) fn solve(
    query: &QueryPipeline<'_>,
    collider: &Collider,
    delta: [f32; 2],
    options: CharacterOptions,
) -> Solution {
    let floor_y = options.slope_degrees.to_radians().cos();
    let skin = (collider.shape().compute_local_aabb().extents().y * 0.01).max(0.000001);
    let mut result = CharacterMovement {
        start: collider.position().translation.to_array(),
        translation: [0.0; 2],
        grounded: false,
        wall_left: false,
        wall_right: false,
        ceiling: false,
        sliding: false,
    };
    let mut steep = false;
    let desired = Vec2::from_array(delta);
    let mut translation = Vec2::ZERO;
    if desired.length_squared() <= 1.0e-10 {
        // Reuse Rapier's penetration recovery for a stationary character.
        translation = KinematicCharacterController::default()
            .move_shape(
                crate::play_clock::PLAY_STEP as f32,
                query,
                collider.shape(),
                collider.position(),
                Vec2::ZERO,
                |_| {},
            )
            .translation;
    } else {
        let mut remaining = desired;
        for _ in 0..20 {
            let length = remaining.length();
            if length < 0.00001 {
                break;
            }
            let direction = remaining / length;
            let pose = rapier2d::math::Pose::from_translation(translation) * *collider.position();
            let Some((_, hit)) = cast(query, collider, &pose, direction, length, skin) else {
                translation += remaining;
                break;
            };
            let allowed = direction * hit.time_of_impact;
            translation += allowed;
            remaining -= allowed;
            let normal = hit.normal1;
            result.ceiling |= normal.y < -0.5;
            let unwalkable = normal.y >= 0.0 && normal.y < floor_y - 0.0001;
            if normal.y < floor_y - 0.0001 {
                result.wall_left |= normal.x > 0.5;
                result.wall_right |= normal.x < -0.5;
            }
            steep |= unwalkable && normal.y > 0.001;
            // Classify floors by the unsigned angle. A steep surface cannot
            // turn horizontal input into an upward climb on either side.
            if unwalkable && remaining.x * normal.x < 0.0 && desired.y <= 0.0 {
                remaining.x = 0.0;
            }
            remaining -= normal * remaining.dot(normal).min(0.0);
            translation += normal * skin * 0.005;
        }
    }
    let supported = cast(
        query,
        collider,
        collider.position(),
        -Vec2::Y,
        skin + 0.05,
        skin,
    )
    .is_some_and(|(_, hit)| hit.normal1.y >= floor_y - 0.0001);
    if options.step_height > 0.0
        && desired.y <= 0.0
        && supported
        && desired.x.abs() > translation.x.abs() + 0.0001
    {
        if let Some(step) = stair(query, collider, desired, options, skin) {
            translation = step;
        }
    }
    let target = rapier2d::math::Pose::from_translation(translation) * *collider.position();
    let snap = if supported && desired.y <= 0.0 && translation.y <= skin * 0.02 {
        options.snap_distance
    } else {
        0.0
    };
    let mut ground = None;
    if let Some((handle, hit)) = cast(
        query,
        collider,
        &target,
        -Vec2::Y,
        snap.max(skin + 0.05),
        skin,
    ) {
        if hit.normal1.y >= floor_y - 0.0001 {
            result.grounded = hit.time_of_impact <= skin + 0.05;
            if snap > 0.0 && hit.time_of_impact <= snap {
                translation.y -= hit.time_of_impact;
                result.grounded = true;
            }
            if result.grounded {
                ground = Some(handle);
            }
        }
    }
    result.translation = translation.to_array();
    result.sliding = steep && translation.y < -0.00001 && !result.grounded;
    Solution {
        movement: result,
        ground,
    }
}
