//! Bounded named PNG preparation and overlay-owned texture handles.
use crate::{Rect, UiQuad};
use kiln_core::ui::{UiDocument, UiImage, UiImageFit};
use kiln_render::{SpriteInstance, TextureId};
use std::{collections::BTreeMap, io::Cursor};

/// Per-file PNG byte limit before Rust decoding.
pub const MAX_UI_IMAGE_BYTES: usize = 16 * 1024 * 1024;
/// Maximum UI source dimension; independent of world texture limits.
pub const MAX_UI_IMAGE_DIMENSION: u32 = 4096;
/// Aggregate unique decoded RGBA8 data in one prepared UI bank.
pub const MAX_UI_IMAGE_PIXELS: usize = 64 * 1024 * 1024;

/// Overlay texture and full-source dimensions for one named cropped image.
#[derive(Debug, Clone, Copy)]
pub struct UiImageTexture {
    pub texture: TextureId,
    pub size: [u32; 2],
    pub uv: [f32; 4],
}
/// Prepared overlay handles. GPU ownership stays with the caller's renderer.
#[derive(Debug, Default)]
pub struct UiImages {
    images: BTreeMap<String, UiImageTexture>,
}
/// All bounded sources validated before the first upload or publication.
pub struct PreparedUiImages {
    resources: BTreeMap<String, UiImage>,
    decoded: BTreeMap<String, ([u32; 2], Vec<u8>)>,
}
impl UiImages {
    /// Look up a named resource without resolving arbitrary runtime paths.
    pub fn get(&self, id: &str) -> Option<&UiImageTexture> {
        self.images.get(id)
    }
    /// Validate every named image and decode unique source paths before uploading.
    pub fn prepare(
        doc: &UiDocument,
        mut read: impl FnMut(&str) -> Result<Vec<u8>, String>,
    ) -> Result<PreparedUiImages, String> {
        doc.validate()?;
        let mut decoded = BTreeMap::new();
        let mut total = 0usize;
        for (id, spec) in &doc.images {
            if decoded.contains_key(&spec.path) {
                continue;
            }
            let image = (|| {
                let bytes = read(&spec.path)?;
                let size = png_size(&bytes)?;
                let cost = (size[0] as usize)
                    .checked_mul(size[1] as usize)
                    .and_then(|n| n.checked_mul(4))
                    .ok_or("UI image size overflow")?;
                total = total
                    .checked_add(cost)
                    .ok_or("UI image bank size overflow")?;
                if total > MAX_UI_IMAGE_PIXELS {
                    return Err("UI image bank exceeds 64 MiB decoded RGBA8".into());
                }
                let mut reader =
                    image::ImageReader::with_format(Cursor::new(&bytes), image::ImageFormat::Png);
                let mut limits = image::Limits::default();
                limits.max_image_width = Some(MAX_UI_IMAGE_DIMENSION);
                limits.max_image_height = Some(MAX_UI_IMAGE_DIMENSION);
                limits.max_alloc = Some(MAX_UI_IMAGE_PIXELS as u64);
                reader.limits(limits);
                let rgba = reader
                    .decode()
                    .map_err(|e| format!("PNG decode: {e}"))?
                    .to_rgba8();
                Ok((size, rgba.into_raw()))
            })()
            .map_err(|e: String| format!("UI image '{id}' ({}): {e}", spec.path))?;
            decoded.insert(spec.path.clone(), image);
        }
        Ok(PreparedUiImages {
            resources: doc.images.clone(),
            decoded,
        })
    }
    /// Load with a host-specific reader/uploader; failures perform no uploads.
    pub fn load(
        doc: &UiDocument,
        read: impl FnMut(&str) -> Result<Vec<u8>, String>,
        upload: impl FnMut(&str, [u32; 2], &[u8]) -> TextureId,
    ) -> Result<Self, String> {
        Ok(Self::prepare(doc, read)?.upload(upload))
    }
    pub(super) fn quads(
        &self,
        id: &str,
        bounds: Rect,
        fit: UiImageFit,
        tint: [f32; 4],
    ) -> Vec<UiQuad> {
        if id.is_empty() {
            return Vec::new();
        }
        let Some(image) = self.get(id) else {
            let mut out = Vec::new();
            for y in 0..2 {
                for x in 0..2 {
                    let color = if (x + y) % 2 == 0 {
                        [1.0, 0.0, 1.0, tint[3]]
                    } else {
                        [0.05, 0.02, 0.05, tint[3]]
                    };
                    out.push(UiQuad::rect(
                        bounds.x + x as f32 * bounds.width / 2.0,
                        bounds.y + y as f32 * bounds.height / 2.0,
                        bounds.width / 2.0,
                        bounds.height / 2.0,
                        color,
                    ));
                }
            }
            return out;
        };
        fit_quad(*image, bounds, fit, tint).into_iter().collect()
    }
}
impl PreparedUiImages {
    /// Upload each unique path once, then map all named regions onto those handles.
    pub fn upload(self, mut upload: impl FnMut(&str, [u32; 2], &[u8]) -> TextureId) -> UiImages {
        let mut handles = BTreeMap::new();
        for (path, (size, rgba)) in self.decoded {
            handles.insert(path.clone(), (upload(&path, size, &rgba), size));
        }
        let images = self
            .resources
            .into_iter()
            .map(|(id, spec)| {
                let (texture, size) = handles[&spec.path];
                (
                    id,
                    UiImageTexture {
                        texture,
                        size,
                        uv: spec.uv,
                    },
                )
            })
            .collect();
        UiImages { images }
    }
}
/// Bound a native file read before allocating the encoded image buffer.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_file(path: &std::path::Path) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(MAX_UI_IMAGE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > MAX_UI_IMAGE_BYTES {
        return Err("UI PNG exceeds 16 MiB encoded".into());
    }
    Ok(bytes)
}
fn png_size(bytes: &[u8]) -> Result<[u32; 2], String> {
    if bytes.len() > MAX_UI_IMAGE_BYTES {
        return Err("UI PNG exceeds 16 MiB encoded".into());
    }
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("UI images require PNG data".into());
    }
    let (w, h) = image::ImageReader::with_format(Cursor::new(bytes), image::ImageFormat::Png)
        .into_dimensions()
        .map_err(|e| e.to_string())?;
    if w == 0 || h == 0 || w > MAX_UI_IMAGE_DIMENSION || h > MAX_UI_IMAGE_DIMENSION {
        return Err("UI image dimensions must be within 1..4096".into());
    }
    Ok([w, h])
}
fn fit_quad(image: UiImageTexture, b: Rect, fit: UiImageFit, tint: [f32; 4]) -> Option<UiQuad> {
    if b.width <= 0.0 || b.height <= 0.0 {
        return None;
    }
    let mut uv = image.uv;
    let mut bounds = b;
    let sw = f64::from(image.size[0]) * f64::from(uv[2] - uv[0]);
    let sh = f64::from(image.size[1]) * f64::from(uv[3] - uv[1]);
    if sw <= 0.0 || sh <= 0.0 {
        return None;
    }
    let bw = f64::from(b.width);
    let bh = f64::from(b.height);
    match fit {
        UiImageFit::Stretch => {}
        UiImageFit::Contain => {
            let scale = (bw / sw).min(bh / sh);
            let w = (sw * scale) as f32;
            let h = (sh * scale) as f32;
            bounds = Rect::new(b.x + (b.width - w) / 2.0, b.y + (b.height - h) / 2.0, w, h);
        }
        UiImageFit::Cover => {
            let scale = (bw / sw).max(bh / sh);
            let du = (bw / scale / f64::from(image.size[0])) as f32;
            let dv = (bh / scale / f64::from(image.size[1])) as f32;
            let cx = (uv[0] + uv[2]) / 2.0;
            let cy = (uv[1] + uv[3]) / 2.0;
            uv = [cx - du / 2.0, cy - dv / 2.0, cx + du / 2.0, cy + dv / 2.0];
        }
    }
    let mut instance = SpriteInstance::colored(
        [bounds.center_x(), bounds.center_y()],
        [bounds.width, bounds.height],
        tint,
    );
    instance.uv_rect = uv;
    Some(UiQuad {
        texture: image.texture,
        instance,
    })
}

/// Read an exported project image while refusing observed symlinks/escapes.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_project_file(root: &std::path::Path, relative: &str) -> Result<Vec<u8>, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let mut path = root.clone();
    for component in std::path::Path::new(relative).components() {
        let std::path::Component::Normal(component) = component else {
            return Err("UI image path escapes the project".into());
        };
        path.push(component);
        if std::fs::symlink_metadata(&path)
            .map_err(|e| e.to_string())?
            .file_type()
            .is_symlink()
        {
            return Err("UI image path contains a symbolic link".into());
        }
    }
    if !path
        .canonicalize()
        .map_err(|e| e.to_string())?
        .starts_with(root)
    {
        return Err("UI image path escapes the project".into());
    }
    read_file(&path)
}
