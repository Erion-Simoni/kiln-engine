//! Shared clip playback, crossed frame events and non-looping transitions.
use kiln_core::{Clip, Frame, FrameEvent};
mod blending;
mod graph;
pub use blending::FadeSnapshot;
pub use graph::GraphSnapshot;
use kiln_render::TextureId;
use std::collections::HashMap;

/// Logical clip playback; GPU bindings and pending frame events are transient.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AnimationSnapshot {
    #[serde(default)]
    pub fade: Option<FadeSnapshot>,
    #[serde(default)]
    pub graph: Option<GraphSnapshot>,
    pub clips: std::collections::BTreeMap<String, Clip>,
    pub current: Option<String>,
    pub elapsed: f64,
    pub speed: f32,
    pub started: bool,
}

#[derive(Debug)]
pub struct AnimationPlayer {
    fade: Option<FadeSnapshot>,
    graph: Option<GraphSnapshot>,
    clips: HashMap<String, Clip>,
    textures: HashMap<String, (TextureId, [u32; 2])>,
    current: Option<String>,
    elapsed: f64,
    speed: f32,
    started: bool,
    events: Vec<FrameEvent>,
}

impl AnimationPlayer {
    pub fn snapshot(&self) -> Result<AnimationSnapshot, String> {
        let saved = AnimationSnapshot {
            fade: self.fade.clone(),
            graph: self.graph.clone(),
            clips: self
                .clips
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            current: self.current.clone(),
            elapsed: self.elapsed,
            speed: self.speed,
            started: self.started,
        };
        // Verify that a newly written snapshot can be restored before replacing a slot.
        Self::restore_snapshot(&saved, |path| {
            self.clips.iter().find_map(|(id, clip)| {
                (clip.texture == path)
                    .then(|| self.textures.get(id).copied())
                    .flatten()
            })
        })?;
        Ok(saved)
    }

