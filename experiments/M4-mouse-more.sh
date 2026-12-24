#!/bin/bash
# M4: which characters a double click takes together, clicks in lines of other heights, a drag with
# Option, a drag after a triple click, and a drag beyond the window.
#
# WriteThen writes documents for most variants and WriteNow opens them; "#" or a letter typed after
# each click shows in the saved document (docs/M4/<v>.wn) what was selected. Each variant once after a
# fresh boot, logged (<v>.log; its line "opendoc" names the document) and photographed (M4-<v>).
#   chars1 to chars6   30 lines a document, "mm?mm" with for "?" the characters of Mac Roman that are
#              no letters a to z or digits, 27 or fewer in a document: a double click on the first m
#              of every line, and "#" typed over what it selected
#   on1 to on6         the same documents, the double clicks on the character between
#   pairs      joining characters between letters and digits, doubled, at a word's start and end
#   typed typedon      | ~ ^ ` and < between letters, a soft hyphen, a page number and a tab
#   high1 to high4     a click at x 600 in every row of pixels, from y 64 on, in lines of Geneva 12
#              and 24, of both, of 12 points with Flexible spacing of 32 and Fixed spacing of 32 and
#              10; the letters typed, a to z and round again, end up in the line the click took
#   within     clicks and double clicks in the room above the small letters of a line that also has
#              large ones, and in that above and below the text of a line with much spacing
# In three one-line paragraphs, an empty one and a fourth:
#   opt optback optword   a drag with Option held, over a few words, backwards, and on two lines
#   inside insideopt      a drag that starts in the selected text, without and with Option
#   shift      a click, and a drag with Shift from elsewhere
#   down up same empty below left     a triple click on the second paragraph and a drag to the third,
#              the first, within it, the empty one, far below the text and into the margin beside the third
#   thenshift  down, and then a Shift-click in the last paragraph
#   cell       a triple click in a table's cell and a drag to the next cell
# In a document of 80 lines:
#   scroll scrollnear scrollup   a press on a line and a drag below the window, to the window's last
#              row, and (two pages on) above the window, held there for five seconds (M4-<v>-1 to -5)
# More, after the first results:
#   arrows arrowsleft   Option-Right 44 times from the start of the document "tokens", Option-Left as often
#              from its end, "#" typed after each: whether the arrows' words are the double click's
#   noted notedon   a double click on a word right before a footnote reference, and on the reference
#   marked footmarked   a double click on a word right before a header's marker and between that and a
#              footer's, photographed (-1) and typed over
#   wrap24 wrap24clicks   in "high" a click at the end of the last line of 24 points and typing until it wraps,
#              photographed before and after each of the last letters (-1 to -4); a click before each of them
#   wrap12 wrapspaces   the same in the line of 12 points before it; there with words
#   dragbelow dragabove shiftbelow shiftabove   a drag to below the text, left of its last line's end, and,
#              with the page's top in the window, to above it; the same with a click and a Shift-click
#   notefirst  a double click on the first word of a note, and "#"
#   longword longwords   a paragraph 14 lines down, "m" typed until its line wraps, without and with spaces,
#              photographed before and after (-1, -2): does the window scroll?
#   clickword  the same without spaces, with a click at the line's right end before each of the last letters
#   arrows2 arrowsleft2   the arrows over more full stops, commas and apostrophes ("tokens2")
#   pairs2     double clicks at the start of more pairs with a comma, a full stop and an apostrophe
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/M4
SHARED=$LAB/shared/M4
SOURCES=$LAB/sources/M4
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
if [ ! -f "$SOURCES/tokens2" ]; then
  "$PY" - "$SOURCES" <<'PY'
import sys
out = sys.argv[1]
def write(name, lines):
    open(f"{out}/{name}.txt", "w", encoding="utf-8").write("\n".join(lines))
signs = [c for c in bytes(range(0x21, 0x100)).decode("mac_roman") if not (c.isascii() and c.isalnum()) and c not in "|~^`<\x7f"]
for n in range(6):
    write(f"chars{n + 1}", [f"mm{c}mm" for c in signs[27 * n:27 * n + 27]])
write("pairs", ["55.55", "55,55", "55-55", "55'55", "55’55", "55/55", "55:55", "m5.5m", "5m.m5", "mm.55", "55.mm", "55-mm",
                "mm-55", "mm..mm", "mm--mm", "mm-.mm", "mm.'mm", "mm-", "-mm", "mm.", ".mm", "’mm", "mm’", ".55", "é-é", "m-m-m-m",
                "m.m,m’m"])
tokens = ["$5 5% a$b a%b a -b c- d--e f-.g (h) 1.5 .6 7. 8,9 ,3", "j.k 1/2 m\u2019n \u2019o p\u2019 q~r s_t 1,a a,1 b.2 x\u00a0y \u00c9t\u00e9 \u00cale", "word^note"]
write("tokens", tokens)
write("tokens2", ["e.g. this mm.mm two .mm three ..mm four U.S.A. five m.m", "mm,55 six ,55 seven 55,mm eight mm.55 nine .55 ten 55.mm m",
                  "mm'mm 'mm' one m.5 m,5 5.m 5,m two mm,mm ,mm three mm.,mm"])
