//! Visible boundary frames and callbacks must share the same timeline.
use kiln_core::{Clip, Component, Entity, Frame, FrameEvent, Project, Scene};
use kiln_ir::Value;
use kiln_render::TextureId;
use kiln_runtime::{AnimationPlayer, GameSave, GameWorld, SliceSession, Sprite};

fn clip(name: &str, loops: bool) -> Clip {
    let mut clip = Clip::new(name.into(), "white.png".into());
    clip.loops = loops;
    for index in 0..2 {
        clip.add_frame(Frame {
            rect: [index, 0, 1, 1],
            pivot: [0.5; 2],
            duration: 0.125,
            events: vec![FrameEvent {
                name: format!("{name}{index}"),
                payload: None,
            }],
        });
    }
    clip
}
fn player(a: Clip, b: Option<Clip>) -> AnimationPlayer {
    let mut player = AnimationPlayer::new();
    let name = a.name.clone();
    player.add_bound_clip(a, TextureId::WHITE, [2, 1]);
    if let Some(b) = b {
        player.add_bound_clip(b, TextureId::WHITE, [2, 1]);
    }
    player.play(&name);
    player
}
fn events(p: &mut AnimationPlayer) -> Vec<String> {
    p.take_events().into_iter().map(|e| e.name).collect()
}
fn restore(p: &AnimationPlayer) -> AnimationPlayer {
    AnimationPlayer::restore_snapshot(&p.snapshot().unwrap(), |_| Some((TextureId::WHITE, [2, 1])))
        .unwrap()
}

#[test]
fn exact_loop_entry_is_immediate_and_never_repeated_by_pause_seek_or_resume() {
    let mut p = player(clip("a", true), None);
    p.update(0.25);
    assert_eq!(p.frame().unwrap().rect, [0, 0, 1, 1]);
    assert_eq!(events(&mut p), ["a0", "a1", "a0"]);
    let mut resumed = restore(&p);
    for dt in [0.0, f32::NAN, -1.0] {
        resumed.update(dt);
        assert!(events(&mut resumed).is_empty());
    }
    resumed.set_speed(0.0);
    resumed.update(1.0);
    assert!(events(&mut resumed).is_empty());
    resumed.set_speed(1.0);
    resumed.update(0.0625);
    assert!(events(&mut resumed).is_empty());
    resumed.update(0.0625);
    assert_eq!(events(&mut resumed), ["a1"]);
    resumed.seek(0.25);
    resumed.update(0.0625);
    assert!(events(&mut resumed).is_empty());
}

#[test]
fn exact_next_and_self_next_enter_the_visible_frame_in_the_same_tick() {
    for next in ["a", "b"] {
        let mut a = clip("a", false);
        a.next = Some(next.into());
        let mut p = player(a, Some(clip("b", true)));
        p.update(0.25);
        assert_eq!(p.current_clip(), Some(next));
        assert_eq!(
            events(&mut p),
            ["a0".to_owned(), "a1".to_owned(), format!("{next}0")]
        );
        p.update(0.0625);
        assert!(events(&mut p).is_empty());
    }
}

#[test]
fn next_clip_with_zero_authored_speed_is_silent_until_unpaused() {
    let mut a = clip("a", false);
    a.next = Some("b".into());
    let mut b = clip("b", true);
    b.speed = 0.0;
    let mut p = player(a, Some(b));
    p.update(0.25);
    assert_eq!(p.current_clip(), Some("b"));
    assert_eq!(events(&mut p), ["a0", "a1"]);
    p.update(1.0);
    assert!(events(&mut p).is_empty());
    let mut p = restore(&p);
    p.get_clip_mut("b").unwrap().speed = 1.0;
    p.update(0.0625);
    assert_eq!(events(&mut p), ["b0"]);
}

#[test]
fn crossfade_loop_entry_emits_destination_events_without_source_duplicates() {
    let mut p = player(clip("a", true), Some(clip("b", true)));
    p.update(0.125);
    p.take_events();
    p.crossfade("b", 1.0).unwrap();
    p.update(0.25);
    assert_eq!(events(&mut p), ["b0", "b1", "b0"]);
    let mut p = restore(&p);
    p.update(0.0625);
    assert!(events(&mut p).is_empty());
    assert!(p.snapshot().unwrap().fade.is_some());
}

