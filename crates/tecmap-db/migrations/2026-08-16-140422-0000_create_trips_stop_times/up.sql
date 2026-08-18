-- Your SQL goes here
CREATE TABLE trips (
    id VARCHAR PRIMARY KEY,
    short_name VARCHAR,
    direction_id SMALLINT,
    block_id VARCHAR,
    headsign VARCHAR,

    service_id VARCHAR NOT NULL,
    route_id VARCHAR NOT NULL,
    shape_id VARCHAR,

    FOREIGN KEY (service_id) REFERENCES calendar_services(service_id),
    FOREIGN KEY (route_id) REFERENCES routes(id),
    FOREIGN KEY (shape_id) REFERENCES shapes_lines(id)
);

CREATE INDEX idx_trips_service_id ON trips(service_id);
CREATE INDEX idx_trips_route_id ON trips(route_id);
CREATE INDEX idx_trips_block_id ON trips(block_id) WHERE block_id IS NOT NULL;
CREATE INDEX idx_trips_route_service_id ON trips(route_id, service_id);

CREATE TABLE stop_times (
    trip_id VARCHAR NOT NULL,
    arrival_time INT NOT NULL,
    departure_time INT NOT NULL,
    stop_id VARCHAR NOT NULL,
    stop_sequence SMALLINT NOT NULL,
    pickup_type SMALLINT NOT NULL DEFAULT 0,
    drop_off_type SMALLINT NOT NULL DEFAULT 0,

    FOREIGN KEY (trip_id) REFERENCES trips(id),
    FOREIGN KEY (stop_id) REFERENCES stops(id),

    PRIMARY KEY (trip_id, stop_sequence)
);

CREATE INDEX idx_stop_times_by_trip_id ON stop_times(trip_id);
CREATE INDEX idx_stop_times_by_stop_id ON stop_times(stop_id);

CREATE MATERIALIZED VIEW stop_lines AS
    SELECT DISTINCT st.stop_id AS stop_id,
        r.short_name AS route_short_name,
        r.color AS route_color,
        t.headsign AS heading
        FROM stop_times AS st
        JOIN trips AS t ON st.trip_id = t.id
        JOIN routes AS r ON t.route_id = r.id
        GROUP BY st.stop_id, r.short_name, t.headsign, r.color;

CREATE INDEX idx_stop_routes_stop_id ON stop_lines(stop_id);
