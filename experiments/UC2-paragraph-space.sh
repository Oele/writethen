#!/bin/bash
# UC2: what WriteNow does with a document of WriteThen's that has space between paragraphs, which WriteNow does
# not have: it shows the text without, and beside it there is a record of the space (spec/file-format.md, "The
# space between paragraphs"). The documents (the lab's sources/UC2, made with "UC2-paragraph-space.sh files"):
#   ours    such space in the main text, around a table and in its cells, in a header, a footnote and a style;
#           and a few characters that Mac OS Roman lacks, so that the file has both records, one behind the other
#   older   the same as WriteNow 2.2, the records in blocks at the end
# Each variant starts from a fresh boot, with the documents beside WriteNow on Macintosh HD. The file as it
# is on the disk at some moment goes to docs/UC2/<variant>.<moment>, the pictures are UC2-<variant>-<moment>;
# -there is an Open dialog that lists the file or not.
#   look      ours is opened and closed
#   edit      " Tail" is typed at its end, saved with Command-S, closed
#   start     the same with "Head " in its first line
#   middle    the same with Return and "New" after the first word of the second line
#   gone      the same with the second line and the one after it taken out
#   cell      the same with "Cel " typed in the table's first cell
#   header    the same with "Band " typed in Header/Footer View
#   thrice    typed and saved three times, at the end, in the first line and at the end
#   again     typed and saved, closed, opened, typed in the first line and saved
#   saveas    typed at the end, Save As under another name
#   compact   typed at the end, closed, saved with the Compact box checked
#   revert    typed at the end and saved, Revert to Backup, closed
#   font      all of the text made Times and saved
#   centre    all of the text centred with Shift-Command-C and saved: new rulers
#   olderlook the WriteNow 2.2 document opened and closed, Don't Save
#   insert    ours put into "Alpha bravo" with Insert Document/Graphic…, saved
# A variant with a 2 after it is the same once more. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/UC2
SRC=$LAB/sources/UC2
m() { "$H/m" "$@"; }
look() { "$PY" "$H/look" "$@"; }

files() {
  local bin=$HERE/target/release/examples
  (cd "$HERE/core" && cargo build -q --release --example wnreplay --example wnrewrite)
  mkdir -p "$SRC"
  printf '%s\t%s\n' room '0 10' type 'Alpha Łódź' key Return type 'Bravo two of the lines' key Return \
    room '6 0' type same key Return room '0 10' type same key Return room '12 0' key Return \
    room '0 8 none' type 'Charlie, a note' key shift+alt+n room '3 5' type 'Note text' key alt+d \
    key Return type 'Delta with none' key Return room '0 0' type 'Echo without' key shift+alt+h room '2 4' \
    type Kop key alt+d key alt+Down key Return newstyle Spaced room '4 14' key Return type Styled key Return \
    type 'Styled too' key Return type 'Styled three' key alt+shift+t dclick '368 331' type 2 key Tab type 2 \
    key Return room '1 2' type 'Cell one' key Tab type 'Cell two' key Down key Down key Down type x key BackSpace key shift+Up \
    room '5 9' key alt+Down room '8 0' type 'The end, a full line of text' > "$SRC/ours.log"
  "$bin/wnreplay" "$SRC/ours.log" "$SRC/ours"
  "$bin/wnrewrite" --older "$SRC/ours" "$SRC/older"
}

keep() { "$PY" "$H/getfile" "WriteNow 4.0 Folder:${2:-extra}" "$OUT/$name.$1" > /dev/null || echo "$name: no ${2:-extra} at $1"; }
shot() { m move 790 590; sleep 0.5; m shot "UC2-$name-$1" > /dev/null; }
open() { # with File > Open, whose dialog shows WriteNow's own folder after a fresh boot
  m key alt+o; look wait-dark 236 170 237 300 100 15; sleep 1
  m type extra; sleep 0.8; m key Return; look wait-light 236 170 237 300 90 20; sleep 2
}
there() { sleep 1; m key alt+o; look wait-dark 236 170 237 300 100 15; sleep 1; m type extra; sleep 0.8; shot there; m key alt+period; sleep 1; }
save() { m key alt+s; sleep 3; }
end() { m key alt+Down; sleep 0.5; m key alt+Down; sleep 0.8; }
start() { m key alt+Up; sleep 0.8; }
shut() { m key alt+w; sleep 3; keep closed; there; }

