#!/bin/bash
# TH1: tables in headers, footers and notes: made there, typed in, and what the keys, the palette's tools and
# the commands do. Each variant once after a fresh boot in a new document.
#
# Made there, as "Head" and a 2 by 2 table from Format ▸ Insert Table with "one" to "three" in its cells, a new
# row with Tab and "five" in its second cell:
#   insert-head insert-foot insert-note
# PA1's text with a table ("above", "one" and "two" over two empty cells, "below"), copied and pasted into a new
# header, and then:
#   tab         a click after "one", Tab four times, which goes past the last cell, "new"
#   grow        a click after "one", Return three times, "x"
#   arrows      a click after "above", ↓ and a digit four times
#   arrowsback  ↑ and a digit three times from the end of "below"
#   right       a click after "above", → and a digit, three times
#   left        a click before "below", ← and a digit, three times
#   shift       a click before "above", Shift-↓ twice, ⌘B
#   tool1 to tool6   a click after "one" and one on that tool of the palette
#   chosen      a drag from "one" to the last cell, ⌘B
#   tool7       the same drag and that tool
#   totext      a click after "one", Format ▸ Table to Text
#   gone        ⌘A, Backspace
#   undo        a click after "one", "x", ⌘D, ⌘Z
#   undotool    tool2, then ⌘Z
#   again       a click after "one", ⌘D, View ▸ Header/Footer View, "x"
#   notein      a click after "one", ⇧⌘N and "Note"
#   center      a click after "one", ⇧⌘C
#   second      a second header, "More", then ↑ and "1", ↑ and "2"
#   totable     "a", Tab, "b" in a new header, all of it made a table
#   print       printed (TH1/print.ps)
#   gone-plain gone-main   to compare: ⌘A, Backspace in a header of "one" at the right, Return and "two" at the
#               left, and in the main text of "one" at the right, a table and "below" in the middle
#   gone-rest gone-resthead   "one" at the right, "two" in the middle and "three" at the left, in the main text
#               and in a header: from before "two" to the end, Backspace
#   gone-last gone-lastcut gone-lastword   the same lines: from before "three" to the end, Backspace; ⌘X; and
#               Backspace five times instead
# The same in a new note:
#   tab-note grow-note tool2-note print-note
# Logged (docs/TH1/<v>.log), photographed before going back to the text (TH1-<v>-1) and after (TH1-<v>), and
# saved (<v>.wn). Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/TH1
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; (unset M_LOG; m shot "TH1-$name$1" > /dev/null); }
mkdir -p "$OUT"
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.6; done
  step -1
  m key alt+d; sleep 1.5
  unset M_LOG
  step ''
  "$H/savedoc" "TH1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  case $name in print*) "$H/printps" "TH1 $name.ps" "$OUT/$name.ps" > /dev/null || echo "$name: not printed";; esac
  echo "$name done"
}
MADE='m key alt+shift+t; sleep 1.5; m dclick 368 331; m type 2; m key Tab; m type 2; m key Return; sleep 1.5'
END='m click 300 560; sleep 0.8'
HEAD="$END; m key alt+shift+h; sleep 1.5"
FOOT="$END; m key alt+shift+f; sleep 1.5"
NOTE="$END; m key alt+shift+n; sleep 1.5"
TABLE="m type above; m key Return; $MADE; m type one; m key Tab; sleep 0.3; m type two; m click 300 500; m type below"
COPY='m key alt+a; sleep 0.5; m key alt+c; sleep 1'
PASTE='m key alt+v; sleep 1.5'
FILL='m type one; m key Tab; m type two; m key Tab; m type three; m key Tab; m key Tab; m key Tab; m type five'
for v in head foot note; do
  case $v in head) at=$HEAD;; foot) at=$FOOT;; note) at=$NOTE;; esac
  variant insert-$v 'm type Alpha' "$at" 'm type Head' "$MADE" "$FILL"
