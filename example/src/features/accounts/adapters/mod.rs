//! Accounts on the web and in SQLite: routes, pages, the user repository, `CurrentUser`.

// spellbook:region modules (from src/features/accounts/adapters/*.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod current_user;
pub mod routes;
pub mod sqlite_user_repo;
// spellbook:end modules

// spellbook:region folders (from src/features/accounts/adapters/*/mod.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod components;
pub mod pages;
// spellbook:end folders
