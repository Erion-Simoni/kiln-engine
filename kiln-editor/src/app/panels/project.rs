//! Project dock panel rendering.
use super::*;
impl TabViewer<'_> {
    pub(super) fn panel_assets(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
                    let rename_source = self.asset_browser.selected_source().map(str::to_owned);
                    ui.horizontal(|ui| {
                        ui.weak("Assets");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Import").clicked() {
                                self.import_assets();
                            }
                            if ui
                                .add_enabled(
                                    rename_source.is_some(),
                                    egui::Button::new("Move / Rename"),
                                )
                                .clicked()
                            {
                                if let Some(source) = rename_source.as_ref() {
                                    *self.asset_rename = Some((source.clone(), source.clone()));
                                }
                            }
                            if ui.button("Refresh").clicked() {
                                if let Some(dir) =
                                    self.asset_browser.root().map(|p| p.to_path_buf())
                                {
                                    self.asset_browser.scan(&dir);
                                }
                            }
                            if ui.button("New Folder").clicked() {
                                if let Some(dir) =
                                    self.asset_browser.root().map(|p| p.to_path_buf())
                                {
                                    if let Err(e) = std::fs::create_dir(dir.join("New Folder")) {
                                        self.log(&format!("Failed to create folder: {e}"));
                                    } else {
                                        self.asset_browser.scan(&dir);
                                    }
                                }
                            }
                        });
                        ui.add_space(8.0);
                        ui.label("Filter:");
                        ui.add(egui::TextEdit::singleline(self.asset_filter).hint_text("Search assets").desired_width(180.0));
                        if self.asset_browser.filter() != self.asset_filter {
                            self.asset_browser.set_filter(self.asset_filter.clone());
                        }
                    });

                    ui.add_space(2.0);

                    egui::ScrollArea::vertical().id_salt("asset_browser_body").show(ui,|ui| {
                    let mut scene_ids: Vec<_> = self.current_project.as_ref().map(|p| p.scenes.keys().cloned().collect()).unwrap_or_default();
                    scene_ids.sort();
                    match crate::asset_shelf::show(ui, self.asset_browser, &mut self.shell.asset_category, &mut self.shell.thumbnails, &scene_ids) {
                        Some(crate::asset_shelf::ShelfAction::OpenScript(path)) => {
                            self.project_requests.push(ProjectRequest::OpenScript(path));
                        }
                        Some(crate::asset_shelf::ShelfAction::SelectAsset(path)) => {
                            if let Err(error) = self.asset_browser.select_source(&path) { self.console_log.push(format!("[ERROR] {error}")); }
                        }
                        Some(crate::asset_shelf::ShelfAction::OpenScene(id)) => {
                            self.project_requests.push(ProjectRequest::Scene(SceneAction::Open(id)));
                        }
                        None => {}
                    }

                    if let Some((old_path, new_path)) = self.asset_rename.as_mut() {
                        let mut commit = false;
                        let mut cancel = false;
                        egui::Window::new("Move or Rename Asset")
                            .collapsible(false)
                            .resizable(false)
                            .show(ui.ctx(), |ui| {
                                ui.label(format!("Current path: {old_path}"));
                                ui.label("New project-relative path:");
                                ui.text_edit_singleline(new_path);
                                ui.horizontal(|ui| {
                                    commit = ui.button("Move").clicked();
                                    cancel = ui.button("Cancel").clicked();
                                });
                            });
                        if commit {
                            let (old_path, new_path) = self.asset_rename.take().unwrap();
                            self.project_requests
                                .push(ProjectRequest::RenameAsset { old_path, new_path });
                        } else if cancel {
                            *self.asset_rename = None;
                        }
                    }

                    // PNG preview of the selected asset.
                    if let Some(source) = self.asset_browser.preview_source().map(str::to_owned) {
                        ui.collapsing("Selected texture · import settings and preview", |ui| {
                        ui.add_space(8.0);
                        ui.label(format!("Preview: {source}"));
                        if let Some(project) = self.current_project.as_mut() {
                            if let Some(asset_id) = project.asset_ids.get(&source).cloned() {
                                ui.small(format!("Asset ID: {asset_id}"));
                                egui::ComboBox::from_id_salt("asset_import_platform").selected_text(self.shell.import_platform).show_ui(ui,|ui| {
                                    for target in ["default","windows","linux","macos","web"] {ui.selectable_value(&mut self.shell.import_platform,target,target);}
                                });
                                let target=self.shell.import_platform;
                                let mut settings=if target=="default" {project.asset_import_settings.get(&asset_id)}else{project.asset_platform_import_settings.get(&asset_id).and_then(|targets|targets.get(target)).or_else(||project.asset_import_settings.get(&asset_id))}.copied().unwrap_or_default();
                                let mut changed=false;
                                ui.horizontal(|ui| {
                                    changed|=ui.checkbox(&mut settings.is_sprite,"Sprite").changed();
                                    changed|=ui.checkbox(&mut settings.nearest_filter,"Nearest filtering").changed();
                                    changed|=ui.checkbox(&mut settings.generate_mipmaps,"Mipmaps").changed();
                                });
                                if target!="default" {
                                    ui.small("Override applies when running on this target.");
                                    if ui.button("Use default settings").clicked() {if let Some(targets)=project.asset_platform_import_settings.get_mut(&asset_id){targets.remove(target);}self.project_requests.push(ProjectRequest::RefreshVisuals);}
                                }
                                if changed {
                                    if target=="default" {project.asset_import_settings.insert(asset_id,settings);}else{project.asset_platform_import_settings.entry(asset_id).or_default().insert(target.into(),settings);}
                                    self.project_requests.push(ProjectRequest::RefreshVisuals);
                                }
                            } else {
                                ui.label("Import assets to assign a stable ID and configure import settings.");
                            }
                        }
                        let size=self.asset_browser.preview_size().unwrap_or((0,0));
                        if let Some(texture_id) = self.asset_browser.preview_texture(ui.ctx()) {
                            let scale = if size.0 > 0 {
                                96.0 / size.0 as f32
                            } else {
                                1.0
                            };
                            ui.add(egui::Image::new(texture_id).fit_to_exact_size(egui::vec2(
                                size.0 as f32 * scale,
                                size.1 as f32 * scale,
                            )));
                            if let Some((w, h)) = self.asset_browser.preview_size() {
                                ui.label(format!("{w} x {h} pixels"));
                            }
                        }
                        });
                    }

                    ui.collapsing("Asset dependencies and diagnostics",|ui| {
                        if ui.add_enabled(!self.shell.asset_diagnostics.running(),egui::Button::new("Check dependencies and duplicates")).clicked() {
                            if let (Some(project),Some(root))=(self.current_project.as_ref(),self.asset_browser.root()) {self.shell.asset_diagnostics.start(project.clone(),root.to_owned());}
                        }
                        for line in &self.shell.asset_diagnostics.lines {ui.label(line);}
                    });
                    // Decode failures are shown in the panel, not only logged.
                    let errors = self.asset_browser.errors().to_vec();
                    if !errors.is_empty() {
                        ui.add_space(8.0);
                        ui.colored_label(
                            egui::Color32::LIGHT_RED,
                            format!("{} asset(s) failed to load", errors.len()),
                        );
                        for (path, message) in &errors {
                            ui.label(format!("{path}: {message}")).on_hover_text(path);
                        }
                    }
                    });
                });
    }
    pub(super) fn panel_console(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.heading("Console");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Clear").clicked() {
                        // The console starts over, so the log only
                        // shows what happened since it was cleared.
                        self.console_log.clear();
                    }
                });
            });

            ui.add_space(8.0);

            // Console log
            egui::Frame::none()
                .fill(egui::Color32::from_gray(38))
                .rounding(4.0)
                .inner_margin(16.0)
                .show(ui, |ui| {
                    if self.console_log.is_empty() {
                        ui.label("[INFO] System initialized");
                        ui.label("[INFO] Editor ready");
                        ui.label("[INFO] WGPU backend initialized");
                    } else {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for line in self.console_log.iter() {
                                ui.label(line.as_str());
                            }
                        });
                    }
                });
        });
    }
    pub(super) fn panel_settings(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.heading("Settings");
            ui.add_space(8.0);
            if let Some(project) = self.current_project.as_mut() {
                ui.group(|ui| {
                    ui.strong("Project");
                    ui.horizontal(|ui| {
                        ui.label("Name");
                        ui.text_edit_singleline(&mut project.name);
                    });
                    ui.horizontal(|ui| {
                        ui.label("ID");
                        ui.text_edit_singleline(&mut project.id);
                    });
                    ui.label("Use a unique ID for independent game saves/settings.");
                    ui.horizontal(|ui| {
                        ui.label("Window");
                        ui.add(egui::DragValue::new(&mut project.window.width).range(320..=7680));
                        ui.add(egui::DragValue::new(&mut project.window.height).range(180..=4320));
                    });
                });
            }

            // Render Quality section
            egui::Frame::none()
                .fill(egui::Color32::from_gray(38))
                .rounding(4.0)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.strong("Render Quality");
                    ui.add_space(8.0);

                    ui.label("Current tier:");
                    ui.label(format!("{:?}", self.render_tier));
                    ui.add_space(8.0);

                    ui.label("Force tier (takes effect on next frame):");
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
                        if ui.button("Low").clicked() {
                            *self.render_tier = RenderTier::Low;
                        }
                        if ui.button("Medium").clicked() {
                            *self.render_tier = RenderTier::Medium;
                        }
                        if ui.button("High").clicked() {
                            *self.render_tier = RenderTier::High;
                        }
                    });
                    ui.add_space(8.0);

                    ui.label("Enabled effects:");
                    ui.label(format!(
                        "  Bloom passes: {}",
                        self.render_tier.max_bloom_passes()
                    ));
                    ui.label(format!(
                        "  LUT color grading: {}",
                        self.render_tier.enable_lut()
                    ));
                    ui.label(format!(
                        "  Screen-space fog: {}",
                        self.render_tier.enable_fog()
                    ));
                    ui.label(format!(
                        "  Outline effect: {}",
                        self.render_tier.enable_outline()
                    ));
                });

            ui.add_space(8.0);

            // GPU profiling (M28)
            egui::Frame::none()
                .fill(egui::Color32::from_gray(38))
                .rounding(4.0)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.strong("GPU Pass Timings");
                    ui.add_space(8.0);
                    if !self.profiler_supported {
                        ui.label("TIMESTAMP_QUERY not supported on this adapter.");
                    } else if self.pass_timings.is_empty() {
                        ui.label("Waiting for first resolved frame…");
                    } else {
                        for t in self.pass_timings {
                            ui.label(format!(
                                "  {}: {:.2} µs ({:.3} ms)",
                                t.name,
                                t.duration_us(),
                                t.duration_ms()
                            ));
                        }
                    }
                });

            ui.add_space(8.0);

            // Export section
            egui::Frame::none()
                .fill(egui::Color32::from_gray(38))
                .rounding(4.0)
                .inner_margin(12.0)
                .show(ui, |ui| {
                    ui.strong("Export");
                    ui.add_space(8.0);

                    ui.label("Export project for web (WASM):");
                    ui.add_space(4.0);

                    if ui.button("Export to Web").clicked() {
                        // Trigger export via CLI (non-blocking for UI)
                        std::thread::spawn(|| {
                            let _ = std::process::Command::new("cargo")
                                .args([
                                    "run",
                                    "--bin",
                                    "kiln-cli",
                                    "--",
                                    "export",
                                    "--output",
                                    "web-export",
                                ])
                                .status();
                        });
                    }

                    ui.add_space(4.0);
                    ui.label("Click to export. Check terminal for progress.");
                });
        });
    }
    pub(super) fn panel_build_panel(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            if let Some(project) = self.current_project.as_mut() {
                if let Some(config) = self.build_panel.render(ui, project) {
                    self.project_requests.push(ProjectRequest::Export(config));
                }
            } else {
                ui.heading("Build / Export");
                ui.add_space(8.0);
                ui.label("Open a project to build and export.");
            }
        });
    }
    pub(super) fn panel_project_hub(&mut self, ui: &mut egui::Ui) {
        let requests = std::cell::RefCell::new(Vec::new());
        crate::project_hub::render_project_hub(ui, self.project_hub, &mut |path| {
            requests.borrow_mut().push(ProjectRequest::Open(path))
        });
        self.project_requests.extend(requests.into_inner());
    }
}
