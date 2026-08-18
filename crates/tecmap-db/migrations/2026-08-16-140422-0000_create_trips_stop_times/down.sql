-- This file should undo anything in `up.sql`
DROP MATERIALIZED VIEW IF EXISTS stop_lines;
DROP TABLE IF EXISTS stop_times;
DROP TABLE IF EXISTS trips;
