//! Dock dispatch and labels; widget bodies live in focused sibling modules.
use super::*;
mod animation;
mod gameplay;
mod inspector;
mod project;
mod scene;
mod scripting;
mod tools;
impl<'a> egui_dock::TabViewer for TabViewer<'a> {
    type Tab = Tab;

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Self::Tab) {
        if self.project_blocked {
            ui.disable();
        }
        match tab {
            Tab::SceneView | Tab::GameView => self.panel_scene_view(ui, tab),
            Tab::Inspector => self.panel_inspector(ui),
            Tab::GraphEditor => self.panel_graph_editor(ui),
            Tab::Assets => self.panel_assets(ui),
            Tab::Console => self.panel_console(ui),
            Tab::Settings => self.panel_settings(ui),
            Tab::UIDesigner | Tab::UiLayoutEditor => self.panel_ui_designer(ui),
            Tab::PrefabEditor | Tab::PrefabEditorPanel => self.panel_prefab_editor(ui),
            Tab::SceneEditor => self.panel_scene_editor(ui),
            Tab::GameplayEditor => self.panel_gameplay_editor(ui),
            Tab::TilemapEditor => self.panel_tilemap_editor(ui),
            Tab::AnimationEditor => self.panel_animation_editor(ui),
            Tab::BuildPanel => self.panel_build_panel(ui),
            Tab::ProjectHub => self.panel_project_hub(ui),
            Tab::ProfilerPanel => self.panel_profiler_panel(ui),
            Tab::DebuggerPanel => self.panel_debugger_panel(ui),
            Tab::VfxEditor => self.panel_vfx_editor(ui),
            Tab::AudioEditor => self.panel_audio_editor(ui),
            Tab::PhysicsEditor => self.panel_physics_editor(ui),
            Tab::ScriptEditor => self.panel_script_editor(ui),
            Tab::ShaderEditor => self.panel_shader_editor(ui),
            Tab::Preferences => self.panel_preferences(ui),
            Tab::PluginManagerPanel => self.panel_plugin_manager_panel(ui),
            Tab::VersionControl => self.panel_version_control(ui),
            Tab::InputRebind => self.panel_input_rebind(ui),
            Tab::SpriteEditor => self.panel_sprite_editor(ui),
            Tab::Hierarchy => self.panel_hierarchy(ui),
        }
    }

    fn clear_background(&self, tab: &Self::Tab) -> bool {
        !matches!(tab, Tab::SceneView | Tab::GameView)
    }

    fn scroll_bars(&self, tab: &Self::Tab) -> [bool; 2] {
        [!matches!(tab, Tab::SceneView | Tab::GameView); 2]
    }

    fn title(&mut self, tab: &mut Self::Tab) -> egui::WidgetText {
        match tab {
            Tab::SceneView => "Scene".into(),
            Tab::GameView => "Game".into(),
            Tab::Inspector => "Inspector".into(),
            Tab::GraphEditor => "Graph Editor".into(),
            Tab::ScriptEditor => if self.shell.script_editor.dirty() {
                "Script Editor •"
            } else {
                "Script Editor"
            }
            .into(),
            Tab::Assets => "Assets".into(),
            Tab::Console => "Console".into(),
            Tab::Settings => "Settings".into(),
            Tab::UIDesigner => "UI Designer".into(),
            Tab::PrefabEditor | Tab::PrefabEditorPanel => "Prefab Editor".into(),
            Tab::SceneEditor => "Scene Editor".into(),
            Tab::GameplayEditor => "Gameplay Editor".into(),
            Tab::TilemapEditor => "Tilemap Editor".into(),
            Tab::Hierarchy => "Hierarchy".into(),
            Tab::AnimationEditor => "Animation Editor".into(),
            Tab::BuildPanel => "Build / Export".into(),
            Tab::ProjectHub => "Project Hub".into(),
            Tab::ProfilerPanel => "Profiler".into(),
            Tab::DebuggerPanel => "Debugger".into(),
            Tab::VfxEditor => "VFX Editor".into(),
            Tab::AudioEditor => "Audio Editor".into(),
            Tab::PhysicsEditor => "Physics Editor".into(),
            Tab::ShaderEditor => "Shader Editor".into(),
            Tab::UiLayoutEditor => "UI Layout Editor".into(),
            Tab::Preferences => "Preferences".into(),
            Tab::PluginManagerPanel => "Plugin Manager".into(),
            Tab::VersionControl => "Version Control".into(),
            Tab::InputRebind => "Input Rebinding".into(),
            Tab::SpriteEditor => "Sprite Editor".into(),
        }
    }
}
