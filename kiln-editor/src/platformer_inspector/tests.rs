use super::*;
use crate::{
    component_command::{ComponentCommand, ComponentEdit},
    history::SceneHistory,
    project_files,
    script_editor::ScriptEditor,
};
use kiln_core::Project;
use kiln_runtime::{GameWorld, GlobalTransform, SliceSession, SourceId, Sprite};

fn project() -> Project {
    Project::from_toml(include_str!("../../../samples/platforms_2d/kiln.toml")).unwrap()
}
fn json(scene: &kiln_core::Scene) -> serde_json::Value {
    serde_json::to_value(scene).unwrap()
}

#[test]
fn opted_in_settings_use_runtime_validation_and_leave_custom_properties_alone() {
    validate(&defaults()).unwrap();
    validate(&HashMap::from([("speed".into(), -100.0)])).unwrap();
    for (name, value) in [
        (MARKER, 2.0),
        ("speed", -1.0),
        ("speed", f64::NAN),
        ("jump_speed", 10_001.0),
        ("gravity", 100_001.0),
        ("max_fall_speed", -0.1),
        ("coyote_time", 1.01),
        ("jump_buffer", -0.1),
        ("jump_cut", 1.01),
        ("slope_degrees", 90.0),
        ("step_height", -1.0),
        ("snap_distance", f64::INFINITY),
        ("one_way_mask", 4.5),
        ("one_way_mask", 65_536.0),
        ("carry_platforms", 0.5),
    ] {
        let mut properties = defaults();
        properties.insert(name.into(), value);
        assert!(validate(&properties).is_err(), "{name}={value}");
    }
    for name in defaults().keys().filter(|name| name.as_str() != MARKER) {
        let mut properties = defaults();
        properties.remove(name);
        assert!(validate(&properties).is_err(), "Missing {name}");
    }
    let mut properties = defaults();
    properties.insert("custom_acceleration".into(), -12.0);
    validate(&properties).unwrap();
    properties.insert("one_way_mask".into(), 65_535.0);
    properties.insert("carry_platforms".into(), 0.0);
    validate(&properties).unwrap();
}

#[test]
fn applied_controller_settings_are_atomic_undoable_and_saved_without_source_changes() {
    let mut project = project();
    let mut scene = project.scenes["main"].clone();
    let mut history = SceneHistory::new();
    let baseline = json(&scene);
    let mut properties = defaults();
    properties.extend([
        ("speed".into(), 42.0),
        ("mode".into(), 3.0),
        ("custom".into(), 7.0),
    ]);
    let command = |properties| ComponentCommand {
        scene_id: "main".into(),
        entity_id: "player".into(),
        edit: ComponentEdit::SetScript {
            path: "scripts/hero.ks".into(),
            properties,
        },
    };
    let mut invalid = properties.clone();
    invalid.insert("one_way_mask".into(), 2.5);
    assert!(command(invalid)
        .execute(&mut scene, &project, &mut history)
        .is_err());
    assert_eq!(json(&scene), baseline);
    assert!(history.undo(scene.clone()).is_none());
    assert!(command(properties.clone())
        .execute(&mut scene, &project, &mut history)
        .unwrap());
    let applied = json(&scene);
    assert!(!command(properties.clone())
        .execute(&mut scene, &project, &mut history)
        .unwrap());
    scene = history.undo(scene).unwrap();
    assert_eq!(json(&scene), baseline);
    assert!(
        history.undo(scene.clone()).is_none(),
        "One Apply must create one history entry"
    );
    scene = history.redo(scene).unwrap();
    assert_eq!(json(&scene), applied);
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("scripts")).unwrap();
    std::fs::write(
        root.path().join("scripts/hero.ks"),
        "// custom source must survive\n",
    )
    .unwrap();
    project.scenes.insert("main".into(), scene.clone());
    project_files::save(&project, &root.path().join("kiln.toml")).unwrap();
    let reopened = project_files::load(root.path()).unwrap().project;
    assert_eq!(json(&reopened.scenes["main"]), applied);
    assert_eq!(
        std::fs::read_to_string(root.path().join("scripts/hero.ks")).unwrap(),
        "// custom source must survive\n"
    );
    let player = scene
        .entities
        .iter_mut()
        .find(|e| e.id == "player")
        .unwrap();
    player.components.push(Component::EditorFlags {
        locked: true,
        hidden: false,
    });
    let locked = json(&scene);
    properties.insert("speed".into(), 99.0);
    assert!(command(properties)
        .execute(&mut scene, &project, &mut history)
        .is_err());
    assert_eq!(json(&scene), locked);
}

