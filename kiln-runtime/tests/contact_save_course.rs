#![cfg(feature = "physics")]
use kiln_core::Project;
use kiln_ir::Value;
use kiln_runtime::{GameSave, GameWorld, SliceSession, Sprite};
fn project() -> Project {
    Project::from_toml(include_str!("../../samples/contact_save_2d/kiln.toml")).unwrap()
}
fn read(path: &str) -> Result<String, String> {
    match path {
        "scripts/main.ks" => {
            Ok(include_str!("../../samples/contact_save_2d/scripts/main.ks").into())
        }
        "scripts/contact.ks" => {
            Ok(include_str!("../../samples/contact_save_2d/scripts/contact.ks").into())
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
fn step(s: &mut SliceSession, w: &mut GameWorld, axis: f64) {
    s.step(w, (axis, 0.0), 1.0 / 60.0).unwrap();
}
fn counts(s: &SliceSession, exits: i64) {
    for id in ["hero", "zone"] {
        assert_eq!(s.entity_script_state(id, "enters"), Some(&Value::I64(1)));
        assert_eq!(
            s.entity_script_state(id, "exits")
                .cloned()
                .unwrap_or(Value::I64(0)),
            Value::I64(exits)
        );
        assert_ne!(
            s.entity_script_state(id, "bad_order"),
            Some(&Value::Bool(true))
        );
    }
    assert_eq!(s.root_script_state("query_enters"), Some(&Value::I64(1)));
    assert_eq!(
        s.root_script_state("query_exits")
            .cloned()
            .unwrap_or(Value::I64(0)),
        Value::I64(exits)
    );
    assert_eq!(s.root_script_state("passed"), Some(&Value::Bool(true)));
}

#[test]
fn course_enters_once_at_varied_render_rates() {
    let p = project();
    for fps in [30, 60, 144] {
        let (mut s, mut w) = launch(&p);
        let mut clock = kiln_runtime::play_clock::PlayClock::default();
        for _ in 0..fps * 3 {
            for _ in 0..clock.advance(1.0 / fps as f64) {
                step(&mut s, &mut w, 0.0);
            }
        }
        counts(&s, 0);
        assert_eq!(
            s.snapshot(&w).unwrap().collision_pairs,
            vec![("hero".into(), "zone".into())]
        );
    }
}

#[test]
fn save_inside_then_exit_and_save_again_preserves_both_callback_and_query_counts() {
    let p = project();
    let (mut s, mut w) = launch(&p);
    for _ in 0..120 {
        step(&mut s, &mut w, 0.0);
    }
    counts(&s, 0);
    let saved = GameSave::from_json(&s.snapshot(&w).unwrap().to_json().unwrap()).unwrap();
    let (mut loaded, mut lw) = saved.restore(&p, read, |_| None).unwrap();
    for _ in 0..30 {
        step(&mut loaded, &mut lw, 0.0);
        counts(&loaded, 0);
    }
    for _ in 0..90 {
        step(&mut loaded, &mut lw, 1.0);
    }
    counts(&loaded, 1);
    let saved = GameSave::from_json(&loaded.snapshot(&lw).unwrap().to_json().unwrap()).unwrap();
    assert!(saved.collision_pairs.is_empty());
    let (mut outside, mut ow) = saved.restore(&p, read, |_| None).unwrap();
    for _ in 0..30 {
        step(&mut outside, &mut ow, 0.0);
        counts(&outside, 1);
    }
}
