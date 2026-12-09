//! Validated legacy archives with bounded reads and atomic publication.
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use thiserror::Error;

mod index;
mod pack;
#[cfg(test)]
mod tests;

/// Maximum number of entries in a validated archive index.
pub const MAX_ARCHIVE_ENTRIES: usize = 65_536;
/// Maximum V2 JSON metadata bytes, before allocating or parsing.
pub const MAX_ARCHIVE_METADATA_BYTES: u64 = 1024 * 1024;
/// Maximum entry-table bytes; payloads have no archive-wide size ceiling.
pub const MAX_ARCHIVE_INDEX_BYTES: u64 = 16 * 1024 * 1024;
/// Maximum normalized UTF-8 resource key length.
pub const MAX_ARCHIVE_PATH_BYTES: usize = 4096;
/// Default in-memory extraction bound. Use copy_entry_to for larger entries.
pub const MAX_EXTRACT_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Error, Debug)]
pub enum ArchiveError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    #[error("Invalid archive format")]
    InvalidFormat,
    #[error("File not found in archive: {0}")]
    NotFound(String),
    /// Input exceeds an explicit parser or buffered-reader resource contract.
    #[error("Archive limit exceeded: {0}")]
    LimitExceeded(&'static str),
    /// The opened source changed after validation.
    #[error("Archive or packing source changed after validation")]
    Changed,
}

/// Archive file entry metadata.
#[derive(Debug, Clone)]
pub struct ArchiveEntry {
    pub path: String,
    pub offset: u64,
    pub size: u64,
}
/// Archive metadata (V2).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ArchiveMetadata {
    pub version: String,
    pub created: u64,
}

#[derive(PartialEq, Eq)]
struct Stamp {
    length: u64,
    modified: Option<std::time::SystemTime>,
}
impl Stamp {
    fn read(metadata: &std::fs::Metadata) -> Result<Self, ArchiveError> {
        if !metadata.is_file() {
            return Err(ArchiveError::InvalidFormat);
        }
        Ok(Self {
            length: metadata.len(),
            modified: metadata.modified().ok(),
        })
    }
    fn check(&self, file: &File) -> Result<(), ArchiveError> {
        if *self != Self::read(&file.metadata()?)? {
            return Err(ArchiveError::Changed);
        }
        Ok(())
    }
}
struct Source {
    file: Mutex<File>,
    stamp: Stamp,
    index: index::Index,
}

/// Packed archive. Loaded objects retain the validated opened file, so atomic
/// pathname replacement cannot redirect their index to a different payload.
pub struct Archive {
    base_path: PathBuf,
    source: Option<Source>,
}
const ARCHIVE_MAGIC_V1: &[u8; 8] = b"KILNARV1";
const ARCHIVE_MAGIC_V2: &[u8; 8] = b"KILNARV2";

impl Archive {
    /// Create an archive writer; publish with pack or pack_with_version.
    pub fn new(base_path: PathBuf) -> Self {
        Self {
            base_path,
            source: None,
        }
    }
    /// The directory the files share, if they share one.
    ///
    /// The paths in the archive are relative to it, so the folders of a
    /// project survive the round trip.
    fn common_root(files: &[PathBuf]) -> Option<PathBuf> {
        let mut root: Option<PathBuf> = None;
        for path in files {
            let parent = match path.parent() {
                Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
                _ => continue,
            };
            root = Some(match root {
                None => parent,
                Some(current) => {
                    let shared: Vec<_> = current
                        .components()
                        .zip(parent.components())
                        .take_while(|(a, b)| a == b)
                        .map(|(a, _)| a)
                        .collect();
                    if shared.is_empty() {
                        return None;
                    }
                    shared.iter().collect()
                }
            });
        }
        root
    }

    /// The path a file gets inside the archive.
    ///
    /// The path relative to the common root of the files is kept, so a
    /// project that holds `scripts/main.ks` and `art/hero.png` keeps both
    /// folders in the archive and the manifest can still find them. A file
    /// outside the common root keeps only its file name.
    fn archive_entry_path(path: &Path, root: Option<&Path>) -> Option<String> {
        let relative = root.and_then(|root| path.strip_prefix(root).ok());
        let chosen = relative.unwrap_or_else(|| path.file_name().map(Path::new).unwrap_or(path));

        Some(chosen.to_str()?.replace('\\', "/"))
    }

