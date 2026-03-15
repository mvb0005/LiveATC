# Time-Travel Recording and Playback

> **Status: In Development — Design Phase**
> This feature has not yet been implemented. This document describes the intended design and will be updated as development progresses.

---

## Overview

LiveATC will support recording all ADS-B traffic to disk and replaying it later. A player will be able to load any recording, scrub to any point in time, and run a full ATC session against real historical traffic from that exact moment and place. Recordings are self-contained files that can be named, shared, and replayed by anyone.

This enables two workflows that are not possible with live-only mode:

- **Practice on demand.** Replay a complex scenario (JFK morning rush, weather diversions, parallel approach sequences) as many times as needed.
- **Share scenarios.** Distribute interesting recordings so other players can practice on identical traffic without needing a live connection.

---

## Components

### 1. Recorder

The recorder is a passive background component. It runs alongside the live ADS-B feed and writes every incoming snapshot to disk as it arrives, annotated with a Unix timestamp.

**Primary data file — NDJSON**

One snapshot per line, newline-delimited JSON:

```
{"ts":1741910400,"ac":[{"icao":"A12300","callsign":"AAL123","latitude":40.95,"longitude":-73.78,"heading":180.0,"altitude":110,"speed":240},...]}\n
{"ts":1741910405,"ac":[...]}\n
```

Each line is an independent JSON object, making the format easy to stream, parse, and inspect with standard tools.

**Index file**

Alongside the data file, a small index maps Unix timestamp to byte offset in the data file:

```json
{"1741910400": 0, "1741910405": 312, "1741910410": 621, ...}
```

This allows O(1) random access when seeking to an arbitrary timestamp during playback — no full scan of the data file required.

**File naming convention**

```
recordings/YYYYMMDD_HHMMSS_KJFK.ndjson
recordings/YYYYMMDD_HHMMSS_KJFK.index.json
```

Example: `recordings/20260114_084723_KJFK.ndjson`

**Storage estimates**

At JFK traffic density: ~50–200 aircraft per snapshot, ~100 bytes per aircraft, snapshots every 5 seconds.

- ~720 snapshots/hour
- ~5–15 MB/hour uncompressed

One hour of dense traffic fits in under 15 MB. Storage is not a concern for typical use.

**Integration point:** The recorder wraps or taps the existing `mpsc` channel in `adsb.rs`. It receives the same `Vec<Aircraft>` batches that the game already consumes.

---

### 2. Playback

The playback system loads a recording file, seeks to a target timestamp using the index, and feeds the game pre-recorded snapshots on the same 5-second schedule as the live feed.

The existing lerp smoothing system in `radar.rs` requires no changes. It receives `Vec<Aircraft>` on the same interval regardless of source and cannot distinguish live from recorded data.

**Integration point:** `game.rs` currently reads from `mpsc::Receiver<Vec<Aircraft>>` in `drain_adsb()`. The playback reader provides the same interface, so the game loop does not need to know which mode it is running in.

---

## Game Mode

The planned `GameMode` enum models the three states the game can be in:

```rust
enum GameMode {
    Live(mpsc::Receiver<Vec<Aircraft>>),
    Recording { rx: mpsc::Receiver<Vec<Aircraft>>, recorder: Recorder },
    Playback { reader: PlaybackReader, paused: bool, speed: f32 },
}
```

- `Live` — connected to real-time ADS-B feed, no recording.
- `Recording` — connected to real-time feed and writing to disk simultaneously.
- `Playback` — reading from a recording file; no live connection.

---

## Playback UI

During playback, a timeline bar appears at the bottom of the screen:

```
[◀◀] [▶] [▶▶]  [=======|===========]  08:47:23  JAN 14 2026  [→ GO LIVE]
```

Controls from left to right:

- **Rewind** — jump backward in the recording.
- **Play / Pause** — toggle playback.
- **Fast-forward** — jump forward in the recording.
- **Scrub bar** — click or drag to seek to any point in the recording. The filled portion represents elapsed time; the marker shows current position.
- **Timestamp display** — current time within the recording (UTC).
- **Go Live** button — disconnect from the recording and connect to the real-time ADS-B feed (see below).

**Playback speeds:** 1x (real time), 2x, 4x, 16x

Higher speeds are useful for scanning through a long recording to find traffic of interest before starting a session.

---

## "Go Live from Here" Mode

If the recording being played is recent — within approximately the last 10 minutes — the **Go Live** button becomes active. Clicking it:

1. Disconnects from the recording.
2. Connects to the real-time ADS-B feed.
3. Resumes the game from the current traffic state.

This is useful for starting a session mid-scenario on real traffic that is actively developing, or for practicing on a recording and then continuing with the live feed once comfortable.

For recordings older than ~10 minutes, the Go Live button is present but disabled, since the recorded traffic no longer corresponds to the current real-world state.

---

## Sharing Scenarios

A recording file is a complete, self-contained snapshot of real traffic. It has no external dependencies — loading it does not require a live connection or any specific airport configuration.

Interesting recordings can be:

- Named to describe the scenario (e.g., `20260114_084723_KJFK` for a JFK morning rush session).
- Distributed as-is (two files: `.ndjson` + `.index.json`).
- Replayed by anyone running LiveATC, producing identical traffic every time.

The format is intentionally plain text and inspectable. Anyone can open the NDJSON file and read the raw aircraft data.

---

## Integration Summary

| File | Change |
|------|--------|
| `adsb.rs` | Recorder taps or wraps the existing `mpsc` sender |
| `game.rs` | `drain_adsb()` abstracted over `GameMode`; playback provides the same `Vec<Aircraft>` interface |
| `radar.rs` | No changes required |

---

## Open Questions

The following are unresolved as of the design phase:

- Should the index file be embedded in the NDJSON file (e.g., as a header line) or always kept as a separate file?
- What compression, if any, should be applied at write time? Gzip would roughly halve storage at minimal CPU cost.
- Should the recorder write continuously or only when explicitly started by the player?
- Maximum recording length before the game prompts to start a new file?

---

*This page will be updated as implementation progresses.*
