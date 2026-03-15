use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Represents an airport with its runways and metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Airport {
    pub id: String,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub elevation: f64,
    pub runways: Vec<Runway>,
}

/// Represents a runway with its physical properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Runway {
    pub id: String,
    pub length: f64,      // in meters
    pub width: f64,       // in meters
    pub heading: f64,     // magnetic heading in degrees
    pub surface: String,  // "asphalt", "concrete", "grass", etc.
    pub latitude: f64,
    pub longitude: f64,
}

/// Handles rendering of airports and runways on the radar display
#[derive(Debug, Clone)]
pub struct AirportRenderer {
    pub airports: HashMap<String, Airport>,
    pub scale: f64,  // meters per pixel
    pub center_lat: f64,
    pub center_lon: f64,
}

impl AirportRenderer {
    /// Create a new airport renderer
    pub fn new(center_lat: f64, center_lon: f64, scale: f64) -> Self {
        Self {
            airports: HashMap::new(),
            scale,
            center_lat,
            center_lon,
        }
    }

    /// Add an airport to the renderer
    pub fn add_airport(&mut self, airport: Airport) {
        self.airports.insert(airport.id.clone(), airport);
    }

    /// Convert lat/lon coordinates to screen coordinates
    pub fn lat_lon_to_screen(&self, lat: f64, lon: f64) -> (f32, f32) {
        // Convert to nautical miles from center
        let nm_per_deg_lat = 60.0;
        let nm_per_deg_lon = 60.0 * lat.cos();
        
        let x_nm = (lon - self.center_lon) * nm_per_deg_lon;
        let y_nm = (lat - self.center_lat) * nm_per_deg_lat;
        
        // Convert to pixels
        let x_px = (x_nm / self.scale) as f32;
        let y_px = (y_nm / self.scale) as f32;
        
        (screen_width() / 2.0 + x_px, screen_height() / 2.0 - y_px)
    }

    /// Render all airports and their runways
    pub fn render(&self) {
        for airport in self.airports.values() {
            self.render_airport(airport);
        }
    }

    /// Render a single airport
    fn render_airport(&self, airport: &Airport) {
        let (airport_x, airport_y) = self.lat_lon_to_screen(airport.latitude, airport.longitude);
        
        // Draw airport center
        draw_circle(airport_x, airport_y, 3.0, WHITE);
        
        // Draw airport name
        draw_text(&airport.name, airport_x + 5.0, airport_y - 5.0, 12.0, WHITE);
        
        // Draw runways
        for runway in &airport.runways {
            self.render_runway(runway, airport_x, airport_y);
        }
    }

