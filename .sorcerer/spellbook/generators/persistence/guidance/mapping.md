<!-- This guide is the project's to edit. It is read by whoever fills the three holes in the rows
file (a person, or a model asked to fill one): change it when your code follows other habits, and
the next fill follows them. -->

# Mapping an aggregate to rows

The rows file (`adapters/<root>_rows.rs`) has three holes: `to_rows`, `from_rows` and
`full_sample`. The tables are already decided and written in the migration. The row structs are
written too: one struct per table, a field per column, in table order, already typed (ids and
links have their own id types; every other column has its kind's Rust type). You write only how
the aggregate's values go into those fields and come back.

The examples use `Workout`, with these tables:

```
workouts   id, owner_id, performed_on, notes (null)
entries    id (surrogate), workout_id, position, exercise_id
sets       id (surrogate), entry_id, position, reps, weight_value, weight_unit
```

`Workout` has `entries: Vec<Entry>`, an `Entry` has `exercise: ExerciseId` and `sets: Vec<Set>`, a
`Set` has `reps: u32` and `weight: Weight`, and `Weight` (kept inline) has `value: f64` and
`unit: Unit`, where `Unit` is `Kg` or `Lb`.

## The three holes

- **`to_rows(&Workout) -> WorkoutRows`** takes the aggregate apart: the root's row, then every
  child row, each with its parent's id and its place in the list.
- **`from_rows(WorkoutRows) -> Result<Workout, RepoError>`** puts it back together and checks the
  rows read as valid values.
- **`full_sample(owner, exercise) -> Workout`**, for tests only, makes one aggregate that uses
  every part of the model, so the round trip proves each column.

`from_rows(to_rows(&w))` must equal `w` for any `w`. The round-trip test checks this on
`full_sample`.

## Reading and building

Read a value only through its getters (`workout.entries()`, `set.weight().value()`). Build a value
only with `from_parts` (the function `model.toml` names as `rebuild`). Never call `new`: it makes a
fresh id and runs the rules again, so loading a stored row could fail or change it.

## Ids

- A type with an id of its own (the root; an `Entry` that has `id: EntryId`) uses that id as the
  row's `id`.
- A child with no id of its own has a surrogate id. `to_rows` makes a fresh one on every call
  (`uuid::Uuid::now_v7()`, the surrogate's type in the row struct), and the rows below it carry
  that id in their parent column: every `SetRow.entry_id` is the `id` of its entry's row. The id is
  not stored in the model and need not be the same from one save to the next.
- `from_rows` ignores a surrogate id, except to find a child's own children.

## Order

`position` is the item's index in its `Vec`, from 0: `for (position, entry) in
workout.entries().iter().enumerate()`. `to_rows` cannot fail, so it converts with a small helper
that stops on the impossible (`i64::try_from(index).expect("a list index fits an i64")`), never
with `as`.

`from_rows` gathers each parent's children by the parent column, sorts them by `position` and
checks the positions are exactly 0, 1, 2, … A gap or a repeat is `RepoError::Corrupt`, naming the
table and the parent ("sets of entry 0192…: position 1 is missing").

## Values kept inside their holder

An inlined value has one column per part, named `<field>_<part>`: `weight` is `weight_value` and
`weight_unit`. Nested values compose (`a_b_c`).

- To store one, write each part into its column.
- To read one back, build the value from its columns with `from_parts`.
- An optional inlined value (`Option<Weight>`) is `None` when every one of its columns is null.
  It is `Some` when its first required part is not null; if that part is null but another is not,
  the row is corrupt.
- An enum with data kept inline has a `<field>_kind` column holding the variant's name, and a
  nullable column for each variant's fields. Write only the chosen variant's columns; read the kind
  first, then require that variant's columns.
- A plain enum is a column of the variant's name as written (`"Kg"`). An unknown name is
  `RepoError::Corrupt`.

## Types that differ from the column

A column holds its kind's type, which can differ from the field's: a `u32` is stored as `i64`.
Going in, widen with `i64::from(reps)`. Coming out, narrow with `u32::try_from(row.reps)` and, on
failure, return `RepoError::Corrupt` that names the column (`"sets.reps: -3 is not a u32"`). Never
use `as`: it hides a bad value.

## `full_sample`

- The owner is the `owner` argument and each reference is the id passed in (`exercise`). Take no
  other ids from outside; make the rest with `Id::new()` or fresh values.
- Every list has at least two items, and the first item has children at every level: two entries,
  the first with two sets.
- Every optional value is `Some` in one place and `None` in another (`notes` is `Some("…")`
  here, and an optional inlined value is `Some` in one set and `None` in another).
- Give each enum every variant somewhere, if the lists allow it.
- Build every value with `from_parts`. Values differ from each other (not all `5`) so a swapped
  column shows up as a failed test.

## Worked example: `to_rows`

The rows hold the tables in parent-first order: `WorkoutRows { workouts, entries, sets }`, the
root's row and then a `Vec` of rows for each child table, parents before their children, each
table's rows in the order they were walked. `position_of(index: usize) -> i64` is the small helper
from "Order", written once in the file.

```rust
fn to_rows(workout: &Workout) -> WorkoutRows {
    let mut rows = WorkoutRows {
        workouts: WorkoutRow {
            id: workout.id(),
            owner_id: workout.owner(),
            performed_on: workout.performed_on(),
            notes: workout.notes().map(str::to_owned),
        },
        entries: Vec::new(),
        sets: Vec::new(),
    };
    for (entry_position, entry) in workout.entries().iter().enumerate() {
        let entry_id = uuid::Uuid::now_v7(); // fresh on every call; the sets carry it
        rows.entries.push(EntryRow {
            id: entry_id,
            workout_id: workout.id(),
            position: position_of(entry_position),
            exercise_id: entry.exercise(),
        });
        for (set_position, set) in entry.sets().iter().enumerate() {
            rows.sets.push(SetRow {
                id: uuid::Uuid::now_v7(),
                entry_id,
                position: position_of(set_position),
                reps: i64::from(set.reps()),
                weight_value: set.weight().value(),
                weight_unit: match set.weight().unit() {
                    Unit::Kg => "Kg".to_owned(),
                    Unit::Lb => "Lb".to_owned(),
                },
            });
        }
    }
    rows
}
```

`from_rows` is the same story in reverse (a row whose parent is not in the rows is corrupt too): group `rows.entries` by `workout_id` and `rows.sets` by
`entry_id`, check the order, convert each column back (the sections above), build the sets, then
the entries, then the workout, each with `from_parts`.
