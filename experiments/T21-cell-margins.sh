#!/bin/bash
# T21: what the margins of a ruler become in a cell that has no room for them. ST13 nextcell: a style with
# margins of 1 inch, chosen in a cell 94 points wide, gave 21 points left and right. In documents that WriteThen
# makes from RTF and WriteNow opens: a line in each of the styles A to H, then a table whose cells all hold
# "ab cd ef gh". Each variant after a fresh boot, logged (docs/T21/<v>.log), photographed (T21-<v>) and saved
# (<v>.wn). The styles, in points (left margin, first line, right margin):
#   A 36 36 36   B 72 72 72   C 144 144 144   D 72 72 36   E 36 36 72   F 36 72 36   G 72 36 72   H 144 36 36
#   four, five four rows of cells 60, 94, 150 and 160 points wide; a click in the first, Paragraph Styles ▸ A,
#              Tab, A … to the end of the row, Tab, B … to the last row, D; and with E to H
#   wide       eight rows of cells of 200 and 250 points, A to H
#   paste      the first table with four rows; Copy Ruler in the line H, Paste Ruler in the four cells of the
#              last row; then E, D and B in the rows above
#   split      two cells of 250 points below each other, in the rulers B and C from the start; tool 6 twice in
#              each, the last first: both halves are cut again
#   splitmore  the same with D, E and G
#   opened     the first table with the rulers A to H in its rows from the start; a click in the first cell
#   retype     the same, "z" typed at the end of the first three cells of row B
#   next       "Alpha", Return, "Bravo" typed in the cell of 94 points; B on the second; →, Return, "Charlie"
#   nextfit    A, whose Next paragraph use is B in this document, in the cell of 94 points; →, Return, "Bravo"
#   again      in the first row B, C, D on each of the four cells, one after the other
#   undo       B in the cell of 94 points, Undo
#   chosen     Copy Ruler in the line E; a drag over the second row's cells, Paste Ruler; a drag over the
#              first row's, B
#   pasteline  in the main text: Copy Ruler in the line E, Paste Ruler in the line B: does B keep its style?
#   mixed      as chosen, with cells of 150, 60, 94 and 160 points
#   pastetext  the line B copied (triple-click, ⌘C) and pasted in the cell of 94 points, whose text Tab selects
#   pastelines the lines B, C and D copied (a drag) and pasted at the end of the text in the cell of 94 points
#   pasteword  the word "below" copied (a double click) and pasted there; pasteinto: the same lines pasted there
#              after F was chosen in that cell; pasteover: the lines pasted over the text that Tab selected
#   clickword, clicklines, clickinto  as pasteword, pastelines and pasteinto, but with a click behind the cell's
#              text in place of Tab and →
#   cellword, cellline  "ab" (a double click) and the whole text (a triple click) of the third cell pasted there with a
#              click; mainline: the line B (a triple click); freshword, freshline: in a new document "Alpha bravo", a
#              Return and a table; "bravo", then the line, pasted behind "x" in its first cell
#   celltab    the third cell's text, as Tab selects it, copied and pasted over the second's (⇧Tab)
#   pastefit   B in the cell of 94 points, right-aligned (⇧⌘R); →, Return, "x", centred (⇧⌘C); →, the lines pasted
#   pastemany  the word pasted over the first row's cells, chosen with a drag
#   remove     B in the cell of 94 points, ⇧⌘C, Paragraph Styles ▸ Remove
#   delete     D in the cells of 94 and 150 points; Edit/Delete Style…, D, Delete
#   deletefit  A, which fits, in the cell of 94 points, and deleted
#   gone       in the main text: the line F made bold (⌘B) and right-aligned (⇧⌘R), its style deleted
#   gonechar   in a new document "Alpha bravo", "bravo" in a new character style of 18 points, made italic (⌘I), the
#              style deleted
#   edited     A in the cells of 94 and 150 points; in the line A the left margin dragged from 36 to 72 points and
#              the right one the same, ⇧⌘Z: the style A has other margins, and the cells follow
#   add        B in the cell of 94 points, ⇧⌘Z (Add to Style): what the style and the line B get
#   body       in the main text in two columns, 306 points wide: Z, whose margins are 200 points and its first
#              line at 250, on the line A
#   drag       in the cell of 94 points, whose margins are 0: the ruler's right marker, 93 points from its 0 at
#              x 132, dragged to 57, then the left one to 80
#   dragmixed  cells of 150, 60, 94 and 160 points chosen: the right marker dragged from 149 to 40, then the left
#              one to 80
#   edges      where the lines end: twelve cells of 94 points, with margins of 0 and 0, 4 and 4, 10 and 20, 36
#              and 36; in the rows 40 times "i", "ab" right-aligned and "ab" centred; a click in the first
#   hanging    twelve cells of 64 points without room between their margins, with a first line further left (HANG);
#              in the rows "abcdefghijklmnop qr", "ab cd ef gh" and forty times "i"; a click in the first
#   hangrows   three rows of one cell of 64 points with the first two and the last of those rulers in the order last,
#              first, second and one "i"; sixteen in their place (Tab), so that the rows grow to what they need
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T21
SHARED=$LAB/shared/T21
SOURCES=$LAB/sources/T21
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T21-$name-$1" > /dev/null; }
# In the submenu F comes after Footer and Footnote Style, and H after Header Style.
declare -A AT=([A]=187 [B]=203 [C]=219 [D]=235 [E]=251 [F]=299 [G]=315 [H]=347)
style() { m submenu 200 9 240 123 400 "${AT[$1]}"; sleep 0.8; }
rows() { # rows CELLS STYLE...: each style in a row's cells, from the insertion point on
  local n=$1 s i first=1; shift
  for s in "$@"; do
    for i in $(seq "$n"); do
      if [ -z "$first" ]; then m key Tab; sleep 0.4; fi
      first=; style "$s"
    done
  done
}
ruler_row() { # ruler_row LINE ROW: that line's ruler for the four cells of that row, both from 0
  m click 300 $(( 72 + 15 * $1 )); sleep 0.4; m key alt+1; sleep 0.4
  m click 85 $(( 194 + 35 * $2 )); sleep 0.4; m key alt+2; sleep 0.5
  for _ in 1 2 3; do m key Tab; sleep 0.4; m key alt+2; sleep 0.5; done
}
ONLY=" $* "
variant() {
  local c source; name=$1 source=$2; shift 2
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$source" "$SHARED/$source"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$source"; head -c 22 /dev/zero >> "$SHARED/.finf/$source"
  "$H/opendoc" "Unix:T21:$source" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  step after
  "$H/savedoc" "T21 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
# source_doc NAME ROWS WIDTHS [RULERS [OPTION...]]: with RULERS each row's cells have the ruler of that style
# already; the options are wnrewrite's.
source_doc() {
  "${WRITETHEN_PYTHON:-python3}" -I - "$@" > "$SOURCES/$1.rtf" <<'P'
import sys
STYLES = {"A": (36, 36, 36), "B": (72, 72, 72), "C": (144, 144, 144), "D": (72, 72, 36), "E": (36, 36, 72),
          "F": (36, 72, 36), "G": (72, 36, 72), "H": (144, 36, 36)}
if sys.argv[1] == "body":
    STYLES["Z"] = (200, 250, 200)
MARGINS = [(0, 0), (4, 4), (10, 20), (36, 36)]
HANG = [(72, 36, 72), (56, 36, 72), (44, 36, 72), (72, 10, 72)]
rows, widths = int(sys.argv[2]), [int(w) for w in sys.argv[3].split(",")]
own = sys.argv[4] if len(sys.argv) > 4 else ""
def ruler(left, first, right, zero=72):
    return r"\li%d\fi%d\ri%d" % ((left - zero) * 20, (first - left) * 20, (right - zero) * 20)
print(r"{\rtf1\mac\deff0{\fonttbl{\f0 Geneva;}}\margl1440\margr1440{\stylesheet{\f0\fs24 Normal;}")
for n, (name, r) in enumerate(STYLES.items(), 1):
    after = r"\snext2" if (sys.argv[1], name) == ("nexts4", "A") else ""
    print(r"{\s%d%s\f0\fs24%s %s;}" % (n, ruler(*r), after, name))
print("}")
for n, (name, r) in enumerate(STYLES.items(), 1):
    print(r"\pard\s%d%s\f0\fs24 %s\par" % (n, ruler(*r), name))
for row in range(rows):
    x, line = 0, r"\trowd\trgaph0"
    for w in widths:  # The cell comes out a point wider, as it shares its line.
        x += (w - 1) * 20
        line += r"\clbrdrt\brdrs\clbrdrl\brdrs\clbrdrb\brdrs\clbrdrr\brdrs\cellx%d" % x
    for column in range(len(widths)):
        look, text = ruler(*STYLES[own[row]], 0) if own else "", "ab cd ef gh"
        if sys.argv[1] == "edges":
            left, right = MARGINS[column]
            look, text = ruler(left, left, right, 0) + ("", r"\qr", r"\qc")[row], "ab" if row else "i" * 40
        if sys.argv[1] == "hanging":
            look, text = ruler(*HANG[column], 0), ["abcdefghijklmnop qr", "ab cd ef gh", "i" * 40][row]
        if sys.argv[1] == "hangrow":
            look, text = ruler(*HANG[row - 1], 0), "i"
        line += r"\pard\intbl%s %s\cell" % (look, text)
    print(line + r"\row")
print(r"\pard below}")
P
  "$HERE/target/release/examples/wnrewrite" "${@:5}" "$SOURCES/$1.rtf" "$SOURCES/$1"
}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
if [ ! -f "$SOURCES/hangrow" ]; then
  (cd "$HERE/core" && cargo build -q --release --example wnrewrite)
  source_doc plain4 4 60,94,150,160
  source_doc wide8 8 200,250
  source_doc rulers8 8 60,94,150,160 ABCDEFGH
  source_doc single2 2 250 BC
  source_doc single3 3 250 DEG
  source_doc mixed4 4 150,60,94,160
  source_doc nexts4 4 60,94,150,160
  source_doc body 1 60 "" --columns 2
  source_doc edges 3 94,94,94,94
  source_doc hanging 3 64,64,64,64
  source_doc hangrow 3 64
fi
CELL='m click 85 194; sleep 0.5'
cut_row() { # the cell in that row, from 0, cut twice
  m click 85 194; sleep 0.5
  for _ in $(seq "$1"); do m key Tab; sleep 0.4; done
  m click 471 219; sleep 1; m click 471 219; sleep 1
}
variant four plain4 "$CELL" 'rows 4 A B C D'
variant five plain4 "$CELL" 'rows 4 E F G H'
variant wide wide8 "$CELL" 'rows 2 A B C D' 'step half' 'm key Tab' 'rows 2 E F G H'
variant paste plain4 'ruler_row 7 3' 'ruler_row 4 2' 'ruler_row 3 1' 'ruler_row 1 0'
variant split single2 'cut_row 1' 'cut_row 0'
variant splitmore single3 'cut_row 2' 'cut_row 1' 'cut_row 0'
variant opened rulers8 "$CELL"
variant retype rulers8 "$CELL" 'm key Tab Tab Tab Tab; sleep 0.5' 'm key Right; m type z' 'm key Tab Right; m type z' \
  'm key Tab Right; m type z'
variant next plain4 "$CELL" 'm key Tab' 'm type Alpha; m key Return; m type Bravo' 'style B' 'step style' \
  'm key Right' 'm key Return' 'm type Charlie'
variant nextfit nexts4 "$CELL" 'm key Tab' 'style A' 'm key Right' 'm key Return' 'm type Bravo'
variant again plain4 "$CELL" 'for i in 1 2 3 4; do style B; style C; style D; m key Tab; sleep 0.5; done'
for name in chosen:plain4 mixed:mixed4; do
  variant "${name%:*}" "${name#*:}" 'm click 300 132; sleep 0.4; m key alt+1; sleep 0.4' \
    'm drag 85 229 500 229; sleep 0.6' 'm key alt+2; sleep 0.8' 'm drag 85 194 500 194; sleep 0.6' 'style B'
done
variant pasteline plain4 'm click 300 132; sleep 0.4; m key alt+1; sleep 0.4' 'm click 300 87; sleep 0.4; m key alt+2'
variant pastetext plain4 'm tclick 76 87; sleep 0.4; m key alt+c' "$CELL" 'm key Tab' 'm key alt+v; sleep 0.6'
variant pastelines plain4 'm drag 74 87 300 117; sleep 0.4; m key alt+c' "$CELL" 'm key Tab; sleep 0.5; m key Right' \
  'm key alt+v; sleep 0.6'
variant pasteword plain4 'm dclick 85 329; sleep 0.4; m key alt+c' "$CELL" 'm key Tab; sleep 0.5; m key Right' \
  'm key alt+v; sleep 0.6'
variant pasteinto plain4 'm drag 74 87 300 117; sleep 0.4; m key alt+c' "$CELL" 'm key Tab' 'style F' 'm key Right' \
  'm key alt+v; sleep 0.6'
variant pasteover plain4 'm drag 74 87 300 117; sleep 0.4; m key alt+c' "$CELL" 'm key Tab' 'm key alt+v; sleep 0.6'
variant clickword plain4 'm dclick 85 329; sleep 0.4; m key alt+c' 'm click 215 190; sleep 0.5' 'step caret' \
  'm key alt+v; sleep 0.6'
variant clicklines plain4 'm drag 74 87 300 117; sleep 0.4' 'step lines' 'm key alt+c' 'm click 215 190; sleep 0.5' \
  'm key alt+v; sleep 0.6'
variant clickinto plain4 'm drag 74 87 300 117; sleep 0.4; m key alt+c' "$CELL" 'm key Tab' 'style F' 'sleep 1' \
  'm click 222 215; sleep 0.5' 'step caret' 'm key alt+v; sleep 0.6'
CARET='m click 215 190; sleep 0.5'
variant cellword plain4 'm dclick 233 191; sleep 0.4' 'step taken' 'm key alt+c' "$CARET" 'm key alt+v; sleep 0.6'
variant cellline plain4 'm tclick 233 191; sleep 0.4' 'step taken' 'm key alt+c' "$CARET" 'm key alt+v; sleep 0.6'
variant mainline plain4 'm tclick 76 87; sleep 0.4' 'step taken' 'm key alt+c' "$CARET" 'm key alt+v; sleep 0.6'
FRESH=('m close; sleep 1; m new' "m type 'Alpha bravo'; m key Return; m key alt+shift+t; sleep 1; m key Return; sleep 1"
  'm type x; sleep 0.4')
variant freshword plain4 "${FRESH[@]}" 'm dclick 125 70; sleep 0.4' 'step taken' 'm key alt+c' 'm click 95 95; sleep 0.5' \
  'step caret' 'm key alt+v; sleep 0.6'
variant freshline plain4 "${FRESH[@]}" 'm tclick 125 70; sleep 0.4' 'step taken' 'm key alt+c' 'm click 95 95; sleep 0.5' \
  'step caret' 'm key alt+v; sleep 0.6'
variant celltab plain4 "$CELL" 'm key Tab Tab; sleep 0.5; m key alt+c' 'm key shift+Tab; sleep 0.5' 'm key alt+v; sleep 0.6'
variant pastefit plain4 'm drag 74 87 300 117; sleep 0.4; m key alt+c' "$CELL" 'm key Tab' 'style B' \
  'm key shift+alt+r; sleep 0.4' 'm key Right Return; m type x; sleep 0.4; m key shift+alt+c; sleep 0.4; m key Right' \
  'step typed' 'm key alt+v; sleep 0.6'
variant pastemany plain4 'm dclick 85 329; sleep 0.4; m key alt+c' 'm drag 85 194 500 194; sleep 0.6' \
  'm key alt+v; sleep 0.6'
variant remove plain4 "$CELL" 'm key Tab' 'style B' 'm key shift+alt+c' 'step centred' \
  'm submenu 200 9 240 123 410 139; sleep 1'
delete() { # the style at that height in Edit/Delete Style's list
  m key shift+alt+e; sleep 2; m click 260 "$1"; sleep 0.5; step list; m click 324 352; sleep 1.5
}
variant delete plain4 "$CELL" 'm key Tab' 'style D' 'm key Tab' 'style D' 'delete 237'
variant deletefit plain4 "$CELL" 'm key Tab' 'style A' 'delete 189'
variant gone plain4 'm tclick 77 147; sleep 0.5' 'm key alt+b' 'm key shift+alt+r' 'step right' 'delete 301'
variant gonechar plain4 'm close; sleep 1; m new' "m type 'Alpha bravo'" 'm dclick 125 70' \
  'm submenu 200 9 240 139 410 139; sleep 1.5; m menu 293 9 320 91; sleep 0.8; m key Return; sleep 1.5' \
  'm key alt+i' 'step italic' 'delete 269'
variant edited plain4 "$CELL" 'm key Tab' 'style A' 'm key Tab' 'style A' 'm click 300 72' 'm click 300 36; sleep 0.8' \
  'm drag 37 36 73 36; sleep 0.8' 'm drag 577 36 541 36; sleep 0.8' 'step ruler' 'm click 300 72; sleep 0.8' \
  'm key shift+alt+z; sleep 1'
variant add plain4 "$CELL" 'm key Tab' 'style B' 'm key shift+alt+z; sleep 1'
variant body body 'm click 300 72' 'm submenu 200 9 240 123 400 379; sleep 1'
variant drag plain4 "$CELL" 'm key Tab' 'm click 150 36; sleep 0.8' 'step ruler' 'm drag 225 36 189 36; sleep 0.8' \
  'step right' 'm drag 132 36 212 36; sleep 0.8' 'step left' 'm click 300 575; sleep 0.5'
variant dragmixed mixed4 'm drag 85 194 500 194; sleep 0.6' 'm click 90 36; sleep 0.8' 'step ruler' \
  'm drag 222 36 113 36; sleep 0.8' 'step right' 'm drag 73 36 153 36; sleep 0.8' 'step left' 'm click 300 575; sleep 0.5'
variant hanging hanging "$CELL"
variant hangrows hangrow "$CELL" 'm type iiiiiiiiiiiiiii' 'm key Tab; sleep 1; m type iiiiiiiiiiiiiiii' \
  'm key Tab; sleep 1; m type iiiiiiiiiiiiiiii'
variant edges edges "$CELL"
variant undo plain4 "$CELL" 'm key Tab' 'style B' 'step style' 'm key alt+z'
"$H/wn" stop > /dev/null
