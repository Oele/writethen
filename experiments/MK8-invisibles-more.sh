#!/bin/bash
# MK8: what View ▸ Show Invisibles (⌘;) shows besides the signs in the main text: signs in tables, headers and notes, the
# edge of what a printer reaches, and where text is kept on one page. Each variant after a fresh boot; photographs in
# shots/MK8-<v>-*, documents in docs/MK8.
#   keep       five lines, the third and the fourth with Keep on Same Page
#   apart      the lines "one" to "four", the second and the third kept, each by itself
#   first      the same, the first one kept, and scrolled to the top
#   cells      a table of 2 by 2 behind one line, and below it the paragraph that is kept with it
#   typed      the same with two paragraphs typed in A2 (⌥Tab goes there from B1)
#   tabbed     the same with a tab and a space in B1
#   above      the same as cells, the line above the table kept with it
#   pages      45 lines with a header, a footer and a note on line 5; lines 10 and 11 kept, and 36 to 39, which go to the next
#              page together; photographed at the top, at the bottom of page 1 and at the top of page 2
#   columns    60 lines in two columns, lines 10 and 11 kept, and 45
#   headtable  a header with a table in it, "a b" in its first cell; its view, and the page
#   headopen   the document that headtable saved, opened again, which shows the signs at once
#   landpages  a4land with two page breaks
#   note       a note "a b", its view
#   bind, alternate, landscape, a4, a4land, reduce75, hfheight
#              the documents that P17 and F5 made with that Page Setup (binding margins of 36 and 18 points, the same
#              alternating, …); photographed like pages
#   preview    five lines, two kept, then File ▸ Print Preview
#   print      the same, printed (docs/MK8/print.ps), and once more without the signs (print-off.ps)
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/MK8
SHARED=$LAB/shared/MK8
SOURCES=$LAB/sources/MK8
m() { "$H/m" "$@"; }
key() { m key "$1"; sleep "${2:-1.5}"; }
shot() { m move 790 590; sleep 0.5; m shot "MK8-$name-$1" > /dev/null; }
signs() { key alt+semicolon; shot "${1:-signs}"; }
ONLY=" $* "
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
make() { "$HERE/target/release/examples/wnrewrite" "$@"; }
TABLE="2|Times 12:for them time them that plan plan plan little of|Times 12:b|Times 12:c|Times 12:d"
echo above > "$SOURCES/above.txt"
echo '~above' > "$SOURCES/kept.txt"
lines() { # lines COUNT KEPT...
  local i n=$1 mark; shift
  for i in $(seq 1 "$n"); do
    mark=''; [[ " $* " != *" $i "* ]] || mark='~'
    if [ "$i" = 5 ] && [ "$n" = 45 ]; then echo "${mark}Line $i^a note"; else echo "${mark}Line $i"; fi
  done
}
lines 45 10 11 36 37 38 39 > "$SOURCES/pages.txt"
lines 60 10 11 45 > "$SOURCES/columns.txt"
make --table "$TABLE" "$SOURCES/above.txt" "$SOURCES/cells"
make --table "${TABLE/12:b/12:b$'\t'c d}" "$SOURCES/above.txt" "$SOURCES/tabbed"
make --table "$TABLE" "$SOURCES/kept.txt" "$SOURCES/above"
make --header "Head #" --footer "Foot" "$SOURCES/pages.txt" "$SOURCES/pages"
make --columns 2 "$SOURCES/columns.txt" "$SOURCES/columns"
for d in P17/bind P17/alternate P17/landscape F5/a4 F5/a4land F5/reduce75 F5/hfheight; do cp "$LAB/docs/$d.wn" "$SOURCES/${d#*/}"; done
lines_of() { # type the words as lines
  m type "$1"; shift; for word in "$@"; do m key Return; m type "$word"; done; sleep 0.5
}
keep() { m click 300 $((56 + 16 * $1)); sleep 1; m key alt+shift+k; sleep 0.5; } # keep N: the lines lie at 72, 88, ...
variant() { # variant NAME SOURCE STEP...
  local c source; name=$1 source=$2; shift 2
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  if [ "$source" != - ]; then
    m close
    cp "$SOURCES/$source" "$SHARED/$name"
    printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$name"; head -c 22 /dev/zero >> "$SHARED/.finf/$name"
    "$H/opendoc" "Unix:MK8:$name" > /dev/null; sleep 3
  fi
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  "$H/savedoc" "MK8 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
FIVE='lines_of one two three four five'
TWO='m key Up; m key shift+Up; sleep 0.5; key alt+shift+k 1; m key Up'
TOP='key Home; shot top'
variant keep - "$FIVE" "$TWO" signs
variant apart - 'lines_of one two three four' 'keep 2' 'keep 3' signs
variant first - 'lines_of one two three four' 'keep 1' signs "$TOP"
variant cells cells signs
variant typed cells 'm click 330 91' 'm key alt+Tab' 'm type one' 'm key Return' 'm type two' signs
variant tabbed tabbed signs
variant above above signs
variant pages pages signs "$TOP" 'key Page_Down; shot down' 'key Page_Down; shot next' 'key Page_Down; shot last'
variant columns columns signs "$TOP" 'key Page_Down; shot down' 'key Page_Down; shot next'
variant headtable - 'm type text' 'key alt+shift+h' 'm type "a b"' 'key alt+shift+t; m dclick 368 331; m type 2; m key Tab; m type 2; m key Return; sleep 1.5' 'm type "c d"' 'signs view' 'key alt+d; key Home; shot page'
[ ! -e "$OUT/headtable.wn" ] || cp "$OUT/headtable.wn" "$SOURCES/headopen"
variant landpages a4land 'm key alt+shift+b' 'm key alt+shift+b' signs "$TOP" 'key Page_Down; shot down' 'key Page_Down; shot next' 'key Page_Down; shot last'
variant headopen headopen 'shot signs' "$TOP"
variant note - 'm type text' 'key alt+shift+n' 'm type "a b"' 'signs view' 'key alt+d; shot page'
for name in bind alternate landscape a4 a4land reduce75 hfheight; do
  variant "$name" "$name" signs "$TOP" 'key Page_Down; shot down' 'key Page_Down; shot next' 'key Page_Down; shot last'
done
variant preview - "$FIVE" "$TWO" signs 'key alt+shift+p 3; shot pages; key Escape'
variant print - "$FIVE" "$TWO" signs '"$H/printps" "MK8 print.ps" "$OUT/print.ps" > /dev/null' 'key alt+semicolon' '"$H/printps" "MK8 off.ps" "$OUT/print-off.ps" > /dev/null'
"$H/wn" stop > /dev/null