    pub fn restore_snapshot(
        saved: &AnimationSnapshot,
        mut resolve: impl FnMut(&str) -> Option<(TextureId, [u32; 2])>,
    ) -> Result<Self, String> {
        if saved.clips.len() > 256
            || !saved.elapsed.is_finite()
            || saved.elapsed < 0.0
            || !saved.speed.is_finite()
            || saved.speed < 0.0
        {
            return Err("Invalid saved animation state".into());
        }
        let mut player = Self::new();
        for (id, clip) in &saved.clips {
            if id != &clip.name || clip.frames.len() > 8192 {
                return Err("Invalid saved animation clip".into());
            }
            let (texture, size) = resolve(&clip.texture).ok_or("Missing animation texture")?;
            clip.validate(size)?;
            player.add_bound_clip(clip.clone(), texture, size);
        }
        if let Some(id) = &saved.current {
            let clip = player.clips.get(id).ok_or("Missing saved animation clip")?;
            let duration = clip.duration_seconds();
            if saved.elapsed > duration
                || (clip.loops && saved.elapsed >= duration)
                || (!saved.started && saved.elapsed != 0.0)
            {
                return Err("Invalid saved animation clock".into());
            }
        } else if saved.elapsed != 0.0 || saved.started {
            return Err("Stopped animation cannot have an active clock".into());
        }
        player.restore_graph(saved.graph.clone(), saved.current.as_deref())?;
        player.current.clone_from(&saved.current);
        player.elapsed = saved.elapsed;
        player.speed = saved.speed;
        player.started = saved.started;
        player.restore_fade(saved.fade.clone())?;
        Ok(player)
    }
    pub fn new() -> Self {
        Self {
            fade: None,
            graph: None,
            clips: HashMap::new(),
            textures: HashMap::new(),
            current: None,
            elapsed: 0.0,
            speed: 1.0,
            started: false,
            events: Vec::new(),
        }
    }
    /// Unbound clips infer atlas extents; native hosts bind decoded dimensions.
    pub fn add_clip(&mut self, clip: Clip) {
        let size = clip.frames.iter().fold([1, 1], |size, f| {
            [
                size[0].max(f.rect[0].saturating_add(f.rect[2])),
                size[1].max(f.rect[1].saturating_add(f.rect[3])),
            ]
        });
        self.add_bound_clip(clip, TextureId::WHITE, size);
    }
    pub fn add_bound_clip(&mut self, clip: Clip, texture: TextureId, size: [u32; 2]) {
        self.textures.insert(clip.name.clone(), (texture, size));
        self.clips.insert(clip.name.clone(), clip);
    }
    /// Switching state starts a clip; requesting the current state preserves time.
    pub fn play(&mut self, name: &str) {
        if !self.clips.contains_key(name) {
            return;
        }
        self.fade = None;
        self.graph = None;
        if self.current.as_deref() != Some(name) && self.clips.contains_key(name) {
            self.current = Some(name.into());
            self.elapsed = 0.0;
            self.started = false;
        }
    }
    pub fn stop(&mut self) {
        self.fade = None;
        self.graph = None;
        self.current = None;
        self.elapsed = 0.0;
        self.started = false;
        self.events.clear();
    }
    pub fn current_clip(&self) -> Option<&str> {
        self.current.as_deref()
    }
    pub fn elapsed(&self) -> f32 {
        self.elapsed as f32
    }
    /// Scrub without emitting historical events, used by the authoring preview.
    pub fn seek(&mut self, time: f32) {
        if !time.is_finite() {
            return;
        }
        self.fade = None;
        if let Some(clip) = self.current.as_ref().and_then(|name| self.clips.get(name)) {
            let duration = clip.duration_seconds();
            self.elapsed = if duration > 0.0 {
                if clip.loops {
                    (time as f64).max(0.0).rem_euclid(duration)
                } else {
                    (time as f64).clamp(0.0, duration)
                }
            } else {
                0.0
            };
            self.started = true;
            self.events.clear();
        }
    }
    pub fn set_speed(&mut self, speed: f32) {
        if speed.is_finite() {
            self.speed = speed.max(0.0);
        }
    }
    pub fn get_clip_mut(&mut self, name: &str) -> Option<&mut Clip> {
        self.clips.get_mut(name)
    }
    pub fn clips_mut(&mut self) -> &mut HashMap<String, Clip> {
        &mut self.clips
    }
    pub fn take_events(&mut self) -> Vec<FrameEvent> {
        std::mem::take(&mut self.events)
    }
    pub fn frame(&self) -> Option<&Frame> {
        let clip = self.clips.get(self.current.as_ref()?)?;
        Some(&clip.frames[clip.frame_at_time_seconds(self.elapsed).ok()?.0])
    }
    pub fn current_uv_rect(&self) -> Option<[f32; 4]> {
        let frame = self.frame()?;
        let (_, size) = self.textures.get(self.current.as_ref()?)?;
        if size.contains(&0) {
            return None;
        }
        let [x, y, w, h] = frame.rect;
        Some([
            x as f32 / size[0] as f32,
            y as f32 / size[1] as f32,
            x.saturating_add(w) as f32 / size[0] as f32,
            y.saturating_add(h) as f32 / size[1] as f32,
        ])
    }
    pub fn apply_to_sprite(&self, sprite: &mut crate::Sprite) {
        self.apply_samples(sprite);
    }
    /// Consume real elapsed time, reporting every crossed frame once.
    pub fn update(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 || self.speed <= 0.0 {
            return;
        }
        self.advance_graph();
        self.advance_fade(dt as f64);
        let mut remaining = dt as f64;
        for _ in 0..4096 {
            let Some(clip) = self.current.as_ref().and_then(|name| self.clips.get(name)) else {
                return;
            };
            let total = clip.duration_seconds();
            let speed = self.speed as f64 * clip.speed as f64;
            if !speed.is_finite() || speed <= 0.0 {
                return;
            }
            if !total.is_finite() || total <= 0.0 || clip.frames.is_empty() {
                return;
            }
            if !self.started {
                self.events.extend(clip.frames[0].events.clone());
                self.started = true;
            }
            self.elapsed = self.elapsed.min(total);
            let end = (self.elapsed + remaining * speed).min(total);
            let mut start = 0.0;
            for (_, frame) in clip.playback_frames() {
                if start > self.elapsed && start <= end {
                    self.events.extend(frame.events.clone());
                }
                start += frame.duration as f64;
            }
            remaining = (remaining - (end - self.elapsed).max(0.0) / speed).max(0.0);
            self.elapsed = end;
            if end < total {
                return;
            }
            if clip.loops {
                self.elapsed = 0.0;
                self.started = false;
            } else if let Some(next) = clip
                .next
                .clone()
                .filter(|next| self.clips.contains_key(next))
            {
                self.current = Some(next);
                self.elapsed = 0.0;
                self.started = false;
            } else {
                return;
            }
            if remaining <= 0.0 {
                // The newly entered frame is already visible. Dispatch its event
                // now, even when this tick has no leftover time in the new clip.
                self.enter_boundary_frame();
                return;
            }
        }
    }

    fn enter_boundary_frame(&mut self) {
        let Some(clip) = self.current.as_ref().and_then(|name| self.clips.get(name)) else {
            return;
        };
        let duration = clip.duration_seconds();
        if !clip.speed.is_finite() || clip.speed <= 0.0 || !duration.is_finite() || duration <= 0.0
        {
            return;
        }
        if let Some(frame) = clip.frames.first() {
            self.events.extend(frame.events.clone());
            self.started = true;
        }
    }
}

