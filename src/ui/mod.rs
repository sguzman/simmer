use bevy::prelude::*;

pub mod director;
pub mod hud;

#[allow(dead_code)]
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, _app: &mut App) {}
}
