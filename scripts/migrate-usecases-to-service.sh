#!/usr/bin/env bash
# Moves an app made with this pack from the `usecases` layer to `service` (pack 0.2.0).
#
#   scripts/migrate-usecases-to-service.sh [APP_DIR]      APP_DIR defaults to the current folder
#
# Run it in the app, after `spellbook init --update` (which brings the new generators, rules,
# regions, sequences and notes) and after committing that update: the script refuses a tree with
# uncommitted changes, so what it does is one diff you can read or throw away with `git restore`.
#
# What it changes, in the app's own files only:
#   1. each src/features/<feature>/usecases/ moves to src/features/<feature>/service/ (git mv);
#   2. `mod usecases`, `::usecases::`, `/usecases/` and `usecases/` paths in src/, in the app's
#      README.md and in .sorcerer/config.toml, baseline.toml, owned.toml and records/ become service;
#   3. the rules' ids change in the same files, `// spellbook:allow` comments included:
#      usecases-take-user -> service-takes-user, usecases-use-ports -> service-uses-ports,
#      routes-call-usecases -> routes-call-service;
#   4. a record's `[steps.usecases]` becomes `[steps.service]`; the three doc-comment sentences the
#      pack wrote into generated files ("domain, ports, use cases and adapters", ...) say service;
#   5. pack files that `init --update` left behind for the old layer (the `usecases` generator and
#      its two old templates) are removed when their `service` replacements are there.
# Names of one use case (the `usecase` generator, `--set usecase=…`, function names) are not touched.
#
# It is safe to run twice: the second run finds nothing to do. It does not commit. It ends by
# naming the commands to run next (spellbook sync, cargo fmt, spellbook check, cargo test).
set -euo pipefail

app="${1:-.}"
cd "$app"

refuse_unless_clean_git_tree() {
  if ! git rev-parse --show-toplevel >/dev/null 2>&1; then
    echo "migrate: $PWD is not in a git repository; commit the app first" >&2
    exit 1
  fi
  if [ -n "$(git status --porcelain)" ]; then
    echo "migrate: the tree has uncommitted changes; commit (or stash) them, then run this again" >&2
    exit 1
  fi
}

# 1. Folders: src/features/<feature>/usecases -> src/features/<feature>/service.
move_usecases_folders() {
  local old new
  for old in src/features/*/usecases; do
    [ -d "$old" ] || continue
    new="${old%usecases}service"
    if [ -e "$new" ]; then
      echo "migrate: $new already exists next to $old; merge them by hand, then run this again" >&2
      exit 1
    fi
    git mv "$old" "$new"
    echo "moved $old -> $new"
  done
}

# The app's own files that name the layer: its code, its README and its sorcerer settings and
# records (the pack's own files, such as generators/ and rules.toml, come from `init --update`).
files_that_may_name_the_layer() {
  git ls-files -- src README.md .sorcerer/config.toml .sorcerer/spellbook/baseline.toml \
    .sorcerer/spellbook/owned.toml .sorcerer/spellbook/records |
    grep -v -e '\.svg$' -e '\.woff2\?$' -e '\.png$' -e '\.ico$' || true
}

# 2-4. Paths, module names, rule ids and record step names.
rewrite_names() {
  local file before
  while IFS= read -r file; do
    [ -f "$file" ] || continue
    grep -qEI 'usecases|use cases' "$file" || continue
    before="$(cksum <"$file")"
    perl -pi -e '
      s/usecases-take-user/service-takes-user/g;
      s/usecases-use-ports/service-uses-ports/g;
      s/routes-call-usecases/routes-call-service/g;
      s/\[steps\.usecases\]/[steps.service]/g;
      s{(?<=[/:])usecases(?=/|::|\b)}{service}g;
      s/\bmod usecases\b/mod service/g;
      s{\busecases/}{service/}g;
      s/domain, ports, use cases( and|,) adapters/domain, ports, service$1 adapters/;
      s/the domain and the use cases ask a/the domain and the service ask a/;
      s/reach data only through the use cases \(rule 4\)/reach data only through the service (rule 4)/;
    ' "$file"
    [ "$(cksum <"$file")" = "$before" ] || echo "rewrote $file"
  done < <(files_that_may_name_the_layer)
}

# 5. Old pack files the update may leave next to the new ones. Only removed when the new one is there.
remove_leftovers_of_the_old_pack() {
  local gens=.sorcerer/spellbook/generators
  if [ -d "$gens/usecases" ] && [ -d "$gens/service" ]; then
    git rm -rq "$gens/usecases"
    echo "removed $gens/usecases (replaced by $gens/service)"
  fi
  if [ -e "$gens/feature/templates/usecases_mod.rs.dt" ] && [ -e "$gens/feature/templates/service_mod.rs.dt" ]; then
    git rm -q "$gens/feature/templates/usecases_mod.rs.dt"
    echo "removed $gens/feature/templates/usecases_mod.rs.dt"
  fi
  local accounts="$gens/auth/templates/src/features/accounts"
  if [ -d "$accounts/usecases" ] && [ -d "$accounts/service" ]; then
    git rm -rq "$accounts/usecases"
    echo "removed $accounts/usecases"
  fi
}

log_what_is_left_and_what_to_run() {
  local left
  left="$(git grep -n 'usecases' -- src README.md .sorcerer ':!.sorcerer/pack-new' ':!.sorcerer/spellbook/generators/usecase' || true)"
  if [ -n "$left" ]; then
    echo
    echo "These lines still say usecases (yours to read: a folder of your own, a comment, an edited pack file):"
    echo "$left"
  fi
  cat <<'TEXT'

Next, in this app:
  spellbook sync          # the modules regions list `service` in its new place
  cargo fmt
  spellbook check         # the rule ids in .sorcerer/config.toml and your allow comments resolve
  cargo test
  git diff                # read it, then commit
TEXT
}

refuse_unless_clean_git_tree
move_usecases_folders
rewrite_names
remove_leftovers_of_the_old_pack
log_what_is_left_and_what_to_run
