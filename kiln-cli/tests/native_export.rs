#![cfg(unix)]
//! Real CLI transactions; a protocol fixture replaces only the GPU player handshake.
use kiln_core::{
    export::{self, ExportReceipt, RuntimeInfo},
    Project, Scene,
};
use std::os::unix::fs::PermissionsExt;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::{Duration, Instant},
};
struct Fixture {
    root: PathBuf,
    project: PathBuf,
    player: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("kiln-export-{}", uuid::Uuid::new_v4()));
        let game = root.join("project with spaces");
        fs::create_dir_all(game.join("art/nested")).unwrap();
        let mut project = Project {
            id: "export-test".into(),
            name: "A Game".into(),
            ..Default::default()
        };
        project.scenes.insert(
            "main".into(),
            Scene {
                id: "main".into(),
                name: "Main".into(),
                script: Some("main.ks".into()),
                entities: vec![],
                nested_scenes: vec![],
            },
        );
        let manifest = game.join("custom project.toml");
        fs::write(&manifest, project.to_toml().unwrap()).unwrap();
        fs::write(game.join("main.ks"), "game_set(\"ready\",true);").unwrap();
        fs::write(game.join("art/nested/data.txt"), "preserve me").unwrap();
        fs::create_dir(game.join(".kiln-save")).unwrap();
        fs::write(game.join(".kiln-save/slot_0.json"), "private").unwrap();
        let player = root.join("player with spaces");
        let info = RuntimeInfo {
            contract: kiln_core::export::RUNTIME_CONTRACT.into(),
            protocol: export::EXPORT_PROTOCOL,
            version: env!("CARGO_PKG_VERSION").into(),
            platform: std::env::consts::OS.into(),
            arch: std::env::consts::ARCH.into(),
            audio: true,
            fonts: true,
            gamepad: true,
            physics: true,
            materials: true,
        };
        fs::write(
            &player,
            format!(
                "#!/bin/sh\nprintf '%s\\n' '{}'\n",
                serde_json::to_string(&info).unwrap()
            ),
        )
        .unwrap();
        fs::set_permissions(&player, fs::Permissions::from_mode(0o755)).unwrap();
        Self {
            root,
            project: manifest,
            player,
        }
    }
    fn command(&self, output: &Path, job: &str) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kiln-cli"));
        cmd.args(["export", "--platform", std::env::consts::OS, "--project"])
            .arg(&self.project)
            .arg("--player")
            .arg(&self.player)
            .arg("--output")
            .arg(output)
            .arg("--job-id")
            .arg(job);
        cmd
    }
    fn run(&self, output: &Path, job: &str) -> Output {
        self.command(output, job).output().unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn export_preserves_relative_paths_excludes_private_data_and_refuses_overwrite() {
    let f = Fixture::new();
    let output = f.project.parent().unwrap().join("export/published game");
    let result = f.run(&output, "success");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let receipt: ExportReceipt =
        serde_json::from_slice(&fs::read(output.join(export::RECEIPT_FILE)).unwrap()).unwrap();
    receipt.validate(&output, "success", "export-test").unwrap();
    assert!(receipt.runtime_notice_manifest_sha256.is_none());
    assert!(String::from_utf8_lossy(&result.stdout)
        .contains("no verified installation notice inventory"));
    let archive = kiln_assets::Archive::load(&output.join("assets.kar")).unwrap();
    assert_eq!(
        archive.extract("art/nested/data.txt").unwrap(),
        b"preserve me"
    );
    assert_eq!(
        Project::from_toml(std::str::from_utf8(&archive.extract("kiln.toml").unwrap()).unwrap())
            .unwrap()
            .id,
        "export-test"
    );
    assert!(archive
        .list()
        .iter()
        .all(|p| !p.contains(".kiln-save") && !p.contains("export/")));
    assert_eq!(
        fs::read(output.join(export::game_binary())).unwrap(),
        fs::read(&f.player).unwrap()
    );
    let before = fs::read(output.join("assets.kar")).unwrap();
    assert!(!f.run(&output, "again").status.success());
    assert_eq!(fs::read(output.join("assets.kar")).unwrap(), before);
    assert!(!export::staging_path(&output, "success").exists());
}
#[test]
fn invalid_source_runtime_and_platform_never_publish_or_leave_staging() {
    let f = Fixture::new();
    let output = f.root.join("result");
    fs::write(f.project.parent().unwrap().join("main.ks"), "if {").unwrap();
    assert!(!f.run(&output, "bad-script").status.success());
    assert!(!output.exists());
    assert!(!export::staging_path(&output, "bad-script").exists());
    fs::write(&f.player, "#!/bin/sh\nprintf 'not a runtime'\n").unwrap();
    assert!(!f.run(&output, "bad-player").status.success());
    assert!(!output.exists());
    let result = Command::new(env!("CARGO_BIN_EXE_kiln-cli"))
        .args(["export", "--platform", "ios", "--project"])
        .arg(&f.project)
        .arg("--output")
        .arg(&output)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Only host-native export"));
    assert!(!output.exists());
}
#[test]
fn cancelling_an_inflight_handshake_reaps_it_and_cleans_partial_output() {
    let f = Fixture::new();
    let output = f.root.join("result");
    // No descendants: this represents an unresponsive runtime executable.
    fs::write(&f.player, "#!/bin/sh\nexec sleep 20\n").unwrap();
    let mut child = f
        .command(&output, "cancel-me")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !export::staging_path(&output, "cancel-me").exists() {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(10));
    }
    fs::write(export::cancel_path(&output, "cancel-me"), b"cancel").unwrap();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(!status.success());
            break;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            panic!("Cancelled exporter did not exit");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!output.exists());
    assert!(!export::staging_path(&output, "cancel-me").exists());
}
#[test]
fn missing_and_escaping_resources_fail_before_publishing() {
    let f = Fixture::new();
    let output = f.root.join("result");
    let mut project = Project::from_toml(&fs::read_to_string(&f.project).unwrap()).unwrap();
    project.audio_assets.push(kiln_core::project::AudioAsset {
        path: "missing.wav".into(),
        ..Default::default()
    });
    fs::write(&f.project, project.to_toml().unwrap()).unwrap();
    assert!(!f.run(&output, "missing").status.success());
    assert!(!output.exists());
    project.audio_assets[0].path = "../outside.wav".into();
    fs::write(f.root.join("outside.wav"), b"outside").unwrap();
    fs::write(&f.project, project.to_toml().unwrap()).unwrap();
    assert!(!f.run(&output, "escape").status.success());
    assert!(!output.exists());
    project.audio_assets.clear();
    fs::write(&f.project, project.to_toml().unwrap()).unwrap();
    std::os::unix::fs::symlink(
        f.root.join("outside.wav"),
        f.project.parent().unwrap().join("linked.wav"),
    )
    .unwrap();
    assert!(!f.run(&output, "symlink").status.success());
    assert!(!output.exists());
}

