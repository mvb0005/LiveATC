import type { OpenSkyFlight } from '../types';

const OPENSKY_API_URL = 'https://opensky-network.org/api';

export async function getFlights(bounds: {
    north: number;
    south: number;
    east: number;
    west: number;
}): Promise<OpenSkyFlight[]> {
    const url = `${OPENSKY_API_URL}/states/all?` + 
        `lamin=${bounds.south}&lomin=${bounds.west}&` +
        `lamax=${bounds.north}&lomax=${bounds.east}`;
    
    try {
        const response = await fetch(url);
        if (!response.ok) {
            throw new Error('Failed to fetch flight data');
        }
        const data = await response.json();
        return data.states.map((state: any[]): OpenSkyFlight => ({
            icao24: state[0],
            callsign: state[1],
            origin_country: state[2],
            time_position: state[3],
            last_contact: state[4],
            longitude: state[5],
            latitude: state[6],
            baro_altitude: state[7],
            on_ground: state[8],
            velocity: state[9],
            true_track: state[10],
            vertical_rate: state[11],
            sensors: state[12],
            geo_altitude: state[13],
            squawk: state[14],
            spi: state[15],
            position_source: state[16]
        }));
    } catch (error) {
        console.error('Error fetching flight data:', error);
        return [];
    }
}