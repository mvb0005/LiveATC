use std::collections::HashMap;
use std::sync::mpsc;
use macroquad::prelude::*;

use crate::airports::{Airport, Runway};
use crate::camera::Camera;
use crate::colors::*;
use crate::input::InputState;
use crate::radar::{Aircraft, Waypoint};

const CLICK_RADIUS_PX: f32 = 12.0;

// ─── GameState ────────────────────────────────────────────────────────────────

pub struct GameState {
    pub camera: Camera,
    pub airports: HashMap<String, Airport>,
    /// Live aircraft keyed by ICAO hex code.
    pub aircraft: HashMap<String, Aircraft>,
    pub waypoints: Vec<Waypoint>,
    pub adsb_rx: Option<mpsc::Receiver<Vec<Aircraft>>>,
    /// ICAO of the currently selected aircraft.
    pub selected_icao: Option<String>,
    /// Clearance command input buffer (e.g. "A150", "H270").
    pub cmd_buf: String,
}

impl GameState {
    pub fn new(center_lat: f64, center_lon: f64) -> Self {
        Self {
            camera: Camera::new(center_lat, center_lon),
            airports: HashMap::new(),
            aircraft: HashMap::new(),
            waypoints: Vec::new(),
            adsb_rx: None,
            selected_icao: None,
            cmd_buf: String::new(),
        }
    }

    pub fn add_airport(&mut self, airport: Airport) {
        self.airports.insert(airport.id.clone(), airport);
    }

