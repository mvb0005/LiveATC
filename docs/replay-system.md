# Replay and Screenshot System

LiveATC has a deterministic replay system. Any sequence of inputs can be recorded as a JSON file and replayed exactly, producing identical screenshots. This is used for automated visual testing and CI.

## Two Binaries

The project builds two binaries from the same source:

- `liveatc` — interactive game with live ADS-B feed
- `liveatc-replay` — headless-compatible replay runner, accepts a `--replay` flag

The reason for two binaries: on Windows, a running `.exe` is locked and cannot be overwritten. Having a separate replay binary means you can run replays without closing the game.

## Running a Replay

```bash
# Basic replay — saves fallback screenshot to replay_output.png
cargo run --bin liveatc-replay -- --replay my_replay.json

# Custom output filename
cargo run --bin liveatc-replay -- --replay my_replay.json --output my_screenshot.png

# If a frame has a screenshot field set, that name is used instead
```

The program exits with code 0 after the last frame.

## Replay File Format

A replay file is a JSON array of `InputState` objects, one per frame. Each object represents the complete input state for that frame.

```json
[
  {
    "key_f12": false,
    "key_enter": false,
    "key_backspace": false,
    "key_escape": false,
    "mouse_pos": [400.0, 300.0],
    "mouse_clicked": false,
    "chars_pressed": [],
    "screenshot": null
  },
  {
    "key_f12": false,
    "key_enter": true,
    "key_backspace": false,
    "key_escape": false,
    "mouse_pos": [400.0, 300.0],
    "mouse_clicked": false,
    "chars_pressed": ["A", "8", "0"],
    "screenshot": "after_a80_command.png"
  }
]
```

### InputState Fields

| Field | Type | Description |
|---|---|---|
| `key_f12` | bool | F12 key pressed this frame |
| `key_enter` | bool | Enter key pressed this frame |
| `key_backspace` | bool | Backspace pressed this frame |
| `key_escape` | bool | Escape pressed this frame |
| `mouse_pos` | `[f32, f32]` | Mouse position as an `[x, y]` float pair |
| `mouse_clicked` | bool | Left mouse button pressed this frame |
| `chars_pressed` | string array | Characters typed this frame, used for command input |
| `screenshot` | string or null | If set, saves a screenshot with this filename after rendering the frame |

All fields except `key_f12` have `#[serde(default)]`. This means replay files recorded before a field was added will deserialize cleanly using false/empty defaults, ensuring forward compatibility.

## Screenshot Saving

Every `save_screenshot(name)` call saves two files to the `screenshots/` directory:

1. **Named file** — the filename exactly as given (e.g. `after_a80_command.png`). Useful as a stable reference for comparisons.
2. **Timestamped file** — a permanent historical record in the format `YYYYMMDD_HHMMSS_branchname.png`.

The OpenGL framebuffer is bottom-to-top, so images are flipped vertically before saving.

### Fallback Screenshot Logic

If no frame in the replay has a `screenshot` field set, the last frame automatically saves a screenshot to the `--output` filename (default: `replay_output.png`).

## Using Replays for Visual Testing

1. Create a replay JSON that drives the game to a specific state.
2. Set the `screenshot` field on the last (or any key) frame.
3. Run the replay to generate a reference image and check it into `screenshots/`.
4. After making changes, re-run the replay and compare the output against the reference to verify visual correctness.

Because the simulation is fully deterministic, the same replay file will always produce the same rendered output given the same build, making it suitable for use in CI pipelines.
