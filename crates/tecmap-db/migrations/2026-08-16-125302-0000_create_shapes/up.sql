-- Your SQL goes here
CREATE TABLE shapes (
    id VARCHAR,
    pt_lat DOUBLE PRECISION NOT NULL,
    pt_lon DOUBLE PRECISION NOT NULL,
    pt_geom geometry(Point, 4326) NOT NULL,
    pt_sequence INT NOT NULL,

    PRIMARY KEY (id, pt_sequence)
);

CREATE INDEX shape_pt_geom_idx ON shapes USING GIST (pt_geom);

CREATE TABLE shapes_lines (
    id VARCHAR PRIMARY KEY,
    line_geom geometry(LineString, 4326) NOT NULL
);

CREATE INDEX shapes_lines_line_geom_idx ON shapes_lines USING GIST (line_geom);