    pub fn update(&mut self, input: &InputState, screen_w: f32, screen_h: f32, dt: f32) {
        self.camera.update_screen(screen_w, screen_h);
        self.drain_adsb();

        // Dead-reckon all aircraft every frame
        for ac in self.aircraft.values_mut() {
            ac.advance(dt);
        }

        // Click to select / deselect
        if input.mouse_clicked {
            self.selected_icao = self.find_clicked(input.mouse_pos.0, input.mouse_pos.1);
            self.cmd_buf.clear();
        }

        // Escape: deselect
        if input.key_escape {
            self.selected_icao = None;
            self.cmd_buf.clear();
        }

        // Command input (only when an aircraft is selected)
        if self.selected_icao.is_some() {
            for &ch in &input.chars_pressed {
                if ch.is_alphanumeric() {
                    self.cmd_buf.push(ch);
                }
            }
            if input.key_backspace {
                self.cmd_buf.pop();
            }
            if input.key_enter {
                self.commit_command();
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

    // ── ADS-B merge ──────────────────────────────────────────────────────────

    /// Drain all pending ADS-B updates, keeping only the latest batch.
    /// Live aircraft are updated in-place; simulated aircraft are preserved even
    /// if they've left the feed (player may have vectored them out of range).
    fn drain_adsb(&mut self) {
        let Some(rx) = &self.adsb_rx else { return };

        let mut latest: Option<Vec<Aircraft>> = None;
        while let Ok(batch) = rx.try_recv() {
            latest = Some(batch);
        }
        let Some(batch) = latest else { return };

        let incoming: HashMap<String, Aircraft> = batch
            .into_iter()
            .map(|a| (a.icao.clone(), a))
            .collect();

        // Remove live aircraft that have left the sector
        self.aircraft.retain(|icao, ac| ac.simulated || incoming.contains_key(icao));

        // Clear selection if the aircraft departed
        if let Some(sel) = &self.selected_icao {
            if !self.aircraft.contains_key(sel) {
                self.selected_icao = None;
                self.cmd_buf.clear();
            }
        }

        // Update existing live aircraft; insert new arrivals
        for (icao, update) in incoming {
            match self.aircraft.get_mut(&icao) {
                Some(existing) if !existing.simulated => {
                    // Snap lerp_from to current rendered position so the new
                    // lerp starts from wherever the plane visually is right now
                    let (rlat, rlon, rhdg) = existing.rendered_pos();
                    existing.lerp_from = Some((rlat, rlon, rhdg));
                    existing.lerp_t = 0.0;
                    existing.callsign = update.callsign;
                    existing.latitude = update.latitude;
                    existing.longitude = update.longitude;
                    existing.heading = update.heading;
                    existing.altitude = update.altitude;
                    existing.speed = update.speed;
                }
                None => { self.aircraft.insert(icao, update); }
                _ => {} // simulated: ADS-B position updates are ignored
            }
        }
    }

    // ── Selection ────────────────────────────────────────────────────────────

    fn find_clicked(&self, mx: f32, my: f32) -> Option<String> {
        let mut best: Option<(f32, &str)> = None;
        for (icao, ac) in &self.aircraft {
            let (rlat, rlon, _) = ac.rendered_pos();
            let (sx, sy) = self.camera.world_to_screen(rlat, rlon);
            let dist = ((sx - mx).powi(2) + (sy - my).powi(2)).sqrt();
            if dist < CLICK_RADIUS_PX {
                if best.map_or(true, |(d, _)| dist < d) {
                    best = Some((dist, icao));
                }
            }
        }
        best.map(|(_, icao)| icao.to_string())
    }

    // ── Clearance commands ───────────────────────────────────────────────────

    /// Parse and apply the current command buffer to the selected aircraft.
    /// Syntax:
    ///   A<number>  — altitude clearance in FL (e.g. "A150" = FL150 = 15,000 ft)
    ///   H<number>  — heading clearance in degrees (e.g. "H270")
    fn commit_command(&mut self) {
        let cmd = self.cmd_buf.trim().to_uppercase();
        self.cmd_buf.clear();

        let icao = match &self.selected_icao {
            Some(s) => s.clone(),
            None => return,
        };
        let ac = match self.aircraft.get_mut(&icao) {
            Some(a) => a,
            None => return,
        };

        if let Some(rest) = cmd.strip_prefix('A') {
            if let Ok(alt) = rest.parse::<i32>() {
                ac.cleared_altitude = Some(alt);
                ac.simulated = true;
            }
        } else if let Some(rest) = cmd.strip_prefix('H') {
            if let Ok(hdg) = rest.parse::<f32>() {
                if (0.0..360.0).contains(&hdg) {
                    ac.cleared_heading = Some(hdg);
                    ac.simulated = true;
                }
            }
        }
    }
}

// ─── North indicator ─────────────────────────────────────────────────────────

impl GameState {
    fn draw_north_indicator(&self, screen_w: f32) {
        let cx = screen_w / 2.0;
        draw_line(cx, 8.0, cx, 22.0, 1.0, DIM);
        draw_line(cx - 4.0, 16.0, cx, 8.0, 1.0, DIM);
        draw_line(cx + 4.0, 16.0, cx, 8.0, 1.0, DIM);
        draw_text("N", cx - 3.0, 34.0, 10.0, DIM);
    }
}

// ─── Approach paths ──────────────────────────────────────────────────────────

const APPROACH_PATH_NM: f64 = 8.0;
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
            let t = 5.0;
            draw_line(ax - t, ay, ax + t, ay, 1.2, RUNWAY);
            draw_line(ax, ay - t, ax, ay + t, 1.2, RUNWAY);
        } else {
            for runway in &airport.runways {
                self.draw_runway(runway);
            }
        }

        draw_text(&airport.id, ax + 8.0, ay - 10.0, 11.0, RUNWAY);
    }

