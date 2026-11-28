#!/usr/bin/env bash
# Regenerates example/ from the generators, fills its holes from scripts/exercises.patch (the
# part a person writes by hand), and checks the result: the tests pass, clippy is clean, the
# spellbook rules hold and the regions are up to date. A template change that breaks the app
# fails here before anyone copies the pack.
#
#   scripts/regenerate.sh         generate, fill, check
#   scripts/regenerate.sh --raw   generate only, holes open: the state exercises.patch applies to.
#                                 To change the hand-written part: run --raw, `git -C example init`
#                                 and commit, apply the patch, edit, then
#                                 `git -C example diff -- src migrations > scripts/exercises.patch`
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

# The app is built outside the pack's checkout: inside it, spellbook would find the pack's own
# .sorcerer/ above and refuse `init --pack`. example/ is replaced once the checks pass.
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cd "$work"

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
step spellbook new app --set app=tracker --set title=Lift --set timestamp=20261127000000
step bash scripts/fetch-al-css.sh

# Walkthrough step 1: an exercises feature from the granular generators.
step spellbook new feature --set feature=exercises
step spellbook new port --set feature=exercises --set port=exercise_repo
step spellbook new adapter --set feature=exercises --set port=exercise_repo
step spellbook new migration --set name=create_exercises --set timestamp=20261127000100
step spellbook new usecase --set feature=exercises --set usecase=list_exercises --set port=exercise_repo
step spellbook new usecase --set feature=exercises --set usecase=create_exercise --set port=exercise_repo
step spellbook new use-clock --set feature=exercises --set usecase=create_exercise
step spellbook new page --set feature=exercises --set page=exercises_index --set title=Exercises
step spellbook new component --set feature=exercises --set component=exercise_row --set element=tr
step spellbook new endpoint --set feature=exercises --set method=get --set path=/exercises --set handler=show_exercises
step spellbook new endpoint --set feature=exercises --set method=post --set path=/exercises --set handler=add_exercise

if [ "$mode" = "--raw" ]; then
  replace_example
  echo "example/ generated with its holes open (--raw)"
  exit 0
fi

# The holes, filled by hand: the domain type, the port's methods, the SQL, the use cases, the
# page and the row, the handlers and their tests.
step patch -p1 --quiet --input "$pack/scripts/exercises.patch"
step spellbook sync
step cargo fmt

if grep -rnE "hole [a-z_]+:" src migrations; then
  echo "regenerate: holes are still open (above); exercises.patch no longer fills them" >&2
  exit 1
fi

step in_time 900 cargo test --quiet
step in_time 900 cargo clippy --quiet --all-targets -- -D warnings
step spellbook check
step spellbook sync --check
step cargo fmt --check
replace_example
echo "example/ regenerated and green"