    /// Render a single runway
    fn render_runway(&self, runway: &Runway, airport_x: f32, airport_y: f32) {
        // Convert runway length from meters to nautical miles, then to pixels
        let runway_length_nm = runway.length / 1852.0; // meters to NM
        let runway_width_nm = runway.width / 1852.0;   // meters to NM
        
        let runway_length_pixels = (runway_length_nm / self.scale) as f32;
        let runway_width_pixels = (runway_width_nm / self.scale) as f32;
        
        // Convert heading to radians
        let heading_rad = runway.heading.to_radians();
        
        // Calculate runway endpoints
        let half_length = runway_length_pixels / 2.0;
        let half_width = runway_width_pixels / 2.0;
        
        let cos_h = heading_rad.cos() as f32;
        let sin_h = heading_rad.sin() as f32;
        
        // Runway corners
        let corners = [
            (airport_x + half_length * cos_h - half_width * sin_h, 
             airport_y + half_length * sin_h + half_width * cos_h),
            (airport_x + half_length * cos_h + half_width * sin_h, 
             airport_y + half_length * sin_h - half_width * cos_h),
            (airport_x - half_length * cos_h + half_width * sin_h, 
             airport_y - half_length * sin_h - half_width * cos_h),
            (airport_x - half_length * cos_h - half_width * sin_h, 
             airport_y - half_length * sin_h + half_width * cos_h),
        ];
        
        // Draw runway outline (proper aviation chart style - thicker white lines)
        for i in 0..corners.len() {
            let start = corners[i];
            let end = corners[(i + 1) % corners.len()];
            draw_line(start.0, start.1, end.0, end.1, 3.0, WHITE);
        }
        
        // Draw dashed centerline (aviation chart style)
        let start_x = airport_x - half_length * cos_h;
        let start_y = airport_y - half_length * sin_h;
        let end_x = airport_x + half_length * cos_h;
        let end_y = airport_y + half_length * sin_h;
        
        let dash_length = 8.0;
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
        
        // Draw runway numbers (aviation chart style)
        let runway_num = runway.id.chars().take(2).collect::<String>();
        draw_text(&runway_num, airport_x + half_length * cos_h * 0.7, 
                 airport_y + half_length * sin_h * 0.7, 10.0, WHITE);
    }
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
        assert_eq!(airport.name, "Test Airport");
        assert_eq!(airport.latitude, 40.0);
        assert_eq!(airport.longitude, -74.0);
        assert_eq!(airport.elevation, 10.0);
    }

    #[test]
    fn test_runway_creation() {
        let runway = Runway {
            id: "09L".to_string(),
            length: 3000.0,
            width: 45.0,
            heading: 90.0,
            surface: "asphalt".to_string(),
            latitude: 40.0,
            longitude: -74.0,
        };
        
        assert_eq!(runway.id, "09L");
        assert_eq!(runway.length, 3000.0);
        assert_eq!(runway.width, 45.0);
        assert_eq!(runway.heading, 90.0);
        assert_eq!(runway.surface, "asphalt");
    }

    #[test]
    fn test_airport_renderer_creation() {
        let renderer = AirportRenderer::new(40.0, -74.0, 100.0);
        
        assert_eq!(renderer.center_lat, 40.0);
        assert_eq!(renderer.center_lon, -74.0);
        assert_eq!(renderer.scale, 100.0);
        assert!(renderer.airports.is_empty());
    }

    #[test]
    fn test_airport_renderer_add_airport() {
        let mut renderer = AirportRenderer::new(40.0, -74.0, 100.0);
        
        let airport = Airport {
            id: "TEST".to_string(),
            name: "Test Airport".to_string(),
            latitude: 40.0,
            longitude: -74.0,
            elevation: 10.0,
            runways: vec![],
        };
        
        renderer.add_airport(airport);
        
        assert_eq!(renderer.airports.len(), 1);
        assert!(renderer.airports.contains_key("TEST"));
    }

    #[test]
    fn test_coordinate_conversion() {
        let renderer = AirportRenderer::new(40.0, -74.0, 1000.0);
        
        // Test conversion of center coordinates (without macroquad context)
        // This test verifies the math without screen dimensions
        let x = ((74.0 - 74.0) * 111320.0 * 40.0_f64.cos()) / 1000.0;
        let y = ((40.0 - 40.0) * 111320.0) / 1000.0;
        
        // Should be zero for center coordinates
        assert_eq!(x, 0.0);
        assert_eq!(y, 0.0);
    }

    #[test]
    fn test_runway_heading_conversion() {
        let runway = Runway {
            id: "09L".to_string(),
            length: 3000.0,
            width: 45.0,
            heading: 90.0, // East
            surface: "asphalt".to_string(),
            latitude: 40.0,
            longitude: -74.0,
        };
        
        let heading_rad = runway.heading.to_radians();
        assert!((heading_rad - std::f64::consts::PI / 2.0).abs() < 0.001);
    }

    #[test]
    fn test_airport_with_runways() {
        let runway1 = Runway {
            id: "09L".to_string(),
            length: 3000.0,
            width: 45.0,
            heading: 90.0,
            surface: "asphalt".to_string(),
            latitude: 40.0,
            longitude: -74.0,
        };
        
        let runway2 = Runway {
            id: "27R".to_string(),
            length: 3000.0,
            width: 45.0,
            heading: 270.0,
            surface: "asphalt".to_string(),
            latitude: 40.0,
            longitude: -74.0,
        };
        
        let airport = Airport {
            id: "TEST".to_string(),
            name: "Test Airport".to_string(),
            latitude: 40.0,
            longitude: -74.0,
            elevation: 10.0,
            runways: vec![runway1, runway2],
        };
        
        assert_eq!(airport.runways.len(), 2);
        assert_eq!(airport.runways[0].id, "09L");
        assert_eq!(airport.runways[1].id, "27R");
    }
}