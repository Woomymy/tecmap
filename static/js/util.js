import { refreshMap } from './ui.js'

export function formatDelay(seconds) {
    const sign = seconds > 0 ? "+" : "";
    const minutes = Math.floor(seconds / 60);

    return `${sign}${minutes} min.`
}

export function formatTime(seconds) {
    const hours = Math.floor(seconds / 3600) % 24;
    const minutes = Math.floor((seconds % 3600) / 60);

    return `${String(hours).padStart(2, '0')}:${String(minutes).padStart(2, '0')}`
}

export function getSecondsFromMidnight() {
    const now = new Date();
    const fmt = new Intl.DateTimeFormat('fr-FR', {
        timeZone: "Europe/Brussels",
        hour: "numeric",
        minute: "numeric",
        second: "numeric"
    });

    const parts = fmt.formatToParts(now);
    const h = parseInt(parts.find(p => p.type === "hour").value, 10);
    const m = parseInt(parts.find(p => p.type === "minute").value, 10);
    const s = parseInt(parts.find(p => p.type === "second").value, 10);

    return (h * 3600) + (m * 60) + s;
}

export function getDelayClasses(real_time, departure_delay) {
    return real_time ? departure_delay != 0 ? "bus-not-on-time" : "bus-on-time" : "bus-no-rt";
}

export function setLayersVisibility(map, type, visible) {
    let layers = [];
    const visibility = visible ? 'visible' : 'none';
    if (type === "vehicles" || type === "stops") {
        layers.push(`${type}-clusters`, `${type}-cluster-count`, `${type}-points`);

        if (type === "vehicles") {
            layers.push("vehicles-points-text");
            layers.push("vehicles-points-borders");
        }


    } else if (type === "shapes") {
        layers.push("route-shape-border-layer", "route-shape-layer");
    }

    layers.forEach(layerId => {
        if (map.getLayer(layerId)) {
            map.setLayoutProperty(layerId, 'visibility', visibility);
        }
    });
}

export function setCurrentDisplay(display) {
    const url = new URL(window.location);
    url.searchParams.set('display', display);
    window.history.pushState({}, '', url);

    refreshMap();
}

export function getCurrentDisplay() {
    return (new URLSearchParams(window.location.search)).get('display') || 'stops';
}

export async function loadSvg(name, url) {
    const res = await fetch(url);
    const svgText = await res.text();

    const img = new Image(512, 512);
    img.onload = () => {
        if (!map.getImage(name)) {
            map.addImage(name, img, { sdf: true, pixelRatio: 8 });
        }
    };
    img.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svgText);
}
