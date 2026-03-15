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