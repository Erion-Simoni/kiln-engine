//! Transient platform motion and character-only top-plane passability.
use super::{solver, CharacterMovement, CharacterOptions};
use crate::physics::PhysicsWorld;
use rapier2d::{math::Pose, prelude::*};

#[derive(Clone, Copy)]
pub(crate) struct BodyMotion {
    pub before: Pose,
    pub after: Pose,
}
impl BodyMotion {
    fn translation(self) -> Option<Vec2> {
        let delta = self.after.translation - self.before.translation;
        ((self.after.rotation.angle() - self.before.rotation.angle()).abs() < 0.00001
            && delta.is_finite()
            && delta.length_squared() <= 1.0e12)
            .then_some(delta)
    }
}
pub(crate) struct PlatformMovement {
    pub movement: CharacterMovement,
    pub support: String,
    pub ignored: String,
    pub carry: [f32; 2],
}
fn skin(collider: &Collider) -> f32 {
    (collider.shape().compute_local_aabb().extents().y * 0.01).max(0.000001)
}
fn one_way(collider: &Collider, options: CharacterOptions) -> bool {
    collider.collision_groups().memberships.bits() & u32::from(options.one_way_mask) != 0
}
fn eligible(collider: &Collider, foot: f32, dy: f32, options: CharacterOptions) -> bool {
    !one_way(collider, options)
        || (!options.ignore_one_way && dy <= 0.0 && foot >= collider.compute_aabb().maxs.y - 0.001)
}
fn overlaps(a: &Collider, b: &Collider) -> bool {
    let a = a.compute_aabb();
    let b = b.compute_aabb();
    a.mins.x <= b.maxs.x && a.maxs.x >= b.mins.x && a.mins.y <= b.maxs.y && a.maxs.y >= b.mins.y
}
impl PhysicsWorld {
    fn source_handle(&self, source: &str) -> Option<RigidBodyHandle> {
        let mut all = self
            .source_ids
            .iter()
            .filter(|(_, id)| id.as_str() == source);
        let handle = *all.next()?.0;
        if all.next().is_some() {
            None
        } else {
            Some(handle)
        }
    }
    fn platform_id(&self, collider: Option<ColliderHandle>) -> String {
        let Some(handle) = collider
            .and_then(|h| self.collider_set.get(h))
            .and_then(Collider::parent)
        else {
            return String::new();
        };
        if self
            .rigid_body_set
            .get(handle)
            .is_none_or(|b| !b.is_kinematic())
        {
            return String::new();
        }
        if self
            .platform_motions
            .get(&handle)
            .is_none_or(|m| m.translation().is_none())
        {
            return String::new();
        }
        self.source_ids
            .get(&handle)
            .filter(|id| id.len() <= 200 && self.source_handle(id) == Some(handle))
            .cloned()
            .unwrap_or_default()
    }
    pub(super) fn solve_character(
        &self,
        handle: RigidBodyHandle,
        actor: &Collider,
        delta: [f32; 2],
        options: CharacterOptions,
        skip: [Option<RigidBodyHandle>; 2],
    ) -> solver::Solution {
        let foot = actor.compute_aabb().mins.y;
        let filter = |_: ColliderHandle, c: &Collider| {
            !skip.iter().any(|h| h.is_some() && *h == c.parent())
                && eligible(c, foot, delta[1], options)
        };
        let query = self.broad_phase.as_query_pipeline(
            self.narrow_phase.query_dispatcher(),
            &self.rigid_body_set,
            &self.collider_set,
            QueryFilter::default()
                .exclude_rigid_body(handle)
                .exclude_sensors()
                .groups(actor.collision_groups())
                .predicate(&filter),
        );
        solver::solve(&query, actor, delta, options)
    }
    /// Acquire a rider's initial support before the platform's first recorded move.
    pub(crate) fn initial_platform_support(
        &self,
        source: &str,
        options: CharacterOptions,
    ) -> Result<String, String> {
        let (actor_handle, actor) = self.character_actor(source)?;
        let mut candidates = Vec::new();
        for (handle, motion) in &self.platform_motions {
            if *handle == actor_handle || motion.translation().is_none() {
                continue;
            }
            let Some(body) = self.rigid_body_set.get(*handle) else {
                continue;
            };
            for collider in body.colliders() {
                let platform = &self.collider_set[*collider];
                if platform.is_sensor()
                    || !platform.collision_groups().test(actor.collision_groups())
                {
                    continue;
                }
                let mut previous = platform.clone();
                previous.set_position(motion.before);
                if !eligible(&previous, actor.compute_aabb().mins.y, 0.0, options) {
                    continue;
                }
                let contact = rapier2d::parry::query::contact(
                    actor.position(),
                    actor.shape(),
                    previous.position(),
                    previous.shape(),
                    skin(actor) + 0.05,
                )
                .ok()
                .flatten();
                if let Some(contact) = contact.filter(|c| {
                    c.dist >= -skin(actor)
                        && -c.normal1.y >= options.slope_degrees.to_radians().cos() - 0.0001
                }) {
                    let id = self.platform_id(Some(*collider));
                    if !id.is_empty() {
                        candidates.push((contact.dist, id));
                    }
                }
            }
        }
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        Ok(candidates
            .into_iter()
            .next()
            .map(|(_, id)| id)
            .unwrap_or_default())
    }
    /// Apply the latest support translation, then solve input against this snapshot.
    pub(crate) fn platformer_movement(
        &self,
        source: &str,
        delta: [f32; 2],
        options: CharacterOptions,
        support: &str,
        ignored: &str,
    ) -> Result<PlatformMovement, String> {
        options.validate()?;
        if delta
            .iter()
            .any(|v| !v.is_finite() || v.abs() > 1_000_000.0)
        {
            return Err("Invalid platformer displacement".into());
        }
        let (handle, actor) = self.character_actor(source)?;
        let mut ignored_handle = self.source_handle(ignored).filter(|h| {
            self.rigid_body_set.get(*h).is_some_and(|b| {
                b.colliders()
                    .iter()
                    .any(|c| overlaps(actor, &self.collider_set[*c]))
            })
        });
        let mut ignored_id = if ignored_handle.is_some() {
            ignored.to_owned()
        } else {
            String::new()
        };
        let mut carry = Vec2::ZERO;
        let mut carry_flags = None;
        if let Some(platform_handle) = self
            .source_handle(support)
            .filter(|h| Some(*h) != ignored_handle && *h != handle)
        {
            let platform = self
                .rigid_body_set
                .get(platform_handle)
                .and_then(|b| b.colliders().first())
                .and_then(|h| self.collider_set.get(*h));
            let motion = self
                .platform_motions
                .get(&platform_handle)
                .and_then(|m| m.translation());
            if let (Some(platform), Some(requested)) = (platform, motion) {
                if !platform.is_sensor()
                    && platform.collision_groups().test(actor.collision_groups())
                    && !(one_way(platform, options) && options.ignore_one_way)
                    && requested.length_squared() > 1.0e-12
                {
                    let carry_options = CharacterOptions {
                        step_height: 0.0,
                        snap_distance: 0.0,
                        ..options
                    };
                    let carried = self
                        .solve_character(
                            handle,
                            actor,
                            requested.to_array(),
                            carry_options,
                            [Some(platform_handle), ignored_handle],
                        )
                        .movement;
                    carry = Vec2::from_array(carried.translation);
                    carry_flags = Some(carried);
                    if (carry.y - requested.y).abs() > skin(actor) * 0.02 + 0.0001 {
                        ignored_handle = Some(platform_handle);
                        ignored_id = support.into();
                    }
                }
            }
        }
        let mut placed = actor.clone();
        placed.set_position(Pose::from_translation(carry) * *actor.position());
        let solution =
            self.solve_character(handle, &placed, delta, options, [ignored_handle, None]);
        let mut movement = solution.movement;
        movement.start = self.rigid_body_set[handle].translation().to_array();
        movement.translation = (carry + Vec2::from_array(movement.translation)).to_array();
        if let Some(flags) = carry_flags {
            movement.wall_left |= flags.wall_left;
            movement.wall_right |= flags.wall_right;
            movement.ceiling |= flags.ceiling;
        }
        if movement.translation.iter().any(|v| !v.is_finite()) {
            return Err("Invalid platform carry result".into());
        }
        let support = if movement.grounded {
            self.platform_id(solution.ground)
        } else {
            String::new()
        };
        Ok(PlatformMovement {
            movement,
            support,
            ignored: ignored_id,
            carry: carry.to_array(),
        })
    }
}
