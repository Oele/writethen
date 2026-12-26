#!/bin/bash
# `site.sh FOLDER` puts in the folder of the web page what stands beside it on the site: the lists of the newest release,
# from which the applications know that there is a new version (release.sh). Before the first release that is nothing.
# After it the site never goes without: apt says that something is wrong on every computer with the package when they are
# gone. So this fails when they cannot be had, and what is on the site stays there.
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
LISTS=(updates/appcast.xml linux/apt/dists/stable/InRelease linux/flatpak/summary)
page=${SITE:-https://${GH_REPO%/*}.github.io/${GH_REPO#*/}}
fail() { echo "::error::$*"; exit 1; }
tag=$(bash "$HERE/newest.sh") || fail "GitHub does not say which release is the newest: do this once more"
if [ -z "$tag" ]; then
  for list in "${LISTS[@]}"; do
    there=$(curl -sS --retry 3 -o /dev/null -w '%{http_code}' "$page/$list?$RANDOM$RANDOM") || fail "$page does not answer"
    [ "$there" = 404 ] || fail "there is no release, but $page/$list is there ($there), and has to stay: make a newer release"
  done
  echo "there is no release yet"
  exit
fi
work=$(mktemp -d)
bash "$HERE/gh.sh" release download "$tag" --pattern site.tar.gz --dir "$work" || fail "$tag has no site.tar.gz, or GitHub does not answer"
tar -xzf "$work/site.tar.gz" -C "$1"
for list in "${LISTS[@]}"; do [ -s "$1/$list" ] || fail "the lists of $tag have no $list"; done
echo "with the lists of $tag"
