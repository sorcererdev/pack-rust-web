# Changelog

## 0.2.0 (unreleased)

- **Dry-run fixes.** The generated sqlite repository tests pass when a migration seeds the table (the
  delete test compares counts, "reads back whole" checks the list contains the root, "newest first" looks
  at the two rows the test made). The aggregate-root starter writes a date as `time::Date` and a
  datetime as `time::OffsetDateTime` (the new `qualified` column of `tables.toml`), so a use case that
  copies a parameter's type builds without an import. The rows files and their tests carry
  `#[rustfmt::skip]`, so `cargo fmt --check` passes right after `spellbook sync` rewrites them. The
  aggregate-root description says what the file holds: public fields, no getters.

- **Tests run from the editor.** The Rust language file carries the `[test]` keys `spellbook test` reads
  (`test_id`, `file_id`, `run_tests`, `run_file`, `run_all` with `cargo test --lib`, and `[test.lines]`), and
  `queries/tests.scm` says a test is a function under `#[test]` or `#[tokio::test]`. A `#[should_panic]` test's
  result is read by its own name, and libtest's `note:` advice is left out of a failure's message. `pack.toml` needs sorcerer 0.16.3 (an older conjure refuses the new keys).

- **The `usecases` layer is now `service`.** Only the layer's name changes; what lives in it does not: each
  file is still one use case, a command or a query, `pub async fn` with its `Input` and `Error`.
  `src/features/<feature>/usecases/` is `src/features/<feature>/service/`, the generator `usecases` is
  `service` (`spellbook new service --set root=Note`; step 3 of the aggregate sequence is "Service"), the
  rules are `service-uses-ports` (was `usecases-use-ports`), `service-takes-user` (was `usecases-take-user`,
  also the key in `.sorcerer/config.toml` and the allow comments) and `routes-call-service` (was
  `routes-call-usecases`), and a record's `[steps.usecases]` is `[steps.service]`. The `usecase` generator
  (one use case, `--set usecase=…`) and its templates keep their names. `pack.toml` is 0.2.0.

  **Migrating an app** made with an earlier pack (needs the engine to be 0.14 or later; nothing else changes):
  1. Commit your work. `spellbook init --update` the pack, then commit the update (a file of the pack you had
     edited is kept and the new copy is put under `.sorcerer/pack-new/`: merge it).
  2. Run `scripts/migrate-usecases-to-service.sh` from a checkout of this pack, with your app as its argument
     (`scripts/migrate-usecases-to-service.sh path/to/app`), or from inside the app. It refuses a tree with
     uncommitted changes and does not commit. It moves each `usecases/` folder to `service/`, rewrites `mod`,
     `use` and path mentions in `src/`, the app's `README.md`, `.sorcerer/config.toml`, `owned.toml`,
     `baseline.toml` and the records, renames the three rule ids (allow comments included), renames
     `[steps.usecases]`, and removes the old `usecases` generator the update left behind. Running it again
     changes nothing.
  3. `spellbook sync` (the modules regions list `service` in its new place), `cargo fmt`, `spellbook check`
     and `cargo test`; read `git diff` and commit. Lines the script could not decide (a comment of your own,
     an edited pack file) are listed at the end of its output.

  `scripts/check-migration.sh` (a CI step) runs the script on `example/` as it was before the rename and
  compares the result with the committed `example/`.

- **Rust tests are found beside their file.** The pack ships `.sorcerer/languages/rust/language.toml`
  (`[test] tests_for = "{= dir =}/{= stem =}_test.rs"`), so conjure finds `x_test.rs` for `x.rs`, which is
  where this pack's apps put them (`x.rs` ends with `#[cfg(test)] #[path = "x_test.rs"] mod tests;`).
  sorcerer 0.15.0 no longer ships a `[test]` for Rust, so the pack names it and its `[test]` is the one in use. `spellbook init` and `init --update` install the file with the rest of `.sorcerer/`; an app
  that edited its own is kept and the new copy goes under `.sorcerer/pack-new/`.

## Unreleased (in main, no version yet)

- **Needs sorcerer 0.15.** `pack.toml` says `sorcerer = ">=0.15"` (it was `>=0.14`), and CI installs
  `sorcerer-spellbook` 0.16.0 from crates.io (it was 0.14.0; 0.15.0 before the 0.16 repin). 0.15 ships no `[test]` for Rust, so the pack's
  own is the one in use.