impl Default for AnimationPlayer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clip(name: &str, texture: &str, loops: bool) -> Clip {
        let mut clip = Clip::new(name.into(), texture.into());
        clip.loops = loops;
        for index in 0..2 {
            clip.add_frame(Frame {
                rect: [index * 16, 0, 16, 16],
                pivot: [0.25, 1.0],
                duration: 0.125,
                events: vec![FrameEvent {
                    name: format!("frame{index}"),
                    payload: Some(index.to_string()),
                }],
            });
        }
        clip
    }
    #[test]
    fn actual_sheet_uvs_events_and_transitions_share_one_clock() {
        let mut player = AnimationPlayer::new();
        let mut walk = clip("walk", "walk.png", false);
        walk.next = Some("idle".into());
        let mut idle = clip("idle", "idle.png", true);
        for frame in &mut idle.frames {
            frame.events.clear();
        }
        player.add_bound_clip(walk, TextureId(7), [64, 16]);
        player.add_bound_clip(idle, TextureId(8), [32, 32]);
        player.play("walk");
        player.update(0.125);
        assert_eq!(player.current_uv_rect(), Some([0.25, 0.0, 0.5, 1.0]));
        assert_eq!(
            player
                .take_events()
                .iter()
                .map(|e| e.name.as_str())
                .collect::<Vec<_>>(),
            ["frame0", "frame1"]
        );
        player.play("walk");
        assert_eq!(
            player.elapsed(),
            0.125,
            "state requests must not reset each tick"
        );
        player.update(0.1875);
        assert_eq!(player.current_clip(), Some("idle"));
        assert_eq!(player.elapsed(), 0.0625);
        let mut sprite = crate::Sprite::default();
        player.apply_to_sprite(&mut sprite);
        assert_eq!(sprite.texture, TextureId(8));
        assert_eq!(sprite.uv_rect, [0.0, 0.0, 0.5, 0.5]);
        assert_eq!(sprite.pivot, [0.25, 1.0]);
    }
    #[test]
    fn loop_events_cover_skipped_frames_without_repeating_stationary_updates() {
        let mut player = AnimationPlayer::default();
        player.add_clip(clip("run", "run.png", true));
        player.play("run");
        player.update(0.625);
        assert_eq!(
            player
                .take_events()
                .iter()
                .map(|e| e.name.as_str())
                .collect::<Vec<_>>(),
            ["frame0", "frame1", "frame0", "frame1", "frame0", "frame1"]
        );
        player.update(0.0);
        assert!(player.take_events().is_empty());
        player.update(f32::NAN);
        assert_eq!(player.elapsed(), 0.125);
        player.seek(0.0);
        player.update(0.0625);
        assert!(player.take_events().is_empty());
        player.stop();
        player.update(1.0);
        assert!(player.current_uv_rect().is_none());
    }
}

#[cfg(test)]
mod playback_controls_tests {
    use super::*;
    fn bounce() -> Clip {
        let mut c = Clip::new("bounce".into(), "white.png".into());
        c.ping_pong = true;
        c.loops = false;
        c.speed = 2.0;
        for (i, name) in ["zero", "one", "two"].iter().enumerate() {
            c.add_frame(Frame {
                rect: [i as u32, 0, 1, 1],
                pivot: [0.5; 2],
                duration: 0.125,
                events: vec![FrameEvent {
                    name: (*name).into(),
                    payload: None,
                }],
            });
        }
        c
    }
    #[test]
    fn paused_entry_is_silent_and_ping_pong_events_follow_both_legs() {
        let mut p = AnimationPlayer::new();
        p.add_clip(bounce());
        p.play("bounce");
        p.update(0.0);
        assert!(p.take_events().is_empty());
        p.set_speed(0.0);
        p.update(1.0);
        assert!(p.take_events().is_empty());
        assert_eq!(p.elapsed(), 0.0);
        p.set_speed(1.0);
        p.update(0.3125);
        assert_eq!(
            p.take_events()
                .iter()
                .map(|e| e.name.as_str())
                .collect::<Vec<_>>(),
            ["zero", "one", "two", "one", "zero"]
        );
        assert_eq!(p.frame().unwrap().rect, [0, 0, 1, 1]);
        p.update(1.0);
        assert!(p.take_events().is_empty());
        p.seek(0.375);
        p.update(0.0);
        assert!(p.take_events().is_empty());
        assert_eq!(p.frame().unwrap().rect, [1, 0, 1, 1]);
    }
    #[test]
    fn transition_leftover_time_uses_next_speed_and_snapshot_preserves_controls() {
        let mut walk = bounce();
        walk.next = Some("idle".into());
        let mut idle = walk.clone();
        idle.name = "idle".into();
        idle.loops = true;
        idle.ping_pong = false;
        idle.next = None;
        idle.speed = 0.5;
        let mut p = AnimationPlayer::new();
        p.add_bound_clip(walk, TextureId::WHITE, [3, 1]);
        p.add_bound_clip(idle, TextureId::WHITE, [3, 1]);
        p.play("bounce");
        p.update(0.4375);
        assert_eq!(p.current_clip(), Some("idle"));
        assert_eq!(p.elapsed(), 0.0625);
        assert_eq!(p.take_events().len(), 6);
        let saved = p.snapshot().unwrap();
        let mut restored =
            AnimationPlayer::restore_snapshot(&saved, |_| Some((TextureId::WHITE, [3, 1])))
                .unwrap();
        p.update(0.125);
        restored.update(0.125);
        assert_eq!(p.elapsed(), restored.elapsed());
        assert_eq!(p.current_uv_rect(), restored.current_uv_rect());
        assert_eq!(p.take_events().len(), 1);
        assert_eq!(restored.take_events().len(), 1);
    }
}
