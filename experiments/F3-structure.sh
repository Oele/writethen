#!/bin/bash
# F3: document structure in the file format: several paragraphs, breaks, keep-together,
# headers, footers, footnotes, page numbers, soft hyphens, tabs, characters 0xF0-0xFF of
# Mac OS Roman, and paragraph styles.
#
# Each variant is a new document, built by the commands given (typing, keys, menu choices), and
# saved as WriteNow, RTF and Text to $WRITETHEN_LAB/docs/F3/<variant>.{wn,rtf,txt}, with a
# screenshot F3-<variant>.png before saving. Give variant names as arguments to run only those.
#
# Keys: alt = Command, super = Option. Format menu title at x 135; its items at x 180:
# Insert Page # y 139, Column Break y 251. Custom menu title at x 197, Paragraph Styles at
# (245, 123), its submenu at x 410: Body Style y 171, Footer 187, Footnote 203, Header 219,
# Table 235.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/F3
m() { "$H/m" "$@"; }
x() { python3 -c "print(round(1 + 72 * $1))"; }   # ruler x for a position in inches
view() { m key "$1"; sleep 1.5; }                   # switch view (header, footer, footnote, back)

ONLY=" $* "
variant() { # name, then the commands that build the document
  local name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  for c in "$@"; do eval "$c"; sleep 0.4; done
  m move 790 590; sleep 0.3; m shot "F3-$name" > /dev/null
  "$H/savedoc" "F3 $name" "$OUT/$name.wn" > /dev/null
  "$H/savedoc" "F3 $name r" "$OUT/$name.rtf" rtf > /dev/null
  "$H/savedoc" "F3 $name t" "$OUT/$name.txt" text > /dev/null
  m close
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close   # the untitled document WriteNow opens with: every variant starts from no window

variant twopara "m type 'Alpha bravo.'" "m key Return" "m type 'Charlie delta.'"
# The ruler change applies to the paragraph with the insertion point, the second one.
variant secondruler "m type 'Alpha bravo.'" "m key Return" "m type 'Charlie delta.'" \
  "m click 73 36" "m drag 73 36 $(x 1.5) 36" "m click 400 300"
# A paragraph started with Return after a changed ruler: does it get its own record?
variant inherit "m type 'Alpha bravo.'" "m click 73 36" "m drag 73 36 $(x 1.5) 36" \
  "m click 400 300" "m key Return" "m type 'Charlie delta.'"
# The same, with the insertion point put at the end by the keyboard instead of a click below
# the text (which, in "inherit", put it at the start).
variant returnafter "m type 'Alpha bravo.'" "m click 73 36" "m drag 73 36 $(x 1.5) 36" \
  "m click 400 300" "m key alt+Down" "m key Return" "m type 'Charlie delta.'"
variant tab "m type 'Alpha'" "m key Tab" "m type 'bravo.'"
variant pagebreak "m type 'Alpha bravo.'" "m key alt+shift+b" "m type 'Charlie delta.'"
variant columnbreak "m type 'Alpha bravo.'" "m menu 135 9 180 251" "m type 'Charlie delta.'"
variant keep "m type 'Alpha bravo.'" "m key alt+shift+k"
variant keepcross "m type 'Alpha bravo.'" "m key alt+shift+k" "m key alt+shift+a"
variant softhyphen "m type 'Alpha bra'" "m key alt+minus" "m type 'vo charlie.'"
# Option-Shift-K, -Z, -T, Option-H, -K: the Apple logo 0xF0, cedilla 0xFC, caron 0xFF,
# dot above 0xFA, ring 0xFB.
variant highchars "m type 'Alpha '" "m key super+shift+k super+shift+z super+shift+t super+h super+k" \
  "m type ' charlie.'"
variant header "m type 'Alpha bravo.'" "view alt+shift+h" "m type 'Head text.'" "view alt+d" \
  "m type ' Charlie.'"
variant footer "m type 'Alpha bravo.'" "view alt+shift+f" "m type 'Foot text.'" "view alt+d" \
  "m type ' Charlie.'"
variant footnote "m type 'Alpha bravo'" "view alt+shift+n" "m type 'Note text.'" "view alt+d" \
  "m type ' charlie.'"
variant twonotes "m type 'Alpha'" "view alt+shift+n" "m type 'First note.'" "view alt+d" \
  "m type ' bravo'" "view alt+shift+n" "m type 'Second note.'" "view alt+d" "m type ' charlie.'"
variant pagenum "m type 'Page '" "m menu 135 9 180 139" "m type ' of the text.'"
variant headerstyle "m type 'Alpha bravo.'" "m submenu 197 9 245 123 410 219"
"$H/wn" stop > /dev/null
