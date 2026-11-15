-- This file should undo anything in `up.sql`
-- Get the name of the last stop of a trip 
CREATE OR REPLACE FUNCTION get_trip_last_stop(tgt_trip_id TEXT)
RETURNS TABLE (
    stop_id TEXT,
    stop_name TEXT
)
LANGUAGE SQL STABLE
AS $$
SELECT stop_id, s.name AS stop_name
FROM stop_times
JOIN stops AS s ON s.id = stop_id
WHERE trip_id = tgt_trip_id
ORDER BY stop_sequence DESC
LIMIT 1;
$$;

CREATE OR REPLACE FUNCTION get_next_busses_at(tgt_stop_id TEXT, ts TIMESTAMP)
RETURNS TABLE (
    trip_id TEXT,
    trip_headsign TEXT,
    trip_last_stop_name TEXT,
    arrival_time INT,
    departure_time INT,
    stop_sequence INT,
    route_id TEXT,
    route_short_name TEXT,
    route_color TEXT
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
    tls.stop_name AS trip_last_stop_name,
    st.arrival_time - rs.service_offset AS arrival_time,
    st.departure_time - rs.service_offset AS departure_time,
    st.stop_sequence,
    r.id as route_id,
    r.short_name as route_short_name,
    r.color as route_color
FROM stop_times AS st
JOIN trips AS t ON t.id = st.trip_id
JOIN routes AS r ON r.id = t.route_id
JOIN running_services AS rs ON rs.service_id = t.service_id
LEFT JOIN LATERAL get_trip_last_stop(st.trip_id) tls ON TRUE
WHERE st.stop_id = tgt_stop_id
  AND get_seconds_from_midnight(ts, ts::date) + rs.service_offset <= arrival_time
ORDER BY (st.arrival_time - rs.service_offset) ASC, trip_id, stop_sequence ASC;
$$;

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
    route_color TEXT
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
    tls.stop_name AS trip_last_stop_name,
    st.arrival_time - rs.service_offset AS arrival_time,
    st.departure_time - rs.service_offset AS departure_time,
    st.stop_sequence,
    r.id as route_id,
    r.short_name as route_short_name,
    r.color as route_color
FROM stop_times AS st
JOIN trips AS t ON t.id = st.trip_id
JOIN routes AS r ON r.id = t.route_id
JOIN running_services AS rs ON rs.service_id = t.service_id
LEFT JOIN LATERAL get_trip_last_stop(st.trip_id) tls ON TRUE
WHERE st.stop_id = tgt_stop_id
  AND st.departure_time >= start_ts
  AND st.departure_time <= end_ts
ORDER BY (st.arrival_time - rs.service_offset) ASC, trip_id, stop_sequence ASC;
$$;
