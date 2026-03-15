import L from 'leaflet';
import type { Airport, Runway } from './types';
import { getRunwaysForAirport } from './src/services/runways';
import { Marker, icon, DivIcon } from 'leaflet';

// Fix Leaflet's default marker path issue with bundlers
const defaultIcon = icon({
    iconUrl: 'node_modules/leaflet/dist/images/marker-icon.png',
    shadowUrl: 'node_modules/leaflet/dist/images/marker-shadow.png',
    iconSize: [25, 41],
    iconAnchor: [12, 41]
});
Marker.prototype.options.icon = defaultIcon;

const map = L.map('map', {
    zoomControl: false,
}).setView([39.8283, -98.5795], 4);

// Add zoom control to the right side
L.control.zoom({
    position: 'topright'
}).addTo(map);

// Set background to black
map.getContainer().style.background = '#000000';

// Add US state boundaries with black fill
fetch('https://raw.githubusercontent.com/PublicaMundi/MappingAPI/master/data/geojson/us-states.json')
    .then(response => response.json())
    .then(statesData => {
        L.geoJSON(statesData, {
            style: {
                color: '#00ff00',
                weight: 1,
                opacity: 0.4,
                fillColor: '#000000',
                fillOpacity: 1
            }
        }).addTo(map);
    });

// Major US airports data with ICAO codes
const airports: Airport[] = [
    { iata: "ATL", icao: "KATL", name: "Hartsfield-Jackson Atlanta International Airport", city: "Atlanta", state: "GA", lat: 33.6367, lon: -84.4281 },
    { iata: "LAX", icao: "KLAX", name: "Los Angeles International Airport", city: "Los Angeles", state: "CA", lat: 33.9416, lon: -118.4085 },
    { iata: "ORD", icao: "KORD", name: "O'Hare International Airport", city: "Chicago", state: "IL", lat: 41.9786, lon: -87.9048 },
    { iata: "DFW", icao: "KDFW", name: "Dallas/Fort Worth International Airport", city: "Dallas-Fort Worth", state: "TX", lat: 32.8968, lon: -97.0380 },
    { iata: "DEN", icao: "KDEN", name: "Denver International Airport", city: "Denver", state: "CO", lat: 39.8561, lon: -104.6737 },
    { iata: "JFK", icao: "KJFK", name: "John F. Kennedy International Airport", city: "New York", state: "NY", lat: 40.6413, lon: -73.7781 },
    { iata: "SFO", icao: "KSFO", name: "San Francisco International Airport", city: "San Francisco", state: "CA", lat: 37.6188, lon: -122.3750 },
    { iata: "SEA", icao: "KSEA", name: "Seattle-Tacoma International Airport", city: "Seattle", state: "WA", lat: 47.4502, lon: -122.3088 },
    { iata: "LAS", icao: "KLAS", name: "Harry Reid International Airport", city: "Las Vegas", state: "NV", lat: 36.0840, lon: -115.1537 },
    { iata: "MCO", icao: "KMCO", name: "Orlando International Airport", city: "Orlando", state: "FL", lat: 28.4294, lon: -81.3089 }
];

