use bevy::prelude::*;

pub mod loader;
pub mod schema;

#[allow(dead_code)]
pub struct ScenarioPlugin;

impl Plugin for ScenarioPlugin {
    fn build(&self, _app: &mut App) {}
}
