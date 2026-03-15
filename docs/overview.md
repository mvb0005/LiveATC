# LiveATC — Overview

## What is LiveATC

LiveATC is an Air Traffic Control (ATC) simulation game built in Rust using the Macroquad game framework. It displays live aircraft around JFK airport in real time, sourced from ADS-B transponder data. Aircraft positions update continuously from the live feed, giving the player an accurate picture of actual airspace activity.

The player takes on the role of a controller and can issue altitude and heading clearances to aircraft. Once a clearance is issued, the aircraft transitions from live ADS-B tracking to dead-reckoned simulation — it follows the player's instructions rather than its real-world path. A planned scoring system will compare player decisions against what real ATC actually did.

## Prerequisites

- Rust toolchain (stable) — install via [rustup](https://rustup.rs)
- Internet connection — required for the live ADS-B feed (adsb.lol API)

## How to Run

**Live mode** — pulls real aircraft from the adsb.lol API and displays them centered on JFK:

```
cargo run
```

**Replay mode** — replays a previously recorded session from a JSON file, then exits after the last frame:

```
cargo run --bin liveatc-replay -- --replay <file.json>
```

**Replay with custom screenshot output filename:**

```
cargo run --bin liveatc-replay -- --replay <file.json> --output screenshot.png
```

**Test suite** — runs all unit and integration tests; no window or display required:

```
cargo test
```

The test suite currently covers 45 tests.

## Controls

| Input | Action |
|-------|--------|
| Click aircraft blip | Select aircraft |
| `A<fl>` + Enter | Issue altitude clearance — e.g. `A150` sets FL150 (15,000 ft) |
| `H<hdg>` + Enter | Issue heading clearance — e.g. `H270` sets heading 270° |
| Backspace | Delete last character in the command input |
| Escape | Deselect current aircraft |
| F12 | Save screenshot |

Commands are typed after selecting an aircraft. The prefix determines the clearance type: `A` for altitude (flight level), `H` for heading (degrees).

## Aircraft Colors

| Color | Meaning |
|-------|---------|
| Bright phosphor green | Live aircraft — position sourced from ADS-B, not yet under player control |
| Amber | Simulated aircraft — player has issued at least one clearance; position is now dead-reckoned |

Once a clearance is issued to a live aircraft, it turns amber and begins following player instructions. Its real-world position is no longer tracked.

## Screenshots

Screenshots are saved to the `screenshots/` folder. Each F12 press saves two files:

- A file named with a timestamp and the current git branch name
- A generic file named `screenshot_<timestamp>.png`

The dual-save ensures the latest screenshot is easy to find by timestamp while the branch-named file preserves context for when the screenshot was taken.
