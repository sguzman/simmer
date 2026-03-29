use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use tracing::info;

use crate::app::settings::AppSettings;
use crate::core::logging::init_tracing;
pub mod settings;

use crate::render;
use crate::sim::SimPlugin;
use crate::ui::UiPlugin;
use crate::audio::AudioPlugin;
use crate::export::ExportPlugin;
use crate::scenario::ScenarioPlugin;
use crate::ai::AiPlugin;

pub fn build_app() -> App {
    configure_environment();
    init_tracing();
    let settings = AppSettings::from_env();

    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.06, 0.07, 0.1)))
        .insert_resource(settings.clone())
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(settings.to_window()),
                    ..Default::default()
                })
                .set(render::render_plugin(&settings))
                .disable::<bevy::log::LogPlugin>(),
        )
        .add_plugins((
            SimPlugin,
            UiPlugin,
            AudioPlugin,
            ExportPlugin,
            ScenarioPlugin,
            AiPlugin,
        ))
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
