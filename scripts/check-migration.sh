#!/usr/bin/env bash
# Checks scripts/migrate-usecases-to-service.sh against an app made before the rename.
#
# scripts/fixtures/example-before-service.tar.gz is example/ as it was at pack commit 135674f (the
# `usecases` layer). The check treats it as an app that ran `spellbook init --update` to this
# pack (the pack's generators, rules, regions, sequences and notes are laid over it, the old
# `usecases` generator left where it was), commits that, and runs the migration. Then:
#   - a second run changes nothing (idempotent);
#   - a dirty tree is refused;
#   - after `spellbook sync` and `cargo fmt` the app is, file for file, the committed example/
#     (which scripts/regenerate.sh has just made from this pack), and no usecases/ folder is left;
#   - `spellbook check` and `cargo test` pass in it.
# Run it after scripts/regenerate.sh, which brings example/ up to date.
set -euo pipefail

pack="$(cd "$(dirname "$0")/.." && pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$pack/target}"
migrate="$pack/scripts/migrate-usecases-to-service.sh"

step() {
  echo "== $*"
  "$@"
}

in_time() {
  local seconds="$1"
  shift
  perl -e 'alarm shift; exec @ARGV' "$seconds" "$@"
}

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
app="$work/app"
mkdir "$app"
tar xzf "$pack/scripts/fixtures/example-before-service.tar.gz" -C "$app" --strip-components=1
cd "$app"

# What `spellbook init --update` does for files the app never edited: they take the pack's new copy.
# (config.toml, records/ and owned.toml are the app's own and stay as they were.)
lay_the_new_pack_over_the_app() {
  local from="$pack/example/.sorcerer"
  mkdir -p .sorcerer/languages
  cp -R "$from/notes/." .sorcerer/notes/
  cp "$from/scry.toml" .sorcerer/scry.toml
  cp -R "$from/languages/." .sorcerer/languages/
  local file
  for file in model.toml regions.toml rules.toml tables.toml; do
    cp "$from/spellbook/$file" ".sorcerer/spellbook/$file"
  done
  cp -R "$from/spellbook/sequences/." .sorcerer/spellbook/sequences/
  cp -R "$from/spellbook/generators/." .sorcerer/spellbook/generators/
}

commit_everything() {
  git add -A
  git -c user.name=check -c user.email=check@example.invalid commit -qm "$1"
}

check_dirty_tree_is_refused() {
  touch stray-file
  if "$migrate" >/dev/null 2>&1; then
    echo "check-migration: the migration ran on a dirty tree" >&2
    exit 1
  fi
  rm stray-file
}

check_second_run_changes_nothing() {
  commit_everything "migrated"
  step "$migrate"
  if [ -n "$(git status --porcelain)" ]; then
    echo "check-migration: a second run changed files:" >&2
    git status --short >&2
    exit 1
  fi
}

check_app_is_the_example() {
  if find src -type d -name usecases | grep .; then
    echo "check-migration: a usecases/ folder is left (above)" >&2
    exit 1
  fi
  # -b: the config's keys keep the spacing the old names had; the example's is aligned.
  diff -r -b -x .git -x target -x data -x state -x pack.toml "$app" "$pack/example"
}

git init -q
commit_everything "the app before the rename"
lay_the_new_pack_over_the_app
commit_everything "spellbook init --update"
check_dirty_tree_is_refused
step "$migrate" >/dev/null
step spellbook sync
step cargo fmt
check_second_run_changes_nothing
check_app_is_the_example
step spellbook sync --check
step spellbook check
step in_time 1800 cargo test --quiet
echo "check-migration: ok"
