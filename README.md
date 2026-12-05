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

Each feature is a vertical slice, `src/features/<feature>/{domain,ports,service,adapters}`; tests
sit beside the file they test. `.sorcerer/notes/conventions.md` is the whole story.

conjure and `spellbook test` find them too: the pack carries `.sorcerer/languages/rust/language.toml`
(`tests_for = "{= dir =}/{= stem =}_test.rs"`, so `x_test.rs` is the tests of `x.rs`, and the `[test]` keys
that run them with `cargo test`) and `.sorcerer/languages/rust/queries/tests.scm` (a test is a function under
`#[test]` or `#[tokio::test]`), because sorcerer ships no test convention for Rust, so these files are the
ones in use. They need sorcerer 0.16.3 or later.

### Tests in the editor

`spellbook test src/features/workouts/domain/workout.rs:40` runs the tests in `workout_test.rs` that call the
function on line 40 (`spellbook test FILE` runs the file's, `--failed` the last run's failures), and Neovim's
`<leader>mt` / VS Code's `ctrl+m t` do the same from the cursor, drawing the results in a buffer of their own;
`<leader>mj` / `ctrl+m j` goes to the tests and back. The editor runs them only after `spellbook trust` in the
app. The runner is plain `cargo test --lib`, which needs nothing installed. Another runner (nextest, say) is
the same table with its own commands and `[test.lines]` patterns; the pack does not ship one, because it has
not been checked against that runner's output. A file's tests are selected by the prefix
`<module>::tests::`, which cargo matches as a substring, so a module of the same name deeper in the crate
(`x::a::b::tests::` for `a::b::tests::`) runs too.

## Copy it in

```sh
spellbook init --pack https://github.com/sorcererdev/pack-rust-web
```

That clones the pack, copies its `.sorcerer/` into your project and records where it came from
(the repository and the commit) in `.sorcerer/pack.toml`. Add `@v0.1.0` (a tag or commit) to pin
a rev. It needs spellbook 0.9.0 or later (the first whose generators carry `label`, `help`,
`allow_new`, templated defaults and `must_exist`; an older spellbook refuses the pack):

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/sorcererdev/sorcerer/releases/latest/download/sorcerer-spellbook-installer.sh | sh
```

### From an app made with `usecases/` (pack 0.1.0 and earlier)

The layer `usecases/` is now `service/` (each file in it is still a use case). After
`spellbook init --update` and a commit, run `scripts/migrate-usecases-to-service.sh path/to/app` from a
checkout of this pack: it moves the folders, rewrites the `mod` and `use` paths, renames the rules
(`usecases-take-user` is `service-takes-user`, among them) in your config, allow comments and
records, and refuses a tree with uncommitted changes. The CHANGELOG's 0.2.0 entry has the steps.

## Walkthrough

**0. The app.** In an empty folder with the pack copied in:

```sh
spellbook new app --set app=todo --set title=Todo   # prints these next steps when it is done
cp .env.example .env
cargo test                 # green: accounts, the cross-origin guard, the harness
cargo run                  # creates data/dev.db, serves http://127.0.0.1:3000; sign up in the browser
```

`app` and `title` start from the folder's name (`todo` in a folder called `todo`) and the app's
name in title case; give them to say otherwise. You have sign-up, log-in and log-out, sessions in
SQLite, `CurrentUser`, the layout with alder-ui, the home and error pages, and `TestApp` for route
tests. Fill the one hole (the home page's tagline) and commit. `spellbook check` is clean and
`spellbook sync --check` up to date.

**1. Projects: a whole resource from its fields.**

```sh
spellbook new crud --set feature=projects --set model=project --set plural=projects \
                   --set fields="name:text:unique,notes:text?"
```

`feature` takes a new name: `crud` makes the `projects` feature first, so there is no separate
`spellbook new feature` step (it is still there for a feature you want empty). `plural` is always
given (`projects`): the form leaves it empty, since only you know the right plural.

That lands the domain type and its rules, the repository port and its SQLite adapter, the
migration, the use cases (list a page at a time, create, update, delete, find one, the form's
choices), seven routes, four pages (the list, the new page, a project's own page and its edit
page), and the tests of all of it, and a link to `/projects` in the nav (a file of `src/shared/layout/links/`, which the
nav's `nav` region includes). `name:text:unique` makes the name unique to its person: a unique
index on `(user_id, "name")` in the migration, `UNIQUE` in the domain file, and a second project
by the same name gets "Already taken" on the field (422), while another person may use it. The
one hole is the model's `invariants`: the rules on **one input** beyond "filled in" (a value in a
range, two fields that must agree). A rule that needs other rows is not one of them: a unique
field is `:unique`, or `spellbook new add-unique` for a model you have already made. Then `cargo
test`, and `/projects` adds, edits and deletes rows.

The pages are plain HTML, one page per job, and the browser does the navigating:

| page or action | route | answer |
|---|---|---|
| the list | `GET /projects` | the person's projects, a page at a time, each row linking to its page; a "New project" link above the table. No form in the list |
| the new page | `GET /projects/new` | the blank form; Cancel goes back to the list |
| create | `POST /projects` | a plain form post: `303` to the list; a form with problems comes back as the new page, `422`, values kept, each message beside its field |
| a project's page | `GET /projects/{id}` | its fields, an Edit link, a Delete button, a link back to the list |
| the edit page | `GET /projects/{id}/edit` | the form filled in; Cancel goes back to the project's page |
| update | `PUT /projects/{id}` | sent by htmx (`hx-put` on the edit form): `200` with `HX-Redirect: /projects/{id}`, which htmx follows as a full page load; a form with problems comes back as the edit page, `422`, whose `<main>` replaces the page's own (`hx-select="main"`) |
| delete | `DELETE /projects/{id}` | sent by htmx (`hx-delete` on the Delete form, with `hx-confirm`): `200` with `HX-Redirect: /projects`; a project other rows still point at stays, and its page comes back with the reason, `409` |

Another person's id, or one that is not there, is `404` on every route that takes one. Every
request that changes something passes the cross-origin guard (`shared::csrf`), whether a plain
form or htmx sent it. htmx is used for the two methods a form cannot send, and nowhere else: no
`hx-boost`, no inline add or edit rows. A `PUT` or `DELETE` answers `HX-Redirect` with a `200`, not
a `303`, because `fetch` follows a `303` itself and htmx would swap the page it lands on into the
form; `htmx::navigate_to(path)` writes that answer.

The tests of a model start from one `sample_input()` in its domain file (a `#[cfg(test)]`
function: every field's sample value, such as `82.5` for a float). The domain test, the
repository's `sample()` and the form test all use it, so when a rule refuses a sample value you
change it once.

