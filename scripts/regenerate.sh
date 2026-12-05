#!/usr/bin/env bash
# Regenerates example/ from the generators (the README's walkthrough), fills its holes from
# scripts/hand_written.patch (the part a person writes by hand), and checks the result: the tests
# pass, clippy is clean, the spellbook rules hold and the regions are up to date. A template change that breaks the app
# fails here before anyone copies the pack.
#
#   scripts/regenerate.sh         generate, fill, check
#   scripts/regenerate.sh --raw   generate only, holes open: the state hand_written.patch applies to.
#                                 To change the hand-written part: run --raw, `git -C example init`
#                                 and commit, apply the patch, edit, then
#                                 `git -C example diff -- src migrations > scripts/hand_written.patch`
#                                 (leave out the mod.rs files: the regions write them).
set -euo pipefail

pack="$(cd "$(dirname "$0")/.." && pwd)"
mode="${1:-}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$pack/target}"

step() {
  echo "== $*"
  "$@"
}

# Long runs stop after a while instead of hanging the script.
in_time() {
  local seconds="$1"
  shift
  perl -e 'alarm shift; exec @ARGV' "$seconds" "$@"
}

# One generator, then cargo fmt, as a person works: the next generator inserts into formatted code
# (a one-route router that cargo fmt joined onto one line lost its insert point once).
generate() {
  step spellbook new "$@"
  step cargo fmt
}

# `spellbook model` reads the hand-written aggregate of step 8: scripts/fixtures/todo_list.rs is a
# TodoList that owns its items (each with an id of its own, which keeps it owned, not a second root;
# each with an optional estimate and its steps) and refers to a tag, and the screen it reads back
# is scripts/expected/todo_list.model.txt.
check_model_fixture() {
  step spellbook model | grep -F "todos · TodoList"
  # The starter's own TodoList (feature todo_lists) is in the app too, so the name needs its feature.
  spellbook model todos::TodoList | diff - "$pack/scripts/expected/todo_list.model.txt"
}

# A field that is not `pub` is a problem on the model screen (model.toml says `fields = "public"`):
# the fixture's copy in the app gets one private field, and the screen says what to do. The field
# is put back.
check_private_field_problem() {
  local file=src/features/todos/domain/todo_list.rs
  cp "$file" "$file.saved"
  sed -i.bak -E 's/^    pub title: /    title: /' "$file"
  rm "$file.bak"
  local screen
  screen="$(spellbook model todos::TodoList 2>&1 || true)"
  mv "$file.saved" "$file"
  echo "$screen"
  grep -qF "is private: this project's generated code reads fields directly (write it pub)" <<<"$screen"
}

# A kind's type is short in every generated file and comes with its one import (`use time::Date;`),
# the way rustfmt keeps it, except in a root the starter wrote: the starter writes `time::Date` in the
# root's fields, `new` and `edit`, because the use cases copy a parameter's type as written, with no
# import of its own (exercise.rs and the starter's todo_list.rs, whose use cases are in the example).
# The todo list fixture keeps one `time::Date` written out on purpose: `spellbook model` reads a
# hand-written root with either spelling, which the model screens above prove. The workout fixture
# writes it out in its constructor and edit, as a person would.
check_no_long_paths() {
  # The files a kind's type is written into: the domain, the rows, the repositories. (The use cases
  # copy what the hand-written root says, and the app's shared files are not the kinds' business.)
  if grep -rn "time::Date\b\|time::OffsetDateTime\b" src/features --include='*.rs' \
    --include='*_rows.rs' --exclude=todo_list.rs --exclude=workout.rs --exclude=exercise.rs --exclude-dir=service --exclude-dir=components \
    | grep -v ':[0-9]*:use '; then
    echo "regenerate: a generated file writes a date type out in full (above)" >&2
    exit 1
  fi
}

# The note fixture's screen (scripts/expected/note.model.txt): the owned reference and the methods
# the service step will offer (`relink`; `edit` is the convention's own).
check_note_fixture() {
  spellbook model notes::Note | diff - "$pack/scripts/expected/note.model.txt"
}

# The same fixture's tables, as step 8 approved them (the record's changes, current): the screen is
# scripts/expected/todo_list.tables.txt.
check_tables_fixture() {
  spellbook tables todos::TodoList | diff - "$pack/scripts/expected/todo_list.tables.txt"
}

