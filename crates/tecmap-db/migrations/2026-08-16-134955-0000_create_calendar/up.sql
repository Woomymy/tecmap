-- Your SQL goes here
CREATE TABLE calendar_services (
    service_id TEXT PRIMARY KEY,

    monday BOOLEAN NOT NULL DEFAULT FALSE,
    tuesday BOOLEAN NOT NULL DEFAULT FALSE,
    wednesday BOOLEAN NOT NULL DEFAULT FALSE,
    thursday BOOLEAN NOT NULL DEFAULT FALSE,
    friday BOOLEAN NOT NULL DEFAULT FALSE,
    saturday BOOLEAN NOT NULL DEFAULT FALSE,
    sunday BOOLEAN NOT NULL DEFAULT FALSE,
    "start_date" DATE NOT NULL,
    "end_date" DATE NOT NULL
);

CREATE INDEX idx_calendar_dates ON calendar_services (start_date, end_date);

CREATE TABLE calendar_exceptions (
    service_id TEXT,
    "exception_date" DATE NOT NULL,
    exception_type SMALLINT NOT NULL,

    FOREIGN KEY (service_id) REFERENCES calendar_services(service_id),
    PRIMARY KEY (service_id, exception_date)
);

CREATE INDEX IF NOT EXISTS idx_calendar_exceptions_date_type
ON calendar_exceptions (exception_date, exception_type)
INCLUDE (service_id);
