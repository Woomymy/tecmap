//! Tecmap-db

use diesel_migrations::{EmbeddedMigrations, embed_migrations};

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

pub mod schema;
pub mod view_schema;
pub mod enums;
pub mod models;
pub mod functions;
