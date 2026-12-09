//! Named image import, crop drafts and a last-valid authoring preview bank.
use super::*;
use kiln_core::ui::UiImage;
use kiln_ui::authored::{
    images::{read_file, PreparedUiImages},
    UiImages,
};
use std::io::Write;

pub(super) struct ImageResourceDraft {
    id: String,
    baseline: UiImage,
    value: UiImage,
    error: Option<String>,
}
/// Validate all image resources before publishing a copied file/registration.
pub fn import_image(
    doc: &mut UiDocument,
    root: &Path,
    source: &Path,
    id: &str,
) -> Result<(), String> {
    let id = id.trim();
    if id.is_empty() || doc.images.contains_key(id) {
        return Err("Choose a unique image ID".into());
    }
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let source = if source.is_absolute() {
        source.to_owned()
    } else {
        root.join(source)
    }
    .canonicalize()
    .map_err(|e| e.to_string())?;
    let bytes = read_file(&source)?;
    let relative = if let Ok(path) = source.strip_prefix(&root) {
        path.to_owned()
    } else {
        let name = source
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or("Image filename must be UTF-8")?;
        Path::new("assets/ui").join(name)
    };
    let relative = relative
        .to_str()
        .ok_or("Image path must be UTF-8")?
        .replace('\\', "/");
    let mut candidate = doc.clone();
    candidate.images.insert(
        id.into(),
        UiImage {
            path: relative.clone(),
            ..Default::default()
        },
    );
    UiImages::prepare(&candidate, |path| {
        if path == relative {
            Ok(bytes.clone())
        } else {
            kiln_ui::authored::images::read_project_file(&root, path)
        }
    })?;
    let target = root.join(&relative);
    if target != source {
        let parent = target.parent().ok_or("Invalid image destination")?;
        let mut directory = root.clone();
        for part in ["assets", "ui"] {
            directory.push(part);
            match std::fs::symlink_metadata(&directory) {
                Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
                Ok(_) => return Err("Image destination contains a link or non-directory".into()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    std::fs::create_dir(&directory).map_err(|e| e.to_string())?;
                }
                Err(error) => return Err(error.to_string()),
            }
        }
        if !parent
            .canonicalize()
            .map_err(|e| e.to_string())?
            .starts_with(&root)
        {
            return Err("Image destination escapes the project".into());
        }
        if std::fs::symlink_metadata(&target).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err("Image destination is a symbolic link".into());
        }
        if target.exists() {
            if read_file(&target)? != bytes {
                return Err("A different image already has that filename".into());
            }
        } else {
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
                .map_err(|e| e.to_string())?;
            if let Err(error) = file.write_all(&bytes).and_then(|()| file.sync_all()) {
                let _ = std::fs::remove_file(&target);
                return Err(error.to_string());
            }
        }
    }
    *doc = candidate;
    Ok(())
}
/// Remove only a registration; referenced names refuse and files are retained.
pub fn remove_image(doc: &mut UiDocument, id: &str) -> Result<(), String> {
    if doc
        .screens
        .values()
        .any(|s| s.widgets.iter().any(|w| w.image == id && !id.is_empty()))
    {
        return Err("UI image is referenced by a widget".into());
    }
    if doc.images.remove(id).is_none() {
        return Err("UI image ID is missing".into());
    }
    Ok(())
}
impl UiLayoutEditorState {
    pub(super) fn image_resources(
        &mut self,
        ui: &mut egui::Ui,
        doc: &mut UiDocument,
        root: Option<&Path>,
    ) {
        ui.separator();
        ui.label("Named PNG images");
        ui.horizontal_wrapped(|ui| {
            ui.label("Image ID");
            ui.add(egui::TextEdit::singleline(&mut self.image_id).desired_width(120.0));
            ui.label("File path");
            ui.add(egui::TextEdit::singleline(&mut self.image_source).desired_width(310.0));
            if ui.button("Import PNG").clicked() {
                self.error = root
                    .ok_or_else(|| "Save the project first".to_string())
                    .and_then(|root| {
                        import_image(doc, root, Path::new(&self.image_source), &self.image_id)
                    })
                    .err();
                if self.error.is_none() {
                    self.image_selected = self.image_id.trim().into();
                }
            }
            if ui.button("Reload images").clicked() {
                self.image_stamp.clear();
            }
        });
        if !doc.images.contains_key(&self.image_selected) {
            self.image_selected = doc.images.keys().next().cloned().unwrap_or_default();
        }
        if self.image_selected.is_empty() {
            self.image_resource_draft = None;
            return;
        }
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("ui_image_resource")
                .selected_text(format!("Image: {}", self.image_selected))
                .show_ui(ui, |ui| {
                    for id in doc.images.keys() {
                        ui.selectable_value(&mut self.image_selected, id.clone(), id);
                    }
                });
            let in_use = doc
                .screens
                .values()
                .any(|s| s.widgets.iter().any(|w| w.image == self.image_selected));
            if ui
                .add_enabled(!in_use, egui::Button::new("Remove image"))
                .on_hover_text(
                    "Referenced registrations must be unassigned first; files are retained",
                )
                .clicked()
            {
                self.error = remove_image(doc, &self.image_selected).err();
                self.image_resource_draft = None;
            }
        });
        let Some(image) = doc.images.get(&self.image_selected) else {
            return;
        };
        ui.label(&image.path);
        if self
            .image_resource_draft
            .as_ref()
            .is_none_or(|d| d.id != self.image_selected || &d.baseline != image)
        {
            self.image_resource_draft = Some(ImageResourceDraft {
                id: self.image_selected.clone(),
                baseline: image.clone(),
                value: image.clone(),
                error: None,
            });
        }
        let draft = self.image_resource_draft.as_mut().unwrap();
        ui.horizontal_wrapped(|ui| {
            ui.label("Crop draft UV");
            for (value, prefix) in draft.value.uv.iter_mut().zip(["U0 ", "V0 ", "U1 ", "V1 "]) {
                ui.add(
                    egui::DragValue::new(value)
                        .speed(0.01)
                        .prefix(prefix)
                        .range(0.0..=1.0),
                );
            }
        });
        let mut cancel = false;
        ui.horizontal(|ui| {
            if ui.button("Apply image crop").clicked() {
                let mut candidate = doc.clone();
                candidate
                    .images
                    .insert(draft.id.clone(), draft.value.clone());
                let result = root
                    .ok_or_else(|| "No project directory".to_string())
                    .and_then(|root| {
                        UiImages::prepare(&candidate, |path| {
                            kiln_ui::authored::images::read_project_file(root, path)
                        })
                    });
                match result {
                    Ok(_) => {
                        *doc = candidate;
                        draft.baseline = draft.value.clone();
                        draft.error = None;
                    }
                    Err(error) => draft.error = Some(error),
                }
            }
            cancel = ui.button("Cancel image crop").clicked();
        });
        if let Some(error) = &draft.error {
            ui.colored_label(Color32::YELLOW, error);
        }
        if cancel {
            self.image_resource_draft = None;
        }
    }
    pub(super) fn prepare_images(
        &mut self,
        ctx: &egui::Context,
        project: &Project,
        root: Option<&Path>,
    ) {
        let doc = &project.ui;
        let options: std::collections::BTreeMap<_, _> = doc
            .images
            .values()
            .map(|image| (image.path.clone(), project.texture_options(&image.path)))
            .collect();
        let metadata: Vec<_> = doc
            .images
            .values()
            .map(|image| {
                root.and_then(|r| std::fs::metadata(r.join(&image.path)).ok())
                    .map(|m| (m.len(), m.modified().ok()))
            })
            .collect();
        let stamp = format!("{root:?}{:?}{metadata:?}{options:?}", doc.images);
        if self.image_stamp == stamp {
            return;
        }
        self.image_stamp = stamp;
        let prepared = root
            .ok_or_else(|| "No project directory for UI images".to_string())
            .and_then(|root| {
                UiImages::prepare(doc, |path| {
                    kiln_ui::authored::images::read_project_file(root, path)
                })
            });
        match prepared {
            Ok(prepared) => {
                self.publish_preview_images(ctx, prepared, &options);
                self.image_error = None;
            }
            Err(error) => {
                if !doc.images.is_empty() {
                    self.image_error = Some(error);
                }
            }
        }
    }
    fn publish_preview_images(
        &mut self,
        ctx: &egui::Context,
        prepared: PreparedUiImages,
        options: &std::collections::BTreeMap<String, [bool; 2]>,
    ) {
        let mut textures = HashMap::new();
        let mut index = 1_000_000;
        let images = prepared.upload(|path, size, rgba| {
            let key = kiln_render::TextureId(index);
            index += 1;
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [size[0] as usize, size[1] as usize],
                rgba,
            );
            textures.insert(
                key,
                ctx.load_texture(
                    format!("ui-image-{path}"),
                    image,
                    if options.get(path).is_none_or(|o| o[0]) {
                        egui::TextureOptions::NEAREST
                    } else {
                        egui::TextureOptions::LINEAR
                    },
                ),
            );
            key
        });
        self.images = images;
        self.image_textures = textures;
    }
}
