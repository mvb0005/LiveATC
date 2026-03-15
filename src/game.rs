use std::collections::HashMap;
use std::sync::mpsc;
use macroquad::prelude::*;

use crate::airports::{Airport, Runway};
use crate::camera::Camera;
use crate::colors::*;
use crate::input::InputState;
use crate::radar::{Aircraft, Waypoint};

// ─── GameState ────────────────────────────────────────────────────────────────

pub struct GameState {
    pub camera: Camera,
    pub airports: HashMap<String, Airport>,
    pub aircraft: Vec<Aircraft>,
    pub waypoints: Vec<Waypoint>,
    pub adsb_rx: Option<mpsc::Receiver<Vec<Aircraft>>>,
}

impl GameState {
    pub fn new(center_lat: f64, center_lon: f64) -> Self {
        Self {
            camera: Camera::new(center_lat, center_lon),
            airports: HashMap::new(),
            aircraft: Vec::new(),
            waypoints: Vec::new(),
            adsb_rx: None,
        }
    }

    pub fn add_airport(&mut self, airport: Airport) {
        self.airports.insert(airport.id.clone(), airport);
    }

    pub fn update(&mut self, _input: &InputState, screen_w: f32, screen_h: f32) {
        self.camera.update_screen(screen_w, screen_h);
        self.drain_adsb();
    }

    /// Drain all pending ADS-B updates, keeping only the latest batch.
    fn drain_adsb(&mut self) {
        if let Some(rx) = &self.adsb_rx {
            let mut latest = None;
            while let Ok(update) = rx.try_recv() {
                latest = Some(update);
            }
            if let Some(aircraft) = latest {
                self.aircraft = aircraft;
            }
        }
    }

    pub fn render(&self, screen_w: f32, screen_h: f32) {
        self.draw_north_indicator(screen_w);
        self.draw_approach_paths();
        self.draw_airports();
        self.draw_waypoints();
        self.draw_aircraft();
        self.draw_hud(screen_w, screen_h);
    }
}

// ─── North indicator ─────────────────────────────────────────────────────────

impl GameState {
    fn draw_north_indicator(&self, screen_w: f32) {
        let cx = screen_w / 2.0;
        // Tick line pointing up
        draw_line(cx, 8.0, cx, 22.0, 1.0, DIM);
        // Arrow head
        draw_line(cx - 4.0, 16.0, cx, 8.0, 1.0, DIM);
        draw_line(cx + 4.0, 16.0, cx, 8.0, 1.0, DIM);
        // Label
        draw_text("N", cx - 3.0, 34.0, 10.0, DIM);
    }
}

// ─── Approach paths ──────────────────────────────────────────────────────────

const APPROACH_PATH_NM: f64 = 8.0;

/// Runways are drawn this many times larger than their real physical dimensions.
/// Positions (centers) remain geographically accurate — only the drawn symbol is scaled up.
/// This matches standard aviation chart practice where runways are always shown oversized.
const RUNWAY_VISUAL_SCALE: f64 = 2.5;

impl GameState {
    fn draw_approach_paths(&self) {
        for airport in self.airports.values() {
            for runway in &airport.runways {
                self.draw_approach_path(runway);
            }
        }
    }

    fn draw_approach_path(&self, runway: &Runway) {
        let half_len = self.camera.nm_to_px(runway.length_m / 1852.0 / 2.0 * RUNWAY_VISUAL_SCALE);

        // Only render approach paths when zoomed in enough to see the runway clearly
        if half_len < 6.0 { return; }

        let (rx, ry) = self.camera.world_to_screen(runway.latitude, runway.longitude);
        let path_len = self.camera.nm_to_px(APPROACH_PATH_NM);

        let rad = (runway.heading as f32).to_radians();
        let (dx, dy) = (rad.sin(), -rad.cos());

        for &sign in &[1.0_f32, -1.0] {
            let tx = rx + dx * half_len * sign;
            let ty = ry + dy * half_len * sign;
            draw_dashed_line(tx, ty, tx + dx * path_len * sign, ty + dy * path_len * sign, 5.0, 0.8, APPROACH);
        }
    }
}

// ─── Airports & runways ───────────────────────────────────────────────────────

impl GameState {
    fn draw_airports(&self) {
        for airport in self.airports.values() {
            self.draw_airport(airport);
        }
    }

