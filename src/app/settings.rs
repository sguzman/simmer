#![allow(dead_code)]

use bevy::render::settings::{Backends, WgpuSettings};
use bevy::window::{Window, WindowResolution};

use bevy::prelude::Resource;

#[derive(Debug, Clone, Resource)]
pub struct AppSettings {
    pub window: WindowSettings,
    pub render: RenderSettings,
    pub fixed_timestep_seconds: f32,
}

#[derive(Debug, Clone)]
pub struct WindowSettings {
    pub title: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone)]
pub struct RenderSettings {
    pub backends: Backends,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            window: WindowSettings::default(),
            render: RenderSettings::default(),
            fixed_timestep_seconds: 1.0 / 60.0,
        }
    }
}

impl Default for WindowSettings {
    fn default() -> Self {
        Self {
            title: "Simmer".to_string(),
            width: 1280,
            height: 720,
        }
    }
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            backends: Backends::all(),
        }
    }
}

impl AppSettings {
    pub fn from_env() -> Self {
        // Placeholder: will be replaced with config files later.
        Self::default()
    }

    pub fn to_window(&self) -> Window {
        Window {
            title: self.window.title.clone(),
            resolution: WindowResolution::new(self.window.width, self.window.height),
            ..Default::default()
        }
    }

    pub fn to_wgpu_settings(&self) -> WgpuSettings {
        WgpuSettings {
            backends: Some(self.render.backends),
            ..Default::default()
        }
    }
}
