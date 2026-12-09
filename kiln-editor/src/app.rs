//! Main editor application and shared state; orchestration lives in app submodules.
mod collider_canvas;
mod documents;
mod interaction;
mod panels;
mod play;
mod rendering;

use crate::graph_editor::GraphEditorState;
use hecs;
use kiln_core::{
    project::{Project, Scene},
    Transform,
};
use kiln_gameplay::{DataTable, Dialogue, Quest};
use kiln_render::{
    clear_view, execute_passes, Frame2dGraph, PassTiming, PostConfig, PostFramebuffer,
    PostPipeline, RenderTier, SpriteRenderer,
};
use kiln_runtime::{GameWorld, SourceId, Sprite, Tilemap};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use thiserror::Error;
use winit::{
    event::{ElementState, KeyEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{Key, NamedKey},
    window::Window,
};

use crate::anim_editor::AnimationEditorState;
use crate::assets::AssetBrowser;
use crate::audio_editor::AudioEditorState;
use crate::build_panel::BuildPanel;
use crate::component_command::{ComponentCommand, ComponentEdit, ComponentKind};
use crate::debugger_panel::DebuggerPanel;
use crate::hierarchy::HierarchyPanel;
use crate::input_rebind_panel::InputRebindPanel;
use crate::physics_editor::PhysicsEditorState;
use crate::plugin_manager_panel::PluginManagerPanel;
use crate::prefab_editor_panel::PrefabEditorPanel;
use crate::preferences::PreferencesPanel;
use crate::profiler_panel::ProfilerPanel;
use crate::project_hub::ProjectHubState;
use crate::project_lifecycle::{ProjectAction, ProjectLifecycle, SaveDecision};
use crate::property_edit::SetSpriteVisual;
use crate::scene_view::{self, SceneTextures, ViewportRect};
use crate::scene_workspace::SceneWorkspace;
use crate::shader_editor::ShaderEditorState;
use crate::sprite_editor::SpriteEditorState;
use crate::tilemap_editor::TilemapEditorState;
use crate::transform_edit::{SceneTransaction, SetTransform};
use crate::transform_gizmo::{
    hits_handle, translation_axis, translation_handles, GizmoDrag, GizmoMode,
};
use crate::ui_layout_editor::UiLayoutEditorState;
use crate::version_control_panel::VersionControlPanel;
use crate::vfx_editor::VfxEditorState;

fn project_error_window() -> egui::Window<'static> {
    egui::Window::new("Project operation failed")
        .order(egui::Order::Foreground)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
}

#[derive(Debug, Clone)]
enum SceneAction {
    Open(String),
    Create,
    Duplicate,
    Switch(usize),
    Close(usize),
}

#[derive(Debug, Clone)]
struct SceneClosePrompt {
    index: usize,
    save_error: Option<String>,
}

struct RecoveryPrompt {
    project_path: PathBuf,
    snapshot: Result<crate::recovery::RecoverySnapshot, String>,
}

enum ProjectRequest {
    OpenScript(String),
    FocusScriptEditor,
    ScriptError(String),
    Export(crate::build_panel::BuildConfig),
    RefreshVisuals,
    PausePlay,
    StepPlay,
    RestartPlay,
    PlayProject,
    ApplyPlayTransforms,
    TransitionPlay(String),
    Component(ComponentCommand),
    Entity(crate::entity_command::EntityCommand),
    ApplyPrefabInstance(String),
    UndoPrefabApply,
    RedoPrefabApply,
    RenameAsset { old_path: String, new_path: String },
    CancelTransform,
    Leave(ProjectAction),
    Resolve(SaveDecision),
    ResolveSceneClose(SaveDecision),
    ResolveRecovery(bool),
    Scene(SceneAction),
    Open(PathBuf),
    SaveAs(PathBuf),
    CreateDialog,
    Create(String, PathBuf, String),
}

#[derive(Clone)]
struct PrefabApplySnapshot {
    project_path: PathBuf,
    prefabs: HashMap<String, kiln_core::Prefab>,
    scenes: HashMap<String, Scene>,
}

#[derive(Clone)]
struct PrefabApplyHistoryEntry {
    before: PrefabApplySnapshot,
    after: PrefabApplySnapshot,
}

