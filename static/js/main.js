import * as maplibregl from 'https://unpkg.com/maplibre-gl@^6.3.0/dist/maplibre-gl.mjs';

import * as util from './util.js';
import { belgiumBounds, API_BASE } from './constants.js';
import { initWebSockets } from './api.js';

window.currentDisplay = "stops";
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
            }
        },
        'layers': [
            {
                'id': 'simple-tiles',
                'type': 'raster',
                'source': 'raster-tiles',
            }
        ],
        'id': 'blank'
    },
    center: [4.67, 50.64], // starting position
    zoom: 2 // starting zoom
});

map.on('load', initWebSockets);

// Only target belgium
map.fitBounds([[belgiumBounds[0], belgiumBounds[1]], [belgiumBounds[2], belgiumBounds[3]]], {
    padding: 20
});
map.setMaxBounds([[2.2, 49.3], [6.6, 51.7]]);

map.on('moveend', () => {
    const b = map.getBounds();

    if (!!ws) {
        ws.send(JSON.stringify({
            min_lat: b.getSouth(),
            min_lon: b.getWest(),
            max_lat: b.getNorth(),
            max_lon: b.getEast()
        }))
    }

    if (currentDisplay === "stops") {
        util.setLayersVisibility(map, "vehicles", false);
        util.setLayersVisibility(map, "stops", true);
        fetch(
            `${API_BASE}/stops?min_lon=${b.getWest()}&min_lat=${b.getNorth()}&max_lon=${b.getEast()}&max_lat=${b.getSouth()}`,
        ).then(async (result) => {
            let stops = await result.json();

            if (!map.getSource("stops")) {

                map.addSource('stops', {
                    type: 'geojson',
                    cluster: true,
                    data: stops,
                    clusterRadius: 40,
                    clusterMaxZoom: 14
                })

                map.addLayer({
                    id: "stops-clusters",
                    type: "circle",
                    source: "stops",
                    filter: ["has", "point_count"],
                    paint: {
                        "circle-color": ["step", ["get", "point_count"], "#6ea8fe", 50, "#3d8bfd", 200, "#0d6efd"],
                        "circle-radius": ["step", ["get", "point_count"], 14, 50, 18, 200, 24]
                    }
                });

                map.addLayer({
                    id: "stops-cluster-count",
                    type: "symbol",
                    source: "stops",
                    filter: ["has", "point_count"],
                    layout: {
                        "text-field": ["get", "point_count_abbreviated"],
                        "text-size": 12
                    },
                    paint: { "text-color": "#fff" }
                });

                map.addLayer({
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
                });

                // popup point
                map.on("click", "stops-points", async (e) => {
                    const f = e.features?.[0];
                    if (!f) return;
                    const [lon, lat] = f.geometry.coordinates;
                    const name = f.properties?.name ?? "Stop";

                    const popup = new maplibregl.Popup({ className: 'stop-info-popup' })
                        .setLngLat([lon, lat])
                        .setHTML(
                            `<b>Chargement ...</b><br>${lat.toFixed(5)}, ${lon.toFixed(5)}`
                        )
                        .addTo(map);

                    if (f.properties?.id) {
                        const details_text = await fetch(`${API_BASE}/stops/details?stop_id=${f.properties?.id}`);
                        const details = await details_text.json();
                        popup.setHTML(`
                                <div class="stop-header">
                                    <p class="stop-name">${details.name}</p>
                                    <p class="stop-desc">${details.desc}</p>
                                </div>
                                <div class="stop-lines">
                                    ${details.lines.map(line =>
                            `<p><span style="background-color: #${line.route_color}; color: black;" class="route-name">${line.route_short_name}</span> - ${line.heading}</p>`
                        ).join('')}
                                </div>
                            `);

                        const next_busses_text = await fetch(`${API_BASE}/stops/next_busses?stop_id=${f.properties?.id}`);
                        const next_busses = await next_busses_text.json();

                        const next_busses_popup = new maplibregl.Popup({ anchor: 'bottom', className: 'next_busses_popup' })
                            .setLngLat([lon, lat])
                            .setHTML(`
                                    ${next_busses.map(bus =>
                                `<p class="${bus.data.schedule_relation == "SKIPPED" ? "bus-skipped" : ""}">
                                            <span class="${util.getDelayClasses(bus.data.real_time, bus.data.departure_delay)}" >
                                                ${util.formatTime(bus.data.departure_time)}
                                            </span>
                                            ${bus.data.departure_delay != 0 ? `<span>${util.formatDelay(bus.data.departure_delay)}</span>` : ``}
                                            <span style="background-color: #${bus.data.route_color}; color: black;" class="route-name">
                                            ${bus.data.route_short_name}
                                        </span> - ${bus.data.trip_headsign} - ${bus.data.trip_last_stop_name}</p>`
                            ).join('')}
                                `
                            )
                            .addTo(map);
                    }
                });

                // zoom sur cluster
                map.on("click", "stops-clusters", async (e) => {
                    const features = map.queryRenderedFeatures(e.point, {
                        layers: ['clusters']
                    });
                    const clusterId = features[0].properties.cluster_id;
                    const zoom = await map.getSource('stops').getClusterExpansionZoom(clusterId);
                    map.easeTo({
                        center: features[0].geometry.coordinates,
                        zoom
                    });
                });

            } else {
                map.getSource("stops").setData(stops);
            }

        })
    } else if (currentDisplay === "vehicles") {
        util.setLayersVisibility(map, "vehicles", true);
        util.setLayersVisibility(map, "stops", false);
        fetch(
            `${API_BASE}/vehicles?min_lon=${b.getWest()}&min_lat=${b.getNorth()}&max_lon=${b.getEast()}&max_lat=${b.getSouth()}`,
        ).then(async (result) => {
            let vehicles = await result.json();
            console.log(vehicles)

            if (!map.getSource("vehicles")) {

                map.addSource('vehicles', {
                    type: 'geojson',
                    cluster: true,
                    data: vehicles,
                    clusterRadius: 40,
                    clusterMaxZoom: 14
                })

                map.addLayer({
                    id: "vehicles-clusters",
                    type: "circle",
                    source: "vehicles",
                    filter: ["has", "point_count"],
                    paint: {
                        "circle-color": ["step", ["get", "point_count"], "#6ea8fe", 50, "#3d8bfd", 200, "#0d6efd"],
                        "circle-radius": ["step", ["get", "point_count"], 14, 50, 18, 200, 24]
                    }
                });

                map.addLayer({
                    id: "vehicles-cluster-count",
                    type: "symbol",
                    source: "vehicles",
                    filter: ["has", "point_count"],
                    layout: {
                        "text-field": ["get", "point_count_abbreviated"],
                        "text-size": 12
                    },
                    paint: { "text-color": "#fff" }
                });

                map.addLayer({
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
                });

                map.addLayer({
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
                })

                // zoom sur cluster
                map.on("click", "vehicles-clusters", async (e) => {
                    const features = map.queryRenderedFeatures(e.point, {
                        layers: ['clusters']
                    });
                    const clusterId = features[0].properties.cluster_id;
                    const zoom = await map.getSource('vehicles').getClusterExpansionZoom(clusterId);
                    map.easeTo({
                        center: features[0].geometry.coordinates,
                        zoom
                    });
                });

                map.on("click", "vehicles-points", async (e) => {
                    const f = e.features?.[0];
                    if (!f) return;
                    const [lon, lat] = f.geometry.coordinates;

                    const popup = new maplibregl.Popup({ className: 'vehicle-info-popup' })
                        .setLngLat([lon, lat])
                        .setHTML(
                            `<b>Chargement ...</b><br>${lat.toFixed(5)}, ${lon.toFixed(5)}`
                        )
                        .addTo(map);

                    const stops_data = await fetch(`${API_BASE}/trips/stops?trip_id=${f.properties.trip_id}`);
                    const next_stops = await stops_data.json();

                    const popup_html = `<ul>${next_stops.map(st => {
                        return `<li class="${st.schedule_relationship == "SKIPPED" ? "bus-skipped" : ""}">
                                    <span class="${util.getDelayClasses(st.real_time, st.departure_delay)}">${util.formatTime(st.arrival_time)} -> ${util.formatTime(st.departure_time)} ${util.formatDelay(st.departure_delay)}</span>
                                    ${st.stop_info.name}${!!st.stop_info.desc ? ` (${st.stop_info.desc})` : ""}
                                </li>`
                    }).join('')}</ul>`;

                    popup.setHTML(popup_html);

                    console.log(f)
                    // Add shape
                    const shape_json = await fetch(`${API_BASE}/trips/shape?trip_id=${f.properties.trip_id}`)
                    const shape = await shape_json.json();

                    popup.on("close", () => {
                        util.setLayersVisibility(map, "shapes", false)
                    })
                    if (map.getSource("route-shape")) {
                        map.getSource('route-shape').setData(shape);
                        util.setLayersVisibility(map, "shapes", true)
                    } else {
                        map.addSource('route-shape', {
                            'type': 'geojson',
                            'data': shape
                        });

                        map.addLayer({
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
                        })

                        map.addLayer({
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
                        })


                    }
                })
            }
        })
    }
})

// Attachement des clics sur les boutons
const btnStops = document.getElementById('btn-stops');
const btnVehicles = document.getElementById('btn-vehicles');

btnStops.addEventListener('click', () => {
    currentDisplay = "stops";
    btnStops.classList.add('active');
    btnVehicles.classList.remove('active');
});

btnVehicles.addEventListener('click', () => {
    currentDisplay = "vehicles";
    btnVehicles.classList.add('active');
    btnStops.classList.remove('active');
});

map.on('mouseenter', 'stops-clusters', () => {
    map.getCanvas().style.cursor = 'pointer';
})

map.on('mouseleave', 'stops-clusters', () => {
    map.getCanvas().style.cursor = '';
})




