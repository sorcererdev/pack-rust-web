<!-- This guide is the project's to edit. It is read by whoever fills the three holes in the rows
file (a person, or a model asked to fill one): change it when your code follows other habits, and
the next fill follows them. -->

# Mapping an aggregate to rows

The rows file (`adapters/<root>_rows.rs`) has three holes: `to_rows`, `from_rows` and
`full_sample`. The tables are already decided and written in the migration. The rest of the file
is written too, and you change none of it:

- one struct per table, named for the type it holds (`WorkoutRow`, `EntryRow`, `SetRow`; a list of
  plain values, which holds no type, is named for its table: `WorkoutTagsRow`). It has a field per
  column, named as the column, in table order, already typed: a type's own id and a link to it
  have that id type (`WorkoutId`), a key the rules added and a link to it are `RowId`, the owner
  is `UserId`, a reference is the referenced root's id type (`ExerciseId`, written
  `id_type!(Exercise: ExerciseId)`, a macro in the file that spells out its path), and every other column
  has its kind's Rust type, in an `Option` when the column may be null;
- `<Root>Rows`, a field per table named as the table, parents first: the root's row, then a `Vec`
  of rows for each other table (`WorkoutRows { workouts, entries, sets }`);
- `RowId`, the key of a part with no id of its own;
- `position_of(index: usize) -> i64`, a list index as the position column keeps it.

You write only how the aggregate's values go into those fields and come back.

The examples use `Workout`, with these tables:

```
workouts   id, owner_id, performed_on, notes (null)
entries    id (added), workout_id, position, exercise_id
sets       id (added), entry_id, position, reps, weight_value, weight_unit
```

`Workout` has `entries: Vec<Entry>`, an `Entry` has `exercise: ExerciseId` and `sets: Vec<Set>`, a
`Set` has `reps: u32` and `weight: Weight`, and `Weight` (kept inline) has `value: f64` and
`unit: Unit`, where `Unit` is `Kg` or `Lb`.

## The three holes

- **`to_rows(&Workout) -> WorkoutRows`** takes the aggregate apart: the root's row, then every
  part's row, each with its parent's key and its place in the list.
- **`from_rows(WorkoutRows) -> Result<Workout, RepoError>`** puts it back together and checks the
  rows read as valid values.
- **`full_sample(owner, entry_exercise) -> Workout`**, for tests only, makes one aggregate that
  uses every part of the model, so the round trip proves each column.

`from_rows(to_rows(&w))` must equal `w` for any `w`. The tests beside the file check it on
`full_sample`, through SQLite too, and check that `from_rows` refuses a part whose parent row is
missing and a list with a gap in its positions.

A hole is a function's body, so a helper the fill needs is an `fn` inside that body, below the
story, each with a one-line doc comment. Rust allows no item after a block's last expression, so
only when helpers follow does the story end with `return …;` (the worked examples below do this).
A body with no helper ends with its value as usual: `cargo clippy` refuses a needless `return`.

## Reading and building

Read a value only through its getters (`workout.entries()`, `set.weight().value()`). Build a value
only with `from_parts` (the function `model.toml` names as `rebuild`). Never call `new`: it makes a
fresh id and runs the rules again, so loading a stored row could fail or change it.

Return every failure as a `RepoError`. The pack's rules refuse `unwrap`, `expect` and `panic!`
outside tests, and `as` hides a bad value: none of them belong in these holes.

## Ids

- A type with an id of its own (the root; an `Entry` that has `id: EntryId`) uses that id as the
  row's `id`.
- A part with no id of its own has a key the rules added, a `RowId`. `to_rows` makes a fresh one
  on every call (`RowId::new()`), and the rows below it carry that key in their parent column:
  every `SetRow.entry_id` is the `id` of its entry's row. The key is not in the model, and need
  not be the same from one save to the next: a save replaces every part's rows.
- `from_rows` ignores a part's added key, except to find that part's own parts.

## Order

`position` is the item's index in its `Vec`, from 0, through `position_of`:
`for (position, entry) in workout.entries().iter().enumerate()` gives
`position: position_of(position)`.

`from_rows` gathers each parent's parts by the parent column, sorts them by `position` and
checks the positions are exactly 0, 1, 2, … (`row.position == position_of(index)`). A gap or a
repeat is `RepoError::Corrupt`, naming the table and the parent:
`"sets of 0192…: position 1 is missing or repeated"`.

