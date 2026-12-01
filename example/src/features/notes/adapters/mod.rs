//! Notes on the web and in SQLite: routes, repositories, pages, components.

// spellbook:region modules (from src/features/notes/adapters/*.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod memory_note_repo;
pub mod note_routes;
pub mod note_rows;
pub mod routes;
pub mod sqlite_note_repo;
// spellbook:end modules

// spellbook:region folders (from src/features/notes/adapters/*/mod.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod components;
pub mod pages;
// spellbook:end folders
