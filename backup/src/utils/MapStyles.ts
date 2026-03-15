/**
 * Centralized map styling constants
 */

export const MapStyles = {
    // General map styles
    backgroundColor: '#000000',
    
    // State boundaries
    stateBoundaries: {
        color: '#00ff00',
        weight: 1,
        opacity: 0.4,
        fillColor: '#000000',
        fillOpacity: 1
    },
    
    // Runway styles
    runway: {
        color: '#00ff00',       // Outline color
        weight: 1,              // Outline thickness
        fillColor: '#555555',   // Runway fill color
        fillOpacity: 0.6,       // Fill opacity
        opacity: 0.8            // Outline opacity
    },
    
    // Runway centerline
    centerline: {
        color: 'white',
        weight: 1,
        opacity: 0.7,
        dashArray: '5, 5'       // Dashed line
    },
    
    // Zoom levels
    zoomLevels: {
        RUNWAY_ZOOM_LEVEL: 14,      // Base zoom level for showing runways
        RUNWAY_LABEL_ZOOM_LEVEL: 15, // Higher zoom level for showing labels
        AIRPORT_EXPAND_ZOOM_LEVEL: 12, // Zoom level at which airports expand
        AIRPORT_VISIBLE_ZOOM_LEVEL: 5   // Zoom level at which airports become visible
    }
};