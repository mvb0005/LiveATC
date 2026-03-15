import { MapComponent } from './components/Map';
import { RunwayManager } from './components/RunwayManager';
import { AirportMarker } from './components/AirportMarker';
import { airports } from './data/airports';
import { MapStyles } from './utils/MapStyles';

/**
 * Main application entry point
 */
class LiveATCApp {
    private map: MapComponent;
    private runwayManager: RunwayManager;
    private airportMarkers: Map<string, L.Marker> = new Map();
    
    constructor() {
        // Initialize map
        this.map = new MapComponent('map');
        
        // Initialize runway manager
        this.runwayManager = new RunwayManager(this.map.getMap());
        
        // Start application
        this.initialize();
    }
    
    private async initialize() {
        // First load all runways
        await this.runwayManager.initialize(airports);
        
        // Then add airport markers
        this.initializeAirportMarkers();
    }
    
    private initializeAirportMarkers() {
        airports.forEach(airport => {
            const marker = AirportMarker.create(
                airport, 
                this.map.getMap(), 
                this.runwayManager.RUNWAY_ZOOM_LEVEL
            );
            
            this.airportMarkers.set(airport.iata, marker);
        });
    }
}

// Start the application when DOM is loaded
document.addEventListener('DOMContentLoaded', () => {
    new LiveATCApp();
});