#[test]
fn malformed_audio_fonts_and_images_are_rejected_without_a_device() {
    let f = Fixture::new();
    let output = f.root.join("result");
    let mut project = Project::from_toml(&fs::read_to_string(&f.project).unwrap()).unwrap();
    let media = f.project.parent().unwrap().join("bad.png");
    fs::write(media, b"invalid media").unwrap();
    project.audio_assets.push(kiln_core::project::AudioAsset {
        name: "hit".into(),
        path: "bad.png".into(),
        ..Default::default()
    });
    fs::write(&f.project, project.to_toml().unwrap()).unwrap();
    assert!(!f.run(&output, "audio").status.success());
    project.audio_assets.clear();
    project.ui.fonts.insert(
        "font".into(),
        kiln_core::ui::UiFont {
            path: "bad.png".into(),
            ..Default::default()
        },
    );
    fs::write(&f.project, project.to_toml().unwrap()).unwrap();
    assert!(!f.run(&output, "font").status.success());
    project.ui.fonts.clear();
    project.tilesets.insert(
        "tiles".into(),
        kiln_core::TileSet {
            texture: "bad.png".into(),
            ..Default::default()
        },
    );
    fs::write(&f.project, project.to_toml().unwrap()).unwrap();
    assert!(!f.run(&output, "image").status.success());
    assert!(!output.exists());
}