write("pairs2", ["mm,55", "m,5m", "55,mm", "$,55", "$.55", "-,55", "-.55", "55.$5", "55.-5", "55,$5", "55,-5", "mm'55", "55'mm", "$'mm",
                 "mm'$", "-'mm", "mm'-m", "mm\u00a0,55", "mm'.5", "mm.'5", "5.5.5.5", "5.5.", "5,5,", "mm''mm", "m\u2019n\u2019o", "mm.5,5"])
write("noted", ["alpha bravo^one", "charlie delta^two"])
high = ["mmm", "24|mmm", "mmm", "mmm<24|mmm>mmm", "mmm", "flexible=32|mmm", "mmm", "fixed=32|mmm", "fixed=10|mmm", "fixed=10|mmm", "mmm",
        "fixed=32 24|mmm", "mmm"]
write("high", high)
PY
  for f in "$SOURCES"/*.txt; do "$HERE/target/release/examples/wnrewrite" --marks "$f" "${f%.txt}"; done
fi
# Saving a document opened from there takes it away; there twice: see K4.
open() {
  local l from=${2:-M4}
  rm -f "$SHARED"/* "$SHARED"/.finf/*
  for l in l m; do
    cp "$LAB/sources/$from/$1" "$SHARED/$l"
    printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$l"
    head -c 22 /dev/zero >> "$SHARED/.finf/$l"
  done
  m close
  (unset M_LOG; "$H/opendoc" "Unix:M4:l" > /dev/null) || echo "$name: opendoc"
  printf 'opendoc\t%s\n' "$1" >> "$M_LOG"; sleep 2
}
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "M4-$name" > /dev/null
  "$H/savedoc" "M4 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
# Double clicks at x $1 in the lines from the first to line $2, and "#" typed over each.
lines() { local i; for i in $(seq 0 $(($2 - 1))); do m dclick "$1" $((72 + 16 * i)); sleep 0.4; m type '#'; sleep 0.4; done; }
# The character begins 22 pixels after x 73 and none is narrower than 3.
for i in 1 2 3 4 5 6; do variant chars$i "open chars$i" 'lines 76 27'; done
for i in 1 2 3 4 5 6; do variant on$i "open chars$i" 'lines 96 27'; done
variant pairs 'open pairs' 'lines 75 27'
TYPED='for c in "|" "~" "^" "\`" "<"; do m type "mm${c}mm"; m key Return; done; m type mm; m key alt+minus; m type mm; m key Return; m type mm; m menu 135 9 180 139; sleep 1; m type mm; m key Return; m type mm; m key Tab; sleep 0.5; m type mm'
variant typed "$TYPED" 'lines 76 8'
variant typedon "$TYPED" 'lines 96 7'
letters=abcdefghijklmnopqrstuvwxyz
rows() { local y; for y in $(seq "$1" "$2"); do m click 600 "$y"; sleep 0.3; m type "${letters:$(((y - 64) % 26)):1}"; sleep 0.3; done; }
variant high1 'open high' 'rows 64 134'
variant high2 'open high' 'rows 135 205'
variant high3 'open high' 'rows 206 276'
variant high4 'open high' 'rows 277 347'
# In "high" the lines' tops are at 64, 80, 112, 128, 160, 176, 208, 224, 256, 266, 276, 292 and 324, if they
# are as high as the core makes them: the line of both sizes from 128, that with Flexible spacing from 176.
variant within 'open high' 'm click 80 129' 'm type a' 'm click 80 158' 'm type b' 'm click 92 131' 'm type c' \
  'm dclick 80 178' 'm type d' 'm click 80 226' 'm type e' 'm dclick 80 254' 'm type f' 'm click 76 326' 'm type g'
TEXT='m type "Alpha bravo charlie delta echo."; m key Return; m type "Foxtrot golf hotel india."; m key Return; m type "Juliet kilo lima mike."; m key Return; m key Return; m type "Oscar papa quebec."'
MARK="m type '#'"
variant opt "$TEXT" 'm drag 100 72 200 72 super' "$MARK"
variant optback "$TEXT" 'm drag 200 72 100 72 super' "$MARK"
variant optword "$TEXT" 'm drag 100 72 160 104 super' "$MARK"
variant inside "$TEXT" 'm drag 80 72 200 72' 'm drag 120 72 170 88' "$MARK"
variant insideopt "$TEXT" 'm drag 80 72 200 72' 'm drag 120 72 170 88 super' "$MARK"
variant shift "$TEXT" 'm click 100 72' 'm drag 150 88 200 88 shift' "$MARK"
variant down "$TEXT" 'm tdrag 120 88 100 104' "$MARK"
variant up "$TEXT" 'm tdrag 120 88 100 72' "$MARK"
variant same "$TEXT" 'm tdrag 120 88 180 88' "$MARK"
variant empty "$TEXT" 'm tdrag 120 88 100 120' "$MARK"
variant below "$TEXT" 'm tdrag 120 88 100 300' "$MARK"
variant left "$TEXT" 'm tdrag 120 88 40 104' "$MARK"
variant thenshift "$TEXT" 'm tdrag 120 88 100 104' 'm sclick 100 136' "$MARK"
variant cell 'm key alt+shift+t; sleep 1.5; m dclick 368 331; m type 3; m key Tab; m type 2; m key Return; sleep 1' 'm type "Alpha bravo"; m key Return; m type charlie; m key Tab; m type delta' \
  'm click 300 500' 'm tdrag 90 75 260 75' "$MARK"
variant scroll 'open long K4' 'm draghold 150 104 150 590 5 M4-scroll'
variant scrollnear 'open long K4' 'm draghold 150 104 150 579 5 M4-scrollnear'
variant scrollup 'open long K4' 'm key Next; sleep 1; m key Next; sleep 1' 'm draghold 150 300 150 45 5 M4-scrollup'
variant arrows 'open tokens' 'm click 30 72; for i in $(seq 44); do m key super+Right; sleep 0.3; m type "#"; sleep 0.3; done'
variant arrowsleft 'open tokens' 'm click 300 500; for i in $(seq 44); do m key super+Left; sleep 0.3; m type "#"; sleep 0.3; done'
variant arrows2 'open tokens2' 'm click 30 72; for i in $(seq 48); do m key super+Right; sleep 0.3; m type "#"; sleep 0.3; done'
variant arrowsleft2 'open tokens2' 'm click 300 500; for i in $(seq 48); do m key super+Left; sleep 0.3; m type "#"; sleep 0.3; done'
variant pairs2 'open pairs2' 'lines 75 26'
variant noted 'open noted' 'm dclick 125 72; sleep 0.4; m type "#"'
variant notedon 'open noted' 'm dclick 142 72; sleep 0.4; m type "#"'
HEAD='m key alt+shift+h; sleep 1.5; m type Head; m key alt+d; sleep 1.5'
variant marked "m type 'Alpha bravo'" "$HEAD" "m type ' charlie'" 'm dclick 115 72; sleep 0.6; m shot M4-marked-1' 'm type "#"'
variant footmarked "m type 'Alpha '" "$HEAD" "m type bravo" "${HEAD/+h/+f}" "m type ' charlie'" 'm dclick 115 72; sleep 0.6; m shot M4-footmarked-1' 'm type "#"'
variant notefirst 'm type Alpha; m key alt+shift+n; sleep 1.5; m type "Note one"' 'm dclick 95 72; sleep 0.6; m shot M4-notefirst-1' 'm type "#"'
DOWN='for i in $(seq 14); do m key Return; done; sleep 0.5'
step() { m move 790 590; sleep 0.4; m shot "M4-$name$1" > /dev/null; }
variant dragbelow "$TEXT" 'm drag 150 88 80 300' "$MARK"
variant dragabove "$TEXT" 'm key Home; sleep 0.8' 'm drag 150 170 200 140' "$MARK"
variant shiftbelow "$TEXT" 'm click 150 88' 'm sclick 80 300' "$MARK"
variant shiftabove "$TEXT" 'm key Home; sleep 0.8' 'm click 150 170' 'm sclick 200 140' "$MARK"
ALPHA=mnopqrstuvwxyzabcdefghijklm
variant wrap24 'open high' 'm click 600 300' 'm type $ALPHA; step -1' 'm type n; step -2' 'm type o; step -3' 'm type p; step -4'
variant wrap24clicks 'open high' 'm click 600 300' 'm type $ALPHA; step -1' 'm click 600 300; m type n; step -2' 'm click 600 300; m type o; step -3' \
  'm click 600 300; m type p; step -4'
variant wrap12 'open high' 'm click 600 280' 'm type ${ALPHA}nopqrstuvwxyzabcdefghijklmnopqrstuvwxyza; step -1' 'for c in b c d e f g h i j k l m; do m type $c; sleep 0.2; done; step -2' \
  'm type nopqrstuvwxyz; step -3' 'm type abcdefg; step -4'
variant wrapspaces 'open high' 'm click 600 280' 'm type " mno pqr stu vwx yz ab cd ef gh ij kl mno pqr stu vwx yz abc"; step -1' 'm type " def ghi"; step -2' 'm type " jkl mno"; step -3' \
  'm type " pqr stu vw"; step -4'
variant longword "$DOWN" 'm type mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm; step -1' 'm type mmmmmmmm; step -2'
variant longwords "$DOWN" 'm type "mmm mmm mmm mmm mmm mmm mmm mmm mmm mmm"; step -1' 'm type " mmm mmm"; step -2'
variant clickword "$DOWN" 'm type mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm; step -1' \
  'for c in a b c d e f g h; do m click 600 296; sleep 0.3; m type $c; sleep 0.3; done; step -2'
"$H/wn" stop > /dev/null