done
IN='m click 150 140; sleep 0.8'
head() { local v=$1; shift; variant "$v" "$TABLE" "$COPY" "$HEAD" "$PASTE" "$@"; }
note() { local v=$1; shift; variant "$v" "$TABLE" "$COPY" "$NOTE" "$PASTE" "$@"; }
tool() { echo "m click 471 $((89 + 26 * ($1 - 1))); sleep 1.5"; }
TABS='m key Tab; sleep 0.3; m key Tab; sleep 0.3; m key Tab; sleep 0.3; m key Tab; sleep 0.5; m type new'
GROW='m key Return; m key Return; m key Return; m type x'
keys() { local k=$1 n; shift; for n in "$@"; do printf 'm key %s; sleep 0.4; m type %s; sleep 0.4; ' "$k" "$n"; done; }
head tab "$IN" "$TABS"
head grow "$IN" "$GROW"
head arrows 'm click 160 120' "$(keys Down 1 2 3 4)"
head arrowsback "$(keys Up 1 2 3)"
head right 'm click 160 120' "$(keys Right 1 2 3)"
head left 'm click 60 178' "$(keys Left 1 2 3)"
head shift 'm click 60 120' 'm key shift+Down; m key shift+Down; sleep 0.5' 'm key alt+b'
for i in 1 2 3 4 5 6; do head "tool$i" "$IN" "$(tool $i)"; done
CHOOSE='m drag 100 140 350 160; sleep 0.8'
head chosen "$CHOOSE" 'm key alt+b'
head tool7 "$CHOOSE" "$(tool 7)"
head totext "$IN" 'm menu 139 9 170 107; sleep 1'
head gone 'm key alt+a; sleep 0.5' 'm key BackSpace; sleep 1'
variant gone-plain 'm type Alpha' "$HEAD" 'm type one' 'm key alt+shift+r' 'm key Right; m key Return; m type two' 'm key alt+shift+l' \
  'm key alt+a; sleep 0.5' 'm key BackSpace; sleep 1'
variant gone-main 'm type one' 'm key alt+shift+r' "m key Right; m key Return; $MADE; m type cell; m click 300 500" 'm type below' \
  'm key alt+shift+c' 'm key alt+a; sleep 0.5' 'm key BackSpace; sleep 1'
LINES='m type one; m key alt+shift+r; m key Right; m key Return; m type two; m key alt+shift+c; m key Right; m key Return; m type three; m key alt+shift+l; m key Right'
REST='m key Up; sleep 0.3; m key alt+Left; sleep 0.3; m key shift+alt+Down; sleep 0.5; step -2; m key BackSpace; sleep 1; m type "#"'
variant gone-rest "$LINES" "$REST"
variant gone-resthead 'm type Alpha' "$HEAD" "$LINES" "$REST"
LAST='m key alt+Left; sleep 0.3; m key shift+alt+Down; sleep 0.5; step -2'
variant gone-last "$LINES" "$LAST" 'm key BackSpace; sleep 1; m type "#"'
variant gone-lastcut "$LINES" "$LAST" 'm key alt+x; sleep 1; m type "#"'
variant gone-lastword "$LINES" 'for i in 1 2 3 4 5; do m key BackSpace; sleep 0.2; done; m type "#"'
head undo "$IN" 'm type x; sleep 0.5' 'm key alt+d; sleep 1.5' 'm key alt+z; sleep 1'
head undotool "$IN" "$(tool 2)" 'm key alt+z; sleep 1'
head again "$IN" 'm key alt+d; sleep 1.5' 'm menu 382 9 382 43; sleep 1.5' 'm type x'
head notein "$IN" 'm key alt+shift+n; sleep 1.5' 'm type Note'
head center "$IN" 'm key alt+shift+c'
head second 'm key alt+d; sleep 1.5' "$HEAD" 'm type More' "$(keys Up 1 2)"
variant totable 'm type Alpha' "$HEAD" 'm type a; m key Tab; m type b' 'm key alt+a; sleep 0.5; m key alt+shift+t; sleep 1.5; m key Return; sleep 1.5'
head print 'sleep 0.1'
IN='m click 150 78; sleep 0.8'
note tab-note "$IN" "$TABS"
note grow-note "$IN" "$GROW"
note tool2-note "$IN" "$(tool 2)"
note print-note 'sleep 0.1'
"$H/wn" stop > /dev/null
