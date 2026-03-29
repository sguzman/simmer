use bevy::prelude::*;

use crate::core::events::EventBus;
use crate::core::time::FixedTimestep;
use crate::sim::systems::sim_tick;
use crate::sim::world::WorldState;

pub mod systems;
pub mod world;

#[allow(dead_code)]
pub struct SimPlugin;

impl Plugin for SimPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(WorldState::default())
            .insert_resource(EventBus::default())
            .insert_resource(FixedTimestep::default())
            .add_systems(Update, sim_tick);
    }
}
