#!/bin/bash
# B2: File ▸ Revert to Saved in a document that was made of something else and never saved: what B1 did with a new
# one. Each variant twice, each time after a fresh boot; pictures B2-<variant>-<run>-<step>.
#   rtf        an RTF file ("One", "Two"), opened from a second disk
#   macwrite   MW2's bare MacWrite document
#   old        a document of WriteNow 2.2 (O2's Paleo)
#   text       a text file, with No to line breaks
#   merge      the letters that Merge… ▸ New Document made of a letter and two records (MG-common)
#   mergecolumns  the same with two columns in the letter's Page Setup
# The steps, each with the File menu after it: opened; "New " typed; the item for Revert (reverted); ⌘Z (undone); ⌘Z
# (redone); the item, which reads Revert to Backup by then (backup); ⌘Z (restored). A variant with -early behind its
# name, as in rtf-early, uses the item at once (early), then again (again), then ⌘Z (restored). Not for mergecolumns.
# With -close, for rtf, text and merge, it closes the window at once (asked), cancels that if anything was asked, uses
# the item (reverted) and closes again (closed).
# docs/B2/<variant>-<run>.list has the files on the second disk after that.
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
MG=B2
. "$HERE/experiments/MG-common"
WANTED=" $* "
SOURCES=$LAB/sources/B2
mkdir -p "$SOURCES"
shot() { m move 790 590; sleep 0.5; m shot "B2-$name-$1" > /dev/null; }
menu() { m hold 53 9 "B2-$name-$1-menu" > /dev/null; sleep 0.5; }
state() { shot "$1"; menu "$1"; }
revert() { m menu 53 9 80 139; sleep 3; state "$1"; }
undo() { m key alt+z; sleep 1.5; state "$1"; }
steps() {
  sleep 2; state opened
  if [[ "$name" == *-early-* ]]; then revert early; revert again; undo restored; return; fi
  if [[ "$name" == *-close-* ]]; then
    m key alt+w; sleep 2; shot asked; m key alt+period; sleep 1; revert reverted; m key alt+w; sleep 2; shot closed; return
  fi
  m type "New "; sleep 0.5; state typed
  revert reverted; undo undone; undo redone; revert backup; undo restored
}
opened() { # opened FILE=source:TYPE:CREATOR [ANSWER]
  "$H/wn" stop > /dev/null
  export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk
  "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$1"
  "$H/wn" start > /dev/null; m close
  "$H/opendoc" Work:source; sleep 3
  if [ -n "${2:-}" ]; then m key "$2"; sleep 2; fi
  steps
  "$PY" - "$WRITETHEN_SECOND_DISK" > "$OUT/$name.list" << 'PYEOF'
import sys, machfs
v = machfs.Volume(); v.read(open(sys.argv[1], 'rb').read())
for name, f in v.items():
    if isinstance(f, machfs.File): print(name, f.type.decode('mac_roman'), len(f.data), sep='\t')
PYEOF
  unset WRITETHEN_SECOND_DISK
  echo "$name done"
}
wanted() { [ "$WANTED" = "  " ] || [[ "$WANTED" == *" $1 "* ]]; }
printf '{\\rtf1 One\\par Two\\par}\r' > "$SOURCES/rtf"
printf 'One\rTwo\r' > "$SOURCES/text"
"$PY" "$HERE/experiments/mw-files.py" "$SOURCES" > /dev/null
for run in 1 2; do
  for v in rtf macwrite old text merge mergecolumns; do
    for v in "$v" "$v-early" "$v-close"; do
      wanted "$v" || continue
      case $v in macwrite-close|old-close|mergecolumns-*) continue;; esac
      name=$v-$run
      case $v in
        rtf*) opened "$SOURCES/rtf=source:TEXT:MSWD";;
        macwrite*) opened "$SOURCES/bare=source:WORD:MACA";;
        old*) opened "$LAB/samples/old/Paleo_WriteNow_2.2=source:nX^d";;
        text*) opened "$SOURCES/text=source:TEXT:ttxt" Return;;
        mergecolumns*) ONLY="  "; LETTER_OPTIONS="--columns 2" variant "$name" '«DATA data»Dear «Name»,' 'Name\tCity\nAnn\tParis\nBob\tRome' merge steps;;
        merge*) ONLY="  "; variant "$name" '«DATA data»Dear «Name»,' 'Name\tCity\nAnn\tParis\nBob\tRome' merge steps;;
      esac
    done
  done
done
"$H/wn" stop > /dev/null
