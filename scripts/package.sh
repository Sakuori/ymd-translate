#!/usr/bin/env bash
# Packs the program of a target, already built, with every license it needs: dist/<name>.<ext>
set -euo pipefail

target=$1
name=ymd-translate-$target
folder=dist/$name
rm -rf "$folder"
mkdir -p "$folder"
cp LICENSE "$folder/"

# The libraries inside the program ask for their license to go with it.
cargo metadata --format-version 1 --locked --filter-platform "$target" |
  jq -r '.packages[] | select(.source) | [.name, .version, .license, .manifest_path] | @tsv' |
  tr -d '\r' |
  while IFS=$'\t' read -r crate version license manifest; do
    printf '\n===== %s %s (%s)\n\n' "$crate" "$version" "$license"
    root=$(dirname "${manifest//\\//}")
    find "$root" -maxdepth 1 -type f \
      \( -iname 'license*' -o -iname 'licence*' -o -iname 'copying*' -o -iname 'notice*' \) \
      -exec cat {} +
  done >"$folder/THIRD-PARTY.txt"

if [[ $target == *windows* ]]; then
  cp "target/$target/release/ymd-translate.exe" "$folder/"
  (cd "$folder" && 7z a -bso0 "../$name.zip" ./*)
else
  cp "target/$target/release/ymd-translate" "$folder/"
  tar -czf "dist/$name.tar.gz" -C "$folder" .
fi
