//! Kiln runtime crate
//! Frame loop, scene, input, audio hooks

pub mod audio_backend;
pub use kiln_ir::Value as ScriptValue;
pub mod camera;
pub mod character;
pub mod input;
pub mod jobs;
pub mod loop_;
pub mod platformer;
pub mod play_clock;
pub mod preferences;
pub mod scene;
pub mod schedule;
mod script_source;
pub mod settings;
pub mod slice;
pub mod slice_sample;
pub mod sprite;
pub mod storage;
pub mod tilemap;
pub mod tilemap_collision;
pub mod tilemap_scene;
pub mod tweens;
pub mod world;

#[cfg(feature = "audio")]
pub mod audio;

#[cfg(feature = "physics")]
pub mod physics;
#[cfg(feature = "physics")]
mod physics_events;
#[cfg(feature = "physics")]
mod physics_sync;
#[cfg(feature = "physics")]
mod physics_tilemap;

pub use input::*;
pub use jobs::{load_file_async, JobHandle, TaskPool};
pub use loop_::*;
pub use scene::{
    count_scene_entities, spawn_scene, update_global_transforms, SpawnedEntity, SpriteFactory,
};
pub use schedule::{build_stages, Schedule, SchedulePlan, SystemEntry};
pub use settings::*;
pub use slice::*;
pub use sprite::*;
pub use tilemap::*;
pub use tilemap_collision::{entity_box, first_solid_hit, move_with_collision};
pub use tilemap_scene::{spawn_tilemaps, TilesetTextureResolver};
pub use world::*;

#[cfg(feature = "audio")]
pub use audio::{AudioCategory, AudioEngine};

#[cfg(feature = "physics")]
pub use physics::*;

mod animation_player;
pub mod visual;

/// Shared authored sprite material validation and texture references.
pub use kiln_render::materials;

/// Whitespace-only KilnScript formatting shared with the editor.
pub use kiln_script::format_source as format_script;

pub mod rig;
