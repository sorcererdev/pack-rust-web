# How this app is built

The conventions of a pack-rust-web app, for the people and the agents who work on it. scry reads
this file as context, conjure and lackey read it through scry's steering, and the spellbook rules
(`.sorcerer/spellbook/rules.toml`) check the parts a syntax rule can.

## The stack

axum 0.8 (handlers, extractors, `Router`), sqlx 0.9 on SQLite (runtime-checked SQL, migrations in
`migrations/` applied at start-up), askama 0.16 templates beside the code that renders them, htmx 4
(vendored in `static/vendor/`, pinned and hash-checked, never an unpinned URL), alder-ui for the look (`<al-*>` elements
with real controls inside), tower-sessions with its SQLite store, argon2 for passwords, `time`
for dates, UUIDv7 ids stored as text. Versions are pinned exactly in `Cargo.toml`.

## Where code goes

Each feature is a folder, `src/features/<feature>/`, with four layers. Dependencies point inward:
adapters use the service, the service uses ports, ports and the service use the domain.

| layer | holds | never |
|---|---|---|
| `domain/` | types, ids (`id_newtype!(ProjectId)`), constructors that check the rules and return `FieldErrors`, pure computation (password hashing) | the database, the web, templates, tokio, the clock (`now` is a parameter) |
| `ports/` | `#[async_trait]` traits a use case needs (`ProjectRepo`), returning `RepoError` | an implementation |
| `service/` | one `pub async fn` per command or query, its `Input`, its `Error` enum; its ports as `&dyn Port` parameters, the user as `user: &UserId` | sqlx, axum, askama, an adapter, `::now()` |
| `adapters/` | `routes.rs` (the router and its handlers), `sqlite_*.rs` (a port in SQL), `pages/` and `components/` (askama structs and templates), extractors such as `CurrentUser` | a decision that belongs in a use case |

`src/shared/` is the same idea for the whole app: the clock is a port with two adapters
(`SystemClock`, `FixedClock`), the rest is plumbing the adapters use (the database, `AppError`,
`FieldErrors`, `HxRequest`, the cross-origin guard, sessions, the layout).

## Lists nobody types

`pub mod` lines in every `mod.rs`, and the `.merge(...)` line per feature in `app.rs`, are
spellbook regions: create the file and the list follows (on save in the editor, or `spellbook
sync`). Never edit between the markers.

## A handler

