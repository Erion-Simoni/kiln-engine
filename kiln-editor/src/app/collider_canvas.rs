//! Scene View integration for preview-only collider gestures.
use super::*;
use crate::collider_gizmo::{Binding, Mapping};
impl TabViewer<'_> {
    pub(super) fn collider_canvas(&mut self, ui: &mut egui::Ui, panel: egui::Rect) {
        if self.editing_locked() || self.project_blocked || self.anim_editor.cutscene.scene_preview
        {
            self.shell.collider_gizmo.cancel();
            return;
        }
        let ppp = ui.ctx().pixels_per_point();
        let viewport = scene_view::camera_viewport(panel, ppp, self.scene_camera);
        let Some(units) = scene_view::units_per_point(viewport, ppp, self.scene_camera) else {
            self.shell.collider_gizmo.cancel();
            return;
        };
        let mapping = Mapping {
            canvas: egui::Rect::from_min_size(
                egui::pos2(viewport.x as f32 / ppp, viewport.y as f32 / ppp),
                egui::vec2(viewport.width as f32 / ppp, viewport.height as f32 / ppp),
            ),
            origin: self.scene_camera.position,
            units,
        };
        let binding = (|| {
            if self.hierarchy_panel.selected_ids.len() != 1 {
                return None;
            }
            let handle = (*self.selected_entity)?;
            let source = self
                .world
                .world_ref()
                .get::<&SourceId>(handle)
                .ok()?
                .0
                .clone();
            let pose = self
                .world
                .world_ref()
                .get::<&kiln_runtime::GlobalTransform>(handle)
                .ok()?
                .0;
            let project = self.current_project.as_ref()?;
            let scene = project.scenes.get(self.scenes.active_id()?)?;
            Binding::new(
                format!("{:?}:{}", self.asset_browser.root(), project.id),
                scene,
                &source,
                pose,
            )
            .ok()
        })();
        if binding.is_none() {
            ui.painter().with_clip_rect(mapping.canvas).text(
                mapping.canvas.left_bottom() + egui::vec2(8.0, -8.0),
                egui::Align2::LEFT_BOTTOM,
                "Select one visible, unlocked collider in the hierarchy.",
                egui::FontId::proportional(11.0),
                egui::Color32::LIGHT_BLUE,
            );
        }
        if let Some(command) = self.shell.collider_gizmo.show(
            ui,
            binding,
            mapping,
            (*self.grid_snap_enabled).then_some(*self.grid_snap_size),
        ) {
            self.project_requests
                .push(ProjectRequest::Component(command));
        }
    }
}
