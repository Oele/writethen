#!/bin/bash
# V3: editing in the Footnote and Header/Footer views. In a new document each time:
#   notes   "Alpha", Insert New Footnote (⇧⌘N), "First note", Document View (⌘D), "Beta",
#           Insert New Footnote, "Second note", Document View; View ▸ Footnote View (notes);
#           a click at 300,96 in the second note, "X" (clicked); Up arrow, "Y" (up); Document
#           View; a click at the first line's start, five Right arrows, Shift-Right, Delete
#           (deleted: an alert asks), Return (confirmed); View ▸ Footnote View (after).
#   hfgrow  "Body", Insert New Header (⇧⌘H), "A", Return, "B", Return, "C" (grown); Document
#           View, ten clicks on the up arrow (top).
#   hfnav   "Body", Insert New Header, "Head", Document View, Insert New Footer, "Foot";
#           Up arrow, "U" (up); Up arrow four times, "V" (up4); a click at 300,100, "W" (clicked).
# Photographs V3-<variant>-<step>; each document is saved to docs/V3/<variant>.wn. Give variant
# names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/V3
m() { "$H/m" "$@"; }
VIEW="382 9"; NOTEVIEW="382 59"
shot() { m move 790 590; sleep 0.5; m shot "V3-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m move 790 590; sleep 0.5
  "$H/savedoc" "V3 $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name saved"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant notes 'm type Alpha' 'm key shift+alt+n; sleep 2' "m type 'First note'" 'm key alt+d; sleep 2' \
  'm type Beta' 'm key shift+alt+n; sleep 2' "m type 'Second note'" 'm key alt+d; sleep 2' \
  'm menu $VIEW $NOTEVIEW; sleep 2' 'shot notes' \
  'm click 300 96; sleep 0.5' 'm type X' 'shot clicked' \
  'm key Up' 'm type Y' 'shot up' \
  'm key alt+d; sleep 2' 'm click 60 68' 'm key Right Right Right Right Right' 'm key shift+Right' \
  'm key BackSpace; sleep 1' 'shot deleted' 'm key Return; sleep 1' 'shot confirmed' \
  'm menu $VIEW $NOTEVIEW; sleep 2' 'shot after' 'm key alt+d; sleep 2'
variant hfgrow 'm type Body' 'm key shift+alt+h; sleep 2' 'm type A' 'm key Return' 'm type B' \
  'm key Return' 'm type C' 'shot grown' 'm key alt+d; sleep 2' \
  'for _ in $(seq 1 10); do m click 621 69; sleep 0.4; done' 'shot top'
variant hfnav 'm type Body' 'm key shift+alt+h; sleep 2' 'm type Head' 'm key alt+d; sleep 2' \
  'm key shift+alt+f; sleep 2' 'm type Foot' \
  'm key Up' 'm type U' 'shot up' 'm key Up Up Up Up' 'm type V' 'shot up4' \
  'm click 300 100' 'm type W' 'shot clicked' 'm key alt+d; sleep 2'
"$H/wn" stop > /dev/null