**2. Tasks: a model that points at another, and a page of your own.**

```sh
spellbook new feature --set feature=tasks
spellbook new crud    --set feature=tasks --set model=task --set plural=tasks \
                      --set fields="project:ref:projects,title:text,due_on:date,hours:float"
```

A reference is a `<select>` of the person's own projects, and the use cases refuse any other id
("Choose one of yours", 422): another person's rows can never be stored. Spellbook checks that
the table a reference names exists: `owner:ref:people` stops with "`people` does not exist yet: run
`spellbook new crud` for it first".

A page of your own comes from the granular generators: `spellbook new endpoint` (a route and
its handler, with a hole), `spellbook new page`, and a query of its own with `spellbook new usecase`
(`get_project`, say, given the tasks' port with `spellbook new use-port`) when it shows more than
one row. Step 4 does that for the hours trend. The route's test says what it asks for in
`parameters`: `none` (the default) is a path such as `/tasks/trend`, whose test asserts a 200 and
a page of HTML; `some` is a path with `{name}` parts, whose test asks for
`test::fill_path("/projects/{id}")`: each part becomes a fresh id that no row has, so the test
passes on a 404 and fails on a 400 or a 5xx. Add a test that stores a row and asks for its own id.

**Pasting several steps at once.** `{= timestamp =}` is the time in seconds, and a migration is
named for it, so `crud` and `add-field` run in the same second write two migrations with the same
version, and the second sorts first (`add_…` before `create_…`): every test then fails on a
missing table. Until spellbook gives each plan a later timestamp than the last, add
`--set timestamp=<14 digits>` to each of them, one second apart (`regenerate.sh` does), or run them
one at a time. `cargo fmt` between steps is fine: the router keeps a `// routes` comment on its own
line for `crud` and `endpoint` to insert after.

**3. The add-task form on the project page.**

```sh
spellbook new embed-form --set feature=projects --set page=project_show --set model=task \
                         --set plural=tasks --set fixed=project --set model_feature=tasks
```

crud's project page gets crud's own add-task form: `ProjectShowPage.task_form`, drawn in a card
of its own under the project, and `task_form(options, project, here)` in `pages/project_show.rs`,
which fills in the project and sets `return_to` to `here`. The form is a plain post to `/tasks`:
it answers `303` back to `here`, and a form with problems comes back as the new task page, which
keeps `return_to` (its Cancel goes back to `here` too). A `return_to` that is not a path on this
site (`//evil.example`, `https://…`) is ignored, by `htmx::local_path`. Fill the form in where the
page is put together, `project_show_page` in `routes.rs`, since only it knows the options and the
page's own path:

```rust
let task_options =
    TaskFormOptions::from(task_form_choices(state.project_repo.as_ref(), &user.id).await?);
let here = format!("/projects/{}", project.id);
let task_form = project_show::task_form(task_options, project.id, &here);
```

A model in the host's own feature needs no `model_feature`; leave out `fixed` when the page
supplies nothing.

**4. Fields added later, and a chart of the hours planned.**

```sh
spellbook new add-field --set feature=tasks --set model=task --set plural=tasks \
                        --set fields="notes:text?,done:bool"
spellbook new chart     --set feature=tasks --set chart=hours_trend --set series=hours
spellbook new usecase   --set feature=tasks --set usecase=hours_series --set port=task_repo
spellbook new endpoint  --set feature=tasks --set method=get --set path=/tasks/trend --set handler=show_hours_trend
spellbook new page      --set feature=tasks --set page=tasks_trend --set "title=Hours planned"
spellbook new nav-link  --set path=/tasks/trend --set "label=Hours planned"
```

`add-field` inserts the new fields everywhere crud listed the fields (at the markers its files
carry: the form's controls, which the new and edit pages share, a column of the list and a line of
the record's page) and writes the migration that adds the columns. `chart` draws a line as inline SVG on the
server. `nav-link` adds a link to the nav for a page that is not a crud's index (crud writes its
own); `page` and `chart` print the command, since a generator cannot make one of its files
optional. `scripts/hand_written.patch` is the hand-written part of these four steps: the
invariants, the home page's tagline, the task form on the project page and the hours trend.

**5. A domain model by hand: an aggregate.** Where a record is more than a row (a todo list that
owns its items), start from the skeleton and write the rest in Rust. The starter is optional: a root written
entirely by hand is a root just the same, and the sequence's step 1 is done when its file and its
tests are there and pass.

```sh
spellbook new aggregate-root --set root=todo_list --set feature=todo_lists --set fields="title:text:unique,owner:user,due_on:date?"
```

`aggregate-root` writes `src/features/todo_lists/domain/todo_list.rs` (the feature you
name, made when it is not there; nothing fills it in from the root) and its test:
the id, the struct with public fields (no getters), the unique fields in `UNIQUE` (`title`
here: nothing keeps it by itself; once step 6 has made the table, add the unique index with
`spellbook new migration`, `CREATE UNIQUE INDEX todo_lists_title_per_owner ON todo_lists
(owner_id, "title")`),
`new` (the constructor), `edit` (`pub fn edit(&mut self, <every field but the owner>)`, yours from
then on: add the rule checks there), an empty `impl` for the other methods that change it, and a
`sample()` for tests. A date is written `time::Date` (a datetime `time::OffsetDateTime`, the `qualified`
column of `tables.toml`), because the service step copies a parameter's type as written into files that
import nothing. `cargo test` is
green on arrival. It writes no repository, migration or page. Add an owned part (a `Vec<Item>`
and the `Item` type, with `pub` fields) and a reference to another root (a `tag:
TagId`) by hand: the starter does not offer `ref`, since a reference needs the other root. Then:

```sh
spellbook model TodoList
```

shows what spellbook read: the fields, the owner, what the list owns (with each owned type's own
fields) and refers to, and its methods. `scripts/fixtures/todo_list.rs` is such a finished `TodoList`.

**6. Storing an aggregate: persistence.** First look at the tables spellbook proposes for it:

```sh
spellbook tables TodoList
```

```text
todo_lists    id TEXT, owner_id TEXT → users, title TEXT, due_on TEXT optional, tag_id TEXT → tags
items         id TEXT, todo_list_id TEXT → todo_lists, position INTEGER, text TEXT, done INTEGER,
              estimate_amount INTEGER optional, estimate_unit TEXT optional, estimate_category_id TEXT optional → tags,
              estimate: inline columns · default · not reviewed · alternative: own table
              blocker_kind TEXT optional, blocker_until_day TEXT optional, blocker_waiting_on_tag_id TEXT optional → tags
              blocker: inline columns · default · not reviewed · alternative: own table
item_labels   id TEXT (surrogate), item_id TEXT → items, position INTEGER, value TEXT
steps         id TEXT (surrogate), item_id TEXT → items, position INTEGER, text TEXT

record: .sorcerer/spellbook/records/todos.todo_list.toml · none yet
```

Each type is a table, laid out by `model.toml`'s `[tables]` (below). A value with no id of its own
held once (`estimate`) is a judgement: kept in its holder's row (the default) or in a table of its
own. Rename a table or a column, or choose, in the window's Tables control or on the command line,
then write it:

```sh
spellbook new persistence --set root=TodoList --set tables="TodoList.items.estimate=inline"
```

`persistence` writes, in the root's feature:

- `migrations/<timestamp>_create_todo_list_tables.sql`: a table per table of the layout, the
  root's first; a part's rows go with its parent's (`ON DELETE CASCADE`), and a list's table is
  `UNIQUE (parent, position)`;
- `ports/todo_list_repo.rs`: `TodoListRepo` with `find`, `list` (newest first), `save` and
  `delete`, each for one owner;
- `adapters/todo_list_rows.rs`: a row struct per table, `TodoListRows`, and the mapping, written
  whole from the model and the approved tables: `to_rows`, `from_rows` and `full_sample` (a test
  sample using every part of the model), one function per table and one per value kept inside a
  row. `from_rows` refuses, as `RepoError::Corrupt` naming the table and the row, a part whose
  parent row is missing, a gap in a list's positions, a value in a table of its own with no row
  (or two), an empty column a value needs, a variant name that is no variant, and a number out of
  its field's range. An optional value kept inline has a presence column (`model.toml`'s `present` rule:
  `remark_present`), so `Some(Remark { text: None, on: None })` reads back as itself. The file (and its tests) is **spellbook's**: its first line says so,
  `.sorcerer/spellbook/owned.toml` lists it, and `spellbook sync` (and a save in the editor)
  writes it again when the root or the template would give something else. It follows the
  tables the record approved: after a field is added to a stored root, the file waits (`spellbook
  check` says `owned-waits`) until persistence runs again;
