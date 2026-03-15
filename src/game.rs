use crate::airports::{Airport, Runway, AirportRenderer};
use crate::radar::{RadarDisplay, Waypoint, Aircraft};
use crate::input::InputState;
use macroquad::prelude::*;

pub struct GameState {
    pub airport_renderer: AirportRenderer,
    pub radar_display: RadarDisplay,
    pub current_airport: String,
    last_mouse_pos: Option<(f32, f32)>,
}

impl GameState {
    pub fn new(center_lat: f64, center_lon: f64, scale: f64) -> Self {
        Self {
            airport_renderer: AirportRenderer::new(center_lat, center_lon, scale),
            radar_display: RadarDisplay::new(center_lat, center_lon, scale),
            current_airport: String::new(),
            last_mouse_pos: None,
        }
    }

    pub fn add_airport(&mut self, airport: Airport) {
        self.current_airport = airport.id.clone();
        self.airport_renderer.add_airport(airport);
    }

    pub fn add_sample_data(&mut self) {
        // Waypoints spread ~20-40 NM from JFK center
        let waypoints = vec![
            Waypoint { id: "CAMRN".to_string(), latitude: 40.98, longitude: -73.77, name: "CAMRN".to_string() }, // ~20nm N
            Waypoint { id: "LENDY".to_string(), latitude: 41.18, longitude: -74.18, name: "LENDY".to_string() }, // ~35nm NW
            Waypoint { id: "DIXIE".to_string(), latitude: 40.24, longitude: -74.17, name: "DIXIE".to_string() }, // ~30nm SW
            Waypoint { id: "SHIPP".to_string(), latitude: 40.34, longitude: -73.28, name: "SHIPP".to_string() }, // ~35nm SE
            Waypoint { id: "HAPIE".to_string(), latitude: 40.68, longitude: -73.40, name: "HAPIE".to_string() }, // ~25nm E
        ];

        for waypoint in waypoints {
            self.radar_display.add_waypoint(waypoint);
        }

        // Aircraft spread 10-30 NM from JFK, on realistic approach/departure paths
        let aircraft = vec![
            Aircraft {
                callsign: "ACA123".to_string(),
                latitude: 40.95,  // ~20nm N
                longitude: -73.78,
                heading: 180.0,
                altitude: 110,
                speed: 250,
                target_altitude: Some(30),
                destination: "JFK".to_string(),
            },
            Aircraft {
                callsign: "BAW456".to_string(),
                latitude: 40.38,  // ~20nm SW
                longitude: -74.15,
                heading: 45.0,
                altitude: 80,
                speed: 210,
                target_altitude: None,
                destination: "JFK".to_string(),
            },
            Aircraft {
                callsign: "DLH789".to_string(),
                latitude: 40.64,  // ~15nm E, departing
                longitude: -73.38,
                heading: 90.0,
                altitude: 150,
                speed: 290,
                target_altitude: Some(250),
                destination: "HAPIE".to_string(),
            },
        ];

        for aircraft in aircraft {
            self.radar_display.add_aircraft(aircraft);
        }
    }

    /// Update game state for one frame. All input comes from `input` so this
    /// can be driven by real Macroquad input or a replay sequence.
    pub fn update(&mut self, input: &InputState, screen_w: f32, screen_h: f32) {
        self.radar_display.update_center(screen_w, screen_h);

        if input.wheel_delta != 0.0 {
            self.radar_display.handle_zoom(input.wheel_delta, input.mouse_pos);
        }

        if input.left_mouse_down {
            if let Some(last_pos) = self.last_mouse_pos {
                let delta_x = input.mouse_pos.0 - last_pos.0;
                let delta_y = input.mouse_pos.1 - last_pos.1;
                self.radar_display.handle_pan(delta_x, delta_y);
            }
            self.last_mouse_pos = Some(input.mouse_pos);
        } else {
            self.last_mouse_pos = None;
        }

        if input.key_r {
            self.radar_display.reset_view();
        }
    }

    pub fn render(&self, screen_w: f32, screen_h: f32) {
        self.radar_display.render();
        self.render_airports_with_zoom();
        self.render_scale_indicator(screen_w, screen_h);
    }

    fn render_airports_with_zoom(&self) {
        for airport in self.airport_renderer.airports.values() {
            self.render_airport_with_zoom(airport);
        }
    }

    fn render_airport_with_zoom(&self, airport: &Airport) {
        let (airport_x, airport_y) = self.airport_renderer.lat_lon_to_screen(airport.latitude, airport.longitude);

        let scaled_x = airport_x * self.radar_display.camera_scale + self.radar_display.pan_x;
        let scaled_y = airport_y * self.radar_display.camera_scale + self.radar_display.pan_y;

        draw_circle(scaled_x, scaled_y, 3.0, WHITE);
        draw_text(&airport.name, scaled_x + 5.0, scaled_y - 5.0, 12.0, WHITE);

        for runway in &airport.runways {
            self.render_runway_with_zoom(runway, scaled_x, scaled_y);
        }
    }

