import L from 'leaflet';
import { Runway, Airport } from '../types';
import { calculateBearing } from '../utils/GeoUtils';
import { MapStyles } from '../utils/MapStyles';

/**
 * Class responsible for drawing runway visuals on the map
 * Simplified to use basic rectangles for better reliability
 */
export class RunwayRenderer {
    /**
     * Draws a runway as a simple rectangle with labels inside
     */
    static drawRunway(runway: Runway, airport: Airport, map: L.Map, runwayZoomLevel: number): L.LayerGroup {
        const group = L.layerGroup();
        
        // Calculate runway bearing
        const bearing = calculateBearing(
            runway.le_latitude_deg,
            runway.le_longitude_deg,
            runway.he_latitude_deg,
            runway.he_longitude_deg
        );
        
        // Create simple runway rectangle using polyline with thinner width
        const runwayLine = L.polyline([
            [runway.le_latitude_deg, runway.le_longitude_deg],
            [runway.he_latitude_deg, runway.he_longitude_deg]
        ], {
            color: MapStyles.runway.color,
            weight: Math.max(8, runway.width_ft * 0.3048 / 15), // Reduced width for thinner appearance
            opacity: MapStyles.runway.opacity,
        });
        
        // Add click handler to runway
        runwayLine.on('click', () => {
            map.setView([airport.lat, airport.lon], runwayZoomLevel, { animate: false });
        });
        group.addLayer(runwayLine);
        
        // Add runway labels at both ends
        this.addRunwayLabels(group, runway, airport, map, runwayZoomLevel, bearing);
        
        // Store runway data for reference
        group.runway = runway;
        group.bearing = bearing;
        
        return group;
    }
    
    /**
     * Adds simple runway labels at each end with proper orientation
     */
    private static addRunwayLabels(
        group: L.LayerGroup, 
        runway: Runway, 
        airport: Airport, 
        map: L.Map, 
        runwayZoomLevel: number,
        bearing: number
    ): void {
        // Create lower end (LE) label - for the bottom end of runway
        const leLabel = L.marker([runway.le_latitude_deg, runway.le_longitude_deg], {
            icon: L.divIcon({
                className: 'runway-label-container',
                html: `<div class="runway-label-text" style="transform: rotate(${bearing}deg)">${runway.le_ident}</div>`,
                iconSize: [40, 20],
                iconAnchor: [20, 10]
            }),
            interactive: true
        }).on('click', () => {
            map.setView([airport.lat, airport.lon], runwayZoomLevel, { animate: false });
        });
        
        // Create higher end (HE) label - for the top end of runway, flip it 180 degrees
        const heLabel = L.marker([runway.he_latitude_deg, runway.he_longitude_deg], {
            icon: L.divIcon({
                className: 'runway-label-container',
                // Flip the top runway label by adjusting the rotation
                html: `<div class="runway-label-text" style="transform: rotate(${(bearing + 180) % 360}deg)">${runway.he_ident}</div>`,
                iconSize: [40, 20],
                iconAnchor: [20, 10]
            }),
            interactive: true
        }).on('click', () => {
            map.setView([airport.lat, airport.lon], runwayZoomLevel, { animate: false });
        });
        
        // Store metadata on markers for easier access later
        leLabel.runway = runway;
        heLabel.runway = runway;
        leLabel.isLowerEnd = true;
        heLabel.isLowerEnd = false;
        
        group.addLayer(leLabel);
        group.addLayer(heLabel);
    }
}