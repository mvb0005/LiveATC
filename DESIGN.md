# LiveATC — Game Design

## Concept

A real-time ATC simulation game where live ADS-B traffic populates the radar.
Aircraft fly themselves until they check in on your frequency — at that point they
become yours to control. Your score is measured against how real ATC handled the
same traffic.

## Core Loop

1. Live ADS-B traffic fills the radar, planes fly their real paths autonomously
2. A plane checks in on your frequency → it becomes simulated, under your control
3. You issue clearances (altitude, heading, speed, approach)
4. The plane follows your instructions, diverging from its real-world path
5. At handoff or landing, your handling is scored against what real ATC did

## Frequency Detection

How we know when a plane joins your frequency:

- **Phase 1 (proxy):** Airspace boundary trigger. When a plane enters a defined
  sector polygon, it auto-transfers to the player. Simple, no audio required.
- **Phase 2 (audio):** Stream LiveATC.net audio + Whisper speech recognition.
  Detect pilot check-ins by callsign ("New York Approach, Delta 421, with you").
  Match callsign against live ADS-B traffic to flip the plane to simulated.
- **Phase 3 (fallback):** If Whisper misses a check-in, the boundary trigger
  catches it as a fallback. Both systems run together.

## Stream Latency Calibration

LiveATC audio runs ~30–60s behind real-time and drifts. To sync audio events
with ADS-B positions:

- **Bootstrap:** ATIS identifier (Alpha, Bravo...) changes are published
  digitally via aviationweather.gov with timestamps. Hearing the identifier on
  audio vs the published change time gives an initial latency estimate.
- **Continuous calibration:** When Whisper detects an altitude/heading clearance,
  note the audio timestamp. Watch for the plane to respond in ADS-B. The delta
  minus typical pilot response time (~5–10s) refines the latency estimate.
  More traffic = faster convergence.
- **HLS metadata (if available):** LiveATC may embed `#EXT-X-PROGRAM-DATE-TIME`
  in HLS manifests. If present, this gives direct wall-clock latency for free.

## Scoring

Scored at the end of each aircraft's time under your control:

- **Separation:** No conflicts with other traffic (hard requirement)
- **Efficiency:** Compare route flown vs real-world route (distance, time, fuel)
- **Sequencing:** Approach spacing vs what real ATC achieved
- **Compliance:** How closely your clearances matched real ATC instructions
  (optional stretch goal — requires good Whisper transcription of ATC side)

Lower deviation from real ATC + no separation violations = high score.

## Architecture

```
adsb.lol REST API ──► adsb::spawn_poller (background thread)
                             │  mpsc channel (Vec<Aircraft> every 5s)
                             ▼
                       GameState::drain_adsb()
                             │
                             ▼
                       Macroquad render loop
```

Services will be split out (with NATS as the message bus) when the Python
audio/Whisper service is introduced in Phase 2. For Phase 1, everything lives
in a single binary with an in-process channel.

**Data source:** [adsb.lol](https://api.adsb.lol) — free, no auth, 1 req/sec
limit. Queried at 5s intervals (matches real ASR-9 radar rotation at JFK).
Endpoint: `GET /v2/lat/{lat}/lon/{lon}/dist/{nm}`

## Phased Roadmap

### Phase 1 — Playable Foundation
- [x] Live ADS-B feed via adsb.lol (5s polling, background thread)
- [x] Aircraft appear on radar from live position updates
- [ ] Aircraft move smoothly between updates (dead-reckoning)
- [ ] Click aircraft to select; issue basic clearances (altitude, heading)
- [ ] Airspace boundary auto-transfers planes to player control
- [ ] Simulated aircraft follow clearances, diverging from live path

### Phase 2 — Service Split + Frequency Awareness
- [ ] Extract ADS-B poller to standalone Rust service, add NATS message bus
- [ ] Stream LiveATC.net audio for configured frequencies
- [ ] Whisper transcription pipeline (near-realtime)
- [ ] Callsign parser — detect check-ins and readbacks
- [ ] Match transcribed callsigns to ADS-B traffic
- [ ] ATIS bootstrap for initial latency estimate

### Phase 3 — Latency Sync
- [ ] ADS-B correlation latency calibration (continuous refinement)
- [ ] HLS manifest timestamp extraction (if available)
- [ ] Sync audio events to ADS-B timeline

### Phase 4 — Scoring
- [ ] Record real-world path for each plane under player control
- [ ] Compute efficiency delta at handoff/landing
- [ ] Separation monitoring and violation detection
- [ ] Score display and session summary

### Phase 5 — Polish
- [ ] Multiple frequencies / sectors
- [ ] Handoff UI between sectors
- [ ] Replay system for reviewing your session
- [ ] Difficulty settings (traffic load, sector size)

## Open Questions

- What airspace boundary defines the default sector? (JFK approach: roughly
  40 NM radius, below FL180)
- How do we handle planes that never check in on audio in Phase 2?
  (boundary fallback covers it, but threshold needs tuning)
- Scoring weight between efficiency, separation, and sequencing — TBD
- LiveATC.net terms of service for programmatic streaming — needs review
