#!/usr/bin/env bash
# Regenerates example/ from the generators (the README's walkthrough), fills its holes from
# scripts/exercises.patch (the part a person writes by hand), and checks the result: the tests
# pass, clippy is clean, the spellbook rules hold and the regions are up to date. A template change that breaks the app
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

# One generator, then cargo fmt, as a person works: the next generator inserts into formatted code
# (a one-route router that cargo fmt joined onto one line lost its insert point once).
generate() {
  step spellbook new "$@"
  step cargo fmt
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
generate app --set app=tracker --set title=Lift --set timestamp=20261127000000

# Walkthrough step 1: exercises, a whole resource from its fields.
generate feature --set feature=exercises
generate crud --set feature=exercises --set model=exercise --set plural=exercises \
  --set fields="name:text:unique,muscle_group:text?,notes:text?" --set timestamp=20261127000100

# Step 2: workouts, and the page of one workout from the granular generators (which keeps them
# exercised): the page starts from crud's find_workout, so no use case of its own.
generate feature --set feature=workouts
generate crud --set feature=workouts --set model=workout --set plural=workouts \
  --set fields="performed_on:date,started_at:datetime?,notes:text?" --set timestamp=20261127000200
generate endpoint --set feature=workouts --set method=get --set "path=/workouts/{id}" --set parameters=some --set handler=show_workout
generate page --set feature=workouts --set page=workout_show --set title=Workout

# Step 3: sets, a second model in the workouts feature, pointing at a workout and an exercise.
generate crud --set feature=workouts --set model=set --set plural=sets \
  --set fields="workout:ref:workouts,exercise:ref:exercises,reps:int,weight_kg:float,rpe:float?" \
  --set timestamp=20261127000300
# The add-set form on the workout page, which keeps the workout and comes back to the page.
generate embed-form --set feature=workouts --set page=workout_show --set model=set \
  --set plural=sets --set fixed=workout

# Step 4: body weight (served at /bodyweight), two fields added later, and its trend as a chart.
generate feature --set feature=bodyweight
generate crud --set feature=bodyweight --set model=weigh_in --set plural=bodyweight \
  --set fields="measured_on:date,kg:float" --set timestamp=20261127000400
generate add-field --set feature=bodyweight --set model=weigh_in --set plural=bodyweight \
  --set fields="note:text?,fasted:bool" --set timestamp=20261127000500
generate chart --set feature=bodyweight --set chart=weight_trend --set series=kg
generate usecase --set feature=bodyweight --set usecase=weight_series --set port=weigh_in_repo
generate endpoint --set feature=bodyweight --set method=get --set path=/bodyweight/trend --set handler=show_weight_trend
generate page --set feature=bodyweight --set page=bodyweight_trend --set "title=Weight trend"
generate nav-link --set path=/bodyweight/trend --set "label=Weight trend"

if [ "$mode" = "--raw" ]; then
  replace_example
  echo "example/ generated with its holes open (--raw)"
  exit 0
fi

# The holes, filled by hand: each model's invariants, the home page's tagline, and the workout page and the weight trend (their use cases,
# handlers and pages).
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
