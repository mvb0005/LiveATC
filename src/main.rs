mod airports;
mod radar;
mod game;
mod input;

use macroquad::prelude::*;
use game::{GameState, sample_data};
use input::{InputState, load_replay};

const SCREENSHOT_DIR: &str = "screenshots";

fn save_screenshot(filename: &str) {
    let dir = std::path::Path::new(SCREENSHOT_DIR);
    if let Err(e) = std::fs::create_dir_all(dir) {
        eprintln!("Failed to create screenshot dir '{}': {}", SCREENSHOT_DIR, e);
        return;
    }

    let path = dir.join(filename);
    let screen = get_screen_data();
    match image::RgbaImage::from_raw(screen.width as u32, screen.height as u32, screen.bytes) {
        Some(img) => {
            // OpenGL framebuffer is bottom-to-top; flip vertically for correct PNG orientation
            let img = image::imageops::flip_vertical(&img);
            if let Err(e) = img.save(&path) {
                eprintln!("Failed to save screenshot to '{}': {}", path.display(), e);
            } else {
                println!("Screenshot saved: {}", path.display());
            }
        }
        None => eprintln!("Failed to build image from screen data"),
    }
}

fn screenshot_filename() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    format!("screenshot_{}.png", ts)
}

fn gather_input() -> InputState {
    InputState {
        mouse_pos: mouse_position(),
        wheel_delta: mouse_wheel().1,
        left_mouse_down: is_mouse_button_down(MouseButton::Left),
        key_r: is_key_pressed(KeyCode::R),
        key_f12: is_key_pressed(KeyCode::F12),
    }
}

fn build_game() -> GameState {
    let mut game_state = GameState::new(40.6413, -73.7781, 0.5);
    game_state.add_airport(sample_data::create_jfk());
    game_state.add_sample_data();
    game_state
}

#[macroquad::main("LiveATC")]
async fn main() {
    let args: Vec<String> = std::env::args().collect();

    // --replay <file> [--output <path>]
    if let Some(pos) = args.iter().position(|a| a == "--replay") {
        let replay_file = args.get(pos + 1).expect("--replay requires a file path");
        let output = args.iter().position(|a| a == "--output")
            .and_then(|p| args.get(p + 1))
            .map(|s| s.clone())
            .unwrap_or_else(|| "replay_output.png".to_string());
        // If no explicit --output, the filename lands in SCREENSHOT_DIR like manual shots

        let frames = load_replay(replay_file);
        let mut game_state = build_game();

        println!("Replaying {} frames from '{}'...", frames.len(), replay_file);

        for input in &frames {
            clear_background(Color::new(0.1, 0.1, 0.1, 1.0));
            game_state.update(input, screen_width(), screen_height());
            game_state.render(screen_width(), screen_height());
            next_frame().await;
        }

        // Render final frame, capture before presenting (get_screen_data reads
        // the current back buffer — must be called before next_frame swaps it)
        clear_background(Color::new(0.1, 0.1, 0.1, 1.0));
        game_state.render(screen_width(), screen_height());
        save_screenshot(&output);
        next_frame().await;
        std::process::exit(0);
    }

    // Normal interactive mode
    let mut game_state = build_game();

    loop {
        let input = gather_input();

        clear_background(Color::new(0.1, 0.1, 0.1, 1.0));
        game_state.update(&input, screen_width(), screen_height());
        game_state.render(screen_width(), screen_height());

        if input.key_f12 {
            save_screenshot(&screenshot_filename());
        }

        next_frame().await;
    }
}
