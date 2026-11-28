//! What every feature uses: settings, the database, errors, the clock, ids, forms, htmx helpers,
//! sessions, the layout and the pages that belong to no feature.

// spellbook:region modules (from src/shared/*.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod clock;
pub mod config;
pub mod csrf;
pub mod db;
pub mod error;
pub mod flash;
pub mod form;
pub mod htmx;
pub mod ids;
pub mod layout;
pub mod repo;
pub mod sessions;
pub mod signed_in;
pub mod test;
// spellbook:end modules

// spellbook:region folders (from src/shared/*/mod.rs; edit .sorcerer/spellbook/regions.toml, not this block)
pub mod pages;
// spellbook:end folders