// Function to draw a runway and its labels using a horizontal-first approach
function drawRunway(runway: Runway, airport: Airport, map: L.Map, runwayZoomLevel: number): L.LayerGroup {
    const group = L.layerGroup();
    
    // Convert runway width from feet to meters
    const widthInMeters = runway.width_ft * 0.3048;
    
    // Calculate runway length in meters
    const startLatLng = L.latLng(runway.le_latitude_deg, runway.le_longitude_deg);
    const endLatLng = L.latLng(runway.he_latitude_deg, runway.he_longitude_deg);
    const runwayLengthMeters = startLatLng.distanceTo(endLatLng);
    
    // Calculate the runway bearing
    const bearing = calculateBearing(
        runway.le_latitude_deg,
        runway.le_longitude_deg,
        runway.he_latitude_deg,
        runway.he_longitude_deg
    );
    
    // Calculate runway center point
    const centerLat = (runway.le_latitude_deg + runway.he_latitude_deg) / 2;
    const centerLon = (runway.le_longitude_deg + runway.he_longitude_deg) / 2;
    const centerPoint = [centerLat, centerLon];
    
    // Create runway polygon rotated to the correct bearing
    // Calculate corners as if runway was horizontal (west-east), then rotate
    // First create the runway at the center point
    const halfLength = runwayLengthMeters / 2;
    const halfWidth = widthInMeters / 2;
    
    // Calculate the four corners (relative to center, as if runway is horizontal)
    const westNorth = destinationPoint(centerLat, centerLon, halfLength, 270 - 90); // northwest
    const westSouth = destinationPoint(centerLat, centerLon, halfLength, 270 + 90); // southwest
    const eastSouth = destinationPoint(centerLat, centerLon, halfLength, 90 + 90);  // southeast
    const eastNorth = destinationPoint(centerLat, centerLon, halfLength, 90 - 90);  // northeast
    
    // Now rotate these points around the center by the runway bearing
    const rotatedCorners = [
        rotatePoint(westNorth, centerPoint, bearing - 270),
        rotatePoint(westSouth, centerPoint, bearing - 270),
        rotatePoint(eastSouth, centerPoint, bearing - 270),
        rotatePoint(eastNorth, centerPoint, bearing - 270)
    ];
    
    // Create the runway polygon with the rotated corners
    const runwayPolygon = L.polygon(rotatedCorners, {
        color: '#00ff00', // Runway outline color
        weight: 1,        // Outline thickness
        fillColor: '#555555', // Runway fill color
        fillOpacity: 0.6, // Fill opacity
        opacity: 0.8      // Outline opacity
    });
    
    // Add click handler to runway
    runwayPolygon.on('click', () => {
        map.setView([airport.lat, airport.lon], runwayZoomLevel, { animate: false });
    });
    group.addLayer(runwayPolygon);
    
    // Create runway centerline
    const centerline = L.polyline([
        [runway.le_latitude_deg, runway.le_longitude_deg],
        [runway.he_latitude_deg, runway.he_longitude_deg]
    ], {
        color: 'white',
        weight: 1,
        opacity: 0.7,
        dashArray: '5, 5' // Dashed line
    });
    group.addLayer(centerline);
    
    // Calculate the length for threshold labels (5% of runway length)
    const labelLengthMeters = runwayLengthMeters * 0.05;
    
    // Create threshold markings and labels at both ends
    // For lower end (LE)
    const leThresholdWidth = widthInMeters;
    const leThresholdLength = labelLengthMeters;
    
    // Calculate LE threshold corners
    const leCenter = [runway.le_latitude_deg, runway.le_longitude_deg];
    const leThresholdStart = destinationPoint(runway.le_latitude_deg, runway.le_longitude_deg, leThresholdLength, bearing);
    
    // Create LE threshold label
    const leLabel = L.marker(leCenter, {
        icon: L.divIcon({
            className: 'runway-label-container',
            html: `<div class="runway-label-text runway-end-label" style="transform: rotate(${bearing}deg)">${runway.le_ident}</div>`,
            iconSize: [leThresholdWidth, leThresholdLength],
            iconAnchor: [leThresholdWidth / 2, 0] // Position at the runway end
        }),
        interactive: true
    }).on('click', () => {
        map.setView([airport.lat, airport.lon], runwayZoomLevel, { animate: false });
    });
    
    // For higher end (HE)
    const heThresholdWidth = widthInMeters;
    const heThresholdLength = labelLengthMeters;
    
    // Calculate HE threshold corners
    const heCenter = [runway.he_latitude_deg, runway.he_longitude_deg];
    const heThresholdStart = destinationPoint(runway.he_latitude_deg, runway.he_longitude_deg, heThresholdLength, (bearing + 180) % 360);
    
    // Create HE threshold label
    const heLabel = L.marker(heCenter, {
        icon: L.divIcon({
            className: 'runway-label-container',
            html: `<div class="runway-label-text runway-end-label" style="transform: rotate(${(bearing + 180) % 360}deg)">${runway.he_ident}</div>`,
            iconSize: [heThresholdWidth, heThresholdLength],
            iconAnchor: [heThresholdWidth / 2, 0] // Position at the runway end
        }),
        interactive: true
    }).on('click', () => {
        map.setView([airport.lat, airport.lon], runwayZoomLevel, { animate: false });
    });
    
    // Store runway data for label sizing
    group.runway = runway;
    group.bearing = bearing;
    group.runwayLengthMeters = runwayLengthMeters;
    group.widthInMeters = widthInMeters;
    
    // Store specific data on each label marker
    leLabel.runway = runway;
    heLabel.runway = runway;
    leLabel.isLowerEnd = true;
    heLabel.isLowerEnd = false;
    
    group.addLayer(leLabel);
    group.addLayer(heLabel);
    
    return group;
}