- `adapters/sqlite_todo_list_repo.rs`: `save` is one transaction (the root's row added or written
  over, the parts' rows removed, then added parent first and in order), `find` reads the root's
  row and then each part's, joined up to the root and ordered by each parent's position, then
  their own. Every read and delete names the owner, a part's through its root's row, and a
  part's rows are written only after the root's row passed the owner check in the same
  transaction. A reference is not checked against the owner: a use case that takes an id from a
  person checks that it is theirs. Deleting a root another aggregate points at is refused as
  `RepoError::InUse`;
- `adapters/memory_todo_list_repo.rs`: the same promises in memory, for the tests of use cases;
- the tests beside them: the rows round trip, every table filled, a missing parent, a gap in a
  list, a second row of a single value, an unknown variant name and a number out of range refused,
  the root sampled as each of the three items of a list, then through SQLite the round trip, a save that replaces the
  parts, a save that fails halfway leaving the stored list whole, another person's list out of
  reach, and delete.

A table name must be new to the database: the tables screen refuses a name another aggregate's
record uses, but not a table `crud` or `auth` made (`tasks`, `users`), which fails when the
migration runs. `AppState` gains `todo_list_repo`. Nothing is left to fill: `cargo test todos::adapters`.

The plan also writes the aggregate's **record**, `.sorcerer/spellbook/records/todos.todo_list.toml`:
the tables as approved, the changes that made them and the model's shape at the time. Commit it.
The next `spellbook tables` or `persistence` for the same root starts from its changes while the
model's shape is the same, and says so when it is not.

**A shared root.** A root with no `UserId` field (`spellbook new aggregate-root --set root=tag --set feature=tags --set
fields="name:text:unique"`) is everyone's: its repository takes no owner, its tables have no owner
column, and each SQL statement of its adapter carries `// spellbook:allow user-scoped-sql — Tag
is shared: every person reads it`, so `spellbook check` stays clean and the reason is written
down. A root that refers to another (`tag: TagId`) needs that root stored first: until
`tags/ports/tag_repo.rs` exists, `spellbook tables` stops with `TodoList.tag refers to Tag, which
has no repository yet: run persistence for Tag first`.

### Fields

`fields` is one line: items separated by commas, each `name:kind`, with `?` after it when it may
be empty. A third part is the table a `ref` refers to, or `unique` for a text, int, float,
date or datetime (`name:text:unique`, `code:int:unique?`). In the generator window the same value is a table with one row per field (Name, Kind, Points to, Unique, Optional): the
table and the comma text are two views of one value, and `spellbook new` takes either. Names are snake_case and not a Rust keyword (`type`, `match`, `where`: the build stops
on them); SQL words (`group`, `order`) are fine, since the columns are quoted.

| kind | Rust | SQLite | form |
|---|---|---|---|
| `text` | `String` (empty refused) | `TEXT` | text input; a textarea when the name is `notes` or `description` |
| `int` | `i64` | `INTEGER` | number |
| `float` | `f64` (finite) | `REAL` | number, any step |
| `bool` | `bool` | `INTEGER` | checkbox (unticked is `false`) |
| `date` | `Date` (`use time::Date;`) | `TEXT`, `2026-11-27` | date |
| `datetime` | `OffsetDateTime` (`use time::OffsetDateTime;`) | `TEXT`, RFC 3339 | datetime-local, read as UTC |
| `ref:<plural>` | `<Name>Id` | `TEXT REFERENCES <plural> (id)` | select of the person's own rows |
| `…?` | `Option<…>` | nullable | may be left empty |
| `…:unique` | listed in `UNIQUE` | `CREATE UNIQUE INDEX … (user_id, field)` | a second one of the person's gets "Already taken" |

A reference `project:ref:projects` is a field `project_id: ProjectId`. The table it names is
also the feature folder that holds the model named like the field: `ProjectId` comes from
`crate::features::projects::domain::project`. When your feature is named otherwise, the build
fails on that import and names the path; fix the imports by hand. Deleting a referenced row deletes
the rows that need it (`ON DELETE CASCADE`), or empties an optional reference (`SET NULL`). The
kinds are pack data, in `.sorcerer/spellbook/tables.toml`. Their Rust types are short, each with
its `use` line in the `import` column; a generated file writes the imports of the kinds it uses,
once each, in the order rustfmt keeps. A hand-written root may write `time::Date` or `Date`:
`spellbook model` reads both as a date.

A unique field is unique to each person: two people may share a value. Its sample in
`sample_input()` is a new value each time (`sample_text()`, `sample_number()`, `sample_day()`),
so the generated tests can store many sample rows. Any other third part stops the build with a
`compile_error!` naming the item, and so do `unique` on a `ref` and on a `bool`.

## Domain model

`spellbook model` reads the domain code you write and shows what it understood, so you can check
the code says what you meant. The pack tells spellbook where to look in
`.sorcerer/spellbook/model.toml`:

- **Where aggregates live.** One file per aggregate in `src/features/<feature>/domain/`, such as
  `src/features/todo_lists/domain/todo_list.rs`. The file holds one root (`TodoList`, the public
  struct with a field `id: TodoListId`), the types it owns (`Item`, held as `Vec<Item>`), and its
  references to other roots, written as the other root's id (`tag: TagId`). The accounts feature,
  `mod.rs` files and `*_test.rs` files are left out.
- **Who owns it.** A root with a field `UserId` belongs to one person. Without one it is shared.
- **Which fields are plain values.** The kinds in `tables.toml` (a `String` is text, an `i32` is an
  int, a `Date` or `time::Date` is a date). The `accepts` column lists the other Rust types a kind counts for.
- **Fields are public.** `fields = "public"`: every field of a root and of the types it owns is
  `pub`, the generated code reads them directly and builds a type with a struct literal. A private
  field is a problem on the `spellbook model` screen (write it `pub`). Needs spellbook 0.14.
- **The constructor and the edit method.** `constructor = "new"` names the public associated
  function that makes a new root (`TodoList::new(owner, title, due_on, tag)`); the service step
  writes `create` from it, and a root without one gets no create. `edit = "edit"` names the
  `&mut self` method that changes the values a person may edit (`edit(&mut self, title, due_on)`);
  a root with one gets an update use case and an edit page, one without has no Edit link, and it
  is not offered as a method of its own. spellbook has no default for either word: they are this
  pack's. They need spellbook 0.11.0 or later.

```sh
spellbook model                # every aggregate, one per line:  todos · TodoList   src/features/todos/domain/todo_list.rs
spellbook model TodoList       # what spellbook read: fields, owner, references, owned types, methods
spellbook model src/features/todos/domain/todo_list.rs   # the same, by file; says why when a file is not an aggregate
```

**Service.** Once an aggregate is stored, `spellbook new service --set root=Note` writes its
service layer: the functions the routes call, never a repository. One file each under
`src/features/<feature>/service/`, each doc beginning `A command:` or `A query:`:

- `create_<root>` from the constructor (none when the root has no `new`), `find_<root>`,
  `list_<roots>`, `delete_<root>` (`InUse` while other rows point at it), `update_<root>` through
  the edit method (none without one);
- one `<method>_<root>` for each method you tick: find the person's own, call the method, save
  the whole aggregate. A refusal (`Refused(<the method's error>)`) saves nothing.

Every use case takes `user: &UserId` and reaches only that person's aggregates; another person's
id is `NotFound`, as a missing one is. Each reference in the input to a root that is one person's
(`Note.list` → `TodoList`) is looked up for the same person first: another person's, or a missing
one, is `NotYours { field: "list" }` and nothing is saved. A reference to a shared root needs no
check (the foreign key refuses a missing one); a part's id (`tick(item: ItemId)`) is the method's
own business. A shared root is asked `Who may change it`: anyone signed in, or no one
(`read-only`: find and list only). The answer and the methods you leave unticked are kept in the
aggregate's record, so a rerun offers only new methods and shows the left-out ones unticked; files
already there are skipped.

The tests run against the in-memory repository (`keep_a_sample` keeps a full sample in it): each
method use case does what the method does to the stored aggregate and saves just that; another
person's aggregate and another person's reference are refused and change nothing. A method's
refusals are its one hole, `refuse_<method>`: it only sets up, giving each stored aggregate with
an input the method refuses; the test calls the use case on each and checks it refused and that
the stored aggregate did not change (the guide is beside the generator). Values that do not matter come from `Sample::sample()`
(`src/shared/sample.rs`); a value type of your own needs an `impl Sample` there. A method's error
enum derives `Debug` and `PartialEq`. An aggregate stored with an older pack has no
`keep_a_sample` in its `memory_<root>_repo.rs`: copy it in by hand from a newly generated one.

**Routes and pages.** Then `spellbook new aggregate-routes --set root=Note --set plural=notes` writes its plain
pages, in crud's style, in `adapters/<root>_routes.rs` (merged into the feature's router) and
`adapters/pages/`. Every handler calls a use case, never a repository (a test reads the file):