A handler takes what it needs as extractors (`State(state)`, `user: CurrentUser`, `layout: Layout`,
`hx: HxRequest`, `Form(form)` last), calls one use case with `state.<port>.as_ref()` and `&user.id`,
and answers with a page or a redirect. Pages and links are plain HTML and the browser navigates: a
form posts (`<form method="post">`) and the handler answers `303` to the next page
(`Redirect::to`). htmx is for what a form cannot send: crud's edit form (`hx-put`) and Delete
button (`hx-delete`), whose handlers answer `200` with `HX-Redirect` (`htmx::navigate_to`; a `303`
would be followed by `fetch` and swapped into the form). A problem answers the whole page again
(`hx-target="main" hx-select="main" hx-swap="outerHTML"` on the form puts its `<main>` in place
of the page's). Never `hx-boost`. A form with problems comes back with them and `422`; any other use case error goes through `From<…Error> for AppError` in the
same `routes.rs`, the one place a status is chosen. Every handler takes `CurrentUser` unless the
route is public (sign-up, log-in).

## Accounts and safety

- Every table of a person's data has `user_id TEXT NOT NULL REFERENCES users (id)`, and every
  repository method takes the user and puts `user_id = ?` in its SQL. An aggregate `persistence`
  stores keeps its owner on the root's table only (`owner_id`, from its `owner: UserId` field):
  every statement on a part joins up to the root's row and names `owner_id = ?` there. A shared
  aggregate (no owner) says so in an allow comment above each statement.
- Sessions live in SQLite; the cookie is `HttpOnly`, `SameSite=Lax`, `Secure` in a release build.
  Log-in gives the session a new id.
- No CSRF tokens: `shared::csrf` refuses a POST, PUT or DELETE whose `Sec-Fetch-Site` is not
  `same-origin` (or whose `Origin` is not this host, or that has neither header), whether a plain
  form or htmx sent it. So a GET must never change anything.
- Passwords are hashed with Argon2id; a log-in with an unknown email takes as long as a wrong
  password.

## Tests

A test sits beside the file it tests: `x.rs` ends with

```rust
#[cfg(test)]
#[path = "x_test.rs"]
mod tests;
```

(`routes.rs` declares it after its imports, since `spellbook new endpoint` adds handlers at the
end.) Repositories and the service are tested on `db::in_memory()`, a fresh migrated database per
test; routes through `TestApp`, the whole app driven request by request
(`TestApp::new().await.signed_up_as("ana@example.test").await`). A path with `{id}` parts is
asked for as `test::fill_path("/projects/{id}")`, each part a fresh id that no row has (so 404);
a test of a row's own page formats the stored row's id in. A GET path with no `{…}` part
(`/tasks/trend`) is asked for as it is, and its test asserts a 200 and that a page of HTML
comes back (`spellbook new endpoint` takes `parameters`: `none`, the default, or `some`). A generator that writes known
boilerplate ships passing tests; one that writes behaviour you decide ships a red test wired to
its hole.

## Templates

A page extends `shared/layout/base.html` and takes `layout: Layout`; a component never extends
the layout. Forms that change something post; where htmx sends one (`hx-put`, `hx-delete`), write
`hx-target` and `hx-swap` on the element itself. askama escapes everything; `|safe` only renders another component.

## Models: crud, the fields and references

`spellbook new crud` writes a whole resource from a line of fields (`name:text,notes:text?`; the
kinds are in `.sorcerer/spellbook/tables.toml`, the table in the README). What it writes:

- the domain type with `new`, `update`, `as_input` and `label`; `new` and `update` refuse an empty
  required text with "Fill this in", and `invariants` (the one hole) holds the other rules on one
  input. A rule that needs other rows, such as a name unique to its person, is not an
  `invariants` rule: write the field `name:text:unique` (or run `spellbook new add-unique` on a
  model already made). In the domain, `#[cfg(test)] sample_input()` is the one sample of a valid
  input; change a value there when a rule refuses it;
- the repository (`list(user, limit, offset)`, newest first; `get`, `insert`, `update`, `delete`,
  each for one user) and its SQLite adapter, with `#[cfg(test)] sample(pool, user)`: a stored row
  (of `sample_input()`) every test starts from. The domain, repository and form tests all take
  their values from `sample_input()`, so a rule needs one edit;
- the form (every field as text; the parse collects every field's message, not the first only);
- the use cases `list_<plural>`, `create_<model>`, `update_<model>`, `delete_<model>`,
  `find_<model>` (the row an edit starts from) and `<model>_form_choices` (each reference's
  choices); the routes reach data only through the service;
- seven routes and four pages: `GET /<plural>?page=N` (the list, `<plural>_index`, each row
  linking to its page), `GET /<plural>/new` (`<model>_new`), `POST /<plural>` (`303` to the list,
  or the new page again, `422`), `GET /<plural>/{id}` (`<model>_show`: the fields, Edit, Delete),
  `GET /<plural>/{id}/edit` (`<model>_edit`), `PUT /<plural>/{id}` (htmx: `200` and `HX-Redirect`
  to the record's page, or the edit page again, `422`) and `DELETE /<plural>/{id}` (htmx: `200` and
  `HX-Redirect` to the list, or the record's page with the reason, `409`, when other rows still
  point at it: `RepoError::InUse`, from `refused_delete`). Another person's id, or a missing one,
  is `404` on each;
- a link in the nav: `src/shared/layout/links/<plural>.html`, which the `nav` region of
  `shared/layout/nav.html` includes (a signed-in person sees one link per crud, sorted). A page
  or a chart with an address of its own gets its link from `spellbook new nav-link`; a page
  written by hand may also add its own link to `nav.html` outside the region.

**References.** `project:ref:projects` is a field `project_id: ProjectId` and a column
`project_id TEXT NOT NULL REFERENCES projects (id)`. The target names both the table and the
feature folder of the model named like the field: `ProjectId` is imported from
`crate::features::projects::domain::project`. When a model lives in a feature named otherwise,
the build fails on that import, naming the path: fix the imports by hand. A reference is only
ever one of the person's own rows: `create_<model>` and `update_<model>` take the target's
repository and look each id up for the user; an id that is not found gets "Choose one of yours"
(422) and nothing is stored. The form's `<select>` lists the person's rows, at most
`<MODEL>_CHOICES` (500), named by the target's `label()` (its first field: change it to what reads
best). Deleting a row deletes the rows that need it (`ON DELETE CASCADE`), or empties an optional
reference (`ON DELETE SET NULL`).

**Unique fields.** `name:text:unique` (any kind but `ref` and `bool`; `?` still goes last) is
unique to each person. The create-table migration adds `CREATE UNIQUE INDEX <plural>_<field>_per_person
ON <plural> (user_id, "<field>")`, and the domain file lists the field in `pub const UNIQUE:
&[&str]` (empty when none is). A unique index that refuses a row is `RepoError::Conflict(columns)`,
the columns SQLite names (`shared::repo::conflicting_columns`). `create_<model>` and
`update_<model>` pass them to `shared::form::conflict_errors(columns, UNIQUE)`: the first unique
field they name gets "Already taken" (422); a conflict on no unique field stays a storage error.
That code is the same whether or not the model has a unique field. A unique field's sample is a
new value at each call (the `distinct` column of `tables.toml`), so sample rows never clash.
`add-unique` makes a field of an existing model unique: its own migration, the field added to
`UNIQUE` at `// unique fields`, and two tests; it cannot be made while two of a person's rows
share the value.

**A form on another page.** Every form carries `return_to` (not a model field; a hidden input
when set). `<Model>FormView::prefilled(form)` fills it in and `returning_to(path)` sets where to
go after an add. crud's `add_<model>` follows `return_to` only when `shared::htmx::local_path`
passes it (one leading `/`; no `//`, `\`, scheme, control character or encoded slash): the post
answers `303` there, and a form with problems comes back as the new page, keeping `return_to`.
Any other `return_to` is ignored and the form goes back to `/<plural>`.
`spellbook new embed-form` puts a model's add form on a page of any feature: the page's struct
gains `<model>_form`, its template draws it in a card of its own, and `pages/<page>.rs` gains
`<model>_form(options, [fixed,] here)`. Whatever puts the page together builds the form (it
knows the options and its own path); no second handler is written.

**Times.** A `datetime` field comes from `<input type="datetime-local">`, which sends no time
zone: the form reads it **as UTC** and the database stores RFC 3339. A time zone setting is not
built yet. A `date` is ISO 8601 (`2026-11-27`).

**Field names** are snake_case and not a Rust keyword (`type`, `match`, `where`: the build stops
on them). SQL words (`group`, `order`) are fine: the columns are quoted.

## Markers: where add-field inserts

`spellbook new add-field` adds fields to a crud model by inserting at comments its files carry,
each where a list of fields ends. Keep them; the `markers-kept` rules hint when one is gone. A
struct's fields need no marker: add-field inserts at the end of the struct.

| file | markers |
|---|---|
| `domain/<model>.rs` | `// input fields` (`as_input`), `// fields` (`from_parts`), `// checks` (`checked`), `// sample input fields` (`sample_input`), `// unique fields` (`UNIQUE`, where add-unique inserts); the ends of `<Model>` and `<Model>Input` |
| `adapters/sqlite_<model>_repo.rs` | `-- columns` (`COLUMNS`), `// fields` (the stored row into the model), `-- insert columns`, `-- insert values`, `// insert binds`, `-- update columns`, `// update binds`, `// sample fields`; the end of `Stored<Model>` |
| `adapters/components/<model>_form.rs` | `// shown`, `// pairs`, `// problems`, `// parsed`; the end of `<Model>Form` (after `return_to`) |
| `adapters/components/<model>_form_test.rs` | `// bad fields`, `// fallible` (the good form is `sample_input()`'s) |
| `adapters/components/<model>_fields.html` | `<!-- fields end -->` (the form's controls, which the new and edit pages share) |
| `adapters/pages/<plural>_index.html` | `<!-- headers end -->`, `<!-- cells end -->` |
| `adapters/pages/<model>_show.html` | `<!-- details end -->` |

The SQL markers sit inside the multi-line raw strings of the statements, so an inserted column
lands on a line of its own. add-field writes `migrations/<timestamp>_add_fields_to_<plural>.sql`;
a required column takes its kind's default in the rows already there. It refuses a reference
(the build stops on a `compile_error!` that says why): add one by hand, or make the model again.

## The router's marker

`routes.rs` of each feature carries `// routes` inside its router, on a line of its own:

```rust
Router::new()
    // routes
    .route("/projects", get(show_projects).post(add_project))
```

`spellbook new crud` and `spellbook new endpoint` insert their `.route(…)` lines after it. Keep
it: `cargo fmt` leaves a comment on its own line, but joins a router with one route and no comment
into `Router::new().route(…)`, which has no line to insert after.

## Ports: the method's name

`spellbook new port` and `adapter` name the port's first method in three files (the port, the
adapter, the adapter's test). Give both `--set method=… --set returns=…` the same values and they
agree; left empty, each file has its own hole and renaming the method means renaming it in all
three.

## Fixes that add an argument

`use-port` and `use-clock` add an argument to a use case's calls in `routes.rs` and the use case's
test, where the call is written on one line with the use case's name (`get_project(` … `)`).
A call whose arguments `cargo fmt` moved to lines of their own is found, and given the argument,
when it lacks it; but running the fix twice adds the argument twice to such a call. A call the fix
cannot find is left alone and shows as `(unchanged)`: pass the port by hand, `cargo build` names
the call.

## Migrations

One file per change, `migrations/<UTC timestamp>_<name>.sql`; never edit one that has run
anywhere: add another. Ids are `TEXT PRIMARY KEY NOT NULL`, times are `TEXT` (RFC 3339).
