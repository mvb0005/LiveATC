use serde::{Deserialize, Serialize};
use std::fs;

/// All input for a single frame — decoupled from Macroquad so it can be
/// constructed in unit tests or loaded from a replay file.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InputState {
    pub mouse_pos: (f32, f32),
    pub wheel_delta: f32,
    pub left_mouse_down: bool,
    pub key_r: bool,
    pub key_f12: bool,
}

/// Load a replay sequence from a JSON file (array of InputState).
pub fn load_replay(path: &str) -> Vec<InputState> {
    let data = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("Failed to read replay file '{}': {}", path, e));
    serde_json::from_str(&data)
        .unwrap_or_else(|e| panic!("Failed to parse replay file '{}': {}", path, e))
}