| Route | Answer |
|---|---|
| `GET /<plural>` | the list, each row linking to its page; a New link when it can be made |
| `GET /<plural>/new`, `POST /<plural>` | the new page; `303` to the new one's page, or the page again with its messages, `422` |
| `GET /<plural>/{id}` | its values, its parts (the layout), a form per method, Edit and Delete |
| `GET /<plural>/{id}/edit`, `PUT /<plural>/{id}` | `hx-put`: `200` and `HX-Redirect` to its page, or the edit page again, `422` |
| `DELETE /<plural>/{id}` | `hx-delete`: `200` and `HX-Redirect` to the list; `409` with the reason while other rows point at it |
| `POST /<plural>/{id}/<method>` | `303` back to its page, or the page with the message by that form, `422` |

Another person's id or a missing one is `404`; a write from another site is `403`. New needs a
constructor and Edit an edit method; a read-only shared root has the list and its page only. Each
method's form is a macro in `components/<root>_forms.html`. The pages use only what the step
brings (`shared/aggregate_pages.rs`, `shared/components/aggregate_fields.html`, written once when
missing), not the app's own `htmx.rs` or `field.html`. The detail page is written once and is
yours from then on. It has no hole: its parts are written as a plain default, one askama macro per
type the root holds, each calling the macros of what it holds (a list as a list that says when it
is empty, an optional part when it is there, an enum as its variant's name), and each method's
form sits beside what it acts on. The template places a form by what `spellbook model` says of the
method's parameters: the part whose id it takes (`acts_on`), the list its place counts in
(`counts`) and whether those lead to one part (`one_path`). So `add_entry(exercise)` sits once
below the entries, `log_set(entry, …)` inside each entry, `remove_set(entry, set)` beside each set,
`move_up(entry: usize)` beside each entry, and a method whose ids lead nowhere single
(`swap_entries(first: usize, second: usize)`) once below, asking for them as fields. The rules are
in `show.html.dt` and the guide beside the generator, to restyle by hand or with a model. A `<select>` lists the rows of the root a
reference points at, each shown by its label (`list_<plural>::label`: its first text field, or
its id). A refusal shows as a sentence made from the error's variant (`SameList` is "Same list.").

`--json` prints the same as data. In Neovim the code action "what I read in TodoList" shows the
screen over the file. `scripts/regenerate.sh` checks a hand-written aggregate against its expected
screen (`scripts/fixtures/todo_list.rs`, `scripts/expected/todo_list.model.txt`), and a note that
points at a list its owner also has (`scripts/fixtures/note.rs`, `scripts/expected/note.model.txt`):
an owned reference, with `new`, `edit` and `relink`, which can refuse. Both are stored and get
their use cases; Tag gets read-only ones. A shared checklist (`scripts/fixtures/checklist.rs`:
sections with an id, each with a note, keywords, an optional time box and its actions, each with
two enums, one of them with data) is stored and gets read-only use cases and pages, so its detail
page is written whole: the default layout over every shape a root holds. The tracker's workout
(`scripts/fixtures/workout.rs`: entries and sets, each with an id) has a method for each place a
form can go, and `scripts/regenerate.sh` checks each one is placed there.

**How an aggregate is stored.** `model.toml`'s `[tables]` section holds the conventions the
persistence step lays tables out by: a type's table is its snake_case plural (`Set` is `sets`), a
child links to its parent by `<parent>_id` and keeps its place in a `position` column counted from
0, a field's column takes its kind's `suffix` (`exercise` is `exercise_id`), and a value kept inside
its holder gets one column per part (`weight_value`, `weight_unit`). The pack also sets the rule
choices: such a value is kept `inline` unless the person picks its own table, only the root carries
the owner column, a part with no id of its own gets a `surrogate` id, and lists are ordered. A
column's SQLite type is its kind's `sqlite` cell in `tables.toml`. The tables approved for the
hand-written `TodoList` are in `scripts/expected/todo_list.tables.txt`; `scripts/regenerate.sh`
checks them with `spellbook tables todos::TodoList`, and each aggregate's record against
`scripts/expected/<feature>.<root>.record.toml`.

**The sequence.** `.sorcerer/spellbook/sequences/aggregate.toml` lists the steps from a domain
model to its pages, for one root: 1. Domain model (done by hand: your Rust, optionally started by `aggregate-root`),
2. Persistence (`persistence`), 3. Service (`service`) and 4. Routes and pages
(`aggregate-routes`). `spellbook steps aggregate --set
root=TodoList` draws where the root stands:

```text
Aggregate   todos · TodoList

  ✔ 1  Domain model      todo_list.rs
  ✔ 2  Persistence       todo_list_repo.rs · todo_list_rows.rs
  ✔ 3  Service           find_todo_list.rs · list_todo_lists.rs
  ✔ 4  Routes and pages  todo_list_routes.rs
```

A step is done when its files are there, its holes are filled (each `refuse_…` of the use cases;
persistence and the pages have none) and its check has passed on those files; step 3 also needs every
method written or left out: a method added to the domain later shows as `tick new` until the
service step runs again (it offers only that one). The checks are `cargo test --lib
features::<feature>::domain`, `::adapters`, `::service` and `::adapters::<root>_routes`. `spellbook steps aggregate --set
root=TodoList --check` runs them and keeps the result in the aggregate's record; a later edit to a
file a step covers shows `files changed since the check`. The editor's "run check" only runs after
`spellbook trust`, which lists the commands it would run (they come from this pack's sequence
file); trust keeps a digest of them, so run it again after a command changes.
`scripts/regenerate.sh` compares the screens in `scripts/expected/todo_list.*.steps.txt`: before
persistence, at the end, and with `tick`'s use case taken away; and the status of the same root
before persistence (`todo_list.before_persistence.status.txt`). This needs spellbook 0.14 (a step done by hand, `start`, `spellbook status`).

**Walkthrough: from a model to pages.** First a shared root, then one a person owns. In
Neovim, the status buffer (`spellbook status` on the command line prints the same lines) runs each
step's form from Enter and rechecks with `r`; the same steps from the command line:

```sh
# Exercise: shared (no owner field), so every person reads the same ones.
spellbook new aggregate-root --set root=exercise --set feature=exercises --set fields="name:text:unique"   # 1. Domain model
spellbook new persistence --set root=Exercise                                  # 2. Persistence
spellbook new service --set root=Exercise --set writes=any-signed-in          # 3. Service
spellbook new aggregate-routes --set root=Exercise --set plural=exercises                             # 4. Routes and pages
spellbook steps aggregate --set root=Exercise --check                          # ✔ 1–4
```

Exercise has no parts and no methods: its use cases are create, find, list, delete and update
(the starter wrote `edit`), and its pages need no layout. Asked `Who may change it`, `read-only`
would give find and list only, and the list and detail pages only.

```sh
# Workout: written by hand in src/features/workouts/domain/workout.rs: an `owner: UserId`, its
# `entries: Vec<Entry>` (each with `exercise: ExerciseId` and `sets: Vec<Set>`), `new`,
# `add_entry(exercise)`, `log_set(entry, reps, weight)` and `enum WorkoutError`.
spellbook steps aggregate --set root=Workout          # ◐ 1: check not run
spellbook new persistence --set root=Workout          # 2: nothing to fill: workout_rows.rs is written
spellbook new service --set root=Workout             # 3: tick add_entry and log_set
                                                      #    then fill refuse_add_entry and refuse_log_set
spellbook new aggregate-routes --set root=Workout --set plural=workouts     # 4: nothing to fill: each form sits by what it acts on
spellbook steps aggregate --set root=Workout --check  # ✔ 1–4
```

Workout is one person's: every use case and page reaches only the signed-in person's workouts,
and `add_entry`'s exercise is checked only by its foreign key, as Exercise is shared (a reference
to another person's root would be checked to be theirs). Add a method to `Workout` later and
step 3 shows `<method> new`, step 4 waits; run the service step again (it offers only the new
method), fill its `refuse_…` hole, and the checklist is done again. Its page gets no form for
the new method yet: the routes step does not add one to files it already wrote.

**Known limits** of the service and pages:
- A method that takes a part's id (`tick(item)`) has its refusals tested, but its accepted path
  only loosely: the generated tests give a fresh id, which the method refuses, and the route test
  accepts the page again or its refusal. Write a test by hand for the accepted path.
- A method added to the domain after the routes step has no form or route: step 3 shows it as new
  and offers it, but the routes step does not add to files it already wrote, and step 4 shows done
  again once step 3 is. Add its route and form by hand, or delete the routes files and run the step
  again.

**Known limits** of the rows file:
- The rows file's functions carry `#[rustfmt::skip]`: spellbook writes the file whole and its line
  lengths follow the model's names, so `cargo fmt --check` passes right after a `sync` and `cargo fmt`
  leaves the file as written (`scripts/check-owned-formatted.sh` checks it in CI).
- After the root's shape changes (a field, a variant), the rows file waits for persistence to run
  again, and until then it may not build (`from_rows` is a struct literal, a `match` names every
  variant). The file's header says so, and `spellbook status` says it under the storage step even
  while that step waits for the domain model's check.
- **Running persistence again on a stored root stops** (sorcerer 0.14): its plan stops on the
  first file it creates that is already there, `ports/<root>_repo.rs` (`… is there already;
  nothing was written`), and past that its migration would be a second create-tables migration.
  Until the repository is an owned file with a migration for only what changed, mend it by hand:
  add the column to the rows file (sync leaves it alone while the tables are stale), to a new
  migration (`ALTER TABLE`) and to the SQL of `sqlite_<root>_repo.rs`.
- A value kept inline inside an enum's variant is written (`Load::Added { weight: Weight }`: the
  set's row has `load_added_weight_amount` and `load_added_weight_unit`), with the enum kept inline
  or in a table of its own. The shapes the rows file does not write are refused before anything
  is written, each with the shape and the way out (the `[[refuse]]` entries of
  `generators/persistence/generator.toml`): a list or a table under a value kept inline or under an
  enum's variant, a value kept inside a row three deep (`a.b.c`), a value inside one a variant
  holds, an optional value or an enum with data inside a variant, and an enum whose one variant
  holds data. For example:

  ```
  spellbook: Persistence does not write this, so nothing was written:
    - Workout.sets.load.Added.weights is a list under the variant Added of an enum, which the rows file does not write yet: hold the list outside the enum
  ```

  A list of references, and `u64`, `usize` and `f32` fields, are not read as the model (the model
  screen names them): an `i64` or `f64` column does not hold every value of the last three.
- A root with no lists whose enum has a reference in its second or a later variant: the sample
  never builds that variant, so the reference is never read and clippy refuses the `Sample` field.
- `full_sample` builds three items in each list: the first sets every optional value, the second
  keeps its optional parts with their optional fields empty, the third leaves its optional parts
  empty. An enum takes its variants in turn down a list, so a variant past the third is not in the
  sample; the rows tests round-trip the root sampled at each of the three places.
- One type kept in two tables of its own gets one row struct per table: the first is named for the
  type (`LoadRow`), the next for the type and its table (`LoadKeptLoadsRow`).
- The generated functions use the names `key`, `value`, `parent`, `position`, `rows`, `row` and
  `later`; a root or a table named so would clash.

An aggregate's root table carries the owner column (`owner_id`, from the root's `owner: UserId`
field). The `user-scoped-sql` rule takes `owner_id` as it takes a model's `user_id`; an owner field
named otherwise gives a column the rule does not know, so rename the column to `owner_id` on the
tables screen (`TodoList#owner=owner_id`).

