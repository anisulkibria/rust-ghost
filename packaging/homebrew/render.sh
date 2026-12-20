#!/bin/sh
# Fill in vuuut.rb.in from a release's SHA256SUMS.
#   packaging/homebrew/render.sh 7.0.0 anisulkibria/vuuut dist/SHA256SUMS > vuuut.rb
set -eu
version="$1" repo="$2" sums="$3"
here="$(cd "$(dirname "$0")" && pwd)"
out="$(sed -e "s|@VERSION@|$version|g" -e "s|@REPO@|$repo|g" "$here/vuuut.rb.in")"
for target in aarch64-apple-darwin x86_64-apple-darwin aarch64-unknown-linux-gnu x86_64-unknown-linux-musl; do
  sha="$(awk -v f="vuuut-v$version-$target.tar.gz" '$2 == f { print $1 }' "$sums")"
  [ -n "$sha" ] || { echo "render.sh: no checksum for $target in $sums" >&2; exit 1; }
  out="$(printf '%s\n' "$out" | sed "s|@SHA_$target@|$sha|")"
done
printf '%s\n' "$out"
