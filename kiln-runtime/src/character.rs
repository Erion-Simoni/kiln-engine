//! Collision-aware kinematic movement; gravity and jump policy remain scripted.
use kiln_core::{Transform, Vec2};
#[cfg(feature = "physics")]
mod carry;
#[cfg(feature = "physics")]
pub(crate) mod platforms;
#[cfg(feature = "physics")]
mod solver;

/// World-space stair/snap distances and the maximum walkable slope in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharacterOptions {
    /// Walkable floor angle, in 0..=89 degrees from horizontal.
    pub slope_degrees: f32,
    /// Maximum automatic stair height; zero disables stepping.
    pub step_height: f32,
    /// Downward ground snap distance; zero disables snapping.
    pub snap_distance: f32,
    /// Collider membership bits treated as horizontal one-way character surfaces.
    pub one_way_mask: u16,
    /// Ignore matching one-way surfaces for an explicit drop-through request.
    pub ignore_one_way: bool,
}
impl Default for CharacterOptions {
    fn default() -> Self {
        Self {
            slope_degrees: 45.0,
            step_height: 0.0,
            snap_distance: 0.0,
            one_way_mask: 0,
            ignore_one_way: false,
        }
    }
}
impl CharacterOptions {
    /// Reject unsupported angles and unbounded/nonfinite distances.
    pub fn validate(self) -> Result<(), String> {
        if !self.slope_degrees.is_finite() || !(0.0..=89.0).contains(&self.slope_degrees) {
            return Err("Character slope must be in 0..89 degrees".into());
        }
        if [self.step_height, self.snap_distance]
            .into_iter()
            .any(|v| !v.is_finite() || !(0.0..=100_000.0).contains(&v))
        {
            return Err("Character step/snap distances must be in 0..100000 world units".into());
        }
        Ok(())
    }
}

/// Query result. Nothing is changed in ECS or Rapier until the caller commits it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharacterMovement {
    /// Physics snapshot position used by the query.
    pub start: [f32; 2],
    /// Collision-constrained world-space displacement.
    pub translation: [f32; 2],
    /// The shape is supported by walkable ground at the end of this movement.
    pub grounded: bool,
    /// Movement encountered an unwalkable surface on the left.
    pub wall_left: bool,
    /// Movement encountered an unwalkable surface on the right.
    pub wall_right: bool,
    /// Movement encountered a downward-facing surface.
    pub ceiling: bool,
    /// The solver is sliding down an unwalkable slope.
    pub sliding: bool,
}

#[cfg(feature = "physics")]
impl crate::physics::PhysicsWorld {
    /// Cast a solid Kinematic body's actual collider through the fixed-tick world.
    /// Sensors/self are excluded and both collision-group masks are respected.
    pub fn character_movement(
        &self,
        source: &str,
        delta: [f32; 2],
        options: CharacterOptions,
    ) -> Result<CharacterMovement, String> {
        options.validate()?;
        if delta
            .iter()
            .any(|v| !v.is_finite() || v.abs() > 1_000_000.0)
        {
            return Err("Character displacement must be finite and within +/-1000000".into());
        }
        let (handle, collider) = self.character_actor(source)?;
        let mut result = self
            .solve_character(handle, collider, delta, options, [None; 2])
            .movement;
        result.start = self.rigid_body_set[handle].translation().to_array();
        if result.translation.iter().any(|v| !v.is_finite()) {
            return Err("Character solver produced an invalid displacement".into());
        }
        Ok(result)
    }
    fn character_actor(
        &self,
        source: &str,
    ) -> Result<
        (
            rapier2d::prelude::RigidBodyHandle,
            &rapier2d::prelude::Collider,
        ),
        String,
    > {
        let mut matches = self
            .source_ids
            .iter()
            .filter(|(_, id)| id.as_str() == source);
        let handle = *matches.next().ok_or("Character body is not ready")?.0;
        if matches.next().is_some() {
            return Err("Character source ID is ambiguous".into());
        }
        let body = self
            .rigid_body_set
            .get(handle)
            .ok_or("Missing character body")?;
        if !body.is_kinematic() || body.colliders().len() != 1 {
            return Err("Character requires one Kinematic Physics collider".into());
        }
        let collider = &self.collider_set[body.colliders()[0]];
        if collider.is_sensor() {
            return Err("Character collider must be solid".into());
        }
        Ok((handle, collider))
    }
}

/// Publish a queried position in local space, refusing a stale/missing target.
/// Zero velocity prevents inferred kinematic motion from leaking into the next tick.
pub(crate) fn commit(
    world: &mut crate::GameWorld,
    source: &str,
    start: [f32; 2],
    target: [f32; 2],
) -> bool {
    use crate::{GlobalTransform, ParentLink, RigidBody2D, RigidBodyType, SourceId, WorldOffset};
    if crate::scene::update_global_transforms(world).is_err() {
        return false;
    }
    let entities: Vec<_> = world
        .world_ref()
        .query::<(hecs::Entity, &SourceId)>()
        .iter()
        .filter(|(_, id)| id.0 == source)
        .map(|(e, _)| e)
        .collect();
    let [entity] = entities.as_slice() else {
        return false;
    };
    let entity = *entity;
    let Ok(pose) = world
        .world_ref()
        .get::<&GlobalTransform>(entity)
        .map(|p| p.0)
    else {
        return false;
    };
    if pose.position.distance(Vec2::from_array(start)) > 0.0001 {
        return false;
    }
    if !world
        .world_ref()
        .get::<&RigidBody2D>(entity)
        .is_ok_and(|b| b.body_type == RigidBodyType::Kinematic)
    {
        return false;
    }
    let mut position = Vec2::from_array(target);
    if let Ok(parent) = world.world_ref().get::<&ParentLink>(entity) {
        let Ok(pose) = world.world_ref().get::<&GlobalTransform>(parent.0) else {
            return false;
        };
        position = (position - pose.position).rotate(Vec2::from_angle(-pose.rotation)) / pose.scale;
    } else if let Ok(offset) = world.world_ref().get::<&WorldOffset>(entity) {
        position -= Vec2::from_array(offset.0);
    }
    if !position.is_finite() {
        return false;
    }
    if let Ok(mut transform) = world.world_mut().get::<&mut Transform>(entity) {
        transform.position = position;
    } else {
        return false;
    }
    if let Ok(mut body) = world.world_mut().get::<&mut RigidBody2D>(entity) {
        body.linear_velocity = [0.0; 2];
        body.angular_velocity = 0.0;
    }
    let _ = crate::scene::update_global_transforms(world);
    true
}