fn prefab_snapshots_match(left: &PrefabApplySnapshot, right: &PrefabApplySnapshot) -> bool {
    left.project_path == right.project_path
        && serde_json::to_value((&left.prefabs, &left.scenes)).ok()
            == serde_json::to_value((&right.prefabs, &right.scenes)).ok()
}

/// A running game session in the editor.
///
/// The editor runs the same script-driven game loop as the standalone
/// player, so a project behaves the same in both.
struct PlaySession {
    /// The gameplay script of the played scene.
    slice: kiln_runtime::SliceSession,
    /// The scene being played.
    scene_id: String,
    /// The last error of the script, shown in the status bar.
    error: Option<String>,
    clock: kiln_runtime::play_clock::PlayClock,
    last_tick: Instant,
    camera_controller: kiln_runtime::camera::CameraController,
    game_camera: kiln_render::camera::Camera,
}

/// The world size the scene view falls back to when no project is open.
const DEFAULT_WORLD_SIZE: (f32, f32) = (1280.0, 720.0);

/// The spacing of the scene view's grid, in world units.
const GRID_SPACING: f32 = 32.0;

/// The colour of the scene view's grid lines.
const GRID_COLOR: [f32; 4] = [0.016, 0.016, 0.016, 1.0];

/// The colour behind the scene view.
const BACKGROUND_COLOR: [f32; 4] = [0.01, 0.01, 0.01, 1.0];

/// The default size of a sprite without a texture, in world units.
const DEFAULT_SPRITE_SIZE: [f32; 2] = [32.0, 32.0];

#[derive(Error, Debug)]
pub enum EditorError {
    #[error("Window error: {0}")]
    Window(String),
    #[error("GPU error: {0}")]
    Gpu(String),
}

#[derive(Debug, Clone)]
enum MenuAction {
    Align(crate::scene_controls::Alignment),
    CopyEntities,
    PasteEntities,
    Exit,
    NewProject,
    OpenProject,
    SaveProject,
    SaveProjectAs,
    SaveScene,
    LoadScene,
    Undo,
    Redo,
    ExportProject,
    PackageProject,
    OpenDocs,
    About,
    FocusPanel(Tab),
    ResetLayout,
}

pub struct EditorApp {
    gpu: Option<GpuState>,
    egui_winit: egui_winit::State,
    dock_state: egui_dock::DockState<Tab>,
    shell: crate::editor_shell::EditorShell,
    world: GameWorld,
    selected_entity: Option<hecs::Entity>,
    rename_input: Option<(String, String)>,
    role_input: Option<(String, String)>,
    sprite_reference_input: Option<(String, SpriteReferenceDraft)>,
    is_playing: bool,
    /// The running game session, present while playing.
    play: Option<PlaySession>,
    /// Lines shown in the console panel.
    console_log: Vec<String>,
    /// Directory of the open project, where the assets live.
    project_root: Option<PathBuf>,
    /// The path typed in the open-project prompt.
    project_path_input: String,
    /// Asset path of each scene entity's texture, keyed by entity id.
    entity_textures: HashMap<String, String>,
    /// Gameplay role of each scene entity, keyed by entity id.
    entity_roles: HashMap<String, String>,
    /// Screen-space rectangle of the scene view panel from the last frame.
    scene_view_rect: Option<egui::Rect>,
    graph: GraphEditorState,
    render_tier: RenderTier,
    show_welcome: bool,
    /// Whether the about window is open.
    show_about: bool,
    /// The history of scene edits, used by undo and redo.
    scenes: SceneWorkspace,
    gameplay_editor: GameplayEditorState,
    tilemap_editor: TilemapEditorState,
    hierarchy_panel: HierarchyPanel,
    anim_editor: AnimationEditorState,
    build_panel: BuildPanel,
    project_hub: ProjectHubState,
    profiler_panel: ProfilerPanel,
    shader_editor: ShaderEditorState,
    debugger_panel: DebuggerPanel,
    sprite_editor: SpriteEditorState,
    vfx_editor: VfxEditorState,
    audio_editor: AudioEditorState,
    physics_editor: PhysicsEditorState,
    ui_layout_editor: UiLayoutEditorState,
    #[cfg(feature = "gamepad")]
    gamepad: Option<kiln_input::GamepadManager>,
    preferences: PreferencesPanel,
    prefab_editor: PrefabEditorPanel,
    prefab_apply_undo: Vec<PrefabApplyHistoryEntry>,
    prefab_apply_redo: Vec<PrefabApplyHistoryEntry>,
    version_control: VersionControlPanel,
    plugin_manager: PluginManagerPanel,
    input_rebind: InputRebindPanel,
    /// Mapping from project entity ID (source_id) to hecs Entity for selection sync.
    entity_id_to_hecs: HashMap<String, hecs::Entity>,
    project_path: Option<PathBuf>,
    project_requests: Vec<ProjectRequest>,
    project_error: Option<String>,
    lifecycle: ProjectLifecycle,
    exit_requested: bool,
    show_save_as: bool,
    save_as_path: String,
    current_project: Option<Project>,
    asset_browser: AssetBrowser,
    /// Filter text for the asset browser.
    asset_filter: String,
    asset_rename: Option<(String, String)>,
    /// Transform gizmo state for visual entity manipulation.
    gizmo: GizmoState,
    transform_edit: Option<SceneTransaction>,
    /// Set by the welcome screen, handled after the UI pass.
    open_project_requested: bool,
    /// Set by the scene toolbar, handled after the UI pass.
    play_toggle_requested: bool,
    /// Set by the scene toolbar, handled after the UI pass.
    scene_save_requested: bool,
    /// Set by the scene toolbar, handled after the UI pass.
    scene_load_requested: bool,
    scene_close_prompt: Option<SceneClosePrompt>,
    pending_recovery: Option<RecoveryPrompt>,
    last_autosave: Instant,
    /// Camera state for the scene view.
    camera: CameraState,
    /// Grid snap settings for the scene editor.
    grid_snap_size: f32,
    /// Whether grid snapping is enabled.
    grid_snap_enabled: bool,
}

