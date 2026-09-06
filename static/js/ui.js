import { maplibregl } from './main.js';
import { API_BASE, belgiumBounds } from './constants.js';
import * as util from './util.js';

export function initMapEvents() {
    initOverlayEvents();
    initStopsEvents();
    initVehiclesEvents();

    setupInteractiveLayers([
        'stops-clusters',
        'stops-points',
        'vehicles-clusters',
        'vehicles-points'
    ])
}

function initStopsEvents() {
    map.on("click", "stops-points", async (e) => {
        const f = e.features?.[0];
        if (!f) return;
        const [lon, lat] = f.geometry.coordinates;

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
            layers: ['stops-clusters']
        });
        const clusterId = features[0].properties.cluster_id;
        const zoom = await map.getSource('stops').getClusterExpansionZoom(clusterId);
        map.easeTo({
            center: features[0].geometry.coordinates,
            zoom
        });
    });
}

function initVehiclesEvents() {
    // zoom sur cluster
    map.on("click", "vehicles-clusters", async (e) => {
        const features = map.queryRenderedFeatures(e.point, {
            layers: ['vehicles-clusters']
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

        const now = util.getSecondsFromMidnight();
        const popup = new maplibregl.Popup({ className: 'vehicle-info-popup' })
            .setLngLat([lon, lat])
            .setHTML(
                `<b>Chargement ...</b><br>${lat.toFixed(5)}, ${lon.toFixed(5)}`
            )
            .addTo(map);

        const stops_data = await fetch(`${API_BASE}/trips/stops?trip_id=${f.properties.trip_id}`);
        const trip_stops = await stops_data.json();

        const next_stop_seq = f.properties?.next_stop ?? 0;

        const popup_html = `<ul>${trip_stops.map(st => {
            // First stop should be dipslayed until departure (next_stop_seq defaults to 1)
            if ((st.stop_sequence === 1 && next_stop_seq === 1
                    && st.departure_time >= now)
                    || st.stop_sequence > next_stop_seq
                    /// Always show the last stop
                    || st.stop_sequence === trip_stops.length
                ) {
                return `<li class="${st.schedule_relationship == "SKIPPED" ? "bus-skipped" : ""}">
                      <span class="${util.getDelayClasses(st.real_time, st.departure_delay)}">${util.formatTime(st.arrival_time)} -> ${util.formatTime(st.departure_time)} ${util.formatDelay(st.departure_delay)}</span>
                      ${st.stop_info.name}${!!st.stop_info.desc ? ` (${st.stop_info.desc})` : ""}
                    </li>`
            } else {
                return "";
            }
        }).join('')}</ul>`;

        popup.setHTML(popup_html);

        // Add shape
        const shape_json = await fetch(`${API_BASE}/trips/shape?trip_id=${f.properties.trip_id}`)
        const shape = await shape_json.json();

        popup.on("close", () => {
            map.getSource('route-shape').setData({});
        })
        map.getSource('route-shape').setData(shape);
        util.setLayersVisibility(map, "shapes", true)
    });
}

function initOverlayEvents() {
    // Attachement des clics sur les boutons
    const btnStops = document.getElementById('btn-stops');
    const btnVehicles = document.getElementById('btn-vehicles');

    btnStops.addEventListener('click', () => {
        util.setCurrentDisplay('stops');
        btnStops.classList.add('active');
        btnVehicles.classList.remove('active');
    });

    btnVehicles.addEventListener('click', () => {
        util.setCurrentDisplay('vehicles');
        btnVehicles.classList.add('active');
        btnStops.classList.remove('active');
    });

    const current = util.getCurrentDisplay();

    if (current === "stops") {
        btnStops.classList.add('active');
        btnVehicles.classList.remove('active');
    } else if (current === "vehicles") {
        btnVehicles.classList.add('active');
        btnStops.classList.remove('active');
    }
}

/**
 * Add pointer events to the layers
 * @param {Array<String>} layers 
 */
function setupInteractiveLayers(layers) {
    for (const layer of layers) {
        map.on('mouseenter', layer, () => { map.getCanvas().style.cursor = 'pointer' });
        map.on('mouseleave', layer, () => { map.getCanvas().style.cursor = '' });
    }
}

export function refreshMap() {
    if (util.getCurrentDisplay() === 'stops') {
        util.setLayersVisibility(map, "vehicles", false);
        util.setLayersVisibility(map, "stops", true);

        // Stops don't update often, fetch the whole belgium only one time
        if (map.querySourceFeatures("stops").length === 0) {
            fetch(
                `${API_BASE}/stops?min_lon=${belgiumBounds[0]}&min_lat=${belgiumBounds[1]}&max_lon=${belgiumBounds[2]}&max_lat=${belgiumBounds[3]}`,
            ).then(async (result) => {
                let stops = await result.json();

                map.getSource("stops").setData(stops);
            })
        }
    } else {
        const b = map.getBounds();

        util.setLayersVisibility(map, "vehicles", true);
        util.setLayersVisibility(map, "stops", false);

        // Websocket handles the rest of fetches
        fetch(
            `${API_BASE}/vehicles?min_lon=${b.getWest()}&min_lat=${b.getNorth()}&max_lon=${b.getEast()}&max_lat=${b.getSouth()}`,
        ).then(async (result) => {
            let vehicles = await result.json();
            map.getSource("vehicles").setData(vehicles);
        })
    }
}
