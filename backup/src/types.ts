export interface Airport {
    iata: string;
    name: string;
    city: string;
    state: string;
    lat: number;
    lon: number;
    icao?: string;  // Adding ICAO code for runway lookups
}

export interface Runway {
    id: string;
    airport_ident: string;
    length_ft: number;
    width_ft: number;
    surface: string;
    lighted: boolean;
    closed: boolean;
    le_ident: string;
    le_latitude_deg: number;
    le_longitude_deg: number;
    he_ident: string;
    he_latitude_deg: number;
    he_longitude_deg: number;
}

export interface OpenSkyFlight {
    icao24: string;
    callsign: string;
    origin_country: string;
    time_position: number;
    last_contact: number;
    longitude: number;
    latitude: number;
    baro_altitude: number;
    on_ground: boolean;
    velocity: number;
    true_track: number;
    vertical_rate: number;
    sensors: number[];
    geo_altitude: number;
    squawk: string;
    spi: boolean;
    position_source: number;
}