    fn render_runway_with_zoom(&self, runway: &Runway, airport_x: f32, airport_y: f32) {
        let runway_length_nm = runway.length / 1852.0;
        let runway_width_nm = runway.width / 1852.0;

        let runway_length_pixels = (runway_length_nm / self.airport_renderer.scale) as f32;
        let runway_width_pixels = (runway_width_nm / self.airport_renderer.scale) as f32;

        let scaled_length = runway_length_pixels * self.radar_display.camera_scale;
        let scaled_width = runway_width_pixels * self.radar_display.camera_scale;

        let heading_rad = runway.heading.to_radians();
        let half_length = scaled_length / 2.0;
        let half_width = scaled_width / 2.0;

        let cos_h = heading_rad.cos() as f32;
        let sin_h = heading_rad.sin() as f32;

        let corners = [
            (airport_x + half_length * cos_h - half_width * sin_h, airport_y + half_length * sin_h + half_width * cos_h),
            (airport_x + half_length * cos_h + half_width * sin_h, airport_y + half_length * sin_h - half_width * cos_h),
            (airport_x - half_length * cos_h + half_width * sin_h, airport_y - half_length * sin_h - half_width * cos_h),
            (airport_x - half_length * cos_h - half_width * sin_h, airport_y - half_length * sin_h + half_width * cos_h),
        ];

        for i in 0..corners.len() {
            let start = corners[i];
            let end = corners[(i + 1) % corners.len()];
            draw_line(start.0, start.1, end.0, end.1, 3.0, WHITE);
        }

        let dash_length = 8.0;
        let start_x = airport_x - half_length * cos_h;
        let start_y = airport_y - half_length * sin_h;
        let end_x = airport_x + half_length * cos_h;
        let end_y = airport_y + half_length * sin_h;

        let total_length = ((end_x - start_x).powi(2) + (end_y - start_y).powi(2)).sqrt();
        let num_dashes = (total_length / (dash_length * 2.0)) as i32;

        for i in 0..num_dashes {
            let t1 = (i as f32 * dash_length * 2.0) / total_length;
            let t2 = ((i as f32 * dash_length * 2.0 + dash_length) / total_length).min(1.0);

            let x1 = start_x + (end_x - start_x) * t1;
            let y1 = start_y + (end_y - start_y) * t1;
            let x2 = start_x + (end_x - start_x) * t2;
            let y2 = start_y + (end_y - start_y) * t2;

            draw_line(x1, y1, x2, y2, 1.0, YELLOW);
        }

        let runway_num = runway.id.chars().take(2).collect::<String>();
        draw_text(&runway_num, airport_x + half_length * cos_h * 0.7, airport_y + half_length * sin_h * 0.7, 10.0, WHITE);
    }

    fn render_scale_indicator(&self, screen_w: f32, screen_h: f32) {
        let effective_scale = self.radar_display.scale / self.radar_display.zoom_factor;
        draw_text(
            &format!("{:.0} NM", effective_scale * 80.0),
            screen_w / 2.0 - 20.0, screen_h - 20.0,
            12.0, Color::new(0.8, 0.8, 0.8, 0.8),
        );
        draw_text(
            &format!("Zoom: {:.1}x", self.radar_display.zoom_factor),
            20.0, screen_h - 20.0,
            12.0, Color::new(0.8, 0.8, 0.8, 0.8),
        );
        draw_text(
            &format!("Camera Scale: {:.2} | Pan: ({:.1}, {:.1})", self.radar_display.camera_scale, self.radar_display.pan_x, self.radar_display.pan_y),
            20.0, screen_h - 40.0,
            10.0, Color::new(0.6, 0.6, 0.6, 0.8),
        );
        draw_text("Mouse wheel: Zoom | Left drag: Pan | R: Reset | F12: Screenshot", 20.0, screen_h - 60.0, 10.0, Color::new(0.6, 0.6, 0.6, 0.8));
    }
}

pub mod sample_data {
    use super::*;

    pub fn create_lax() -> Airport {
        Airport {
            id: "LAX".to_string(),
            name: "Los Angeles International".to_string(),
            latitude: 33.9425,
            longitude: -118.4081,
            elevation: 38.0,
            runways: vec![
                Runway { id: "06L".to_string(), length: 2700.0, width: 45.0, heading: 60.0, surface: "asphalt".to_string(), latitude: 33.9425, longitude: -118.4081 },
                Runway { id: "06R".to_string(), length: 2700.0, width: 45.0, heading: 60.0, surface: "asphalt".to_string(), latitude: 33.9425, longitude: -118.4081 },
                Runway { id: "25L".to_string(), length: 2700.0, width: 45.0, heading: 250.0, surface: "asphalt".to_string(), latitude: 33.9425, longitude: -118.4081 },
                Runway { id: "25R".to_string(), length: 2700.0, width: 45.0, heading: 250.0, surface: "asphalt".to_string(), latitude: 33.9425, longitude: -118.4081 },
            ],
        }
    }

