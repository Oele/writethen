#!/bin/bash
# ST13: which styles Base this style on offers for a style that is there already, and what a
# choice does. Each variant in a new document after a fresh boot, logged (docs/ST13/<v>.log),
# photographed (ST13-<v>-*) and saved (<v>.wn). The styles are paragraph styles made of "Alpha",
# One based on Body Style, Two on One and Tre on Two, but where it says otherwise.
#   pops        Edit One: Base this style on and Next paragraph use held open, then Two's; ⌘.
#   moved       Edit One: Base: Header Style, OK
#   tonone      Edit One: Base: None, OK
#   otherbase   "Zig", 18 points and bold, based on none; "Kid" based on Zig; "Zma", 14 points and
#               bold, based on none; Edit Kid: Base: Zma, OK
#   nobase      One based on none; Edit One: Base held open, Body Style chosen, OK
#   own         One based on none; Edit Body Style: Base held open, ⌘.; Edit Header Style: the same
#   rename      One and Two, based on none; Edit One: "Uno" typed, OK
#   renametaken the same with "Two" typed; the alert's OK, "Uno" typed, OK
#   newtaken    New… with the name One a second time; the alert's OK, ⌘.
#   noname      New… with the name erased, OK; what is there then, ⌘. twice
#   prefixes    styles named Aab, Aa and Aaa, and Zo, Zoo and Zoom, made in this order, based on none:
#               how Edit/Delete Style sorts names that begin with another
#   otherkind   a character style with the name of a paragraph style, One
#   setsame     One of 18 points, based on none; Two based on it, its Size box checked, also 18
#               points; One made 14 points: does Two stay 18?
#   basegone    One, its Size box checked, 18 points; Two based on it, without a box; One deleted; Edit Two
#               photographed, ⌘.; then Body Style made 14 points: does Two stay 18?
#   chars       character styles Aye, of a bold 18-point word, and Bee, based on Aye; Edit Aye: Base
#               held open, ⌘.; Edit Bee: Base held open, None chosen, OK
#   importring  a source with One, 18 points, based on none, and Two, based on One; a new document
#               with Two, based on none, and One, 14 points, based on Two; Import Styles… from the
#               source: does One stay based on Two, and does Two become based on One?
#   importnext  a source with One and Two, whose Next paragraph use is One; a new document with One
#               and Two without; Import Styles…; Edit Two: Next paragraph use held open
#   importkey   a source with One, 18 points, ⌘5; a new document with Uno, 14 points and the same key, and "Alpha" in
#               Body Style; Import Styles…; ⌘5; both styles' dialogs photographed, ⌘.
#   pastekey    the same source, copied; a new document with Uno as above and "Alpha" in Body Style, and a second
#               paragraph into which the copy is pasted; a click in "Alpha", ⌘5; the dialogs as above
#   insertkey   the same source; a new document with Uno and "Alpha" as above; Insert Document/Graphic… below "Alpha";
#               a click in "Alpha", ⌘5; the dialogs as above
#   nextgone    One, and Two with One as its Next paragraph use; One deleted; Edit Two: Next
#               paragraph use held open, ⌘.
#   nextbetween "Alpha" and "Charlie"; Alpha in One, 18 points, with Header Style as its Next paragraph
#               use; Return behind Alpha: what the empty line between them has
#   nexthand    the same with Alpha alone, made bold and right-aligned by hand before Return, and "Bravo"
#   nextcell    "Alpha" in One, 18 points, with Table Style as its next and the key ⌘5; a table below it, with
#               "Bravo" in its first cell; ⌘5, Return behind it and "Charlie"
#   ringfile    the file of moved with One's record saying that it is based on Tre, so that the three
#               are based on each other in a ring; opened, the Paragraph Styles submenu held open,
#               Edit/Delete Style (ST13-ringfile-list), Size ▸ 18 in Body Style's dialog, OK
# Edit/Delete Style lists the styles 16 pixels apart from Body Style's at y 173.
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ST13
m() { "$H/m" "$@"; }
size() { m menu 293 9 320 "$1"; sleep 0.8; }
shot() { m move 790 590; sleep 0.5; m shot "ST13-$name-$1" > /dev/null; }
held() { m popup "$1" "$2" "ST13-$name-$3" > /dev/null; sleep 0.5; }
OK='m key Return; sleep 1.5'
CANCEL='m key alt+period; sleep 1.5'
# pnew NAME Y [SIZE]: a new paragraph style based on the pop-up's item at Y (272: None).
pnew() {
  m submenu 200 9 240 123 410 123; sleep 1.5
  m type "$1"; sleep 0.3
  if [ "$2" != 272 ]; then m pick 383 272 383 "$2"; sleep 0.8; fi
  if [ -n "${3:-}" ]; then size "$3"; fi
  m key Return; sleep 1.5
}
edit() { m key shift+alt+e; sleep 2; m click 260 "$1"; sleep 0.5; m click 396 352; sleep 2; }
RIGHT='m click 73 36; sleep 0.8; m click 168 53; sleep 0.8'
CHAIN='pnew One 304; pnew Two 368; pnew Tre 384'
importing() { OPENDOC_MENU="200 9 240 203" "$H/opendoc" "Macintosh HD:ST13 source"; sleep 2; }
inserting() { OPENDOC_MENU="53 9 80 59" "$H/opendoc" "Macintosh HD:ST13 source"; sleep 2; }
# after_one NAME: a new paragraph style based on none, with One next.
after_one() {
  m submenu 200 9 240 123 410 123; sleep 1.5
  m type "$1"; sleep 0.3
  m pick 383 251 383 363; sleep 0.8
  m key Return; sleep 1.5
}
source_doc() {
  m type Source; sleep 0.3
  eval "$1"
  "$H/savedoc" "ST13 source" "$OUT/source-$name.wn" > /dev/null
  m close; sleep 1
  m new
}
ring_file() {
  local shared=${WRITETHEN_LAB:?}/shared/ST13
  mkdir -p "$shared/.finf"
  "${WRITETHEN_PYTHON:-python3}" -I - "$OUT/moved.wn" "$shared/ring" <<'P'
import sys
data = bytearray(open(sys.argv[1], "rb").read())
def record(name):  # a style's record has its name at 0x24
    at = data.index(bytes([len(name)]) + name) - 0x24
    assert data.count(bytes([len(name)]) + name) == 1 and data[at + 0x1c:at + 0x1e] == b"\0\x24"
    return at
one, two, tre = record(b"One"), record(b"Two"), record(b"Tre")
assert data[two + 2] == data[one + 3] and data[tre + 2] == data[two + 3]
data[one + 2] = data[tre + 3]
open(sys.argv[2], "wb").write(data)
P
  printf 'nX^2nX^n\001\000' > "$shared/.finf/ring"; head -c 22 /dev/zero >> "$shared/.finf/ring"
  m close; "$H/opendoc" Unix:ST13:ring; sleep 2
}
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  shot after
  "$H/savedoc" "ST13 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  m key shift+alt+e; sleep 2; shot list
  echo "$name done"
}
mkdir -p "$OUT"
variant pops 'm type Alpha' "$CHAIN" 'edit 237' 'shot one' 'held 383 272 base' 'held 383 251 next' "$CANCEL" \
  'edit 253' 'held 383 272 two' "$CANCEL"
