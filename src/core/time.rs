#![allow(dead_code)]

use bevy::prelude::*;

#[derive(Resource, Debug, Clone)]
pub struct FixedTimestep {
    pub seconds: f32,
}

impl Default for FixedTimestep {
    fn default() -> Self {
        Self { seconds: 1.0 / 60.0 }
    }
}
