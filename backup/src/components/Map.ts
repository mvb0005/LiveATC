import L from 'leaflet';
import { Marker, icon } from 'leaflet';
import { MapStyles } from '../utils/MapStyles';

/**
 * Handles map initialization and basic setup
 */
export class MapComponent {
    private map: L.Map;
    
    /**
     * Initialize the map with default settings
     */
    constructor(elementId: string) {
        // Fix Leaflet's default marker icon path issue with bundlers
        this.fixLeafletIconPath();
        
        // Create the map
        this.map = L.map(elementId, {
            zoomControl: false,
        }).setView([39.8283, -98.5795], 4);  // Center on US
        
        // Add zoom control to the right side
        L.control.zoom({
            position: 'topright'
        }).addTo(this.map);
        
        // Set background to black
        this.map.getContainer().style.background = MapStyles.backgroundColor;
        
        // Add US state boundaries
        this.addStateBoundaries();
    }
    
    /**
     * Get the Leaflet map instance
     */
    getMap(): L.Map {
        return this.map;
    }
    
    /**
     * Fix Leaflet's default marker path issue with bundlers
     */
    private fixLeafletIconPath(): void {
        const defaultIcon = icon({
            iconUrl: 'node_modules/leaflet/dist/images/marker-icon.png',
            shadowUrl: 'node_modules/leaflet/dist/images/marker-shadow.png',
            iconSize: [25, 41],
            iconAnchor: [12, 41]
        });
        Marker.prototype.options.icon = defaultIcon;
    }
    
    /**
     * Add US state boundaries to the map
     */
    private addStateBoundaries(): void {
        fetch('https://raw.githubusercontent.com/PublicaMundi/MappingAPI/master/data/geojson/us-states.json')
            .then(response => response.json())
            .then(statesData => {
                L.geoJSON(statesData, {
                    style: MapStyles.stateBoundaries
                }).addTo(this.map);
            });
    }
}