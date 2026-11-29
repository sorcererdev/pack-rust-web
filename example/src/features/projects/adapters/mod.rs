//! Projects on the web and in SQLite: routes, repositories, pages, components.

// spellbook:region modules (from src/features/projects/adapters/*.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod routes;
pub mod sqlite_milestone_repo;
pub mod sqlite_project_repo;
// spellbook:end modules

// spellbook:region folders (from src/features/projects/adapters/*/mod.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod components;
pub mod pages;
// spellbook:end folders