    fn draw_airport(&self, airport: &Airport) {
        let any_visible = airport.runways.iter()
            .any(|r| self.camera.nm_to_px(r.length_m / 1852.0 / 2.0 * RUNWAY_VISUAL_SCALE) >= 2.0);

        let (ax, ay) = self.camera.world_to_screen(airport.latitude, airport.longitude);

        if !any_visible {
            // Too far out: small cross marker
            let t = 5.0;
            draw_line(ax - t, ay, ax + t, ay, 1.2, RUNWAY);
            draw_line(ax, ay - t, ax, ay + t, 1.2, RUNWAY);
        } else {
            for runway in &airport.runways {
                self.draw_runway(runway);
            }
        }

        // Label always visible, offset to avoid sitting on top of geometry
        draw_text(&airport.id, ax + 8.0, ay - 10.0, 11.0, RUNWAY);
    }

    fn draw_runway(&self, runway: &Runway) {
        let (rx, ry) = self.camera.world_to_screen(runway.latitude, runway.longitude);
        let half_len = self.camera.nm_to_px(runway.length_m / 1852.0 / 2.0 * RUNWAY_VISUAL_SCALE);
        let unscaled_half = half_len / RUNWAY_VISUAL_SCALE as f32;

        // Too small to render meaningfully
        if half_len < 2.0 { return; }

        let rad = (runway.heading as f32).to_radians();
        let (lx, ly) = (rad.sin(), -rad.cos()); // along runway
        let (wx, wy) = (rad.cos(),  rad.sin()); // across runway

        let half_wid = (self.camera.nm_to_px(runway.width_m / 1852.0 * RUNWAY_VISUAL_SCALE) / 2.0).max(1.5);

        // LOD uses unscaled size: only show rectangle detail when genuinely zoomed in.
        // At typical terminal view a clean line per runway looks far better than
        // overlapping rectangle outlines.
        if unscaled_half < 12.0 {
            draw_line(
                rx - lx * half_len, ry - ly * half_len,
                rx + lx * half_len, ry + ly * half_len,
                1.5, RUNWAY,
            );
            return;
        }

        // Full detail: rectangle outline
        let corners = [
            (rx + lx * half_len - wx * half_wid, ry + ly * half_len - wy * half_wid),
            (rx + lx * half_len + wx * half_wid, ry + ly * half_len + wy * half_wid),
            (rx - lx * half_len + wx * half_wid, ry - ly * half_len + wy * half_wid),
            (rx - lx * half_len - wx * half_wid, ry - ly * half_len - wy * half_wid),
        ];
        for i in 0..4 {
            let (x1, y1) = corners[i];
            let (x2, y2) = corners[(i + 1) % 4];
            draw_line(x1, y1, x2, y2, 1.2, RUNWAY);
        }

        // Dashed centerline
        draw_dashed_line(
            rx - lx * half_len, ry - ly * half_len,
            rx + lx * half_len, ry + ly * half_len,
            5.0, 0.7, FAINT,
        );

        // Threshold labels on both ends
        let id = &runway.id;
        let (lo_id, hi_id) = id.split_once('/').unwrap_or((id.as_str(), ""));
        let label_offset = half_len * 0.80;
        draw_text(lo_id, rx + lx * label_offset - 5.0, ry + ly * label_offset + 4.0, 9.0, DIM);
        if !hi_id.is_empty() {
            draw_text(hi_id, rx - lx * label_offset - 5.0, ry - ly * label_offset + 4.0, 9.0, DIM);
        }
    }
}

// ─── Waypoints ────────────────────────────────────────────────────────────────

impl GameState {
    fn draw_waypoints(&self) {
        for wp in &self.waypoints {
            let (x, y) = self.camera.world_to_screen(wp.latitude, wp.longitude);
            draw_waypoint_symbol(x, y);
            draw_text(&wp.id, x + 8.0, y + 4.0, 10.0, SECONDARY);
        }
    }
}

// ─── Aircraft ────────────────────────────────────────────────────────────────

impl GameState {
    fn draw_aircraft(&self) {
        for ac in &self.aircraft {
            let (x, y) = self.camera.world_to_screen(ac.latitude, ac.longitude);
            self.draw_aircraft_blip(ac, x, y);
        }
    }

