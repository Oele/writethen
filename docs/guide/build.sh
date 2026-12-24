#!/bin/bash
# Puts the guide together in a folder that is new or has an older one: `docs/guide/build.sh FOLDER`.
# Each page here has its text alone, and gets a frame: the contents beside it, and the page before and
# the one after it below. web/build.sh and mac/build.sh use it, so it does with what a Mac has.
set -euo pipefail
PAGES="index letter typing fonts ruler styles tables headers notes pictures pages find spelling merge
  printing files safe preferences keys writenow"
mkdir -p "$1/pictures"
OUT=$(cd "$1" && pwd)
cd "$(dirname "$0")"
title() { sed -n 's|^<h1>\(.*\)</h1>$|\1|p' "$1.html"; }
link() { [ -z "$1" ] || echo "<a rel=\"$2\" href=\"$1.html\">$3$(title "$1")$4</a>"; }
cp guide.css guide.js "$OUT/"
cp pictures/*.png "$OUT/pictures/"
before=
for page in $PAGES; do
  # The one that follows it in the list; none after the last.
  after=$(echo $PAGES | tr ' ' '\n' | sed -n "/^$page\$/{n;p;}")
  {
    name=$(title "$page")
    [ "$page" = index ] || name="$name – WriteThen Guide"
    cat << END
<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>$name</title>
<link rel="icon" href="../icon.svg">
<link rel="stylesheet" href="guide.css">
<script src="guide.js" defer></script>
<a class="contents" href="#contents">Contents</a>
<main>
END
    cat "$page.html"
    echo "<footer>$(link "$before" prev "← " "")$(link "$after" next "" " →")</footer>"
    echo "</main>"
    echo "<nav id=\"contents\" aria-label=\"Contents\">"
    for one in $PAGES; do
      here=
      [ "$one" != "$page" ] || here=' aria-current="page"'
      echo "<a href=\"$one.html\"$here>$(title "$one")</a>"
    done
    echo "</nav>"
    echo "</html>"
  } > "$OUT/$page.html"
  before=$page
done
