# LiveATC Game Mechanics

LiveATC is an air traffic control simulation set at JFK airport. You monitor live and simulated aircraft on a radar display and issue clearances to manage traffic. This page covers everything you need to understand and use the sim.

---

## Display

The radar uses a CRT phosphor-green aesthetic: near-black background with all elements rendered in greens and amber.

**Coverage:** The radar shows 40 nautical miles (NM) from center to edge. This coverage is constant regardless of window size — the display scales to your resolution so you always see the same airspace.

**Aircraft blips** appear as points with a velocity vector extending ahead, showing where the aircraft will be in 1 minute at its current speed.

**Data blocks** appear next to each blip and contain three lines:

| Line | Content |
|------|---------|
| Top | Callsign |
| Middle | Current altitude in flight levels (FL) and speed in knots |
| Bottom | Target altitude with a `↑` or `↓` arrow if climbing or descending |

Data blocks offset left or right based on which side of the screen the aircraft is on, to reduce clutter near the edges.

**Other symbols:**
- Waypoints are shown as triangle symbols with their ID label.
- Runways are drawn with extended centerline approach paths.
- A north indicator sits at the top center of the display.

---

## Aircraft States

Aircraft are always in one of two states, shown by color.

### Live (bright green)

The aircraft is being tracked via ADS-B. Its position comes from real transponder data and is smoothly interpolated between 5-second updates. You have not issued any clearances to this aircraft — the game is not controlling it.

### Simulated (amber)

You have issued at least one clearance (altitude or heading) to this aircraft. The game now controls its movement via dead-reckoning. It no longer follows ADS-B updates.

Once an aircraft transitions to simulated, it stays simulated for the duration of the session.

---

## Selecting Aircraft

Click anywhere within 12 pixels of a blip to select it. A white selection ring appears around the blip.

The top-right HUD updates to show:
- Callsign
- Status: `[LIVE]` or `[SIM]`
- Current altitude
- Current heading

Click anywhere else on the display or press **Escape** to deselect.

---

## Issuing Clearances

With an aircraft selected, type a command and press **Enter** to issue a clearance. Partial input is shown in the HUD as `> A15_` with a cursor.

**Backspace** removes the last character. Invalid commands (wrong format, out-of-range values) are silently ignored and the input buffer is cleared.

### Altitude Clearance — `A<fl>`

Clears the aircraft to a target altitude in flight levels.

- Format: `A` followed by the flight level number.
- Example: `A150` clears the aircraft to FL150 (15,000 ft).
- Altitude is stored internally in hundreds of feet (150 = 15,000 ft).

### Heading Clearance — `H<hdg>`

Clears the aircraft to fly a specific magnetic heading.

- Format: `H` followed by the heading in degrees.
- Example: `H270` clears the aircraft to fly heading 270 (west).
- Valid range: 0–359. A value of 360 or above is rejected.

Issuing any clearance immediately transitions the aircraft from Live to Simulated.

---

## Dead-Reckoning (Simulated Aircraft)

Once an aircraft is simulated, the game advances its position each frame using the following rules.

**Position update:**

```
dist_nm = speed * dt / 3600
```

The aircraft moves `dist_nm` nautical miles along its current heading each frame.

**Turn rate:** 3 degrees per second (standard rate turn). The aircraft turns toward its cleared heading at this rate and stops exactly at the target — it does not overshoot.

**Climb/descent rate:** approximately 1,000 ft/min (0.167 FL/sec). The aircraft climbs or descends toward its cleared altitude and clamps when it arrives — it does not overshoot.

---

## HUD Elements

| Location | Content |
|----------|---------|
| Top left | Airport ID(s) in the active sector |
| Top right | Selected aircraft info and command input |
| Bottom center | Scale bar (in NM) |
| Bottom left | Controls hint |

---

## Quick Reference

| Action | Input |
|--------|-------|
| Select aircraft | Click within 12px of blip |
| Deselect | Click empty space or Escape |
| Altitude clearance | `A<fl>` then Enter (e.g. `A150`) |
| Heading clearance | `H<hdg>` then Enter (e.g. `H270`) |
| Delete last character | Backspace |
| Cancel input | Enter an invalid command (buffer clears) |
