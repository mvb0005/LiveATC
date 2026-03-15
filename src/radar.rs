#[derive(Debug, Clone, Default)]
pub struct Waypoint {
    pub id: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Aircraft {
    /// ICAO 24-bit transponder hex code — unique identifier used as the HashMap key.
    pub icao: String,
    pub callsign: String,
    pub latitude: f64,
    pub longitude: f64,
    /// Magnetic heading, degrees (0 = North, clockwise)
    pub heading: f32,
    /// Altitude in hundreds of feet (110 = FL110 = 11,000 ft)
    pub altitude: i32,
    /// Ground speed in knots
    pub speed: i32,
    /// Whether this aircraft is under player control (diverges from live ADS-B path)
    pub simulated: bool,
    /// Player-issued altitude clearance (hundreds of feet)
    pub cleared_altitude: Option<i32>,
    /// Player-issued heading clearance (degrees)
    pub cleared_heading: Option<f32>,
    /// Fractional accumulator for smooth altitude changes (not displayed)
    pub climb_acc: f32,
}

impl Aircraft {
    /// Advance position by dead-reckoning. Called every frame for all aircraft.
    /// Simulated aircraft additionally follow cleared heading and altitude.
    pub fn advance(&mut self, dt: f32) {
        if self.speed > 0 {
            let dt64 = dt as f64;
            let heading_rad = (self.heading as f64).to_radians();
            let dist_nm = self.speed as f64 / 3600.0 * dt64;
            let nm_per_deg_lat = 60.0;
            let nm_per_deg_lon = 60.0 * self.latitude.to_radians().cos();
            self.latitude  += dist_nm * heading_rad.cos() / nm_per_deg_lat;
            self.longitude += dist_nm * heading_rad.sin() / nm_per_deg_lon;
        }

        if !self.simulated { return; }

        // Turn toward cleared heading at standard rate (3°/s)
        if let Some(target) = self.cleared_heading {
            let diff = ((target - self.heading + 540.0) % 360.0) - 180.0;
            let turn = (3.0 * dt).min(diff.abs()) * diff.signum();
            self.heading = (self.heading + turn).rem_euclid(360.0);
        }

        // Climb/descend toward cleared altitude at ~1000 ft/min (≈ 0.167 FL/sec)
        if let Some(target) = self.cleared_altitude {
            if self.altitude != target {
                self.climb_acc += 0.167 * dt;
                let steps = self.climb_acc as i32;
                if steps > 0 {
                    self.climb_acc -= steps as f32;
                    if target > self.altitude {
                        self.altitude = (self.altitude + steps).min(target);
                    } else {
                        self.altitude = (self.altitude - steps).max(target);
                    }
                }
            } else {
                self.climb_acc = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_ac(heading: f32, speed: i32) -> Aircraft {
        Aircraft { heading, speed, latitude: 40.0, longitude: -74.0, ..Default::default() }
    }

    #[test]
    fn test_aircraft_creation() {
        let ac = Aircraft {
            icao: "a12345".to_string(),
            callsign: "AAL123".to_string(),
            altitude: 110,
            speed: 250,
            ..Default::default()
        };
        assert_eq!(ac.callsign, "AAL123");
        assert_eq!(ac.altitude, 110);
        assert!(!ac.simulated);
    }

    #[test]
    fn test_waypoint_creation() {
        let wp = Waypoint { id: "CAMRN".to_string(), latitude: 40.98, longitude: -73.77, ..Default::default() };
        assert_eq!(wp.id, "CAMRN");
    }

    #[test]
    fn test_advance_north() {
        let mut ac = make_ac(0.0, 3600); // 3600 knots = 1 NM/sec (for easy math)
        let lat_before = ac.latitude;
        ac.advance(1.0);
        assert!(ac.latitude > lat_before, "heading 0 should increase latitude");
        assert!((ac.longitude - (-74.0)).abs() < 0.0001, "heading 0 should not change longitude");
    }

    #[test]
    fn test_advance_east() {
        let mut ac = make_ac(90.0, 3600);
        let lon_before = ac.longitude;
        ac.advance(1.0);
        assert!(ac.longitude > lon_before, "heading 90 should increase longitude");
        assert!((ac.latitude - 40.0).abs() < 0.0001, "heading 90 should not change latitude");
    }

    #[test]
    fn test_advance_zero_speed() {
        let mut ac = make_ac(0.0, 0);
        ac.advance(1.0);
        assert_eq!(ac.latitude, 40.0);
        assert_eq!(ac.longitude, -74.0);
    }

    #[test]
    fn test_simulated_heading_turn() {
        let mut ac = Aircraft {
            heading: 0.0,
            speed: 0,
            simulated: true,
            cleared_heading: Some(90.0),
            ..Default::default()
        };
        ac.advance(1.0); // 1 second = 3° turn
        assert!((ac.heading - 3.0).abs() < 0.01);
    }

    #[test]
    fn test_simulated_heading_turn_clamps_at_target() {
        let mut ac = Aircraft {
            heading: 89.0,
            speed: 0,
            simulated: true,
            cleared_heading: Some(90.0),
            ..Default::default()
        };
        ac.advance(10.0); // 10 seconds would turn 30° but target is only 1° away
        assert!((ac.heading - 90.0).abs() < 0.01);
    }

    #[test]
    fn test_simulated_altitude_climb() {
        let mut ac = Aircraft {
            altitude: 100,
            simulated: true,
            cleared_altitude: Some(200),
            ..Default::default()
        };
        // 0.167 FL/sec × 10s = 1.67 → should gain 1 FL step
        ac.advance(10.0);
        assert!(ac.altitude > 100, "should climb toward cleared altitude");
        assert!(ac.altitude <= 200);
    }

    #[test]
    fn test_simulated_altitude_clamps_at_target() {
        let mut ac = Aircraft {
            altitude: 199,
            simulated: true,
            cleared_altitude: Some(200),
            climb_acc: 0.9,
            ..Default::default()
        };
        ac.advance(10.0);
        assert_eq!(ac.altitude, 200, "should not overshoot target altitude");
    }

    #[test]
    fn test_live_aircraft_ignores_clearances() {
        let mut ac = Aircraft {
            altitude: 100,
            heading: 0.0,
            speed: 0,
            simulated: false, // live — clearances should be ignored
            cleared_altitude: Some(200),
            cleared_heading: Some(90.0),
            ..Default::default()
        };
        ac.advance(100.0);
        assert_eq!(ac.altitude, 100);
        assert_eq!(ac.heading, 0.0);
    }
}
