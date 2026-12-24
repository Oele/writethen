#!/bin/bash
# T19: documents that WriteThen wrote, with tables that stand elsewhere than the text around them, opened
# in WriteNow. The documents (sources/T19, made with wnrewrite and wnreplay) are T7's read and written
# again (before after top both first right), `made`, T7 before's steps done in WriteThen itself, `theirs`,
# T7 before as WriteNow saved it, and `older`, T7 before as WriteThen wrote it when it did not know a
# table's own ruler. Set up as MG5: each lies beside WriteNow on the disk as "extra".
#   <doc>-close    opened, photographed (T19-<v>-open), closed without a change, photographed (-closed: does
#                  WriteNow ask?), and copied off the disk again (docs/T19/<v>.after) to compare with
#                  what WriteThen wrote (<v>.extra.wn), but for the zeros at its end, which WriteNow cuts off
#   <doc>-saveas   opened, "x" typed at the end of the text, saved under another name (<v>.kept)
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
MG=T19
. "$HERE/experiments/MG-common"
other() { m key alt+w; sleep 1.5; m key alt+o; look wait-dark 236 170 237 300 100 15; sleep 1; m type extra; sleep 0.8; m key Return; look wait-light 236 170 237 300 90 20; sleep 1.5; m move 790 590; sleep 0.4; m shot "$MG-$name-open" > /dev/null; }
shut() {
  m key alt+w; sleep 2; m shot "$MG-$name-closed" > /dev/null
  "$PY" "$H/getfile" "WriteNow 4.0 Folder:extra" "$OUT/$name.after" || echo "$name: the file is gone"
  "$PY" - "$OUT/$name.extra.wn" "$OUT/$name.after" "$name" <<'END'
import sys
before, after = (open(f, "rb").read() for f in sys.argv[1:3])
same = before.rstrip(b"\0") == after.rstrip(b"\0")
print(f"{sys.argv[3]}: the file is {'as it was' if same else 'CHANGED'}, {len(before)} bytes and {len(after)}")
END
  m key alt+n; sleep 2
}
for f in before after top both first right made theirs older; do
  EXTRA=lab:sources/T19/$f variant $f-close 'Letter' '' other shut
  EXTRA=lab:sources/T19/$f variant $f-saveas 'Letter' '' other 'm click 300 560; m type x; sleep 1' '"$H/savedoc" kept "$OUT/$name.kept" > /dev/null'
done
"$H/wn" stop > /dev/null
