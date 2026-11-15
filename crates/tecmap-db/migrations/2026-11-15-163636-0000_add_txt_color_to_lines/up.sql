-- Your SQL goes here
DROP MATERIALIZED VIEW stop_lines;

CREATE MATERIALIZED VIEW stop_lines AS
    SELECT DISTINCT st.stop_id AS stop_id,
        r.short_name AS route_short_name,
        r.color AS route_color,
        r.text_color AS route_text_color,
        t.headsign AS heading
        FROM stop_times AS st
        JOIN trips AS t ON st.trip_id = t.id
        JOIN routes AS r ON t.route_id = r.id
        GROUP BY st.stop_id, r.short_name, t.headsign, r.color, r.text_color;

CREATE INDEX idx_stop_routes_stop_id ON stop_lines(stop_id);

DROP FUNCTION get_busses_at_between;
CREATE OR REPLACE FUNCTION get_busses_at_between(
    tgt_stop_id TEXT,
    ts TIMESTAMP,
    start_ts INT,
    end_ts INT
)
RETURNS TABLE (
    trip_id TEXT,
    trip_headsign TEXT,
    trip_last_stop_name TEXT,
    arrival_time INT,
    departure_time INT,
    stop_sequence INT,
    route_id TEXT,
    route_short_name TEXT,
    route_color TEXT,
    route_text_color TEXT
)
LANGUAGE SQL STABLE
AS $$
WITH running_services AS (
    SELECT service_id, 0 AS service_offset FROM get_running_services(ts::date)
    UNION ALL
    SELECT service_id, 86400 AS service_offset FROM get_running_services((ts::date - INTERVAL '1 day' )::date)
    -- Only run before 05h00
    WHERE get_seconds_from_midnight(ts, ts::date) < 18000
)
SELECT st.trip_id,
    t.headsign as trip_headsign,
    t.headsign as trip_last_stop_name,
    st.arrival_time - rs.service_offset AS arrival_time,
    st.departure_time - rs.service_offset AS departure_time,
    st.stop_sequence,
    r.id as route_id,
    r.short_name as route_short_name,
    r.color as route_color,
    r.text_color as route_text_color
FROM stop_times AS st
JOIN trips AS t ON t.id = st.trip_id
JOIN routes AS r ON r.id = t.route_id
JOIN running_services AS rs ON rs.service_id = t.service_id
WHERE st.stop_id = tgt_stop_id
  AND st.departure_time >= start_ts
  AND st.departure_time <= end_ts
ORDER BY (st.arrival_time - rs.service_offset) ASC, trip_id, stop_sequence ASC;
$$;
