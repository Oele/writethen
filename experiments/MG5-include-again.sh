#!/bin/bash
# MG5: why a document WriteThen wrote was put in a merge only once (MG2 include, includetwice), while
# WriteNow's own are taken every time. The same two documents with one thing changed at a time
# (sources/MG5):
#   ours     one that WriteThen wrote then
#   self     its root names itself as the previous one
#   prev     it has a previous root, a copy of its own: the document is its own backup
#   offsets  its blocks' second fields hold their places plus 0x10000
#   fa, c2   0 in place of 0xff00 at 0xfa, at 0x1c2 of the root; both in both places
#   mended   one that WriteThen writes since then: both words are 0
#   theirs   one that WriteNow saved
#   theirs0  the same without its previous root; theirsff with 0xff00 at 0xfa and 0x1c2
# For each, <file>-twice merges a letter that includes it twice; <file>-close opens it, closes it, and looks
# for it (the Open dialog, MG5-<variant>-there; docs/MG5/<variant>.tree lists the disk); <file>-saveas saves
# it under another name instead. Set up as MG1.
# ours-close and mended-close are run three times in all (-close2, -close3). older-close is a WriteNow 2.2
# document of WriteThen's opened and closed, older22-close one that WriteNow 4 wrote; when asked, Don't Save.
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
MG=MG5
. "$HERE/experiments/MG-common"
there() { # the documents beside WriteNow, by its own Open dialog and by the disk
  sleep 2; "$PY" "$H/getfile" --tree | grep -aE 'letter|data|extra|kept' > "$OUT/$name.tree" || true
  m key alt+o; look wait-dark 236 170 237 300 100 15; sleep 1; m type extra; sleep 0.8
  m shot "$MG-$name-there" > /dev/null; m key alt+period; sleep 1.5
}
other() { m key alt+w; sleep 1.5; m key alt+o; look wait-dark 236 170 237 300 100 15; sleep 1; m type extra; sleep 0.8; m key Return; look wait-light 236 170 237 300 90 20; sleep 1.5; }
CLOSE=(other 'm shot "$MG-$name-open" > /dev/null; m key alt+w; sleep 2' there 'm key alt+n; sleep 2')
for f in ours fa c2 both mended self prev offsets theirs theirs0 theirsff; do
  EXTRA=lab:sources/MG5/$f variant $f-twice '«DATA data»A«INCLUDE extra»B«INCLUDE extra»C' 'Name\nAnn' merge
  EXTRA=lab:sources/MG5/$f variant $f-close 'Letter' '' "${CLOSE[@]}"
  EXTRA=lab:sources/MG5/$f variant $f-saveas 'Letter' '' other '"$H/savedoc" kept "$OUT/$name.kept" > /dev/null' there
done
for n in 2 3; do for f in ours mended; do
  EXTRA=lab:sources/MG5/$f variant $f-close$n 'Letter' '' "${CLOSE[@]}"
done; done
old() { sleep 2; m shot "$MG-$name-open" > /dev/null; m closeany; sleep 2; }
EXTRA_TYPE=nX^d EXTRA=lab:sources/MG5/older variant older-close 'Letter' '' other old there 'm key alt+n; sleep 2'
EXTRA_TYPE=nX^d EXTRA=lab:sources/MG5/older22 variant older22-close 'Letter' '' other old there 'm key alt+n; sleep 2'
"$H/wn" stop > /dev/null
