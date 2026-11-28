#!/usr/bin/env bash
# Fetches alder-ui's al.css (v0.6.1) into static/vendor/al/ and checks its SHA-256, so the app
# never loads an unpinned file. Run once after `spellbook new app`; to upgrade, change the
# version and the hash together.
set -euo pipefail
cd "$(dirname "$0")/.."

url="https://raw.githubusercontent.com/tapegram/alder-ui/v0.6.1/al.css"
sha="d90edbcc107af9da080e9c7543ec81e827628daeb943e04a99d2d9aa328644e2"
path="static/vendor/al/al.css"

mkdir -p "$(dirname "$path")"
curl -fsSL "$url" -o "$path.part"
if command -v sha256sum >/dev/null; then got=$(sha256sum "$path.part" | cut -d' ' -f1)
else got=$(shasum -a 256 "$path.part" | cut -d' ' -f1); fi
if [ "$got" != "$sha" ]; then
  rm -f "$path.part"
  echo "fetch-al-css: $url has SHA-256 $got, expected $sha" >&2
  exit 1
fi
mv "$path.part" "$path"
echo "fetch-al-css: $path"
