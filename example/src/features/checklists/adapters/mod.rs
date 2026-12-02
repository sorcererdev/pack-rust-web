//! Checklists on the web and in SQLite: routes, repositories, pages, components.

// spellbook:region modules (from src/features/checklists/adapters/*.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod checklist_routes;
pub mod checklist_rows;
pub mod memory_checklist_repo;
pub mod routes;
pub mod sqlite_checklist_repo;
// spellbook:end modules

// spellbook:region folders (from src/features/checklists/adapters/*/mod.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod components;
pub mod pages;
// spellbook:end folders
