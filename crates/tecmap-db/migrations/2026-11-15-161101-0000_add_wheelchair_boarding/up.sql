-- Your SQL goes here
ALTER TABLE stops 
ADD COLUMN wheelchair_boarding SMALLINT NOT NULL DEFAULT 0;
