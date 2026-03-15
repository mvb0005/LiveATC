#[derive(Debug, Clone)]
pub struct Waypoint {
    pub id: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone)]
pub struct Aircraft {
    pub callsign: String,
    pub latitude: f64,
    pub longitude: f64,
    /// Magnetic heading, degrees (0 = North, clockwise)
    pub heading: f32,
    /// Altitude in hundreds of feet (350 = FL350)
    pub altitude: i32,
    /// Ground speed in knots
    pub speed: i32,
    /// Assigned/target altitude in hundreds of feet, if different from current
    pub target_altitude: Option<i32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aircraft_creation() {
        let ac = Aircraft {
            callsign: "AAL123".to_string(),
            latitude: 40.0,
            longitude: -74.0,
            heading: 270.0,
            altitude: 110,
            speed: 250,
            target_altitude: Some(80),
        };
        assert_eq!(ac.callsign, "AAL123");
        assert_eq!(ac.altitude, 110);
    }

    #[test]
    fn test_waypoint_creation() {
        let wp = Waypoint { id: "CAMRN".to_string(), latitude: 40.98, longitude: -73.77 };
        assert_eq!(wp.id, "CAMRN");
    }
}
