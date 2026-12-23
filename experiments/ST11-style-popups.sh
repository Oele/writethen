#!/bin/bash
# ST11: the two style pop-ups at the bottom of the window. "Alpha bravo." and a second paragraph,
# "Charlie."; New… makes a paragraph style (14 points) and a character style (bold); then the
# pop-ups are held open and photographed. The arrows are where ST1b has them: 324 and 510, y 588.
#   open        both held open: ST11-open-para, ST11-open-char
#   choose      the insertion point in the first paragraph, the paragraph pop-up's arrow pressed and
#               the item one line up chosen (ST11-choose-1); then "Alpha" selected with a double
#               click and the same in the character pop-up (ST11-choose-2); saved as docs/ST11
# Give variant names to run only those. Each after a fresh boot.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ST11
m() { "$H/m" "$@"; }
ONLY=" $* "
begin() {
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  m type 'Alpha bravo.'; m key Return; m type 'Charlie.'; sleep 0.5
  m submenu 200 9 240 123 400 123; sleep 1.5; m key alt+k alt+k; sleep 0.5; m key Return; sleep 1.5
  m submenu 200 9 240 139 400 139; sleep 1.5; m key alt+b; sleep 0.5; m key Return; sleep 1.5
}
mkdir -p "$OUT"
if [ "$ONLY" = "  " ] || [[ "$ONLY" == *" open "* ]]; then
  begin
  m shot ST11-made > /dev/null
  m popup 324 588 ST11-open-para > /dev/null; sleep 0.8
  m popup 510 588 ST11-open-char > /dev/null; sleep 0.8
  m shot ST11-after > /dev/null; echo "open done"
fi
if [ "$ONLY" = "  " ] || [[ "$ONLY" == *" choose "* ]]; then
  begin
  m click 100 70; sleep 0.5; m pick 324 588 324 572; sleep 1; m move 790 300; m shot ST11-choose-1 > /dev/null
  m dclick 85 70; sleep 0.5; m pick 510 588 510 572; sleep 1; m move 790 300; m shot ST11-choose-2 > /dev/null
  "$H/savedoc" "ST11 choose" "$OUT/choose.wn" > /dev/null || echo "choose: not saved"
  echo "choose done"
fi
"$H/wn" stop > /dev/null
