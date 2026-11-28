# Changelog

## Unreleased

Tier 2: the model-shaped generators, built against sorcerer main 1fc982a (list inputs,
`tables.toml`, `for`/`if` in template bodies).

- Generators: `model` (domain type, repository port, SQLite adapter with a `sample` row,
  migration, their tests, the repository in `AppState`), `form` (the form struct, its parse with
  every field's message, the form row), `crud` (`model` and `form`, then six use cases (list, create, update, delete,
  `find_<model>` for the edit form, `<model>_form_choices` for the selects), five
  routes, the index page with paging, the row, their tests), `add-field` (more fields at the
  markers, and the migration), `chart` (`shared/chart.rs` and a component: a line as inline SVG).
- `.sorcerer/spellbook/tables.toml`: the field kinds `text`, `int`, `float`, `bool`, `date`,
  `datetime` and `ref`, with `?` for an optional field. A reference is a `<select>` of the
  person's own rows, and an id that is not theirs is refused ("Choose one of yours").
- The app: `shared/form.rs` gains the field parsers (`text`, `int`, `float`, `boolean`, `date`,
  `datetime` read as UTC, `id`, `optional`), `Choices` and `FieldErrors::combined`;
  `shared/paging.rs` (`?page=N`), `shared/cell.rs` (values in table cells), the pagination
  partial, more field macros, `htmx::fragments`; `TestApp::user_id`, `test::sample_text` and
  `test::a_user_called`.
- Rules `markers-kept` and `markers-kept-in-templates` (hints), and their scry twin.
- `example/` is walkthrough steps 0 to 4: exercises, workouts with a workout page, sets (two
  references), body weight with two fields added and a trend chart. `scripts/exercises.patch`
  fills only the holes. The walkthrough no longer runs `port`, `adapter`, `component` or
  `migration`.
- CI installs spellbook from sorcerer 1fc982a.

## 0.1.0 (unreleased)

Tier 1: the scaffold and the granular generators.

- Generators: `app` (the whole app, with `auth`), `auth`, `feature`, `port`, `adapter`,
  `usecase`, `endpoint`, `page`, `component`, `migration`, `use-port`, `add-port`, `use-clock`,
  `question-mark`.
- `regions.toml` (module lists and the router list), `rules.toml` (18 rules, fixes for ports, the
  clock and unwrap), `scry.toml`, `config.toml`, `notes/conventions.md`.
- `example/`, regenerated and checked by `scripts/regenerate.sh` (accounts and an exercises feature).
- Built against sorcerer main 7ded82b (spellbook 0.5 once released): htmx, `al.css` and the
  alder-ui fonts are `copy` edits from the app generator's `files/` (`scripts/refresh-vendor.sh`
  refreshes them; `fetch-al-css.sh` is gone); migrations are named with `{= timestamp =}`; the
  app's next steps are `[notes] after`; the pack installs with `spellbook init --pack`; askama's
  `{{ }}` is written plainly; `.env.example` is a generated file; region markers are written bare
  (`// spellbook:region NAME`); the port queries use `exclude` for `mod.rs`.
- Apache-2.0 LICENSE.