#[test]
fn controller_starter_requires_transform_and_solid_kinematic_body() {
    let p = project();
    let mut components = p.scenes["main"].entities[0].components.clone();
    require_body(&components).unwrap();
    for component in &mut components {
        if let Component::Physics { collider, .. } = component {
            collider.is_sensor = true;
        }
    }
    assert!(require_body(&components).is_err());
    for component in &mut components {
        if let Component::Physics { body, collider } = component {
            collider.is_sensor = false;
            body.body_type = RigidBodyType::Dynamic;
        }
    }
    assert!(require_body(&components).is_err());
    components.retain(|c| !matches!(c, Component::Transform { .. }));
    assert!(require_body(&components).is_err());
}

#[test]
fn created_starter_never_overwrites_and_executes_saved_movement_jump_and_drop_settings() {
    let root = tempfile::tempdir().unwrap();
    let path = ScriptEditor::create_platformer(root.path()).unwrap();
    let source = std::fs::read_to_string(root.path().join(&path)).unwrap();
    let second = ScriptEditor::create_platformer(root.path()).unwrap();
    assert_ne!(path, second);
    assert_eq!(
        std::fs::read_to_string(root.path().join(&path)).unwrap(),
        source
    );
    let mut p = project();
    let scene = p.scenes.get_mut("main").unwrap();
    scene.script = None;
    scene
        .entities
        .retain(|e| ["player", "shelf", "floor"].contains(&e.id.as_str()));
    let actor = scene
        .entities
        .iter_mut()
        .find(|e| e.id == "player")
        .unwrap();
    let Component::Script {
        path: script,
        properties,
    } = actor
        .components
        .iter_mut()
        .find(|c| matches!(c, Component::Script { .. }))
        .unwrap()
    else {
        unreachable!()
    };
    *script = path;
    *properties = defaults();
    properties.extend([
        ("speed".into(), 48.0),
        ("jump_speed".into(), 300.0),
        ("gravity".into(), 600.0),
        ("one_way_mask".into(), 4.0),
    ]);
    validate(properties).unwrap();
    let mut session = SliceSession::with_scene_sources(&p, "main", |_| Ok(source.clone())).unwrap();
    let mut world = GameWorld::new();
    kiln_runtime::spawn_scene(&mut world, &p, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    let hero = world
        .world_ref()
        .query::<(hecs::Entity, &SourceId)>()
        .iter()
        .find(|(_, id)| id.0 == "player")
        .unwrap()
        .0;
    let position = |world: &GameWorld| {
        world
            .world_ref()
            .get::<&GlobalTransform>(hero)
            .unwrap()
            .position
    };
    let tick = |session: &mut SliceSession, world: &mut GameWorld, input| {
        session.step(world, input, 1.0 / 60.0).unwrap()
    };
    for _ in 0..20 {
        tick(&mut session, &mut world, (0.0, 0.0));
    }
    let baseline = position(&world);
    tick(&mut session, &mut world, (-1.0, 0.0));
    assert!((position(&world).x - (baseline.x - 48.0 / 60.0)).abs() < 0.01);
    let mut peak = baseline.y;
    for _ in 0..100 {
        tick(&mut session, &mut world, (0.0, 1.0));
        peak = peak.max(position(&world).y);
    }
    assert!(peak > 95.0, "Jump must pass through the one-way shelf");
    assert!(
        (position(&world).y - 91.16).abs() < 0.5,
        "Held Up must land and stay on shelf: {:?}",
        position(&world)
    );
    for _ in 0..60 {
        tick(&mut session, &mut world, (0.0, -1.0));
    }
    assert!(
        (position(&world).y - baseline.y).abs() < 0.1,
        "Down must drop to the solid floor"
    );
}

#[test]
fn saved_platformer_examples_opt_in_with_complete_valid_settings() {
    for source in [
        include_str!("../../../samples/platforms_2d/kiln.toml"),
        include_str!("../../../samples/platformer_jumps/kiln.toml"),
    ] {
        let p = Project::from_toml(source).unwrap();
        let mut count = 0;
        for entity in &p.scenes["main"].entities {
            for component in &entity.components {
                if let Component::Script { properties, .. } = component {
                    assert!(enabled(properties));
                    validate(properties).unwrap();
                    count += 1;
                }
            }
        }
        assert!(count >= 4);
    }
}
