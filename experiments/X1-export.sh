#!/bin/bash
# X1: what File > Save As writes as Text, Text with line breaks and RTF for what is not plain
# text. Each variant is a document made after a fresh boot and saved four times: as WriteNow
# (docs/X1/<v>.wn), Text (<v>.txt), Text with line breaks (<v>.lb.txt) and RTF (<v>.rtf).
#   table     "above", a table of 2 by 2 with "A1", "B1", "A2" and two paragraphs "B2", "b2"; "below"
#   date      "On ", a date as Fixed Text, " and ", an Updating Marker with the time, "."
#   line      "above", a horizontal line, "below"
#   page      "Page ", a page number
#   breaks    "one", a page break, "two", a column break, "three", Return, "", Return, "five"
#   hyphen    a long word with soft hyphens over two lines, and "co-operate"
#   quotes    typed quotation marks, a long dash and a non-breaking space
#   notes     two footnotes, the second of two paragraphs
#   header    a header and a footer
#   view      a footnote, saved while Footnote View shows it
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/X1
m() { "$H/m" "$@"; }
mkdir -p "$OUT"
ONLY=" $* "
variant() {
  local c name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close; m new; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.6; done
  unset M_LOG
  m shot "X1-$name" > /dev/null
  "$H/savedoc" "X1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  "$H/savedoc" "X1 $name t" "$OUT/$name.txt" text > /dev/null || echo "$name: no text"
  "$H/savedoc" "X1 $name l" "$OUT/$name.lb.txt" textlb > /dev/null || echo "$name: no text with line breaks"
  "$H/savedoc" "X1 $name r" "$OUT/$name.rtf" rtf > /dev/null || echo "$name: no RTF"
  echo "$name done"
}
variant table 'm type above; m key Return' 'm key alt+shift+t; sleep 1' 'm dclick 368 331; m type 2; m key Tab; m type 2; m key Return; sleep 1' \
  'm type A1; m key Tab; m type B1; m key Tab; m type A2; m key Tab; m type B2; m key Return; m type b2' \
  'm click 300 560' 'm type below'
variant date 'm type "On "' 'm menu 135 9 180 155; sleep 1; m shot X1-date-dialog > /dev/null' 'm key Return' 'm type " and "' \
  'm menu 135 9 180 155; sleep 1' 'm click 363 203; m click 363 243; sleep 0.5; m shot X1-date-dialog2 > /dev/null' 'm key Return' 'm type .'
variant line 'm type above' 'm menu 135 9 180 203; sleep 1; m shot X1-line-dialog > /dev/null' 'm key Return' 'm type below'
variant page 'm type "Page "' 'm menu 135 9 180 139'
variant breaks 'm type one' 'm key alt+shift+b' 'm type two' 'm menu 135 9 180 251' 'm type three; m key Return Return; m type five'
variant hyphen 'm type "The quick brown fox jumps over the lazy dog and then on to the su"; m key alt+minus; m type per; m key alt+minus; m type cali; m key alt+minus; m type fragi; m key alt+minus; m type "listic co-operate"'
variant quotes "m type \"She said 'no' \"; m type '\"never\"'; m key super+shift+minus; m type x; m key super+space; m type y"
variant notes 'm type One' 'm key alt+shift+n' 'm type "first note"' 'm key alt+d' 'm type " two"; m key Return; m type three' 'm key alt+shift+n' \
  'm type "second note"; m key Return; m type more' 'm key alt+d' 'm type " four"'
variant header 'm type Body' 'm key alt+shift+h' 'm type Head' 'm key alt+d' 'm key alt+shift+f' 'm type Foot' 'm key alt+d'
variant view 'm type Body' 'm key alt+shift+n' 'm type "the note"'
"$H/wn" stop > /dev/null
