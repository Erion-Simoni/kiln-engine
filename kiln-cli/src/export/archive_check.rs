//! Verify packed resources byte-for-byte without allocating whole entries.
use anyhow::{bail, Result};
use kiln_assets::Archive;
use std::{
    fs::File,
    io::{self, BufReader, Read, Write},
    path::Path,
};

struct Compare(BufReader<File>);
impl Write for Compare {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut buffer = [0; 8192];
        for chunk in bytes.chunks(buffer.len()) {
            self.0.read_exact(&mut buffer[..chunk.len()])?;
            if &buffer[..chunk.len()] != chunk {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Packed resource bytes differ",
                ));
            }
        }
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
pub(super) fn verify(archive: &Archive, key: &str, path: &Path) -> Result<()> {
    let mut compare = Compare(BufReader::new(File::open(path)?));
    archive.copy_entry_to(key, &mut compare)?;
    if compare.0.read(&mut [0])? != 0 {
        bail!("Source resource has trailing bytes: {key}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn streaming_comparison_checks_bytes_length_and_chunk_boundaries() {
        let root = Scratch(std::env::temp_dir().join(format!(
            "kiln-archive-check-{}-{}",
            std::process::id(),
            kiln_core::next_id()
        )));
        std::fs::create_dir(&root.0).unwrap();
        let path = root.0.join("data");
        let bytes = vec![7; 20_000];
        std::fs::write(&path, &bytes).unwrap();
        let mut archive = Archive::new(root.0.join("game.kar"));
        archive.pack(std::slice::from_ref(&path)).unwrap();
        verify(&archive, "data", &path).unwrap();
        for changed in [vec![8; 20_000], vec![7; 20_001], vec![7; 19_999]] {
            std::fs::write(&path, changed).unwrap();
            assert!(verify(&archive, "data", &path).is_err());
        }
    }
}
