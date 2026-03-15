use macroquad::prelude::*;
use std::collections::HashMap;

/// Represents a waypoint/fix on the radar display
#[derive(Debug, Clone)]
pub struct Waypoint {
    pub id: String,
    pub latitude: f64,
    pub longitude: f64,
    pub name: String,
}

/// Represents an aircraft on the radar display
#[derive(Debug, Clone)]
pub struct Aircraft {
    pub callsign: String,
    pub latitude: f64,
    pub longitude: f64,
    pub heading: f32,
    pub altitude: i32,
    pub speed: i32,
    pub target_altitude: Option<i32>,
    pub destination: String,
}

/// Handles rendering of the radar display including range rings, compass rose, and sweep
pub struct RadarDisplay {
    pub center_x: f32,
    pub center_y: f32,
    pub range_rings: Vec<(f32, String)>,
    pub rose_size: f32,
    pub waypoints: HashMap<String, Waypoint>,
    pub aircraft: Vec<Aircraft>,
    pub scale: f64,
    pub center_lat: f64,
    pub center_lon: f64,
    pub zoom_factor: f64,
    pub pan_x: f32,
    pub pan_y: f32,
    pub min_scale: f64,
    pub max_scale: f64,
    pub camera_scale: f32,
}

impl RadarDisplay {
    pub fn new(center_lat: f64, center_lon: f64, scale: f64) -> Self {
        Self {
            center_x: 0.0,
            center_y: 0.0,
            range_rings: vec![
                (80.0, "10".to_string()),
                (160.0, "20".to_string()),
                (240.0, "30".to_string()),
                (320.0, "40".to_string()),
            ],
            rose_size: 15.0,
            waypoints: HashMap::new(),
            aircraft: Vec::new(),
            scale,
            center_lat,
            center_lon,
            zoom_factor: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
            min_scale: 0.3,
            max_scale: 5.0,
            camera_scale: 1.0,
        }
    }

    pub fn add_waypoint(&mut self, waypoint: Waypoint) {
        self.waypoints.insert(waypoint.id.clone(), waypoint);
    }

    pub fn add_aircraft(&mut self, aircraft: Aircraft) {
        self.aircraft.push(aircraft);
    }

    /// Update center based on current screen dimensions.
    pub fn update_center(&mut self, screen_w: f32, screen_h: f32) {
        self.center_x = screen_w / 2.0;
        self.center_y = screen_h / 2.0;
    }

    fn lat_lon_to_screen(&self, lat: f64, lon: f64) -> (f32, f32) {
        let nm_per_deg_lat = 60.0;
        let nm_per_deg_lon = 60.0 * lat.cos();

        let x_nm = (lon - self.center_lon) * nm_per_deg_lon;
        let y_nm = (lat - self.center_lat) * nm_per_deg_lat;

        let x_px = (x_nm / self.scale) as f32;
        let y_px = (y_nm / self.scale) as f32;

        let scaled_x = x_px * self.camera_scale;
        let scaled_y = y_px * self.camera_scale;

        (self.center_x + scaled_x + self.pan_x, self.center_y - scaled_y + self.pan_y)
    }

    /// Handle zoom input. Accepts mouse position as a parameter so this can
    /// be called from tests and replay frames without a Macroquad context.
    pub fn handle_zoom(&mut self, delta: f32, mouse_pos: (f32, f32)) {
        let zoom_speed = 0.1;
        let old_scale = self.camera_scale;

        if delta > 0.0 {
            self.camera_scale *= 1.0 + zoom_speed;
        } else {
            self.camera_scale *= 1.0 - zoom_speed;
        }

        self.camera_scale = self.camera_scale.max(0.3).min(5.0);
        self.zoom_factor = self.camera_scale as f64;

        // Adjust pan so zoom centers on the mouse position
        let world_x_before = (mouse_pos.0 - self.center_x - self.pan_x) / old_scale;
        let world_y_before = (mouse_pos.1 - self.center_y - self.pan_y) / old_scale;

        let world_x_after = (mouse_pos.0 - self.center_x - self.pan_x) / self.camera_scale;
        let world_y_after = (mouse_pos.1 - self.center_y - self.pan_y) / self.camera_scale;

        self.pan_x += (world_x_before - world_x_after) * self.camera_scale;
        self.pan_y += (world_y_before - world_y_after) * self.camera_scale;
    }

    pub fn handle_pan(&mut self, delta_x: f32, delta_y: f32) {
        self.pan_x += delta_x;
        self.pan_y += delta_y;
    }

