import L from 'leaflet';
import { Airport, Runway } from '../types';
import { getRunwaysForAirport } from '../services/runways';
import { RunwayRenderer } from './RunwayRenderer';
import { MapStyles } from '../utils/MapStyles';

/**
 * Manages runway loading, visibility, and sizing on the map
 * Simplified to work with basic rectangle runways
 */
export class RunwayManager {
    private runwayLayers: Map<string, { layer: L.LayerGroup, bounds: L.LatLngBounds, airportIcao: string, runway: Runway }> = new Map();
    private map: L.Map;
    public RUNWAY_ZOOM_LEVEL = MapStyles.zoomLevels.RUNWAY_ZOOM_LEVEL;
    public RUNWAY_LABEL_ZOOM_LEVEL = MapStyles.zoomLevels.RUNWAY_LABEL_ZOOM_LEVEL;

    constructor(map: L.Map) {
        this.map = map;
        // Listen to map movement and zoom
        map.on('moveend', () => this.updateVisibility());
        map.on('zoomend', () => {
            this.updateVisibility();
            this.updateLabelVisibility();
        });
    }

    /**
     * Initialize runways for all airports
     */
    async initialize(airports: Airport[]): Promise<void> {
        console.log('Loading runways...');
        await Promise.all(airports.map(async airport => {
            if (!airport.icao) return;
            const runways = await getRunwaysForAirport(airport.icao);
            if (!runways.length) return;

            runways.forEach(runway => {
                const group = RunwayRenderer.drawRunway(runway, airport, this.map, this.RUNWAY_ZOOM_LEVEL);
                const bounds = L.latLngBounds(
                    [runway.le_latitude_deg, runway.le_longitude_deg],
                    [runway.he_latitude_deg, runway.he_longitude_deg]
                ).pad(0.2);
                
                const key = `${airport.icao}-${runway.le_ident}-${runway.he_ident}`;
                this.runwayLayers.set(key, {
                    layer: group,
                    bounds: bounds,
                    airportIcao: airport.icao ?? '',
                    runway: runway
                });
            });
        }));
        console.log('Runways loaded');
        this.updateVisibility();
        this.updateLabelVisibility();
    }

    /**
     * Update label visibility based on zoom level
     */
    updateLabelVisibility(): void {
        const zoom = this.map.getZoom();
        
        this.runwayLayers.forEach(({layer}) => {
            if (!this.map.hasLayer(layer)) return;
            
            // Update visibility of all label markers in the layer group
            layer.eachLayer(l => {
                if (l instanceof L.Marker && l.options.icon instanceof L.DivIcon) {
                    const element = l.getElement();
                    if (element) {
                        const textElement = element.querySelector('.runway-label-text');
                        if (textElement) {
                            if (zoom >= this.RUNWAY_LABEL_ZOOM_LEVEL) {
                                textElement.classList.remove('hidden');
                            } else {
                                textElement.classList.add('hidden');
                            }
                        }
                    }
                }
            });
        });
    }

    /**
     * Update runway visibility based on map viewport and zoom level
     */
    updateVisibility(): void {
        const zoom = this.map.getZoom();
        
        // Hide all runways below minimum zoom level
        if (zoom < this.RUNWAY_ZOOM_LEVEL) {
            this.runwayLayers.forEach(({layer}) => {
                if (this.map.hasLayer(layer)) {
                    this.map.removeLayer(layer);
                }
            });
            return;
        }

        const viewportBounds = this.map.getBounds();
        
        this.runwayLayers.forEach(({layer, bounds}, key) => {
            const isInView = viewportBounds.intersects(bounds);
            
            if (isInView) {
                if (!this.map.hasLayer(layer)) {
                    layer.addTo(this.map);
                }
            } else if (!isInView && this.map.hasLayer(layer)) {
                this.map.removeLayer(layer);
            }
        });
    }
}