#[test]
fn event_counts_are_independent_of_tick_partition_at_loop_and_ping_pong_boundaries() {
    for ping_pong in [false, true] {
        let mut c = clip("a", true);
        c.ping_pong = ping_pong;
        let mut once = player(c.clone(), None);
        let mut split = player(c, None);
        once.update(0.5);
        let whole = events(&mut once);
        let mut pieces = vec![];
        for _ in 0..4 {
            split.update(0.125);
            pieces.extend(events(&mut split));
        }
        assert_eq!(whole, ["a0", "a1", "a0", "a1", "a0"]);
        assert_eq!(pieces, whole);
    }
}

#[test]
fn restore_rejects_impossible_clocks_but_keeps_stopped_paused_and_terminal_states() {
    let mut p = player(clip("a", true), None);
    p.update(0.0625);
    p.take_events();
    let good = p.snapshot().unwrap();
    for (current, elapsed, started) in [
        (Some("a".to_owned()), 0.5, true),
        (Some("a".to_owned()), 0.25, true),
        (Some("a".to_owned()), 0.125, false),
        (None, 0.125, false),
        (None, 0.0, true),
    ] {
        let mut bad = good.clone();
        bad.current = current;
        bad.elapsed = elapsed;
        bad.started = started;
        assert!(
            AnimationPlayer::restore_snapshot(&bad, |_| Some((TextureId::WHITE, [2, 1]))).is_err()
        );
    }
    p.set_speed(0.0);
    restore(&p);
    p.stop();
    restore(&p);
    let mut terminal = player(clip("a", false), None);
    terminal.update(0.25);
    terminal.take_events();
    let mut terminal = restore(&terminal);
    assert_eq!(terminal.elapsed(), 0.25);
    terminal.update(1.0);
    assert!(events(&mut terminal).is_empty());
}

#[test]
fn attached_callbacks_receive_boundary_events_before_save_and_resume_without_duplicates() {
    let script =
        "if script_phase()==\"animation_event\" {state_set(\"hits\",state_get(\"hits\",0)+1);}";
    let mut project = Project::default();
    project.animation_clips.insert("a".into(), clip("a", true));
    project.scenes.insert(
        "main".into(),
        Scene {
            id: "main".into(),
            name: "Main".into(),
            script: None,
            nested_scenes: vec![],
            entities: vec![Entity {
                id: "actor".into(),
                name: "Actor".into(),
                components: vec![
                    Component::Transform {
                        x: 0.0,
                        y: 0.0,
                        rotation: 0.0,
                        scale: 1.0,
                    },
                    Component::Sprite {
                        color: [1.0; 4],
                        width: 1.0,
                        height: 1.0,
                        texture: None,
                        layer: 0.0,
                        material: None,
                        animation_clip: Some("a".into()),
                    },
                    Component::Script {
                        path: "actor.ks".into(),
                        properties: Default::default(),
                    },
                ],
            }],
        },
    );
    let mut session =
        SliceSession::with_scene_sources(&project, "main", |_| Ok(script.into())).unwrap();
    let mut world = GameWorld::new();
    kiln_runtime::spawn_scene(&mut world, &project, "main", &mut |_, c, _| {
        Sprite::new(c[0], c[1], c[2], c[3]).with_size(2.0, 1.0)
    });
    session.step(&mut world, (0.0, 0.0), 0.25).unwrap();
    assert_eq!(
        session.entity_script_state("actor", "hits"),
        Some(&Value::I64(3))
    );
    let saved = session.snapshot(&world).unwrap();
    let saved = GameSave::from_json(&saved.to_json().unwrap()).unwrap();
    let (mut resumed, mut world) = saved
        .restore(
            &project,
            |_| Ok(script.into()),
            |_| Some((TextureId::WHITE, [2, 1])),
        )
        .unwrap();
    resumed.step(&mut world, (0.0, 0.0), 0.0625).unwrap();
    assert_eq!(
        resumed.entity_script_state("actor", "hits"),
        Some(&Value::I64(3))
    );
    resumed.step(&mut world, (0.0, 0.0), 0.0625).unwrap();
    assert_eq!(
        resumed.entity_script_state("actor", "hits"),
        Some(&Value::I64(4))
    );
}
