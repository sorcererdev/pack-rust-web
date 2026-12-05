#!/usr/bin/env bash
# The files spellbook owns are written again by every sync, and must come out as rustfmt leaves
# them: `cargo fmt --check` passes right after. Each owned file of example/ gets a hand edit (so
# the sync has to write it again), then `spellbook sync` and `cargo fmt --check` run in a copy of
# example/, which stays as it is.
set -euo pipefail

pack="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
rsync -a --exclude target "$pack/example/" "$work/"
cd "$work"

owned="$(grep -o '^\["[^"]*"\]' .sorcerer/spellbook/owned.toml | tr -d '[]"')"
[ -n "$owned" ] || { echo "check-owned-formatted: example/ owns no file" >&2; exit 1; }
for file in $owned; do
  echo "// a hand edit" >>"$file"
done

spellbook sync | grep -F "owned by" >/dev/null || {
  echo "check-owned-formatted: the sync wrote no owned file again" >&2
  exit 1
}
cargo fmt --check
echo "the owned files are rustfmt-clean after a forced sync"
