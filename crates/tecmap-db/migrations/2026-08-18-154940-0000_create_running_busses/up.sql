-- Services running on date
CREATE OR REPLACE FUNCTION get_running_services(date_when DATE)
RETURNS TABLE (
    service_id VARCHAR
)
LANGUAGE SQL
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
        AND srv.service_id NOT IN (
            SELECT exc.service_id
            FROM calendar_exceptions AS exc
            WHERE exc.exception_date = date_when
            AND exc.exception_type = 2
        )

    UNION

    -- Services ajoutés
    SELECT exc.service_id
    FROM calendar_exceptions AS exc
    WHERE exc.exception_date = date_when
      AND exc.exception_type = 1
);
$$;

-- Trips running on day (using the services list)
CREATE OR REPLACE FUNCTION get_trips_today(date_when DATE)
RETURNS TABLE (
    id VARCHAR,
    service_id VARCHAR
)
LANGUAGE SQL
AS $$
SELECT id, service_id
FROM trips
WHERE service_id IN (SELECT service_id FROM get_running_services(date_when));
$$;

-- Get seconds from midnight from current timestamp
CREATE OR REPLACE FUNCTION get_seconds_from_midnight(ts TIMESTAMP, date_when DATE)
RETURNS NUMERIC
LANGUAGE SQL
AS $$
SELECT FLOOR(EXTRACT(EPOCH FROM (ts - date_when::timestamp))) AS sec;
$$;

-- Get currently started trips
CREATE OR REPLACE FUNCTION get_running_trips(ts TIMESTAMP)
RETURNS TABLE (
    id VARCHAR
)
LANGUAGE SQL
AS $$
SELECT trip_id AS id
FROM stop_times
WHERE trip_id IN (SELECT id FROM get_trips_today(ts::date))
  AND stop_sequence = 1
  AND departure_time <= get_seconds_from_midnight(ts, ts::date);
$$;

-- Get busses 
CREATE OR REPLACE FUNCTION get_busses_running_at(ts TIMESTAMP)
RETURNS TABLE (
    trip_id VARCHAR,
    trip_headsign VARCHAR,
    arrival_time INT,
    departure_time INT,
    stop_id VARCHAR,
    stop_sequence INT,
    route_id VARCHAR,
    route_short_name VARCHAR
)
LANGUAGE SQL
AS $$
SELECT DISTINCT ON(trip_id) trip_id, t.headsign as trip_headsign, arrival_time, departure_time,
stop_id, stop_sequence, r.id as route_id, r.short_name as route_short_name
FROM stop_times
JOIN trips AS t ON t.id = trip_id
JOIN routes AS r ON r.id = t.route_id
WHERE trip_id IN (SELECT id FROM get_running_trips(ts))
  AND get_seconds_from_midnight(ts, ts::date) <= arrival_time
ORDER BY trip_id, stop_sequence ASC;
$$;

-- Get the name of the last stop of a trip 
CREATE OR REPLACE FUNCTION get_trip_last_stop(tgt_trip_id VARCHAR)
RETURNS TABLE (
    stop_id VARCHAR,
    stop_name VARCHAR
)
LANGUAGE SQL
AS $$
SELECT stop_id, s.name AS stop_name
FROM stop_times
JOIN stops AS s ON s.id = stop_id
WHERE trip_id = tgt_trip_id
ORDER BY stop_sequence DESC
LIMIT 1;
$$;

-- Get busses 
CREATE OR REPLACE FUNCTION get_next_busses_at(tgt_stop_id VARCHAR, ts TIMESTAMP)
RETURNS TABLE (
    trip_id VARCHAR,
    trip_headsign VARCHAR,
    trip_last_stop_name VARCHAR,
    arrival_time INT,
    departure_time INT,
    stop_sequence INT,
    route_id VARCHAR,
    route_short_name VARCHAR,
    route_color VARCHAR
)
LANGUAGE SQL
AS $$
SELECT trip_id, t.headsign as trip_headsign,
(SELECT stop_name FROM get_trip_last_stop(trip_id)) AS trip_last_stop_name,
arrival_time, departure_time,
stop_sequence, r.id as route_id, r.short_name as route_short_name, r.color as route_color
FROM stop_times
JOIN trips AS t ON t.id = trip_id
JOIN routes AS r ON r.id = t.route_id
WHERE
    trip_id IN (SELECT id FROM get_trips_today(ts::date))
  AND get_seconds_from_midnight(ts, ts::date) <= arrival_time
  AND stop_id = tgt_stop_id
ORDER BY arrival_time ASC, trip_id, stop_sequence ASC;
$$;