#[test]
fn browser_exports_only_prepared_runtime_and_relative_project_with_validated_receipt() {
    let f = Fixture::new();
    let bundle = f.root.join("web runtime");
    fs::create_dir(&bundle).unwrap();
    let js =
        "export function run(){}\nexport function prepare_game(){}\nexport function start_game(){}";
    fs::write(bundle.join("kiln_web.js"), js).unwrap();
    let name = b"kiln.runtime.v1";
    let text = format!(
        "1\n{}\nfonts=1\nphysics=0\nmaterials=0\ncontract={}\n",
        env!("CARGO_PKG_VERSION"),
        export::RUNTIME_CONTRACT
    );
    let mut wasm = b"\0asm\x01\0\0\0".to_vec();
    wasm.extend([0, (name.len() + 1 + text.len()) as u8, name.len() as u8]);
    wasm.extend(name);
    wasm.extend(text.as_bytes());
    fs::write(bundle.join("kiln_web_bg.wasm"), wasm).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_kiln-cli"))
        .args(["web-runtime", "--input"])
        .arg(&bundle)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let mut project = Project::from_toml(&fs::read_to_string(&f.project).unwrap()).unwrap();
    project.name = "<script>alert(1)</script> & {{WIDTH}}".into();
    fs::write(&f.project, project.to_toml().unwrap()).unwrap();
    let output = f.root.join("browser output");
    let command = |job: &str| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_kiln-cli"));
        command
            .args(["export", "--platform", "web", "--project"])
            .arg(&f.project)
            .arg("--output")
            .arg(&output)
            .arg("--web-runtime")
            .arg(&bundle)
            .arg("--job-id")
            .arg(job);
        command
    };
    let result = command("browser").output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let receipt: ExportReceipt =
        serde_json::from_slice(&fs::read(output.join(export::RECEIPT_FILE)).unwrap()).unwrap();
    receipt.validate(&output, "browser", "export-test").unwrap();
    assert_eq!(receipt.runtime.platform, "web");
    assert_eq!(
        fs::read(output.join("project/art/nested/data.txt")).unwrap(),
        b"preserve me"
    );
    assert!(!output.join("project/.kiln-save").exists());
    let html = fs::read_to_string(output.join("index.html")).unwrap();
    assert!(!html.contains("<script>alert"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt; &amp; {{WIDTH}}"));
    assert!(fs::read_to_string(output.join("game.js"))
        .unwrap()
        .contains("new URL('./project/kiln.toml', import.meta.url)"));
    let before = fs::read(output.join("index.html")).unwrap();
    assert!(!command("again").output().unwrap().status.success());
    assert_eq!(fs::read(output.join("index.html")).unwrap(), before);
    fs::remove_dir_all(&output).unwrap();
    project
        .scenes
        .get_mut("main")
        .unwrap()
        .entities
        .push(kiln_core::Entity {
            id: "requires-physics".into(),
            name: "Physics".into(),
            components: vec![kiln_core::Component::Physics {
                body: Default::default(),
                collider: Default::default(),
            }],
        });
    fs::write(&f.project, project.to_toml().unwrap()).unwrap();
    let physics = command("physics").output().unwrap();
    assert!(!physics.status.success());
    assert!(String::from_utf8_lossy(&physics.stderr).contains("uses physics"));
    assert!(!output.exists());
    assert!(!export::staging_path(&output, "physics").exists());
    // The same authored body exports only with a capability-bearing prepared runtime.
    let capable_text = format!(
        "1\n{}\nfonts=1\nphysics=1\nmaterials=0\ncontract={}\n",
        env!("CARGO_PKG_VERSION"),
        export::RUNTIME_CONTRACT
    );
    let mut capable_wasm = b"\0asm\x01\0\0\0".to_vec();
    capable_wasm.extend([
        0,
        (name.len() + 1 + capable_text.len()) as u8,
        name.len() as u8,
    ]);
    capable_wasm.extend(name);
    capable_wasm.extend(capable_text.as_bytes());
    fs::write(bundle.join("kiln_web_bg.wasm"), capable_wasm).unwrap();
    assert!(Command::new(env!("CARGO_BIN_EXE_kiln-cli"))
        .args(["web-runtime", "--input"])
        .arg(&bundle)
        .output()
        .unwrap()
        .status
        .success());
    let capable = command("capable").output().unwrap();
    assert!(
        capable.status.success(),
        "{}",
        String::from_utf8_lossy(&capable.stderr)
    );
    let receipt: ExportReceipt =
        serde_json::from_slice(&fs::read(output.join(export::RECEIPT_FILE)).unwrap()).unwrap();
    assert!(receipt.runtime.physics);
    fs::remove_dir_all(&output).unwrap();
    project
        .scenes
        .get_mut("main")
        .unwrap()
        .entities
        .last_mut()
        .unwrap()
        .components = vec![kiln_core::Component::Sprite {
        color: [1.0; 4],
        width: 32.0,
        height: 32.0,
        texture: None,
        layer: 0.0,
        material: Some("custom".into()),
        animation_clip: None,
    }];
    fs::write(&f.project, project.to_toml().unwrap()).unwrap();
    let material = command("material").output().unwrap();
    assert!(!material.status.success());
    assert!(String::from_utf8_lossy(&material.stderr).contains("missing material"));
    project.scenes.get_mut("main").unwrap().entities.clear();
    fs::write(&f.project, project.to_toml().unwrap()).unwrap();
    fs::write(bundle.join("kiln_web.js"), format!("{js}\n// mixed build")).unwrap();
    assert!(!command("mixed").output().unwrap().status.success());
    assert!(!output.exists());
    assert!(!export::staging_path(&output, "mixed").exists());
}

#[test]
fn material_capabilities_and_bad_shader_diagnostics_preserve_output() {
    let fixture = Fixture::new();
    let root = fixture.project.parent().unwrap();
    let mut project = Project::from_toml(&fs::read_to_string(&fixture.project).unwrap()).unwrap();
    project.shaders.insert(
        "tint".into(),
        kiln_core::project::Shader {
            id: "tint".into(),
            name: "tint".into(),
            source: kiln_runtime::materials::DEFAULT_FRAGMENT.into(),
            entry_point: "fs_main".into(),
            parameters: Default::default(),
        },
    );
    project.materials.insert(
        "paint".into(),
        kiln_core::project::SpriteMaterial {
            id: "paint".into(),
            name: "paint".into(),
            shader: "tint".into(),
            parameters: Default::default(),
        },
    );
    fs::write(&fixture.project, project.to_toml().unwrap()).unwrap();
    let bundle = root.join("materials-runtime");
    fs::create_dir(&bundle).unwrap();
    fs::write(
        bundle.join("kiln_web.js"),
        "export function run(){}\nexport function prepare_game(){}\nexport function start_game(){}",
    )
    .unwrap();
    let prepare = |capable: bool| {
        let name = b"kiln.runtime.v1";
        let text = format!(
            "1\n{}\nfonts=1\nphysics=1\nmaterials={}\ncontract={}\n",
            env!("CARGO_PKG_VERSION"),
            u8::from(capable),
            export::RUNTIME_CONTRACT
        );
        let mut wasm = b"\0asm\x01\0\0\0".to_vec();
        wasm.extend([0, (name.len() + 1 + text.len()) as u8, name.len() as u8]);
        wasm.extend(name);
        wasm.extend(text.as_bytes());
        fs::write(bundle.join("kiln_web_bg.wasm"), wasm).unwrap();
        assert!(Command::new(env!("CARGO_BIN_EXE_kiln-cli"))
            .args(["web-runtime", "--input"])
            .arg(&bundle)
            .output()
            .unwrap()
            .status
            .success());
    };
    let output = root.join("material-game");
    let command = || {
        Command::new(env!("CARGO_BIN_EXE_kiln-cli"))
            .args(["export", "--platform", "web", "--project"])
            .arg(&fixture.project)
            .arg("--web-runtime")
            .arg(&bundle)
            .arg("--output")
            .arg(&output)
            .output()
            .unwrap()
    };
    prepare(false);
    let failed = command();
    assert!(!failed.status.success());
    assert!(String::from_utf8_lossy(&failed.stderr).contains("lacks sprite materials"));
    assert!(!output.exists());
    prepare(true);
    let valid = command();
    assert!(
        valid.status.success(),
        "{}",
        String::from_utf8_lossy(&valid.stderr)
    );
    let before = fs::read(output.join("export.json")).unwrap();
    project.shaders.get_mut("tint").unwrap().source = "invalid WGSL".into();
    fs::write(&fixture.project, project.to_toml().unwrap()).unwrap();
    let invalid = command();
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("Material 'paint'"));
    assert_eq!(before, fs::read(output.join("export.json")).unwrap());
}

