<!-- This guide is the project's to edit. It is read by whoever fills a `refuse_…` hole in a
method's use case test (a person, or a model asked to fill one): change it when your tests follow
other habits, and the next fill follows them. -->

# Writing a method's refusals

Each method use case's test file (`usecases/<method>_<root>_test.rs`) has one hole,
`refuse_<method>`, inside the test `<method>_<root>_refuses_and_saves_nothing`. The hole is a
block whose value is a `Vec<Refusal>`: one `Refusal` for each way the method refuses, each named in
the hole's instruction (the variants of the method's error enum). The rest of the test is written
and you change none of it: after the block it checks that every variant was refused.

A `Refusal` comes only from `repos.refused_and_unchanged(person, &<root>, input)`. That helper
calls the use case for `person` on their stored aggregate with your input, and checks two things:
that the use case answered `Refused`, and that the stored aggregate is exactly what it was (a
refusal saves nothing). So each case in the block is:

1. an aggregate saved for `person` (in `repos.<roots>`), in the state where the method refuses;
2. the input for which it refuses;
3. one call to `repos.refused_and_unchanged`.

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
let note = Note::new(person, "Bring the ladder".to_owned(), list.id());
repos.notes.save(&note).await.unwrap();
vec![
    repos
        .refused_and_unchanged(person, &note, RelinkNoteInput { list: list.id() })
        .await,
]
```

With two variants, the vector has two calls, each with its own aggregate or input. A variant that
holds data is matched whatever its data.

## What the test needs from the domain

The method's error enum derives `Debug` and `PartialEq`, as the test compares refusals. A value
the test gives an input field when the value does not matter comes from `Sample::sample()`
(`src/shared/sample.rs`): a type of your own (a `Weight`) needs an `impl Sample` there.
