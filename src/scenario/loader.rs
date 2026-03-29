#![allow(dead_code)]

use crate::scenario::schema::ScenarioConfig;

#[derive(Debug)]
pub enum ScenarioLoadError {
    Unsupported,
}

pub fn load_scenario(_path: &str) -> Result<ScenarioConfig, ScenarioLoadError> {
    Err(ScenarioLoadError::Unsupported)
}