#[test]
fn atlas_exports_rebuild_current_art_in_native_and_browser_staging_only() {
    let f = Fixture::new();
    let root = f.project.parent().unwrap();
    let source = root.join("art/hero.png");
    fs::write(
        &source,
        kiln_assets::encode_png_rgba(2, 2, &[255, 0, 0, 255].repeat(4)).unwrap(),
    )
    .unwrap();
    let mut project = Project::from_toml(&fs::read_to_string(&f.project).unwrap()).unwrap();
    let recipe = kiln_core::atlas::AtlasRecipe {
        output: "art/atlas.png".into(),
        size: 16,
        padding: 1,
        sources: [("hero".into(), "art/hero.png".into())].into(),
        ..Default::default()
    };
    kiln_assets::atlas_project::build(&mut project, root, "game", &recipe).unwrap();
    fs::write(&f.project, project.to_toml().unwrap()).unwrap();
    let saved_manifest = fs::read(&f.project).unwrap();
    fs::write(
        &source,
        kiln_assets::encode_png_rgba(2, 2, &[0, 0, 255, 255].repeat(4)).unwrap(),
    )
    .unwrap();
    // Simulate a crash: publish a different atlas size without saving its recipe.
    let mut unsaved = project.clone();
    let mut unsaved_recipe = recipe.clone();
    unsaved_recipe.size = 32;
    kiln_assets::atlas_project::build(&mut unsaved, root, "game", &unsaved_recipe).unwrap();
    let saved_atlas = fs::read(root.join("art/atlas.png")).unwrap();
    let saved_provenance = fs::read(root.join(".kiln-atlas-generations.json")).unwrap();
    let bundle = f.root.join("atlas web runtime");
    fs::create_dir(&bundle).unwrap();
    fs::write(
        bundle.join("kiln_web.js"),
        "export function run(){}\nexport function prepare_game(){}\nexport function start_game(){}",
    )
    .unwrap();
    let name = b"kiln.runtime.v1";
    let text = format!(
        "1\n{}\nfonts=1\nphysics=0\nmaterials=0\ncontract={}\n",
        env!("CARGO_PKG_VERSION"),
        export::RUNTIME_CONTRACT
    );
    let data = text.as_bytes();
    let payload = 1 + name.len() + data.len();
    let mut wasm = b"\0asm\x01\0\0\0".to_vec();
    wasm.extend([0, payload as u8, name.len() as u8]);
    wasm.extend(name);
    wasm.extend(data);
    fs::write(bundle.join("kiln_web_bg.wasm"), wasm).unwrap();
    assert!(Command::new(env!("CARGO_BIN_EXE_kiln-cli"))
        .args(["web-runtime", "--input"])
        .arg(&bundle)
        .output()
        .unwrap()
        .status
        .success());
    for web in [false, true] {
        let output = f.root.join(if web { "web-atlas" } else { "native-atlas" });
        let result = if web {
            Command::new(env!("CARGO_BIN_EXE_kiln-cli"))
                .args(["export", "--platform", "web", "--project"])
                .arg(&f.project)
                .arg("--web-runtime")
                .arg(&bundle)
                .arg("--output")
                .arg(&output)
                .arg("--job-id")
                .arg("atlas-web")
                .output()
                .unwrap()
        } else {
            f.run(&output, "atlas-native")
        };
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let (atlas, manifest) = if web {
            (
                fs::read(output.join("project/art/atlas.png")).unwrap(),
                fs::read(output.join("project/kiln.toml")).unwrap(),
            )
        } else {
            let archive = kiln_assets::Archive::load(&output.join("assets.kar")).unwrap();
            assert!(!archive
                .list()
                .iter()
                .any(|path| path.contains(".kiln-atlas")));
            (
                archive.extract("art/atlas.png").unwrap(),
                archive.extract("kiln.toml").unwrap(),
            )
        };
        let baked = Project::from_toml(std::str::from_utf8(&manifest).unwrap()).unwrap();
        let image = kiln_assets::decode_png(&atlas).unwrap();
        assert_eq!(
            image.width, 16,
            "Export uses the saved recipe, not the interrupted 32px build"
        );
        assert!(!output.join("project/.kiln-atlas-generations.json").exists());
        assert!(!output.join("project/.kiln-atlas.lock").exists());
        let rect = baked.animation_clips["atlas:game:hero"].frames[0].rect;
        assert_eq!(rect, [1, 1, 2, 2]);
        for y in 1..3 {
            for x in 1..3 {
                let at = ((y * image.width + x) * 4) as usize;
                assert_eq!(&image.pixels[at..at + 4], &[0, 0, 255, 255]);
            }
        }
        assert_ne!(atlas, saved_atlas);
        assert_eq!(
            baked.atlases["game"].built_hash,
            kiln_assets::atlas_recipe::image_hash(&atlas)
        );
        assert_eq!(baked.asset_ids, project.asset_ids);
        assert_eq!(fs::read(&f.project).unwrap(), saved_manifest);
        assert_eq!(
            fs::read(root.join(".kiln-atlas-generations.json")).unwrap(),
            saved_provenance
        );
        assert_eq!(fs::read(root.join("art/atlas.png")).unwrap(), saved_atlas);
    }
}

