-- Your SQL goes here
CREATE EXTENSION IF NOT EXISTS postgis;

CREATE TABLE stops (
    id TEXT PRIMARY KEY,
    code TEXT NULL,
    name TEXT NOT NULL,
    "desc" TEXT NULL,
    lat DOUBLE PRECISION CHECK (lat BETWEEN -90 AND 90),
    lon DOUBLE PRECISION CHECK (lon BETWEEN -180 AND 180),
    geom geometry(Point, 4326),
    zone_id TEXT NOT NULL,
    location_type SMALLINT NULL CHECK (location_type BETWEEN 0 AND 4),
    parent_station TEXT NULL REFERENCES stops(id) DEFERRABLE INITIALLY DEFERRED,
    platform_code TEXT NULL
);

CREATE INDEX stops_geom_gix ON stops USING GIST (geom);
CREATE INDEX stops_parent_station_idx ON stops(parent_station);