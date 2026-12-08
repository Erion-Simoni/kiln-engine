//! Adversarial framing tests use tiny metadata or sparse files, never huge allocations.
use kiln_assets::archive::*;
use std::{
    fs,
    io::{Seek, SeekFrom, Write},
    path::Path,
};

fn raw(data: &[u8], entries: &[(&[u8], u64, u64)], v2: bool) -> Vec<u8> {
    let mut bytes = if v2 {
        b"KILNARV2".to_vec()
    } else {
        b"KILNARV1".to_vec()
    };
    bytes.extend(0u32.to_le_bytes());
    if v2 {
        let meta = br#"{"version":"test","created":0}"#;
        bytes.extend((meta.len() as u32).to_le_bytes());
        bytes.extend(meta);
    }
    let start = bytes.len() as u64;
    bytes.extend(data);
    let table = bytes.len() as u64;
    bytes.extend((entries.len() as u32).to_le_bytes());
    for (key, offset, size) in entries {
        bytes.extend((key.len() as u16).to_le_bytes());
        bytes.extend(*key);
        bytes.extend(start.checked_add(*offset).unwrap_or(*offset).to_le_bytes());
        bytes.extend(size.to_le_bytes());
    }
    bytes.extend(table.to_le_bytes());
    bytes
}
fn refuses(path: &Path, bytes: &[u8]) {
    fs::write(path, bytes).unwrap();
    assert!(Archive::load(path).is_err());
    assert!(Archive::get_metadata(path).is_err());
}

#[test]
fn rejects_every_truncated_prefix_and_bad_header_footer_count() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x.kar");
    for v2 in [false, true] {
        let good = raw(b"data", &[(b"file", 0, 4)], v2);
        for length in 0..good.len() {
            refuses(&path, &good[..length]);
        }
        for (at, value) in [(0, 0), (8, 1)] {
            let mut bad = good.clone();
            bad[at] = value;
            refuses(&path, &bad);
        }
        for offset in [0, 11, good.len() as u64, u64::MAX] {
            let mut bad = good.clone();
            let end = bad.len();
            bad[end - 8..].copy_from_slice(&offset.to_le_bytes());
            refuses(&path, &bad);
        }
        let mut bad = good.clone();
        let end = bad.len();
        let table = u64::from_le_bytes(bad[end - 8..].try_into().unwrap()) as usize;
        bad[table..table + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        refuses(&path, &bad);
    }
}

#[test]
fn rejects_traversal_noncanonical_keys_utf8_duplicates_and_overlapping_ranges() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x.kar");
    for key in [
        b"".as_slice(),
        b"/root",
        b"../x",
        b"x/../y",
        b"./x",
        b"a//b",
        b"a\\b",
        b"C:x",
        b"nul\0key",
        b"line\nkey",
        b"bad\xff",
    ] {
        refuses(&path, &raw(b"abcd", &[(key, 0, 4)], false));
    }
    refuses(
        &path,
        &raw(b"abcd", &[(b"same", 0, 2), (b"same", 2, 2)], false),
    );
    refuses(
        &path,
        &raw(b"abcd", &[(b"one", 0, 3), (b"two", 2, 2)], false),
    );
    refuses(&path, &raw(b"abcd", &[(b"x", 0, u64::MAX)], false));
    refuses(&path, &raw(b"abcd", &[(b"x", u64::MAX - 12, 2)], false));
    refuses(&path, &raw(b"abcd", &[(b"x", 3, 2)], false));
    let mut header = raw(b"abcd", &[(b"x", 0, 1)], false);
    let offset = header.len() - 24;
    header[offset..offset + 8].copy_from_slice(&0u64.to_le_bytes());
    refuses(&path, &header);
}

