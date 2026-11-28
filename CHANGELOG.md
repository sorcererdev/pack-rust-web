# Changelog

## 0.1.0 (unreleased)

Tier 1: the scaffold and the granular generators.

- Generators: `app` (the whole app, with `auth`), `auth`, `feature`, `port`, `adapter`,
  `usecase`, `endpoint`, `page`, `component`, `migration`, `use-port`, `add-port`, `use-clock`,
  `question-mark`.
- `regions.toml` (module lists and the router list), `rules.toml` (18 rules, fixes for ports, the
  clock and unwrap), `scry.toml`, `config.toml`, `notes/conventions.md`.
- `example/`, regenerated and checked by `scripts/regenerate.sh` (accounts and an exercises feature).
- Built against spellbook 0.4.0: the `# S0:` comments mark what changes once spellbook 0.5 has
  verbatim copies, `{= timestamp =}`, plan notes and `init --pack`.
