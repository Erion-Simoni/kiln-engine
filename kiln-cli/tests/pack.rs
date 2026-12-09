//! Actual repeated CLI packing, including an output inside the input directory.
use std::{fs, path::PathBuf, process::Command};
struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn repeated_pack_excludes_its_previous_output_and_verify_reads_both_formats() {
    let root = Scratch(std::env::temp_dir().join(format!(
        "kiln-cli-pack-{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4()
    )));
    fs::create_dir_all(root.0.join("art")).unwrap();
    fs::write(root.0.join("art/file"), b"first").unwrap();
    let output = root.0.join("game.kar");
    for version in [None, Some("0.1.0")] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kiln-cli"));
        command
            .args(["pack", "--source"])
            .arg(&root.0)
            .arg("--output")
            .arg(&output);
        if let Some(version) = version {
            command.arg("--version").arg(version);
        }
        let run = command.output().unwrap();
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        let archive = kiln_assets::Archive::load(&output).unwrap();
        assert_eq!(archive.list(), vec!["file"]); // Single file's common root is art/.
        assert_eq!(
            archive.extract("file").unwrap(),
            if version.is_none() {
                b"first".as_slice()
            } else {
                b"second".as_slice()
            }
        );
        assert_eq!(
            kiln_assets::Archive::get_metadata(&output)
                .unwrap()
                .is_some(),
            version.is_some()
        );
        let verify = Command::new(env!("CARGO_BIN_EXE_kiln-cli"))
            .arg("verify")
            .arg("--archive")
            .arg(&output)
            .output()
            .unwrap();
        assert!(
            verify.status.success(),
            "{}",
            String::from_utf8_lossy(&verify.stderr)
        );
        fs::write(root.0.join("art/file"), b"second").unwrap();
    }
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 2);
}
