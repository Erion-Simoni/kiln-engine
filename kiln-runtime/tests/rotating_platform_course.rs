#![cfg(feature = "physics")]
use kiln_core::Project;
use kiln_ir::Value;
use kiln_runtime::{GameSave, GameWorld, GlobalTransform, SliceSession, SourceId, Sprite};

fn project() -> Project {
    Project::from_toml(include_str!(
        "../../samples/rotating_platforms_2d/kiln.toml"
    ))
    .unwrap()
}
fn read(path: &str) -> Result<String, String> {
    match path {
        "scripts/main.ks" => {
            Ok(include_str!("../../samples/rotating_platforms_2d/scripts/main.ks").into())
        }
        "scripts/hero.ks" => {
            Ok(include_str!("../../samples/rotating_platforms_2d/scripts/hero.ks").into())
        }
        "scripts/settings.ks" => {
            Ok(include_str!("../../samples/rotating_platforms_2d/scripts/settings.ks").into())
        }
        _ => Err(path.into()),
    }
}
fn launch(p: &Project) -> (SliceSession, GameWorld) {
    let s = SliceSession::with_scene_sources(p, "main", read).unwrap();
    let mut w = GameWorld::new();
    kiln_runtime::spawn_scene(&mut w, p, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3])
    });
    (s, w)
}
fn tick(s: &mut SliceSession, w: &mut GameWorld) {
    s.step(w, (0.0, 0.0), 1.0 / 60.0).unwrap();
}
fn passed(s: &mut SliceSession) {
    for name in ["angular_carried", "angular_jumped", "angular_detached"] {
        assert_eq!(
            s.host_mut().game_value(name),
            Some(&Value::Bool(true)),
            "{name}"
        );
    }
    assert_eq!(s.root_script_state("passed"), Some(&Value::Bool(true)));
}
fn poses(w: &GameWorld) -> Vec<(String, [f32; 2], f32)> {
    let mut poses: Vec<_> = w
        .world_ref()
        .query::<(&SourceId, &GlobalTransform)>()
        .iter()
        .map(|(id, p)| (id.0.clone(), p.position.to_array(), p.rotation))
        .collect();
    poses.sort_by(|a, b| a.0.cmp(&b.0));
    poses
}

#[test]
fn saved_course_proves_angular_carry_and_jump_detachment_at_varied_render_rates() {
    let p = project();
    let mut finals = Vec::new();
    for fps in [30, 60, 144] {
        let (mut s, mut w) = launch(&p);
        let mut clock = kiln_runtime::play_clock::PlayClock::default();
        for _ in 0..fps * 4 {
            for _ in 0..clock.advance(1.0 / fps as f64) {
                tick(&mut s, &mut w);
            }
        }
        passed(&mut s);
        finals.push(poses(&w));
    }
    assert_eq!(finals[0], finals[1]);
    assert_eq!(finals[0], finals[2]);
}

#[test]
fn mid_rotation_course_save_resumes_future_proofs_and_pose_within_float_tolerance() {
    let p = project();
    let (mut s, mut w) = launch(&p);
    for _ in 0..45 {
        tick(&mut s, &mut w);
    }
    let saved = GameSave::from_json(&s.snapshot(&w).unwrap().to_json().unwrap()).unwrap();
    let (mut loaded, mut lw) = saved.restore(&p, read, |_| None).unwrap();
    for _ in 0..100 {
        tick(&mut s, &mut w);
        tick(&mut loaded, &mut lw);
        for (a, b) in poses(&w).iter().zip(poses(&lw)) {
            assert_eq!(a.0, b.0);
            assert!(
                (a.1[0] - b.1[0]).abs() < 0.005 && (a.1[1] - b.1[1]).abs() < 0.005,
                "{a:?} {b:?}"
            );
            assert!((a.2 - b.2).abs() < 0.0001);
        }
    }
    passed(&mut s);
    passed(&mut loaded);
}
