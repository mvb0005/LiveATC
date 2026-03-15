import type { Runway } from '../types';

const OURAIRPORTS_RUNWAYS_URL = 'https://davidmegginson.github.io/ourairports-data/runways.csv';

// Cache for all runway data
let runwayCache: Map<string, Runway[]> | null = null;

async function fetchAndCacheAllRunways(): Promise<Map<string, Runway[]>> {
    if (runwayCache) {
        return runwayCache;
    }

    try {
        console.log('Fetching all runway data...');
        const controller = new AbortController();
        const timeoutId = setTimeout(() => controller.abort(), 10000);
        
        const response = await fetch(OURAIRPORTS_RUNWAYS_URL, {
            signal: controller.signal,
            headers: {
                'Accept': 'text/csv,text/plain,*/*'
            }
        });
        
        clearTimeout(timeoutId);
        
        if (!response.ok) {
            throw new Error(`HTTP error! status: ${response.status}`);
        }
        
        const csvText = await response.text();
        if (!csvText.trim()) {
            throw new Error('Received empty response');
        }
        
        const allRunways = parseRunwaysCsv(csvText);
        
        // Group runways by airport
        const cache = new Map<string, Runway[]>();
        allRunways.forEach(runway => {
            const airportRunways = cache.get(runway.airport_ident) || [];
            airportRunways.push(runway);
            cache.set(runway.airport_ident, airportRunways);
        });
        
        runwayCache = cache;
        console.log(`Cached runways for ${cache.size} airports`);
        return cache;
    } catch (error) {
        console.error('Error fetching runway data:', error);
        return new Map();
    }
}

function parseRunwaysCsv(csv: string): Runway[] {
    const lines = csv.split('\n');
    const headers = lines[0].split(',');
    
    return lines.slice(1)  // Skip header row
        .filter(line => line.trim().length > 0)
        .map(line => {
            // Split the line handling quoted fields
            const values: string[] = [];
            let currentValue = '';
            let insideQuotes = false;
            
            for (let i = 0; i < line.length; i++) {
                const char = line[i];
                
                if (char === '"') {
                    insideQuotes = !insideQuotes;
                } else if (char === ',' && !insideQuotes) {
                    values.push(currentValue.trim());
                    currentValue = '';
                } else {
                    currentValue += char;
                }
            }
            values.push(currentValue.trim()); // Push the last value
            
            // Remove quotes from values
            const cleanValues = values.map(v => v.replace(/^"|"$/g, ''));

            return {
                id: cleanValues[0],
                airport_ident: cleanValues[2],
                length_ft: Number(cleanValues[3]),
                width_ft: Number(cleanValues[4]),
                surface: cleanValues[5],
                lighted: cleanValues[6] === '1',
                closed: cleanValues[7] === '1',
                le_ident: cleanValues[8],
                le_latitude_deg: Number(cleanValues[9]),
                le_longitude_deg: Number(cleanValues[10]),
                he_ident: cleanValues[14],
                he_latitude_deg: Number(cleanValues[15]),
                he_longitude_deg: Number(cleanValues[16])
            };
        });
}

export async function getRunwaysForAirport(icaoCode: string): Promise<Runway[]> {
    console.log('Looking up runways for:', icaoCode);
    const cache = await fetchAndCacheAllRunways();
    return cache.get(icaoCode) || [];
}