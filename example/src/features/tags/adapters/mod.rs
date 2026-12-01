//! Tags on the web and in SQLite: routes, repositories, pages, components.

// spellbook:region modules (from src/features/tags/adapters/*.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod memory_tag_repo;
pub mod routes;
pub mod sqlite_tag_repo;
pub mod tag_routes;
pub mod tag_rows;
// spellbook:end modules

// spellbook:region folders (from src/features/tags/adapters/*/mod.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod components;
pub mod pages;
// spellbook:end folders
