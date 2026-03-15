use macroquad::prelude::Color;

/// CRT phosphor green palette — crisp, no bloom or artifacts.
/// Everything is a shade of green except amber warnings and off-white runways.

/// Near-black background with a faint green tint
pub const BG: Color            = Color { r: 0.02, g: 0.04, b: 0.02, a: 1.0 };

/// Bright phosphor green — callsigns, aircraft blips, primary labels
pub const PRIMARY: Color       = Color { r: 0.20, g: 1.00, b: 0.35, a: 1.0 };

/// Mid-green — waypoint labels, secondary text
pub const SECONDARY: Color     = Color { r: 0.10, g: 0.70, b: 0.22, a: 1.0 };

/// Dim green — range ring circles, compass lines
pub const DIM: Color           = Color { r: 0.05, g: 0.40, b: 0.12, a: 0.7 };

/// Very faint green — range ring fill, subtle grid
pub const FAINT: Color         = Color { r: 0.03, g: 0.20, b: 0.06, a: 0.35 };

/// Mid-bright green — runways, airport markers
pub const RUNWAY: Color        = Color { r: 0.15, g: 0.85, b: 0.30, a: 1.0 };

/// Amber — target altitude arrows, caution indicators
pub const AMBER: Color         = Color { r: 1.00, g: 0.78, b: 0.00, a: 1.0 };

/// Approach path extended centerlines — faint, guidance only
pub const APPROACH: Color      = Color { r: 0.04, g: 0.30, b: 0.10, a: 0.50 };

/// HUD text — subtle, doesn't compete with radar content
pub const HUD: Color           = Color { r: 0.08, g: 0.55, b: 0.18, a: 0.85 };
