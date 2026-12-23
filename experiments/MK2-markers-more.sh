#!/bin/bash
# MK2: what MK1 left open. Each variant once, in a new document, logged (docs/MK2/<v>.log),
# photographed with markers hidden (MK2-<v>-hidden) and, after ⌘Y, shown (MK2-<v>-shown),
# and saved:
#   pbmarker    "Alpha", Page Break, "Bravo", then ⌘↑ to the text's start (back to page 1):
#               does the break show an icon at the end of "Alpha"?
#   cbmarker    the same with Column Break
#   keep3       "One", "Two", "Three" as three paragraphs; ↑ into "Two", Keep on Same Page
#               (⇧⌘K), → to end the selection (which paragraphs carry the keep, in which
#               blocks?)
#   keepall     the same three, Select All, Keep on Same Page, →
#   headerpage  Insert New Header, "Page " and Insert Page # in it (Header/Footer View shots:
#               MK2-headerpage-hfhidden, -hfshown), then Document View with markers shown and
#               hidden (the header on the page: icon or number?)
#   invisibles  "Alpha", Tab, "bravo", two spaces, Return, "charlie"; View ▸ Show Invisibles
#               (⌘;) instead of ⌘Y (MK2-invisibles-shown), and the View menu held open
#               (MK2-invisibles-menu)
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/MK2
m() { "$H/m" "$@"; }
view() { m key "$1"; sleep 1.5; }
format() { m menu 135 9 180 "$1"; sleep 0.8; }
shot() { m move 790 590; sleep 0.5; m shot "MK2-$name-$1" > /dev/null; }
ONLY=" $* "
TOGGLE=alt+y
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.4; done
  shot hidden
  m key "$TOGGLE"; sleep 1
  shot shown
  unset M_LOG
  "$H/savedoc" "MK2 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  m key "$TOGGLE"; sleep 0.5
  m closeany > /dev/null 2>&1 || true
  echo "$name done"
}
THREE="m type One; m key Return; m type Two; m key Return; m type Three"
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant pbmarker "m type Alpha" "m key alt+shift+b" "m type Bravo" "m key alt+Up; sleep 1"
variant cbmarker "m type Alpha" "format 251" "m type Bravo" "m key alt+Up; sleep 1"
variant keep3 "$THREE" "m key Up" "m key alt+shift+k" "m key Right"
variant keepall "$THREE" "m key alt+a" "m key alt+shift+k" "m key Right"
variant headerpage "m type Alpha" "view alt+shift+h" "m type 'Page '" "format 139" "shot hfhidden" \
  "m key alt+y; sleep 1" "shot hfshown" "m key alt+y; sleep 1" "view alt+d"
TOGGLE=alt+semicolon
variant invisibles "m type Alpha" "m key Tab" "m type bravo" "m type '  '" "m key Return" "m type charlie"
if [[ "$ONLY" == "  " || "$ONLY" == *" invisibles "* ]]; then
  m new; m key alt+semicolon; sleep 0.5; m hold 382 9 MK2-invisibles-menu > /dev/null; m key alt+semicolon; sleep 0.5
  m closeany > /dev/null 2>&1 || true
fi
"$H/wn" stop > /dev/null
