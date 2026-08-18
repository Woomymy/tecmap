-- Your SQL goes here
CREATE TABLE agencies (
    id VARCHAR PRIMARY KEY,
    "name" VARCHAR NOT NULL,
    "url" VARCHAR NOT NULL,
    timezone VARCHAR NOT NULL,
    lang VARCHAR NOT NULL,
    phone VARCHAR NOT NULL
);

CREATE TABLE routes (
    id VARCHAR PRIMARY KEY,
    agency_id VARCHAR NOT NULL,
    short_name VARCHAR NOT NULL,
    long_name VARCHAR NOT NULL,
    "desc" VARCHAR,
    "type" SMALLINT NOT NULL,
    "url" VARCHAR,
    color VARCHAR(6),

    FOREIGN KEY (agency_id) REFERENCES agencies(id)
);
