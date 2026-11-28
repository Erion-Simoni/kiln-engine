//! Animation and skeletal host calls; command commit stays in the shared scheduler.
use super::*;
impl SliceHost {
    pub(super) fn call_animation(
        &mut self,
        func_id: u32,
        args: &[Value],
    ) -> Result<Value, VmError> {
        match func_id {
            42 => {
                // play_animation(source_id, clip_name)
                let source_id = args
                    .first()
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let clip_name = args
                    .get(1)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                self.commands.push(SliceCommand::PlayAnimation {
                    source_id,
                    clip_name,
                });
                Ok(Value::I64(0))
            }
            43 => {
                // stop_animation(source_id)
                let source_id = args
                    .first()
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                self.commands
                    .push(SliceCommand::StopAnimation { source_id });
                Ok(Value::I64(0))
            }
            44 => {
                // set_animation_speed(source_id, speed)
                let source_id = args
                    .first()
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let speed = args.get(1).and_then(|v| v.to_f64()).unwrap_or(1.0);
                self.commands
                    .push(SliceCommand::SetAnimationSpeed { source_id, speed });
                Ok(Value::I64(0))
            }
            55 => {
                // create_animation_clip(source_id, clip_name, texture_path) -> void
                let source_id = args
                    .first()
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let clip_name = args
                    .get(1)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let texture_path = args
                    .get(2)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                self.commands.push(SliceCommand::CreateAnimationClip {
                    source_id,
                    clip_name,
                    texture_path,
                });
                Ok(Value::I64(0))
            }
            129 => {
                let entity = args[0]
                    .as_str()
                    .ok_or_else(|| VmError::HostCallError("Expected entity ID".into()))?;
                let name = args[1].as_str().ok_or_else(|| {
                    VmError::HostCallError("Expected animation parameter name".into())
                })?;
                let value = match &args[2] {
                    Value::Bool(v) => {
                        if *v {
                            1.0
                        } else {
                            0.0
                        }
                    }
                    v => v.to_f64().ok_or_else(|| {
                        VmError::HostCallError("Expected numeric/bool animation parameter".into())
                    })?,
                };
                if !value.is_finite() {
                    return Err(VmError::HostCallError(
                        "Animation parameter must be finite".into(),
                    ));
                }
                if !self
                    .facts
                    .entity_animation_parameters
                    .get(entity)
                    .is_some_and(|params| params.contains_key(name))
                {
                    return Ok(Value::Bool(false));
                }
                self.commands.push(SliceCommand::SetAnimationParameter {
                    entity: entity.into(),
                    name: name.into(),
                    value,
                });
                Ok(Value::Bool(true))
            }
            130 => {
                let entity = args[0]
                    .as_str()
                    .ok_or_else(|| VmError::HostCallError("Expected entity ID".into()))?;
                Ok(self
                    .facts
                    .entity_animation_states
                    .get(entity)
                    .map(|state| Value::Str(state.clone()))
                    .unwrap_or_else(|| Value::Str(String::new())))
            }
            140 => {
                let text = |i: usize| {
                    args[i]
                        .as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| VmError::HostCallError("Expected IK bone ID".into()))
                };
                let number = |i: usize| {
                    args[i]
                        .to_f64()
                        .ok_or_else(|| VmError::HostCallError("Expected IK number".into()))
                };
                let request = crate::rig::IkRequest {
                    bones: [text(0)?, text(1)?, text(2)?],
                    target: [number(3)?, number(4)?],
                    bend: number(5)?,
                    weight: number(6)?,
                };
                request.validate().map_err(VmError::HostCallError)?;
                if request
                    .bones
                    .iter()
                    .any(|id| !self.facts.entity_tween_positions.contains(id))
                {
                    return Ok(Value::Bool(false));
                }
                self.commands.push(SliceCommand::SolveIk(request));
                Ok(Value::Bool(true))
            }
            142 => {
                let entity = args[0]
                    .as_str()
                    .ok_or_else(|| VmError::HostCallError("Expected entity".into()))?
                    .to_owned();
                let clip = args[1]
                    .as_str()
                    .ok_or_else(|| VmError::HostCallError("Expected clip".into()))?
                    .to_owned();
                let seconds = args[2]
                    .to_f64()
                    .filter(|v| v.is_finite() && (0.0..=60.0).contains(v))
                    .ok_or_else(|| VmError::HostCallError("Fade duration must be 0..60".into()))?;
                self.commands.push(SliceCommand::CrossfadeAnimation {
                    entity,
                    clip,
                    seconds,
                });
                Ok(Value::Bool(true))
            }
            _ => unreachable!("animation dispatch is selected by the shared host registry"),
        }
    }
}
