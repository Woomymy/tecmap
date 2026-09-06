export const API_BASE = "/api";

const protocol = window.location.protocol === "https:" ? "wss:" : "ws:";
export const WS_BASE = `${protocol}//${window.location.host}/api`;

// Bounding box approximative de la Belgique: [west, south, east, north]
export const belgiumBounds = [2.51, 49.52, 6.15, 51.47];
