#!/usr/bin/env bash
# Refreshes the vendored front end in the app generator's files/ (the bytes `spellbook new app`
# copies into static/vendor/). Each file is fetched at a pinned version and checked against its
# SHA-256, so the pack never ships an unpinned download. To upgrade: change the version, the URL
# and the hash together here, in the app generator.toml comment, and in base.html.dt's script tag.
set -euo pipefail
cd "$(dirname "$0")/../.sorcerer/spellbook/generators/app/files"

htmx="https://cdn.jsdelivr.net/npm/htmx.org@4.0.2/dist/htmx.min.js"
alder="https://raw.githubusercontent.com/tapegram/alder-ui/v0.6.1"

fetch() {
  local url="$1" path="$2" sha="$3"
  mkdir -p "$(dirname "$path")"
  curl -fsSL "$url" -o "$path.part"
  local got
  if command -v sha256sum >/dev/null; then got=$(sha256sum "$path.part" | cut -d' ' -f1)
  else got=$(shasum -a 256 "$path.part" | cut -d' ' -f1); fi
  if [ "$got" != "$sha" ]; then
    rm -f "$path.part"
    echo "refresh-vendor: $path from $url has SHA-256 $got, expected $sha" >&2
    exit 1
  fi
  mv "$path.part" "$path"
  echo "refresh-vendor: $path"
}

fetch "$htmx" htmx-4.0.2.min.js fd25ba3fe5e44768756f23862a6daa4f928192199a121e825e882e719bc8aabd
fetch "$alder/al.css" al/al.css d90edbcc107af9da080e9c7543ec81e827628daeb943e04a99d2d9aa328644e2
fetch "$alder/fonts/Geist-Variable.woff2" al/fonts/Geist-Variable.woff2 2ffebe993e969069a9789d15164b7715d42491b5835516c5e3b935d5f81b05f1
fetch "$alder/fonts/GeistMono-Variable.woff2" al/fonts/GeistMono-Variable.woff2 afaacc4c5fbba89d2ebf7a02dc4070208540874592a5504d57175782fe893101
fetch "$alder/fonts/OFL.txt" al/fonts/OFL.txt c683bfbcc7e087f5d37a54ef628f10387c451a83ddc459b151403a164ac46c90
