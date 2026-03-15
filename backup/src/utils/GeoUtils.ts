import L from 'leaflet';

/**
 * Helper function to calculate bearing between two points
 */
export function calculateBearing(lat1: number, lon1: number, lat2: number, lon2: number): number {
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

/**
 * Helper function to calculate destination point given start point, distance, and bearing
 */
export function destinationPoint(lat: number, lon: number, distance: number, bearing: number): [number, number] {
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

/**
 * Helper function to convert degrees to radians
 */
export function toRadians(degrees: number): number {
    return degrees * Math.PI / 180;
}

/**
 * Helper function to rotate a point around another point by a given angle
 */
export function rotatePoint(point: [number, number], center: [number, number], angleDegrees: number): [number, number] {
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