#[test]
fn invalid_parallax_in_scene_or_prefab_never_publishes() {
    for prefab in [false, true] {
        let f = Fixture::new();
        let mut project = Project::from_toml(&fs::read_to_string(&f.project).unwrap()).unwrap();
        let actor = kiln_core::Entity {
            id: "background".into(),
            name: "Background".into(),
            components: vec![kiln_core::Component::SpriteLayout {
                settings: kiln_core::visual::SpriteLayout {
                    parallax: [9.0, 1.0],
                    ..Default::default()
                },
            }],
        };
        if prefab {
            project.prefabs.insert(
                "background".into(),
                kiln_core::Prefab::new("Background".into(), actor),
            );
        } else {
            project.scenes.get_mut("main").unwrap().entities.push(actor);
        }
        fs::write(&f.project, project.to_toml().unwrap()).unwrap();
        let output = f.root.join("invalid-parallax");
        let result = f.run(&output, "invalid-parallax");
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("Parallax factors"));
        assert!(!output.exists());
        assert!(!export::staging_path(&output, "invalid-parallax").exists());
    }
}

#[test]
fn eager_player_limits_refuse_export_before_publishing_or_replacing_existing_output() {
    let fixture = Fixture::new();
    let asset = fixture.project.parent().unwrap().join("art/large.bin");
    fs::File::create(&asset)
        .unwrap()
        .set_len(kiln_assets::archive::MAX_EXTRACT_BYTES + 1)
        .unwrap();
    let output = fixture.root.join("limited-export");
    let result = fixture.run(&output, "too-large");
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("streaming is required"));
    assert!(!output.exists());
    fs::create_dir(&output).unwrap();
    fs::write(output.join("existing"), b"preserve").unwrap();
    let again = fixture.run(&output, "too-large-again");
    assert!(!again.status.success());
    assert_eq!(fs::read(output.join("existing")).unwrap(), b"preserve");
    assert!(!output.join("assets.kar").exists());
}