## A part whose parent is missing

Every row's parent column must be the key of a row of its parent's table (and a child of the
root must point at the root's row). A row whose parent is not in the rows is
`RepoError::Corrupt`, naming the row, its parent column and the parent's table, in this form:

```
sets 0192f0c1-…: entry_id 0192f0c2-… is no row of entries
```

Check this before building anything, table by table, parents first.

## Values kept inside their holder

An inlined value has one column per part, named `<field>_<part>`: `weight` is `weight_value` and
`weight_unit`. Nested values compose (`a_b_c`). An enum's variant columns put the variant in
between: `blocker: Blocker` with `Until { day }` is `blocker_until_day`.

- To store one, write each part into its column.
- To read one back, build the value from its columns with `from_parts`.
- An optional inlined value (`Option<Weight>`) is `None` when every one of its columns is null,
  and `Some` when every column of a required part is set. Anything between is
  `RepoError::Corrupt`, naming the row and the columns:
  `"sets 0192…: weight_value and weight_unit are not both set or both empty"`.
- An enum with data kept inline has a `<field>_kind` column holding the variant's name, and a
  nullable column for each variant's fields. Write only the chosen variant's columns; read the kind
  first, then require that variant's columns.
- A plain enum is a column of the variant's name as written (`"Kg"`). An unknown name is
  `RepoError::Corrupt`: `"sets.weight_unit: Stone is not a Unit"`.

## Values kept in a table of their own

A single value (`weight: Weight`, or an enum with data) can be given its own table on the tables
screen (`…weight=table`). Its table has an added key (`RowId`), its holder's key as the parent
column, and the value's columns without the field's prefix: `weights (id, set_id, value, unit)`.
There is no position: at most one row per holder (`UNIQUE (set_id)`).

- `to_rows` writes one row per holder that has the value. An `Option<Weight>` that is `None`
  writes no row.
- `from_rows` finds the holder's row by the parent column. No row is `None` for an optional
  value, and `RepoError::Corrupt` for a required one (`"weights of 0192…: no row"`). Two rows for
  one holder are `RepoError::Corrupt` too (`"weights of 0192…: more than one row"`).
- An enum with data in its own table has a `<type>_kind` column (`load_kind` for `Load`) and the
  variants' columns, `<variant>_<part>` (`added_kg`), the other variants' columns empty.

## Lists of plain values

A `Vec<String>` (or of another plain kind, or of a plain enum) has a table of its own, named
`<holder>_<field>` (`item_labels`): an added key (`RowId`), the parent column, `position`, and
one `value` column. `to_rows` writes one row per value, with a fresh key, in order; `from_rows`
reads each parent's `value`s in position order, checked as for any list.

## Types that differ from the column

A column holds its kind's type, which can differ from the field's: a `u32` is stored as `i64`.
Going in, widen with `i64::from(reps)`. Coming out, narrow with `u32::try_from(row.reps)` and, on
failure, return `RepoError::Corrupt` that names the column: `"sets.reps: -3 is not a u32"`.

## `full_sample`

- The owner is the `owner` argument (a shared root has none). Each reference is the id passed in
  for it: the argument is named for the type that holds the reference, the variant
  when an enum's variant holds it, and its field (`entry_exercise` for `Entry.exercise`,
  `load_assisted_by` for `Load::Assisted { by }`), and the test has stored that row first. Take no other
  ids from outside; make the rest with `Id::new()` or fresh values.
- Every list has at least two items, and the first item has parts at every level: two entries,
  the first with two sets. The tests check every table has rows, and two or more in a list's
  table.
- Every optional value is `Some` in one place and `None` in another (`notes` is `Some("…")` here,
  and an optional inlined value is `Some` in one set and `None` in another).
- Give each enum every variant somewhere, if the lists allow it.
- Build every value with `from_parts`. Values differ from each other (not all `5`) so a swapped
  column shows up as a failed test.

## Worked example: `to_rows`

The rows hold the tables in parent-first order: the root's row, then a `Vec` for each other
table, parents before their parts, each table's rows in the order they were walked.