#[derive(Clone, Default)]
struct SpriteReferenceDraft {
    texture: String,
    material: String,
    animation_clip: String,
}

/// Camera state for the scene editor viewport.
#[derive(Debug, Clone)]
pub struct CameraState {
    /// Entity to follow (if any).
    target: Option<String>,
    /// Camera position in world space.
    position: [f32; 2],
    /// Camera zoom level.
    zoom: f32,
    /// Camera bounds (min_x, min_y, max_x, max_y). None means no bounds.
    bounds: Option<[f32; 4]>,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            target: None,
            position: [0.0, 0.0],
            zoom: 1.0,
            bounds: None,
        }
    }
}

/// Transform gizmo state for dragging entities in the scene view.
#[derive(Debug, Clone, Default)]
struct GizmoState {
    mode: GizmoMode,
    drag: Option<GizmoDragSession>,
}

#[derive(Debug, Clone)]
struct GizmoDragSession {
    source: String,
    drag: GizmoDrag,
    selected: Vec<(String, Transform)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
enum Tab {
    SceneView,
    GameView,
    Inspector,
    GraphEditor,
    ScriptEditor,
    Assets,
    Console,
    Settings,
    Hierarchy,
    UIDesigner,
    PrefabEditor,
    SceneEditor,
    GameplayEditor,
    TilemapEditor,
    AnimationEditor,
    BuildPanel,
    ProjectHub,
    ProfilerPanel,
    DebuggerPanel,
    VfxEditor,
    AudioEditor,
    PhysicsEditor,
    ShaderEditor,
    UiLayoutEditor,
    Preferences,
    PluginManagerPanel,
    PrefabEditorPanel,
    VersionControl,
    InputRebind,
    SpriteEditor,
}

/// Reopening a panel must not render a second copy with the same widget IDs.
fn open_panel(dock: &mut egui_dock::DockState<Tab>, tab: Tab) {
    if let Some(location) = dock.find_tab(&tab) {
        dock.set_active_tab(location);
    } else {
        dock.add_window(vec![tab]);
    }
}

fn play_input_edges(
    input: &egui::InputState,
    pixels_per_point: f32,
    text_input: bool,
) -> (Vec<String>, Vec<([f32; 2], bool)>) {
    let mut keys = Vec::new();
    let mut points = Vec::new();
    for event in &input.events {
        match event {
            egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } if !text_input => {
                let key = match key {
                    egui::Key::ArrowUp => "ArrowUp".into(),
                    egui::Key::ArrowDown => "ArrowDown".into(),
                    egui::Key::ArrowLeft => "ArrowLeft".into(),
                    egui::Key::ArrowRight => "ArrowRight".into(),
                    egui::Key::Tab if modifiers.shift => "BackTab".into(),
                    _ => format!("{key:?}"),
                };
                keys.push(key);
            }
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                ..
            } => {
                points.push((
                    [pos.x * pixels_per_point, pos.y * pixels_per_point],
                    *pressed,
                ));
            }
            _ => {}
        }
    }
    (keys, points)
}

