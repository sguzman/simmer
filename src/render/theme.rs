#![allow(dead_code)]

#[derive(Debug, Clone)]
pub struct ThemePalette {
    pub background: [f32; 3],
    pub accent: [f32; 3],
}

impl Default for ThemePalette {
    fn default() -> Self {
        Self {
            background: [0.06, 0.07, 0.1],
            accent: [0.9, 0.35, 0.2],
        }
    }
}
