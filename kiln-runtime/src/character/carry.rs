//! Bounded curved support transport with collision-clipped upright characters.
use super::{platforms::BodyMotion, CharacterMovement, CharacterOptions};
use crate::physics::PhysicsWorld;
use rapier2d::{math::Pose, prelude::*};

const ROTATION_EPSILON: f32 = 0.00001;
const MAX_ROTATION: f32 = 0.25;
const MAX_CHORDS: usize = 8;

pub(super) struct CarryPath {
    steps: Vec<Vec2>,
    rotating: bool,
}
pub(super) struct CarryTrace {
    pub translation: Vec2,
    pub flags: Option<CharacterMovement>,
    pub detach: bool,
}

impl BodyMotion {
    pub(super) fn rotating(self) -> bool {
        (self.after.rotation * self.before.rotation.inverse())
            .angle()
            .abs()
            > ROTATION_EPSILON
    }

    pub(super) fn path(self, point: Vec2, skin: f32) -> Option<CarryPath> {
        let delta = self.after.translation - self.before.translation;
        let angle = (self.after.rotation * self.before.rotation.inverse()).angle();
        if !delta.is_finite()
            || delta.length_squared() > 1.0e12
            || !angle.is_finite()
            || angle.abs() > MAX_ROTATION
            || !self.before.rotation.angle().is_finite()
            || !point.is_finite()
        {
            return None;
        }
        if !self.rotating() {
            return Some(CarryPath {
                steps: vec![delta],
                rotating: false,
            });
        }
        let local = self.before.inverse_transform_point(point);
        let radius = local.length();
        if !radius.is_finite() || radius > 1_000_000.0 {
            return None;
        }
        // 1-cos(x) <= x*x/2: this upper bound avoids cancellation for small angles.
        let chords = (1..=MAX_CHORDS)
            .find(|n| radius * angle * angle / (8.0 * (*n * *n) as f32) <= skin * 0.25)?;
        let mut steps = Vec::with_capacity(chords);
        let mut previous = point;
        for index in 1..=chords {
            let t = index as f32 / chords as f32;
            let pose = Pose::new(
                self.before.translation + delta * t,
                self.before.rotation.angle() + angle * t,
            );
            let target = pose.transform_point(local);
            let step = target - previous;
            if !step.is_finite() || step.length_squared() > 1.0e12 {
                return None;
            }
            steps.push(step);
            previous = target;
        }
        Some(CarryPath {
            steps,
            rotating: true,
        })
    }
}

impl PhysicsWorld {
    pub(super) fn carry_character(
        &self,
        handle: RigidBodyHandle,
        actor: &Collider,
        path: &CarryPath,
        options: CharacterOptions,
        skip: [Option<RigidBodyHandle>; 2],
    ) -> CarryTrace {
        let skin = (actor.shape().compute_local_aabb().extents().y * 0.01).max(0.000001);
        let tolerance = skin * 0.02 + 0.0001;
        let options = CharacterOptions {
            step_height: 0.0,
            snap_distance: 0.0,
            ..options
        };
        let mut trace = CarryTrace {
            translation: Vec2::ZERO,
            flags: None,
            detach: false,
        };
        let mut placed = actor.clone();
        for &requested in &path.steps {
            if requested.length_squared() <= 1.0e-12 {
                continue;
            }
            let moved = self
                .solve_character(handle, &placed, requested.to_array(), options, skip)
                .movement;
            let actual = Vec2::from_array(moved.translation);
            trace.translation += actual;
            if let Some(flags) = &mut trace.flags {
                flags.wall_left |= moved.wall_left;
                flags.wall_right |= moved.wall_right;
                flags.ceiling |= moved.ceiling;
            } else {
                trace.flags = Some(moved);
            }
            placed.set_position(Pose::from_translation(trace.translation) * *actor.position());
            let error = actual - requested;
            if error.length_squared() > tolerance * tolerance {
                trace.detach = path.rotating || error.y.abs() > tolerance;
                break;
            }
        }
        trace
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carry_bounds_refuse_rapid_rotation_and_unresolvable_arc_error() {
        let motion = |angle| BodyMotion {
            before: Pose::IDENTITY,
            after: Pose::new(Vec2::ZERO, angle),
        };
        assert!(motion(0.251).path(Vec2::new(2.0, 1.0), 0.01).is_none());
        assert!(motion(0.2).path(Vec2::new(100_000.0, 1.0), 0.01).is_none());
        let path = motion(0.1).path(Vec2::new(20.0, 1.0), 0.005).unwrap();
        assert!(path.steps.len() > 1 && path.steps.len() <= 8);
    }
    #[test]
    fn orientation_wrap_uses_the_small_relative_rotation() {
        let motion = BodyMotion {
            before: Pose::new(Vec2::ZERO, std::f32::consts::PI - 0.01),
            after: Pose::new(Vec2::ZERO, -std::f32::consts::PI + 0.01),
        };
        let point = Vec2::new(2.0, 1.0);
        let path = motion.path(point, 0.01).unwrap();
        let actual: Vec2 = path.steps.into_iter().sum();
        let expected = point.rotate(Vec2::from_angle(0.02)) - point;
        assert!((actual - expected).length() < 0.00001);
    }
}
