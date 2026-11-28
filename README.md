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
spellbook init --pack https://github.com/sorcererdev/pack-rust-web
```

That clones the pack, copies its `.sorcerer/` into your project and records where it came from
(the repository and the commit) in `.sorcerer/pack.toml`. Add `@v0.1.0` (a tag or commit) to pin
a rev. It needs spellbook 0.6.0 or later (the first with list inputs):

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/sorcererdev/sorcerer/releases/latest/download/sorcerer-spellbook-installer.sh | sh
```

## Walkthrough

**0. The app.** In an empty folder with the pack copied in:

```sh
spellbook new app --set app=tracker --set title=Lift   # prints these next steps when it is done
cp .env.example .env
cargo test                 # green: accounts, the cross-origin guard, the harness
cargo run                  # creates data/dev.db, serves http://127.0.0.1:3000; sign up in the browser
```

You have sign-up, log-in and log-out, sessions in SQLite, `CurrentUser`, the layout with alder-ui,
the home and error pages, and `TestApp` for route tests. Fill the one hole (the home page's
tagline) and commit. `spellbook check` is clean and `spellbook sync --check` up to date.

**1. Exercises: a whole resource from its fields.**

```sh
spellbook new feature --set feature=exercises
spellbook new crud    --set feature=exercises --set model=exercise --set plural=exercises \
                      --set fields="name:text,muscle_group:text?,notes:text?"
```

