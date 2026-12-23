#!/bin/bash
# DD1: File ▸ Save As Default Document: what a new document takes from it, and where it is kept.
# WriteNow asks whether to replace the default document; the script answers Replace.
# Pictures DD1-<variant>-<step>; the new document made after it is saved as docs/DD1/<variant>.wn;
# <variant>.before and .after list the files on the Mac's disk around the command.
#   text       "Default text" typed, bold and 18 points; the command; New
#   cancel     the same, answered with Cancel
#   ruler      two paragraphs, the first with a changed left margin
#   setup      two columns set in Page Setup
#   styles     a new style "Mine" of 18 points; the command; New
#   where      "bravo" selected in "Alpha bravo": what New has
#   view       the invisible characters shown
#   saved      a document saved as "DD1 kept" first: its name afterwards, whether ⌘S goes to it
#   again      text, then a second default made of a document with nothing in it
#   restart    text, then the Mac started again with the disk as it is (Return answers its alert that it
#              was not shut down): WriteNow's first window
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/DD1
PY=${WRITETHEN_PYTHON:-python3}
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.5; m shot "DD1-$name-$1" > /dev/null; }
tree() { "$PY" "$H/getfile" --tree > "$OUT/$name.$1" || true; }
answer=509                                # Replace; Cancel is at 436
default() { m menu 53 9 80 267; sleep 2.5; shot "asked$1"; m click $answer 273; sleep 2.5; shot "done$1"; }
size() { m menu 293 9 320 "$1"; sleep 0.8; }
fresh() { m closeany || true; sleep 1; m key alt+n; sleep 2.5; shot new; } # New, whatever it shows
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close; m new; sleep 0.5
  for c in "$@"; do eval "$c"; sleep 0.5; done
  "$H/savedoc" "DD1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
TEXT='size 91; m key alt+b; m type "Default text"'
variant text "$TEXT" 'tree before' 'default ""' 'sleep 1; tree after' 'fresh' 'm type " more"; shot typed'
variant ruler 'm type Alpha; m key Return; m type Bravo' 'm click 118 53; sleep 0.8; m click 118 53; sleep 0.8; m drag 73 36 109 36' 'm click 300 300' 'shot before' 'default ""' fresh 'm type x; shot typed'
variant cancel "$TEXT" 'answer=436' 'default ""' 'answer=509' fresh
variant setup 'm type Alpha; m key alt+shift+u; sleep 2; m dclick 528 196; m type 2; m click 603 44; sleep 3; m key Return; sleep 1; shot before' 'default ""' fresh
variant styles 'm submenu 200 9 240 123 410 123; sleep 1; size 91; m type Mine; m pick 265 229 265 260; m key Return; sleep 1.5' 'default ""' fresh 'm type x; shot typed; m hold 200 9 DD1-styles-menu 240 123 > /dev/null'
variant where 'm type "Alpha bravo"; m key super+shift+Left' 'default ""' fresh 'm type x; shot typed'
variant view 'm type Alpha; m key alt+semicolon; sleep 1; shot before' 'default ""' fresh
variant saved 'm type Alpha; "$H/savedoc" "DD1 kept" "$OUT/kept.first" > /dev/null; m type " bravo"' 'default ""' 'm hold 53 9 DD1-saved-menu > /dev/null' fresh 'm type x; shot typed'
variant again "$TEXT" 'default ""' fresh 'm key alt+a; m key BackSpace; sleep 1; m key alt+t; size 59; shot emptied' 'default 2' 'tree after' 'm closeany; sleep 1; m key alt+n; sleep 2.5; shot new2'
RUN=$WRITETHEN_LAB/run
variant restart "$TEXT" 'default ""' 'sleep 5; "$H/wn" stop > /dev/null; mv "$RUN/run.dsk" "$RUN/dd1.dsk"; (sleep 25; m key Return) & WRITETHEN_DISK=$RUN/dd1.dsk "$H/wn" start > /dev/null; sleep 2; shot started'
"$H/wn" stop > /dev/null
