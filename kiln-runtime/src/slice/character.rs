//! Callback-atomic adapter for the fixed-tick kinematic character query.
use super::*;
impl SliceHost {
    pub(super) fn call_character(&mut self, args: &[Value]) -> Result<Value, VmError> {
        let source = args[0]
            .as_str()
            .ok_or_else(|| VmError::HostCallError("Expected character entity ID".into()))?;
        let number = |i: usize| {
            args[i]
                .to_f64()
                .map(|v| v as f32)
                .filter(|v| v.is_finite())
                .ok_or_else(|| {
                    VmError::HostCallError(
                        "Character movement expects finite numeric arguments".into(),
                    )
                })
        };
        let delta = [number(1)?, number(2)?];
        let options = crate::character::CharacterOptions {
            slope_degrees: number(3)?,
            step_height: number(4)?,
            snap_distance: number(5)?,
        };
        options.validate().map_err(VmError::HostCallError)?;
        if delta.iter().any(|v| v.abs() > 1_000_000.0) {
            return Err(VmError::HostCallError(
                "Character displacement exceeds +/-1000000".into(),
            ));
        }
        if self.commands.iter().any(
            |c| matches!(c, SliceCommand::MoveCharacter { source_id, .. } if source_id == source),
        ) {
            return Ok(Value::Bool(false));
        }
        #[cfg(feature = "physics")]
        if let Some(physics) = &self.physics {
            if let Ok(movement) = physics.character_movement(source, delta, options) {
                let target = [
                    movement.start[0] + movement.translation[0],
                    movement.start[1] + movement.translation[1],
                ];
                if target.iter().any(|v| !v.is_finite()) {
                    return Ok(Value::Bool(false));
                }
                self.commands.push(SliceCommand::MoveCharacter {
                    source_id: source.into(),
                    start: movement.start,
                    target,
                });
                return Ok(Value::Array(vec![
                    Value::Bool(movement.grounded),
                    Value::Bool(movement.wall_left),
                    Value::Bool(movement.wall_right),
                    Value::Bool(movement.ceiling),
                    Value::F64(movement.translation[0] as f64),
                    Value::F64(movement.translation[1] as f64),
                    Value::Bool(movement.sliding),
                ]));
            }
        }
        Ok(Value::Bool(false))
    }
}

#[cfg(all(test, not(feature = "physics")))]
mod tests {
    use super::*;
    #[test]
    fn disabled_physics_refuses_movement_without_queuing_commands() {
        let mut host = SliceHost::default();
        let args = [
            Value::Str("actor".into()),
            Value::F64(1.0),
            Value::F64(0.0),
            Value::F64(45.0),
            Value::F64(0.0),
            Value::F64(0.0),
        ];
        assert_eq!(host.call_character(&args).unwrap(), Value::Bool(false));
        assert!(host.take_commands().is_empty());
    }
}
