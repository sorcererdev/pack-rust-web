# pack-rust-web

A [sorcerer](https://github.com/sorcererdev/sorcerer) pack for Rust web apps: the config, the
spellbook generators, rules and regions, and the conventions that scry, conjure and lackey read.
You copy it into a project once; from then on the project owns it and edits it.

## The stack

| | version | |
|---|---|---|
| axum | 0.8.9 | handlers and extractors; `CurrentUser` for every route behind accounts |
| sqlx | 0.9.1 | SQLite, runtime-checked SQL, migrations applied at start-up |
| askama + askama_web | 0.16.1 + 0.16.0 | templates beside the code that renders them |
| htmx | 4.0.2 | vendored to `static/vendor/`, pinned and hash-checked |
| alder-ui | 0.6.1 | `al.css` and its fonts, vendored; `<al-*>` elements, no JS |
| tower-sessions + SQLite store | 0.15.0 + 0.16.0 | sessions in the app's database |
| argon2 | 0.6.0 | Argon2id password hashes |
| time, uuid, thiserror, tracing | | dates, UUIDv7 ids stored as text, error enums, logs |

Each feature is a vertical slice, `src/features/<feature>/{domain,ports,usecases,adapters}`; tests
sit beside the file they test. `.sorcerer/notes/conventions.md` is the whole story.

## Copy it in

```sh
git clone --depth 1 https://github.com/sorcererdev/pack-rust-web /tmp/pack-rust-web
cp -R /tmp/pack-rust-web/.sorcerer .
git -C /tmp/pack-rust-web rev-parse HEAD   # note the rev you copied
```

(`spellbook init --pack <url>` will do this and record the rev in `.sorcerer/pack.toml` once
sorcerer 0.5 is out.)

## Walkthrough

**0. The app.** In an empty folder with the pack copied in:

```sh
spellbook new app --set app=tracker --set title=Lift
bash scripts/vendor.sh     # fetches htmx and alder-ui into static/vendor/, checking their hashes
cp env.example .env
cargo test                 # green: accounts, the cross-origin guard, the harness
cargo run                  # creates data/dev.db, serves http://127.0.0.1:3000; sign up in the browser
```

You have sign-up, log-in and log-out, sessions in SQLite, `CurrentUser`, the layout with alder-ui,
the home and error pages, and `TestApp` for route tests. Fill the one hole (the home page's
tagline) and commit. `spellbook check` is clean and `spellbook sync --check` up to date.

**1. A feature, from the granular generators.** The exercises catalogue, as `example/` has it:

```sh
spellbook new feature   --set feature=exercises
spellbook new port      --set feature=exercises --set port=exercise_repo
spellbook new adapter   --set feature=exercises --set port=exercise_repo
spellbook new migration --set name=create_exercises --set version=$(date -u +%Y%m%d%H%M%S)
spellbook new usecase   --set feature=exercises --set usecase=list_exercises --set port=exercise_repo
spellbook new usecase   --set feature=exercises --set usecase=create_exercise --set port=exercise_repo
spellbook new use-clock --set feature=exercises --set usecase=create_exercise
spellbook new page      --set feature=exercises --set page=exercises_index --set title=Exercises
spellbook new component --set feature=exercises --set component=exercise_row --set element=tr
spellbook new endpoint  --set feature=exercises --set method=get  --set path=/exercises --set handler=show_exercises
spellbook new endpoint  --set feature=exercises --set method=post --set path=/exercises --set handler=add_exercise
```

Every step compiles (warnings aside) and lists the holes it left: the domain type (yours to write,
`domain/exercise.rs`), the port's methods, the SQL, the use cases' bodies, the page and the row,
the handlers. Each new module's `pub mod` line, the feature in `features/mod.rs`, its router in
`app.rs` and the port in `AppState` are written for you. Fill the holes (by hand, with conjure in
the editor, or with an agent reading `spellbook holes --json`); `scripts/exercises.patch` is one
way to fill them. Then `cargo test`, and `/exercises` adds rows over htmx.

## The generators

| generator | writes |
|---|---|
| `app` | the whole app outside `src/features/`, then `auth` |
| `auth` | the accounts feature and the users migration; `AppState.users` |
| `feature` | an empty slice and its router (the regions wire it) |
| `port` | an `#[async_trait]` trait with one method that takes the user |
| `adapter` | the port in SQLite with its test; the port in `AppState` |
| `usecase` | `pub async fn` with its port, the user and its input, and a red test |
| `endpoint` | the route line, the handler (takes `CurrentUser`) and a red test |
| `page`, `component` | an askama struct and template; a page extends the layout, a component never does |
| `migration` | one SQL file |
| `use-port`, `add-port`, `use-clock`, `question-mark` | the fixes the rules offer |

## Developing the pack

`scripts/regenerate.sh` rebuilds `example/` from the generators, fills its holes from
`scripts/exercises.patch`, and runs `cargo test`, `cargo clippy -- -D warnings`, `spellbook
check`, `spellbook sync --check` and `cargo fmt --check`. CI runs it and fails when the committed
`example/` differs from what the generators write. It needs `spellbook`, `cargo`, `curl`, `patch`
and `perl` on the PATH.

`# S0:` comments mark what changes when spellbook 0.5 lands (verbatim copies for the vendored
files, `{= timestamp =}` for migrations, plan notes, `init --pack`); `# gap:` comments mark the
other places the pack works around spellbook today.
