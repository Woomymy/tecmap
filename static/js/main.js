import * as maplibregl from 'https://unpkg.com/maplibre-gl@^6.3.0/dist/maplibre-gl.mjs';

export { maplibregl };

import { belgiumBounds } from './constants.js';
import { initWebSockets } from './api.js';
import { initMapEvents, refreshMap } from './ui.js';

window.ws = null;

window.map = new maplibregl.Map({
    container: 'map', // container id
    style: {
        'version': 8,
        'sources': {
            'raster-tiles': {
                'type': 'raster',
                'tiles': ['https://tile.openstreetmap.org/{z}/{x}/{y}.png'],
                'tileSize': 256,
                'minzoom': 0,
                'maxzoom': 19,
                'attribution': "© OpenStreetMap contributors",
            },
            'stops': {
                type: 'geojson',
                cluster: true,
                data: {},
                clusterRadius: 40,
                clusterMaxZoom: 10
            },
            'vehicles': {
                type: 'geojson',
                cluster: true,
                data: {},
                clusterRadius: 40,
                clusterMaxZoom: 10
            },
            'route-shape': {
                'type': 'geojson',
                'data': {}
            }
        },
        'layers': [
            {
                'id': 'simple-tiles',
                'type': 'raster',
                'source': 'raster-tiles',
            },
            // Stops
            {
                id: "stops-clusters",
                type: "circle",
                source: "stops",
                filter: ["has", "point_count"],
                paint: {
                    "circle-color": ["step", ["get", "point_count"], "#6ea8fe", 50, "#3d8bfd", 200, "#0d6efd"],
                    "circle-radius": ["step", ["get", "point_count"], 14, 50, 18, 200, 24]
                }
            },
            {
                id: "stops-cluster-count",
                type: "symbol",
                source: "stops",
                filter: ["has", "point_count"],
                layout: {
                    "text-field": ["get", "point_count_abbreviated"],
                    "text-size": 12
                },
                paint: { "text-color": "#fff" }
            },
            {
                id: "stops-points",
                type: "circle",
                source: "stops",
                filter: ["!", ["has", "point_count"]],
                paint: {
                    "circle-color": "#ff3b30",
                    "circle-radius": 5,
                    "circle-stroke-width": 1,
                    "circle-stroke-color": "#fff"
                }
            },
            // Vehicles
            {
                id: "vehicles-clusters",
                type: "circle",
                source: "vehicles",
                filter: ["has", "point_count"],
                paint: {
                    "circle-color": ["step", ["get", "point_count"], "#6ea8fe", 50, "#3d8bfd", 200, "#0d6efd"],
                    "circle-radius": ["step", ["get", "point_count"], 14, 50, 18, 200, 24]
                }
            },
            {
                id: "vehicles-cluster-count",
                type: "symbol",
                source: "vehicles",
                filter: ["has", "point_count"],
                layout: {
                    "text-field": ["get", "point_count_abbreviated"],
                    "text-size": 12
                },
                paint: { "text-color": "#fff" }
            },
            {
                id: "vehicles-points",
                type: "circle",
                source: "vehicles",
                filter: ["!", ["has", "point_count"]],
                paint: {
                    "circle-color": ["concat", "#", ["get", "route_color"]],
                    "circle-radius": 16,
                    "circle-stroke-width": 1,
                    "circle-stroke-color": "#fff",
                }
            },
            {
                id: "vehicles-points-text",
                type: "symbol",
                source: "vehicles",
                filter: ["!", ["has", "point_count"]],
                layout: {
                    "text-field": ["get", "route_short_name"],
                    "text-size": 16,
                    "text-allow-overlap": true
                },
                paint: {
                    "text-color": "#000000"
                }
            },
            // Trip shapes
            {
                id: 'route-shape-border-layer',
                type: 'line',
                source: 'route-shape',
                layout: {
                    'line-join': 'round',
                    'line-cap': 'round'
                },
                paint: {
                    'line-color': "#000",
                    'line-width': 8,
                    'line-opacity': 0.9
                }
            },
            {
                id: 'route-shape-layer',
                type: 'line',
                source: 'route-shape',
                layout: {
                    'line-join': 'round',
                    'line-cap': 'round'
                },
                paint: {
                    'line-color': ["concat", "#", ["get", "route_color"]],
                    'line-width': 5,
                    'line-opacity': 0.9
                }
            }
        ],
        'id': 'blank'
    },
    center: [4.67, 50.64], // starting position
    zoom: 2, // starting zoom
    bounds: [[belgiumBounds[0], belgiumBounds[1]], [belgiumBounds[2], belgiumBounds[3]]],
    maxBounds: [[2.2, 49.3], [6.6, 51.7]]
});

map.on('load', () => {
    initMapEvents();
    refreshMap();
    initWebSockets();
});

map.on('moveend', () => {
    const b = map.getBounds();

    // Send new viewbox to vehicles websocket
    if (!!ws) {
        ws.send(JSON.stringify({
            min_lat: b.getSouth(),
            min_lon: b.getWest(),
            max_lat: b.getNorth(),
            max_lon: b.getEast()
        }))
    }

    refreshMap();
})