// Helper function to rotate a point around another point by a given angle
function rotatePoint(point: [number, number], center: [number, number], angleDegrees: number): [number, number] {
    // Convert to radians
    const angleRadians = angleDegrees * Math.PI / 180;
    
    // Convert latitude/longitude to Cartesian coordinates for rotation
    // This is a simplified version for small areas
    const earthRadius = 6371000; // in meters
    
    // Calculate offsets in meters
    const deltaX = (point[1] - center[1]) * Math.cos(center[0] * Math.PI / 180) * earthRadius * Math.PI / 180;
    const deltaY = (point[0] - center[0]) * earthRadius * Math.PI / 180;
    
    // Rotate using the standard 2D rotation matrix
    const rotatedX = deltaX * Math.cos(angleRadians) - deltaY * Math.sin(angleRadians);
    const rotatedY = deltaX * Math.sin(angleRadians) + deltaY * Math.cos(angleRadians);
    
    // Convert back to latitude/longitude
    const newLon = center[1] + (rotatedX * 180 / Math.PI) / (earthRadius * Math.cos(center[0] * Math.PI / 180));
    const newLat = center[0] + (rotatedY * 180 / Math.PI) / earthRadius;
    
    return [newLat, newLon];
}

// Helper function to calculate bearing between two points
function calculateBearing(lat1: number, lon1: number, lat2: number, lon2: number): number {
    const toRad = (deg: number) => deg * Math.PI / 180;
    const toDeg = (rad: number) => rad * 180 / Math.PI;
    
    const dLon = toRad(lon2 - lon1);
    const lat1Rad = toRad(lat1);
    const lat2Rad = toRad(lat2);
    
    const y = Math.sin(dLon) * Math.cos(lat2Rad);
    const x = Math.cos(lat1Rad) * Math.sin(lat2Rad) -
              Math.sin(lat1Rad) * Math.cos(lat2Rad) * Math.cos(dLon);
    
    return (toDeg(Math.atan2(y, x)) + 360) % 360;
}

// Helper function to calculate destination point given start point, distance, and bearing
function destinationPoint(lat: number, lon: number, distance: number, bearing: number): [number, number] {
    const toRad = (deg: number) => deg * Math.PI / 180;
    const toDeg = (rad: number) => rad * 180 / Math.PI;
    const R = 6371e3; // Earth's radius in meters
    
    const δ = distance;
    const θ = toRad(bearing);
    const φ1 = toRad(lat);
    const λ1 = toRad(lon);
    
    const φ2 = Math.asin(
        Math.sin(φ1) * Math.cos(δ/R) +
        Math.cos(φ1) * Math.sin(δ/R) * Math.cos(θ)
    );
    
    const λ2 = λ1 + Math.atan2(
        Math.sin(θ) * Math.sin(δ/R) * Math.cos(φ1),
        Math.cos(δ/R) - Math.sin(φ1) * Math.sin(φ2)
    );
    
    return [toDeg(φ2), toDeg(λ2)];
}

