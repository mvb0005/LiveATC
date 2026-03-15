mod adsb;
mod airports;
mod camera;
mod colors;
mod game;
mod input;
mod radar;

use macroquad::prelude::*;
use game::{GameState, sample_data};
use input::{InputState, load_replay};

const SCREENSHOT_DIR: &str = "screenshots";

fn git_branch() -> String {
    std::fs::read_to_string(".git/HEAD")
        .ok()
        .and_then(|s| s.trim().strip_prefix("ref: refs/heads/").map(|b| b.replace('/', "-")))
        .unwrap_or_else(|| "unknown".to_string())
}

fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let s = secs % 60;
    let m = (secs / 60) % 60;
    let h = (secs / 3600) % 24;
    let days = secs / 86400;
    let z = days + 719468;
    let era = z / 146097;
    let doe = z % 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mo <= 2 { y + 1 } else { y };
    format!("{:04}{:02}{:02}_{:02}{:02}{:02}", y, mo, d, h, m, s)
}

/// Save two files: a named reference copy and a permanent timestamped+branch record.
fn save_screenshot(named: &str) {
    let dir = std::path::Path::new(SCREENSHOT_DIR);
    if let Err(e) = std::fs::create_dir_all(dir) {
        eprintln!("Failed to create screenshot dir: {}", e);
        return;
    }

    let screen = get_screen_data();
    let img = match image::RgbaImage::from_raw(screen.width as u32, screen.height as u32, screen.bytes) {
        Some(i) => image::imageops::flip_vertical(&i),
        None => { eprintln!("Failed to build image from screen data"); return; }
    };

    for path in [dir.join(named), dir.join(format!("{}_{}.png", timestamp(), git_branch()))] {
        if let Err(e) = img.save(&path) {
            eprintln!("Failed to save {}: {}", path.display(), e);
        } else {
            println!("Screenshot saved: {}", path.display());
        }
    }
}

fn screenshot_filename() -> String {
    format!("screenshot_{}.png", timestamp())
}

fn gather_input() -> InputState {
    let mut chars_pressed = Vec::new();
    while let Some(ch) = get_char_pressed() {
        chars_pressed.push(ch);
    }
    InputState {
        key_f12:       is_key_pressed(KeyCode::F12),
        key_enter:     is_key_pressed(KeyCode::Enter),
        key_backspace: is_key_pressed(KeyCode::Backspace),
        key_escape:    is_key_pressed(KeyCode::Escape),
        mouse_pos:     mouse_position(),
        mouse_clicked: is_mouse_button_pressed(MouseButton::Left),
        chars_pressed,
        screenshot:    None,
    }
}

const CENTER_LAT: f64 = 40.6413; // JFK
const CENTER_LON: f64 = -73.7781;
const ADSB_RANGE_NM: u32 = 40;

fn build_game(live: bool) -> GameState {
    let mut g = GameState::new(CENTER_LAT, CENTER_LON);
    g.add_airport(sample_data::jfk());
    g.waypoints = sample_data::sample_waypoints();
    if live {
        g.adsb_rx = Some(adsb::spawn_poller(CENTER_LAT, CENTER_LON, ADSB_RANGE_NM));
    } else {
        for ac in sample_data::sample_aircraft() {
            g.aircraft.insert(ac.icao.clone(), ac);
        }
    }
    g
}

#[macroquad::main("LiveATC")]
async fn main() {
    let args: Vec<String> = std::env::args().collect();

    if let Some(pos) = args.iter().position(|a| a == "--replay") {
        let replay_file = args.get(pos + 1).expect("--replay requires a file path");
        let fallback_output = args.iter().position(|a| a == "--output")
            .and_then(|p| args.get(p + 1))
            .cloned()
            .unwrap_or_else(|| "replay_output.png".to_string());

        let frames = load_replay(replay_file);
        let mut game = build_game(false); // replay uses sample data

        println!("Replaying {} frames from '{}'...", frames.len(), replay_file);

        for (i, input) in frames.iter().enumerate() {
            clear_background(colors::BG);
            game.update(input, screen_width(), screen_height(), get_frame_time());
            game.render(screen_width(), screen_height());

            if let Some(name) = &input.screenshot {
                save_screenshot(name);
            } else if i == frames.len() - 1 && frames.iter().all(|f| f.screenshot.is_none()) {
                save_screenshot(&fallback_output);
            }

            next_frame().await;
        }

        std::process::exit(0);
    }

    // Normal interactive mode — live ADS-B feed
    let mut game = build_game(true);

    loop {
        let input = gather_input();

        clear_background(colors::BG);
        game.update(&input, screen_width(), screen_height(), get_frame_time());
        game.render(screen_width(), screen_height());

        if input.key_f12 {
            save_screenshot(&screenshot_filename());
        }

        next_frame().await;
    }
}
