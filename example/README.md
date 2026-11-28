# Lift

A Rust web app: axum, sqlx on SQLite, askama templates with htmx 4, and the alder-ui design
system. Made with [pack-rust-web](https://github.com/sorcererdev/pack-rust-web); the conventions
are in `.sorcerer/notes/conventions.md`.

## Run it

```sh
bash scripts/fetch-al-css.sh   # once: alder-ui's al.css into static/vendor/ (pinned, checked)
cp env.example .env                  # the settings; .env is never committed
cargo run                              # creates data/dev.db, applies migrations/, serves http://127.0.0.1:3000
```

`cargo test` runs every test on in-memory databases. With [bacon](https://dystroy.org/bacon):
`bacon serve` restarts the app on save, `bacon test` reruns the tests, `bacon clippy` lints.

## Where things are

- `src/features/<feature>/`: one folder per feature, layered: `domain/` (pure types and rules),
  `ports/` (traits), `usecases/` (one `pub async fn` per command or query), `adapters/` (routes,
  SQLite repositories, pages and components).
- `src/shared/`: settings, the database, errors, the clock, ids, forms, htmx helpers, sessions,
  the layout.
- `migrations/`: one SQL file per change, applied in order at start-up. Never edit one that has run.
- Tests sit beside the file they test: `x.rs` and `x_test.rs`.

New code comes from the generators: `spellbook list` shows them, `spellbook new feature --set
feature=workouts` starts a feature.
