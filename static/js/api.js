import { WS_BASE } from "./constants.js";

export function initWebSockets() {
    window.ws = new WebSocket(`${WS_BASE}/ws/vehicles`);

    ws.onmessage = (ev) => {
        const geojson = JSON.parse(ev.data);
        window.map.getSource("vehicles")?.setData(geojson);
    }

    ws.onclose = () => {
        // Réessayer de se connecter
        setTimeout(initWebSockets, 3000);
    }
}
