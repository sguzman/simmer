use bevy::prelude::*;
use tracing::instrument;

use crate::core::events::{EventBus, SimEvent, SimEventKind};
use crate::sim::world::WorldState;

#[instrument(skip_all)]
pub fn sim_tick(mut world: ResMut<WorldState>, mut events: ResMut<EventBus>) {
    world.tick += 1;
    events.push(SimEvent {
        kind: SimEventKind::Tick,
        tick: world.tick,
    });
}
