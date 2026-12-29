#!/usr/bin/env bash
# Packs the program of a target, already built, with every license it needs: dist/<name>.<ext>
set -euo pipefail

target=$1
name=ymd-translate-$target
folder=dist/$name
rm -rf "$folder"
mkdir -p "$folder"
cp LICENSE "$folder/"

# The libraries inside the program ask for their license to go with it, and some, such as
# fxtranslate, for the way to their source. `licenses/` has those of the ones that forgot theirs.
cargo metadata --format-version 1 --locked --filter-platform "$target" |
  jq -r '.packages[] | select(.source) | [.name, .version, .license, .manifest_path] | @tsv' |
  tr -d '\r' |
  while IFS=$'\t' read -r crate version license manifest; do
    printf '\n===== %s %s (%s)\n' "$crate" "$version" "$license"
    printf 'Source: https://crates.io/crates/%s/%s\n\n' "$crate" "$version"
    root=$(dirname "${manifest//\\//}")
    texts=$(find "$root" -maxdepth 1 -type f \
      \( -iname 'license*' -o -iname 'licence*' -o -iname 'copying*' -o -iname 'notice*' \))
    if [[ -z $texts && -f licenses/$crate.txt ]]; then
      texts=licenses/$crate.txt
    fi
    if [[ -z $texts ]]; then
      echo "$crate has no license to pack" >&2
      exit 1
    fi
    while read -r text; do cat "$text"; done <<<"$texts"
  done >"$folder/THIRD-PARTY.txt"

if [[ $target == *windows* ]]; then
  cp "target/$target/release/ymd-translate.exe" "$folder/"
  # A new Windows does not have it, and a computer where this is built does.
  if grep --text --ignore-case --only-matching --extended-regexp '(vcruntime|msvcp)[0-9_]+\.dll' "$folder"/*.exe; then
    echo "a program needs the Visual C++ runtime to be installed" >&2
    exit 1
  fi
  (cd "$folder" && 7z a -bso0 "../$name.zip" ./*)
else
  cp "target/$target/release/ymd-translate" "$folder/"
  tar -czf "dist/$name.tar.gz" -C "$folder" .
fi