// Helper function to convert degrees to radians
function toRadians(degrees: number): number {
    return degrees * Math.PI / 180;
}

class RunwayManager {
    private runwayLayers: Map<string, { layer: L.LayerGroup, bounds: L.LatLngBounds, airportIcao: string, runway: Runway }> = new Map();
    private map: L.Map;
    public RUNWAY_ZOOM_LEVEL = 14; // Base zoom level for showing runways
    public RUNWAY_LABEL_ZOOM_LEVEL = 15; // Higher zoom level for showing labels

    constructor(map: L.Map) {
        this.map = map;
        // Listen to map movement and zoom
        map.on('moveend', () => this.updateVisibility());
        map.on('zoomend', () => {
            this.updateVisibility();
            this.updateLabelSizes();
        });
    }

    // Calculate label size based on runway width and length in pixels at current zoom
    private calculateLabelSize(runway: Runway, zoom: number): { width: number, height: number } {
        // Get runway width in meters
        const widthInMeters = runway.width_ft * 0.3048;
        
        // Calculate runway length in meters
        const startLatLng = L.latLng(runway.le_latitude_deg, runway.le_longitude_deg);
        const endLatLng = L.latLng(runway.he_latitude_deg, runway.he_longitude_deg);
        const runwayLengthMeters = startLatLng.distanceTo(endLatLng);
        
        // Calculate 5% of the runway length for label length (reduced from 10%)
        const labelLengthMeters = runwayLengthMeters * 0.05;
        
        // Project the runway endpoints to screen pixels
        const startPoint = this.map.latLngToLayerPoint(startLatLng);
        const endPoint = this.map.latLngToLayerPoint(endLatLng);
        
        // Calculate runway length in pixels
        const runwayLengthPixels = Math.sqrt(
            Math.pow(endPoint.x - startPoint.x, 2) +
            Math.pow(endPoint.y - startPoint.y, 2)
        );
        
        // Calculate pixel to meter ratio
        const pixelsPerMeter = runwayLengthPixels / runwayLengthMeters;
        
        // Calculate width and length in pixels
        const labelLengthPixels = labelLengthMeters * pixelsPerMeter;
        const labelWidthPixels = widthInMeters * pixelsPerMeter;
        
        // Ensure minimum size for readability
        return {
            width: Math.max(40, labelWidthPixels),
            height: Math.max(30, labelLengthPixels)
        };
    }

    async initialize(airports: Airport[]) {
        console.log('Loading runways...');
        await Promise.all(airports.map(async airport => {
            if (!airport.icao) return;
            const runways = await getRunwaysForAirport(airport.icao);
            if (!runways.length) return;

            runways.forEach(runway => {
                const group = drawRunway(runway, airport, this.map, this.RUNWAY_ZOOM_LEVEL);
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
                
                // Store runway reference in the layer group for easier access
                group.runway = runway;
            });
        }));
        console.log('Runways loaded');
        this.updateVisibility();
        this.updateLabelSizes();
    }

