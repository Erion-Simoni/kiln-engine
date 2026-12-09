use super::*;
use std::fs;
use tempfile::TempDir;

#[test]
fn a_packed_project_keeps_its_folders() {
    // A project holds `kiln.toml`, `scripts/main.ks` and `art/hero.png`,
    // and the manifest finds the other two by their path, so the archive
    // has to keep the folders.
    let temp_dir = TempDir::new().unwrap();
    let root = temp_dir.path().join("project");
    fs::create_dir_all(root.join("scripts")).unwrap();
    fs::create_dir_all(root.join("art")).unwrap();
    fs::write(root.join("kiln.toml"), b"id = \"x\"").unwrap();
    fs::write(root.join("scripts/main.ks"), b"move_player(1.0, 0.0);").unwrap();
    fs::write(root.join("art/hero.png"), b"png").unwrap();

    let archive_path = temp_dir.path().join("project.kar");
    let mut archive = Archive::new(archive_path.clone());
    let files = vec![
        root.join("kiln.toml"),
        root.join("scripts/main.ks"),
        root.join("art/hero.png"),
    ];
    archive.pack(&files).unwrap();

    let loaded = Archive::load(&archive_path).unwrap();
    let names = loaded.list();
    assert!(
        names.contains(&"scripts/main.ks"),
        "the script keeps its folder: {names:?}"
    );
    assert!(
        names.contains(&"art/hero.png"),
        "the art keeps its folder: {names:?}"
    );
    assert!(
        loaded.extract("scripts/main.ks").is_ok(),
        "the script is found by its path"
    );
}

#[test]
fn pack_and_extract() {
    let temp_dir = TempDir::new().unwrap();
    let archive_path = temp_dir.path().join("archive.kar");

    let file1 = temp_dir.path().join("file1.txt");
    let file2 = temp_dir.path().join("file2.txt");
    fs::write(&file1, b"content1").unwrap();
    fs::write(&file2, b"content2").unwrap();

    let mut archive = Archive::new(archive_path.clone());
    archive.pack(&[file1, file2]).unwrap();

    let loaded = Archive::load(&archive_path).unwrap();
    let data1 = loaded.extract("file1.txt").unwrap();
    let data2 = loaded.extract("file2.txt").unwrap();

    assert_eq!(data1, b"content1");
    assert_eq!(data2, b"content2");
}

#[test]
fn list_files() {
    let temp_dir = TempDir::new().unwrap();
    let archive_path = temp_dir.path().join("archive.kar");

    let file1 = temp_dir.path().join("file1.txt");
    let file2 = temp_dir.path().join("file2.txt");
    fs::write(&file1, b"content1").unwrap();
    fs::write(&file2, b"content2").unwrap();

    let mut archive = Archive::new(archive_path.clone());
    archive.pack(&[file1, file2]).unwrap();

    let loaded = Archive::load(&archive_path).unwrap();
    let files = loaded.list();

    assert_eq!(files.len(), 2);
    assert!(files.contains(&"file1.txt"));
    assert!(files.contains(&"file2.txt"));
}

#[test]
fn extract_nonexistent() {
    let temp_dir = TempDir::new().unwrap();
    let archive_path = temp_dir.path().join("archive.kar");

    let file = temp_dir.path().join("file.txt");
    fs::write(&file, b"content").unwrap();

    let mut archive = Archive::new(archive_path.clone());
    archive.pack(&[file]).unwrap();

    let loaded = Archive::load(&archive_path).unwrap();
    let result = loaded.extract("nonexistent.txt");

    assert!(matches!(result, Err(ArchiveError::NotFound(_))));
}

#[test]
fn pack_with_version_v2() {
    let temp_dir = TempDir::new().unwrap();
    let archive_path = temp_dir.path().join("archive_v2.kar");

    let file = temp_dir.path().join("file.txt");
    fs::write(&file, b"content").unwrap();

    let mut archive = Archive::new(archive_path.clone());
    archive.pack_with_version(&[file], Some("1.0.0")).unwrap();

    let loaded = Archive::load(&archive_path).unwrap();
    let data = loaded.extract("file.txt").unwrap();

    assert_eq!(data, b"content");

    let metadata = Archive::get_metadata(&archive_path).unwrap();
    assert!(metadata.is_some());
    assert_eq!(metadata.unwrap().version, "1.0.0");
}

#[test]
fn v1_backward_compatibility() {
    let temp_dir = TempDir::new().unwrap();
    let archive_path = temp_dir.path().join("archive_v1.kar");

    let file = temp_dir.path().join("file.txt");
    fs::write(&file, b"content").unwrap();

    let mut archive = Archive::new(archive_path.clone());
    archive.pack(&[file]).unwrap(); // V1 format

    let loaded = Archive::load(&archive_path).unwrap();
    let data = loaded.extract("file.txt").unwrap();

    assert_eq!(data, b"content");

    let metadata = Archive::get_metadata(&archive_path).unwrap();
    assert!(metadata.is_none()); // V1 has no metadata
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn extract_with_mmap() {
    let temp_dir = TempDir::new().unwrap();
    let archive_path = temp_dir.path().join("archive.kar");

    let file1 = temp_dir.path().join("file1.txt");
    let file2 = temp_dir.path().join("file2.txt");
    fs::write(&file1, b"content1").unwrap();
    fs::write(&file2, b"content2").unwrap();

    let mut archive = Archive::new(archive_path.clone());
    archive.pack(&[file1, file2]).unwrap();

    let loaded = Archive::load(&archive_path).unwrap();
    let mmap = loaded.extract_mmap("file1.txt").unwrap();
    let data = loaded.extract_mmap_slice("file1.txt", &mmap).unwrap();

    assert_eq!(data, b"content1");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn extract_mmap_bounds_check() {
    let temp_dir = TempDir::new().unwrap();
    let archive_path = temp_dir.path().join("archive.kar");

    let file = temp_dir.path().join("file.txt");
    fs::write(&file, b"content").unwrap();

    let mut archive = Archive::new(archive_path.clone());
    archive.pack(&[file]).unwrap();

    let loaded = Archive::load(&archive_path).unwrap();
    let mmap = loaded.extract_mmap("file.txt").unwrap();

    // Try to extract a file that doesn't exist
    let result = loaded.extract_mmap_slice("nonexistent.txt", &mmap);
    assert!(matches!(result, Err(ArchiveError::NotFound(_))));

    // The mmap is valid for the existing file
    let data = loaded.extract_mmap_slice("file.txt", &mmap).unwrap();
    assert_eq!(data, b"content");
}
