import L from 'leaflet';
import { Airport } from '../types';
import { MapStyles } from '../utils/MapStyles';

/**
 * Handles creation and management of airport markers
 */
export class AirportMarker {
    /**
     * Creates an airport marker with dynamic visibility based on zoom
     */
    static create(airport: Airport, map: L.Map, zoomToLevel: number): L.Marker {
        const marker = L.marker([airport.lat, airport.lon], { 
            icon: L.divIcon({
                className: 'airport-marker',
                html: `
                    <div class="airport-container">
                        <div class="airport-label">${airport.iata}</div>
                        <div class="airport-airspace"></div>
                    </div>
                `,
                iconSize: [240, 240],
                iconAnchor: [120, 120]
            })
        });

        // Set up event listeners for visibility and expansion
        this.setupMarkerEvents(marker, airport, map, zoomToLevel);
        
        // Add click handler to zoom in to the airport
        marker.on('click', () => {
            map.setView([airport.lat, airport.lon], zoomToLevel, { animate: false });
        });

        return marker;
    }
    
    /**
     * Setup event listeners for marker visibility and appearance
     */
    private static setupMarkerEvents(marker: L.Marker, airport: Airport, map: L.Map, zoomToLevel: number): void {
        // Handle marker visibility and expansion based on zoom
        const updateDisplay = () => {
            const markerElement = marker.getElement();
            if (!markerElement) return;

            const container = markerElement.querySelector('.airport-container');
            if (!container) return;

            const zoom = map.getZoom();
            const bounds = map.getBounds();
            const isInView = bounds.contains([airport.lat, airport.lon]);

            if (zoom >= MapStyles.zoomLevels.AIRPORT_EXPAND_ZOOM_LEVEL && isInView) {
                container.classList.add('airport-expanded');
            } else {
                container.classList.remove('airport-expanded');
            }
        };

        // Update visibility when map changes
        const updateMarkerVisibility = () => {
            const zoom = map.getZoom();
            const bounds = map.getBounds();
            const isInView = bounds.contains([airport.lat, airport.lon]);
            
            if (zoom >= MapStyles.zoomLevels.AIRPORT_VISIBLE_ZOOM_LEVEL && isInView) {
                if (!map.hasLayer(marker)) {
                    marker.addTo(map);
                }
            } else {
                marker.remove();
            }
        };

        // Add event listeners
        map.on('zoomend', updateDisplay);
        map.on('moveend', updateDisplay);
        map.on('moveend', updateMarkerVisibility);
        map.on('zoomend', updateMarkerVisibility);
        
        // Clean up listeners when marker is removed
        marker.on('remove', () => {
            map.off('zoomend', updateDisplay);
            map.off('moveend', updateDisplay);
            map.off('moveend', updateMarkerVisibility);
            map.off('zoomend', updateMarkerVisibility);
        });
        
        // Initial visibility check
        updateMarkerVisibility();
    }
}