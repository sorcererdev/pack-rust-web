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
adapters use use cases, use cases use ports, ports and use cases use the domain.

| layer | holds | never |
|---|---|---|
| `domain/` | types, ids (`id_newtype!(ExerciseId)`), constructors that check the rules and return `FieldErrors`, pure computation (password hashing) | the database, the web, templates, tokio, the clock (`now` is a parameter) |
| `ports/` | `#[async_trait]` traits a use case needs (`ExerciseRepo`), returning `RepoError` | an implementation |
| `usecases/` | one `pub async fn` per command or query, its `Input`, its `Error` enum; its ports as `&dyn Port` parameters, the user as `user: &UserId` | sqlx, axum, askama, an adapter, `::now()` |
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
and answers: a page for a full request, a component (a fragment, such as one `<tr>`) for htmx, or a
redirect (`htmx::redirect(hx, "/path")`, which is `303` or `HX-Redirect`). A form with problems comes
back with them and `422`; any other use case error goes through `From<…Error> for AppError` in the
same `routes.rs`, the one place a status is chosen. Every handler takes `CurrentUser` unless the
route is public (sign-up, log-in).

## Accounts and safety

- Every table of a person's data has `user_id TEXT NOT NULL REFERENCES users (id)`, and every
  repository method takes the user and puts `user_id = ?` in its SQL.
- Sessions live in SQLite; the cookie is `HttpOnly`, `SameSite=Lax`, `Secure` in a release build.
  Log-in gives the session a new id.
- No CSRF tokens: `shared::csrf` refuses a POST, PUT or DELETE whose `Sec-Fetch-Site` is not
  `same-origin` (or whose `Origin` is not this host, or that has neither header). So a GET must
  never change anything.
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
end.) Repositories and use cases are tested on `db::in_memory()`, a fresh migrated database per
test; routes through `TestApp`, the whole app driven request by request
(`TestApp::new().await.signed_up_as("ana@example.test").await`). A generator that writes known
boilerplate ships passing tests; one that writes behaviour you decide ships a red test wired to
its hole.

## Templates

A page extends `shared/layout/base.html` and takes `layout: Layout`; a component never extends
the layout. Write `hx-target` and `hx-swap` on the element itself. Forms that change something
post. askama escapes everything; `|safe` only renders another component.

## Migrations

One file per change, `migrations/<UTC timestamp>_<name>.sql`; never edit one that has run
anywhere: add another. Ids are `TEXT PRIMARY KEY NOT NULL`, times are `TEXT` (RFC 3339).