# The checklist of the aggregate sequence for the step 8 fixture (scripts/expected/), before
# persistence has run (the domain model is there, its check has not run, and persistence waits for
# it) ...
check_steps_before_persistence() {
  spellbook steps aggregate --set root=todos::TodoList | diff - "$pack/scripts/expected/todo_list.before_persistence.steps.txt"
}

# ... and the status of the same root (scripts/expected/todo_list.before_persistence.status.txt): the
# lines the editor's status buffer draws, with step 1 done by hand and the starter offered for a new root.
check_status_before_persistence() {
  spellbook status todos::TodoList | diff - "$pack/scripts/expected/todo_list.before_persistence.status.txt"
}

# ... and at the end, with every hole filled and the four steps' checks run (`cargo test --lib`
# over features::todos::domain, ::adapters, ::service and ::adapters::todo_list_routes, so this
# also proves those filters match the generated test modules): all done. Then with `tick`'s use case taken away, as when a method
# is added to the domain after the service step: step 3 names it as new. The checks write their
# results into the records, which the example does not keep: the records are put back, and the
# times on the screen are masked.
check_steps_after_service() {
  local saved
  saved="$(mktemp -d)"
  cp .sorcerer/spellbook/records/*.toml "$saved"
  step in_time 1800 spellbook steps aggregate --set root=todos::TodoList --check >/dev/null
  steps_screen | diff - "$pack/scripts/expected/todo_list.after_service.steps.txt"
  mv src/features/todos/service/tick_todo_list.rs src/features/todos/service/tick_todo_list_test.rs "$saved"
  steps_screen | diff - "$pack/scripts/expected/todo_list.method_new.steps.txt"
  mv "$saved"/tick_todo_list.rs "$saved"/tick_todo_list_test.rs src/features/todos/service/
  cp "$saved"/*.toml .sorcerer/spellbook/records/
  rm -rf "$saved"
}

# TodoList's checklist, its times masked.
steps_screen() {
  spellbook steps aggregate --set root=todos::TodoList \
    | sed -E 's/[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:.]+(Z|[+-][0-9:]+)/<time>/g'
}

# Each aggregate's record (what was approved, and the shape it was approved for) is what
# scripts/expected/<feature>.<root>.record.toml says.
check_records() {
  local record
  for record in .sorcerer/spellbook/records/*.toml; do
    diff "$record" "$pack/scripts/expected/$(basename "$record" .toml).record.toml"
  done
}

# The record of `root` remembers that `method` was left out of its use cases.
check_left_out() {
  local record=".sorcerer/spellbook/records/$1.toml"
  grep -A1 -F '[choices.methods]' "$record" | grep -qF "left_out = [\"$2\"]" || {
    echo "regenerate: $record does not remember $2 as left out" >&2
    exit 1
  }
}

# A record keeps the time each step ran, which changes with every run: it is set to one fixed time,
# so the example is the same each run (as the timestamps are).
fix_record_times() {
  local record
  for record in .sorcerer/spellbook/records/*.toml; do
    sed -i.bak -E 's/^at( +)= ".*"$/at\1= "2026-11-27T00:00:00+00:00"/' "$record"
    rm "$record.bak"
  done
}

# The starter's skeleton, read back by `spellbook model`: the owner and the values it was given,
# and no problems (scripts/expected/todo_list.skeleton.json). A reference is not a kind the starter
# offers: it stops with the menu's sentence, and writes nothing.
check_aggregate_starter() {
  # The fixture of step 8 is a TodoList too (feature todos), so the name needs its feature.
  spellbook model todo_lists::TodoList --json | diff - "$pack/scripts/expected/todo_list.skeleton.json"
  local stop
  stop="$(spellbook new aggregate-root --set root=plan --set feature=plans --set fields="tag:ref" 2>&1 || true)"
  echo "$stop"
  grep -qF '"ref" is not a kind: choose bool, date, datetime, float, int, text or user.' <<<"$stop"
  [ ! -e src/features/plans ]
}

# A read-only detail page has no hole either: its parts are written, one macro
# per type the root holds, each called by the macro of its holder.
check_layout_written() {
  local page=src/features/checklists/adapters/pages/checklist_show.html
  if spellbook holes | grep -F checklist_show.html; then
    echo "regenerate: $page has a hole (above); its parts are written whole" >&2
    exit 1
  fi
  grep -qF '{% call show_checklist(checklist) %}' "$page"
  grep -qF '{% call show_action(section, action) %}' "$page"
  grep -qF '{% macro show_needs(section, needs) %}' "$page"
}

# Each method's form sits beside what it acts on, from the model's facts about its parameters:
# add_entry once below the entries, log_set inside each entry, remove_set beside each set (inside
# its entry), move_up beside each entry by its place, and swap_entries, whose two places lead to no
# one entry, once below with both places as fields.
check_method_forms_placed() {
  local page=src/features/workouts/adapters/pages/workout_show.html
  local forms=src/features/workouts/adapters/components/workout_forms.html
  if spellbook holes | grep -F workout_show.html; then
    echo "regenerate: $page has a hole (above); its method forms are placed by the model" >&2
    exit 1
  fi
  grep -qF '  {% call forms::add_entry() %}{% endcall %}' "$page"
  grep -qF '  {% call forms::swap_entries() %}{% endcall %}' "$page"
  grep -qF '{% call forms::move_up(loop.index0, ) %}{% endcall %}' "$page"
  grep -qF '{% macro show_set(entry, set) %}' "$page"
  grep -qF '{% call forms::remove_set(entry.id, set.id, ) %}{% endcall %}' "$page"
  grep -qF '{% call forms::log_set(entry.id, ) %}{% endcall %}' "$page"
  grep -qF '{% macro swap_entries() %}' "$forms"
  grep -qF '{% call field::control("second", "Second", "number", "", errors) %}{% endcall %}' "$forms"
}

# A shape the rows file does not write is refused before anything is written, with the shape and
# the way out (the generator's [[refuse]]): here a list held in an enum's variant. The fixture is
# put back.
check_refused_shape() {
  local root=src/features/checklists/domain/checklist.rs
  cp "$root" "$root.saved"
  perl -0pi -e 's/Supplies \{ amount: Amount \}/Supplies { amounts: Vec<Amount> }/' "$root"
  local said
  said="$(spellbook new persistence --set root=checklists::Checklist --plan 2>&1 || true)"
  mv "$root.saved" "$root"
  echo "$said"
  grep -qF "Persistence does not write this, so nothing was written:" <<<"$said"
  grep -qF "Checklist.sections.actions.needs.Supplies.amounts is a list under the variant Supplies of an enum, which the rows file does not write yet: hold the list outside the enum" <<<"$said"
}

# The rows mapping is written, not filled: no hole is open in any rows file or its tests.
check_no_persistence_holes() {
  if spellbook holes | grep -E '_rows(_test)?\.rs'; then
    echo "regenerate: a rows file has a hole (above); persistence writes the whole mapping" >&2
    exit 1
  fi
}

# Every rows file and its tests are spellbook's: the first line says so, and owned.toml lists it.
check_rows_owned() {
  local file
  for file in src/features/*/adapters/*_rows.rs src/features/*/adapters/*_rows_test.rs; do
    head -1 "$file" | grep -qF "// spellbook:owned by persistence." || {
      echo "regenerate: $file does not start with the owned line" >&2
      exit 1
    }
    grep -qF "[\"$file\"]" .sorcerer/spellbook/owned.toml || {
      echo "regenerate: .sorcerer/spellbook/owned.toml does not list $file" >&2
      exit 1
    }
  done
}

# The formatter and the keeper agree: right after generation, cargo fmt reflows the owned files
# and the next sync sees no difference (else the two would trade edits on every save).
check_formatter_peace() {
  step cargo fmt
  step spellbook sync --check
}

# A hand edit to an owned file is written again by the next sync (as the template writes it, which
# cargo fmt then formats as before).
check_hand_edit_written_again() {
  local file=src/features/todos/adapters/todo_list_rows.rs
  cp "$file" "$file.saved"
  echo "// a hand edit" >>"$file"
  spellbook sync >/dev/null
  cargo fmt
  cmp "$file" "$file.saved"
  rm "$file.saved"
}

# The rows file follows the record's approved tables: a field added to the stored root makes the
# record stale, and sync leaves the rows file as it is (check says owned-waits, the status says the
# files persistence owns are written for the old model) until persistence runs again. The field is
# taken out again.
check_stale_record_waits() {
  local root=src/features/todos/domain/todo_list.rs
  local file=src/features/todos/adapters/todo_list_rows.rs
  cp "$root" "$root.saved"
  cp "$file" "$file.saved"
  perl -0pi -e 's/^    pub done: bool,\n/    pub done: bool,\n    pub note: String,\n/m' "$root"
  grep -qF "pub note: String," "$root"
  spellbook sync >/dev/null
  cmp "$file" "$file.saved"
  local findings status
  findings="$(spellbook check 2>&1 || true)"
  status="$(spellbook status todos::TodoList 2>&1 || true)"
  mv "$root.saved" "$root"
  rm "$file.saved"
  echo "$findings" | grep -F owned-waits
  # The rows file no longer builds (from_rows names every field), so step 1's check fails and the
  # storage step waits; the status still says why, as the rows file's header does.
  echo "$status" | grep -F "the files Persistence owns are written for the old model, which may be why step 1 no longer passes"
  grep -qF "Running the storage step" "$file"
}

# `spellbook test` runs the app's tests through the pack's `[test]` table and `tests.scm`: tests-for
# pairs app.rs with app_test.rs, the file's tests all pass (exit 0), and the line of one test runs
# that test alone (by its id, `app::tests::the_home_page_names_the_app`).
check_spellbook_test() {
  spellbook tests-for src/app.rs | grep -F "src/app_test.rs:1"
  in_time 900 spellbook test src/app_test.rs | grep -F " passed · "
  local one
  one="$(in_time 900 spellbook test src/app_test.rs:4 --json)"
  grep -F '"app::tests::the_home_page_names_the_app"' <<<"$one"
  [ "$(grep -c '"status": "passed"' <<<"$one")" = 1 ]
  check_spellbook_test_failures
}

# Two failing tests, one of them #[should_panic], are read as two failures from real cargo
# output, each placed on its test; the file is put back.
check_spellbook_test_failures() {
  local file=src/app_test.rs
  cp "$file" "$file.saved"
  cat >>"$file" <<'RUST'

#[test]
fn always_fails() {
    assert_eq!(1, 2);
}

#[test]
#[should_panic]
fn does_not_panic() {}
RUST
  local failed status=0
  failed="$(in_time 900 spellbook test "$file" --json)" || status=$?
  mv "$file.saved" "$file"
  [ "$status" = 1 ] || { echo "regenerate: spellbook test exited $status, not 1" >&2; exit 1; }
  [ "$(grep -c '"status": "failed"' <<<"$failed")" = 2 ]
  grep -qF '"label": "does_not_panic"' <<<"$failed"
  ! grep -q '"label": "app::tests::' <<<"$failed"
}

# The app is built outside the pack's checkout: inside it, spellbook would find the pack's own
# .sorcerer/ above and refuse `init --pack`. example/ is replaced once the checks pass.
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cd "$work"

# The routes step in an app made by an older pack, whose shared files lack the helpers the pages
# use (htmx::navigate_to, TestApp::form_from_another_site, test::with_field) and whose field.html
# controls take a leading form_id (scripts/fixtures/older_app/): the step brings its own, so the
# pages build, pass their tests and clippy there too. Exercise's rows are written by persistence.
check_routes_in_an_older_app() {
  local older
  older="$(mktemp -d)"
  (
    cd "$older"
    spellbook init --pack "$pack" >/dev/null
    rm -f .sorcerer/pack.toml
    quietly app --set app=todo --set title=Todo --set timestamp=20261127000000
    cp "$pack/scripts/fixtures/older_app/test.rs" src/shared/test.rs
    cp "$pack/scripts/fixtures/older_app/field.html" src/shared/components/field.html
    quietly aggregate-root --set root=exercise --set feature=exercises --set fields="name:text:unique"
    quietly persistence --set root=Exercise --set timestamp=20261127000700
    quietly service --set root=Exercise --set writes=any-signed-in
    quietly aggregate-routes --set root=Exercise --set plural=exercises
    cargo fmt
    step in_time 900 cargo test --quiet features::exercises
    step in_time 900 cargo clippy --quiet --all-targets -- -D warnings
  )
  rm -rf "$older"
}

# The exercises a project starts with, as a migration that follows the one that makes the table: the
# generated repository tests run over it, so none may assume an empty table.
seed_exercises() {
  cat >migrations/20261127000750_seed_exercises.sql <<'SQL'
-- The exercises every person starts with.
INSERT INTO "exercises" ("id", "name", "added_on") VALUES
    ('0192f0c1-0000-7000-8000-000000000001', 'Squat', '2026-11-01'),
    ('0192f0c1-0000-7000-8000-000000000002', 'Deadlift', '2026-11-01'),
    ('0192f0c1-0000-7000-8000-000000000003', 'Bench press', '2026-11-02');
SQL
}

# A generator run whose screen is not wanted.
quietly() {
  generate "$@" >/dev/null
}

replace_example() {
  rm -rf "$pack/example"
  cp -R "$work" "$pack/example"
}

# Walkthrough step 0: install the pack from this repository, then the app (with accounts). init
# --pack clones the committed pack, so commit changes under .sorcerer/ before regenerating.
if [ -n "$(git -C "$pack" status --porcelain -- .sorcerer)" ]; then
  echo "regenerate: .sorcerer/ has uncommitted changes; init --pack installs the committed pack" >&2
  exit 1
fi
step spellbook init --pack "$pack"
# The record names the pack's commit, which changes with every commit (this one included), so the
# committed example/ does not keep it.
rm -f .sorcerer/pack.toml
# The timestamps are fixed so the example is the same each run.
generate app --set app=todo --set title=Todo --set timestamp=20261127000000

# Walkthrough step 1: projects, a whole resource from its fields. The feature is new, so crud makes
# it first (the plural is given: it never follows the model).
generate crud --set feature=projects --set model=project --set plural=projects \
  --set fields="name:text:unique,notes:text?" --set timestamp=20261127000100

# Step 2: tasks, a feature made by hand, and a model that points at a project.
generate feature --set feature=tasks
generate crud --set feature=tasks --set model=task --set plural=tasks \
  --set fields="project:ref:projects,title:text,due_on:date,hours:float" --set timestamp=20261127000200

# Step 3: the add-task form on crud's project page, which keeps the project and comes back to
# the page.
generate embed-form --set feature=projects --set page=project_show --set model=task \
  --set plural=tasks --set fixed=project --set model_feature=tasks

# Step 4: two fields added later, and the hours planned as a chart.
generate add-field --set feature=tasks --set model=task --set plural=tasks \
  --set fields="notes:text?,done:bool" --set timestamp=20261127000300
generate chart --set feature=tasks --set chart=hours_trend --set series=hours
generate usecase --set feature=tasks --set usecase=hours_series --set port=task_repo
generate endpoint --set feature=tasks --set method=get --set path=/tasks/trend --set handler=show_hours_trend
generate page --set feature=tasks --set page=tasks_trend --set "title=Hours planned"
generate nav-link --set path=/tasks/trend --set "label=Hours planned"

# Step 5: a second model in the projects feature, pointing at a project; crud's feature use skips
# the folder that is there.
generate crud --set feature=projects --set model=milestone --set plural=milestones \
  --set fields="project:ref:projects,title:text,due_on:date?" --set timestamp=20261127000150

# Step 6: an aggregate, the start of a domain model. The starter writes the skeleton (its title is
# unique, recorded for the persistence step; its owner is the person; its date optional); the owned
# parts and references are written by hand.
generate aggregate-root --set root=todo_list --set feature=todo_lists --set fields="title:text:unique,owner:user,due_on:date?"

# Step 7: a shared aggregate (no owner: every person reads the same tags) and how it is stored.
# shared/repo.rs has `RepoError::InUse` and `refused_delete` already (`model` added them through
# repo-in-use in step 1), so persistence leaves it as it is.
# Each SQL statement of its adapter carries the allow comment for user-scoped-sql.
generate aggregate-root --set root=tag --set feature=tags --set fields="name:text:unique"
# Its key column is renamed (tag_key), so every table that points at a tag must name that column.
generate persistence --set root=Tag --set tables="Tag#id=tag_key" --set timestamp=20261127000400

# Step 8: an aggregate finished by hand (scripts/fixtures/todo_list.rs: items with an estimate and
# a blocker that point at a tag, a window of days, labels, and steps under each item, each with its
# effort), stored. The window and the effort are values kept in their holder's row. It points at a tag,
# so Tag is stored first. The estimate is kept in a table of its own (`=table`, the judgement's
# other choice); the blocker, an enum with data, stays in the item's row. The items' link to their
# list is renamed (`list_id`), so the joins and deletes that follow a parent column are checked
# under a rename.
generate feature --set feature=todos
cp "$pack/scripts/fixtures/todo_list.rs" "$pack/scripts/fixtures/todo_list_test.rs" src/features/todos/domain/
check_private_field_problem
check_steps_before_persistence
check_status_before_persistence
generate persistence --set root=todos::TodoList \
  --set tables="TodoList.items.estimate=table,TodoList.items#parent=list_id" \
  --set timestamp=20261127000500
fix_record_times

# Step 9: a note, finished by hand (scripts/fixtures/note.rs), which points at a todo list that
# the same person owns: an owned reference. It has `new`, `edit` and a method that can refuse. It
# is stored after the todo list it points at.
generate feature --set feature=notes
cp "$pack/scripts/fixtures/note.rs" "$pack/scripts/fixtures/note_test.rs" src/features/notes/domain/
generate persistence --set root=notes::Note --set timestamp=20261127000600

# Step 10: the service layer (its use cases) the routes will call. Tag is shared and read-only: only
# find and list. TodoList's `tick` is left out at first, which its record remembers; the rerun
# ticks it and writes only its files (the lifecycle files are there, so they are skipped). Note
# checks that the list in its input is the person's own.
generate service --set root=Tag --set writes=read-only
generate service --set root=todos::TodoList --set methods=add_item
check_left_out todos.todo_list tick
generate service --set root=todos::TodoList --set methods=tick
generate service --set root=notes::Note

# Step 11: routes and pages, plain pages that call only the service. Tag is read-only: its list
# and its page. TodoList's page lays its items out, each with its tick form inside it (tick takes
# an item's id) and the add_item form below them. Note has no parts, so its page has no layout.
generate aggregate-routes --set root=Tag --set plural=tags --set writes=read-only
generate aggregate-routes --set root=todos::TodoList --set plural=todo_lists
generate aggregate-routes --set root=notes::Note --set plural=notes

# Step 12: the four steps for a shared root anyone may change, from the starter: Exercise has a
# constructor and an edit method and no other method, so its routes post no method form. Its date
# is written `time::Date` by the starter, which the use cases copy into files that import nothing.
# A migration of the project seeds the table, so every test of the repository runs over rows it
# did not make.
generate aggregate-root --set root=exercise --set feature=exercises --set fields="name:text:unique,added_on:date"
generate persistence --set root=Exercise --set timestamp=20261127000700
seed_exercises
generate service --set root=Exercise --set writes=any-signed-in
generate aggregate-routes --set root=Exercise --set plural=exercises

# Step 13: a shared checklist, finished by hand (scripts/fixtures/checklist.rs): sections with an
# id of their own, each with a note, keywords, an optional time box and its actions (no id), each
# action with a plain enum and one whose variant holds a reference. Read-only, so its detail page
# places no method form and its parts are written whole: one askama macro per type, which the
# route tests render over the full sample.
generate feature --set feature=checklists
cp "$pack/scripts/fixtures/checklist.rs" src/features/checklists/domain/
generate persistence --set root=checklists::Checklist --set timestamp=20261127000800
generate service --set root=checklists::Checklist --set writes=read-only
generate aggregate-routes --set root=checklists::Checklist --set plural=checklists --set writes=read-only
check_layout_written
check_refused_shape

# Step 14: the tracker's workout, finished by hand (scripts/fixtures/workout.rs): entries with an
# id, each pointing at an exercise and holding its sets, each set with an id. Its methods take a
# part's id (log_set), two nested ids (remove_set), a place in the entries (move_up), two places
# (swap_entries) or neither (add_entry); its page places each form by those facts, with no hole.
generate feature --set feature=workouts
cp "$pack/scripts/fixtures/workout.rs" "$pack/scripts/fixtures/workout_test.rs" src/features/workouts/domain/
generate persistence --set root=workouts::Workout --set timestamp=20261127000900
generate service --set root=workouts::Workout --set methods=add_entry,log_set,remove_set,move_up,swap_entries
generate aggregate-routes --set root=workouts::Workout --set plural=workouts
check_method_forms_placed
fix_record_times
step spellbook sync
check_no_persistence_holes
check_rows_owned
check_formatter_peace

if [ "$mode" = "--raw" ]; then
  replace_example
  echo "example/ generated with its holes open (--raw)"
  exit 0
fi

# The holes, filled by hand: each model's invariants, the home page's tagline, the project page
# and the hours trend (their use cases, handlers and pages), the refusals of each method's use
# case, and how a todo list's page lays out its items. The rows files have none: persistence
# writes them whole.
step patch -p1 --quiet --input "$pack/scripts/hand_written.patch"
step spellbook sync
step cargo fmt

if grep -rnE "hole [a-z_]+:" src migrations; then
  echo "regenerate: holes are still open (above); hand_written.patch no longer fills them" >&2
  exit 1
fi

step in_time 900 cargo test --quiet
step in_time 900 cargo clippy --quiet --all-targets -- -D warnings
step spellbook check
step spellbook sync --check
step cargo fmt --check
check_hand_edit_written_again
check_stale_record_waits
check_aggregate_starter
check_no_long_paths
check_model_fixture
check_note_fixture
check_tables_fixture
check_records
check_routes_in_an_older_app
check_steps_after_service
check_spellbook_test
replace_example
echo "example/ regenerated and green"
