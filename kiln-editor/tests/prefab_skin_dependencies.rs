//! Prefab changes must not strand skin geometry or its dependencies.
use kiln_core::{Component, Entity, Prefab, PrefabOverride, Project};
use kiln_editor::editing::{apply_prefab_instance_to_definition, propagate_prefab_in_scenes};

fn fixture() -> Project {
    let mut p =
        Project::from_toml(include_str!("../../samples/advanced_animation/kiln.toml")).unwrap();
    let mut other = p.scenes["main"].clone();
    other.id = "other".into();
    p.scenes.insert("other".into(), other);
    let mut root = p.scenes["main"]
        .entities
        .iter()
        .find(|e| e.id == "skin")
        .unwrap()
        .clone();
    root.id = "skin-template".into();
    p.prefabs.insert(
        "skin-prefab".into(),
        Prefab {
            id: "skin-prefab".into(),
            name: "Skin".into(),
            root_entity: root,
        },
    );
    for scene in p.scenes.values_mut() {
        scene
            .entities
            .iter_mut()
            .find(|e| e.id == "skin")
            .unwrap()
            .components
            .push(Component::PrefabInstance {
                prefab_id: "skin-prefab".into(),
                overrides: PrefabOverride::new("skin".into()),
            });
    }
    p
}
fn skin_mut(entity: &mut Entity) -> &mut kiln_core::skin::SkinMesh {
    entity
        .components
        .iter_mut()
        .find_map(|c| match c {
            Component::SkinnedMesh { mesh } => Some(mesh),
            _ => None,
        })
        .unwrap()
}
fn json(project: &Project) -> serde_json::Value {
    serde_json::to_value(project).unwrap()
}

#[test]
fn propagation_refuses_missing_bones_invalid_weights_and_missing_sprite_atomically() {
    for kind in ["bone", "weights", "sprite"] {
        let mut p = fixture();
        let mut update = p.prefabs["skin-prefab"].clone();
        match kind {
            "bone" => skin_mut(&mut update.root_entity).bones[0].entity = "missing".into(),
            "weights" => skin_mut(&mut update.root_entity).vertices[0].influences[0].weight = 0.25,
            _ => update
                .root_entity
                .components
                .retain(|c| !matches!(c, Component::Sprite { .. })),
        }
        let before = json(&p);
        assert!(
            propagate_prefab_in_scenes(&mut p, &update).is_err(),
            "{kind}"
        );
        assert_eq!(json(&p), before, "{kind}");
    }
}

#[test]
fn apply_refuses_binding_available_only_in_the_source_scene_without_clearing_overrides() {
    let mut p = fixture();
    let main = p.scenes.get_mut("main").unwrap();
    let mut local = main
        .entities
        .iter()
        .find(|e| e.id == "upper")
        .unwrap()
        .clone();
    local.id = "local-only".into();
    main.entities.push(local);
    skin_mut(main.entities.iter_mut().find(|e| e.id == "skin").unwrap()).bones[0].entity =
        "local-only".into();
    let before = json(&p);
    assert!(apply_prefab_instance_to_definition(&mut p, "main", "skin").is_err());
    assert_eq!(json(&p), before);
}

#[test]
fn bone_prefab_cannot_remove_transform_needed_by_an_unchanged_skin() {
    let mut p = fixture();
    let mut root = p.scenes["main"]
        .entities
        .iter()
        .find(|e| e.id == "lower")
        .unwrap()
        .clone();
    root.id = "bone-template".into();
    let mut update = Prefab {
        id: "bone".into(),
        name: "Bone".into(),
        root_entity: root,
    };
    p.prefabs.insert("bone".into(), update.clone());
    for scene in p.scenes.values_mut() {
        scene
            .entities
            .iter_mut()
            .find(|e| e.id == "lower")
            .unwrap()
            .components
            .push(Component::PrefabInstance {
                prefab_id: "bone".into(),
                overrides: PrefabOverride::new("lower".into()),
            });
    }
    update
        .root_entity
        .components
        .retain(|c| !matches!(c, Component::Transform { .. }));
    let before = json(&p);
    assert!(propagate_prefab_in_scenes(&mut p, &update).is_err());
    assert_eq!(json(&p), before);
}

#[test]
fn valid_shared_skin_update_reopens_and_unchanged_legacy_skin_does_not_block_repairs() {
    let mut p = fixture();
    let mut update = p.prefabs["skin-prefab"].clone();
    skin_mut(&mut update.root_entity).vertices[2].influences[0].weight = 0.25;
    skin_mut(&mut update.root_entity).vertices[2].influences[1].weight = 0.75;
    assert_eq!(propagate_prefab_in_scenes(&mut p, &update).unwrap(), 2);
    let mut reopened = Project::from_toml(&p.to_toml().unwrap()).unwrap();
    for scene in reopened.scenes.values_mut() {
        let mesh = skin_mut(scene.entities.iter_mut().find(|e| e.id == "skin").unwrap());
        assert_eq!(mesh.vertices[2].influences[0].weight, 0.25);
    }
    // An unchanged malformed legacy skin must not prevent changing another prefab.
    let mut legacy = p.scenes["main"]
        .entities
        .iter()
        .find(|e| e.id == "skin")
        .unwrap()
        .clone();
    legacy.id = "legacy".into();
    legacy
        .components
        .retain(|c| !matches!(c, Component::PrefabInstance { .. }));
    skin_mut(&mut legacy).bones[0].entity = "legacy-missing".into();
    p.scenes.get_mut("main").unwrap().entities.push(legacy);
    assert_eq!(propagate_prefab_in_scenes(&mut p, &update).unwrap(), 2);
}

#[test]
fn single_instance_apply_rejects_invalid_published_skin_or_a_required_bone_without_transform() {
    for kind in ["bone", "weights", "sprite", "bone_transform"] {
        let mut p = fixture();
        p.scenes.remove("other");
        let mut id = "skin";
        if kind == "bone_transform" {
            let mut root = p.scenes["main"]
                .entities
                .iter()
                .find(|e| e.id == "lower")
                .unwrap()
                .clone();
            root.id = "bone-template".into();
            p.prefabs.insert(
                "bone".into(),
                Prefab {
                    id: "bone".into(),
                    name: "Bone".into(),
                    root_entity: root,
                },
            );
            let owner = p
                .scenes
                .get_mut("main")
                .unwrap()
                .entities
                .iter_mut()
                .find(|e| e.id == "lower")
                .unwrap();
            owner
                .components
                .retain(|c| !matches!(c, Component::Transform { .. }));
            owner.components.push(Component::PrefabInstance {
                prefab_id: "bone".into(),
                overrides: PrefabOverride::new("lower".into()),
            });
            id = "lower";
        } else {
            let owner = p
                .scenes
                .get_mut("main")
                .unwrap()
                .entities
                .iter_mut()
                .find(|e| e.id == "skin")
                .unwrap();
            match kind {
                "bone" => skin_mut(owner).bones[0].entity = "missing".into(),
                "weights" => skin_mut(owner).vertices[0].influences[0].weight = 0.25,
                _ => owner
                    .components
                    .retain(|c| !matches!(c, Component::Sprite { .. })),
            }
        }
        let before = json(&p);
        assert!(
            apply_prefab_instance_to_definition(&mut p, "main", id).is_err(),
            "{kind}"
        );
        assert_eq!(json(&p), before, "{kind}");
    }
}
