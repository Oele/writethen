#!/bin/bash
# For release.yml: a release in steps, so that only the second has the keys. TAG is release-N, on the commit of
# main whose build is N; docs/releasing.md says what it is for.
#   release.sh take      the files that the release `preview` has of that build: target/release
#   release.sh list      what stands beside the page on the site: target/release/site.tar.gz
#   release.sh publish   the release
#   release.sh offer     has the site published with that
# After anything that went wrong it can be done again from the start. Nobody sees any of it before the last line of
# `publish`, and a release that is there stays as it is.
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
cd "$HERE/.."
gh() { bash "$HERE/gh.sh" "$@"; }
fail() { echo "::error::$*"; exit 1; }
BUILD=${TAG##*-}
FILES=(WriteThen.zip WriteThen-windows-x64-setup.exe WriteThen-windows-x64.zip WriteThen-amd64.deb WriteThen.flatpak)
OUT=target/release

take() {
  local count there assets name label id digest wait=${WAIT:-450}
  count=$(git rev-list --count HEAD)
  [ "$BUILD" = "$count" ] || fail "$TAG is on build $count"
  git merge-base --is-ancestor HEAD origin/main || fail "$TAG is not on main"
  there=$(bash "$HERE/newest.sh")
  [ "$there" != "$TAG" ] || { echo "$TAG is there already"; return; }
  there=${there#release-}
  [ "${there:-0}" -lt "$BUILD" ] || fail "release-$there is newer, and nobody goes back to an older version"
  # What main has made of a commit comes in by and by.
  while true; do
    assets=$(gh api "repos/$GH_REPO/releases/tags/preview" \
      --jq '.assets[] | select(.state == "uploaded") | [.name, .label, .digest] | @tsv')
    there=0
    for name in "${FILES[@]}"; do
      label=$(awk -F '\t' -v name="$name" '$1 == name { print $2 }' <<< "$assets" | grep -o '[0-9]*)$' | tr -d ')' || true)
      [ "${label:-0}" -le "$BUILD" ] || fail "preview has $name of build $label already: release that one, or a newer one"
      [ "${label:-0}" != "$BUILD" ] || there=$((there + 1))
    done
    [ "$there" -lt ${#FILES[@]} ] || break
    [ "$wait" -gt 0 ] || fail "preview has $there of the ${#FILES[@]} files of build $BUILD: look how the run on main did"
    echo "$there of ${#FILES[@]} files are there"
    wait=$((wait - 1))
    sleep 10
  done
  rm -rf "$OUT"
  mkdir -p "$OUT"
  for name in "${FILES[@]}"; do
    gh release download preview --pattern "$name" --dir "$OUT" --clobber
    digest=$(awk -F '\t' -v name="$name" '$1 == name { print $3 }' <<< "$assets")
    # Another one, if main has published once more meanwhile.
    [ "sha256:$(sha256sum < "$OUT/$name" | cut -d' ' -f1)" = "$digest" ] || fail "$name is not the one that was there a moment ago"
  done
  # What the files themselves say, as far as it can be seen here. (Without -q: that stops at the first line that it
  # finds, and what then still writes fails.)
  unzip -p "$OUT/WriteThen.zip" WriteThen.app/Contents/Info.plist | grep -A1 CFBundleVersion | grep "<string>$BUILD<" > /dev/null \
    || fail "the application for the Mac is of another build"
  [[ "$(dpkg-deb -f "$OUT/WriteThen-amd64.deb" Version)" = *".$BUILD" ]] || fail "the package for Linux is of another build"
  unzip -l "$OUT/WriteThen.zip" | grep 'WriteThen.app/Contents/CodeResources$' > /dev/null \
    || fail "Apple has not approved this build yet: release another one"
}

list() {
  local before old=()
  rm -rf target/site target/before
  mkdir -p target/site/updates
  # What was new in the releases before this one stays in the list.
  before=$(bash "$HERE/newest.sh")
  if [ -n "$before" ]; then
    gh release download "$before" --pattern site.tar.gz --dir target/before
    tar -xzf target/before/site.tar.gz -C target/before
    old=(target/before/updates/appcast.xml)
  fi
  node mac/appcast.mjs "$OUT/WriteThen.zip" "https://github.com/$GH_REPO/releases/download/$TAG/WriteThen.zip" docs/new.md \
    ${old[@]+"${old[@]}"} > target/site/updates/appcast.xml
  unset UPDATE_KEY
  # The sources for apt and Flatpak.
  bash desktop/source.sh "$OUT/WriteThen-amd64.deb" "$OUT/WriteThen.flatpak" target/site/linux
  # The release has the one that knows where newer ones come from: nobody who took the other would get any.
  cp target/site/linux/WriteThen.flatpak "$OUT/"
  tar -czf "$OUT/site.tar.gz" -C target/site .
}

publish() {
  local id
  # Left by a run that went wrong.
  for id in $(gh api "repos/$GH_REPO/releases?per_page=100" --jq ".[] | select(.draft and .tag_name == \"$TAG\") | .id"); do
    gh api -X DELETE "repos/$GH_REPO/releases/$id"
  done
  # How to install it is said in `preview`; the last part there is about what changes with every build.
  {
    sed -n '/^## English$/,/^## Nederlands$/p' docs/new.md | sed '1s/.*/## What is new/; $d'
    echo "## Wat er nieuw is"
    sed '1,/^## Nederlands$/d' docs/new.md
    echo
    gh release view preview --json body -q .body | tr -d '\r' | sed "/^---\$/,\$d; s|/releases/download/preview|/releases/download/$TAG|g"
  } > "$OUT/notes.md"
  gh release create "$TAG" --draft --verify-tag --title "WriteThen (build $BUILD)" --notes-file "$OUT/notes.md"
  for name in "${FILES[@]}" site.tar.gz; do gh release upload "$TAG" "$OUT/$name" --clobber; done
  gh release edit "$TAG" --draft=false --latest
}

offer() {
  local page=https://${GH_REPO%/*}.github.io/${GH_REPO#*/} any
  [ "$(bash "$HERE/newest.sh")" = "$TAG" ] || { echo "$TAG is not the newest"; return; }
  # Only main may publish the site.
  gh workflow run site.yml --ref main
  for _ in {1..120}; do
    sleep 10
    # What is asked for behind the question mark is not kept by any server on the way.
    any=$RANDOM$RANDOM
    if curl -fsS "$page/updates/appcast.xml?$any" 2> /dev/null | grep "<sparkle:version>$BUILD<" > /dev/null &&
      curl -fsS "$page/linux/apt/dists/stable/InRelease?$any" 2> /dev/null | grep "^Description: WriteThen .*\.$BUILD\$" > /dev/null; then
      echo "$page offers build $BUILD"
      return
    fi
  done
  fail "the release is there, but the site does not have it yet: see the run of site.yml, and start that again"
}

"$1"