The `user` kind (`owner:user`) is the person a row belongs to: a field of the `UserId` the app
pack's accounts feature writes. `crud`, `model`, `form` and `add-field` make their own `user_id` and
do not offer it. `aggregate-root` does.

## The generators

`spellbook show <generator> --form` prints a generator's form as an editor draws it: each input's
label, its control, its default and its help.

| generator | writes |
|---|---|
| `app` | the whole app outside `src/features/`, then `auth` |
| `auth` | the accounts feature and the users migration; `AppState.users` |
| `feature` | an empty slice and its router (the regions wire it) |
| `port` | an `#[async_trait]` trait with one method that takes the user; give `method` and `returns` and the adapter follows them |
| `adapter` | the port in SQLite with its test; the port in `AppState`. Pass the same `method` and `returns` as the port, or rename the method in the three files |
| `usecase` | `pub async fn` with its port, the user and its input, and a red test |
| `endpoint` | the route line (after the router's `// routes` comment), the handler (takes `CurrentUser` and `HxRequest`: delete what it does not use) and a red test: a GET with no `{name}` part must answer 200 with HTML, any other answers anything but 400 or a 5xx |
| `page`, `component` | an askama struct and template; a page extends the layout, a component (a piece several pages draw) never does |
| `migration` | one SQL file |
| `model` | from `fields`: the domain type, the repository port, its SQLite adapter, the migration, their tests; the repository in `AppState` |
| `form` | the model's form: what the browser sends, its parse with every field's message, the form a page draws (a plain post to add, an htmx `PUT` to edit) |
| `crud` | `model` and `form`, then six use cases, seven routes, the list, new, record and edit pages, and their tests |
| `add-field` | more fields on a crud's model, at its markers, and the migration that adds the columns |
| `add-unique` | one field of a crud's model made unique: the index's migration, the field in `UNIQUE`, two tests |
| `embed-form` | a model's add form on another page: the form in a card of the page, filled in, coming back to the page |
| `aggregate-root` | the optional start of a domain model (the sequence offers it for a new root): a root type with its id, public fields, `new` and a `sample()`, to finish in Rust; `spellbook model` reads it back |
| `service` | an aggregate's service layer: create, find, list, delete, update (with an edit method) and one command per ticked method, each scoped to the person and checking owned references, with tests on the in-memory repository; one hole per method, its refusals |
| `aggregate-routes` | an aggregate's plain pages: list, new, detail (its parts written whole, each method's form beside what it acts on) and edit, a form per method, the routes that call its use cases, and their tests |
| `persistence` | how an aggregate is stored, from its approved tables: the migration, the repository port, the rows file (written whole and kept by `spellbook sync`), the SQLite and in-memory repositories, their tests; the repository in `AppState`; the aggregate's record |
| `chart` | a line chart as inline SVG (`shared/chart.rs`) and the component that draws one |
| `nav-link` | one link in the nav, for a page or a chart that has an address of its own |
| `repo-in-use` | `RepoError::InUse` and `refused_delete` in `shared/repo.rs` when the app lacks them; `model` and `persistence` use it |
| `use-port`, `add-port`, `use-clock`, `question-mark` | the fixes the rules offer. `use-port` and `use-clock` look for the argument on the line of the call, so another handler that passes the same port does not hide a call that lacks it |

