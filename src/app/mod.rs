use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResolution};
use tracing::info;

use crate::core::logging::init_tracing;
use crate::render;

pub fn build_app() -> App {
    configure_environment();
    init_tracing();

    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.06, 0.07, 0.1)))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Simmer".to_string(),
                        resolution: WindowResolution::new(1280, 720),
                        ..Default::default()
                    }),
                    ..Default::default()
                })
                .set(render::render_plugin())
                .disable::<bevy::log::LogPlugin>(),
        )
        .add_systems(Startup, (render::setup_camera, log_startup));

    app
}

fn configure_environment() {
    force_wayland_backend();
}

fn force_wayland_backend() {
    // Safety: setting a process env var before any windowing init is safe here.
    unsafe {
        std::env::set_var("WINIT_UNIX_BACKEND", "wayland");
    }
}

fn log_startup(windows: Query<&Window, With<PrimaryWindow>>) {
    match windows.single() {
        Ok(window) => {
            info!(
                width = window.resolution.width(),
                height = window.resolution.height(),
                title = %window.title,
                "primary window ready (winit)"
            );
        }
        Err(error) => {
            info!(?error, "primary window not ready yet");
        }
    }
}
