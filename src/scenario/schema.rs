#![allow(dead_code)]

#[derive(Debug, Clone)]
pub struct ScenarioConfig {
    pub title: String,
    pub seed: u64,
}

impl Default for ScenarioConfig {
    fn default() -> Self {
        Self {
            title: "Untitled Scenario".to_string(),
            seed: 0,
        }
    }
}
