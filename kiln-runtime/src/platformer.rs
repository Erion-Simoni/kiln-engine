//! Fixed-tick platformer jump policy, persisted through existing script-state saves.
#[cfg(feature = "physics")]
use crate::character::CharacterMovement;
use crate::character::CharacterOptions;
use kiln_ir::Value;
#[cfg(feature = "physics")]
use std::collections::BTreeMap;
#[cfg(all(test, feature = "physics"))]
mod tests;

/// Validated platformer policy, in world units/seconds and seconds of input grace.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlatformerConfig {
    /// Horizontal speed in 0..10000 world units/second.
    pub speed: f64,
    /// Upward launch speed in 0..10000; zero disables jumps.
    pub jump_speed: f64,
    /// Downward acceleration in 0..100000 world units/second squared.
    pub gravity: f64,
    /// Downward speed cap in 0..10000 world units/second.
    pub max_fall_speed: f64,
    /// Airborne grace after leaving ground, in 0..1 seconds.
    pub coyote_time: f64,
    /// Retain a jump press before landing, in 0..1 seconds.
    pub jump_buffer: f64,
    /// Remaining upward speed ratio on release, in 0..1.
    pub jump_cut: f64,
    /// Geometry policy shared with the lower-level mover.
    pub movement: CharacterOptions,
    /// Carry translating/bounded rotating solid supports; disable for a custom owner.
    pub carry_platforms: bool,
}
impl Default for PlatformerConfig {
    fn default() -> Self {
        Self {
            speed: 120.0,
            jump_speed: 220.0,
            gravity: 700.0,
            max_fall_speed: 500.0,
            coyote_time: 0.1,
            jump_buffer: 0.12,
            jump_cut: 0.5,
            movement: CharacterOptions {
                slope_degrees: 45.0,
                step_height: 0.0,
                snap_distance: 1.0,
                ..Default::default()
            },
            carry_platforms: true,
        }
    }
}
impl PlatformerConfig {
    /// Decode known numeric dictionary fields; unknown names and invalid values refuse.
    pub fn from_value(value: &Value) -> Result<Self, String> {
        let Value::Map(fields) = value else {
            return Err("Platformer config must be a dictionary".into());
        };
        let mut config = Self::default();
        for (key, value) in fields {
            if key == "ignore_one_way" || key == "carry_platforms" {
                let flag = value
                    .as_bool()
                    .ok_or_else(|| format!("Platformer {key} must be boolean"))?;
                if key == "ignore_one_way" {
                    config.movement.ignore_one_way = flag;
                } else {
                    config.carry_platforms = flag;
                }
                continue;
            }
            let number = value
                .to_f64()
                .filter(|v| v.is_finite())
                .ok_or_else(|| format!("Platformer {key} must be a finite number"))?;
            match key.as_str() {
                "speed" => config.speed = number,
                "jump_speed" => config.jump_speed = number,
                "gravity" => config.gravity = number,
                "max_fall_speed" => config.max_fall_speed = number,
                "coyote_time" => config.coyote_time = number,
                "jump_buffer" => config.jump_buffer = number,
                "jump_cut" => config.jump_cut = number,
                "slope_degrees" => config.movement.slope_degrees = number as f32,
                "step_height" => config.movement.step_height = number as f32,
                "snap_distance" => config.movement.snap_distance = number as f32,
                "one_way_mask" => {
                    if !(0.0..=65535.0).contains(&number) || number.fract() != 0.0 {
                        return Err("Platformer one_way_mask must be an integer in 0..65535".into());
                    }
                    config.movement.one_way_mask = number as u16;
                }
                _ => return Err(format!("Unknown platformer setting '{key}'")),
            }
        }
        config.validate()?;
        Ok(config)
    }
    /// Enforce bounded finite settings before preparing any state or movement.
    pub fn validate(self) -> Result<(), String> {
        for (name, value, max) in [
            ("speed", self.speed, 10_000.0),
            ("jump_speed", self.jump_speed, 10_000.0),
            ("gravity", self.gravity, 100_000.0),
            ("max_fall_speed", self.max_fall_speed, 10_000.0),
            ("coyote_time", self.coyote_time, 1.0),
            ("jump_buffer", self.jump_buffer, 1.0),
            ("jump_cut", self.jump_cut, 1.0),
        ] {
            if !value.is_finite() || !(0.0..=max).contains(&value) {
                return Err(format!("Platformer {name} must be in 0..{max}"));
            }
        }
        self.movement.validate()
    }
}