    fn draw_aircraft_blip(&self, ac: &Aircraft, x: f32, y: f32) {
        let heading_rad = (ac.heading as f32).to_radians();
        let (dx, dy) = (heading_rad.sin(), -heading_rad.cos());

        // Velocity vector — 1 minute of flight
        let vec_px = self.camera.nm_to_px(ac.speed as f64 / 60.0);
        draw_line(x, y, x + dx * vec_px, y + dy * vec_px, 1.2, PRIMARY);

        // Blip
        draw_circle(x, y, 3.5, PRIMARY);

        // Data block: offset right if in left half of screen, left if right half
        let flip = if x > self.camera.screen_w / 2.0 { -1.0_f32 } else { 1.0_f32 };
        let (bx, by) = (x + 14.0 * flip, y - 26.0);

        // Leader line
        draw_line(x, y, bx, by + 22.0, 0.7, DIM);

        self.draw_data_block(ac, bx, by, flip < 0.0);
    }

    fn draw_data_block(&self, ac: &Aircraft, x: f32, y: f32, right_align: bool) {
        let line1 = &ac.callsign;
        let line2 = format!("{:<3}  {}", ac.altitude, ac.speed);

        let offset = if right_align { -60.0_f32 } else { 0.0 };

        draw_text(line1, x + offset, y,        11.0, PRIMARY);
        draw_text(&line2, x + offset, y + 13.0, 10.0, SECONDARY);

        if let Some(target) = ac.target_altitude {
            if target != ac.altitude {
                let arrow = if target > ac.altitude { "^" } else { "v" };
                draw_text(&format!("{}{}", arrow, target), x + offset, y + 25.0, 10.0, AMBER);
            }
        }
    }
}

// ─── HUD ─────────────────────────────────────────────────────────────────────

impl GameState {
    fn draw_hud(&self, screen_w: f32, screen_h: f32) {
        // Scale bar — bottom center
        let bar_nm = nice_round_nm(self.camera.visible_range_nm() * 0.25);
        let bar_px = self.camera.nm_to_px(bar_nm);
        let bar_x  = screen_w / 2.0 - bar_px / 2.0;
        let bar_y  = screen_h - 16.0;

        draw_line(bar_x, bar_y, bar_x + bar_px, bar_y, 1.5, HUD);
        draw_line(bar_x,          bar_y - 4.0, bar_x,          bar_y + 4.0, 1.5, HUD);
        draw_line(bar_x + bar_px, bar_y - 4.0, bar_x + bar_px, bar_y + 4.0, 1.5, HUD);
        draw_text(&format!("{} NM", bar_nm as i32), bar_x + bar_px / 2.0 - 14.0, bar_y - 5.0, 10.0, HUD);

        // Sector — top left
        let ids: Vec<&str> = self.airports.keys().map(|s| s.as_str()).collect();
        if !ids.is_empty() {
            draw_text(&ids.join(" / "), 14.0, 20.0, 12.0, HUD);
        }

        // Controls hint — bottom left, barely visible
        draw_text("R reset  F12 screenshot", 14.0, screen_h - 6.0, 9.0, FAINT);
    }
}

// ─── Drawing helpers ─────────────────────────────────────────────────────────

fn draw_dashed_line(x1: f32, y1: f32, x2: f32, y2: f32, dash_px: f32, thickness: f32, color: Color) {
    let total = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
    if total < 0.001 { return; }
    let (dx, dy) = ((x2 - x1) / total, (y2 - y1) / total);
    let mut t = 0.0_f32;
    let mut on = true;
    while t < total {
        let end = (t + dash_px).min(total);
        if on {
            draw_line(x1 + dx * t, y1 + dy * t, x1 + dx * end, y1 + dy * end, thickness, color);
        }
        t += dash_px;
        on = !on;
    }
}

fn draw_waypoint_symbol(x: f32, y: f32) {
    let (h, w) = (6.0_f32, 5.0_f32);
    draw_line(x,      y - h,       x + w, y + h * 0.4, 1.0, SECONDARY);
    draw_line(x + w,  y + h * 0.4, x - w, y + h * 0.4, 1.0, SECONDARY);
    draw_line(x - w,  y + h * 0.4, x,     y - h,       1.0, SECONDARY);
}

fn nice_round_nm(nm: f64) -> f64 {
    let candidates = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0];
    candidates.iter().copied().filter(|&c| c <= nm.max(1.0)).last().unwrap_or(1.0)
}

