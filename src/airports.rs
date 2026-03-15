use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Airport {
    pub id: String,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub elevation: f64,
    pub runways: Vec<Runway>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Runway {
    pub id: String,
    pub length_m: f64,
    pub width_m: f64,
    pub heading: f64, // magnetic, degrees
    pub latitude: f64,
    pub longitude: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_airport_creation() {
        let airport = Airport {
            id: "TEST".to_string(),
            name: "Test Airport".to_string(),
            latitude: 40.0,
            longitude: -74.0,
            elevation: 10.0,
            runways: vec![],
        };
        assert_eq!(airport.id, "TEST");
        assert_eq!(airport.runways.len(), 0);
    }

    #[test]
    fn test_runway_heading_radians() {
        let runway = Runway {
            id: "09L".to_string(),
            length_m: 3000.0,
            width_m: 45.0,
            heading: 90.0,
            latitude: 40.0,
            longitude: -74.0,
        };
        let rad = runway.heading.to_radians();
        assert!((rad - std::f64::consts::FRAC_PI_2).abs() < 0.001);
    }
}
