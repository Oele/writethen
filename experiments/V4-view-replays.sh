#!/bin/bash
# V4: headers, footers and footnotes made and edited in WriteNow, with the actions logged for
# the core's replay tests (docs/V4/<variant>.log) and each document saved (<variant>.wn).
# In a new document each time:
#   note1      "Alpha", Insert New Footnote (⇧⌘N), "One note", Document View (⌘D), " end"
#   notes2up   "Alpha", ⇧⌘N, "First", ⌘D, "Beta", ⇧⌘N, "Second", ↑, "X", ⌘D
#   notesclick "Alpha", ⇧⌘N, "First", ⌘D, "Beta", ⇧⌘N, "Second", ⌘D, View ▸ Footnote View,
#              a click at 300,69 and "Y", a click at 300,96 and "Z", ⌘D
#   header     "Body", Insert New Header (⇧⌘H), "Head", ⌘D, " more"
#   hfgrow     "Body", ⇧⌘H, "A", Return, "B", Return, "C", ⌘D
#   hfnav      "Body", ⇧⌘H, "Head", ⌘D, Insert New Footer (⇧⌘F), "Foot", ↑, "U", ↑ four
#              times, "V", a click at 300,100 and "W", ⌘D
#   delref     "Alpha", ⇧⌘N, "One", ⌘D, "Beta", ⇧⌘N, "Two", ⌘D, a click at the line's start,
#              → five times, ⇧→, Delete, Return (the alert's OK)
#   delcancel  the same, but ⌘. (the alert's Cancel) instead of Return
#   hfdelete   "Body", ⇧⌘H, "Head", ⌘D, Select All (⌘A), Delete, Return
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/V4
m() { "$H/m" "$@"; }
VIEW="382 9"; NOTEVIEW="382 59"
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5
  "$H/savedoc" "V4 $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name saved"
}
NOTE='m key shift+alt+n; sleep 2'
HEADER='m key shift+alt+h; sleep 2'
FOOTER='m key shift+alt+f; sleep 2'
DOC='m key alt+d; sleep 2'
TWO=("m type Alpha" "$NOTE" "m type One" "$DOC" "m type Beta" "$NOTE" "m type Two" "$DOC"
  "m click 60 68" "m key Right Right Right Right Right" "m key shift+Right" "m key BackSpace; sleep 1")

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant note1 'm type Alpha' "$NOTE" "m type 'One note'" "$DOC" "m type ' end'"
variant notes2up 'm type Alpha' "$NOTE" 'm type First' "$DOC" 'm type Beta' "$NOTE" 'm type Second' \
  'm key Up' 'm type X' "$DOC"
variant notesclick 'm type Alpha' "$NOTE" 'm type First' "$DOC" 'm type Beta' "$NOTE" 'm type Second' \
  "$DOC" 'm menu $VIEW $NOTEVIEW; sleep 2' 'm click 300 69' 'm type Y' 'm click 300 96' 'm type Z' "$DOC"
variant header 'm type Body' "$HEADER" 'm type Head' "$DOC" "m type ' more'"
variant hfgrow 'm type Body' "$HEADER" 'm type A' 'm key Return' 'm type B' 'm key Return' 'm type C' "$DOC"
variant hfnav 'm type Body' "$HEADER" 'm type Head' "$DOC" "$FOOTER" 'm type Foot' 'm key Up' 'm type U' \
  'm key Up Up Up Up' 'm type V' 'm click 300 100' 'm type W' "$DOC"
variant delref "${TWO[@]}" 'm key Return; sleep 1'
variant delcancel "${TWO[@]}" 'm key alt+period; sleep 1'
variant hfdelete 'm type Body' "$HEADER" 'm type Head' "$DOC" 'm key alt+a' 'm key BackSpace; sleep 1' \
  'm key Return; sleep 1'
"$H/wn" stop > /dev/null