variant moved 'm type Alpha' "$CHAIN" 'edit 237' 'm pick 383 272 383 320' 'shot chosen' "$OK"
variant tonone 'm type Alpha' "$CHAIN" 'edit 237' 'm pick 383 272 383 240' 'shot chosen' "$OK"
variant otherbase 'm type Alpha' 'm key alt+a alt+b' 'pnew Zig 272 91' 'pnew Kid 384' 'pnew Zma 272 75' \
  'edit 269' 'held 383 272 base' 'm pick 383 272 383 288' 'shot chosen' "$OK"
variant nobase 'm type Alpha' 'pnew One 272' 'edit 253' 'shot one' 'held 383 272 base' \
  'm pick 383 272 383 304' 'shot chosen' "$OK"
variant own 'm type Alpha' 'pnew One 272' 'edit 173' 'shot body' 'held 383 272 bodybase' "$CANCEL" \
  'edit 221' 'held 383 272 headerbase' "$CANCEL"
variant rename 'm type Alpha' 'pnew One 272' 'pnew Two 272' 'edit 253' 'm type Uno' 'shot typed' "$OK"
variant renametaken 'm type Alpha' 'pnew One 272' 'pnew Two 272' 'edit 253' 'm type Two' "$OK" 'shot ok' "$OK" \
  'shot again' 'm type Uno' "$OK"
variant newtaken 'm type Alpha' 'pnew One 272' 'pnew One 272' 'shot ok' "$OK" 'shot again' "$CANCEL"
variant noname 'm type Alpha' 'm submenu 200 9 240 123 410 123; sleep 1.5' 'm key BackSpace' "$OK" 'shot ok' \
  "$CANCEL" "$CANCEL"
variant prefixes 'm type Alpha' 'pnew Aab 272; pnew Aa 272; pnew Aaa 272; pnew Zo 272; pnew Zoo 272; pnew Zoom 272'
variant otherkind 'm type Alpha' 'pnew One 272' 'm submenu 200 9 240 139 410 139; sleep 1.5; m type One' "$OK" 'shot ok'
variant setsame 'm type Alpha' 'pnew One 272 91' \
  'm submenu 200 9 240 123 410 123; sleep 1.5; m type Two; m pick 383 272 383 384; sleep 0.8' \
  'm click 238 314' 'shot box' "$OK" 'edit 253' 'size 75' "$OK"
