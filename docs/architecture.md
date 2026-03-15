# LiveATC — Architecture

LiveATC is a real-time ATC (Air Traffic Control) simulation game written in Rust using the [Macroquad](https://macroquad.rs/) rendering framework. It ingests live ADS-B aircraft position data from the adsb.lol API, renders a CRT-style radar scope centered on JFK (40.6413° N, 73.7781° W), and lets the player issue clearances to aircraft.

---

## Project Structure

```
src/
  main.rs       Entry point, game loop, input dispatch, screenshot/replay
  game.rs       GameState — owns all runtime state, update/render orchestration
  radar.rs      Aircraft and Waypoint data types, movement logic
  adsb.rs       Background ADS-B poller (adsb.lol, HTTP every 5s)
  input.rs      InputState — frame input, decoupled from Macroquad
  camera.rs     Camera — coordinate transforms, adaptive scale
  airports.rs   Airport and Runway structs (Serialize/Deserialize)
  colors.rs     CRT phosphor-green palette constants
```

Two binaries are defined in `Cargo.toml` and share `main.rs`:

| Binary | Purpose |
|--------|---------|
| `liveatc` | Normal game mode (default) |
| `liveatc-replay` | JSON replay mode — no window required, useful on Windows where you cannot overwrite a running `.exe` |

---

## Data Flow

```
adsb.lol API
     |
     |  HTTP GET every 5s
     v
adsb::spawn_poller()          (background thread)
     |
     |  mpsc::Sender<Vec<Aircraft>>
     v
GameState::drain_adsb()       (called each frame)
     |
     |  merge into HashMap<IcaoHex, Aircraft>
     v
Aircraft::advance(dt)         (called each frame for every aircraft)
     |
     |  lerp between two known positions (live)
     |  dead-reckon + follow clearances (simulated)
     v
GameState::render()           ->  Macroquad draw calls
```

### Pending-Batch Pattern

The ADS-B poller holds each received position batch for one full cycle before releasing it to the game. This guarantees the game always has **two** known positions available (current and previous), enabling smooth lerp interpolation. Without this, the first batch after startup would have no prior position to interpolate from, causing a jump.

---

## Modules

### `main.rs`

Entry point. Owns:
- The Macroquad game loop (`loop { ... next_frame().await }`)
- Frame-level input gathering (delegates to `input.rs`)
- Screenshot saving
- Replay file loading and playback

Constants defined here:
- `CENTER_LAT = 40.6413`, `CENTER_LON = -73.7781` — JFK Airport
- `ADSB_RANGE_NM = 40` — radius of radar coverage

---

### `game.rs`

`GameState` is the top-level runtime struct. It owns:

| Field | Type | Role |
|-------|------|------|
| `camera` | `Camera` | Coordinate transforms |
| `airports` | `HashMap<String, Airport>` | Static airport/runway data |
| `aircraft` | `HashMap<String, Aircraft>` | Live state, keyed by ICAO hex |
| `waypoints` | `Vec<Waypoint>` | Named nav fixes |
| `adsb_rx` | `mpsc::Receiver<...>` | Incoming ADS-B batches |
| `selected_icao` | `Option<String>` | Currently selected aircraft |
| `cmd_buf` | `String` | Partial command string |

Key methods:

- `update(dt, input)` — advance all aircraft, drain ADS-B channel, process input
- `render()` — draw radar scope, airports, aircraft, HUD
- `drain_adsb()` — merge new ADS-B batch into `aircraft` HashMap; removes aircraft that have left the range
- `find_clicked(pos)` — O(n) scan to find aircraft near a screen click
- `commit_command()` — parse and apply the command buffer (altitude/heading clearances)

All rendering sub-functions live in `game.rs` alongside `render()`.

---

### `radar.rs`

Defines the two core data types.

#### `Aircraft`

| Field | Type | Notes |
|-------|------|-------|
| `icao` | `String` | ICAO 24-bit hex identifier |
| `callsign` | `String` | |
| `lat`, `lon` | `f64` | Current position |
| `heading` | `f32` | Degrees magnetic |
| `altitude` | `i32` | Hundreds of feet (e.g. 350 = FL350) |
| `speed` | `i32` | Knots |
| `simulated` | `bool` | True once player issues a clearance |
| `cleared_altitude` | `Option<i32>` | Target altitude from player instruction |
| `cleared_heading` | `Option<f32>` | Target heading from player instruction |
| `climb_acc` | `f32` | Accumulated fractional altitude change |
| `lerp_from` | `Option<(f64, f64, f32)>` | Previous (lat, lon, heading) for interpolation |
| `lerp_t` | `f32` | Interpolation progress [0.0, 1.0] |

Key methods:

- `rendered_pos()` — for **live** aircraft, returns lerp between `lerp_from` and current position using `lerp_t`; for **simulated** aircraft, returns raw position directly
- `advance(dt)` — for **live**: increments `lerp_t`; for **simulated**: dead-reckons position forward using heading/speed, then applies altitude and heading clearances incrementally

#### Live vs. Simulated

Aircraft start as **live**: their positions are sourced entirely from ADS-B data and smoothed via lerp. When the player issues a clearance (altitude or heading), the aircraft becomes **simulated**. From that point, the game owns its movement via dead-reckoning and will no longer merge ADS-B updates for that aircraft's position.

#### `Waypoint`

Named navigation fix with a lat/lon and display label.

---

### `adsb.rs`

Spawns a background thread that polls the adsb.lol API every 5 seconds for all aircraft within `ADSB_RANGE_NM` of the center point.

- Sends results over an `mpsc::channel` to the game thread
- Implements the **pending-batch pattern**: each received batch is held for one cycle, ensuring two positions are always available for interpolation
- Aircraft that have not appeared in recent batches are pruned from the HashMap by `drain_adsb()` using `retain()`

---

### `input.rs`

`InputState` is a plain struct capturing all input relevant to one frame:
- Mouse position and button state
- Keyboard characters typed
- Special key presses (Enter, Escape, Backspace, etc.)

It is fully decoupled from Macroquad. `main.rs` constructs it from Macroquad calls each frame and passes it into `GameState::update()`. This separation enables:

1. **Unit tests** — 45 tests run with no window and no graphics context
2. **Replay mode** — `liveatc-replay` deserializes `InputState` frames from JSON and feeds them directly into `update()`, reproducing sessions deterministically

---

### `camera.rs`

`Camera` handles all coordinate conversion between geographic space and screen space.

**Adaptive scale:**

```
nm_per_pixel = 40 NM / (screen_height / 2)
```

The radar always shows exactly 40 NM from center to edge, regardless of window size. Resizing the window zooms in or out automatically.

Key methods:

- `world_to_screen(lat, lon) -> (f32, f32)` — converts geographic coordinates to pixel coordinates relative to the radar center
- `nm_to_px(nm) -> f32` — converts a distance in nautical miles to pixels at the current scale

---

### `airports.rs`

Static airport and runway data, loaded at startup.

**`Airport`**: name, ICAO code, lat/lon, list of `Runway`s.

**`Runway`**:

| Field | Type |
|-------|------|
| `id` | `String` (e.g. "22L") |
| `length_m` | `f32` |
| `width_m` | `f32` |
| `heading` | `f32` (magnetic degrees) |
| `lat`, `lon` | `f64` (threshold position) |

Both structs derive `Serialize` and `Deserialize` for JSON loading.

---

### `colors.rs`

Named constants for the CRT phosphor-green color palette used throughout the UI.

| Constant | Color | Usage |
|----------|-------|-------|
| `BG` | Near-black | Background |
| `PRIMARY` | Bright green | Live aircraft, primary labels |
| `SECONDARY` | Mid-green | Waypoints, secondary labels |
| `DIM` | Dim green | De-emphasized elements |
| `FAINT` | Very dim green | Background grid lines |
| `RUNWAY` | Green | Runway outlines |
| `AMBER` | Amber/orange | Simulated aircraft, warnings |
| `APPROACH` | Faint green | Extended runway centerlines |
| `HUD` | Green | HUD text and command buffer |

---

## Key Design Decisions

### ICAO Hex as HashMap Key

Each aircraft is keyed by its 24-bit ICAO hex identifier. This gives O(1) lookup for updates and click selection, and makes merge/retain logic straightforward: insert or update on new data, call `retain()` to prune stale entries.

### InputState Decoupled from Macroquad

Macroquad ties input polling to its own event loop, which requires a window and graphics context. By extracting all input into a plain `InputState` struct before passing it to game logic, the core simulation is fully testable without any rendering infrastructure. The project has 45 unit tests that run as `cargo test --bin liveatc --quiet` with no display required.

### Lerp Smoothing with Pending-Batch Delay

ADS-B data arrives in batches every 5 seconds. Rather than jumping aircraft to their new position on each batch, the poller holds each batch one extra cycle. The game then lerps each live aircraft from its previous known position to its current position over the 5-second window, producing smooth continuous motion. This avoids the stutter and visual discontinuity of direct extrapolation.

### Two-Binary Cargo Setup

`Cargo.toml` defines two binaries (`liveatc` and `liveatc-replay`) that share the same `main.rs`. On Windows, a running `.exe` is locked and cannot be overwritten by a build. By shipping a separate replay binary, a developer can run a replay session while rebuilding the main game binary without file-lock conflicts.

---

## Build

```
# Normal game
cargo run

# Replay mode
cargo run --bin liveatc-replay -- path/to/replay.json

# Tests (no window required)
cargo test --bin liveatc
```

A pre-commit hook runs `cargo test --bin liveatc --quiet` before every commit.
