/// NM visible from the radar center to the top/bottom edge of the screen.
/// Determines the default zoom level; scales automatically with window size.
const VISIBLE_RANGE_NM: f64 = 40.0;

pub struct Camera {
    pub center_lat: f64,
    pub center_lon: f64,
    /// Scale: nautical miles per pixel. Derived from screen height and VISIBLE_RANGE_NM.
    pub nm_per_pixel: f64,
    pub screen_w: f32,
    pub screen_h: f32,
}

impl Camera {
    pub fn new(center_lat: f64, center_lon: f64) -> Self {
        Self {
            center_lat,
            center_lon,
            nm_per_pixel: VISIBLE_RANGE_NM / 300.0, // reasonable fallback before first update_screen
            screen_w: 800.0,
            screen_h: 600.0,
        }
    }

    pub fn update_screen(&mut self, w: f32, h: f32) {
        self.screen_w = w;
        self.screen_h = h;
        self.nm_per_pixel = VISIBLE_RANGE_NM / (h as f64 / 2.0);
    }

    /// Convert a world coordinate to screen pixels.
    pub fn world_to_screen(&self, lat: f64, lon: f64) -> (f32, f32) {
        let nm_per_deg_lat = 60.0;
        let nm_per_deg_lon = 60.0 * self.center_lat.to_radians().cos();

        let dx_nm = (lon - self.center_lon) * nm_per_deg_lon;
        let dy_nm = (lat - self.center_lat) * nm_per_deg_lat;

        let cx = self.screen_w / 2.0;
        let cy = self.screen_h / 2.0;

        (
            cx + (dx_nm / self.nm_per_pixel) as f32,
            cy - (dy_nm / self.nm_per_pixel) as f32, // screen y is inverted
        )
    }

    /// Convert a distance in nautical miles to pixels at the current scale.
    pub fn nm_to_px(&self, nm: f64) -> f32 {
        (nm / self.nm_per_pixel) as f32
    }

    /// Current scale in NM visible from center to the top/bottom screen edge.
    pub fn visible_range_nm(&self) -> f64 {
        (self.screen_h as f64 / 2.0) * self.nm_per_pixel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_world_to_screen_center() {
        let mut cam = Camera::new(40.0, -74.0);
        cam.update_screen(800.0, 600.0);
        let (x, y) = cam.world_to_screen(40.0, -74.0);
        assert!((x - 400.0).abs() < 0.01);
        assert!((y - 300.0).abs() < 0.01);
    }

    #[test]
    fn test_nm_to_px() {
        let mut cam = Camera::new(40.0, -74.0);
        cam.update_screen(800.0, 600.0);
        // at 40 NM range over 300px half-height: 1 NM = 7.5px
        let px = cam.nm_to_px(1.0);
        assert!((px - 7.5).abs() < 0.01);
    }
}