// ─── Sample data ─────────────────────────────────────────────────────────────

pub mod sample_data {
    use super::*;

    pub fn jfk() -> Airport {
        // Runway centers are individually positioned using real approximate offsets from
        // the airport reference point (40.6413, -73.7781).
        // JFK has two runway complexes: 04/22 (NE-SW, hdg 40°) and 13/31 (SE-NW, hdg 130°)
        Airport {
            id: "KJFK".to_string(),
            name: "John F. Kennedy International".to_string(),
            latitude: 40.6413,
            longitude: -73.7781,
            elevation: 4.0,
            runways: vec![
                // 04L/22R — 14,511 ft (4423m) × 200 ft, southernmost 04/22 runway
                Runway {
                    id: "04L/22R".to_string(), length_m: 4423.0, width_m: 61.0, heading: 40.0,
                    latitude: 40.6328, longitude: -73.7970,
                },
                // 04R/22L — 12,079 ft (3681m) × 200 ft, northernmost 04/22 runway
                Runway {
                    id: "04R/22L".to_string(), length_m: 3681.0, width_m: 61.0, heading: 40.0,
                    latitude: 40.6479, longitude: -73.8028,
                },
                // 13L/31R — 10,000 ft (3048m) × 150 ft, western 13/31 runway
                Runway {
                    id: "13L/31R".to_string(), length_m: 3048.0, width_m: 46.0, heading: 130.0,
                    latitude: 40.6392, longitude: -73.7872,
                },
                // 13R/31L — 8,400 ft (2560m) × 200 ft, eastern 13/31 runway
                Runway {
                    id: "13R/31L".to_string(), length_m: 2560.0, width_m: 61.0, heading: 130.0,
                    latitude: 40.6407, longitude: -73.7713,
                },
            ],
        }
    }

    pub fn sample_aircraft() -> Vec<Aircraft> {
        vec![
            Aircraft {
                callsign: "AAL123".to_string(),
                latitude: 40.95, longitude: -73.78,
                heading: 180.0, altitude: 110, speed: 240,
                target_altitude: Some(30),
            },
            Aircraft {
                callsign: "BAW456".to_string(),
                latitude: 40.38, longitude: -74.15,
                heading: 50.0, altitude: 80, speed: 210,
                target_altitude: None,
            },
            Aircraft {
                callsign: "DLH789".to_string(),
                latitude: 40.64, longitude: -73.38,
                heading: 90.0, altitude: 150, speed: 290,
                target_altitude: Some(250),
            },
            Aircraft {
                callsign: "UAL42".to_string(),
                latitude: 40.30, longitude: -73.50,
                heading: 320.0, altitude: 60, speed: 180,
                target_altitude: Some(30),
            },
        ]
    }

    pub fn sample_waypoints() -> Vec<Waypoint> {
        vec![
            Waypoint { id: "CAMRN".to_string(), latitude: 40.98, longitude: -73.77 },
            Waypoint { id: "LENDY".to_string(), latitude: 41.18, longitude: -74.18 },
            Waypoint { id: "DIXIE".to_string(), latitude: 40.24, longitude: -74.17 },
            Waypoint { id: "SHIPP".to_string(), latitude: 40.34, longitude: -73.28 },
            Waypoint { id: "HAPIE".to_string(), latitude: 40.68, longitude: -73.40 },
        ]
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let g = GameState::new(40.0, -74.0);
        assert!(g.airports.is_empty());
        assert!(g.aircraft.is_empty());
    }

    #[test]
    fn test_add_airport() {
        let mut g = GameState::new(40.0, -74.0);
        g.add_airport(sample_data::jfk());
        assert!(g.airports.contains_key("KJFK"));
    }

    #[test]
    fn test_nice_round_nm() {
        assert_eq!(nice_round_nm(8.0),  5.0);
        assert_eq!(nice_round_nm(12.0), 10.0);
        assert_eq!(nice_round_nm(35.0), 20.0);
    }

    #[test]
    fn test_sample_data() {
        assert_eq!(sample_data::jfk().runways.len(), 4);
        assert_eq!(sample_data::sample_aircraft().len(), 4);
        assert_eq!(sample_data::sample_waypoints().len(), 5);
    }
}