/// Private versioned state encoded as an ordinary saved dictionary.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct State {
    pub velocity_y: f64,
    pub coyote_remaining: f64,
    pub buffer_remaining: f64,
    pub jump_held: bool,
    pub grounded: bool,
    pub support_source: String,
    pub ignored_support: String,
    pub legacy_support: bool,
}
pub(crate) fn state_key(source: &str) -> Result<String, String> {
    if source.is_empty() || source.len() > 200 {
        return Err("Platformer entity ID must contain 1..200 bytes".into());
    }
    Ok(format!("__kiln_platformer:{source}"))
}
pub(crate) fn validate_saved(key: &str, value: &Value) -> Result<(), String> {
    if let Some(source) = key.strip_prefix("__kiln_platformer:") {
        state_key(source)?;
        State::from_value(value)?;
    }
    Ok(())
}
impl State {
    pub(crate) fn from_value(value: &Value) -> Result<Self, String> {
        let Value::Map(fields) = value else {
            return Err("Invalid saved platformer state".into());
        };
        let legacy = fields.get("version") == Some(&Value::I64(1)) && fields.len() == 6;
        let current = fields.get("version") == Some(&Value::I64(2)) && fields.len() == 8;
        if !legacy && !current {
            return Err("Unsupported saved platformer state version/fields".into());
        }
        let number = |key: &str, min, max| {
            fields
                .get(key)
                .and_then(Value::to_f64)
                .filter(|v| v.is_finite() && (min..=max).contains(v))
                .ok_or_else(|| format!("Invalid saved platformer {key}"))
        };
        let flag = |key: &str| {
            fields
                .get(key)
                .and_then(Value::as_bool)
                .ok_or_else(|| format!("Invalid saved platformer {key}"))
        };
        Ok(Self {
            velocity_y: number("velocity_y", -10_000.0, 10_000.0)?,
            coyote_remaining: number("coyote_remaining", 0.0, 1.0)?,
            buffer_remaining: number("buffer_remaining", 0.0, 1.0)?,
            jump_held: flag("jump_held")?,
            grounded: flag("grounded")?,
            support_source: if legacy {
                String::new()
            } else {
                support_id(fields.get("support_source"))?
            },
            ignored_support: if legacy {
                String::new()
            } else {
                support_id(fields.get("ignored_support"))?
            },
            legacy_support: legacy,
        })
    }
    #[cfg(feature = "physics")]
    pub(crate) fn value(&self) -> Value {
        Value::Map(BTreeMap::from([
            ("version".into(), Value::I64(2)),
            ("velocity_y".into(), Value::F64(self.velocity_y)),
            ("coyote_remaining".into(), Value::F64(self.coyote_remaining)),
            ("buffer_remaining".into(), Value::F64(self.buffer_remaining)),
            ("jump_held".into(), Value::Bool(self.jump_held)),
            ("grounded".into(), Value::Bool(self.grounded)),
            (
                "support_source".into(),
                Value::Str(self.support_source.clone()),
            ),
            (
                "ignored_support".into(),
                Value::Str(self.ignored_support.clone()),
            ),
        ]))
    }
    /// Prepare one fixed update without mutating the caller or physics snapshot.
    #[cfg(feature = "physics")]
    pub(crate) fn prepare(
        &self,
        config: PlatformerConfig,
        axis: f64,
        held: bool,
    ) -> (Self, [f32; 2], bool) {
        let dt = crate::play_clock::PLAY_STEP;
        let decay = |remaining: f64| {
            let next = remaining - dt;
            if next > 1.0e-9 {
                next
            } else {
                0.0
            }
        };
        let pressed = held && !self.jump_held;
        let mut next = self.clone();
        next.legacy_support = false;
        next.jump_held = held;
        next.coyote_remaining = if self.grounded && self.velocity_y <= 0.0 {
            config.coyote_time
        } else {
            decay(self.coyote_remaining).min(config.coyote_time)
        };
        next.buffer_remaining = if pressed {
            config.jump_buffer
        } else {
            decay(self.buffer_remaining).min(config.jump_buffer)
        };
        next.velocity_y = (self.velocity_y - config.gravity * dt).max(-config.max_fall_speed);
        let jumped = config.jump_speed > 0.0
            && (pressed || next.buffer_remaining > 0.0)
            && (self.grounded || next.coyote_remaining > 0.0)
            && self.velocity_y <= 0.0;
        if jumped {
            next.velocity_y = config.jump_speed;
            next.coyote_remaining = 0.0;
            next.buffer_remaining = 0.0;
            next.grounded = false;
        }
        if next.velocity_y > 0.0 && ((!held && self.jump_held) || (jumped && !held)) {
            next.velocity_y *= config.jump_cut;
        }
        let dy = next.velocity_y * dt;
        (next, [(axis * config.speed * dt) as f32, dy as f32], jumped)
    }
    #[cfg(feature = "physics")]
    pub(crate) fn finish(&mut self, movement: CharacterMovement) {
        if (movement.ceiling && self.velocity_y > 0.0)
            || (movement.grounded && self.velocity_y < 0.0)
        {
            self.velocity_y = 0.0;
        }
        self.grounded = movement.grounded && self.velocity_y <= 0.0;
    }
    #[cfg(feature = "physics")]
    pub(crate) fn result(
        &self,
        movement: CharacterMovement,
        jumped: bool,
        carry: [f32; 2],
    ) -> Value {
        Value::Map(BTreeMap::from([
            ("grounded".into(), Value::Bool(self.grounded)),
            ("wall_left".into(), Value::Bool(movement.wall_left)),
            ("wall_right".into(), Value::Bool(movement.wall_right)),
            ("ceiling".into(), Value::Bool(movement.ceiling)),
            ("sliding".into(), Value::Bool(movement.sliding)),
            ("dx".into(), Value::F64(movement.translation[0] as f64)),
            ("dy".into(), Value::F64(movement.translation[1] as f64)),
            ("jumped".into(), Value::Bool(jumped)),
            ("velocity_y".into(), Value::F64(self.velocity_y)),
            ("coyote_remaining".into(), Value::F64(self.coyote_remaining)),
            ("buffer_remaining".into(), Value::F64(self.buffer_remaining)),
            (
                "support_entity".into(),
                Value::Str(self.support_source.clone()),
            ),
            ("carry_dx".into(), Value::F64(carry[0] as f64)),
            ("carry_dy".into(), Value::F64(carry[1] as f64)),
        ]))
    }
}

fn support_id(value: Option<&Value>) -> Result<String, String> {
    value
        .and_then(Value::as_str)
        .filter(|s| s.len() <= 200)
        .map(str::to_owned)
        .ok_or_else(|| "Invalid saved platformer support ID".into())
}
