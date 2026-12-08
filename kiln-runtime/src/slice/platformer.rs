//! Queued platformer movement and persistent controller state share one commit.
use super::*;
use crate::platformer::{state_key, PlatformerConfig, State};
impl SliceHost {
    pub(super) fn call_platformer(&mut self, id: u32, args: &[Value]) -> Result<Value, VmError> {
        let source = args[0]
            .as_str()
            .ok_or_else(|| VmError::HostCallError("Expected platformer entity ID".into()))?;
        let key = state_key(source).map_err(VmError::HostCallError)?;
        if id == 145 {
            self.commands
                .push(SliceCommand::ResetPlatformer { state_key: key });
            return Ok(Value::Bool(true));
        }
        let axis = args[1]
            .to_f64()
            .filter(|v| v.is_finite() && (-1.0..=1.0).contains(v))
            .ok_or_else(|| VmError::HostCallError("Platformer axis must be in -1..1".into()))?;
        let held = args[2]
            .as_bool()
            .ok_or_else(|| VmError::HostCallError("Platformer jump_held must be boolean".into()))?;
        let config = PlatformerConfig::from_value(&args[3]).map_err(VmError::HostCallError)?;
        // Scene-root callbacks use an empty phase internally; script_phase()
        // exposes those as Update, just like attachment Update callbacks.
        if (!self.phase.is_empty() && self.phase != "update")
            || !self.facts.delta_time.is_finite()
            || self.facts.delta_time <= 0.0
            || self.movement_queued(source)
        {
            return Ok(Value::Bool(false));
        }
        if self.script_state.len() >= 4096 && !self.script_state.contains_key(&key) {
            return Err(VmError::HostCallError(
                "Platformer script state limit reached".into(),
            ));
        }
        let reset = self
            .commands
            .iter()
            .any(|c| matches!(c, SliceCommand::ResetPlatformer {state_key} if state_key == &key));
        let saved = if reset {
            None
        } else {
            self.script_state.get(&key)
        };
        let saved = saved
            .map(State::from_value)
            .transpose()
            .map_err(VmError::HostCallError)?;
        #[cfg(feature = "physics")]
        if let Some(physics) = &self.physics {
            let state = match saved {
                Some(state) if !state.legacy_support => state,
                previous => {
                    let Ok(probe) = physics.character_movement(source, [0.0; 2], config.movement)
                    else {
                        return Ok(Value::Bool(false));
                    };
                    let support = physics
                        .initial_platform_support(source, config.movement)
                        .unwrap_or_default();
                    let mut state = previous.unwrap_or_default();
                    state.grounded = probe.grounded || !support.is_empty();
                    state.support_source = support;
                    state.legacy_support = false;
                    state
                }
            };
            let (mut next, delta, jumped) = state.prepare(config, axis, held);
            let support = if state.grounded && config.carry_platforms {
                state.support_source.as_str()
            } else {
                ""
            };
            let Ok(motion) = physics.platformer_movement(
                source,
                delta,
                config.movement,
                support,
                &state.ignored_support,
            ) else {
                return Ok(Value::Bool(false));
            };
            let movement = motion.movement;
            let target = [
                movement.start[0] + movement.translation[0],
                movement.start[1] + movement.translation[1],
            ];
            if target.iter().any(|v| !v.is_finite()) {
                return Ok(Value::Bool(false));
            }
            next.finish(movement);
            next.support_source = if next.grounded {
                motion.support
            } else {
                String::new()
            };
            next.ignored_support = motion.ignored;
            self.commands.push(SliceCommand::MovePlatformer {
                source_id: source.into(),
                start: movement.start,
                target,
                state_key: key,
                state: next.value(),
            });
            return Ok(next.result(movement, jumped, motion.carry));
        }
        #[cfg(not(feature = "physics"))]
        let _ = (axis, held, config, saved);
        Ok(Value::Bool(false))
    }
    pub(super) fn movement_queued(&self, source: &str) -> bool {
        self.commands.iter().any(|c| matches!(c, SliceCommand::MoveCharacter {source_id,..} | SliceCommand::MovePlatformer {source_id,..} if source_id == source))
    }
}

#[cfg(all(test, not(feature = "physics")))]
mod tests {
    use super::*;
    #[test]
    fn platformer_disabled_physics_does_not_queue_or_advance_state() {
        let mut host = SliceHost::default();
        host.facts.delta_time = crate::play_clock::PLAY_STEP;
        let args = [
            Value::Str("actor".into()),
            Value::F64(0.0),
            Value::Bool(true),
            Value::Map(Default::default()),
        ];
        assert_eq!(
            host.call_platformer(144, &args).unwrap(),
            Value::Bool(false)
        );
        assert!(host.script_state.is_empty());
        assert!(host.take_commands().is_empty());
    }
}