variant basegone 'm type Alpha' \
  'm submenu 200 9 240 123 410 123; sleep 1.5; m type One; m pick 383 272 383 304; sleep 0.8; m click 238 314' 'size 91' \
  'shot one' "$OK" 'pnew Two 368' 'm key shift+alt+e; sleep 2' 'm click 260 237' 'shot listed' 'm click 324 352; sleep 1' \
  'edit 253' 'shot two' "$CANCEL" 'edit 173' 'size 75' 'shot body' "$OK"
variant chars "m type 'Alpha bravo charlie.'" 'm dclick 125 70; m key alt+b; sleep 0.5; size 91' \
  'm submenu 200 9 240 139 410 139; sleep 1.5; m type Aye' "$OK" 'm dclick 190 70' \
  'm submenu 200 9 240 139 410 139; sleep 1.5; m type Bee; m pick 347 251 347 283' "$OK" \
  'edit 269' 'held 347 251 base' "$CANCEL" 'edit 285' 'held 347 251 second' 'm pick 347 251 347 219' \
  'shot chosen' "$OK"
variant importring 'source_doc "pnew One 272 91; pnew Two 384"' 'm type Alpha' 'pnew Two 272' 'pnew One 384 75' 'importing'
variant importnext 'source_doc "pnew One 272 91; after_one Two"' 'm type Alpha' 'pnew One 272' 'pnew Two 272' \
  'importing' 'edit 269' 'held 383 251 next' "$CANCEL"
variant nextgone 'm type Alpha' 'pnew One 272' 'after_one Two' 'm key shift+alt+e; sleep 2' 'm click 260 253' \
  'm click 324 352; sleep 1' 'edit 253' 'held 383 251 next' "$CANCEL"
# new18 Y [K]: One of 18 points, its Next paragraph use at Y, and its ⌘ Key at K.
new18() {
  m submenu 200 9 240 123 410 123; sleep 1.5
  m type One; size 91
  m pick 383 251 383 "$1"; sleep 0.8
  if [ -n "${2:-}" ]; then m pick 265 229 265 "$2"; sleep 0.8; fi
  m key Return; sleep 1.5
}
variant nextbetween 'm type Alpha; m key Return; m type Charlie' 'm click 80 70' 'new18 330' 'm click 300 75' 'm key Return'
variant nexthand 'm type Alpha' 'new18 330' 'm key alt+a alt+b' "$RIGHT" 'm click 595 75' 'm key Right Right Right Right Right' 'shot hand' 'm key Return' 'm type Bravo'
KEYED='m submenu 200 9 240 123 410 123; sleep 1.5'
FIVE='m pick 265 229 265 260; sleep 0.8'
variant importkey "source_doc '$KEYED; m type One; size 91; $FIVE; $OK'" 'm type Alpha' "$KEYED" 'm type Uno' 'size 75' "$FIVE" \
  "$OK" 'm submenu 200 9 240 123 410 171; sleep 1; shot body' 'importing' 'shot imported' 'm key alt+5; sleep 1' 'shot pressed' \
  'edit 237' 'shot first' "$CANCEL" 'edit 253' 'shot second' "$CANCEL" 'edit 269' 'shot third' "$CANCEL"
variant pastekey "source_doc '$KEYED; m type One; size 91; $FIVE; $OK; m key alt+a alt+c'" 'm type Alpha' "$KEYED" 'm type Uno' \
  'size 75' "$FIVE" "$OK" 'm submenu 200 9 240 123 410 171; sleep 1' 'm click 300 75' 'm key Return alt+v; sleep 1' 'shot pasted' \
  'm click 300 75; sleep 1; m key alt+5; sleep 1' 'shot pressed' 'edit 253' 'shot second' "$CANCEL" 'edit 269' 'shot third' "$CANCEL"
variant insertkey "source_doc '$KEYED; m type One; size 91; $FIVE; $OK'" 'm type Alpha' "$KEYED" 'm type Uno' 'size 75' "$FIVE" \
  "$OK" 'm submenu 200 9 240 123 410 171; sleep 1' 'm click 300 75' 'm key Return' 'inserting' 'shot inserted' \
  'm click 300 75; sleep 1; m key alt+5; sleep 1' 'shot pressed' 'edit 253' 'shot second' "$CANCEL" 'edit 269' 'shot third' "$CANCEL"
variant nextcell 'm type Alpha' 'new18 346 260' 'm click 300 75' 'm key shift+alt+t; sleep 1.5; m key Return; sleep 1.5' \
  'm click 100 100' 'm type Bravo' 'shot cell' 'm key alt+5' 'm key Right' 'm key Return' 'm type Charlie'
variant ringfile 'ring_file' 'shot open' 'm hold 200 9 ST13-ringfile-menu 240 123 > /dev/null' \
  'm key shift+alt+e; sleep 2' 'shot list' 'm click 260 173; m click 396 352; sleep 2' 'size 91' "$OK"
"$H/wn" stop > /dev/null
