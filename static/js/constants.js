export const API_BASE = "/api/v1";

const protocol = window.location.protocol === "https:" ? "wss:" : "ws:";
export const WS_BASE = `${protocol}//${window.location.host}/api/v1`;

// Bounding box approximative de la Belgique: [west, south, east, north]
export const belgiumBounds = [2.1, 49.2, 6.7, 51.8];

export const STOP_SKIPPED = 1;