    fn draw_runway(&self, runway: &Runway) {
        let (rx, ry) = self.camera.world_to_screen(runway.latitude, runway.longitude);
        let half_len = self.camera.nm_to_px(runway.length_m / 1852.0 / 2.0 * RUNWAY_VISUAL_SCALE);
        let unscaled_half = half_len / RUNWAY_VISUAL_SCALE as f32;

        if half_len < 2.0 { return; }

        let rad = (runway.heading as f32).to_radians();
        let (lx, ly) = (rad.sin(), -rad.cos());
        let (wx, wy) = (rad.cos(),  rad.sin());
        let half_wid = (self.camera.nm_to_px(runway.width_m / 1852.0 * RUNWAY_VISUAL_SCALE) / 2.0).max(1.5);

        if unscaled_half < 12.0 {
            draw_line(
                rx - lx * half_len, ry - ly * half_len,
                rx + lx * half_len, ry + ly * half_len,
                1.5, RUNWAY,
            );
            return;
        }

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

        draw_dashed_line(
            rx - lx * half_len, ry - ly * half_len,
            rx + lx * half_len, ry + ly * half_len,
            5.0, 0.7, FAINT,
        );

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
        for (icao, ac) in &self.aircraft {
            let (rlat, rlon, rhdg) = ac.rendered_pos();
            let (x, y) = self.camera.world_to_screen(rlat, rlon);
            let selected = self.selected_icao.as_deref() == Some(icao.as_str());
            self.draw_aircraft_blip(ac, x, y, rhdg, selected);
        }
    }

    fn draw_aircraft_blip(&self, ac: &Aircraft, x: f32, y: f32, heading: f32, selected: bool) {
        let color = if ac.simulated { AMBER } else { PRIMARY };

        let heading_rad = heading.to_radians();
        let (dx, dy) = (heading_rad.sin(), -heading_rad.cos());

        // Velocity vector — 1 minute of flight
        let vec_px = self.camera.nm_to_px(ac.speed as f64 / 60.0);
        draw_line(x, y, x + dx * vec_px, y + dy * vec_px, 1.2, color);

        // Blip
        draw_circle(x, y, 3.5, color);

        // Selection ring
        if selected {
            draw_circle_lines(x, y, 8.0, 1.0, WHITE);
        }

        // Data block offset: right if in left half of screen
        let flip = if x > self.camera.screen_w / 2.0 { -1.0_f32 } else { 1.0_f32 };
        let (bx, by) = (x + 14.0 * flip, y - 26.0);

        draw_line(x, y, bx, by + 22.0, 0.7, DIM);
        self.draw_data_block(ac, bx, by, flip < 0.0, color);
    }

