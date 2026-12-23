#!/bin/bash
# MK3: View ▸ Show Invisibles (⌘;) and a header on the page with Show Markers. Each variant
# once, in a new document, logged (docs/MK3/<v>.log), photographed with the setting off
# (MK3-<v>-off) and on (MK3-<v>-on), and saved:
#   tab        "A", Tab, "b" (the tab spans from after "A" to the stop at 1.5 inches)
#   lines      "a b", Return, Return, "c" (an empty paragraph, the text's end after "c")
#   big        Geneva 36 (Size menu, the item at y 123): "a b", Tab, "c", Return, "d"
#   both       "A", Tab, "b", Insert New Header, Document View, " c": Show Invisibles and then
#              Show Markers on (MK3-both-on2)
#   headerdoc  Insert New Header, "Page " and Insert Page #, Document View, Home (to the page's
#              top); Show Markers instead of Show Invisibles
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/MK3
m() { "$H/m" "$@"; }
view() { m key "$1"; sleep 1.5; }
format() { m menu 135 9 180 "$1"; sleep 0.8; }
shot() { m move 790 590; sleep 0.5; m shot "MK3-$name-$1" > /dev/null; }
ONLY=" $* "
TOGGLE=alt+semicolon
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.4; done
  shot off
  m key "$TOGGLE"; sleep 1
  shot on
  if [ "$name" = both ]; then m key alt+y; sleep 1; shot on2; fi
  unset M_LOG
  "$H/savedoc" "MK3 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  m key "$TOGGLE"; sleep 0.5
  if [ "$name" = both ]; then m key alt+y; sleep 0.5; fi
  m closeany > /dev/null 2>&1 || true
  echo "$name done"
}
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant tab "m type A" "m key Tab" "m type b"
variant lines "m type 'a b'" "m key Return" "m key Return" "m type c"
variant big "m menu 293 9 320 123" "m type 'a b'" "m key Tab" "m type c" "m key Return" "m type d"
variant both "m type A" "m key Tab" "m type b" "view alt+shift+h" "view alt+d" "m type ' c'"
TOGGLE=alt+y
variant headerdoc "view alt+shift+h" "m type 'Page '" "format 139" "view alt+d" "m key Home; sleep 1"
"$H/wn" stop > /dev/null
