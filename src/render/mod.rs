use bevy::render::settings::{Backends, WgpuSettings};
use bevy::render::RenderPlugin;

pub mod camera;

pub fn render_plugin() -> RenderPlugin {
    RenderPlugin {
        render_creation: WgpuSettings {
            backends: Some(Backends::all()),
            ..Default::default()
        }
        .into(),
        ..Default::default()
    }
}

pub use camera::setup_camera;
