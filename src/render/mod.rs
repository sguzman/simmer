use bevy::render::RenderPlugin;

pub mod camera;
pub mod fx;
pub mod theme;

use crate::app::settings::AppSettings;

pub fn render_plugin(settings: &AppSettings) -> RenderPlugin {
    RenderPlugin {
        render_creation: settings.to_wgpu_settings().into(),
        ..Default::default()
    }
}

pub use camera::setup_camera;
