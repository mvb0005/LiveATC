# Aircraft Data Model

This page documents the `Aircraft` struct, lerp-based position smoothing for live ADS-B traffic, and dead-reckoning for simulated (player-controlled) aircraft.

---

## The Aircraft Struct

Defined in `src/radar.rs`:

```rust
pub struct Aircraft {
    pub icao: String,              // ICAO 24-bit hex (e.g. "A12300") — HashMap key
    pub callsign: String,          // Flight number or ICAO fallback
    pub latitude: f64,
    pub longitude: f64,
    pub heading: f32,              // Magnetic, degrees (0=N, clockwise)
    pub altitude: i32,             // Hundreds of feet (110 = FL110 = 11,000 ft)
    pub speed: i32,                // Ground speed, knots
    pub simulated: bool,           // False = live ADS-B; True = player-controlled
    pub cleared_altitude: Option<i32>,   // Player-issued altitude target
    pub cleared_heading: Option<f32>,    // Player-issued heading target
    pub climb_acc: f32,            // Fractional accumulator for altitude steps
    pub lerp_from: Option<(f64, f64, f32)>,  // (lat, lon, heading) start of current lerp
    pub lerp_t: f32,               // Seconds elapsed since lerp started
}

pub const LERP_DURATION: f32 = 5.0; // matches the ADS-B poll interval
```

### Field Notes

| Field | Type | Notes |
|---|---|---|
| `icao` | `String` | Primary key in the radar's `HashMap<String, Aircraft>`. Always uppercase hex. |
| `callsign` | `String` | Populated from ADS-B squawk or flight ID; falls back to ICAO if unavailable. |
| `latitude`, `longitude` | `f64` | Canonical position. For live aircraft, this is the latest ADS-B fix — the lerp destination, not the screen position. |
| `heading` | `f32` | Magnetic bearing in degrees, 0 = North, increasing clockwise. |
| `altitude` | `i32` | Flight level units (hundreds of feet). FL110 = `110`. |
| `speed` | `i32` | Ground speed in knots. Used for dead-reckoning. |
| `simulated` | `bool` | Distinguishes live ADS-B aircraft from player-controlled simulated aircraft. |
| `cleared_altitude` | `Option<i32>` | Target altitude assigned by the player. Same units as `altitude`. `None` = no active clearance. |
| `cleared_heading` | `Option<f32>` | Target heading assigned by the player. `None` = no active clearance. |
| `climb_acc` | `f32` | Sub-integer accumulator for altitude changes; prevents precision loss during fractional climb/descent steps. |
| `lerp_from` | `Option<(f64, f64, f32)>` | Lerp origin: `(lat, lon, heading)` at the moment the most recent ADS-B batch was applied. `None` on first contact. |
| `lerp_t` | `f32` | Seconds elapsed since the current lerp began. Advances every frame via `advance()`. |

---

## Altitude Units

Altitude is stored, displayed, and issued in **flight levels** — hundreds of feet.

| Value | Flight Level | Actual Altitude |
|---|---|---|
| `110` | FL110 | 11,000 ft |
| `150` | FL150 | 15,000 ft |
| `350` | FL350 | 35,000 ft |

Player clearances use the same units. Issuing `A150` sets `cleared_altitude = Some(150)`.

---

## Live vs. Simulated Aircraft

### Live (`simulated = false`)

Position data comes from ADS-B transponder reports polled every 5 seconds.

- `latitude`, `longitude`, `heading` hold the **latest received ADS-B values** — these are the lerp destination, not the current screen position.
- `rendered_pos()` interpolates from `lerp_from` toward those values over `LERP_DURATION` seconds.
- `advance(dt)` only increments `lerp_t`.

### Simulated (`simulated = true`)

Position is computed entirely by the game engine each frame via dead-reckoning.

- `latitude`, `longitude`, `heading` are always the current real position.
- `rendered_pos()` returns them directly — no lerp is needed because the position is never stale.
- `advance(dt)` updates position, heading, and altitude each frame.

---

## Lerp Smoothing (Live Aircraft)

### The Problem

ADS-B data arrives approximately every 5 seconds. Snapping directly to each new fix produces visible jumps on the radar display, especially for fast-moving aircraft.

### The Solution: Pending-Batch Pattern

`adsb.rs` holds each incoming batch for one full poll cycle before applying it. This guarantees the game always has two known real-world positions available: the previous fix and the next one.

When `drain_adsb()` applies a new batch to an aircraft:

