#!/bin/bash
# MW3: how WriteNow recognises a MacWrite document, what it calls it, and what Save, Close, Insert
# Document/Graphic… and Import Styles… do with it. The files are MW2's (experiments/mw-files.py), on a
# second disk (harness/mkdisk), of type WORD and creator MACA where nothing else is said.
#   creator     bare, of creator ttxt; pain   bare, of type PAIN; text   bare, of type TEXT
#   nonsense    a plain text of type WORD and creator MACA
#   cut         long, cut off in the middle; ends   bare, whose last paragraph's entry leads past the end
#   name        bare, called "letter"
#   save        the name again; the File menu held open (MW3-save-menu), then ⌘S (MW3-save-dialog)
#   close       ⌘W at once (MW3-close-asked)
#   insert      "Alpha bravo", align put in before "bravo", "#" typed
#   insertbands insertpicture insertbreaks   the same with those files
#   import      Import Styles… with margins in a document "Alpha"
# docs/MW3/<v>.wn is the document afterwards, <v>.files what is on the second disk then.
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/MW3
SOURCES=$LAB/run/mw3
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.5; m shot "MW3-$1" > /dev/null; }
mkdir -p "$OUT" "$SOURCES"
export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk
"$PY" "$HERE/experiments/mw-files.py" "$SOURCES" > /dev/null
ONLY=" $* "
variant() { # variant NAME FILE MACNAME:TYPE:CREATOR COMMANDS...
  local c name=$1 file=$SOURCES/$2 as=$3; shift 3
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null
  "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$file=$as"
  "$H/wn" start > /dev/null; m close
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  shot "$name"
  "$PY" - "$WRITETHEN_SECOND_DISK" > "$OUT/$name.files" <<'PYEOF'
import sys, machfs
v = machfs.Volume(); v.read(open(sys.argv[1], 'rb').read())
for name, f in v.items():
    if isinstance(f, machfs.File): print(name, f.type.decode('mac_roman'), f.creator.decode('mac_roman'), len(f.data), len(f.rsrc), sep='\t')
PYEOF
  "$H/savedoc" "MW3 $name" "$OUT/$name.wn" > /dev/null 2>&1 || { shot "$name-unsaved"; echo "$name: not saved"; }
  echo "$name done"
}
opened() { "$H/opendoc" "Work:$1"; sleep 4; }
insert() { OPENDOC_MENU="53 9 80 59" "$H/opendoc" "Work:$1"; sleep 4; m type '#'; }
main='m new; m type "Alpha bravo"; m click 107 72; sleep 0.8'
printf 'Just words\rand more' > "$SOURCES/words"
head -c 9000 "$SOURCES/long" > "$SOURCES/cut-file"
"$PY" - "$SOURCES" <<'PYEOF'
import struct, sys
data = bytearray(open(sys.argv[1] + '/bare', 'rb').read())
info = struct.unpack_from('>I', data, 264)[0]
struct.pack_into('>I', data, info + 2 * 16 + 8, 0xfffff0)
open(sys.argv[1] + '/ends-file', 'wb').write(data)
PYEOF
variant creator bare source:WORD:ttxt 'opened source'
variant pain bare source:PAIN:MACA 'opened source'
variant text bare source:TEXT:MACA 'opened source'
variant nonsense words source:WORD:MACA 'opened source'
variant cut cut-file source:WORD:MACA 'opened source'
variant ends ends-file source:WORD:MACA 'opened source'
variant name bare letter:WORD:MACA 'opened letter'
variant save bare letter:WORD:MACA 'opened letter' 'm hold 53 9 MW3-save-menu > /dev/null' \
  'm key alt+s; sleep 3; shot save-dialog; m key alt+period; sleep 1.5'
variant close bare source:WORD:MACA 'opened source' 'm key alt+w; sleep 3; shot close-asked; m key alt+period; sleep 1.5'
variant insert align source:WORD:MACA "$main" 'insert source'
variant insertbands bands source:WORD:MACA "$main" 'insert source'
variant insertpicture picture source:WORD:MACA "$main" 'insert source'
variant insertbreaks breaks source:WORD:MACA "$main" 'insert source'
variant import margins source:WORD:MACA 'm new; m type Alpha' \
  'OPENDOC_MENU="200 9 240 203" "$H/opendoc" Work:source; sleep 4'
"$H/wn" stop > /dev/null
