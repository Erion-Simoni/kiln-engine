//! Preflight, bounded streaming, and atomic publication of legacy archives.
use super::*;
use std::fs::{self, OpenOptions};

struct Input {
    path: PathBuf,
    key: String,
    stamp: Stamp,
}
struct Temporary {
    path: PathBuf,
    published: bool,
}
impl Drop for Temporary {
    fn drop(&mut self) {
        if !self.published {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn metadata(version: Option<&str>) -> Result<Option<Vec<u8>>, ArchiveError> {
    version
        .map(|version| {
            if version.len() as u64 > MAX_ARCHIVE_METADATA_BYTES {
                return Err(ArchiveError::LimitExceeded("archive metadata"));
            }
            let value = ArchiveMetadata {
                version: version.into(),
                created: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
            };
            let bytes = serde_json::to_vec(&value).map_err(|_| ArchiveError::InvalidFormat)?;
            if bytes.len() as u64 > MAX_ARCHIVE_METADATA_BYTES {
                return Err(ArchiveError::LimitExceeded("archive metadata"));
            }
            Ok(bytes)
        })
        .transpose()
}

fn preflight(destination: &Path, files: &[PathBuf]) -> Result<Vec<Input>, ArchiveError> {
    if files.len() > MAX_ARCHIVE_ENTRIES {
        return Err(ArchiveError::LimitExceeded("archive entries"));
    }
    let output = match fs::canonicalize(destination) {
        Ok(path) => Some(path),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.into()),
    };
    let root = Archive::common_root(files);
    let mut keys = std::collections::HashSet::new();
    let mut table_size = 4u64;
    let mut inputs = Vec::new();
    for authored in files {
        let path = fs::canonicalize(authored)?;
        if output.as_ref() == Some(&path) {
            return Err(ArchiveError::InvalidFormat);
        }
        let stamp = Stamp::read(&fs::metadata(&path)?)?;
        // Use the authored lexical path for keys; the canonical path pins copy input.
        let key = Archive::archive_entry_path(authored, root.as_deref())
            .ok_or(ArchiveError::InvalidFormat)?;
        if !index::valid_key(&key) || !keys.insert(key.clone()) {
            return Err(ArchiveError::InvalidFormat);
        }
        table_size = table_size
            .checked_add(18 + key.len() as u64)
            .ok_or(ArchiveError::InvalidFormat)?;
        if table_size > MAX_ARCHIVE_INDEX_BYTES {
            return Err(ArchiveError::LimitExceeded("archive index"));
        }
        inputs.push(Input { path, key, stamp });
    }
    Ok(inputs)
}

fn temporary(destination: &Path) -> Result<(Temporary, File), ArchiveError> {
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    for _ in 0..64 {
        let path = parent.join(format!(
            ".kiln-pack-{}-{}.tmp",
            std::process::id(),
            kiln_core::next_id()
        ));
        match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => {
                return Ok((
                    Temporary {
                        path,
                        published: false,
                    },
                    file,
                ))
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "Archive staging names exhausted",
    )
    .into())
}

fn copy_input(input: &Input, writer: &mut impl Write) -> Result<(), ArchiveError> {
    let mut file = File::open(&input.path)?;
    input.stamp.check(&file)?;
    let copied = io::copy(
        &mut Read::by_ref(&mut file).take(input.stamp.length),
        writer,
    )?;
    let mut extra = [0];
    if copied != input.stamp.length || file.read(&mut extra)? != 0 {
        return Err(ArchiveError::Changed);
    }
    input.stamp.check(&file)
}

fn write_archive(
    file: File,
    inputs: &[Input],
    metadata: Option<&[u8]>,
) -> Result<(), ArchiveError> {
    let mut writer = BufWriter::new(file);
    writer.write_all(if metadata.is_some() {
        ARCHIVE_MAGIC_V2
    } else {
        ARCHIVE_MAGIC_V1
    })?;
    writer.write_all(&0u32.to_le_bytes())?;
    if let Some(bytes) = metadata {
        writer.write_all(
            &u32::try_from(bytes.len())
                .map_err(|_| ArchiveError::InvalidFormat)?
                .to_le_bytes(),
        )?;
        writer.write_all(bytes)?;
    }
    let mut entries = Vec::new();
    for input in inputs {
        let offset = writer.stream_position()?;
        offset
            .checked_add(input.stamp.length)
            .ok_or(ArchiveError::InvalidFormat)?;
        copy_input(input, &mut writer)?;
        entries.push(ArchiveEntry {
            path: input.key.clone(),
            offset,
            size: input.stamp.length,
        });
    }
    let table = writer.stream_position()?;
    writer.write_all(
        &u32::try_from(entries.len())
            .map_err(|_| ArchiveError::InvalidFormat)?
            .to_le_bytes(),
    )?;
    for entry in entries {
        writer.write_all(
            &u16::try_from(entry.path.len())
                .map_err(|_| ArchiveError::InvalidFormat)?
                .to_le_bytes(),
        )?;
        writer.write_all(entry.path.as_bytes())?;
        writer.write_all(&entry.offset.to_le_bytes())?;
        writer.write_all(&entry.size.to_le_bytes())?;
    }
    writer.write_all(&table.to_le_bytes())?;
    writer.flush()?;
    writer.get_ref().sync_all()?;
    Ok(())
}

pub(super) fn pack(
    destination: &Path,
    files: &[PathBuf],
    version: Option<&str>,
) -> Result<Archive, ArchiveError> {
    let inputs = preflight(destination, files)?;
    let metadata = metadata(version)?;
    let (mut temp, file) = temporary(destination)?;
    // In-place packing previously retained Unix mode bits. Atomic replacement
    // must not widen permissions on an existing private archive.
    #[cfg(unix)]
    if let Ok(existing) = fs::metadata(destination) {
        file.set_permissions(existing.permissions())?;
    }
    write_archive(file, &inputs, metadata.as_deref())?;
    let mut archive = Archive::load(&temp.path)?;
    fs::rename(&temp.path, destination)?;
    temp.published = true;
    archive.base_path = destination.into();
    Ok(archive)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    #[test]
    fn atomic_repacking_preserves_private_unix_mode_bits() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let input = root.path().join("input");
        let output = root.path().join("game.kar");
        fs::write(&input, b"data").unwrap();
        let mut archive = Archive::new(output.clone());
        archive.pack(std::slice::from_ref(&input)).unwrap();
        fs::set_permissions(&output, fs::Permissions::from_mode(0o600)).unwrap();
        archive.pack(std::slice::from_ref(&input)).unwrap();
        assert_eq!(
            fs::metadata(output).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(archive.extract("input").unwrap(), b"data");
    }
    #[test]
    fn copy_refuses_sources_changed_after_preflight() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("input");
        for replacement in [b"x".as_slice(), b"longer".as_slice()] {
            fs::write(&source, b"abc").unwrap();
            let inputs = preflight(
                &root.path().join("output.kar"),
                std::slice::from_ref(&source),
            )
            .unwrap();
            fs::write(&source, replacement).unwrap();
            assert!(matches!(
                copy_input(&inputs[0], &mut Vec::new()),
                Err(ArchiveError::Changed)
            ));
        }
    }
}
