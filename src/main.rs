use bevy::prelude::*;
use bevy::render::settings::{Backends, WgpuSettings};
use bevy::render::RenderPlugin;
use bevy::window::{PrimaryWindow, WindowResolution};
use tracing::{info, instrument};
use tracing_subscriber::EnvFilter;

fn main() {
    force_wayland_backend();
    init_tracing();

    let render_plugin = RenderPlugin {
        render_creation: WgpuSettings {
            backends: Some(Backends::all()),
            ..Default::default()
        }
        .into(),
        ..Default::default()
    };

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.06, 0.07, 0.1)))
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
                .set(render_plugin)
                .disable::<bevy::log::LogPlugin>(),
        )
        .add_systems(Startup, (setup_camera, log_startup))
        .run();
}

fn force_wayland_backend() {
    // Safety: setting a process env var before any windowing init is safe here.
    unsafe {
        std::env::set_var("WINIT_UNIX_BACKEND", "wayland");
    }
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,bevy_render=info,wgpu=info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .init();

    info!(backend = "wayland", "forcing winit unix backend");
}

#[instrument(skip_all)]
fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
    info!("2D camera initialized");
}

#[instrument(skip_all)]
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
    info!(backends = ?Backends::all(), "wgpu backends configured");
    info!("rendering context initialized via Bevy + wgpu + winit");
}