fn default_dock_layout() -> egui_dock::DockState<Tab> {
    let mut dock = egui_dock::DockState::new(vec![
        Tab::SceneView,
        Tab::GameView,
        Tab::AnimationEditor,
        Tab::ScriptEditor,
    ]);
    let tree = dock.main_surface_mut();
    let [workspace, _] = tree.split_below(
        egui_dock::NodeIndex::root(),
        0.75,
        vec![Tab::Assets, Tab::Console, Tab::ProfilerPanel],
    );
    let [center, _] = tree.split_left(workspace, 0.167, vec![Tab::Hierarchy]);
    tree.split_right(center, 0.75, vec![Tab::Inspector]);
    dock
}
struct GpuState {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,

    renderer: kiln_render::Renderer,
    egui_renderer: egui_wgpu::Renderer,
    /// Sprite batch renderer for the scene view. Draws scene entities using the
    /// same GPU pipeline as the standalone player.
    scene_view_sprite_renderer: SpriteRenderer,
    /// Sprite batch renderer for the screen-space overlay drawn over the scene
    /// view (the HUD).
    scene_view_overlay_renderer: SpriteRenderer,
    /// Textures of the open project, uploaded to the scene view renderer.
    scene_textures: SceneTextures,
    ui_fonts: kiln_ui::authored::UiFonts,
    ui_images: kiln_ui::authored::UiImages,
    /// Post-processing framebuffer for the scene view (separate from main renderer).
    scene_view_post_framebuffer: Option<PostFramebuffer>,
    /// Post-processing pipeline for the scene view.
    scene_view_post_pipeline: Option<PostPipeline>,
}

/// UI designer state for the visual UI editor.
/// Gameplay editor state for dialogue, quests, and data tables.
struct GameplayEditorState {
    dialogues: HashMap<String, Dialogue>,
    quests: HashMap<String, Quest>,
    data_tables: HashMap<String, DataTable>,
    selected_dialogue: Option<String>,
    selected_quest: Option<String>,
    selected_table: Option<String>,
}

impl GameplayEditorState {
    fn new() -> Self {
        Self {
            dialogues: HashMap::new(),
            quests: HashMap::new(),
            data_tables: HashMap::new(),
            selected_dialogue: None,
            selected_quest: None,
            selected_table: None,
        }
    }

    fn add_dialogue(&mut self, dialogue: Dialogue) {
        self.dialogues.insert(dialogue.id.clone(), dialogue);
    }

    fn add_quest(&mut self, quest: Quest) {
        self.quests.insert(quest.id.clone(), quest);
    }

    fn add_data_table(&mut self, table: DataTable) {
        self.data_tables.insert(table.id.clone(), table);
    }
}

/// Start a game session for a project.
///
/// The scene's script is read from the project directory, compiled and
/// paired with a world holding the scene. The player and the editor run the
/// same session, so a project behaves the same in both.
fn start_play_session(
    project: &Project,
    scene_id: &str,
    root: &Path,
    textures: &SceneTextures,
) -> Result<(kiln_runtime::SliceSession, String, GameWorld), String> {
    let mut slice = kiln_runtime::SliceSession::with_scene_sources(project, scene_id, |path| {
        std::fs::read_to_string(root.join(path)).map_err(|error| error.to_string())
    })?;

    #[cfg(feature = "audio")]
    for error in slice.host_mut().configure_audio(project, |path| {
        std::fs::read(root.join(path)).map_err(|error| error.to_string())
    }) {
        log::error!("{error}");
    }
    slice.host_mut().set_save_dir(&root.join(".kiln-save"));
    let (world, _spawned) = spawn_editor_scene(project, scene_id, textures);
    Ok((slice, scene_id.to_owned(), world))
}

