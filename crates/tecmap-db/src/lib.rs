//! # TEC Map Database utilities
//! models: `tecmap_db::models`

use diesel_migrations::{EmbeddedMigrations, embed_migrations};

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

pub mod enums;
pub mod functions;
pub mod models;
pub mod view_schema;

#[allow(clippy::wildcard_imports)]
pub mod schema;