1. `lerp_from` is set to the aircraft's current rendered position (`rendered_pos()` at that instant).
2. `lerp_t` is reset to `0.0`.

From that point, each frame's `advance(dt)` increments `lerp_t`, and `rendered_pos()` returns a position interpolated between `lerp_from` and the new ADS-B fix.

### Timeline

```
t=0s   batch arrives  →  lerp_from = current screen pos,  lerp_t = 0
t=1s                  →  lerp_t = 1.0,  rendered = 20% toward new pos
t=2.5s                →  lerp_t = 2.5,  rendered = 50% toward new pos
t=5s                  →  lerp_t = 5.0,  rendered = 100% = new ADS-B pos
t=5s   next batch     →  lerp_from = current rendered pos,  lerp_t = 0  (cycle repeats)
```

The result is continuous, smooth movement across the full 5-second window between ADS-B updates.

---

## `rendered_pos()`

Returns the position and heading to use for rendering. For live aircraft this is the lerp-interpolated value; for simulated aircraft it is the raw stored position.

```rust
pub fn rendered_pos(&self) -> (f64, f64, f32) {
    if let Some((from_lat, from_lon, from_hdg)) = self.lerp_from {
        let t = (self.lerp_t / LERP_DURATION).clamp(0.0, 1.0) as f64;
        let lat = from_lat + (self.latitude  - from_lat) * t;
        let lon = from_lon + (self.longitude - from_lon) * t;
        let diff = ((self.heading - from_hdg + 540.0) % 360.0) - 180.0;
        let hdg = (from_hdg + diff * t as f32).rem_euclid(360.0);
        return (lat, lon, hdg);
    }
    (self.latitude, self.longitude, self.heading)
}
```

### Latitude / Longitude

Linear interpolation along both axes. Adequate for the short distances between consecutive ADS-B fixes at typical radar ranges.

### Heading — Shortest-Arc Interpolation

Heading wraps at 360°, so naive linear interpolation produces incorrect results across the 0°/360° boundary. The formula:

```
diff = ((target - from + 540) % 360) - 180
```

This yields the signed shortest angular difference in the range `[-180, +180)`. Examples:

| From | To | diff | Path |
|---|---|---|---|
| 350° | 10° | +20° | through 0°, not 340° backward |
| 10° | 350° | -20° | through 0°, not 340° forward |
| 90° | 270° | +180° | clockwise (ties broken toward positive) |

`rem_euclid(360.0)` normalizes the result back into `[0, 360)`.

---

## `advance(dt: f32)`

Called every frame with the elapsed time in seconds.

### Live Aircraft

```
lerp_t += dt
```

No position update — the ADS-B fix is the authoritative position.

### Simulated Aircraft

#### Position (Dead-Reckoning)

Distance traveled this frame:

```
dist_nm = speed (knots) * dt (seconds) / 3600
```

Applied along the current heading:

```
lat += cos(heading_rad) * dist_nm / 60
lon += sin(heading_rad) * dist_nm / (60 * cos(lat_rad))
```

The longitude divisor accounts for meridian convergence: degrees of longitude represent shorter distances at higher latitudes.

#### Heading

Turns toward `cleared_heading` at a fixed rate of **3°/sec**, clamped so the aircraft never overshoots:

```
turn = clamp(diff, -3.0 * dt, 3.0 * dt)
heading = (heading + turn).rem_euclid(360.0)
```

`diff` uses the same shortest-arc formula as the lerp heading calculation.

#### Altitude

Climbs or descends toward `cleared_altitude` at approximately **0.167 FL/sec** (~1,000 ft/min).

Because altitude is stored as an integer and the per-frame step is fractional at typical frame rates, a `climb_acc` accumulator collects the fractional progress. Integer steps are applied only when the accumulator reaches a whole flight level:

```
climb_acc += 0.167 * dt  (or negative for descent)
steps = floor(climb_acc)
altitude += steps
climb_acc -= steps
```

When `altitude` reaches `cleared_altitude`, both `climb_acc` and the clearance are cleared.

---

## Summary of Rendering Pipeline

```
ADS-B poll (every ~5s)
    └── drain_adsb()
            ├── aircraft.lerp_from = rendered_pos()   // snapshot current screen pos
            └── aircraft.lerp_t = 0
                    │
                    ▼
            advance(dt) each frame
            └── lerp_t += dt
                    │
                    ▼
            rendered_pos()
            └── linear lerp (lat, lon) + shortest-arc lerp (heading)
            └── output → radar blip position on screen
```
