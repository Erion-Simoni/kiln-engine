//! Opt-in platformer settings stored in the existing numeric Script properties.
use std::collections::{BTreeMap, HashMap};

use kiln_core::{physics_data::RigidBodyType, Component};
use kiln_ir::Value;
use kiln_runtime::platformer::PlatformerConfig;

pub(crate) const MARKER: &str = "__kiln_platformer";
type Properties = HashMap<String, f64>;

struct Field {
    key: &'static str,
    label: &'static str,
    max: f64,
    step: f64,
    help: &'static str,
}
const FIELDS: [Field; 11] = [
    Field { key: "speed", label: "Run speed", max: 10_000.0, step: 1.0, help: "World units per second." },
    Field { key: "jump_speed", label: "Jump speed", max: 10_000.0, step: 1.0, help: "Upward launch speed; zero disables jumping." },
    Field { key: "gravity", label: "Gravity", max: 100_000.0, step: 1.0, help: "Downward acceleration in world units per second squared." },
    Field { key: "max_fall_speed", label: "Fall speed limit", max: 10_000.0, step: 1.0, help: "Maximum downward speed in world units per second." },
    Field { key: "coyote_time", label: "Coyote time (s)", max: 1.0, step: 0.01, help: "Jump grace after leaving ground. Zero disables grace." },
    Field { key: "jump_buffer", label: "Jump buffer (s)", max: 1.0, step: 0.01, help: "Retain an early jump press until landing. Zero disables buffering." },
    Field { key: "jump_cut", label: "Jump release ratio", max: 1.0, step: 0.01, help: "Remaining upward speed on release: zero cuts fully, one keeps full height." },
    Field { key: "slope_degrees", label: "Max slope (deg)", max: 89.0, step: 1.0, help: "Steeper surfaces are walls." },
    Field { key: "step_height", label: "Step height", max: 100_000.0, step: 0.1, help: "World units; zero disables automatic stairs." },
    Field { key: "snap_distance", label: "Ground snap", max: 100_000.0, step: 0.1, help: "Downward ground snap in world units." },
    Field { key: "one_way_mask", label: "One-way layers", max: 65_535.0, step: 1.0, help: "Integer membership bitset. Zero makes all surfaces solid. Assign ordinary solids a separate layer." },
];

pub(crate) fn enabled(properties: &Properties) -> bool {
    properties.contains_key(MARKER)
}

pub(crate) fn controller_property(name: &str) -> bool {
    name == MARKER || name == "carry_platforms" || FIELDS.iter().any(|f| f.key == name)
}

pub(crate) fn defaults() -> Properties {
    let c = PlatformerConfig::default();
    [
        (MARKER, 1.0),
        ("speed", c.speed),
        ("jump_speed", c.jump_speed),
        ("gravity", c.gravity),
        ("max_fall_speed", c.max_fall_speed),
        ("coyote_time", c.coyote_time),
        ("jump_buffer", c.jump_buffer),
        ("jump_cut", c.jump_cut),
        ("slope_degrees", c.movement.slope_degrees as f64),
        ("step_height", c.movement.step_height as f64),
        ("snap_distance", c.movement.snap_distance as f64),
        ("one_way_mask", c.movement.one_way_mask as f64),
        ("carry_platforms", f64::from(c.carry_platforms)),
    ]
    .into_iter()
    .map(|(key, value)| (key.into(), value))
    .collect()
}

pub(crate) fn validate(properties: &Properties) -> Result<(), String> {
    if !enabled(properties) {
        return Ok(());
    }
    if properties[MARKER] != 1.0 {
        return Err("Unsupported Platformer Inspector version".into());
    }
    let mut fields = BTreeMap::new();
    for field in FIELDS {
        let value = properties
            .get(field.key)
            .ok_or_else(|| format!("Missing platformer setting '{}'", field.key))?;
        fields.insert(field.key.into(), Value::F64(*value));
    }
    let carry = properties
        .get("carry_platforms")
        .ok_or("Missing platformer setting 'carry_platforms'")?;
    if ![0.0, 1.0].contains(carry) {
        return Err("Platformer carry_platforms must be 0 or 1".into());
    }
    fields.insert("carry_platforms".into(), Value::Bool(*carry == 1.0));
    PlatformerConfig::from_value(&Value::Map(fields)).map(|_| ())
}

