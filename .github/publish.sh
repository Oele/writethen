#!/bin/bash
# For check.yml: `publish.sh ARTIFACT FILE…` takes the files from the run RUN and puts them in the release "preview".
# Beside a name the release says which BUILD it is: an older run that ends later leaves a newer one alone.
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
gh() { bash "$HERE/gh.sh" "$@"; }
# Some versions of gh refuse to unpack in the folder where they are.
gh run download "$RUN" --name "$1" --dir target/published
cd target/published
shift
there=$(gh release view preview --json assets -q ".assets[] | select(.name == \"$1\") | .label" | grep -o '[0-9]*)$' | tr -d ')' || true)
if [ "${there:-0}" -gt "$BUILD" ]; then
  echo "build $there is newer"; exit 0
fi
for file; do
  gh release upload preview "$file#$file (build $BUILD)" --clobber
done
