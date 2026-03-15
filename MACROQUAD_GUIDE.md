# Macroquad Guide for LiveATC Development

## Overview
Macroquad is a Rust-based 2D game framework that's perfect for our air traffic control simulation. This guide covers the essential concepts and patterns we use in the LiveATC project.

## Table of Contents
1. [Basic Setup](#basic-setup)
2. [Main Loop Structure](#main-loop-structure)
3. [Drawing Functions](#drawing-functions)
4. [Input Handling](#input-handling)
5. [Camera and Zoom](#camera-and-zoom)
6. [Coordinate Systems](#coordinate-systems)
7. [Testing Considerations](#testing-considerations)
8. [Common Patterns](#common-patterns)
9. [Debugging Tips](#debugging-tips)

## Basic Setup

### Project Structure
```rust
// Cargo.toml
[dependencies]
macroquad = "0.4"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.0", features = ["full"] }
reqwest = { version = "0.11", features = ["json"] }
csv = "1.3"
geo = "0.27"
```

### Main Entry Point
```rust
use macroquad::prelude::*;

#[macroquad::main("LiveATC")]
async fn main() {
    // Initialize game state
    let mut game_state = GameState::new(40.6413, -73.7781, 0.5);
    
    loop {
        // Clear screen
        clear_background(Color::new(0.1, 0.1, 0.1, 1.0));
        
        // Update game state
        game_state.update();
        
        // Render everything
        game_state.render();
        
        // Wait for next frame
        next_frame().await
    }
}
```

## Main Loop Structure

### Game State Pattern
```rust
pub struct GameState {
    pub radar_display: RadarDisplay,
    pub airport_renderer: AirportRenderer,
    pub last_mouse_pos: Option<(f32, f32)>,
}

impl GameState {
    pub fn update(&mut self) {
        // Handle input
        self.handle_input();
        
        // Update game logic
        self.radar_display.update_center();
    }
    
    pub fn render(&self) {
        // Render in order (back to front)
        self.radar_display.render();
        self.airport_renderer.render();
        self.render_ui();
    }
}
```

## Drawing Functions

### Basic Shapes
```rust
// Circles
draw_circle(x, y, radius, color);
draw_circle_lines(x, y, radius, thickness, color);

// Lines
draw_line(x1, y1, x2, y2, thickness, color);

// Rectangles
draw_rectangle(x, y, width, height, color);
draw_rectangle_lines(x, y, width, height, thickness, color);

// Polygons
let points = [(x1, y1), (x2, y2), (x3, y3)];
draw_polygon(&points, color);

// Text
draw_text(text, x, y, font_size, color);
```

### Colors
```rust
// Predefined colors
WHITE, BLACK, RED, GREEN, BLUE, YELLOW, GRAY

// Custom colors
Color::new(r, g, b, a)  // RGBA values 0.0-1.0
Color::new(0.0, 0.8, 0.0, 0.4)  // Semi-transparent green
```

### Screen Dimensions
```rust
let width = screen_width();
let height = screen_height();
let center_x = screen_width() / 2.0;
let center_y = screen_height() / 2.0;
```

## Input Handling

### Mouse Input
```rust
// Mouse position
let mouse_pos = mouse_position();  // Returns (x, y)

// Mouse buttons
if is_mouse_button_down(MouseButton::Left) {
    // Left mouse button is held down
}

if is_mouse_button_pressed(MouseButton::Right) {
    // Right mouse button was just pressed
}

// Mouse wheel
let wheel = mouse_wheel();  // Returns (x_delta, y_delta)
if wheel.1 != 0.0 {
    // Vertical scroll detected
}
```

### Keyboard Input
```rust
// Key states
if is_key_down(KeyCode::W) {
    // W key is held down
}

if is_key_pressed(KeyCode::Space) {
    // Space key was just pressed
}

// Common key codes
KeyCode::W, KeyCode::A, KeyCode::S, KeyCode::D
KeyCode::Space, KeyCode::Enter, KeyCode::Escape
KeyCode::R, KeyCode::T, KeyCode::Tab
```

## Camera and Zoom

### Manual Camera System (Our Approach)
```rust
pub struct Camera {
    pub scale: f32,
    pub pan_x: f32,
    pub pan_y: f32,
    pub center_x: f32,
    pub center_y: f32,
}

impl Camera {
    // Convert world coordinates to screen coordinates
    pub fn world_to_screen(&self, world_x: f32, world_y: f32) -> (f32, f32) {
        let screen_x = self.center_x + world_x * self.scale + self.pan_x;
        let screen_y = self.center_y - world_y * self.scale + self.pan_y;
        (screen_x, screen_y)
    }
    
    // Handle zoom towards mouse position
    pub fn handle_zoom(&mut self, delta: f32) {
        let old_scale = self.scale;
        
        // Apply zoom
        if delta > 0.0 {
            self.scale *= 1.1;
        } else {
            self.scale *= 0.9;
        }
        
        // Clamp zoom
        self.scale = self.scale.max(0.1).min(10.0);
        
        // Adjust pan to zoom towards mouse
        let mouse_pos = mouse_position();
        let scale_ratio = self.scale / old_scale;
        
        let world_x_before = (mouse_pos.0 - self.center_x - self.pan_x) / old_scale;
        let world_y_before = (mouse_pos.1 - self.center_y - self.pan_y) / old_scale;
        
        let world_x_after = (mouse_pos.0 - self.center_x - self.pan_x) / self.scale;
        let world_y_after = (mouse_pos.1 - self.center_y - self.pan_y) / self.scale;
        
        self.pan_x += (world_x_before - world_x_after) * self.scale;
        self.pan_y += (world_y_before - world_y_after) * self.scale;
    }
}
```

### Alternative: Macroquad Camera (Not Used in Our Project)
```rust
// Macroquad has built-in camera support, but we use manual approach
// for more control over zoom behavior
set_camera(&Camera2D {
    target: vec2(0.0, 0.0),
    zoom: vec2(1.0, 1.0),
    ..Default::default()
});
```

## Coordinate Systems

### Geographic to Screen Conversion
```rust
impl RadarDisplay {
    fn lat_lon_to_screen(&self, lat: f64, lon: f64) -> (f32, f32) {
        // Convert to nautical miles from center
        let nm_per_deg_lat = 60.0;
        let nm_per_deg_lon = 60.0 * lat.cos();
        
        let x_nm = (lon - self.center_lon) * nm_per_deg_lon;
        let y_nm = (lat - self.center_lat) * nm_per_deg_lat;
        
        // Convert to pixels using base scale
        let x_px = (x_nm / self.scale) as f32;
        let y_px = (y_nm / self.scale) as f32;
        
        // Apply camera scaling and pan
        let scaled_x = x_px * self.camera_scale;
        let scaled_y = y_px * self.camera_scale;
        
        (self.center_x + scaled_x + self.pan_x, self.center_y - scaled_y + self.pan_y)
    }
}
```

### Screen Coordinate System
- **Origin**: Top-left corner (0, 0)
- **X-axis**: Left to right (0 to screen_width())
- **Y-axis**: Top to bottom (0 to screen_height())
- **Center**: (screen_width()/2, screen_height()/2)

## Testing Considerations

### Macroquad Context Issues
Many Macroquad functions require a running context and will panic in tests:

```rust
// ❌ This will panic in tests
#[test]
fn bad_test() {
    let mouse_pos = mouse_position();  // Panics!
    let width = screen_width();        // Panics!
}

// ✅ This works in tests
#[test]
fn good_test() {
    let radar = RadarDisplay::new(40.0, -74.0, 0.5);
    assert_eq!(radar.center_x, 0.0);
    
    // Test pure functions without Macroquad dependencies
    let (x, y) = radar.lat_lon_to_screen(40.0, -74.0);
    assert!((x - radar.center_x).abs() < 1.0);
}
```

### Testing Strategies
1. **Unit Tests**: Test pure functions without Macroquad dependencies
2. **Integration Tests**: Test complete workflows
3. **Manual Testing**: Use debug output and visual indicators

## Common Patterns

### Debug Output
```rust
// Console debugging
println!("Debug: x={:.2}, y={:.2}", x, y);

// On-screen debugging
draw_text(&format!("Debug: {}", value), 10.0, 10.0, 16.0, WHITE);
```

### Animation
```rust
// Time-based animation
let time = get_time();
let angle = (time * 0.5) % (2.0 * std::f64::consts::PI);
let x = center_x + radius * angle.cos() as f32;
let y = center_y + radius * angle.sin() as f32;
```

### State Management
```rust
// Track previous state for smooth interactions
pub struct GameState {
    pub last_mouse_pos: Option<(f32, f32)>,
    pub last_frame_time: f64,
}

impl GameState {
    pub fn update(&mut self) {
        let current_time = get_time();
        let delta_time = current_time - self.last_frame_time;
        self.last_frame_time = current_time;
        
        // Use delta_time for frame-rate independent updates
    }
}
```

## Debugging Tips

### Visual Debugging
```rust
// Show mouse position
let mouse_pos = mouse_position();
draw_text(&format!("Mouse: ({:.1}, {:.1})", mouse_pos.0, mouse_pos.1), 
          10.0, 30.0, 12.0, WHITE);

// Show frame rate
let fps = 1.0 / get_frame_time();
draw_text(&format!("FPS: {:.1}", fps), 10.0, 50.0, 12.0, WHITE);

// Show game state
draw_text(&format!("Zoom: {:.2}x", zoom_factor), 10.0, 70.0, 12.0, WHITE);
```

### Console Debugging
```rust
// Conditional debug output
#[cfg(debug_assertions)]
println!("Debug: {}", value);

// Debug levels
const DEBUG_LEVEL: u8 = 1;
if DEBUG_LEVEL >= 2 {
    println!("Detailed debug: {}", detailed_value);
}
```

### Performance Monitoring
```rust
// Measure frame time
let start_time = get_time();
// ... expensive operations ...
let elapsed = get_time() - start_time;
if elapsed > 0.016 {  // More than 16ms (60 FPS)
    println!("Slow frame: {:.3}ms", elapsed * 1000.0);
}
```

## Best Practices

### 1. Modular Design
- Separate rendering from game logic
- Use clear interfaces between modules
- Keep Macroquad dependencies isolated

### 2. Error Handling
```rust
// Handle potential panics gracefully
let result = std::panic::catch_unwind(|| {
    // Potentially panicking code
});

match result {
    Ok(value) => value,
    Err(_) => {
        println!("Warning: Operation failed");
        default_value
    }
}
```

### 3. Performance
- Minimize allocations in the main loop
- Cache expensive calculations
- Use `const` for unchanging values

### 4. Code Organization
```rust
// Group related functionality
mod radar {
    pub struct RadarDisplay { /* ... */ }
    impl RadarDisplay { /* ... */ }
}

mod airports {
    pub struct AirportRenderer { /* ... */ }
    impl AirportRenderer { /* ... */ }
}

mod game {
    pub struct GameState { /* ... */ }
    impl GameState { /* ... */ }
}
```

## Common Issues and Solutions

### Issue: Elements Moving Diagonally Instead of Scaling
**Cause**: Incorrect coordinate transformation
**Solution**: Ensure zoom affects scale, not position

### Issue: Tests Panic with Macroquad Functions
**Cause**: Calling Macroquad functions outside of main loop
**Solution**: Test pure functions or mock Macroquad dependencies

### Issue: Inconsistent Frame Rates
**Cause**: Blocking operations in main loop
**Solution**: Use `next_frame().await` and avoid blocking calls

### Issue: Memory Leaks
**Cause**: Not properly managing resources
**Solution**: Use RAII patterns and avoid unnecessary allocations

## Resources

- [Macroquad Documentation](https://docs.rs/macroquad/)
- [Macroquad Examples](https://github.com/not-fl3/macroquad/tree/master/examples)
- [Rust Game Development](https://rust-gamedev.github.io/)

## Project-Specific Notes

### LiveATC Implementation
- Uses manual camera system for precise zoom control
- Implements geographic coordinate conversion
- Focuses on professional ATC interface styling
- Emphasizes smooth, responsive interactions

### Future Enhancements
- Consider using Macroquad's built-in camera for simpler cases
- Implement texture atlases for better performance
- Add audio support for ATC communications
- Integrate with real-time flight data APIs