#[test]
fn validates_v2_metadata_and_exact_table_extent_before_allocating() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x.kar");
    let good = raw(b"data", &[(b"x", 0, 4)], true);
    for size in [u32::MAX, 0, 1, 1024] {
        let mut bad = good.clone();
        bad[12..16].copy_from_slice(&size.to_le_bytes());
        refuses(&path, &bad);
    }
    let mut invalid = good.clone();
    invalid[16] = b'!';
    refuses(&path, &invalid);
    let mut trailing = good.clone();
    trailing.insert(trailing.len() - 8, 0);
    refuses(&path, &trailing);
    let mut path_limit = raw(&[], &[], false);
    path_limit.truncate(12);
    let table = 12u64;
    path_limit.extend(1u32.to_le_bytes());
    path_limit.extend(((MAX_ARCHIVE_PATH_BYTES + 1) as u16).to_le_bytes());
    path_limit.extend(vec![b'x'; MAX_ARCHIVE_PATH_BYTES + 1]);
    path_limit.extend(12u64.to_le_bytes());
    path_limit.extend(0u64.to_le_bytes());
    path_limit.extend(table.to_le_bytes());
    refuses(&path, &path_limit);
}

#[test]
fn bounded_mutation_corpus_never_panics_or_extracts_outside_valid_payload() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x.kar");
    let good = raw(b"data", &[(b"file", 0, 4)], true);
    for at in 0..good.len() {
        for mask in [1, 255] {
            let mut changed = good.clone();
            changed[at] ^= mask;
            fs::write(&path, changed).unwrap();
            let result = std::panic::catch_unwind(|| Archive::load(&path));
            assert!(result.is_ok());
            if let Ok(archive) = result.unwrap() {
                for key in archive.list() {
                    assert!(archive.extract(key).unwrap().len() <= 4);
                }
            }
        }
    }
}

#[test]
fn old_and_new_roundtrips_include_empty_unicode_nested_and_sorted_entries() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    fs::create_dir_all(project.join("art")).unwrap();
    let files = [
        project.join("kiln.toml"),
        project.join("art/ë.png"),
        project.join("empty"),
    ];
    for (file, data) in files.iter().zip([b"manifest".as_slice(), b"pixels", b""]) {
        fs::write(file, data).unwrap();
    }
    for version in [None, Some("0.1.0")] {
        let mut archive = Archive::new(dir.path().join("game.kar"));
        archive.pack_with_version(&files, version).unwrap();
        let loaded = Archive::load(&dir.path().join("game.kar")).unwrap();
        assert_eq!(loaded.list(), vec!["art/ë.png", "empty", "kiln.toml"]);
        assert_eq!(loaded.extract("art/ë.png").unwrap(), b"pixels");
        assert_eq!(loaded.extract("empty").unwrap(), b"");
        assert_eq!(
            Archive::get_metadata(&dir.path().join("game.kar"))
                .unwrap()
                .is_some(),
            version.is_some()
        );
        let mut streamed = Vec::new();
        assert_eq!(loaded.copy_entry_to("kiln.toml", &mut streamed).unwrap(), 8);
        assert_eq!(streamed, b"manifest");
    }
    let empty = dir.path().join("empty.kar");
    Archive::new(empty.clone()).pack(&[]).unwrap();
    assert!(Archive::load(&empty).unwrap().list().is_empty());
}

fn sparse(path: &Path, size: u64) {
    let mut file = fs::File::create(path).unwrap();
    file.write_all(b"KILNARV1\0\0\0\0").unwrap();
    let table = 12 + size;
    file.set_len(table).unwrap();
    file.seek(SeekFrom::Start(table)).unwrap();
    file.write_all(&1u32.to_le_bytes()).unwrap();
    file.write_all(&1u16.to_le_bytes()).unwrap();
    file.write_all(b"x").unwrap();
    file.write_all(&12u64.to_le_bytes()).unwrap();
    file.write_all(&size.to_le_bytes()).unwrap();
    file.write_all(&table.to_le_bytes()).unwrap();
}

#[test]
fn large_valid_payloads_use_bounded_streaming_instead_of_buffered_allocation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("large.kar");
    let size = MAX_EXTRACT_BYTES + 1;
    sparse(&path, size);
    let archive = Archive::load(&path).unwrap();
    assert!(matches!(
        archive.extract("x"),
        Err(ArchiveError::LimitExceeded(_))
    ));
    assert_eq!(
        archive.copy_entry_to("x", &mut std::io::sink()).unwrap(),
        size
    );
    #[cfg(target_pointer_width = "64")]
    {
        sparse(&dir.path().join("huge.kar"), u32::MAX as u64 + 2);
        let large = Archive::load(&dir.path().join("huge.kar")).unwrap();
        assert_eq!(large.get_entry("x").unwrap().size, u32::MAX as u64 + 2);
        assert!(matches!(
            large.extract("x"),
            Err(ArchiveError::LimitExceeded(_))
        ));
    }
}

