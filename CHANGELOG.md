# Changelog

## 0.1.0 (unreleased)

Tier 1: the scaffold and the granular generators.

- Generators: `app` (the whole app, with `auth`), `auth`, `feature`, `port`, `adapter`,
  `usecase`, `endpoint`, `page`, `component`, `migration`, `use-port`, `add-port`, `use-clock`,
  `question-mark`.
- `regions.toml` (module lists and the router list), `rules.toml` (18 rules, fixes for ports, the
  clock and unwrap), `scry.toml`, `config.toml`, `notes/conventions.md`.
- `example/`, regenerated and checked by `scripts/regenerate.sh` (accounts and an exercises feature).
- Built against spellbook 0.5: htmx and the alder-ui fonts are `copy` edits from the app
  generator's `files/` (`scripts/refresh-vendor.sh` refreshes them); migrations are named with
  `{= timestamp =}` (the `migration` generator has no `version` input any more); the app's next
  steps are `[notes] after`; the pack installs with `spellbook init --pack`; askama's `{{ }}` is
  written plainly in the templates. `al.css` is still fetched by `scripts/fetch-al-css.sh`: a
  copied `.css` is parse-checked and the CSS grammar rejects its `@container anchored(...)`.