    pub fn reset_view(&mut self) {
        self.zoom_factor = 1.0;
        self.camera_scale = 1.0;
        self.pan_x = 0.0;
        self.pan_y = 0.0;
    }

    pub fn render(&self) {
        self.render_range_rings();
        self.render_compass_rose();
        self.render_waypoints();
        self.render_aircraft();
        self.render_radar_sweep();
    }

    fn render_range_rings(&self) {
        for (radius, label) in &self.range_rings {
            let center_x = self.center_x + self.pan_x;
            let center_y = self.center_y + self.pan_y;

            draw_circle_lines(center_x, center_y, *radius, 1.0, Color::new(0.0, 0.8, 0.0, 0.4));
            draw_text(label, center_x + radius - 8.0, center_y - 8.0, 10.0, Color::new(0.0, 0.8, 0.0, 0.8));
        }
    }

    fn render_compass_rose(&self) {
        let center_x = self.center_x + self.pan_x;
        let center_y = self.center_y + self.pan_y;

        draw_line(center_x - self.rose_size, center_y, center_x + self.rose_size, center_y, 1.0, Color::new(0.0, 0.8, 0.0, 0.3));
        draw_line(center_x, center_y - self.rose_size, center_x, center_y + self.rose_size, 1.0, Color::new(0.0, 0.8, 0.0, 0.3));

        draw_text("N", center_x - 3.0, center_y - self.rose_size - 10.0, 12.0, Color::new(0.0, 0.8, 0.0, 0.6));
        draw_text("E", center_x + self.rose_size + 8.0, center_y - 3.0, 12.0, Color::new(0.0, 0.8, 0.0, 0.6));
        draw_text("S", center_x - 3.0, center_y + self.rose_size + 3.0, 12.0, Color::new(0.0, 0.8, 0.0, 0.6));
        draw_text("W", center_x - self.rose_size - 15.0, center_y - 3.0, 12.0, Color::new(0.0, 0.8, 0.0, 0.6));

        for angle in (0..360).step_by(30) {
            let rad = angle as f32 * std::f32::consts::PI / 180.0;
            let inner_radius = self.rose_size - 1.0;
            let outer_radius = self.rose_size + 1.0;

            let x1 = center_x + inner_radius * rad.sin();
            let y1 = center_y - inner_radius * rad.cos();
            let x2 = center_x + outer_radius * rad.sin();
            let y2 = center_y - outer_radius * rad.cos();

            draw_line(x1, y1, x2, y2, 1.0, Color::new(0.0, 0.8, 0.0, 0.2));
        }
    }

    fn render_waypoints(&self) {
        for waypoint in self.waypoints.values() {
            let (x, y) = self.lat_lon_to_screen(waypoint.latitude, waypoint.longitude);

            let size = 3.0;
            let corners = [(x, y - size), (x + size, y), (x, y + size), (x - size, y)];

            for i in 0..corners.len() {
                let start = corners[i];
                let end = corners[(i + 1) % corners.len()];
                draw_line(start.0, start.1, end.0, end.1, 1.0, WHITE);
            }

            draw_text(&waypoint.name, x + size + 2.0, y - 2.0, 10.0, Color::new(0.8, 0.8, 0.8, 0.8));
        }
    }

    fn render_aircraft(&self) {
        for aircraft in &self.aircraft {
            let (x, y) = self.lat_lon_to_screen(aircraft.latitude, aircraft.longitude);

            let size = 4.0;
            let heading_rad = aircraft.heading.to_radians();

            let nose_x = x + size * heading_rad.cos();
            let nose_y = y - size * heading_rad.sin();
            let left_x = x + (size * 0.6) * (heading_rad - 2.5).cos();
            let left_y = y - (size * 0.6) * (heading_rad - 2.5).sin();
            let right_x = x + (size * 0.6) * (heading_rad + 2.5).cos();
            let right_y = y - (size * 0.6) * (heading_rad + 2.5).sin();

            draw_line(x, y, nose_x, nose_y, 2.0, Color::new(0.0, 0.8, 0.0, 1.0));
            draw_line(nose_x, nose_y, left_x, left_y, 2.0, Color::new(0.0, 0.8, 0.0, 1.0));
            draw_line(nose_x, nose_y, right_x, right_y, 2.0, Color::new(0.0, 0.8, 0.0, 1.0));
            draw_line(left_x, left_y, right_x, right_y, 2.0, Color::new(0.0, 0.8, 0.0, 1.0));

            self.render_aircraft_data_block(aircraft, x, y);
        }
    }

