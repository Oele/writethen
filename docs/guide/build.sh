#!/bin/bash
# Puts the guide together in a folder that is new or has an older one: `docs/guide/build.sh FOLDER`.
# Each page here has its text alone, and gets a frame: the contents beside it, and the page before and
# the one after it below. The English pages go in the folder itself, those of another language in one
# with its code. A page that a language does not have yet is the English one there, and is called so.
# web/build.sh and mac/build.sh use it, so it does with what a Mac has.
set -euo pipefail
LANGUAGES="en nl"
PAGES="index letter typing fonts ruler spelling find files printing safe pages headers notes pictures
  tables styles merge preferences keys writenow"
# What the frame says in a language; the headings stand in the contents above the page that begins a group.
words() {
  case $1 in
    en) NAME="English" CONTENTS="Contents" ENGLISH=""
      letter="Every day" pages="When you need it" preferences="The program itself" ;;
    nl) NAME="Nederlands" CONTENTS="Inhoud" ENGLISH="Engels"
      letter="Voor elke dag" pages="Als je het nodig hebt" preferences="Het programma zelf" ;;
  esac
}
group() { case $1 in letter | pages | preferences) echo "<h2>${!1}</h2>" ;; esac; }
mkdir -p "$1"
OUT=$(cd "$1" && pwd)
cd "$(dirname "$0")"
cp guide.css guide.js "$OUT/"
title() { sed -n 's|^<h1>\(.*\)</h1>$|\1|p' "$1.html"; }
link() { [ -z "$1" ] || echo "<a rel=\"$2\" href=\"$1.html\">$3$(title "$HERE$1")$4</a>"; }
for language in $LANGUAGES; do
  words "$language"
  # Where its pages are, here and there, and where the English ones are from there.
  if [ "$language" = en ]; then HERE="" UP=""; else HERE="$language/" UP="../"; fi
  mkdir -p "$OUT/${HERE}pictures"
  cp "${HERE}pictures/"*.png "$OUT/${HERE}pictures/"
  there=
  # Links to the pages that it does not have.
  english=()
  for page in $PAGES; do
    if [ -e "$HERE$page.html" ]; then
      there="$there $page"
    else
      english+=(-e "s|<a href=\"$page\.html\([^\"]*\)\">\([^<]*\)</a>|<a hreflang=\"en\" href=\"../$page.html\1\">\2</a> ($ENGLISH)|g")
    fi
  done
  before=
  for page in $there; do
    # The one that follows it in the list; none after the last.
    after=$(echo $there | tr ' ' '\n' | sed -n "/^$page\$/{n;p;}")
    {
      name=$(title "$HERE$page")
      [ "$page" = index ] || name="$name – $(title "${HERE}index")"
      cat << END
<!doctype html>
<html lang="$language">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>$name</title>
<link rel="icon" href="$UP../icon.svg">
<link rel="stylesheet" href="${UP}guide.css">
<script src="${UP}guide.js" defer></script>
<a class="contents" href="#contents">$CONTENTS</a>
<main>
<p class="languages">
END
      # The same page in the other languages, or the first one there.
      for other in $LANGUAGES; do
        [ "$other" != "$language" ] || continue
        folder=
        [ "$other" = en ] || folder="$other/"
        same=index
        [ ! -e "$folder$page.html" ] || same=$page
        echo "<a lang=\"$other\" hreflang=\"$other\" href=\"$UP$folder$same.html\">$(words "$other" && echo "$NAME")</a>"
      done
      echo "</p>"
      sed ${english[@]+"${english[@]}"} -e '/^<!-- English: /d' "$HERE$page.html"
      echo "<footer>$(link "$before" prev "← " "")$(link "$after" next "" " →")</footer>"
      echo "</main>"
      echo "<nav id=\"contents\" aria-label=\"$CONTENTS\">"
      for one in $PAGES; do
        group "$one"
        if [ ! -e "$HERE$one.html" ]; then
          echo "<a hreflang=\"en\" href=\"../$one.html\"><span lang=\"en\">$(title "$one")</span> ($ENGLISH)</a>"
        elif [ "$one" = "$page" ]; then
          echo "<a href=\"$one.html\" aria-current=\"page\">$(title "$HERE$one")</a>"
        else
          echo "<a href=\"$one.html\">$(title "$HERE$one")</a>"
        fi
      done
      echo "</nav>"
      echo "</html>"
    } > "$OUT/$HERE$page.html"
    before=$page
  done
done