```rust
pub fn to_rows(workout: &Workout) -> WorkoutRows {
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
        let entry_id = RowId::new(); // fresh on every call; the sets carry it
        rows.entries.push(EntryRow {
            id: entry_id,
            workout_id: workout.id(),
            position: position_of(entry_position),
            exercise_id: entry.exercise(),
        });
        for (set_position, set) in entry.sets().iter().enumerate() {
            rows.sets.push(SetRow {
                id: RowId::new(),
                entry_id,
                position: position_of(set_position),
                reps: i64::from(set.reps()),
                weight_value: set.weight().value(),
                weight_unit: unit_name(set.weight().unit()),
            });
        }
    }
    return rows;

    /// A unit as its column keeps it: the variant's name.
    fn unit_name(unit: Unit) -> String {
        match unit {
            Unit::Kg => "Kg".to_owned(),
            Unit::Lb => "Lb".to_owned(),
        }
    }
}
```

## Worked example: `from_rows`

The same story in reverse: check every part's parent is there, put each parent's parts in order,
convert each column back (the sections above), and build the sets, then the entries, then the
workout, each with `from_parts`.

```rust
pub fn from_rows(rows: WorkoutRows) -> Result<Workout, RepoError> {
    let WorkoutRows { workouts: root, entries, sets } = rows;
    if let Some(orphan) = entries.iter().find(|entry| entry.workout_id != root.id) {
        return Err(RepoError::Corrupt(format!(
            "entries {}: workout_id {} is no row of workouts",
            orphan.id, orphan.workout_id
        )));
    }
    if let Some(orphan) = sets
        .iter()
        .find(|set| !entries.iter().any(|entry| entry.id == set.entry_id))
    {
        return Err(RepoError::Corrupt(format!(
            "sets {}: entry_id {} is no row of entries",
            orphan.id, orphan.entry_id
        )));
    }
    let entries = in_order("entries", root.id, entries, |entry| entry.position)?
        .into_iter()
        .map(|entry| entry_of(entry, &sets))
        .collect::<Result<Vec<Entry>, RepoError>>()?;
    return Ok(Workout::from_parts(
        root.id,
        root.owner_id,
        root.performed_on,
        root.notes,
        entries,
    ));

    /// The entry a row holds, with its sets in order.
    fn entry_of(row: EntryRow, sets: &[SetRow]) -> Result<Entry, RepoError> {
        let own: Vec<SetRow> = sets.iter().filter(|set| set.entry_id == row.id).cloned().collect();
        let sets = in_order("sets", row.id, own, |set| set.position)?
            .into_iter()
            .map(set_of)
            .collect::<Result<Vec<Set>, RepoError>>()?;
        Ok(Entry::from_parts(row.exercise_id, sets))
    }

    /// The set a row holds: `reps` narrowed back to a `u32`, the weight from its two columns.
    fn set_of(row: SetRow) -> Result<Set, RepoError> {
        let reps = u32::try_from(row.reps)
            .map_err(|_| RepoError::Corrupt(format!("sets.reps: {} is not a u32", row.reps)))?;
        let unit = match row.weight_unit.as_str() {
            "Kg" => Unit::Kg,
            "Lb" => Unit::Lb,
            other => {
                return Err(RepoError::Corrupt(format!(
                    "sets.weight_unit: {other} is not a Unit"
                )));
            }
        };
        Ok(Set::from_parts(reps, Weight::from_parts(row.weight_value, unit)))
    }

    /// One parent's rows sorted by position, when the positions are 0, 1, 2, …
    fn in_order<R>(
        table: &str,
        parent: impl std::fmt::Display,
        mut rows: Vec<R>,
        position: impl Fn(&R) -> i64,
    ) -> Result<Vec<R>, RepoError> {
        rows.sort_by_key(&position);
        let first_wrong = (0..rows.len()).find(|index| position(&rows[*index]) != position_of(*index));
        match first_wrong {
            Some(index) => Err(RepoError::Corrupt(format!(
                "{table} of {parent}: position {index} is missing or repeated"
            ))),
            None => Ok(rows),
        }
    }
}
```

When a table is renamed on the tables screen (`Workout.entries=workout_entries`), the field of
`WorkoutRows` and the parent column follow the new name (`rows.workout_entries`), while the row
struct keeps the type's name (`EntryRow`). A link to a part with an id of its own has that id's
type (`sets.entry_id: EntryId` when `Entry` has `id: EntryId`), and a link to an added key is a
`RowId`.