    fn render_aircraft_data_block(&self, aircraft: &Aircraft, x: f32, y: f32) {
        let block_x = x + 8.0;
        let block_y = y - 8.0;

        draw_text(&aircraft.callsign, block_x, block_y, 10.0, Color::new(0.0, 0.8, 0.0, 1.0));
        draw_text(&format!("{} ={}", aircraft.altitude, aircraft.speed), block_x, block_y + 12.0, 9.0, Color::new(0.0, 0.8, 0.0, 1.0));
        draw_text(&format!("{}H {}", aircraft.heading as i32, aircraft.destination), block_x, block_y + 23.0, 9.0, Color::new(0.0, 0.8, 0.0, 1.0));

        if let Some(target_alt) = aircraft.target_altitude {
            draw_text(&format!("↑{}", target_alt), block_x, block_y + 34.0, 9.0, Color::new(1.0, 0.0, 1.0, 1.0));
        }
    }

    fn render_radar_sweep(&self) {
        let sweep_angle = (get_time() * 0.15) % (2.0 * std::f64::consts::PI);
        let sweep_length = 320.0;
        let center_x = self.center_x + self.pan_x;
        let center_y = self.center_y + self.pan_y;
        let sweep_x = center_x + sweep_length * sweep_angle.sin() as f32;
        let sweep_y = center_y - sweep_length * sweep_angle.cos() as f32;
        draw_line(center_x, center_y, sweep_x, sweep_y, 1.0, Color::new(0.0, 0.8, 0.0, 0.2));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_radar_display_creation() {
        let radar = RadarDisplay::new(40.0, -74.0, 0.5);

        assert_eq!(radar.center_x, 0.0);
        assert_eq!(radar.center_y, 0.0);
        assert_eq!(radar.range_rings.len(), 4);
        assert_eq!(radar.rose_size, 15.0);
    }

    #[test]
    fn test_range_rings_data() {
        let radar = RadarDisplay::new(40.0, -74.0, 0.5);

        assert_eq!(radar.range_rings[0], (80.0, "10".to_string()));
        assert_eq!(radar.range_rings[1], (160.0, "20".to_string()));
        assert_eq!(radar.range_rings[2], (240.0, "30".to_string()));
        assert_eq!(radar.range_rings[3], (320.0, "40".to_string()));
    }

    #[test]
    fn test_center_update() {
        let mut radar = RadarDisplay::new(40.0, -74.0, 0.5);
        radar.update_center(800.0, 600.0);
        assert_eq!(radar.center_x, 400.0);
        assert_eq!(radar.center_y, 300.0);
    }

    #[test]
    fn test_compass_rose_calculations() {
        let radar = RadarDisplay::new(40.0, -74.0, 0.5);
        assert!(radar.rose_size > 0.0);
        assert!(radar.rose_size < 100.0);
        assert!(radar.rose_size - 2.0 > 0.0);
    }

    #[test]
    fn test_zoom_calculation() {
        let mut radar = RadarDisplay::new(40.0, -74.0, 0.5);
        radar.update_center(800.0, 600.0);

        radar.handle_zoom(1.0, (400.0, 300.0));
        assert!(radar.camera_scale > 1.0);
        assert_eq!(radar.zoom_factor, radar.camera_scale as f64);

        let old_scale = radar.camera_scale;
        radar.handle_zoom(-1.0, (400.0, 300.0));
        assert!(radar.camera_scale < old_scale);
    }

    #[test]
    fn test_coordinate_conversion() {
        let radar = RadarDisplay::new(40.0, -74.0, 0.5);
        let (x, y) = radar.lat_lon_to_screen(40.0, -74.0);
        assert!((x - radar.center_x).abs() < 1.0);
        assert!((y - radar.center_y).abs() < 1.0);
    }

    #[test]
    fn test_zoom_limits() {
        let mut radar = RadarDisplay::new(40.0, -74.0, 0.5);
        radar.update_center(800.0, 600.0);

        for _ in 0..20 {
            radar.handle_zoom(-1.0, (400.0, 300.0));
        }
        assert!(radar.camera_scale >= 0.3);

        for _ in 0..20 {
            radar.handle_zoom(1.0, (400.0, 300.0));
        }
        assert!(radar.camera_scale <= 5.0);
    }
}
