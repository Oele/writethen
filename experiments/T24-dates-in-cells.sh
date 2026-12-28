#!/bin/bash
# T24: how the text of a cell goes around an updating date, and what Show Invisibles shows in cells. The documents have
# one line and a table of 2 by 2, whose A1 has a line that is nearly full. Each variant after a fresh boot; photographs in
# shots/T24-<v>-*, documents in docs/T24.
#   insert    an updating date put in behind A1's text
#   undo      the same, then Undo
#   icons     the same as insert, then View ▸ Show Markers, then a letter typed
#   open      a document with the date in A1 already, which needs a second line, though its row has the height of one; then
#             a letter typed in A1
#   fixed     the date put in as Fixed Text
#   invis     a tab and a second paragraph typed in B1, then View ▸ Show Invisibles
#   invisrow  the document as it is, with View ▸ Show Invisibles, then scrolled away and back
#   inviskeep five paragraphs, the third and the fourth with Keep on Same Page, then the same
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T24
SHARED=$LAB/shared/T24
SOURCES=$LAB/sources/T24
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.5; m shot "T24-$name-$1" > /dev/null; }
# The Insert Date/Time dialog: Fixed Text at 363,227, Updating Marker at 363,244.
date() { m click 302 91; sleep 0.5; m type ' '; m menu 135 9 180 155; sleep 2; m click 363 "$1"; sleep 0.5; m key Return; sleep 1.5; }
ONLY=" $* "
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
TEXT="for them time them that plan plan plan little of"
echo above > "$SOURCES/above.txt"
"$HERE/target/release/examples/wnrewrite" --table "2|Times 12:$TEXT|Times 12:b|Times 12:c|Times 12:d" "$SOURCES/above.txt" "$SOURCES/narrow"
"$HERE/target/release/examples/wnrewrite" --table "2|Times 12:${TEXT% little of} "$'\xee\x80\x91'"|Times 12:b|Times 12:c|Times 12:d" "$SOURCES/above.txt" "$SOURCES/dated"
variant() { # variant NAME SOURCE STEP...
  local c source; name=$1 source=$2; shift 2
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$source" "$SHARED/$name"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$name"; head -c 22 /dev/zero >> "$SHARED/.finf/$name"
  "$H/opendoc" "Unix:T24:$name" > /dev/null; sleep 3
  shot open
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  shot end
  "$H/savedoc" "T24 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
variant insert narrow 'date 244'
variant undo narrow 'date 244' 'shot date' 'm key alt+z'
variant icons narrow 'date 244' 'm key alt+y; sleep 1.5' 'shot icons' 'm type x'
variant open dated 'm click 120 91' 'm type x'
variant fixed narrow 'date 227'
SIGNS='m key alt+semicolon; sleep 1.5'
AWAY='shot signs; m key Page_Down; sleep 1; m key Page_Up; sleep 1'
variant invisrow narrow "$SIGNS" "$AWAY"
FIVE='m key alt+a; m type one; for p in two three four five; do m key Return; m type $p; done'
variant inviskeep narrow 'm key alt+n; sleep 1.5' "$FIVE" 'm key Up; m key shift+Up' 'm key alt+shift+k; sleep 1' 'm key Up' 'shot kept' "$SIGNS" "$AWAY"
variant invis narrow 'm click 330 91' 'm key alt+Tab' 'm type one' 'm key Return' 'm type two' 'm key alt+semicolon; sleep 1.5'
"$H/wn" stop > /dev/null
