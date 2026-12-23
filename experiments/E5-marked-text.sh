#!/bin/bash
# E5: text with footnote references and header markers typed over, cut, copied, pasted and
# undone: does the alert of V3 ("This operation will delete a header, footer, or footnote
# marker.") come for them too, does the note go along, and does Undo bring it back? In a new
# document after a fresh boot: "Alpha", Insert New Footnote (⇧⌘N), "Note one", Document View
# (⌘D), " bravo", Return, "Charlie". Each variant logged (docs/E5/<v>.log), photographed after
# its steps (E5-<v>-<step>) and saved (<v>.wn). Return after a step answers an alert, or, when
# none came, makes a paragraph.
#   typeover   Select All, "x" typed; Return
#   retover    Select All, Return; Return
#   cut        Select All, Cut; Return; Paste; Footnote View
#   undocut    Select All, Cut; Return; Undo; Footnote View
#   cutundo    Select All, Cut, Undo; Footnote View (Cut turned out not to ask, so undocut's
#              Return made a paragraph, and its Undo took that back)
#   undodel    the reference selected (from before "Alpha", Right five times, ⇧Right), Delete;
#              Return; the Edit menu; Undo; Footnote View
#   copy       Select All, Copy, a click below the text, Paste; Footnote View
#   copysteps  the same, photographed after Copy, the click and Paste
#   pasteover  Select All, Copy, Paste over the selection; Return
#   undonote   after the document, the Edit menu; Undo
#   pastehead  another document: "Body", Insert New Header (⇧⌘H), "Head", Document View;
#              Select All, Copy, a click below, Paste; Header/Footer View
#   cellnote   another: Insert Table (⇧⌘T) as it comes, "a" typed in its first cell, Insert New
#              Footnote; Document View
#   cellbreak  another: Insert Table, "a" typed, Page Break (⇧⌘B)
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/E5
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.5; m shot "E5-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close; m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  shot end
  "$H/savedoc" "E5 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
NOTE='m key shift+alt+n; sleep 2'
BACK='m key alt+d; sleep 2'
DOC="m type Alpha; $NOTE; m type 'Note one'; $BACK; m type ' bravo'; m key Return; m type Charlie"
NOTES='m menu 382 9 382 59; sleep 2'
HEADERS='m menu 382 9 382 43; sleep 2'
ASK='sleep 1; shot asked; m key Return; sleep 1; shot answered'
MENU='m hold 97 9 "E5-$name-menu" > /dev/null'
BELOW='m click 300 500'
variant typeover "$DOC" 'm key alt+a' 'm type x' "$ASK"
variant retover "$DOC" 'm key alt+a' 'm key Return' "$ASK"
variant cut "$DOC" 'm key alt+a' 'm key alt+x' "$ASK" 'm key alt+v' 'sleep 1' 'shot pasted' "$NOTES" 'shot notes' "$BACK"
variant undocut "$DOC" 'm key alt+a' 'm key alt+x' "$ASK" 'm key alt+z' 'sleep 1' 'shot undone' "$NOTES" 'shot notes' "$BACK"
variant cutundo "$DOC" 'm key alt+a' 'm key alt+x' 'sleep 1' 'm key alt+z' 'sleep 1' 'shot undone' "$NOTES" 'shot notes' "$BACK"
variant undodel "$DOC" 'm click 60 68' 'm key Right Right Right Right Right' 'm key shift+Right' \
  'm key BackSpace' "$ASK" "$MENU" 'm key alt+z' 'sleep 1' 'shot undone' "$NOTES" 'shot notes' "$BACK"
variant copy "$DOC" 'm key alt+a' 'm key alt+c' "$BELOW" 'm key alt+v' 'sleep 1' 'shot pasted' "$NOTES" 'shot notes' "$BACK"
variant copysteps "$DOC" 'm key alt+a' 'm key alt+c' 'sleep 1' 'shot copied' "$BELOW" 'sleep 1' 'shot clicked' 'm key alt+v' 'sleep 2' 'shot pasted'
variant pasteover "$DOC" 'm key alt+a' 'm key alt+c' 'm key alt+v' "$ASK"
variant undonote "$DOC" "$MENU" 'm key alt+z' 'sleep 1'
variant pastehead 'm type Body' 'm key shift+alt+h; sleep 2' 'm type Head' "$BACK" 'm key alt+a' 'm key alt+c' \
  "$BELOW" 'm key alt+v' 'sleep 1' 'shot pasted' "$HEADERS" 'shot headers' "$BACK"
variant cellnote 'm key alt+shift+t; sleep 1.5; m key Return; sleep 2' 'm type a' "$NOTE" 'shot inserted' "$BACK"
variant cellbreak 'm key alt+shift+t; sleep 1.5; m key Return; sleep 2' 'm type a' 'm key alt+shift+b' 'sleep 1'
"$H/wn" stop > /dev/null