    /// Atomically pack files using legacy V1 framing.
    pub fn pack(&mut self, files: &[PathBuf]) -> Result<(), ArchiveError> {
        self.pack_with_version(files, None)
    }
    /// Preflight and stream V1/V2 data through a sibling temporary file; errors
    /// preserve the destination and this object's previously validated source.
    pub fn pack_with_version(
        &mut self,
        files: &[PathBuf],
        version: Option<&str>,
    ) -> Result<(), ArchiveError> {
        let archive = pack::pack(&self.base_path, files, version)?;
        *self = archive;
        Ok(())
    }
    /// Validate all framing/entries before returning an opened source.
    pub fn load(path: &Path) -> Result<Self, ArchiveError> {
        Stamp::read(&std::fs::metadata(path)?)?;
        let mut file = File::open(path)?;
        let stamp = Stamp::read(&file.metadata()?)?;
        let index = index::Index::parse(&mut BufReader::new(&mut file))?;
        stamp.check(&file)?;
        if stamp.length != index.length {
            return Err(ArchiveError::Changed);
        }
        Ok(Self {
            base_path: path.into(),
            source: Some(Source {
                file: Mutex::new(file),
                stamp,
                index,
            }),
        })
    }
    /// Metadata is returned only after validating the entire archive. Valid V1
    /// returns None; invalid magic, framing or entries return an error.
    pub fn get_metadata(path: &Path) -> Result<Option<ArchiveMetadata>, ArchiveError> {
        Ok(Self::load(path)?.source.unwrap().index.metadata)
    }
    /// Get a validated file entry.
    pub fn get_entry(&self, path: &str) -> Option<&ArchiveEntry> {
        self.source.as_ref()?.index.entries.get(path)
    }
    /// Return sorted validated resource keys.
    pub fn list(&self) -> Vec<&str> {
        let mut paths: Vec<_> = self
            .source
            .as_ref()
            .map(|s| s.index.entries.keys().map(String::as_str).collect())
            .unwrap_or_default();
        paths.sort_unstable();
        paths
    }
    fn opened(&self, path: &str) -> Result<(&Source, &ArchiveEntry), ArchiveError> {
        let entry = self
            .get_entry(path)
            .ok_or_else(|| ArchiveError::NotFound(path.into()))?;
        let source = self.source.as_ref().ok_or(ArchiveError::InvalidFormat)?;
        if entry.offset < source.index.data_start
            || entry
                .offset
                .checked_add(entry.size)
                .is_none_or(|end| end > source.index.table_start)
        {
            return Err(ArchiveError::InvalidFormat);
        }
        Ok((source, entry))
    }
    /// Check buffered-entry and aggregate payload budgets without allocating
    /// payloads. Streaming consumers need not use this eager-reader contract.
    pub fn validate_buffered_budget(&self, total_limit: u64) -> Result<(), ArchiveError> {
        let Some(source) = &self.source else {
            return Err(ArchiveError::InvalidFormat);
        };
        let mut total = 0u64;
        for entry in source.index.entries.values() {
            if entry.size > MAX_EXTRACT_BYTES {
                return Err(ArchiveError::LimitExceeded(
                    "buffered entry; streaming is required",
                ));
            }
            total = total
                .checked_add(entry.size)
                .ok_or(ArchiveError::LimitExceeded("resident payload budget"))?;
            if total > total_limit {
                return Err(ArchiveError::LimitExceeded(
                    "resident payload budget; streaming is required",
                ));
            }
        }
        Ok(())
    }
    /// Extract at most MAX_EXTRACT_BYTES with a fallible allocation. Larger
    /// valid entries can be streamed or mapped instead of allocating a Vec.
    pub fn extract(&self, path: &str) -> Result<Vec<u8>, ArchiveError> {
        let (source, entry) = self.opened(path)?;
        let mut file = source.file.lock().unwrap_or_else(|e| e.into_inner());
        source.stamp.check(&file)?;
        if entry.size > MAX_EXTRACT_BYTES {
            return Err(ArchiveError::LimitExceeded(
                "buffered entry; use streaming extraction",
            ));
        }
        let size = usize::try_from(entry.size)
            .map_err(|_| ArchiveError::LimitExceeded("entry address space"))?;
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(size)
            .map_err(|_| ArchiveError::LimitExceeded("entry allocation"))?;
        bytes.resize(size, 0);
        file.seek(io::SeekFrom::Start(entry.offset))?;
        file.read_exact(&mut bytes)?;
        source.stamp.check(&file)?;
        Ok(bytes)
    }
    /// Stream a validated entry using bounded I/O buffers with no payload-size
    /// ceiling. A caller must discard partial output if an I/O/change error occurs.
    pub fn copy_entry_to(&self, path: &str, writer: &mut impl Write) -> Result<u64, ArchiveError> {
        let (source, entry) = self.opened(path)?;
        let mut file = source.file.lock().unwrap_or_else(|e| e.into_inner());
        source.stamp.check(&file)?;
        file.seek(io::SeekFrom::Start(entry.offset))?;
        let copied = io::copy(&mut Read::by_ref(&mut *file).take(entry.size), writer)?;
        if copied != entry.size {
            return Err(ArchiveError::Changed);
        }
        source.stamp.check(&file)?;
        Ok(copied)
    }
    /// Map the pinned validated source. Callers must keep the underlying file
    /// immutable while mappings live (memmap2's external-mutation contract).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn extract_mmap(&self, path: &str) -> Result<memmap2::Mmap, ArchiveError> {
        let (source, _) = self.opened(path)?;
        let file = source.file.lock().unwrap_or_else(|e| e.into_inner());
        source.stamp.check(&file)?;
        usize::try_from(source.index.length)
            .map_err(|_| ArchiveError::LimitExceeded("mapping address space"))?;
        let map = unsafe { memmap2::Mmap::map(&*file)? };
        source.stamp.check(&file)?;
        if !source.index.matches_map(&map) {
            return Err(ArchiveError::Changed);
        }
        Ok(map)
    }
    /// Slice a structurally matching mapping using checked target-width ranges.
    /// This framing check is not authentication of payload bytes.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn extract_mmap_slice<'a>(
        &self,
        path: &str,
        mmap: &'a memmap2::Mmap,
    ) -> Result<&'a [u8], ArchiveError> {
        let (source, entry) = self.opened(path)?;
        let file = source.file.lock().unwrap_or_else(|e| e.into_inner());
        source.stamp.check(&file)?;
        if !source.index.matches_map(mmap) {
            return Err(ArchiveError::Changed);
        }
        source.stamp.check(&file)?;
        let start = usize::try_from(entry.offset).map_err(|_| ArchiveError::InvalidFormat)?;
        let size = usize::try_from(entry.size).map_err(|_| ArchiveError::InvalidFormat)?;
        let end = start.checked_add(size).ok_or(ArchiveError::InvalidFormat)?;
        mmap.get(start..end).ok_or(ArchiveError::InvalidFormat)
    }
}
/// Web-specific archive loader using HTTP range requests (WASM only).
///
/// This provides streaming access to archive files without loading the entire archive.
#[cfg(target_arch = "wasm32")]
pub struct WebArchiveLoader {
    entries: HashMap<String, ArchiveEntry>,
}

#[cfg(target_arch = "wasm32")]
impl WebArchiveLoader {
    /// Load archive metadata from a URL via HTTP.
    /// Not supported on wasm32 - use kiln-web to fetch and pass bytes directly.
    pub async fn load_from_url(_url: String) -> Result<Self, ArchiveError> {
        Err(ArchiveError::Io(io::Error::other(
            "HTTP loading not supported on wasm32",
        )))
    }

    /// Extract a file's bytes via HTTP range request.
    /// Not supported on wasm32 - use kiln-web to fetch and pass bytes directly.
    pub async fn extract(&self, _path: &str) -> Result<Vec<u8>, ArchiveError> {
        Err(ArchiveError::Io(io::Error::other(
            "HTTP extraction not supported on wasm32",
        )))
    }

    /// Get metadata for a file in the archive.
    pub fn get_entry(&self, path: &str) -> Option<&ArchiveEntry> {
        self.entries.get(path)
    }

    /// List all files in the archive.
    pub fn list(&self) -> Vec<&str> {
        self.entries.keys().map(|k| k.as_str()).collect()
    }
}
