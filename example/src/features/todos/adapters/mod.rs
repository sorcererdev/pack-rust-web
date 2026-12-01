//! Todos on the web and in SQLite: routes, repositories, pages, components.

// spellbook:region modules (from src/features/todos/adapters/*.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod memory_todo_list_repo;
pub mod routes;
pub mod sqlite_todo_list_repo;
pub mod todo_list_routes;
pub mod todo_list_rows;
// spellbook:end modules

// spellbook:region folders (from src/features/todos/adapters/*/mod.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod components;
pub mod pages;
// spellbook:end folders
