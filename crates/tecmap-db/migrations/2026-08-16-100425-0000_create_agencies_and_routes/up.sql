-- Your SQL goes here
CREATE TABLE agencies (
    id TEXT PRIMARY KEY,
    "name" TEXT NOT NULL,
    "url" TEXT NOT NULL,
    timezone TEXT NOT NULL,
    lang TEXT NOT NULL,
    phone TEXT NOT NULL
);

CREATE TABLE routes (
    id TEXT PRIMARY KEY,
    agency_id TEXT NOT NULL,
    short_name TEXT NOT NULL,
    long_name TEXT NOT NULL,
    "desc" TEXT,
    "type" SMALLINT NOT NULL,
    "url" TEXT,
    color VARCHAR(6),

    FOREIGN KEY (agency_id) REFERENCES agencies(id)
);
