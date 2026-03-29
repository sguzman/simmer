#![allow(dead_code)]

use bevy::prelude::*;

#[derive(Debug, Clone)]
pub enum SimEventKind {
    Tick,
}

#[derive(Debug, Clone)]
pub struct SimEvent {
    pub kind: SimEventKind,
    pub tick: u64,
}

#[derive(Resource, Default)]
pub struct EventBus {
    events: Vec<SimEvent>,
}

impl EventBus {
    pub fn push(&mut self, event: SimEvent) {
        self.events.push(event);
    }

    pub fn drain(&mut self) -> impl Iterator<Item = SimEvent> + '_ {
        self.events.drain(..)
    }
}
