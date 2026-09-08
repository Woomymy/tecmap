export const API_BASE = "/api/v1";

const protocol = window.location.protocol === "https:" ? "wss:" : "ws:";
export const WS_BASE = `${protocol}//${window.location.host}/api/v1`;

// Bounding box approximative de la Belgique: [west, south, east, north]
export const belgiumBounds = [2.51, 49.52, 6.15, 51.47];
