use bevy::prelude::*;

pub mod agents;
pub mod tournament;

#[allow(dead_code)]
pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, _app: &mut App) {}
}
