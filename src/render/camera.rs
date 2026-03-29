use bevy::prelude::*;
use tracing::{info, instrument};

#[instrument(skip_all)]
pub fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
    info!("2D camera initialized");
}
