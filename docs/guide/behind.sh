#!/bin/bash
# Says which pages of the guide in other languages are behind the English ones: `docs/guide/behind.sh`
# lists them with what has changed in English since, and the pages that are not there yet. A page has a
# mark, `<!-- English: … -->`, with git's name for the English text that it follows. When it says the
# same again, `docs/guide/behind.sh nl/find nl/keys` gives it the mark of the English page as it is now.
set -euo pipefail
cd "$(dirname "$0")"
for page in "$@"; do
  now=$(git hash-object "${page#*/}.html")
  sed "s/^<!-- English: .*-->\$/<!-- English: $now -->/" "$page.html" > "$page.new"
  mv "$page.new" "$page.html"
done
for language in */index.html; do
  language=${language%/*}
  for page in *.html; do
    if [ ! -e "$language/$page" ]; then
      echo "$language/$page is not there yet."
      continue
    fi
    then=$(sed -n 's/^<!-- English: \(.*\) -->$/\1/p' "$language/$page")
    [ "$then" != "$(git hash-object "$page")" ] || continue
    echo "$language/$page is behind:"
    if git cat-file -e "$then" 2> /dev/null; then
      git --no-pager diff --word-diff=plain -U0 "$then" "$page" | sed 1,4d
    else
      echo "(The English text $then is not in this copy of the repository.)"
    fi
  done
done