pub(crate) fn require_body(components: &[Component]) -> Result<(), &'static str> {
    if !components
        .iter()
        .any(|c| matches!(c, Component::Transform { .. }))
    {
        return Err("Add a Transform to use the platformer controller.");
    }
    if !components.iter().any(|c| {
        matches!(c, Component::Physics { body, collider }
        if body.body_type == RigidBodyType::Kinematic && !collider.is_sensor)
    }) {
        return Err("Use a Kinematic Physics body with a solid collider.");
    }
    Ok(())
}

#[derive(Clone)]
struct Draft {
    entity: String,
    path: String,
    baseline: Properties,
    edited: Properties,
}

pub(crate) fn selection(
    ui: &egui::Ui,
    root: Option<&std::path::Path>,
    scene: Option<&str>,
    selected: Option<hecs::Entity>,
    locked: bool,
) {
    type Selection = (
        Option<std::path::PathBuf>,
        Option<String>,
        Option<hecs::Entity>,
        bool,
    );
    let selected: Selection = (
        root.map(std::path::Path::to_path_buf),
        scene.map(str::to_owned),
        selected,
        locked,
    );
    ui.data_mut(|data| {
        let key = egui::Id::new("platformer-selection");
        if data.get_temp::<Selection>(key).as_ref() != Some(&selected) {
            data.remove::<Draft>(egui::Id::new("platformer-draft"));
            data.insert_temp(key, selected);
        }
    });
}

/// Return one validated property replacement only when Apply is pressed.
pub(crate) fn ui(
    ui: &mut egui::Ui,
    entity: &str,
    path: &str,
    properties: &Properties,
) -> Option<Properties> {
    let key = egui::Id::new("platformer-draft");
    let mut draft = ui
        .data_mut(|data| data.get_temp::<Draft>(key))
        .filter(|draft| {
            draft.entity == entity && draft.path == path && draft.baseline == *properties
        })
        .unwrap_or_else(|| Draft {
            entity: entity.into(),
            path: path.into(),
            baseline: properties.clone(),
            edited: properties.clone(),
        });
    ui.strong("Platformer Controller");
    ui.label("Tune collision movement and jump assistance.");
    egui::Grid::new(("platformer-fields", entity))
        .num_columns(2)
        .show(ui, |ui| {
            for field in FIELDS {
                ui.label(field.label).on_hover_text(field.help);
                let value = draft.edited.entry(field.key.into()).or_insert(0.0);
                let drag = egui::DragValue::new(value)
                    .speed(field.step)
                    .range(0.0..=field.max);
                ui.add(if field.key == "one_way_mask" {
                    drag.max_decimals(0)
                } else {
                    drag
                })
                .on_hover_text(field.help);
                ui.end_row();
            }
        });
    let mut carry = draft.edited.get("carry_platforms") == Some(&1.0);
    if ui
        .checkbox(&mut carry, "Carry translating platforms")
        .changed()
    {
        draft
            .edited
            .insert("carry_platforms".into(), f64::from(carry));
    }
    let validation = validate(&draft.edited);
    if let Err(error) = &validation {
        ui.colored_label(egui::Color32::LIGHT_RED, error);
    }
    let dirty = draft.edited != draft.baseline;
    let mut apply = false;
    let mut cancel = false;
    ui.horizontal_wrapped(|ui| {
        apply = ui
            .add_enabled(
                dirty && validation.is_ok(),
                egui::Button::new("Apply Controller"),
            )
            .clicked();
        cancel = ui.add_enabled(dirty, egui::Button::new("Cancel")).clicked();
        if ui.button("Controller Defaults").clicked() {
            draft.edited.extend(defaults());
        }
    });
    if dirty {
        ui.label("Controller changes are pending. Apply before Play or Save.");
    }
    if apply || cancel {
        ui.data_mut(|data| data.remove::<Draft>(key));
    } else {
        ui.data_mut(|data| data.insert_temp(key, draft.clone()));
    }
    apply.then_some(draft.edited)
}

#[cfg(test)]
mod tests;