/// Prepare a restart without mutating the running session or authored document.
fn prepare_play_restart(
    project: &Project,
    scene_id: &str,
    root: &Path,
    textures: &SceneTextures,
) -> Result<(PlaySession, GameWorld), String> {
    let (slice, scene_id, world) = start_play_session(project, scene_id, root, textures)?;
    let mut camera_controller = kiln_runtime::camera::CameraController::default();
    let settings = project.cameras.get(&scene_id).cloned().unwrap_or_default();
    let game_camera = camera_controller.update(
        &settings,
        &world,
        [project.window.width as f32, project.window.height as f32],
        0.0,
    )?;
    Ok((
        PlaySession {
            slice,
            scene_id,
            error: None,
            clock: kiln_runtime::play_clock::PlayClock::default(),
            last_tick: Instant::now(),
            camera_controller,
            game_camera,
        },
        world,
    ))
}

/// Build the scene data of a world.
///
/// The source id keeps the entity's identity, so the roles and textures of
/// the scene survive a save.
pub fn scene_from_world(
    world: &GameWorld,
    entity_textures: &HashMap<String, String>,
    entity_roles: &HashMap<String, String>,
    project: Option<&Project>,
) -> Scene {
    crate::scene_document::snapshot(world, entity_textures, entity_roles, project)
}

/// Spawn a project scene into a fresh world for the editor.
///
/// The sprites are bound to the textures that were uploaded for the project,
/// so the editor's scene view shows the same art as the player. Tilemaps are
/// spawned with the editor's texture resolver.
fn spawn_editor_scene(
    project: &Project,
    scene_id: &str,
    textures: &SceneTextures,
) -> (GameWorld, Vec<kiln_runtime::SpawnedEntity>) {
    let mut world = GameWorld::new();
    let mut make_sprite =
        |_entity: &kiln_core::project::Entity, color: [f32; 4], texture: Option<&str>| {
            // A sprite is as big as its texture, like in the player.
            match texture.and_then(|path| textures.get(path)) {
                Some(tex) => Sprite::new(color[0], color[1], color[2], color[3])
                    .with_texture(tex.id)
                    .with_size(tex.width as f32, tex.height as f32),
                None => Sprite::new(color[0], color[1], color[2], color[3])
                    .with_size(DEFAULT_SPRITE_SIZE[0], DEFAULT_SPRITE_SIZE[1]),
            }
        };
    let scene = project
        .scenes
        .get(scene_id)
        .ok_or_else(|| format!("Scene '{scene_id}' not found"))
        .ok();
    let spawned = kiln_runtime::spawn_scene(&mut world, project, scene_id, &mut make_sprite);
    if let Some(scene) = scene {
        crate::editing::attach_prefab_instances(&mut world, scene);
        let mut resolve = |tileset_id: &str| textures.get(tileset_id).map(|tex| tex.id);
        kiln_runtime::spawn_tilemaps(
            &mut world,
            project,
            scene,
            kiln_core::SceneOffset::default(),
            &mut resolve,
        );
    }
    (world, spawned)
}

impl EditorApp {
    pub fn new(event_loop: &EventLoop<()>) -> Result<Self, EditorError> {
        let egui_ctx = egui::Context::default();

        crate::editor_shell::apply_theme(&egui_ctx);

        let egui_winit = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            event_loop,
            None,
            None,
            None,
        );
        let dock_state = default_dock_layout();

        let mut world = GameWorld::new();

        // Create demo scene with a few entities
        for i in 0..5 {
            let x = (i as f32) * 100.0 + 50.0;
            let y = 200.0;
            let r = (i as f32) / 4.0;
            world.spawn((
                Transform::new(x, y),
                Sprite::new(r, 0.5, 0.6, 1.0).with_size(64.0, 64.0),
            ));
        }

