# ADS-B Data Integration

LiveATC polls real aircraft transponder data from the [adsb.lol](https://adsb.lol) free API, which aggregates feeds from the ADSBexchange v2 network. No API key or account is required.

## API

**Endpoint**

```
GET https://api.adsb.lol/v2/lat/{lat}/lon/{lon}/dist/{nm}
```

Parameters:
- `lat` — center latitude, 4 decimal places
- `lon` — center longitude, 4 decimal places
- `nm` — radius in nautical miles (max ~250 NM)

**Current config**

| Parameter | Value | Notes |
|-----------|-------|-------|
| Center | 40.6413, -73.7781 | JFK airport |
| Radius | 40 NM | — |
| Poll interval | 5 seconds | Matches ASR-9 radar rotation at JFK (~4.8 s) |
| Rate limit | 1 req/s | We poll at 1/5 s, well within limit |

## Response Format

The API returns ADSBx v2 JSON. The relevant fields are under the `ac` array:

```json
{
  "ac": [
    {
      "hex": "a12300",
      "flight": "AAL123  ",
      "lat": 40.95,
      "lon": -73.78,
      "alt_baro": 11000,
      "gs": 240.5,
      "track": 180.0
    }
  ]
}
```

### Field Reference

| Field | Type | Description |
|-------|------|-------------|
| `hex` | string | ICAO 24-bit transponder code. Used as the unique `HashMap` key (uppercased). |
| `flight` | string or absent | Callsign or flight number. May contain trailing spaces. Falls back to uppercased `hex` if absent. |
| `alt_baro` | int, float, `"ground"`, or absent | Barometric altitude in feet. See [Altitude Handling](#altitude-handling) below. |
| `gs` | float | Ground speed in knots. |
| `track` | float | True track (heading) in degrees. |

### Altitude Handling

`alt_baro` is polymorphic and must be deserialized as `Option<serde_json::Value>` to cover all real-world cases:

- Integer (e.g. `11000`) — normal altitude in feet
- Float (e.g. `11000.0`) — treated the same as integer
- String `"ground"` — aircraft is on the ground; stored as altitude 0
- Absent — no altitude data; stored as altitude 0

Altitude is stored internally in hundreds of feet (FL units):

```rust
let altitude_fl = (feet / 100) as i32;
```

### Filtering

Aircraft are discarded from the batch if `lat` or `lon` is absent. There is no position to render without both coordinates.

## Pending-Batch Smoothing

The background fetch thread holds each batch for one full poll cycle before releasing it to the game thread. This ensures the game always has two real, known positions — a "from" and a "to" — for linear interpolation. No extrapolation is ever needed.

```
t= 0s:  fetch batch A  ->  hold as pending
t= 5s:  fetch batch B  ->  release batch A to game,  hold B as pending
t=10s:  fetch batch C  ->  release batch B to game,  hold C as pending
```

The game lerps each aircraft from its position in the released batch toward its position in the next batch, completing the interpolation over `LERP_DURATION = 5 s` (matching the poll interval).

If a fetch fails, the pending batch is not released that cycle. This prevents the game from advancing to a position it doesn't have a follow-up position for yet.

## Error Handling

HTTP errors and JSON parse failures are logged to stderr in the format:

```
[adsb] fetch error: <description>
```

The failed cycle is skipped entirely. The pending batch is held and released on the next successful fetch.
