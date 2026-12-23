#!/bin/bash
# MK1: Show Markers (View, ⌘Y) and the Format menu's inserts. Each variant once, in a new
# document: its actions logged (docs/MK1/<v>.log), the window photographed with markers
# hidden (MK1-<v>-hidden) and, after ⌘Y, shown (MK1-<v>-shown), then a "#" typed with markers
# shown (where does the insertion point stand?) and the document saved:
#   tabret      "Alpha", Tab, "bravo", Return, "charlie" (do tabs or returns show?); the View
#               menu photographed with markers shown (MK1-viewmenu)
#   pagebreak   "Alpha", Page Break (⇧⌘B), "Bravo"
#   pbmid       "Alpha bravo.", the insertion point moved before "bravo.", Page Break
#   colbreak    "Alpha", Format ▸ Column Break, "Bravo"
#   pagenum     "Page ", Format ▸ Insert Page #, " end"
#   softhyphen  "Alpha bra", Insert Soft Hyphen (⌘-), "vo charlie"
#   datefixed   "On ", Insert Date/Time… (photographed: MK1-datetime), OK with Date, Fixed Text
#   datemarker  the same with Updating Marker
#   timemarker  the same with Time and Updating Marker
#   keep        "Alpha bravo.", Keep on Same Page (⇧⌘K)
#   headfoot    "Alpha", Insert New Header "Head", Document View, " bravo", Insert New Footer
#               "Foot", Document View, " charlie"
#   footnote    "Alpha", Insert New Footnote "Note", Document View, " bravo"
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/MK1
m() { "$H/m" "$@"; }
view() { m key "$1"; sleep 1.5; }
format() { m menu 135 9 180 "$1"; sleep 0.8; }
# The Date/Time dialog's radio buttons: Date 363,186, Time 363,203, Fixed Text 363,227,
# Updating Marker 363,244; OK 465,278.
datetime() { format 155; sleep 1; m shot MK1-datetime > /dev/null; for c in "$@"; do m click 363 "$c"; sleep 0.3; done; m key Return; sleep 1; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.4; done
  m move 790 590; sleep 0.5; m shot "MK1-$name-hidden" > /dev/null
  m key alt+y; sleep 1
  m move 790 590; sleep 0.5; m shot "MK1-$name-shown" > /dev/null
  m type '#'; sleep 0.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "MK1-$name-typed" > /dev/null
  "$H/savedoc" "MK1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  m key alt+y; sleep 0.5
  m closeany > /dev/null 2>&1 || true
  echo "$name done"
}
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant tabret "m type Alpha" "m key Tab" "m type bravo" "m key Return" "m type charlie"
if [[ "$ONLY" == "  " || "$ONLY" == *" tabret "* ]]; then
  m new; m key alt+y; sleep 0.5; m hold 363 9 MK1-viewmenu; m key alt+y; sleep 0.5; m closeany > /dev/null 2>&1 || true
fi
variant pagebreak "m type Alpha" "m key alt+shift+b" "m type Bravo"
variant pbmid "m type 'Alpha bravo.'" "m key Left Left Left Left Left Left" "m key alt+shift+b"
variant colbreak "m type Alpha" "format 251" "m type Bravo"
variant pagenum "m type 'Page '" "format 139" "m type ' end'"
variant softhyphen "m type 'Alpha bra'" "m key alt+minus" "m type 'vo charlie'"
variant datefixed "m type 'On '" "datetime"
variant datemarker "m type 'On '" "datetime 244"
variant timemarker "m type 'On '" "datetime 203 244"
variant keep "m type 'Alpha bravo.'" "m key alt+shift+k"
variant headfoot "m type Alpha" "view alt+shift+h" "m type Head" "view alt+d" "m type ' bravo'" \
  "view alt+shift+f" "m type Foot" "view alt+d" "m type ' charlie'"
variant footnote "m type Alpha" "view alt+shift+n" "m type Note" "view alt+d" "m type ' bravo'"
"$H/wn" stop > /dev/null
