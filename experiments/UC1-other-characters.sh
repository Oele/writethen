#!/bin/bash
# UC1: what WriteNow does with a document of WriteThen's that has characters Mac OS Roman lacks: a question
# mark each in the text, and beside it a record of what they are (spec/file-format.md, "The characters Mac OS
# Roman lacks"). The documents (the lab's sources/UC1, made with "UC1-other-characters.sh files"):
#   ours    such characters in the main text, a table's cell, a header, a footnote and a style's name; the
#           record is a block before the root that nothing points at
#   after   the same, with the record after the last block, where WriteNow's own files have zeros or
#           what was in memory
#   older   the first one as WriteNow 2.2, the record in a block at the end
#   letter  a letter for merging, with such characters of its own, that includes "ours" twice; and data
# Each variant starts from a fresh boot, with the documents beside WriteNow on Macintosh HD. The file as it
# is on the disk at some moment goes to docs/UC1/<variant>.<moment>, the pictures are UC1-<variant>-<moment>;
# -there is an Open dialog that lists the file or not.
#   look      ours is opened and closed
#   edit      " Tail" is typed at its end, saved with Command-S, closed
#   start     the same with "Head " in its first line
#   header    the same with "Band " typed in Header/Footer View
#   thrice    typed and saved three times, at the end, in the first line and at the end
#   again     typed and saved, closed, opened, typed in the first line and saved
#   saveas    typed at the end, Save As under another name
#   compact   typed at the end, closed, saved with the Compact box checked
#   revert    typed at the end and saved, Revert to Backup, closed
#   font      all of the text made Times and saved
#   afterlook afteredit   look and edit with the record after the last block
#   olderlook the WriteNow 2.2 document opened and closed, Don't Save
#   insert    ours put into "Alpha bravo" with Insert Document/Graphic…, saved
#   merge     the letter merged into a new document, saved
# A variant with a 2 after it is the same once more. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/UC1
SRC=$LAB/sources/UC1
m() { "$H/m" "$@"; }
look() { "$PY" "$H/look" "$@"; }

files() {
  local bin=$HERE/target/release/examples
  (cd "$HERE/core" && cargo build -q --release --example wnreplay --example wnrewrite)
  mkdir -p "$SRC"
  printf '%s\t%s\n' type 'Naar Łódź → Kraków, 12 € 😀' key Return type 'Second line Ω≠ω, a note' \
    key shift+alt+n type 'łapka 👨‍👩‍👧 żółw' key alt+d key Return type 'Third ? line' key shift+alt+h \
    type 'Kop ← ş' key alt+d key alt+Down key Return key shift+alt+y type 'Kop → Ж' key Return type 'Styled' \
    key Return key alt+shift+t dclick '368 331' type 2 key Tab type 2 key Return type 'Cell → one' \
    key Tab type Ş click '300 560' key alt+Down type 'The end, → and a full line of text' > "$SRC/ours.log"
  "$bin/wnreplay" "$SRC/ours.log" "$SRC/ours"
  "$bin/wnrewrite" --older "$SRC/ours" "$SRC/older"
  printf '«DATA data»Dear «Name», łódź → here\n«INCLUDE extra»B\n«INCLUDE extra»C' > "$SRC/letter.txt"
  "$bin/wnrewrite" "$SRC/letter.txt" "$SRC/letter"
  printf 'Name\nŞule\nAnn' > "$SRC/data.txt"
  "$bin/wnrewrite" "$SRC/data.txt" "$SRC/data"
  # The record behind the last block: the root and what says where it is move up.
  "$PY" - "$SRC/ours" "$SRC/after" <<'P'
import struct, sys
d = bytearray(open(sys.argv[1], 'rb').read())
long = lambda at: struct.unpack('>I', d[at:at + 4])[0]
root = long(0x14); end = root + long(root); record = d.index(b'WriteThenUnicode') - 16
size = root - record
moved = d[root:end] + d[record:root]
def put(at, n): moved[at:at + 4] = struct.pack('>I', n)
put(4, record)
for at in (0x1ca, 0x1ce, 0x1d2): put(16 + at, end - size)
d[record:end] = moved
d[0x14:0x18] = struct.pack('>I', record)
open(sys.argv[2], 'wb').write(d)
P
}

keep() { "$PY" "$H/getfile" "WriteNow 4.0 Folder:${2:-extra}" "$OUT/$name.$1" > /dev/null || echo "$name: no ${2:-extra} at $1"; }
shot() { m move 790 590; sleep 0.5; m shot "UC1-$name-$1" > /dev/null; }
open() { # open [NAME]: with File > Open, whose dialog shows WriteNow's own folder after a fresh boot
  m key alt+o; look wait-dark 236 170 237 300 100 15; sleep 1
  m type "${1:-extra}"; sleep 0.8; m key Return; look wait-light 236 170 237 300 90 20; sleep 2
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
  cp "$SRC/letter" "$SRC/data" "$dir/"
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
variant header ours open 'm click 110 121; m menu 382 9 382 43; sleep 2; shot view' 'm type "Band "; sleep 0.5; shot typed' save 'keep saved' shut
variant thrice ours open "$TAIL" save 'keep saved' "$HEAD" save 'keep saved2' 'end; m type more; sleep 0.5' save 'keep saved3' shut
variant again ours open "$TAIL" save shut open "$HEAD" save 'keep saved' shut
variant saveas ours open "$TAIL" '"$H/savedoc" "UC1 other" "$OUT/$name.saved" > /dev/null' 'keep old' 'm key alt+w; sleep 3; "$PY" "$H/getfile" "UC1 other" "$OUT/$name.closed" > /dev/null'
variant compact ours open "$TAIL" 'm key alt+w; sleep 2; m click 507 256; sleep 0.5; shot asked; m key Return; sleep 4' 'keep closed' there
variant revert ours open "$TAIL" save 'keep saved' 'm menu 53 9 80 139; sleep 2; shot reverted' shut
variant font ours open 'm key alt+a; sleep 0.5; m menu 252 9 290 155; sleep 1.5; shot times' save 'keep saved' shut
variant afterlook after 'open; shot open' shut
variant afteredit after open "$TAIL" save 'keep saved' shut
variant olderlook older 'open; shot open' 'm closeany; sleep 2' 'keep closed' 'keep new "extra (WN4)"' there
variant insert ours 'm new; m type "Alpha bravo"; sleep 0.5; m menu 53 9 80 59; look wait-dark 236 170 237 300 100 15; sleep 1; m type extra; sleep 0.8; m key Return; look wait-light 236 170 237 300 90 20; sleep 2; shot inserted' '"$H/savedoc" "UC1 insert" "$OUT/$name.saved" > /dev/null' 'keep closed'
variant merge ours 'open letter' 'm menu 53 9 80 219; sleep 1.5; m click 478 262; sleep 6; shot merged' '"$H/savedoc" "UC1 merge" "$OUT/$name.saved" > /dev/null' 'keep closed' there
"$H/wn" stop > /dev/null
