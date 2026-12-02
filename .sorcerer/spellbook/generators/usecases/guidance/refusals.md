<!-- This guide is the project's to edit. It is read by whoever fills a `refuse_…` hole in a
method's use case test (a person, or a model asked to fill one): change it when your tests follow
other habits, and the next fill follows them. -->

# Writing a method's refusals

Each method use case's test file (`usecases/<method>_<root>_test.rs`) has one hole,
`refuse_<method>`, inside the test `<method>_<root>_refuses_and_saves_nothing`. The hole is a
block whose value is a `Vec<(<Root>, <Method><Root>Input)>`: the setups, one pair for each way the
method refuses (the instruction names the variants of its error enum; an enum shared with other
methods may hold some this method never gives, so give the ones it does). The rest of the test is
written and you change none of it: for each pair, it calls the use case for `person` with that
input, and checks that the use case answered `Refused` and that the stored aggregate is exactly
the one you gave (a refusal saves nothing). It also checks you gave at least one pair. The hole
only sets up: it never calls the use case or builds a refusal itself.

Each pair is:

1. an aggregate saved for `person` (in `repos.<roots>`), in the state where the method refuses;
2. the input for which it refuses.

What you have, already made by the test:

- `repos`, the in-memory repositories: `repos.<roots>` for the aggregate (plural, as `notes`), and
  one per reference in the input to a root that is one person's, named for the input's field
  (`repos.list`). `keep_a_sample(person)` keeps a full sample there and gives it back; `save`
  keeps one you built.
- `person`, the signed-in person (a fresh `UserId`).

A reference in the input to a root that is one person's must be `person`'s, or the use case
answers `NotYours` before it ever calls the method: keep that root first and use its id.

## Example

`Note::relink(&mut self, list: TodoListId) -> Result<(), NoteError>` refuses with `SameList` when
the note is on that list already:

```rust
let list = repos.list.keep_a_sample(person);
let note = Note::new(person, "Bring the ladder".to_owned(), list.id);
repos.notes.save(&note).await.unwrap();
vec![(note, RelinkNoteInput { list: list.id })]
```

Fields are public, so a sample in a particular state is one line:
`Note { done: false, ..repos.notes.keep_a_sample(person) }`.

With two ways to refuse, the vector has two pairs, each with its own aggregate or input.

## What the test needs from the domain

The method's error enum derives `Debug` and `PartialEq`, as the test compares refusals. A value
the test gives an input field when the value does not matter comes from `Sample::sample()`
(`src/shared/sample.rs`): a type of your own (a `Weight`) needs an `impl Sample` there.