ONLY=" $* "
variant() { # variant NAME DOCUMENT COMMAND...
  local n
  for n in "$1" "${1}2"; do
    if [ "$ONLY" = "  " ] || [[ "$ONLY" == *" $n "* ]]; then name=$n; run "${@:2}"; fi
  done
}
run() {
  local doc=$1 c dir=$LAB/run/files; shift
  "$H/wn" stop > /dev/null
  rm -rf "$dir"; mkdir -p "$dir/.finf"
  cp "$SRC/$doc" "$dir/extra"
  if [ "$doc" = older ]; then printf 'nX^dnX^n' > "$dir/.finf/extra"; fi
  "$PY" "$H/disk" "$LAB/run/own.dsk" "$dir"
  WRITETHEN_DISK=$LAB/run/own.dsk "$H/wn" start > /dev/null
  m close
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  echo "$name done"
}
if [ "${1:-}" = files ]; then files; exit; fi
mkdir -p "$OUT"
TAIL='end; m type " Tail"; sleep 0.5'
HEAD='start; m type "Head "; sleep 0.5'
variant look ours 'open; shot open' shut
variant edit ours open "$TAIL" save 'shot saved; keep saved' shut
variant start ours open "$HEAD" save 'keep saved' shut
variant middle ours open start 'm key Down; m key super+Right; m key Return; m type New; sleep 0.5; shot typed' save 'keep saved' shut
variant gone ours open start 'm key Down; m key shift+Down; m key shift+Down; m key BackSpace; sleep 0.5; shot typed' save 'keep saved' shut
variant cell ours open end 'm key Up; m key Up; m type "Cel "; sleep 0.5; shot typed' save 'keep saved' shut
variant header ours open 'm click 110 121; m menu 382 9 382 43; sleep 2; shot view' 'm type "Band "; sleep 0.5; shot typed' save 'keep saved' shut
variant thrice ours open "$TAIL" save 'keep saved' "$HEAD" save 'keep saved2' 'end; m type more; sleep 0.5' save 'keep saved3' shut
variant again ours open "$TAIL" save shut open "$HEAD" save 'keep saved' shut
variant saveas ours open "$TAIL" '"$H/savedoc" "UC2 other" "$OUT/$name.saved" > /dev/null' 'keep old' 'm key alt+w; sleep 3; "$PY" "$H/getfile" "UC2 other" "$OUT/$name.closed" > /dev/null'
variant compact ours open "$TAIL" 'm key alt+w; sleep 2; m click 507 256; sleep 0.5; shot asked; m key Return; sleep 4' 'keep closed' there
variant revert ours open "$TAIL" save 'keep saved' 'm menu 53 9 80 139; sleep 2; shot reverted' shut
variant font ours open 'm key alt+a; sleep 0.5; m menu 252 9 290 155; sleep 1.5; shot times' save 'keep saved' shut
variant centre ours open 'm key alt+a; sleep 0.5; m key shift+alt+c; sleep 1.5; shot centred' save 'keep saved' shut
variant olderlook older 'open; shot open' 'm closeany; sleep 2' 'keep closed' 'keep new "extra (WN4)"' there
variant insert ours 'm new; m type "Alpha bravo"; sleep 0.5; m menu 53 9 80 59; look wait-dark 236 170 237 300 100 15; sleep 1; m type extra; sleep 0.8; m key Return; look wait-light 236 170 237 300 90 20; sleep 2; shot inserted' '"$H/savedoc" "UC2 insert" "$OUT/$name.saved" > /dev/null' 'keep closed'
"$H/wn" stop > /dev/null