    updateLabelSizes() {
        const zoom = this.map.getZoom();
        if (zoom < this.RUNWAY_ZOOM_LEVEL) return;
        
        this.runwayLayers.forEach(({layer, runway}) => {
            if (!this.map.hasLayer(layer)) return;
            
            // Calculate runway dimensions at current zoom
            const widthInMeters = runway.width_ft * 0.3048;
            const startLatLng = L.latLng(runway.le_latitude_deg, runway.le_longitude_deg);
            const endLatLng = L.latLng(runway.he_latitude_deg, runway.he_longitude_deg);
            const runwayLengthMeters = startLatLng.distanceTo(endLatLng);
            const labelLengthMeters = runwayLengthMeters * 0.05;
            
            // Calculate pixel values by projecting to current zoom level
            const p1 = this.map.project(startLatLng, zoom);
            const p2 = this.map.project(endLatLng, zoom);
            const runwayLengthPixels = p1.distanceTo(p2);
            const pixelsPerMeter = runwayLengthPixels / runwayLengthMeters;
            const labelLengthPixels = labelLengthMeters * pixelsPerMeter;
            const widthPixels = widthInMeters * pixelsPerMeter;
            
            // Get the runway bearing
            const bearing = calculateBearing(
                runway.le_latitude_deg,
                runway.le_longitude_deg,
                runway.he_latitude_deg,
                runway.he_longitude_deg
            );
            
            // Update all markers in the layer group
            layer.eachLayer(l => {
                if (l instanceof L.Marker && l.options.icon instanceof L.DivIcon) {
                    // Determine if this is a lower-end or higher-end label
                    const isLowerEnd = l.isLowerEnd;
                    const rotation = isLowerEnd ? bearing : (bearing + 180) % 360;
                    const ident = isLowerEnd ? runway.le_ident : runway.he_ident;
                    
                    // Create new icon with updated dimensions and rotation
                    const newIcon = L.divIcon({
                        className: 'runway-label-container',
                        html: `<div class="runway-label-text runway-end-label" style="transform: rotate(${rotation}deg)">${ident}</div>`,
                        iconSize: [Math.max(40, widthPixels), Math.max(30, labelLengthPixels)],
                        iconAnchor: [Math.max(40, widthPixels) / 2, isLowerEnd ? 0 : Math.max(30, labelLengthPixels)]
                    });
                    
                    // Update the marker's icon
                    l.setIcon(newIcon);
                    
                    // Control label visibility based on zoom level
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

    updateVisibility() {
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
                    // Update label sizes for newly added runway
                    this.updateLabelSizes();
                }
            } else if (!isInView && this.map.hasLayer(layer)) {
                this.map.removeLayer(layer);
            }
        });
    }
}

// Create the runway manager
const runwayManager = new RunwayManager(map);

// Function to create airport marker (simplified, no runway management)
function createAirportMarker(airport: Airport) {
    const marker = L.marker([airport.lat, airport.lon], { 
        icon: new DivIcon({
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

    // Handle marker visibility and expansion based on zoom
    function updateDisplay() {
        const markerElement = marker.getElement();
        if (!markerElement) return;

        const container = markerElement.querySelector('.airport-container');
        if (!container) return;

        const zoom = map.getZoom();
        const bounds = map.getBounds();
        const isInView = bounds.contains([airport.lat, airport.lon]);

        if (zoom >= 12 && isInView) {
            container.classList.add('airport-expanded');
        } else {
            container.classList.remove('airport-expanded');
        }
    }

    map.on('zoomend', updateDisplay);
    map.on('moveend', updateDisplay);
    
    marker.on('remove', () => {
        map.off('zoomend', updateDisplay);
        map.off('moveend', updateDisplay);
    });

    // Add click handler for airport to zoom in instead of showing modal
    marker.on('click', () => {
        map.setView([airport.lat, airport.lon], runwayManager.RUNWAY_ZOOM_LEVEL, { animate: false });
    });

    return marker;
}

// Initialize airport markers
const airportMarkers = new Map<string, L.Marker>();

(async () => {
    // First load all runways
    await runwayManager.initialize(airports);
    
    // Then add airport markers
    airports.forEach(airport => {
        const marker = createAirportMarker(airport);
        airportMarkers.set(airport.iata, marker);
        
        function updateMarkerVisibility() {
            const zoom = map.getZoom();
            const bounds = map.getBounds();
            const isInView = bounds.contains([airport.lat, airport.lon]);
            
            if (zoom >= 5 && isInView) {
                if (!map.hasLayer(marker)) {
                    marker.addTo(map);
                }
            } else {
                marker.remove();
            }
        }

        map.on('moveend', updateMarkerVisibility);
        map.on('zoomend', updateMarkerVisibility);
        updateMarkerVisibility();
    });
})();

