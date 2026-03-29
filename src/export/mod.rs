use bevy::prelude::*;

pub mod capture;
pub mod encode;

#[allow(dead_code)]
pub struct ExportPlugin;

impl Plugin for ExportPlugin {
    fn build(&self, _app: &mut App) {}
}