        Ok(Self {
            gpu: None,
            egui_winit,
            dock_state,
            shell: crate::editor_shell::EditorShell::default(),
            world,
            selected_entity: None,
            rename_input: None,
            role_input: None,
            sprite_reference_input: None,
            is_playing: false,
            play: None,
            console_log: Vec::new(),
            project_root: None,
            project_path_input: "kiln.toml".to_string(),
            entity_textures: HashMap::new(),
            entity_roles: HashMap::new(),
            scene_view_rect: None,
            graph: GraphEditorState::new(),
            render_tier: RenderTier::default(),
            show_welcome: true,
            show_about: false,

            scenes: SceneWorkspace::default(),
            gameplay_editor: GameplayEditorState::new(),
            tilemap_editor: TilemapEditorState::new(),
            hierarchy_panel: HierarchyPanel::new(),
            anim_editor: AnimationEditorState::new(),
            build_panel: BuildPanel::new(),
            project_hub: ProjectHubState::new(),
            profiler_panel: ProfilerPanel::new(),
            shader_editor: ShaderEditorState::new(),
            debugger_panel: DebuggerPanel::new(),
            sprite_editor: SpriteEditorState::new(),
            vfx_editor: VfxEditorState::new(),
            audio_editor: AudioEditorState::new(),
            physics_editor: PhysicsEditorState::new(),
            ui_layout_editor: UiLayoutEditorState::new(),
            #[cfg(feature = "gamepad")]
            gamepad: kiln_input::GamepadManager::new().ok(),
            preferences: PreferencesPanel::new(),
            prefab_editor: PrefabEditorPanel::new(),
            prefab_apply_undo: Vec::new(),
            prefab_apply_redo: Vec::new(),
            version_control: VersionControlPanel::new(),
            plugin_manager: PluginManagerPanel::new(),
            input_rebind: InputRebindPanel::new(),
            entity_id_to_hecs: HashMap::new(),
            project_path: None,
            project_requests: Vec::new(),
            project_error: None,
            lifecycle: ProjectLifecycle::default(),
            exit_requested: false,
            show_save_as: false,
            save_as_path: String::new(),
            current_project: None,
            asset_browser: AssetBrowser::new(),
            asset_filter: String::new(),
            asset_rename: None,
            camera: CameraState::default(),
            grid_snap_size: 32.0,
            grid_snap_enabled: false,
            open_project_requested: false,
            play_toggle_requested: false,
            scene_save_requested: false,
            scene_load_requested: false,
            scene_close_prompt: None,
            pending_recovery: None,
            last_autosave: Instant::now(),
            gizmo: GizmoState::default(),
            transform_edit: None,
        })
    }

    async fn init_gpu(&mut self, window: Arc<Window>) {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::util::backend_bits_from_env().unwrap_or(wgpu::Backends::all()),
            ..Default::default()
        });
        let surface: wgpu::Surface<'static> = instance
            .create_surface(window.clone())
            .expect("create surface");

        let renderer =
            kiln_render::Renderer::new(&instance, &surface, size.width, size.height).await;

        // Capture auto-selected tier
        self.render_tier = renderer.tier();

        // Create sprite and egui renderers while borrowing `renderer`,
        // then move `renderer` into GpuState once borrows end.
        let (scene_view_sprite_renderer, scene_view_overlay_renderer, egui_renderer) = {
            let device = renderer.device();
            let queue = renderer.queue();
            let format = renderer.format();
            let sr = SpriteRenderer::new(device, queue, renderer.scene_format());
            let overlay = SpriteRenderer::new(device, queue, format);
            let er = egui_wgpu::Renderer::new(device, format, None, 1, false);
            (sr, overlay, er)
        };
        scene_view_sprite_renderer.upload_quad(renderer.queue());
        scene_view_overlay_renderer.upload_quad(renderer.queue());

        // Create post-processing framebuffer and pipeline for the scene view.
        // Only create them if the tier supports post-processing (not Low).
        let (scene_view_post_framebuffer, scene_view_post_pipeline) = if renderer.tier()
            != RenderTier::Low
        {
            let _config = PostConfig::for_tier(renderer.tier());
            let fb =
                PostFramebuffer::new(renderer.device(), size.width, size.height, renderer.tier());
            let pipe = PostPipeline::new(renderer.device(), renderer.tier(), renderer.format());
            (Some(fb), Some(pipe))
        } else {
            (None, None)
        };

        self.gpu = Some(GpuState {
            window,
            surface,
            renderer,
            egui_renderer,
            scene_view_sprite_renderer,
            scene_view_overlay_renderer,
            scene_textures: SceneTextures::default(),
            ui_fonts: Default::default(),
            ui_images: Default::default(),
            scene_view_post_framebuffer,
            scene_view_post_pipeline,
        });
    }
}