    pub fn create_jfk() -> Airport {
        Airport {
            id: "JFK".to_string(),
            name: "John F. Kennedy International".to_string(),
            latitude: 40.6413,
            longitude: -73.7781,
            elevation: 4.0,
            runways: vec![
                Runway { id: "04L".to_string(), length: 3682.0, width: 45.0, heading: 40.0, surface: "asphalt".to_string(), latitude: 40.6413, longitude: -73.7781 },
                Runway { id: "04R".to_string(), length: 2560.0, width: 45.0, heading: 40.0, surface: "asphalt".to_string(), latitude: 40.6413, longitude: -73.7781 },
                Runway { id: "22L".to_string(), length: 2560.0, width: 45.0, heading: 220.0, surface: "asphalt".to_string(), latitude: 40.6413, longitude: -73.7781 },
                Runway { id: "22R".to_string(), length: 3682.0, width: 45.0, heading: 220.0, surface: "asphalt".to_string(), latitude: 40.6413, longitude: -73.7781 },
                Runway { id: "13L".to_string(), length: 3048.0, width: 45.0, heading: 130.0, surface: "asphalt".to_string(), latitude: 40.6413, longitude: -73.7781 },
                Runway { id: "13R".to_string(), length: 3048.0, width: 45.0, heading: 130.0, surface: "asphalt".to_string(), latitude: 40.6413, longitude: -73.7781 },
                Runway { id: "31L".to_string(), length: 3048.0, width: 45.0, heading: 310.0, surface: "asphalt".to_string(), latitude: 40.6413, longitude: -73.7781 },
                Runway { id: "31R".to_string(), length: 3048.0, width: 45.0, heading: 310.0, surface: "asphalt".to_string(), latitude: 40.6413, longitude: -73.7781 },
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_state_creation() {
        let game_state = GameState::new(40.0, -74.0, 100.0);
        assert_eq!(game_state.current_airport, "");
        assert_eq!(game_state.airport_renderer.center_lat, 40.0);
        assert_eq!(game_state.airport_renderer.center_lon, -74.0);
        assert_eq!(game_state.airport_renderer.scale, 100.0);
    }

    #[test]
    fn test_add_airport() {
        let mut game_state = GameState::new(40.0, -74.0, 100.0);
        let airport = sample_data::create_lax();
        game_state.add_airport(airport);
        assert_eq!(game_state.current_airport, "LAX");
        assert_eq!(game_state.airport_renderer.airports.len(), 1);
        assert!(game_state.airport_renderer.airports.contains_key("LAX"));
    }

    #[test]
    fn test_sample_data_lax() {
        let lax = sample_data::create_lax();
        assert_eq!(lax.id, "LAX");
        assert_eq!(lax.runways.len(), 4);
    }

    #[test]
    fn test_sample_data_jfk() {
        let jfk = sample_data::create_jfk();
        assert_eq!(jfk.id, "JFK");
        assert_eq!(jfk.runways.len(), 8);
    }

    #[test]
    fn test_interface_text() {
        let mut game_state = GameState::new(40.0, -74.0, 100.0);
        assert_eq!(game_state.current_airport, "");
        game_state.add_airport(sample_data::create_lax());
        assert_eq!(game_state.current_airport, "LAX");
        game_state.add_airport(sample_data::create_jfk());
        assert_eq!(game_state.current_airport, "JFK");
    }

    #[test]
    fn test_runway_data_accuracy() {
        let lax = sample_data::create_lax();
        let jfk = sample_data::create_jfk();

        let lax_headings: Vec<f64> = lax.runways.iter().map(|r| r.heading).collect();
        assert!(lax_headings.contains(&60.0));
        assert!(lax_headings.contains(&250.0));

        let jfk_headings: Vec<f64> = jfk.runways.iter().map(|r| r.heading).collect();
        assert!(jfk_headings.contains(&40.0));
        assert!(jfk_headings.contains(&220.0));
        assert!(jfk_headings.contains(&130.0));
        assert!(jfk_headings.contains(&310.0));
    }

    #[test]
    fn test_update_with_input() {
        let mut game_state = GameState::new(40.0, -74.0, 0.5);
        let input = InputState { key_r: true, ..Default::default() };
        game_state.update(&input, 800.0, 600.0);
        assert_eq!(game_state.radar_display.camera_scale, 1.0);
        assert_eq!(game_state.radar_display.pan_x, 0.0);
    }

    #[test]
    fn test_zoom_via_input() {
        let mut game_state = GameState::new(40.0, -74.0, 0.5);
        game_state.update(&InputState { wheel_delta: 1.0, mouse_pos: (400.0, 300.0), ..Default::default() }, 800.0, 600.0);
        assert!(game_state.radar_display.camera_scale > 1.0);
    }

    #[test]
    fn test_pan_via_input() {
        let mut game_state = GameState::new(40.0, -74.0, 0.5);
        // First frame: button down, establish last_mouse_pos
        game_state.update(&InputState { left_mouse_down: true, mouse_pos: (400.0, 300.0), ..Default::default() }, 800.0, 600.0);
        // Second frame: drag 10px right
        game_state.update(&InputState { left_mouse_down: true, mouse_pos: (410.0, 300.0), ..Default::default() }, 800.0, 600.0);
        assert_eq!(game_state.radar_display.pan_x, 10.0);
    }
}