## Developing the pack

`scripts/regenerate.sh` rebuilds `example/` from the generators (walkthrough steps 0 to 6, each
generator followed by `cargo fmt`, as a person works: step 6 stores a shared `Tag` and the
hand-written `todos::TodoList` of `scripts/fixtures/todo_list.rs`),
fills its holes from `scripts/hand_written.patch`, and runs `cargo test`, `cargo clippy -- -D
warnings`, `spellbook check`, `spellbook sync --check` and `cargo fmt --check`. CI runs it and
fails when the committed `example/` differs from what the generators write. It needs spellbook
0.9.0 or later (see above), a C compiler, `cargo`, `git`, `curl`, `patch` and
`perl` on the PATH. The walkthrough no longer runs `port`, `adapter`, `component` or
`migration`: `crud` writes what they would.

`# gap:` comments in the generators mark the places the pack works around spellbook today: an
add-field migration is named `add_fields_to_<plural>` (a path cannot loop over the fields), an
insert whose loop writes nothing leaves an empty line (`cargo fmt` removes it), a crud model
without references carries an `#[allow(unused_variables)]` on its `<model>_form_choices` use case (a template
cannot ask whether any field is a reference), `embed-form` asks for the model's feature
(`model_feature`) and plural, since a query cannot find the feature that holds a form, and
persistence's migration is named for the root, not its table. The generated code is formatted by `cargo fmt`,
which regenerate.sh runs: a template cannot know how long a line will be.

The vendored htmx, `al.css` and the alder-ui fonts are copied byte for byte from the app
generator's `files/`, with their SHA-256 in its `generator.toml`; `scripts/refresh-vendor.sh`
re-fetches them at the pinned versions. Migrations are named with `{= timestamp =}`.
`scripts/check-migration.sh` (run after `regenerate.sh`) tests `scripts/migrate-usecases-to-service.sh`
on `scripts/fixtures/example-before-service.tar.gz`, `example/` as it was with `usecases/`, and compares the
result with `example/`.

`regenerate.sh` builds the app in a temporary folder (inside the pack it would find the pack's
own `.sorcerer/`) and installs the pack with `init --pack` from this checkout, so commit changes
under `.sorcerer/` before running it.

## License

Apache-2.0, the same as sorcerer. See `LICENSE`.