impl winit::application::ApplicationHandler for EditorApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = Arc::new(
            event_loop
                .create_window(
                    winit::window::WindowAttributes::default()
                        .with_title("Kiln Editor - Game Engine")
                        .with_inner_size(winit::dpi::LogicalSize::new(1440u32, 900u32))
                        .with_min_inner_size(winit::dpi::LogicalSize::new(1000u32, 640u32)),
                )
                .expect("window"),
        );
        pollster::block_on(self.init_gpu(window));

        // Auto-reopen last project if enabled and no project is currently open
        if self.project_hub.auto_reopen_last && self.current_project.is_none() {
            if let Some(last_project) = self.project_hub.last_project().cloned() {
                let path = last_project.path.clone();
                if path.exists() {
                    if let Err(e) = self.load_project(path.to_path_buf()) {
                        eprintln!("Failed to auto-reopen last project: {}", e);
                    } else {
                        // Add back to recent projects since we just opened it
                        self.project_hub
                            .add_recent(last_project.path.clone(), last_project.name.clone());
                    }
                }
            }
        }
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        use winit::event::WindowEvent;

        let gpu = self.gpu.as_mut().unwrap();
        let response = self.egui_winit.on_window_event(&gpu.window, &event);
        // egui still receives prompt input; raw gizmo input cannot mutate behind it.
        if self.lifecycle.pending().is_some()
            && matches!(
                event,
                WindowEvent::MouseInput { .. }
                    | WindowEvent::CursorMoved { .. }
                    | WindowEvent::KeyboardInput { .. }
            )
        {
            return;
        }

        #[allow(clippy::collapsible_match)]
        match event {
            WindowEvent::CloseRequested => {
                self.project_requests
                    .push(ProjectRequest::Leave(ProjectAction::Exit));
            }
            WindowEvent::RedrawRequested => self.render_frame(),
            WindowEvent::Resized(size) => {
                if size.width > 0 && size.height > 0 {
                    gpu.renderer.resize(&gpu.surface, size.width, size.height);
                    // Also resize the scene view post framebuffer if it exists.
                    if let Some(fb) = gpu.scene_view_post_framebuffer.as_mut() {
                        fb.resize(
                            gpu.renderer.device(),
                            size.width,
                            size.height,
                            gpu.renderer.tier(),
                        );
                    }
                }
            }
            WindowEvent::Focused(false) => {
                self.shell.collider_gizmo.cancel();
                if let Some(play) = self.play.as_mut() {
                    play.slice.host_mut().reset_ui_input();
                }
                self.finish_transform_edit();
                if let Some(play) = self.play.as_mut() {
                    play.clock.set_paused(true);
                }
            }
            _ => {}
        }

        // Input capture owns keys already delivered to egui; do not change tools.
        if self.input_rebind.is_capturing() && matches!(event, WindowEvent::KeyboardInput { .. }) {
            return;
        }
        // Gizmo mode keyboard shortcuts (W/E/R like Unity)
        if let WindowEvent::KeyboardInput {
            event:
                KeyEvent {
                    logical_key: key,
                    state: ElementState::Pressed,
                    ..
                },
            ..
        } = event
        {
            if key == Key::Named(NamedKey::Escape)
                && self.shell.edit_colliders
                && !self.shell.quick_actions.open
                && !self.shell.collider_gizmo.cancel()
            {
                self.shell.edit_colliders = false;
            }
            if key == Key::Named(NamedKey::Escape)
                && self.transform_edit.is_some()
                && !self.shell.quick_actions.open
            {
                self.project_requests.push(ProjectRequest::CancelTransform);
            }
            if !response.consumed && !self.shell.quick_actions.open {
                match key {
                    Key::Character(key) if ["q", "w", "e", "r"].contains(&key.as_str()) => {
                        self.shell.edit_colliders = false;
                        self.shell.collider_gizmo.cancel();
                        self.finish_transform_edit();
                        self.gizmo.mode = match key.as_str() {
                            "q" => GizmoMode::None,
                            "w" => GizmoMode::Translate,
                            "e" => GizmoMode::Rotate,
                            _ => GizmoMode::Scale,
                        };
                    }
                    Key::Named(NamedKey::Escape) if self.transform_edit.is_none() => {
                        self.gizmo.mode = GizmoMode::None
                    }
                    _ => {}
                }
            }
        }

        // Early return if egui handled the event
        #[allow(clippy::needless_return)]
        if response.consumed {
            return;
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.exit_requested {
            event_loop.exit();
            return;
        }
        if let Some(gpu) = &self.gpu {
            gpu.window.request_redraw();
        }
    }
}

