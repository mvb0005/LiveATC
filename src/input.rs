use serde::{Deserialize, Serialize};
use std::fs;

/// All input for a single frame — decoupled from Macroquad so it can be
/// constructed in unit tests or loaded from a replay file.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InputState {
    pub key_f12: bool,
    #[serde(default)]
    pub key_enter: bool,
    #[serde(default)]
    pub key_backspace: bool,
    #[serde(default)]
    pub key_escape: bool,
    #[serde(default)]
    pub mouse_pos: (f32, f32),
    #[serde(default)]
    pub mouse_clicked: bool,
    /// Characters typed this frame (for command input)
    #[serde(default)]
    pub chars_pressed: Vec<char>,
    /// If set, save a screenshot with this name after rendering this frame.
    #[serde(default)]
    pub screenshot: Option<String>,
}

/// Load a replay sequence from a JSON file (array of InputState).
pub fn load_replay(path: &str) -> Vec<InputState> {
    let data = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("Failed to read replay file '{}': {}", path, e));
    serde_json::from_str(&data)
        .unwrap_or_else(|e| panic!("Failed to parse replay file '{}': {}", path, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_input_state() {
        let input = InputState::default();
        assert!(!input.key_f12);
        assert!(!input.mouse_clicked);
        assert!(input.chars_pressed.is_empty());
        assert!(input.screenshot.is_none());
    }

    #[test]
    fn test_replay_deserialize_partial_fields() {
        // Fields added after initial replay files were recorded should default gracefully
        let json = r#"[{"key_f12": false, "screenshot": null}]"#;
        let frames: Vec<InputState> = serde_json::from_str(json).unwrap();
        assert_eq!(frames.len(), 1);
        assert!(!frames[0].mouse_clicked);
        assert!(frames[0].chars_pressed.is_empty());
    }
}
