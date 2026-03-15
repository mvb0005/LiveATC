"use strict";
mapboxgl.accessToken = 'YOUR_MAPBOX_ACCESS_TOKEN';
const map = new mapboxgl.Map({
    container: 'map', // ID of the map container
    style: 'mapbox://styles/mapbox/streets-v11', // Map style
    center: [-98.5795, 39.8283], // Center of the US
    zoom: 3 // Initial zoom level
});
