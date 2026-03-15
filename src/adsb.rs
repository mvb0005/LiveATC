use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde::Deserialize;

use crate::radar::Aircraft;

const POLL_INTERVAL_SECS: u64 = 5;

// ─── API response types ───────────────────────────────────────────────────────

#[derive(Deserialize)]
struct Response {
    ac: Vec<RawAircraft>,
}

#[derive(Deserialize)]
struct RawAircraft {
    hex: String,
    /// Callsign / flight number — may have trailing spaces, may be absent
    flight: Option<String>,
    lat: Option<f64>,
    lon: Option<f64>,
    /// Can be an integer altitude (feet) or the string "ground"
    alt_baro: Option<AltBaro>,
    /// Ground speed in knots
    gs: Option<f64>,
    /// True track (heading) in degrees
    track: Option<f64>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum AltBaro {
    Altitude(i32),
    Ground(()),
}

// ─── Public API ───────────────────────────────────────────────────────────────

/// Spawn a background thread that polls adsb.lol every 5 seconds and sends
/// updated aircraft lists over the returned channel.
///
/// `range_nm` is the radius around `center_lat/lon` to query (max ~250 NM).
pub fn spawn_poller(center_lat: f64, center_lon: f64, range_nm: u32) -> mpsc::Receiver<Vec<Aircraft>> {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("failed to build HTTP client");

        let url = format!(
            "https://api.adsb.lol/v2/lat/{:.4}/lon/{:.4}/dist/{}",
            center_lat, center_lon, range_nm
        );

        loop {
            match client.get(&url).send().and_then(|r| r.json::<Response>()) {
                Ok(resp) => {
                    let aircraft = resp.ac.into_iter().filter_map(parse_aircraft).collect();
                    if tx.send(aircraft).is_err() {
                        break; // receiver dropped, game exited
                    }
                }
                Err(e) => eprintln!("[adsb] fetch error: {e}"),
            }

            thread::sleep(Duration::from_secs(POLL_INTERVAL_SECS));
        }
    });

    rx
}

fn parse_aircraft(ac: RawAircraft) -> Option<Aircraft> {
    let lat = ac.lat?;
    let lon = ac.lon?;

    let callsign = ac.flight
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| ac.hex.to_uppercase());

    let altitude = match ac.alt_baro {
        Some(AltBaro::Altitude(ft)) => ft / 100, // convert feet → flight level hundreds
        _ => 0,
    };

    Some(Aircraft {
        icao: ac.hex.to_uppercase(),
        callsign,
        latitude: lat,
        longitude: lon,
        heading: ac.track.unwrap_or(0.0) as f32,
        altitude,
        speed: ac.gs.unwrap_or(0.0) as i32,
        ..Default::default()
    })
}
