-- Your SQL goes here
-- Services running on date
CREATE OR REPLACE FUNCTION get_running_services(date_when DATE)
RETURNS TABLE (
    service_id TEXT
)
LANGUAGE SQL
STABLE
AS $$
SELECT service_id FROM (
    -- Services réguliers (avec exclusion des services supprimés)
    SELECT srv.service_id
    FROM calendar_services AS srv
    WHERE
        start_date <= date_when AND end_date >= date_when
        AND CASE extract(dow FROM date_when)
            WHEN 0 THEN sunday
            WHEN 1 THEN monday
            WHEN 2 THEN tuesday
            WHEN 3 THEN wednesday
            WHEN 4 THEN thursday
            WHEN 5 THEN friday
            WHEN 6 THEN saturday
        END
        -- Ignore les services supprimés
        AND NOT EXISTS (
            SELECT 1
            FROM calendar_exceptions AS exc
            WHERE exc.exception_date = date_when
            AND exc.exception_type = 2
            AND exc.service_id = srv.service_id
        )

    UNION ALL

    -- Services ajoutés
    SELECT exc.service_id
    FROM calendar_exceptions AS exc
    WHERE exc.exception_date = date_when
      AND exc.exception_type = 1
);
$$;

-- No longer used
DROP FUNCTION get_trips_today;

-- Get seconds from midnight from current timestamp (drop to change signature)
DROP FUNCTION get_seconds_from_midnight;
CREATE OR REPLACE FUNCTION get_seconds_from_midnight(ts TIMESTAMP, date_when DATE)
RETURNS INT LANGUAGE SQL
IMMUTABLE
AS $$
SELECT EXTRACT(EPOCH FROM (ts - date_when::timestamp))::INT;
$$;

-- Get currently started trips
CREATE OR REPLACE FUNCTION get_running_trips(ts TIMESTAMP)
RETURNS TABLE (
    id TEXT
)
LANGUAGE SQL STABLE
AS $$
SELECT st.trip_id AS id
FROM stop_times AS st
JOIN trips AS t ON t.id = st.trip_id
WHERE stop_sequence = 1
  AND departure_time <= get_seconds_from_midnight(ts, ts::date)
  AND t.service_id IN (SELECT service_id FROM get_running_services(ts::date));
$$;

CREATE INDEX idx_stop_times_stop_trip_arrival 
ON stop_times (stop_id, arrival_time, trip_id);

-- Add ID to the index
DROP INDEX idx_trips_service_id;
CREATE INDEX idx_trips_service_id ON trips(service_id) INCLUDE (id);

DROP INDEX idx_calendar_dates;
CREATE INDEX idx_calendar_dates
ON calendar_services (start_date, end_date, monday, tuesday, wednesday, thursday, friday, saturday, sunday)
INCLUDE (service_id);

CREATE INDEX IF NOT EXISTS idx_calendar_exceptions_date_type
ON calendar_exceptions (exception_date, exception_type)
INCLUDE (service_id);

-- Get busses 
CREATE OR REPLACE FUNCTION get_busses_running_at(ts TIMESTAMP)
RETURNS TABLE (
    trip_id TEXT,
    trip_headsign TEXT,
    arrival_time INT,
    departure_time INT,
    stop_id TEXT,
    stop_sequence INT,
    route_id TEXT,
    route_short_name TEXT
)
LANGUAGE SQL STABLE
AS $$
SELECT DISTINCT ON (st.trip_id) st.trip_id,
    t.headsign as trip_headsign,
    st.arrival_time,
    st.departure_time,
    st.stop_id,
    st.stop_sequence,
    r.id as route_id,
    r.short_name as route_short_name
FROM get_running_trips(ts) AS rt
JOIN trips AS t ON t.id = rt.id
JOIN routes AS r ON r.id = t.route_id
JOIN stop_times AS st ON st.trip_id = rt.id
WHERE st.arrival_time >= get_seconds_from_midnight(ts, ts::date)
ORDER BY st.trip_id, st.stop_sequence ASC
$$;

DROP INDEX idx_stop_times_by_trip_id;
CREATE INDEX idx_stop_times_trip_arrival 
ON stop_times (trip_id, arrival_time, stop_sequence) 
INCLUDE (stop_id, departure_time);

CREATE INDEX idx_stop_times_trip_first_dept
ON stop_times (trip_id, departure_time) 
WHERE stop_sequence = 1;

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

-- Optimise trip last stop
CREATE INDEX IF NOT EXISTS idx_stop_times_trip_seq_desc
ON stop_times(trip_id, stop_sequence DESC)
INCLUDE (stop_id);

-- Get busses 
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
