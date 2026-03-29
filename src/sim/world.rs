use bevy::prelude::*;

#[derive(Resource, Default, Debug, Clone)]
pub struct WorldState {
    pub tick: u64,
}