struct TabViewer<'a> {
    world: &'a mut GameWorld,
    shell: &'a mut crate::editor_shell::EditorShell,
    selected_entity: &'a mut Option<hecs::Entity>,
    rename_input: &'a mut Option<(String, String)>,
    role_input: &'a mut Option<(String, String)>,
    sprite_reference_input: &'a mut Option<(String, SpriteReferenceDraft)>,
    is_playing: &'a mut bool,
    graph: &'a mut GraphEditorState,
    render_tier: &'a mut RenderTier,
    pass_timings: &'a [PassTiming],
    profiler_supported: bool,
    prefab_editor: &'a mut PrefabEditorPanel,
    gameplay_editor: &'a mut GameplayEditorState,
    asset_browser: &'a mut AssetBrowser,
    tilemap_editor: &'a mut TilemapEditorState,
    hierarchy_panel: &'a mut HierarchyPanel,
    camera_state: &'a mut CameraState,
    current_project: &'a mut Option<Project>,
    project_requests: &'a mut Vec<ProjectRequest>,
    project_blocked: bool,
    authoring_flags: &'a HashMap<String, crate::scene_controls::Flags>,
    /// The running game session, drawn over the scene view.
    play: Option<&'a mut PlaySession>,
    /// The history of scene edits, used by undo and redo.
    scenes: &'a mut SceneWorkspace,
    /// Asset path of each scene entity's texture, keyed by entity id.
    entity_textures: &'a HashMap<String, String>,
    /// Gameplay role of each scene entity, keyed by entity id.
    entity_roles: &'a HashMap<String, String>,
    /// Lines shown in the console panel.
    console_log: &'a mut Vec<String>,
    /// Screen-space rectangle of the scene view panel, set by the panel each
    /// frame so the render loop can draw the scene into it.
    scene_view_rect: &'a mut Option<egui::Rect>,
    /// Transform gizmo state for visual entity manipulation.
    gizmo: &'a mut GizmoState,
    transform_edit: &'a mut Option<SceneTransaction>,
    scene_camera: &'a kiln_render::camera::Camera,
    scene_world_size: (f32, f32),
    /// Mapping from project entity ID (source_id) to hecs Entity for selection sync.
    entity_id_to_hecs: &'a mut HashMap<String, hecs::Entity>,
    /// Whether grid snapping is enabled.
    grid_snap_enabled: &'a mut bool,
    /// Audio editor state.
    audio_editor: &'a mut AudioEditorState,
    /// Filter text for the asset browser.
    asset_filter: &'a mut String,
    /// Pending source and destination paths in the asset move dialog.
    asset_rename: &'a mut Option<(String, String)>,
    /// Project hub state.
    project_hub: &'a mut ProjectHubState,
    /// Profiler panel state.
    profiler_panel: &'a mut ProfilerPanel,
    /// VFX editor state.
    vfx_editor: &'a mut VfxEditorState,
    /// Version control panel state.
    version_control: &'a mut VersionControlPanel,
    /// UI layout editor state.
    ui_layout_editor: &'a mut UiLayoutEditorState,
    /// Sprite editor state.
    sprite_editor: &'a mut SpriteEditorState,
    /// Shader editor state.
    shader_editor: &'a mut ShaderEditorState,
    /// The current project, if any.
    /// Preferences panel state.
    preferences: &'a mut PreferencesPanel,
    /// Plugin manager panel state.
    plugin_manager: &'a mut PluginManagerPanel,
    /// Physics editor state.
    physics_editor: &'a mut PhysicsEditorState,
    /// Input rebinding panel state.
    input_rebind: &'a mut InputRebindPanel,
    /// Grid snap size for the scene editor.
    grid_snap_size: &'a mut f32,
    /// GPU state, if initialized.
    gpu: &'a GpuState,
    /// Debugger panel state.
    debugger_panel: &'a mut DebuggerPanel,
    /// Build panel state.
    build_panel: &'a mut BuildPanel,
    /// Animation editor state.
    anim_editor: &'a mut AnimationEditorState,
}

#[cfg(test)]
mod play_tests;