#[test]
fn failed_pack_preserves_destination_opened_instance_and_unrelated_files() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("file");
    let output = dir.path().join("game.kar");
    fs::write(&input, b"original").unwrap();
    let sentinel = dir.path().join(".kiln-pack-other.tmp");
    fs::write(&sentinel, b"keep").unwrap();
    let mut archive = Archive::new(output.clone());
    archive.pack(std::slice::from_ref(&input)).unwrap();
    let old = fs::read(&output).unwrap();
    for files in [
        vec![input.clone(), dir.path().join("missing")],
        vec![input.clone(), input.clone()],
        vec![output.clone()],
        vec![dir.path().into()],
    ] {
        assert!(archive.pack(&files).is_err());
        assert_eq!(fs::read(&output).unwrap(), old);
        assert_eq!(archive.extract("file").unwrap(), b"original");
    }
    assert!(archive
        .pack_with_version(
            std::slice::from_ref(&input),
            Some(&"x".repeat(MAX_ARCHIVE_METADATA_BYTES as usize + 1))
        )
        .is_err());
    assert_eq!(fs::read(&output).unwrap(), old);
    assert_eq!(fs::read(&sentinel).unwrap(), b"keep");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 3);
    let blocked = dir.path().join("directory");
    fs::create_dir(&blocked).unwrap();
    fs::write(blocked.join("keep"), b"keep").unwrap();
    assert!(Archive::new(blocked.clone())
        .pack(std::slice::from_ref(&input))
        .is_err());
    assert!(blocked.join("keep").exists());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 4);
}

#[test]
fn atomic_replacement_keeps_old_opened_snapshot_and_publishes_new_one() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("file");
    let output = dir.path().join("game.kar");
    fs::write(&input, b"old").unwrap();
    let mut writer = Archive::new(output.clone());
    writer.pack(std::slice::from_ref(&input)).unwrap();
    let old = Archive::load(&output).unwrap();
    fs::write(&input, b"new payload").unwrap();
    writer.pack(std::slice::from_ref(&input)).unwrap();
    assert_eq!(old.extract("file").unwrap(), b"old");
    assert_eq!(writer.extract("file").unwrap(), b"new payload");
    assert_eq!(
        Archive::load(&output).unwrap().extract("file").unwrap(),
        b"new payload"
    );
}

#[test]
fn observed_in_place_change_refuses_buffered_stream_and_mapping_reads() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x.kar");
    fs::write(&path, raw(b"abcd", &[(b"x", 0, 4)], false)).unwrap();
    let archive = Archive::load(&path).unwrap();
    #[cfg(unix)]
    let previous_map = archive.extract_mmap("x").unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap()
        .set_len(12)
        .unwrap();
    assert!(matches!(archive.extract("x"), Err(ArchiveError::Changed)));
    assert!(matches!(
        archive.copy_entry_to("x", &mut Vec::new()),
        Err(ArchiveError::Changed)
    ));
    #[cfg(not(target_arch = "wasm32"))]
    assert!(matches!(
        archive.extract_mmap("x"),
        Err(ArchiveError::Changed)
    ));
    #[cfg(unix)]
    assert!(matches!(
        archive.extract_mmap_slice("x", &previous_map),
        Err(ArchiveError::Changed)
    ));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn mmap_rejects_foreign_framing_and_retains_valid_empty_entry_ranges() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.kar");
    let b = dir.path().join("b.kar");
    fs::write(&a, raw(b"abcd", &[(b"x", 0, 4), (b"empty", 4, 0)], false)).unwrap();
    fs::write(&b, raw(b"abcd", &[(b"different", 0, 4)], false)).unwrap();
    let archive = Archive::load(&a).unwrap();
    let map = archive.extract_mmap("x").unwrap();
    assert_eq!(archive.extract_mmap_slice("x", &map).unwrap(), b"abcd");
    assert_eq!(archive.extract_mmap_slice("empty", &map).unwrap(), b"");
    let foreign = Archive::load(&b)
        .unwrap()
        .extract_mmap("different")
        .unwrap();
    assert!(archive.extract_mmap_slice("x", &foreign).is_err());
}