That lands the domain type and its rules, the repository port and its SQLite adapter, the
migration, the use cases (list a page at a time, create, update, delete, find one to edit, the form's
choices), five routes, the
index page with its add form, the row that edits itself in place over htmx, and the tests of all
of it, and a link to `/exercises` in the nav (a file of `src/shared/layout/links/`, which the
nav's `nav` region includes). The one hole is the model's `invariants`: the rules on **one input**
beyond "filled in" (a value in a range, two fields that must agree). It is not where a rule that
needs other rows goes. A name unique to its person takes three edits by hand (example/ makes an
exercise's name unique): a migration with a unique index on `(user_id, name)`, a `Conflict` arm in
`create_exercise` and one in `update_exercise`, each turning `RepoError::Conflict` into a message
on the field. conjure cannot write the migration: `.sorcerer/config.toml` fences it out of
`migrations/`. Then `cargo test`, and `/exercises` adds, edits and deletes rows.

The tests of a model start from one `sample_input()` in its domain file (a `#[cfg(test)]`
function: every field's sample value, such as `82.5` for a float). The domain test, the
repository's `sample()` and the form test all use it, so when a rule refuses a sample value you
change it once.

**2. Workouts, and a page of your own.**

```sh
spellbook new feature  --set feature=workouts
spellbook new crud     --set feature=workouts --set model=workout --set plural=workouts \
                       --set fields="performed_on:date,started_at:datetime?,notes:text?"
spellbook new usecase  --set feature=workouts --set usecase=get_workout --set port=workout_repo
spellbook new endpoint --set feature=workouts --set method=get --set "path=/workouts/{id}" --set handler=show_workout
spellbook new page     --set feature=workouts --set page=workout_show --set title=Workout
```

The granular generators write what crud does not: here a query, its route and its page, with
their holes for you to fill. The route's test asks for `test::fill_path("/workouts/{id}")`: each
`{name}` part becomes a fresh id that no row has, so the test passes on a 404 and fails on a 400
or a 5xx. Add a test that stores a row and asks for its own id (the patch does).

**3. Sets: a second model in a feature, with references.**

```sh
spellbook new crud --set feature=workouts --set model=set --set plural=sets \
  --set fields="workout:ref:workouts,exercise:ref:exercises,reps:int,weight_kg:float,rpe:float?"
```

A reference is a `<select>` of the person's own workouts and exercises, and the use cases refuse
any other id ("Choose one of yours", 422): another person's rows can never be stored.

**4. Body weight: fields added later, and a chart.**

```sh
spellbook new feature   --set feature=bodyweight
spellbook new crud      --set feature=bodyweight --set model=weigh_in --set plural=bodyweight \
                        --set fields="measured_on:date,kg:float"
spellbook new add-field --set feature=bodyweight --set model=weigh_in --set plural=bodyweight \
                        --set fields="note:text?,fasted:bool"
spellbook new chart     --set feature=bodyweight --set chart=weight_trend --set series=kg
spellbook new usecase   --set feature=bodyweight --set usecase=weight_series --set port=weigh_in_repo
spellbook new endpoint  --set feature=bodyweight --set method=get --set path=/bodyweight/trend --set handler=show_weight_trend
spellbook new page      --set feature=bodyweight --set page=bodyweight_trend --set "title=Weight trend"
```

`add-field` inserts the new fields everywhere crud listed the fields (at the markers its files
carry) and writes the migration that adds the columns. `chart` draws a line as inline SVG on the
server. `scripts/exercises.patch` is the hand-written part of these four steps: the invariants,
the home page's tagline, the workout page and the weight trend.

### Fields

`fields` is one line: items separated by commas, each `name:kind`, with `?` after it when it may
be empty. Names are snake_case and not a Rust keyword (`type`, `match`, `where`: the build stops
on them); SQL words (`group`, `order`) are fine, since the columns are quoted.

| kind | Rust | SQLite | form |
|---|---|---|---|
| `text` | `String` (empty refused) | `TEXT` | text input; a textarea when the name is `notes` or `description` |
| `int` | `i64` | `INTEGER` | number |
| `float` | `f64` (finite) | `REAL` | number, any step |
| `bool` | `bool` | `INTEGER` | checkbox (unticked is `false`) |
| `date` | `time::Date` | `TEXT`, `2026-11-27` | date |
| `datetime` | `time::OffsetDateTime` | `TEXT`, RFC 3339 | datetime-local, read as UTC |
| `ref:<plural>` | `<Name>Id` | `TEXT REFERENCES <plural> (id)` | select of the person's own rows |
| `…?` | `Option<…>` | nullable | may be left empty |

A reference `exercise:ref:exercises` is a field `exercise_id: ExerciseId`. Its target is both the
table and the feature folder that holds the model named like the field: `ExerciseId` comes from
`crate::features::exercises::domain::exercise`. When your feature is named otherwise, the build
fails on that import and names the path; fix the imports by hand. Deleting a referenced row deletes
the rows that need it (`ON DELETE CASCADE`), or empties an optional reference (`SET NULL`). The
kinds are pack data, in `.sorcerer/spellbook/tables.toml`.

## The generators

| generator | writes |
|---|---|
| `app` | the whole app outside `src/features/`, then `auth` |
| `auth` | the accounts feature and the users migration; `AppState.users` |
| `feature` | an empty slice and its router (the regions wire it) |
| `port` | an `#[async_trait]` trait with one method that takes the user |
| `adapter` | the port in SQLite with its test; the port in `AppState` |
| `usecase` | `pub async fn` with its port, the user and its input, and a red test |
| `endpoint` | the route line, the handler (takes `CurrentUser` and `HxRequest`: delete what it does not use) and a red test |
| `page`, `component` | an askama struct and template; a page extends the layout, a component never does |
| `migration` | one SQL file |
| `model` | from `fields`: the domain type, the repository port, its SQLite adapter, the migration, their tests; the repository in `AppState` |
| `form` | the model's form: what the browser sends, its parse with every field's message, the form as a table row |
| `crud` | `model` and `form`, then six use cases, five routes, the index page, the row, and their tests |
| `add-field` | more fields on a crud's model, at its markers, and the migration that adds the columns |
| `chart` | a line chart as inline SVG (`shared/chart.rs`) and the component that draws one |
| `use-port`, `add-port`, `use-clock`, `question-mark` | the fixes the rules offer |

## Developing the pack

`scripts/regenerate.sh` rebuilds `example/` from the generators (walkthrough steps 0 to 4),
fills its holes from `scripts/exercises.patch`, and runs `cargo test`, `cargo clippy -- -D
warnings`, `spellbook check`, `spellbook sync --check` and `cargo fmt --check`. CI runs it and
fails when the committed `example/` differs from what the generators write. It needs spellbook
0.6.0 or later (see above), a C compiler, `cargo`, `git`, `curl`, `patch` and
`perl` on the PATH. The walkthrough no longer runs `port`, `adapter`, `component` or
`migration`: `crud` writes what they would.

`# gap:` comments in the generators mark the places the pack works around spellbook today: an
add-field migration is named `add_fields_to_<plural>` (a path cannot loop over the fields), an
insert whose loop writes nothing leaves an empty line (`cargo fmt` removes it), and a crud model
without references carries an `#[allow(unused_variables)]` on its `<model>_form_choices` use case (a template
cannot ask whether any field is a reference). The generated code is formatted by `cargo fmt`,
which regenerate.sh runs: a template cannot know how long a line will be.

The vendored htmx, `al.css` and the alder-ui fonts are copied byte for byte from the app
generator's `files/`, with their SHA-256 in its `generator.toml`; `scripts/refresh-vendor.sh`
re-fetches them at the pinned versions. Migrations are named with `{= timestamp =}`.
`regenerate.sh` builds the app in a temporary folder (inside the pack it would find the pack's
own `.sorcerer/`) and installs the pack with `init --pack` from this checkout, so commit changes
under `.sorcerer/` before running it.

## License

Apache-2.0, the same as sorcerer. See `LICENSE`.