- **Method forms are placed by the model, and the detail page has no hole.** `aggregate-routes`
  writes every `<root>_show.html` whole, the `layout` hole is gone. Each method's form sits by
  what spellbook's model says of its parameters (new in the engine: `acts_on`, the part whose id it
  takes; `counts`, the list its place counts in; `one_path`; a parameter's `part` and the role
  `position`; each type's `id_path`): inside the part whose id it takes (`log_set(entry, …)`),
  beside each set inside its entry (`remove_set(entry, set)`), beside each item of the list it takes
  a place in (`move_up(entry: usize)`), once below the parts when it takes neither (`add_entry`),
  and once below with its ids and places as fields when they lead to no one part
  (`swap_entries(first: usize, second: usize)`, a place whose name names none of the part's
  lists, a part inside an enum's variant). Each part's macro now takes the parts with an id
  that hold it (`show_set(entry, set)`), so a form inside it can give every id. The forms read a
  place with the role `position`, not the type `usize`. `layout.md` is now the guide to the
  placement and to restyling. A new fixture, `scripts/fixtures/workout.rs` (the tracker's
  workout), is stored with its pages, and `scripts/regenerate.sh` checks each form's place. The
  TodoList page is no longer filled by hand. Needs the sorcerer engine with these facts (sorcerer
  main after #34; CI is pinned to it until 0.14 carries them).
- **A value kept inside an enum's variant is stored, and the shapes the rows file does not write
  are refused up front.** `Load::Added { weight: Weight }` (the tracker's shape) gets its columns
  in its holder's row (`load_added_weight_amount`, `load_added_weight_unit`), and `to_rows`,
  `from_rows` and `full_sample` write it, whether the enum is kept inline or in a table of its
  own. `persistence` refuses, before writing anything, each shape it does not write yet, naming
  the shape and the way out: a list or table under a value kept inline or under a variant, a value
  three deep, a value inside one a variant holds, an optional value or an enum with data inside a
  variant, and an enum whose one variant holds data (its `[[refuse]]` entries, readable config in
  `generator.toml`). Before, the rows file did not build for them. `scripts/fixtures/checklist.rs`
  gains `Needs::Supplies { amount: Amount }`, and `scripts/regenerate.sh` checks a refused shape's
  sentence. Needs a spellbook with `[[refuse]]` (sorcerer main after #33; 0.14).
- **A rows file that stops building says why, and what to do for now.** Its header says it
  follows the tables approved for the model as it was, that running the storage step again stops
  today on `ports/<root>_repo.rs` (already there), and to add the column by hand meanwhile; the
  README's "Known limits of the rows file" says the same. `scripts/regenerate.sh` checks that
  `spellbook status` says it under the waiting storage step.

- **The rules skip test-only code.** `handlers-no-unwrap` and `no-panic` now carry
  `except_annotated = '^#!?\[cfg\(test\)\]$'`, so an `unwrap`, `expect` or `panic!` inside a
  `#[cfg(test)]` item (or a file or module under `#![cfg(test)]`) is not reported, as in a
  `mod tests` written in the same file. `*_test.rs` files stay excluded. The pack now needs
  sorcerer 0.12 (`pack.toml` says `>=0.12`), because an older engine refuses the key.
  `scripts/fixtures/note.rs` has a `#[cfg(test)]` function using all three, so
  `scripts/regenerate.sh` fails if the skip stops working.

- **A detail page with no form to place is written whole.** When `aggregate-routes` has no method
  form to put among the parts (a read-only root, or no method ticked), `<root>_show.html` has no
  `layout` hole: its parts are written as a plain default, one askama macro per type the root
  holds, each calling the macros of what it holds (values in a `<dl>`, a list as an `<al-stack>` of
  cards that says when it is empty, an optional part when it is there, an enum as its variant's
  name). The page is written once and is the person's from then on. With method forms the hole
  stays: a form goes beside the part its method acts on, and the template cannot yet tell which
  part that is (it would need, on each method, the part it acts on and whether it takes a place in
  a list). `layout.md` covers both. A new shared fixture, `scripts/fixtures/checklist.rs`, is
  stored with read-only pages, and `scripts/regenerate.sh` checks its page has no hole and calls a
  macro per type. The route tests of a root with no edit and no method no longer leave `person`
  unused.

- **The rows file is written, and spellbook owns it.** `persistence` writes `to_rows`, `from_rows`
  and `full_sample` from the model and the approved tables (one function per table and one per
  value kept inside a row): values kept inline (an optional one is `None` when all its columns are
  empty), enums with data, plain enums by variant name, narrowing casts (`u32` kept as `i64`),
  lists of plain values, values in tables of their own and references. `rows.rs` and
  `rows_test.rs` are owned files (`owned = true`): the first line says so,
  `.sorcerer/spellbook/owned.toml` lists them, and `spellbook sync` writes them again from the
  record's approved tables. The three holes, their note and `guidance/mapping.md` are gone, as are
  `id_type!` (reference ids are imported once each) and the persistence parts of
  `hand_written.patch`. The rows tests also refuse a second row of a single value, an unknown
  variant name and a number out of range. The TodoList fixture gains a value kept inline
  (`Item.window`, optional) and one in each step (`Step.effort`). `scripts/regenerate.sh` checks no
  rows hole, the owned line and entry, formatter peace (`cargo fmt` then `sync --check`), a hand
  edit written again, and a rows file that waits while the record is stale. Needs spellbook 0.12
  with the rows data (sorcerer #31, #32).
  Review fixes: an optional inline value reads its absence from the columns of the values inside
  it too (`Option<Hold { reason: Blocker }>`, `Some(Window { note: None, span })` now come back);
  the sample's second item keeps optional parts with empty optional fields, and a rows test
  round-trips the root sampled at each place; one type in two tables gets two row structs
  (`LoadKeptLoadsRow`); Corrupt messages name the row; `tables.toml` no longer accepts `u64`,
  `usize` or `f32` for a kind. The fixture's `Window` holds a `Span` and an optional note, and a
  step may have a `Hold`.
  An optional value kept inline has a presence column (`model.toml`: `present =
  "{= field =}_present"`, `kinds = { …, presence = "bool" }`, spellbook #32): `to_rows` writes
  `true`, `from_rows` reads absence from it alone, so a value whose every field is empty comes
  back (the fixture's `Step.remark: Option<Remark>`). An existing project's migration lacks the
  column: add it (`<field>_present INTEGER NOT NULL DEFAULT 1` where the value is there).

- **Short kinds and one import each.** `tables.toml`'s `rust` column is short (`Date`,
  `OffsetDateTime`, `UserId`) and a new `import` column holds the `use` line; `model.toml` names it
  (`kinds = { …, import = "import" }`). `aggregate-root`, `model` (for a date field), `add-field`
  (adds `use time::Date;` once) and the rows file write the imports of the kinds they use, the
  rows file's in rustfmt's order (`tables.used_kinds`). Needs spellbook 0.12.

- **Public fields** (`model.toml`: `fields = "public"`, `rebuild` removed). Every generator reads
  fields (`stored.id`, `workout.entries`) and builds with struct literals: `aggregate-root` writes
  `pub` fields with no getters and no `from_parts` (`new` builds a literal), and `persistence`,
  `service`, `aggregate-routes`, their tests, pages and guides (`mapping.md`, `refusals.md`,
  `layout.md`) follow. The fixtures and `hand_written.patch` are rewritten the same way.
  `scripts/regenerate.sh` checks a private field is a model problem. `crud`'s model keeps its
  private `from_parts` helper (its `// fields` marker is add-field's insert point). Needs
  spellbook 0.12. An existing project writes its fields `pub` before running a generator again.

- **The `aggregate` generator is now `aggregate-root`** (name "Aggregate root"; its description says
  it is optional). The `aggregate` sequence keeps its name; its step 1, Domain model, has no
  generator any more: it is done by hand (`id = "domain-model"`) and the sequence names
  `start = "aggregate-root"`, the starter the status offers for a new root. `spellbook status`
  has a screen in `scripts/expected/todo_list.before_persistence.status.txt`. Needs spellbook 0.12.
  An existing project that runs `spellbook new aggregate` runs `spellbook new aggregate-root`.

- App: `bacon serve` also restarts on a new migration (`watch = ["migrations"]`); the layout
  preloads the Geist font so the page does not flash in a fallback font; the migration's first
  line is just its name, and the `user_id` advice moved into the statements hole's description.
- Review fixes for the pages:
  - an error variant with data no longer stops `aggregate-routes`;
  - a method with no parameters, or only optional and bool ones, builds clean and is tested by
    sending each field a text it refuses, not an empty form;
  - the PUT test reads the saved values back;
  - a part's id and a place in a list (`usize`) are hidden fields the layout gives;
  - the in-use delete test names the approved table and key (`a_row_naming`);
  - the read-only test covers PUT and the method routes;
  - an unreadable PUT for another person's id is 404.
  - README: known limits.
- `aggregate-routes` brings what its pages need in files it owns, written once when missing
  (`src/shared/aggregate_pages.rs`: `navigate_to`, `number`, and the route tests' cross-site and
  `with_field` helpers; `src/shared/components/aggregate_fields.html`: the form controls), and no
  longer adds to `shared/form.rs`. An app made by an older pack, or whose `field.html` differs,
  builds the pages; `scripts/regenerate.sh` proves it in an app with an older `test.rs` and a
  `field.html` whose controls take a `form_id`.
- A writable root with no method no longer leaves an unused import (Exercise, step 12 of
  `scripts/regenerate.sh`, covers it).

- Review fixes for the use cases and the sequence:
  - a method with no parameters builds clean (the use case takes its input apart);
  - a refusal hole only sets up: it gives `(aggregate, input)` pairs and the test calls the use
    case, so a fill cannot make a refusal without one;
  - only the owner field is the signed-in person: another `UserId` parameter is an input;
  - step 1 needs `<root>_test.rs` and runs only that root's tests, so it cannot pass on none;
    step 2 runs only the root's rows and repository tests;
  - `persistence` writes `a_row_naming` beside `stored_sample`, for the approved table and key;
  - the Note fixture gains `clear()`, `tidy(shout, suffix)` and `NoteError::TooLong { max }`, and
    both fixtures have tests beside them.

- **The `aggregate` sequence** (`.sorcerer/spellbook/sequences/aggregate.toml`): step 1 Domain
  model (`aggregate`) and step 2 Persistence (`persistence`), each with a check that runs its
  generated tests (`cargo test --lib features::<feature>::domain` and `::adapters`).
  `spellbook steps aggregate --set root=<Root>` shows where a root stands. Needs a spellbook with
  sequences (not in 0.10.0); the records now carry `shared`. Step 3, Use cases (`service`): done
  when find and list are written, every method is written or left out (`<method> new` otherwise),
  the `refuse_…` holes are filled and `cargo test --lib features::<feature>::service` passed.
  Step 4, Routes and pages (`aggregate-routes`): done when `<root>_routes.rs` is written, its
  layout hole is filled and `cargo test --lib features::<feature>::adapters::<root>_routes`
  passed.
- **New generator `aggregate-routes`: an aggregate's plain pages.** The list, new page
  (`POST` then `303`), detail page, edit page (`hx-put`, `200` and `HX-Redirect`), delete
  (`hx-delete`; `409` while in use) and a `POST /<plural>/{id}/<method>` form per method (`303`
  back, or `422` with the message by that form), in `adapters/<root>_routes.rs` and its pages. The
  handlers call only use cases. Another person's id or a missing one is `404`; a cross-site write
  is `403`; a read-only shared root gets the list and its page only. The detail page's nested
  layout is its one hole, with `guidance/layout.md`. The route tests cover each of these.
  A `<select>` shows each row by its label, and a refusal shows as a sentence from the error
  variant's name (`SameList` is "Same list."), so the domain needs no `Display`.
- `service`' `list_<plural>` gains `label`: a row's first text field, or its id.
- `tables.toml`'s kinds gain `typed`, a text the form field accepts (what a route test sends).
  `shared/form.rs` gains `number::<T>` (a method's own number type), added when it is missing.
- `routes-call-service` checks every `adapters/*routes.rs`, not only `routes.rs`.
- `scripts/regenerate.sh` writes the routes of Tag (read-only), TodoList (its items laid out by
  hand) and Note.
- **New generator `service`: an aggregate's service layer.** `create_<root>` (from `new`),
  `find_<root>`, `list_<roots>`, `delete_<root>`, `update_<root>` (through `edit`) and one
  `<method>_<root>` per ticked method (find the person's own, call it, save the whole aggregate),
  each a command or a query taking `user: &UserId`. Every one is scoped to that person, and each
  reference in the input to one person's root is checked to be theirs (`NotYours`); a refusal
  saves nothing. A shared root is asked who may change it (`read-only`: find and list only). Left
  out methods and the answer are remembered in the record. Tests run on the in-memory repository;
  each method's refusals are one hole, `refuse_<method>`, with `guidance/refusals.md`. Writes
  `src/shared/sample.rs` (`Sample`, a value of each plain type for the tests) once per app.
- `persistence`'s in-memory repository gains `keep_a_sample` (a full sample, kept), which the use
  case tests start from (and `a_row_naming`, beside `stored_sample`). **Apps stored with an older pack** lack them: copy them into each
  `memory_<root>_repo.rs` by hand (as a newly generated one has it) before running `service`.
- The `aggregate` starter's `edit` gets its `too_many_arguments` exception right when one of 7 or
  more fields is the owner (seven fields: an `allow`, since `self` makes eight arguments only
  without an owner).
- `scripts/regenerate.sh` stores `Note` and writes the use cases of Tag (read-only), TodoList
  (`tick` left out, then added) and Note. CI installs sorcerer `s4b` at `59b4431`.
- The `user-scoped-sql` rule skips the files written for a shared aggregate
  (`except_written_for = "shared"`, read from its record). Shared adapters keep their allow
  comments for now.

- **`model.toml` names the constructor and the edit method** (`constructor = "new"`, `edit =
  "edit"`), which the service step will read. The `aggregate` starter writes `pub fn edit(&mut
  self, <every field but the owner>)` beside `new`, with a test. Needs a spellbook that reads the
  two keys (after 0.10.0); until it is released, CI installs the sorcerer revision that has them.
  `scripts/regenerate.sh` also checks a hand-written `Note` (an owned reference to a todo list).

**Breaking for apps made with the old `crud`: crud is plain pages now.** An app generated
before this keeps its inline-row crud and still builds; running the new `crud` for another model
in the same feature, or `add-field` and `embed-form` on an old crud's files, expects the new
files (`<model>_fields.html`, `<model>_show.html`, `<Model>FormView`) and stops on a missing
marker or fails to build. Make the model again with the new crud, or move it over by hand.

- **`crud` writes a list, a new page, a record's page and an edit page**, no inline forms:
  `GET /<plural>` (each row links to its page; a "New <model>" link above the table; no form in
  the list), `GET /<plural>/new`, `POST /<plural>` (`303` to the list, or the new page again,
  `422`, values kept), `GET /<plural>/{id}` (the fields, Edit, Delete, back to the list),
  `GET /<plural>/{id}/edit` (Cancel back to the record's page), `PUT /<plural>/{id}` and
  `DELETE /<plural>/{id}`. The edit form (`hx-put`) and the Delete button (`hx-delete`, with
  `hx-confirm`) are the only htmx in crud's output: on success they answer `200` with
  `HX-Redirect` (to the record's page after an update, to the list after a delete), which htmx 4
  follows as a full page load; a problem answers the whole page, whose `<main>` replaces the
  page's own (`hx-target="main" hx-select="main"`). Another person's id, or a missing one, is
  `404` on every route that takes one; every write passes the cross-origin guard. The row
  component (`<model>_row.rs/.html`) and the htmx fragments are gone; the index page lost its add
  form and its htmx.
- A delete that other rows still point at (a table with no `ON DELETE CASCADE`) is refused:
  `delete_<model>` gives `InUse`, and the record's page comes back with the reason, `409`.
  `model`'s repository maps its delete through `refused_delete`.
- New generator `repo-in-use`: `RepoError::InUse` and `refused_delete` in `shared/repo.rs` when
  the app lacks them, taken out of `persistence`, which now uses it, as `model` does.
- `htmx::navigate_to(path)` (`200` and `HX-Redirect`): crud adds it to `shared/htmx.rs` when the
  app lacks it.
- `form` writes `<Model>FormView` (`to_add(action, cancel, options)`, `to_edit(action, form,
  options)`, `prefilled`, `returning_to`, `with_errors`) in place of `<Model>FormRow`
  (`after_adding` and `with_references_only` are gone), drawn by `<model>_form.html` (a plain post
  to add, an htmx `PUT` to edit) around `<model>_fields.html`, the controls stacked in the form.
  The `field.html` macros `control`, `textarea`, `checkbox` and `select` no longer take a
  `form_id`.
- `embed-form` draws the hosted form in a card of its own and writes `<model>_form(options,
  [fixed,] here)` (was `<model>_form_row`); the form posts, answers `303` back to the page, and a
  form with problems comes back as the model's new page, keeping `return_to`. The walkthrough's
  step 3 puts it on crud's own project page: `endpoint` and `page` no longer make one.
- `add-field` inserts into the form's controls (`<model>_fields.html`), a column of the list
  (`<plural>_index.html`, `<!-- headers end -->` and `<!-- cells end -->`) and a line of the
  record's page (`<!-- details end -->`).
- `TestApp::form_from_another_site` (a forged request) and `test::a_row_naming` (a row that keeps
  another from being deleted) for route tests.
- `component` is described as a piece of a page, not an htmx fragment. New rule `no-hx-boost`;
  the marker rules follow the new templates.

- **`plural` no longer follows the model** in `crud` and `model`: the form leaves it empty and you
  type it (`--set plural=…` on the command line). A guessed plural typed over while you wrote the
  model was more trouble than it saved.

Storing an aggregate (needs spellbook 0.10.0):

- New generator `persistence`: `spellbook new persistence --set root=TodoList` writes, from the
  aggregate and the tables approved for it (`spellbook tables TodoList`, or the window's Tables
  control; `--set tables="TodoList.items.estimate=inline"` on the command line), the migration
  (`<timestamp>_create_<root>_tables.sql`), the repository port (`find`, `list`, `save`,
  `delete`, each for one owner; none for a shared root), `adapters/<root>_rows.rs` (a row struct
  per table, `<Root>Rows`, `RowId` for the parts with no id of their own, `position_of`, and three
  holes: `to_rows`, `from_rows`, `full_sample`), the SQLite repository (a save is one transaction:
  the root's row added or written over when it is the owner's, the parts' rows removed, then
  added parent first and in order; a read joins each part up to the root's row and orders it by
  each parent's position, then its own), an in-memory repository for the tests of use cases, and
  their tests. `AppState` gains the repository. The plan writes the aggregate's record under
  `.sorcerer/spellbook/records/`.
- `guidance/mapping.md` beside the generator is the guide the three holes name: how values go
  into rows and back, ids and added keys, positions, inlined values, corrupt rows and their
  sentences, the full sample.
- A reference column's id type in a row struct is `id_type!(TagId)`, a macro the rows file
  writes from the model's references (now including those inside an enum's variants), keyed by
  the column's `core`: a reference inside a value or an enum kept inline is typed too.
- A reference column points at the referenced table's key column as approved
  (`REFERENCES "tags" ("tag_key")`), from the layout's `target_column`, and so does each join; a
  renamed root key no longer breaks the aggregates that point at it. Table and index names are
  quoted. `id_type!` is keyed by the root and its id type (`id_type!(Tag: TagId)`).
- `RepoError::InUse` and `refused_delete`: a persistence delete refused by a foreign key, a root
  another aggregate still points at. `persistence` adds them (and their test) to the app's
  `shared/repo.rs` when it lacks them, so an app made by an earlier pack builds; the `app`
  template is unchanged (now through `repo-in-use`). The memory repository cannot see other aggregates and says so.
- `markers-kept` finds `model`'s domain files by `fn checked(input: `, which only `model` writes,
  not by `fn from_parts(`: an aggregate's domain file (from `aggregate` or by hand) is no longer
  flagged, so a new project's `spellbook check` is clean.
- The guide asks for `return …;` only when helper `fn`s follow the story (clippy refuses a needless
  one), and has a worked `from_rows`.
- Saving another person's root id is `Conflict` naming the key and the owner column; a part with
  its own id still in another aggregate is `Conflict(["id"])`, in SQLite and now in memory too.
- The rows tests check a missing parent for each table with a parent and a gap for each list. The
  guide covers values kept in their own table, lists of plain values and variant column names.
- `model.toml` `[tables]` gains `variant` (a variant's column, `added_kg`) and `names = "snake"`,
  and `tag` filters its field (`{= field|snake =}_kind`), as spellbook c93ba8f requires. The
  templates take each table's `position` and each path step's from the layout.
- `aggregate` no longer says persistence makes the unique index of a `:unique` field: it says to
  add it with `spellbook new migration` once persistence has made the table.
- A shared root's adapter carries `// spellbook:allow user-scoped-sql — <Root> is shared: every
  person reads it` above each statement.
- `user-scoped-sql` takes an aggregate's `owner_id` as it takes a model's `user_id` (scry's
  `user-scoping` rule and `conventions.md` say so too).
- The example app gains step 6: a shared `Tag` and the hand-written `todos::TodoList`
  (`scripts/fixtures/todo_list.rs`, whose items now have an optional estimate kept in its own table and an optional blocker (an enum
  with data) kept inline, both pointing at a tag, labels (a list of text), and
  ordered steps with no id), both stored, with their holes filled in `scripts/hand_written.patch`.
  `regenerate.sh` checks each record against `scripts/expected/<feature>.<root>.record.toml`,
  with the time a step ran set to one fixed time.

The domain model (needs spellbook 0.11.0; CI installs it from sorcerer revision 91eed20 until it
is released):

- `model.toml` has a `[tables]` section: the names of the tables and columns the persistence step
  proposes (`sets`, `entry_id`, `position`, `weight_value`) and the rule choices (inline values,
  the owner on the root, surrogate ids for parts, ordered lists), and its `kinds` line names the
  kinds table's `suffix` column. `scripts/expected/todo_list.tables.txt` is the proposal for the
  hand-written TodoList.
- `.sorcerer/spellbook/model.toml` says where aggregates live (`src/features/*/domain/*.rs`, one
  per file, accounts left out), the id, reference and owner names, `from_parts` as the way a type
  is rebuilt, and where a repository lives. `spellbook model` reads aggregates with it.
- `tables.toml` has an `accepts` column (an `i32` or `u32` counts as an int, an `f32` as a float)
  and a `user` kind: the person a row belongs to, a `UserId`. `crud`, `model`, `form` and
  `add-field` make their own `user_id`, so their Kind menus leave `user` out.
- New generator `aggregate`: `spellbook new aggregate --set root=todo_list --set
  fields="title:text:unique,owner:user,due_on:date?"` writes the root's file and its test (id, private
  fields, getters, `from_parts`, `new`, an empty `impl`, a `sample()`), for you to finish in Rust:
  owned parts and references are written by hand, so its Kind menu leaves `ref` out. Then
  `spellbook model TodoList` reads it back. The example app has one (walkthrough step 5).
  With 7 fields or more, `from_parts` (and from 8, `new`) carries an
  `#[expect(clippy::too_many_arguments)]` with its reason, so clippy stays clean.
  A field may be `:unique` (the form's Unique column): it is listed in the root's `UNIQUE`, which
  nothing keeps by itself: once `persistence` has made the table, add the unique index with
  `spellbook new migration` (`persistence` does not read `UNIQUE`). The feature defaults to the
  root's plural on the command line too (it went into `accounts` when that was the only feature).
- An owned type may have an id of its own (`Item { id: ItemId, … }`): spellbook reads it as owned,
  not as a second root. `accepts` lets `text` take a `&str` parameter.

The fields form in full words (needs spellbook 0.10.0; CI installs it from sorcerer revision
c9121c0 until it is released):

- `fields` in `crud`, `model`, `form` and `add-field` is `{name}:{kind}:{target?}` with a `unique`
  flag. The third part is now `target` (labelled "Points to", only for a `ref`, and `crud` and
  `model` check that the table exists), and `unique` is a flag that applies to text, int, float, date
  and datetime. Templates read `f.unique` and `f.target` (were `f.extra == "unique"` and `f.extra`).
  The comma text is unchanged: `name:text:unique`, `project:ref:projects`, `notes:text?`.
- The kinds in `tables.toml` have a `label` column (`text: words`, `reference: points to a row in
  another table`), which the form's Kind menu shows.
- A `unique` on a bool or a ref, and a ref without a table, are now refused by spellbook with a
  sentence in plain words, so the compile_error! lines `model` wrote for them are gone.

For the generator window (spellbook 0.9.0, which this pack now needs):

- **Breaking for packs: every input needs a `label` or a `prompt`.** A pack of your own whose
  inputs have neither fails to load with 0.9.0. This pack gives every input a `label` (two or three
  words) and a `help` (one plain sentence with an example) in place of its `prompt`.
- `app` and `title` have defaults: the app is the project folder's name in snake case, the title
  is the app's name in title case. `plural` in `crud` and `model` follows the model (`project` is
  `projects`).
- `feature` takes a new name in `crud`, `model`, `form`, `page`, `endpoint`, `usecase`, `port` and
  `adapter` (`allow_new`). `crud` and `model` make a missing feature first, so
  `spellbook new crud --set feature=projects ...` in a fresh app is the whole first step. The
  `feature` generator leaves files that are there alone, so the two plannings of the same feature
  (crud's and its model's) do not collide; `spellbook new feature` for a feature that exists now
  says "nothing to do" instead of stopping.
- `fields` has a label and help for its `kind` and `extra` columns; `extra` suggests `unique` and
  the features, and a `ref` to a table that does not exist stops the plan: "`people` does not
  exist yet: run `spellbook new crud` for it first".
- One example domain throughout the README, the help and the generators' examples: projects and
  tasks, `app=todo title=Todo`. `scripts/exercises.patch` is `scripts/hand_written.patch`, and
  `example/` is a todo app: a project page with its add-task form, and a chart of the hours
  planned for the next 30 days.
- CI installs spellbook from the sorcerer revision that has these keys until 0.9.0 is released.

Fixes from the second dogfood trial (a lift tracker built with spellbook 0.7.0):

- Every feature's router carries a `// routes` comment on a line of its own, and `crud` and
  `endpoint` insert their `.route(...)` lines after it (was: after `Router::new()`, which
  `cargo fmt` joins onto one line in a feature with one route, so the next generator stopped with
  "no line Router::new()"). The accounts router carries it too. A feature made by an older pack
  needs the line added by hand.
- `use-port` and `use-clock`: the argument is looked for on the line of the call of that use case,
  not anywhere in the file, so another handler that passes the same port no longer hides a call
  that lacks it (the call was left alone and the build failed far away). Their notes say what to
  check when a call was not found. Gap: running the fix again on a call `cargo fmt` split over
  lines adds the argument again (spellbook's `unless` reads lines, not calls).
- `endpoint` takes `parameters` (`none`, the default, or `some`). For a GET with `none`, the test
  asserts a 200 and that the body has `<html`; before it accepted any 4xx, so a broken page
  passed. `some` keeps the `fill_path` test.
- `port` and `adapter` (and `add-port`) take an optional `method` and `returns`: the adapter and
  its test then use the port's method name and type instead of `todo_method` and a hole in each.
  Left empty they keep the holes, whose instructions and notes say to rename all three together.
  Gap: spellbook 0.7.0 cannot read the name a person typed into the port's hole, so the name is
  asked for once as an input.
- `nav-link`: a link in the nav for a page or a chart (`--set path=… --set label=…`). Gap: a
  generator cannot make one of its files optional, so this is a generator of its own, and `page`
  and `chart` print the command in their notes instead of taking a `nav` input.
- Text: the unique tests no longer say "a exercise" or "to one another of the person's", and the
  embed-form row says "adds sets", not "adds a set". The headers "Rpe", "Weight kg" and "Kg" stay:
  `sentence` is the only filter that capitalises, and it cannot know an abbreviation.
- `scripts/regenerate.sh` runs `cargo fmt` after every generator, as a person does, so a
  generator that stops working on formatted code fails the pack's own run. The example's workout
  page starts from crud's `find_workout`; the `get_workout` use case that repeated it is gone.
- README: `find_workout` and when a page wants a query of its own; pasting several steps needs
  distinct `--set timestamp=…` until spellbook numbers them in order; `nav-link`, `parameters`
  and `method`.

Unique fields, and forms hosted on another page:

- `name:text:unique`. The third part of a field is the table of a `ref`, or a modifier for any
  other kind; `unique` is the only one. The part is called `extra` in the item pattern (was
  `target`). The create-table migration writes a unique index on `(user_id, field)` for each
  unique field, the domain file lists them in `pub const UNIQUE: &[&str]`, and `create_<model>`
  and `update_<model>` turn a second one of a person's into "Already taken" on the field (422),
  through `shared::form::conflict_errors`. Two people may share a value. An unknown modifier, or
  `unique` on a `ref` or a `bool`, stops the build with a `compile_error!` that names the item.
  A unique field's sample is a new value each call (`tables.toml`'s new `distinct` column;
  `shared::test::sample_number` and `sample_day`). Generated tests: the same value twice for one
  person is refused (create and update), the same value for two people is fine.
- `RepoError::Conflict` carries the columns of the unique index that refused the row, read from
  SQLite's message by `shared::repo::conflicting_columns` (an unreadable message gives none).
  The accounts feature matches `Conflict(_)` for a taken email.
- `add-unique`: makes a field of a model crud already made unique (the index's migration, the
  field in `UNIQUE` at the new `// unique fields` marker, two tests). `add-field` refuses a third
  part and points to it.
- Every form carries `return_to`, a hidden input when set, and its row gains `prefilled(form)`,
  `returning_to(path)` and `after_adding(sent)`. crud's `POST /<plural>` follows `return_to`
  when `shared::htmx::local_path` passes it (exactly one leading `/`; no `//`, `\`, scheme,
  control character or encoded slash): a plain post redirects there, and over htmx the next blank
  form keeps the references just sent. Any other `return_to` goes back to `/<plural>`.
- `embed-form`: a model's add form on a page of any feature (`page`, `model`, `plural`, an
  optional `fixed` reference the page fills in, and `model_feature` when the model lives in
  another feature). The page's struct and template gain the row, and the page file gains
  `<model>_form_row(options, [fixed,] here)` with a test. The handler that renders the page
  builds the row. No second handler.
- example/: the exercise's name is `name:text:unique` (`exercises.patch` drops its hand-written
  index, message and Conflict arms), and the workout page hosts the add-set form through
  `embed-form`.
- README: the `invariants` text points to `:unique` and `add-unique`; a step for `embed-form`.

Fixes from a dogfood trial (building a lift tracker with the pack):

- `endpoint`'s test asks for `test::fill_path(PATH)`, which gives each `{name}` part of the path a
  fresh id (`shared/test.rs`, with its test), and passes on anything but a 400 or a 5xx. Before,
  a path with `{id}` asked for the literal `{id}` and failed with a 400 once the body was filled.
- One `sample_input()` per model, in its domain file (`#[cfg(test)]`): the domain test, the
  repository's `sample()` and the form test all use it, so a rule needs one edit. The `an_input`
  helper and the form test's `// good fields` marker are gone, and so is the `typed` column of
  `tables.toml`; `add-field` adds a new field's sample at `// sample input fields`.
- The nav lists a link to each crud's index page: `crud` writes
  `src/shared/layout/links/<plural>.html` and the new `nav` region of `shared/layout/nav.html`
  includes each one, sorted. (The plan was a glob over `*_index.rs`; a region's item cannot take
  `_index` off a name, so the link is a file named for the plural.)
- `markers-kept-in-templates` is three rules, one for each of `*_form.html`, `*_row.html` and
  `*_index.html`, so a page written by hand that includes a row is left alone. `tests-beside`
  skips a file with no function.
- `app` prints `cargo test` among its next steps.
- Text: "Adds a new exercise" (was "a exercise"); "The workouts domain" and "What the progress
  feature needs from the outside" (was "What progress are"). Table headings still read "Rpe" and
  "Weight kg": no case filter writes a field name better, so edit them.
- README: what `invariants` is for, and the three edits a unique name needs.
- `pack.toml`: `sorcerer = ">=0.6"`.

Tier 2: the model-shaped generators, built against spellbook 0.6.0 (list inputs,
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
- CI installs spellbook 0.6.0 from crates.io.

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
