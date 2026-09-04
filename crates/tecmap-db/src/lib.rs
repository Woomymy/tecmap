//! Tecmap-db

use diesel_migrations::{EmbeddedMigrations, embed_migrations};

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

pub mod enums;
pub mod functions;
pub mod models;
pub mod schema;
pub mod view_schema;
