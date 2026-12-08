//! Inspector dock panel rendering.
use super::*;
impl TabViewer<'_> {
    pub(super) fn panel_inspector(&mut self, ui: &mut egui::Ui) {
        if self.shell.preview_3d && !*self.is_playing {
            self.shell.preview.inspector(ui);
            return;
        }
        ui.vertical(|ui| {

                    crate::platformer_inspector::selection(ui, self.asset_browser.root(), self.scenes.active_id(), *self.selected_entity, self.editing_locked());

                    if self.editing_locked() { ui.disable(); }

                    // The selected entity is copied out, so the world can be
                    // borrowed while the inspector edits it.
                    let selected = *self.selected_entity;
                    if let Some(entity) = selected {
                        let Some(authored) = self.authored_entity(entity) else {
                            ui.label("Select a root-scene entity to edit components.");
                            return;
                        };
                        if self.authoring_flags.get(&authored.id).is_some_and(|f|f.locked) { ui.label("Locked in editor — unlock from the hierarchy context menu.");ui.disable();}
                        let has = |kind| authored.components.iter().any(|c| ComponentKind::of(c) == Some(kind));
                        let has_transform = has(ComponentKind::Transform);
                        let has_sprite = has(ComponentKind::Sprite);
                        let has_role = has(ComponentKind::Role);
                        let has_tilemap = has(ComponentKind::Tilemap);
                        if self
                            .rename_input
                            .as_ref()
                            .is_some_and(|(id, _)| id != &authored.id)
                        {
                            *self.rename_input = None;
                        }
                        if self
                            .rename_input
                            .as_ref()
                            .is_some_and(|(id, _)| id == &authored.id)
                        {
                            let mut apply_rename = false;
                            let mut cancel_rename = false;
                            let can_rename = !self.editing_locked() && !self.project_blocked;
                            ui.horizontal_wrapped(|ui| {
                                if let Some((_, name)) = self.rename_input.as_mut() {
                                    ui.add_enabled(
                                        can_rename,
                                        egui::TextEdit::singleline(name),
                                    );
                                    apply_rename = ui
                                        .add_enabled(can_rename, egui::Button::new("Apply"))
                                        .clicked();
                                    cancel_rename = ui.button("Cancel").clicked();
                                }
                            });
                            if apply_rename {
                                if let Some((entity_id, name)) = self.rename_input.take() {
                                    if let Some(scene_id) = self.scenes.active_id().map(str::to_owned) {
                                        self.project_requests.push(ProjectRequest::Entity(
                                            crate::entity_command::EntityCommand {
                                                scene_id,
                                                edit: crate::entity_command::EntityEdit::Rename {
                                                    entity_id,
                                                    name,
                                                },
                                            },
                                        ));
                                    }
                                }
                            } else if cancel_rename {
                                *self.rename_input = None;
                            }
                        } else {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(format!("{} ({})", authored.name, authored.id));
                                if ui
                                    .add_enabled(
                                        !self.editing_locked() && !self.project_blocked,
                                        egui::Button::new("Rename"),
                                    )
                                    .clicked()
                                {
                                    *self.rename_input =
                                        Some((authored.id.clone(), authored.name.clone()));
                                }
                            });
                        }
                        ui.add_space(8.0);

                        // Read current values once
                        let transform = authored.components.iter().find_map(|component| match component {
                            kiln_core::Component::Transform { x, y, rotation, scale } => Some(
                                Transform::new(*x, *y)
                                    .with_rotation(*rotation)
                                    .with_scale(kiln_core::Vec2::splat(*scale)),
                            ),
                            _ => None,
                        }).filter(|_| has_transform);
                        let sprite = self
                            .world
                            .world()
                            .get::<&Sprite>(entity)
                            .ok()
                            .map(|s| (*s).clone()).filter(|_| has_sprite);

                        // Transform component
                        if let Some(mut transform) = transform {
                            ui.add_space(4.0);
                            egui::Frame::none()
                                .fill(egui::Color32::from_gray(38))
                                .rounding(4.0)
                                .inner_margin(12.0)
                                .show(ui, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.strong("Transform");
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.menu_button("...", |ui| {
                                                    if ui.button("Remove Component").clicked() {
                                                        self.remove_component(
                                                            entity,
                                                            ComponentKind::Transform,
                                                        );
                                                        ui.close_menu();
                                                    }
                                                });
                                            },
                                        );
                                    });
                                    ui.add_space(8.0);

                                    ui.horizontal_wrapped(|ui| {
                                        ui.label("Position");
                                        ui.add_space(16.0);
                                        ui.label("X:");
                                        let response = ui.add_enabled(
                                            !self.editing_locked(),
                                            egui::DragValue::new(&mut transform.position.x)
                                                .speed(1.0),
                                        );
                                        self.transform_response(entity, transform, &response);
                                        ui.add_space(8.0);
                                        ui.label("Y:");
                                        let response = ui.add_enabled(
                                            !self.editing_locked(),
                                            egui::DragValue::new(&mut transform.position.y)
                                                .speed(1.0),
                                        );
                                        self.transform_response(entity, transform, &response);
                                    });
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label("Rotation");
                                        ui.add_space(7.0);
                                        let mut degrees = transform.rotation.to_degrees();
                                        let response = ui.add_enabled(
                                            !self.editing_locked(),
                                            egui::DragValue::new(&mut degrees)
                                                .speed(1.0)
                                                .suffix("°"),
                                        );
                                        if response.changed() {
                                            transform.rotation = degrees.to_radians();
                                        }
                                        self.transform_response(entity, transform, &response);
                                        ui.add_space(8.0);
                                        ui.label("Scale");
                                        let mut scale = transform.scale.x;
                                        let response = ui.add_enabled(
                                            !self.editing_locked(),
                                            egui::DragValue::new(&mut scale).speed(0.01),
                                        );
                                        if response.changed() {
                                            transform.scale = kiln_core::Vec2::splat(scale);
                                        }
                                        self.transform_response(entity, transform, &response);
                                    });
                                });
                        }

                        // Sprite component
                        if let Some(mut sprite) = sprite.clone() {
                            ui.add_space(8.0);
                            egui::Frame::none()
                                .fill(egui::Color32::from_gray(38))
                                .rounding(4.0)
                                .inner_margin(12.0)
                                .show(ui, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.strong("Sprite");
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.menu_button("...", |ui| {
                                                    if ui.button("Remove Component").clicked() {
                                                        self.remove_component(
                                                            entity,
                                                            ComponentKind::Sprite,
                                                        );
                                                        ui.close_menu();
                                                    }
                                                });
                                            },
                                        );
                                    });
                                    ui.add_space(8.0);

                                    ui.horizontal_wrapped(|ui| {
                                        ui.label("Color");
                                        let response = ui.color_edit_button_rgba_unmultiplied(&mut sprite.color);
                                        self.sprite_visual_response(entity, &sprite, &response);
                                    });

                                    ui.horizontal_wrapped(|ui| {
                                        ui.label("Size");
                                        ui.add_space(16.0);
                                        ui.label("W:");
                                        let response = ui.add_enabled(
                                            !self.editing_locked(),
                                            egui::DragValue::new(&mut sprite.size[0])
                                                .speed(0.5)
                                                .range(0.001..=8192.0)
                                                .suffix(" px"),
                                        );
                                        if response.changed() {
                                            self.sprite_visual_response(entity, &sprite, &response);
                                        }
                                        ui.add_space(8.0);
                                        ui.label("H:");
                                        let response = ui.add_enabled(
                                            !self.editing_locked(),
                                            egui::DragValue::new(&mut sprite.size[1])
                                                .speed(0.5)
                                                .range(0.001..=8192.0)
                                                .suffix(" px"),
                                        );
                                        if response.changed() {
                                            self.sprite_visual_response(entity, &sprite, &response);
                                        }
                                    });

                                    ui.horizontal_wrapped(|ui| {
                                        ui.label("Layer");
                                        let response = ui.add_enabled(
                                            !self.editing_locked(),
                                            egui::DragValue::new(&mut sprite.layer).speed(0.1),
                                        );
                                        if response.changed() {
                                            self.sprite_visual_response(entity, &sprite, &response);
                                        }
                                    });

                                    ui.add_space(8.0);

                                });
                        }

                        ui.add_space(12.0);
                        if let Some((texture, material, animation_clip)) = authored.components.iter().find_map(|c| match c {
                            kiln_core::Component::Sprite { texture, material, animation_clip, .. } => Some((texture, material, animation_clip)),
                            _ => None,
                        }) {
                            if self.sprite_reference_input.as_ref().is_some_and(|(id, _)| id != &authored.id) {
                                *self.sprite_reference_input = None;
                            }
                            ui.group(|ui| {
                                ui.strong("Sprite References");
                                if self.sprite_reference_input.as_ref().is_some_and(|(id, _)| id == &authored.id) {
                                    let mut apply = false;
                                    let mut cancel = false;
                                    let enabled = !self.editing_locked() && !self.project_blocked;
                                    ui.vertical(|ui| {
                                        if let Some((_, draft)) = self.sprite_reference_input.as_mut() {
                                            ui.label("Texture path");
                                            ui.add_enabled(enabled, egui::TextEdit::singleline(&mut draft.texture));
                                            if let Some(project) = self.current_project.as_ref() {
                                                let mut paths = crate::scene_view::texture_paths(project);
                                                paths.extend(
                                                    self.asset_browser
                                                        .entries()
                                                        .iter()
                                                        .filter(|entry| entry.kind == crate::assets::AssetKind::Image)
                                                        .map(|entry| entry.path.clone()),
                                                );
                                                paths.sort();
                                                paths.dedup();
                                                egui::ComboBox::from_id_salt(("sprite_texture", &authored.id))
                                                    .selected_text("Choose project texture…")
                                                    .show_ui(ui, |ui| {
                                                        for path in paths {
                                                            ui.selectable_value(&mut draft.texture, path.clone(), path);
                                                        }
                                                    });
                                            }
                                            ui.label("Material");
                                            ui.add_enabled(enabled, egui::TextEdit::singleline(&mut draft.material));
                                            if let Some(project) = self.current_project.as_ref() {
                                                let mut ids: Vec<_> = project.materials.keys().cloned().collect();
                                                ids.sort();
                                                egui::ComboBox::from_id_salt(("sprite_material", &authored.id))
                                                    .selected_text("Choose project material…")
                                                    .show_ui(ui, |ui| {
                                                        for id in ids {
                                                            ui.selectable_value(&mut draft.material, id.clone(), id);
                                                        }
                                                    });
                                            }
                                            ui.label("Animation clip");
                                            ui.add_enabled(enabled, egui::TextEdit::singleline(&mut draft.animation_clip));
                                            if let Some(project) = self.current_project.as_ref() {
                                                let mut ids: Vec<_> = project.animation_clips.keys().cloned().collect();
                                                ids.sort();
                                                egui::ComboBox::from_id_salt(("sprite_animation", &authored.id))
                                                    .selected_text("Choose project animation…")
                                                    .show_ui(ui, |ui| {
                                                        for id in ids {
                                                            ui.selectable_value(&mut draft.animation_clip, id.clone(), id);
                                                        }
                                                    });
                                            }
                                        }
                                        ui.horizontal_wrapped(|ui| {
                                            apply = ui.add_enabled(enabled, egui::Button::new("Apply")).clicked();
                                            cancel = ui.button("Cancel").clicked();
                                        });
                                    });
                                    if apply {
                                        if let Some((_, draft)) = self.sprite_reference_input.take() {
                                            let option = |value: String| (!value.trim().is_empty()).then_some(value);
                                            self.queue_component(entity, ComponentEdit::SetSpriteReferences {
                                                texture: option(draft.texture),
                                                material: option(draft.material),
                                                animation_clip: option(draft.animation_clip),
                                            });
                                        }
                                    } else if cancel {
                                        *self.sprite_reference_input = None;
                                    }
                                } else {
                                    ui.label(format!("Texture: {}", texture.as_deref().unwrap_or("(none)")));
                                    ui.label(format!("Material: {}", material.as_deref().unwrap_or("(none)")));
                                    ui.label(format!("Animation: {}", animation_clip.as_deref().unwrap_or("(none)")));
                                    if let Some(path) = texture {
                                        let image_exists = self.asset_browser.entries().iter().any(|entry| {
                                            entry.kind == crate::assets::AssetKind::Image && entry.path == *path
                                        });
                                        if !image_exists {
                                            ui.colored_label(egui::Color32::YELLOW, "Texture asset is missing or is not a PNG image");
                                        } else if self.asset_browser.errors().iter().any(|(failed_path, _)| failed_path == path) {
                                            ui.colored_label(egui::Color32::YELLOW, "Texture asset could not be decoded");
                                        }
                                    }
                                    if let Some(project) = self.current_project.as_ref() {
                                        if material.as_ref().is_some_and(|id| !project.materials.contains_key(id)) {
                                            ui.colored_label(egui::Color32::YELLOW, "Sprite material reference is missing");
                                        }
                                        if animation_clip.as_ref().is_some_and(|id| !project.animation_clips.contains_key(id)) {
                                            ui.colored_label(egui::Color32::YELLOW, "Animation clip reference is missing");
                                        }
                                    }
                                    if ui.add_enabled(!self.editing_locked() && !self.project_blocked, egui::Button::new("Edit References")).clicked() {
                                        *self.sprite_reference_input = Some((authored.id.clone(), SpriteReferenceDraft {
                                            texture: texture.clone().unwrap_or_default(),
                                            material: material.clone().unwrap_or_default(),
                                            animation_clip: animation_clip.clone().unwrap_or_default(),
                                        }));
                                    }
                                }
                            });
                        }

                        if self
                            .role_input
                            .as_ref()
                            .is_some_and(|(id, _)| id != &authored.id)
                        {
                            *self.role_input = None;
                        }
                        if let Some(role) = authored.components.iter().find_map(|c| match c { kiln_core::Component::Role { role } => Some(role), _ => None }) {
                            ui.group(|ui| {
                                if self
                                    .role_input
                                    .as_ref()
                                    .is_some_and(|(id, _)| id == &authored.id)
                                {
                                    let mut apply_role = false;
                                    let mut cancel_role = false;
                                    let can_edit = !self.editing_locked() && !self.project_blocked;
                                    ui.horizontal_wrapped(|ui| {
                                        if let Some((_, value)) = self.role_input.as_mut() {
                                            ui.add_enabled(
                                                can_edit,
                                                egui::TextEdit::singleline(value),
                                            );
                                            apply_role = ui
                                                .add_enabled(can_edit, egui::Button::new("Apply"))
                                                .clicked();
                                            cancel_role = ui.button("Cancel").clicked();
                                        }
                                    });
                                    if apply_role {
                                        if let Some((_, role)) = self.role_input.take() {
                                            self.queue_component(
                                                entity,
                                                ComponentEdit::SetRole { role },
                                            );
                                        }
                                    } else if cancel_role {
                                        *self.role_input = None;
                                    }
                                } else {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(format!("Role: {role}"));
                                        if ui
                                            .add_enabled(
                                                !self.editing_locked() && !self.project_blocked,
                                                egui::Button::new("Edit"),
                                            )
                                            .clicked()
                                        {
                                            *self.role_input =
                                                Some((authored.id.clone(), role.clone()));
                                        }
                                    });
                                }
                                if ui.button("Remove Role").clicked() { self.remove_component(entity, ComponentKind::Role); }
                            });
                        }
                        if let Some(map) = authored.components.iter().find_map(|c| match c { kiln_core::Component::Tilemap { map } => Some(map), _ => None }) {
                            let mut map_options: Vec<_> = self.current_project.as_ref()
                                .map(|project| project.tilemaps.keys().cloned().collect())
                                .unwrap_or_default();
                            map_options.sort();
                            ui.group(|ui| {
                                let map_exists = self.current_project.as_ref().is_some_and(|p| p.tilemaps.contains_key(map));
                                ui.label(format!("Tilemap: {map}"));
                                if !map_exists {
                                    ui.colored_label(egui::Color32::YELLOW, "Tilemap resource is missing");
                                }
                                if !map_options.is_empty() {
                                    egui::ComboBox::from_id_salt(("entity_tilemap", &authored.id))
                                        .selected_text("Change Tilemap…")
                                        .show_ui(ui, |ui| {
                                            for candidate in &map_options {
                                                if ui.selectable_label(candidate == map, candidate).clicked() {
                                                    self.queue_component(entity, ComponentEdit::SetTilemapReference { map: candidate.clone() });
                                                }
                                            }
                                        });
                                } else {
                                    ui.label("Create a tilemap resource in the Tilemap Editor first.");
                                }
                                if ui.button("Remove Tilemap").clicked() { self.remove_component(entity, ComponentKind::Tilemap); }
                            });
                        }
                        if has_sprite {
                            let mut settings=authored.components.iter().find_map(|component|match component{kiln_core::Component::SpriteLayout {settings}=>Some(*settings),_=>None}).unwrap_or_default();
                            ui.collapsing("Sprite Pivot / Pixel Scale / Parallax",|ui|{
                                if crate::sprite_editor::layout_ui(ui,&mut settings) {self.queue_component(entity,ComponentEdit::SetVisual(kiln_core::Component::SpriteLayout {settings}));}
                            });
                        }
                        if has_sprite {
                            let scope=format!("{:?}:{}",self.asset_browser.root(),self.scenes.active_id().unwrap_or(""));
                            let graph=self.current_project.as_ref().and_then(|project|crate::animation_graph_editor::show(ui,&mut self.anim_editor.graph_editor,&authored,&project.animation_clips,&scope));
                            if let Some(graph)=graph {self.queue_component(entity,ComponentEdit::SetVisual(kiln_core::Component::AnimationGraph {graph}));}
                            let mesh=self.current_project.as_ref().and_then(|p|self.scenes.active_id().and_then(|id|p.scenes.get(id))).and_then(|scene|crate::skin_editor::show(ui,&mut self.anim_editor.skin_editor,scene,&authored,&scope));
                            if let Some(mesh)=mesh{self.queue_component(entity,ComponentEdit::SetVisual(kiln_core::Component::SkinnedMesh{mesh}));}
                            if authored.components.iter().any(|c|matches!(c,kiln_core::Component::SkinnedMesh{..}))&&ui.button("Remove Skinned Mesh").clicked(){self.remove_component(entity,ComponentKind::SkinnedMesh);}

                            if authored.components.iter().any(|c|matches!(c,kiln_core::Component::AnimationGraph {..})) && ui.button("Remove Animation States").clicked() {
                                self.remove_component(entity,ComponentKind::AnimationGraph);
                            }
                        }
                        if authored.components.iter().any(|component|matches!(component,kiln_core::Component::Particles {..})) {
                            ui.label("Saved particle effect: edit in VFX Editor.");
                            if ui.button("Remove Particles").clicked() {self.remove_component(entity,ComponentKind::Particles);}
                        } else if ui.button("+ Particles").clicked() {self.add_component(entity,ComponentKind::Particles);}
                        if let Some((mut body, mut collider)) = authored.components.iter().find_map(|component| match component {
                            kiln_core::Component::Physics { body, collider } => Some((*body,*collider)), _=>None,
                        }) {
                            ui.group(|ui| {
                                ui.strong("Physics Body / Collider");
                                if crate::physics_inspector::body_ui(ui,&mut body,&mut collider) { self.queue_component(entity,ComponentEdit::SetPhysics {body,collider}); }
                                if ui.button("Remove Physics").clicked() { self.remove_component(entity,ComponentKind::Physics); }
                            });
                        } else if ui.button("+ Physics Body / Collider").clicked() { self.add_component(entity,ComponentKind::Physics); }
                        if let Some(joint)=authored.components.iter().find_map(|component| match component {kiln_core::Component::Joint {joint}=>Some(joint.clone()),_=>None}) {
                            ui.group(|ui| {
                                ui.strong("Physics Joint");
                                let key = ui.id().with(("joint_draft", self.asset_browser.root(), self.scenes.active_id(), &authored.id));
                                let error_key = key.with("error");
                                let mut draft = ui.data(|data| data.get_temp::<(kiln_core::physics_data::Joint2D,kiln_core::physics_data::Joint2D)>(key))
                                    .filter(|(base,_)| base == &joint).unwrap_or_else(|| (joint.clone(),joint.clone()));
                                if crate::physics_inspector::joint_ui(ui,&mut draft.1) {
                                    ui.data_mut(|data| data.remove::<String>(error_key));
                                }
                                ui.small("Apply Joint commits these fields together; Cancel discards them.");
                                let mut clear = false;
                                ui.horizontal_wrapped(|ui| {
                                    if ui.button("Apply Joint").clicked() {
                                        let result = kiln_core::physics_data::validate_joint(&draft.1).and_then(|_| {
                                            let project = self.current_project.as_ref().ok_or("No project loaded")?;
                                            let scene = self.scenes.active_id().and_then(|id| project.scenes.get(id)).ok_or("No active scene")?;
                                            crate::scene_references::require_joint_endpoints(project,scene,&draft.1)
                                        });
                                        match result {
                                            Ok(()) => {self.queue_component(entity,ComponentEdit::SetJoint {joint:draft.1.clone()});clear=true;}
                                            Err(error) => {ui.data_mut(|data| data.insert_temp(error_key,error));}
                                        }
                                    }
                                    clear |= ui.button("Cancel Joint Edit").clicked();
                                });
                                if let Some(error) = ui.data(|data|data.get_temp::<String>(error_key)) {ui.colored_label(egui::Color32::LIGHT_RED,error);}
                                if clear {ui.data_mut(|data| {data.remove::<(kiln_core::physics_data::Joint2D,kiln_core::physics_data::Joint2D)>(key);data.remove::<String>(error_key);});}
                                else {ui.data_mut(|data|data.insert_temp(key,draft));}
                                if ui.button("Remove Joint").clicked() {self.remove_component(entity,ComponentKind::Joint);}
                            });
                        } else {
                            let targets: Vec<_>=self.current_project.as_ref().and_then(|project| self.scenes.active_id().and_then(|id| project.scenes.get(id))).map(|scene| scene.entities.iter().filter(|candidate| candidate.id!=authored.id).map(|candidate| candidate.id.clone()).collect()).unwrap_or_default();
                            ui.menu_button("+ Joint to Entity",|ui| {
                                for target in targets {if ui.button(&target).clicked() {
                                    self.queue_component(entity,ComponentEdit::Add(kiln_core::Component::Joint {joint:kiln_core::physics_data::Joint2D {
                                        entity_a:authored.id.clone(),entity_b:target,joint_type:kiln_core::physics_data::JointType::Distance,anchor_a:[0.0;2],anchor_b:[0.0;2],reference_angle:0.0,length:32.0,lower_translation:-32.0,upper_translation:32.0,enable_limit:false,motor_speed:0.0,max_motor_torque:0.0,enable_motor:false,
                                    }}));ui.close_menu();
                                }}
                            });
                        }
                        if let Some((path, properties)) = authored.components.iter().find_map(|component| match component {
                            kiln_core::Component::Script { path, properties } => Some((path.clone(), properties.clone())), _ => None,
                        }) {
                            ui.group(|ui| {
                                ui.strong("Character Script");
                                ui.label(egui::RichText::new(&path).monospace());
                                if ui.button("Open Script").clicked() {
                                    self.project_requests.push(ProjectRequest::OpenScript(path.clone()));
                                }
                                if !self.asset_browser.entries().iter().any(|entry| entry.path == path) {
                                    ui.colored_label(egui::Color32::YELLOW, "Script resource is missing");
                                }
                                let mut edited = properties.clone();
                                let platformer = crate::platformer_inspector::enabled(&properties);
                                if platformer {
                                    if let Err(error) = crate::platformer_inspector::require_body(&authored.components) {
                                        ui.colored_label(egui::Color32::YELLOW, error);
                                    }
                                    if let Some(settings) = crate::platformer_inspector::ui(ui, &authored.id, &path, &properties) {
                                        self.queue_component(entity, ComponentEdit::SetScript { path: path.clone(), properties: settings });
                                    }
                                    ui.separator();
                                    ui.label("Custom script properties");
                                }
                                let mut names: Vec<_> = properties.keys().cloned().collect(); names.sort();
                                if platformer { names.retain(|name| !crate::platformer_inspector::controller_property(name)); }
                                let mut changed = false;
                                for name in names {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(&name);
                                        if let Some(value) = edited.get_mut(&name) { changed |= ui.add(egui::DragValue::new(value)).changed(); }
                                    });
                                }
                                let widget_id = ui.id().with(("script-property-name", &authored.id));
                                let mut name = ui.data_mut(|data| data.get_temp::<String>(widget_id).unwrap_or_default());
                                ui.horizontal_wrapped(|ui| {
                                    ui.text_edit_singleline(&mut name);
                                    if ui.button("Add Property").clicked() && !name.trim().is_empty()
                                        && !(platformer && crate::platformer_inspector::controller_property(name.trim())) {
                                        edited.entry(name.trim().into()).or_insert(0.0); changed = true;
                                    }
                                });
                                ui.data_mut(|data| data.insert_temp(widget_id, name));
                                if changed { self.queue_component(entity, ComponentEdit::SetScript { path: path.clone(), properties: edited }); }
                                if ui.button("Remove Script").clicked() { self.remove_component(entity, ComponentKind::Script); }
                            });
                        } else {
                            let scripts: Vec<_> = self.asset_browser.entries().iter().filter(|entry| entry.path.ends_with(".ks")).map(|entry| entry.path.clone()).collect();
                            ui.heading("Character Script");
                            ui.label("Add behavior to this character. Start with movement or attach a .ks file.");
                            let can_create = !self.editing_locked() && !self.project_blocked
                                && authored.components.iter().any(|c| matches!(c, kiln_core::Component::Transform { .. }));
                            let body_ready = crate::platformer_inspector::require_body(&authored.components);
                            if ui.add_enabled(can_create && body_ready.is_ok(), egui::Button::new("+ Create Platformer Controller"))
                                .on_hover_text("Create collision movement, jumping and drop-through. Requires a solid Kinematic Physics body.").clicked() {
                                let result = self.shell.script_editor.require_saved().and_then(|_| {
                                    let root = self.asset_browser.root().ok_or("Open a project first")?.to_path_buf();
                                    let path = crate::script_editor::ScriptEditor::create_platformer(&root)?;
                                    self.asset_browser.scan(&root);
                                    Ok(path)
                                });
                                match result {
                                    Ok(path) => {
                                        self.queue_component(entity, ComponentEdit::Add(kiln_core::Component::Script {
                                            path: path.clone(), properties: crate::platformer_inspector::defaults(),
                                        }));
                                        self.project_requests.push(ProjectRequest::OpenScript(path));
                                    }
                                    Err(error) => self.project_requests.push(ProjectRequest::ScriptError(error)),
                                }
                            }
                            if let Err(error) = body_ready { ui.small(error); }
                            if ui.add_enabled(can_create, egui::Button::new("+ Create Movement Script"))
                                .on_hover_text("Create and attach arrow/WASD movement. Requires a Transform.").clicked() {
                                let result = self.shell.script_editor.require_saved().and_then(|_| {
                                    let root = self.asset_browser.root().ok_or("Open a project first")?.to_path_buf();
                                    let path = crate::script_editor::ScriptEditor::create_movement(&root)?;
                                    self.asset_browser.scan(&root);
                                    Ok(path)
                                });
                                match result {
                                    Ok(path) => {
                                        self.queue_component(entity, ComponentEdit::Add(kiln_core::Component::Script {
                                            path: path.clone(), properties: HashMap::from([("speed".into(), 180.0)]),
                                        }));
                                        self.project_requests.push(ProjectRequest::OpenScript(path));
                                    }
                                    Err(error) => self.project_requests.push(ProjectRequest::ScriptError(error)),
                                }
                            }
                            ui.menu_button("Attach Script", |ui| {
                                if scripts.is_empty() { ui.label("Add a .ks file to the project and refresh Assets."); }
                                for path in scripts {
                                    if ui.button(&path).clicked() {
                                        self.queue_component(entity, ComponentEdit::Add(kiln_core::Component::Script { path, properties: HashMap::new() }));
                                        ui.close_menu();
                                    }
                                }
                            });
                        }
                        if authored.components.iter().any(|component| matches!(component, kiln_core::Component::PrefabInstance { .. })) {
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Prefab instance");
                                let can_revert = !self.editing_locked() && !self.project_blocked;
                                if ui.add_enabled(can_revert, egui::Button::new("Apply Overrides to Prefab")).clicked() {
                                    self.project_requests.push(ProjectRequest::ApplyPrefabInstance(authored.id.clone()));
                                }
                                if ui.add_enabled(can_revert, egui::Button::new("Revert Overrides")).clicked() {
                                    if let Some(scene_id) = self.scenes.active_id().map(str::to_owned) {
                                        self.project_requests.push(ProjectRequest::Entity(
                                            crate::entity_command::EntityCommand {
                                                scene_id,
                                                edit: crate::entity_command::EntityEdit::RevertPrefabOverrides {
                                                    entity_id: authored.id.clone(),
                                                },
                                            },
                                        ));
                                    }
                                }
                            });
                        }
                        ui.add_space(12.0);
                        ui.horizontal_wrapped(|ui| {
                            if !has_transform && ui.button("+ Transform").clicked() { self.add_component(entity, ComponentKind::Transform); }
                            if !has_sprite && ui.button("+ Sprite").clicked() { self.add_component(entity, ComponentKind::Sprite); }
                            if !has_role && ui.button("+ Role").clicked() { self.add_component(entity, ComponentKind::Role); }
                            if !has_tilemap {
                                ui.menu_button("+ Tilemap", |ui| {
                                    let mut maps: Vec<_> = self.current_project.as_ref().map(|p| p.tilemaps.keys().cloned().collect()).unwrap_or_default();
                                    maps.sort();
                                    if maps.is_empty() { ui.label("Create a tilemap resource in the Tilemap Editor first."); }
                                    for map in maps {
                                        if ui.button(&map).clicked() {
                                            self.queue_component(entity, ComponentEdit::Add(kiln_core::Component::Tilemap { map }));
                                            ui.close_menu();
                                        }
                                    }
                                });
                            }
                        });
                        if has_transform && has_sprite && has_role && has_tilemap { ui.label("The entity has every inspector component."); }
                    } else {
                        ui.add_space(32.0);
                        ui.vertical(|ui| {
                            ui.label("No entity selected");
                            ui.add_space(8.0);
                            ui.label(
                                "Select an entity in the hierarchy or scene to inspect it",
                            );
                        });
                    }
                });
        crate::editor_shell::EditorShell::future_components(ui);
    }
}