    fn draw_data_block(&self, ac: &Aircraft, x: f32, y: f32, right_align: bool, color: Color) {
        let offset = if right_align { -60.0_f32 } else { 0.0 };

        draw_text(&ac.callsign, x + offset, y, 11.0, color);
        draw_text(&format!("{:<3}  {}", ac.altitude, ac.speed), x + offset, y + 13.0, 10.0, SECONDARY);

        if let Some(target) = ac.cleared_altitude {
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

        // Selected aircraft info — top right
        if let Some(icao) = &self.selected_icao {
            if let Some(ac) = self.aircraft.get(icao) {
                let status = if ac.simulated { "[SIM]" } else { "[LIVE]" };
                draw_text(&format!("{} {}", ac.callsign, status), screen_w - 120.0, 20.0, 11.0, HUD);
                draw_text(&format!("ALT {}  HDG {:.0}", ac.altitude, ac.heading), screen_w - 120.0, 34.0, 10.0, SECONDARY);
                if !self.cmd_buf.is_empty() {
                    draw_text(&format!("> {}_", self.cmd_buf), screen_w - 120.0, 48.0, 10.0, AMBER);
                } else {
                    draw_text("A<fl>  H<hdg>", screen_w - 120.0, 48.0, 9.0, FAINT);
                }
            }
        }

        // Controls hint — bottom left
        draw_text("click select  A<fl>  H<hdg>  ESC deselect  F12 screenshot",
            14.0, screen_h - 6.0, 9.0, FAINT);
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
        Airport {
            id: "KJFK".to_string(),
            name: "John F. Kennedy International".to_string(),
            latitude: 40.6413,
            longitude: -73.7781,
            elevation: 4.0,
            runways: vec![
                Runway { id: "04L/22R".to_string(), length_m: 4423.0, width_m: 61.0, heading: 40.0, latitude: 40.6328, longitude: -73.7970 },
                Runway { id: "04R/22L".to_string(), length_m: 3681.0, width_m: 61.0, heading: 40.0, latitude: 40.6479, longitude: -73.8028 },
                Runway { id: "13L/31R".to_string(), length_m: 3048.0, width_m: 46.0, heading: 130.0, latitude: 40.6392, longitude: -73.7872 },
                Runway { id: "13R/31L".to_string(), length_m: 2560.0, width_m: 61.0, heading: 130.0, latitude: 40.6407, longitude: -73.7713 },
            ],
        }
    }

    pub fn sample_aircraft() -> Vec<Aircraft> {
        vec![
            Aircraft { icao: "a12300".to_string(), callsign: "AAL123".to_string(), latitude: 40.95, longitude: -73.78, heading: 180.0, altitude: 110, speed: 240, cleared_altitude: Some(30), ..Default::default() },
            Aircraft { icao: "400456".to_string(), callsign: "BAW456".to_string(), latitude: 40.38, longitude: -74.15, heading: 50.0,  altitude: 80,  speed: 210, ..Default::default() },
            Aircraft { icao: "3c0789".to_string(), callsign: "DLH789".to_string(), latitude: 40.64, longitude: -73.38, heading: 90.0,  altitude: 150, speed: 290, cleared_altitude: Some(250), ..Default::default() },
            Aircraft { icao: "a54200".to_string(), callsign: "UAL42".to_string(),  latitude: 40.30, longitude: -73.50, heading: 320.0, altitude: 60,  speed: 180, cleared_altitude: Some(30), ..Default::default() },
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

    fn make_game() -> GameState {
        let mut g = GameState::new(40.6413, -73.7781);
        g.add_airport(sample_data::jfk());
        for ac in sample_data::sample_aircraft() {
            g.aircraft.insert(ac.icao.clone(), ac);
        }
        g.waypoints = sample_data::sample_waypoints();
        g.camera.update_screen(800.0, 600.0);
        g
    }

    fn default_input() -> InputState { InputState::default() }

    #[test]
    fn test_new() {
        let g = GameState::new(40.0, -74.0);
        assert!(g.airports.is_empty());
        assert!(g.aircraft.is_empty());
        assert!(g.selected_icao.is_none());
        assert!(g.cmd_buf.is_empty());
    }

    #[test]
    fn test_add_airport() {
        let mut g = GameState::new(40.0, -74.0);
        g.add_airport(sample_data::jfk());
        assert!(g.airports.contains_key("KJFK"));
    }

    #[test]
    fn test_sample_data() {
        assert_eq!(sample_data::jfk().runways.len(), 4);
        assert_eq!(sample_data::sample_aircraft().len(), 4);
        assert_eq!(sample_data::sample_waypoints().len(), 5);
    }

    #[test]
    fn test_aircraft_keyed_by_icao() {
        let g = make_game();
        assert!(g.aircraft.contains_key("a12300"));
        assert!(g.aircraft.contains_key("400456"));
        assert_eq!(g.aircraft.len(), 4);
    }

    #[test]
    fn test_nice_round_nm() {
        assert_eq!(nice_round_nm(8.0),  5.0);
        assert_eq!(nice_round_nm(12.0), 10.0);
        assert_eq!(nice_round_nm(35.0), 20.0);
    }

    #[test]
    fn test_drain_adsb_updates_live_aircraft() {
        let mut g = make_game();
        let (tx, rx) = std::sync::mpsc::channel();
        g.adsb_rx = Some(rx);

        let update = Aircraft {
            icao: "a12300".to_string(),
            callsign: "AAL123".to_string(),
            latitude: 41.0,  // moved north
            longitude: -73.78,
            heading: 180.0, altitude: 100, speed: 240,
            ..Default::default()
        };
        tx.send(vec![update]).unwrap();
        g.drain_adsb();

        assert_eq!(g.aircraft["a12300"].latitude, 41.0);
        assert_eq!(g.aircraft["a12300"].altitude, 100);
    }

    #[test]
    fn test_drain_adsb_removes_departed_live_aircraft() {
        let mut g = make_game();
        let (tx, rx) = std::sync::mpsc::channel();
        g.adsb_rx = Some(rx);

        // Send batch that doesn't include a12300
        let remaining: Vec<Aircraft> = sample_data::sample_aircraft()
            .into_iter()
            .filter(|a| a.icao != "a12300")
            .collect();
        tx.send(remaining).unwrap();
        g.drain_adsb();

        assert!(!g.aircraft.contains_key("a12300"), "departed aircraft should be removed");
        assert_eq!(g.aircraft.len(), 3);
    }

    #[test]
    fn test_drain_adsb_preserves_simulated_aircraft() {
        let mut g = make_game();
        g.aircraft.get_mut("a12300").unwrap().simulated = true;

        let (tx, rx) = std::sync::mpsc::channel();
        g.adsb_rx = Some(rx);

        // Send batch without a12300
        let remaining: Vec<Aircraft> = sample_data::sample_aircraft()
            .into_iter()
            .filter(|a| a.icao != "a12300")
            .collect();
        tx.send(remaining).unwrap();
        g.drain_adsb();

        assert!(g.aircraft.contains_key("a12300"), "simulated aircraft should be preserved");
    }

    #[test]
    fn test_drain_adsb_does_not_override_simulated_position() {
        let mut g = make_game();
        g.aircraft.get_mut("a12300").unwrap().simulated = true;
        g.aircraft.get_mut("a12300").unwrap().latitude = 99.0; // player-controlled position

        let (tx, rx) = std::sync::mpsc::channel();
        g.adsb_rx = Some(rx);

        let update = Aircraft {
            icao: "a12300".to_string(),
            latitude: 41.0, // ADS-B says different position
            ..Default::default()
        };
        tx.send(vec![update]).unwrap();
        g.drain_adsb();

        assert_eq!(g.aircraft["a12300"].latitude, 99.0, "simulated position should not be overridden");
    }

    #[test]
    fn test_drain_adsb_inserts_new_aircraft() {
        let mut g = make_game();
        let (tx, rx) = std::sync::mpsc::channel();
        g.adsb_rx = Some(rx);

        let new_ac = Aircraft {
            icao: "ffffff".to_string(),
            callsign: "SWA999".to_string(),
            latitude: 40.8, longitude: -73.9,
            altitude: 50, speed: 200, heading: 200.0,
            ..Default::default()
        };
        let mut batch = sample_data::sample_aircraft();
        batch.push(new_ac);
        tx.send(batch).unwrap();
        g.drain_adsb();

        assert!(g.aircraft.contains_key("ffffff"), "new aircraft should be inserted");
        assert_eq!(g.aircraft["ffffff"].callsign, "SWA999");
    }

    #[test]
    fn test_drain_adsb_keeps_latest_of_multiple_batches() {
        let mut g = make_game();
        let (tx, rx) = std::sync::mpsc::channel();
        g.adsb_rx = Some(rx);

        let mut batch1 = sample_data::sample_aircraft();
        batch1[0].altitude = 50;
        let mut batch2 = sample_data::sample_aircraft();
        batch2[0].altitude = 80;

        tx.send(batch1).unwrap();
        tx.send(batch2).unwrap();
        g.drain_adsb();

        assert_eq!(g.aircraft["a12300"].altitude, 80, "should use latest batch only");
    }

    #[test]
    fn test_commit_command_altitude() {
        let mut g = make_game();
        g.selected_icao = Some("a12300".to_string());
        g.cmd_buf = "A80".to_string();
        g.commit_command();

        assert_eq!(g.aircraft["a12300"].cleared_altitude, Some(80));
        assert!(g.aircraft["a12300"].simulated);
        assert!(g.cmd_buf.is_empty());
    }

    #[test]
    fn test_commit_command_heading() {
        let mut g = make_game();
        g.selected_icao = Some("a12300".to_string());
        g.cmd_buf = "H270".to_string();
        g.commit_command();

        assert_eq!(g.aircraft["a12300"].cleared_heading, Some(270.0));
        assert!(g.aircraft["a12300"].simulated);
    }

    #[test]
    fn test_commit_command_invalid_ignored() {
        let mut g = make_game();
        g.selected_icao = Some("a12300".to_string());
        let before_alt = g.aircraft["a12300"].cleared_altitude;
        g.cmd_buf = "GARBAGE".to_string();
        g.commit_command();

        assert_eq!(g.aircraft["a12300"].cleared_altitude, before_alt);
        assert!(!g.aircraft["a12300"].simulated);
    }

    #[test]
    fn test_commit_command_heading_out_of_range_ignored() {
        let mut g = make_game();
        g.selected_icao = Some("a12300".to_string());
        g.cmd_buf = "H400".to_string(); // invalid heading
        g.commit_command();

        assert!(g.aircraft["a12300"].cleared_heading.is_none());
    }

    #[test]
    fn test_commit_command_no_selection_is_noop() {
        let mut g = make_game();
        g.selected_icao = None;
        g.cmd_buf = "A150".to_string();
        g.commit_command(); // should not panic
        assert!(g.cmd_buf.is_empty());
    }

    #[test]
    fn test_find_clicked_hits_blip() {
        let g = make_game();
        // AAL123 is at 40.95, -73.78 — find its screen position
        let (sx, sy) = g.camera.world_to_screen(40.95, -73.78);
        let hit = g.find_clicked(sx, sy);
        assert_eq!(hit.as_deref(), Some("a12300"));
    }

    #[test]
    fn test_find_clicked_misses_outside_radius() {
        let g = make_game();
        let (sx, sy) = g.camera.world_to_screen(40.95, -73.78);
        // Click 20px away — beyond CLICK_RADIUS_PX (12px)
        let miss = g.find_clicked(sx + 20.0, sy + 20.0);
        assert!(miss.is_none());
    }

    #[test]
    fn test_selection_cleared_on_escape() {
        let mut g = make_game();
        g.selected_icao = Some("a12300".to_string());
        g.cmd_buf = "A".to_string();
        g.update(&InputState { key_escape: true, ..Default::default() }, 800.0, 600.0, 0.016);
        assert!(g.selected_icao.is_none());
        assert!(g.cmd_buf.is_empty());
    }

    #[test]
    fn test_dead_reckoning_advances_position() {
        let mut g = make_game();
        g.aircraft.get_mut("a12300").unwrap().simulated = true;
        let lat_before = g.aircraft["a12300"].latitude;
        // AAL123 heading 180 (south) — latitude should decrease
        g.update(&default_input(), 800.0, 600.0, 1.0);
        assert!(g.aircraft["a12300"].latitude < lat_before);
    }

    #[test]
    fn test_cmd_buf_built_from_chars() {
        let mut g = make_game();
        g.selected_icao = Some("a12300".to_string());
        g.update(&InputState { chars_pressed: vec!['A', '8', '0'], ..Default::default() }, 800.0, 600.0, 0.016);
        assert_eq!(g.cmd_buf, "A80");
    }

    #[test]
    fn test_cmd_buf_backspace() {
        let mut g = make_game();
        g.selected_icao = Some("a12300".to_string());
        g.cmd_buf = "A15".to_string();
        g.update(&InputState { key_backspace: true, ..Default::default() }, 800.0, 600.0, 0.016);
        assert_eq!(g.cmd_buf, "A1");
    }

    #[test]
    fn test_drain_adsb_sets_lerp_from() {
        let mut g = make_game();
        let (tx, rx) = std::sync::mpsc::channel();
        g.adsb_rx = Some(rx);

        let orig_lat = g.aircraft["a12300"].latitude;
        let update = Aircraft {
            icao: "a12300".to_string(), callsign: "AAL123".to_string(),
            latitude: 41.0, longitude: -73.78, heading: 180.0, altitude: 100, speed: 240,
            ..Default::default()
        };
        tx.send(vec![update]).unwrap();
        g.drain_adsb();

        let ac = &g.aircraft["a12300"];
        assert_eq!(ac.lerp_t, 0.0, "lerp_t resets to 0 on update");
        assert_eq!(ac.lerp_from, Some((orig_lat, -73.78, 180.0)), "lerp_from captures pre-update position");
        assert_eq!(ac.latitude, 41.0, "latitude updated to new ADS-B value");
    }

    #[test]
    fn test_live_aircraft_lerp_t_advances() {
        let mut g = make_game();
        // AAL123 is live (simulated=false) — advance() should increment lerp_t
        g.update(&default_input(), 800.0, 600.0, 0.5);
        assert!((g.aircraft["a12300"].lerp_t - 0.5).abs() < 0.001);
        // raw position should not change
        assert_eq!(g.aircraft["a12300"].latitude, 40.95);
    }

    #[test]
    fn test_rendered_pos_no_lerp() {
        let ac = Aircraft {
            latitude: 40.95, longitude: -73.78, heading: 90.0,
            lerp_from: None, ..Default::default()
        };
        assert_eq!(ac.rendered_pos(), (40.95, -73.78, 90.0));
    }

    #[test]
    fn test_rendered_pos_lerp_at_t0() {
        let ac = Aircraft {
            latitude: 41.0, longitude: -73.70, heading: 100.0,
            lerp_from: Some((40.95, -73.78, 80.0)),
            lerp_t: 0.0,
            ..Default::default()
        };
        let (lat, lon, hdg) = ac.rendered_pos();
        assert!((lat - 40.95).abs() < 0.0001, "at t=0 should be at lerp_from lat");
        assert!((lon - (-73.78)).abs() < 0.0001, "at t=0 should be at lerp_from lon");
        assert!((hdg - 80.0).abs() < 0.01, "at t=0 should be at lerp_from heading");
    }

    #[test]
    fn test_rendered_pos_lerp_at_completion() {
        use crate::radar::LERP_DURATION;
        let ac = Aircraft {
            latitude: 41.0, longitude: -73.70, heading: 100.0,
            lerp_from: Some((40.95, -73.78, 80.0)),
            lerp_t: LERP_DURATION,
            ..Default::default()
        };
        let (lat, lon, hdg) = ac.rendered_pos();
        assert!((lat - 41.0).abs() < 0.0001, "at t=LERP_DURATION should be at target lat");
        assert!((lon - (-73.70)).abs() < 0.0001);
        assert!((hdg - 100.0).abs() < 0.01);
    }

    #[test]
    fn test_rendered_pos_lerp_midpoint() {
        use crate::radar::LERP_DURATION;
        let ac = Aircraft {
            latitude: 41.0, longitude: -74.0, heading: 90.0,
            lerp_from: Some((40.0, -74.0, 10.0)),
            lerp_t: LERP_DURATION / 2.0,
            ..Default::default()
        };
        let (lat, _, hdg) = ac.rendered_pos();
        assert!((lat - 40.5).abs() < 0.001, "midpoint lerp should be halfway");
        assert!((hdg - 50.0).abs() < 0.01, "heading lerp midpoint (10→90 = 50 at t=0.5)");
    }

    #[test]
    fn test_cmd_buf_enter_commits() {
        let mut g = make_game();
        g.selected_icao = Some("a12300".to_string());
        g.cmd_buf = "A80".to_string();
        g.update(&InputState { key_enter: true, ..Default::default() }, 800.0, 600.0, 0.016);
        assert_eq!(g.aircraft["a12300"].cleared_altitude, Some(80));
        assert!(g.cmd_buf.is_empty());
    }
}
