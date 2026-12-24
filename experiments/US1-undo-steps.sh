#!/bin/bash
# US1: which commands are a step for Undo, what the Edit menu calls them, and which of them end a
# Typing step. Each variant after a fresh boot in a new document, its actions logged (docs/US1/<v>.log);
# then the Edit menu is photographed (US1-<v>-menu), Command-Z pressed, the window and the menu
# photographed again (US1-<v>, US1-<v>-after), "#" typed to show the insertion point or selection, and
# the document saved (<v>.wn).
#
# b...: "Alpha" is typed, then something is done, then " bravo" is typed. When one Command-Z takes both
# away, what was done does not end a Typing step.
#   bcopy      Command-C with nothing selected; bcut: Command-X; bcopyruler: Command-1; bcopyfss:
#              Command-3; bpastefss: Command-3 and Command-4
#   binvis     Show Invisibles; bmarkers: Show Markers; bgraphics: Hide Graphics; bdoc: Document View;
#              bgoto: Go to Selection; bruler: Command-R; bscroll: a click on the scroll bar's arrow
#   bsave      File > Save As; bcount: Count… and Return; bfind: Find of "zzz", which is not there, and
#              the window closed; bfindshut: the window opened and closed; bsetup: Page Setup… and Cancel;
#              bclip: the Clipboard shown and closed; bdate: Insert Date/Time… and Cancel; bprefs:
#              WriteNow Preferences… and Cancel; bwindow: a new document opened and closed
#   bsame      a click where the insertion point is; bright: the right arrow at the text's end;
#              bselall: Select All and the right arrow; bwait: 20 seconds
#   bbold      Command-B; bboldtwice: twice; bplain: Command-T; bsize: Size > 18; bfont: Font > Times;
#              bstyle: the paragraph style Header Style
#   bhyphen    a soft hyphen; bpagenum: Insert Page #; bbreak: a page break; bdelend: forward delete at
#              the text's end; bpaste: "Alpha" copied before, and pasted after " bravo", " charlie" after it
# n...: what the menu says after
#   nnothing   Delete in an empty document; nselall: Select All; ncopy: "bravo" copied; nclear: "bravo"
#              cleared; ndelstart: Delete at the text's start, after typing
#   nsetup     Page Setup… changed to landscape; nsetuptyping: "Alpha", landscape, " bravo"
#   nhyphen npagenum ndate npage ncolumn nfooter ntable   the Format menu's inserts
#   nkeep      Keep on Same Page; nallow: and Allow to Cross Page
#   ncenter    Command-Shift-C, which WriteNow's help gives for centring; ncenterright: and Command-Shift-R
#   nlarger2   "bravo" made larger twice; nraise2: raised twice
#   nbold2     "bravo" bold, then italic
#   nother     "Alpha", then "Bravo" typed in a second document, and the first one in front again
# j...: a command and typing right after it: does one Command-Z take both? (b... showed that it does after a
# soft hyphen, a page number and a page break.) "Alpha bravo charlie." or "Alpha" first:
#   jcut jclear jbold jcopy jpaste   "bravo" chosen and that done, then "X" typed
#   jdate jcolumn jnote jcenter jkeep   after "Alpha", then " bravo" typed
#   jhyphen2   two soft hyphens after "Alpha" and nothing typed; jhyphen1: one
#   jbackhyphen  a soft hyphen and Delete
# s...: where a Shift-click starts the selection; "Alpha bravo charlie delta", "#" typed after it, no Undo
#   stype      a click in "bravo", "X" typed, a Shift-click in "delta"; stypeleft: in "Alpha"; sdel: with
#              Delete instead of "X"; sreturn: with Return; spaste: with Paste
#   sfresh     a Shift-click in "bravo" right after typing the text
#   sundo      as stype, with Command-Z before the Shift-click; sarrow: with two left arrows
#   sbold      "bravo" double-clicked and Command-B, a Shift-click in "delta"; sboldleft: in "Alpha"
#   scut       "bravo" double-clicked and cut, a Shift-click in "delta"
#   skeys      as stype, then Shift and the right arrow, and a Shift-click in "delta"
#   sdtype     "bravo" double-clicked and "X" typed, a Shift-click in "delta"; sdright: with the right
#              arrow instead of "X"; sdcopy: with Copy; stbold: "bravo" triple-clicked and Command-B, a
#              Shift-click in the second paragraph
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/US1
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.3; done; }
quiet() { local log=${M_LOG:-}; unset M_LOG; "$@"; export M_LOG=$log; }
mkdir -p "$OUT"
ONLY=" $* "
wanted() { [ "$ONLY" = "  " ] || [[ "$ONLY" == *" $1 "* ]]; }
begin() {
  name=$1
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
}
run() { local c; for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done; }
finish() {
  m type '#'; sleep 0.5; unset M_LOG
  "$H/savedoc" "US1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
undone() { # undone NAME COMMAND...: the commands, then Undo
  wanted "$1" || return 0
  begin "$1"; shift; run "$@"
  m move 790 590; sleep 0.5; m hold 91 9 "US1-$name-menu" > /dev/null; sleep 0.5
  k alt+z; sleep 1
  m move 790 590; sleep 0.5; m shot "US1-$name" > /dev/null
  m hold 91 9 "US1-$name-after" > /dev/null; sleep 0.5
  finish
}
selected() { # selected NAME COMMAND...: the commands, without Undo
  wanted "$1" || return 0
  begin "$1"; shift; run "$@"
  m move 790 590; sleep 0.5; m shot "US1-$name" > /dev/null
  finish
}
between() { local v=$1; shift; undone "$v" 'm type Alpha' "$@" 'm type " bravo"'; }
format() { m menu 135 9 180 "$1"; sleep 1; }
edit() { m menu 91 9 150 "$1"; sleep 1; }
landscape() { k alt+shift+u; sleep 3; m click 427 159; sleep 0.5; m click 603 44; sleep 3; }

between bcopy 'k alt+c'
between bcut 'k alt+x'
between bcopyruler 'k alt+1'
between bcopyfss 'k alt+3'
between bpastefss 'k alt+3 alt+4'
between binvis 'k alt+semicolon'
between bmarkers 'k alt+y'
between bgraphics 'm menu 382 9 382 155; sleep 1'
between bdoc 'k alt+d; sleep 1'
between bgoto 'm menu 382 9 382 187; sleep 1'
between bruler 'k alt+r; sleep 1'
between bscroll 'quiet m click 621 580; sleep 1; quiet m click 621 66; sleep 1'
between bsave 'quiet "$H/savedoc" "US1 first" "$OUT/first-$name.wn" > /dev/null'
between bcount 'edit 219; sleep 1; quiet m shot US1-bcount-count > /dev/null; k Return; sleep 1'
between bfind 'k alt+f; sleep 1; m type zzz; k Return; sleep 1; quiet m shot US1-bfind-find > /dev/null; k Return; sleep 1; k alt+w; sleep 1'
between bfindshut 'k alt+f; sleep 1; k alt+w; sleep 1'
between bsetup 'k alt+shift+u; sleep 3; k alt+period; sleep 1'
between bclip 'edit 267; sleep 1; quiet m shot US1-bclip-clip > /dev/null; k alt+w; sleep 1'
between bdate 'format 155; k alt+period; sleep 1'
between bprefs 'm menu 53 9 80 283; sleep 1; quiet m shot US1-bprefs-prefs > /dev/null; k alt+period; sleep 1'
between bwindow 'quiet m key alt+n; sleep 2; quiet m key alt+w; sleep 2'
between bsame 'm click 108 72'
between bright 'k Right'
between bselall 'k alt+a Right'
between bwait 'sleep 20'
between bbold 'k alt+b'
between bboldtwice 'k alt+b alt+b'
between bplain 'k alt+t'
between bsize 'm menu 293 9 320 91; sleep 0.8'
between bfont 'm menu 252 9 290 155; sleep 0.8'
between bstyle 'm submenu 200 9 240 123 410 219; sleep 1'
between bhyphen 'k alt+minus'
between bpagenum 'format 139'
between bbreak 'k alt+shift+b; sleep 1'
between bdelend 'k Delete'
undone bpaste "m type 'Alpha '" 'm dclick 90 72' 'k alt+c' 'm click 400 72' "m type 'bravo '" 'k alt+v' "m type ' charlie'"

TEXT="m type 'Alpha bravo charlie.'"
undone nnothing 'k BackSpace'
undone nselall "$TEXT" 'k alt+a'
undone ncopy "$TEXT" 'm dclick 129 72' 'k alt+c'
undone nclear "$TEXT" 'm dclick 129 72' 'edit 107'
undone ndelstart "$TEXT" 'm click 73 72' 'k BackSpace'
undone nsetup "$TEXT" landscape
undone nsetuptyping 'm type Alpha' landscape 'm type " bravo"'
undone nhyphen "$TEXT" 'm click 129 72' 'k alt+minus'
undone npagenum "$TEXT" 'format 139'
undone ndate "$TEXT" 'format 155; k Return; sleep 1'
undone npage "$TEXT" 'm click 129 72' 'k alt+shift+b; sleep 1'
undone ncolumn "$TEXT" 'm click 129 72' 'format 251'
undone nfooter "$TEXT" 'k alt+shift+f; sleep 1.5'
undone ntable "$TEXT" 'k alt+shift+t; sleep 1.5' 'k Return; sleep 1'
undone nkeep "$TEXT" 'k alt+shift+k; sleep 1'
undone nallow "$TEXT" 'k alt+shift+k; sleep 1' 'k alt+shift+a; sleep 1'
undone ncenter "$TEXT" 'k alt+shift+c; sleep 1'
undone ncenterright "$TEXT" 'k alt+shift+c; sleep 1' 'k alt+shift+r; sleep 1'
undone nlarger2 "$TEXT" 'm dclick 129 72' 'k alt+k alt+k'
undone nraise2 "$TEXT" 'm dclick 129 72' 'k alt+h alt+h'
undone nbold2 "$TEXT" 'm dclick 129 72' 'k alt+b alt+i'
undone nother 'm type Alpha' 'quiet m key alt+n; sleep 2; quiet m type Bravo; quiet m key alt+equal; sleep 2'

undone jcut "$TEXT" 'm dclick 129 72' 'k alt+x' 'm type X'
undone jclear "$TEXT" 'm dclick 129 72' 'edit 107' 'm type X'
undone jbold "$TEXT" 'm dclick 129 72' 'k alt+b' 'm type X'
undone jcopy "$TEXT" 'm dclick 129 72' 'k alt+c' 'm type X'
undone jpaste "$TEXT" 'm dclick 90 72' 'k alt+c' 'm dclick 129 72' 'k alt+v' 'm type X'
undone jdate 'm type Alpha' 'format 155; k Return; sleep 1' 'm type " bravo"'
undone jcolumn 'm type Alpha' 'format 251' 'm type " bravo"'
undone jnote 'm type Alpha' 'k alt+shift+n; sleep 1.5' 'm type " bravo"'
undone jcenter 'm type Alpha' 'k alt+shift+c; sleep 1' 'm type " bravo"'
undone jkeep 'm type Alpha' 'k alt+shift+k; sleep 1' 'm type " bravo"'
undone jhyphen2 'm type Alpha' 'k alt+minus alt+minus'
undone jhyphen1 'm type Alpha' 'k alt+minus'
undone jbackhyphen 'm type Alpha' 'k alt+minus BackSpace'

LONG="m type 'Alpha bravo charlie delta'"
selected stype "$LONG" 'm click 129 72' 'm type X' 'm sclick 210 72'
selected stypeleft "$LONG" 'm click 129 72' 'm type X' 'm sclick 90 72'
selected sdel "$LONG" 'm click 129 72' 'k BackSpace' 'm sclick 210 72'
selected sreturn "$LONG" 'm click 129 72' 'k Return' 'm sclick 90 88'
selected spaste "$LONG" 'm dclick 90 72' 'k alt+c' 'm click 129 72' 'k alt+v' 'm sclick 240 72'
selected sfresh "$LONG" 'm sclick 129 72'
selected sundo "$LONG" 'm click 129 72' 'm type X' 'k alt+z' 'm sclick 210 72'
selected sarrow "$LONG" 'm click 129 72' 'm type X' 'k Left Left' 'm sclick 210 72'
selected sbold "$LONG" 'm dclick 129 72' 'k alt+b' 'm sclick 210 72'
selected sboldleft "$LONG" 'm dclick 129 72' 'k alt+b' 'm sclick 90 72'
selected scut "$LONG" 'm dclick 129 72' 'k alt+x' 'm sclick 170 72'
selected sdtype "$LONG" 'm dclick 129 72' 'm type X' 'm sclick 170 72'
selected sdright "$LONG" 'm dclick 129 72' 'k Right' 'm sclick 210 72'
selected sdcopy "$LONG" 'm dclick 129 72' 'k alt+c' 'm sclick 210 72'
selected stbold "$LONG; k Return; m type 'Echo foxtrot'; k Return; m type Golf" 'm tclick 129 72' 'k alt+b' 'm sclick 90 88'
selected skeys "$LONG" 'm click 129 72' 'm type X' 'k shift+Right shift+Right' 'm sclick 210 72'
"$H/wn" stop > /dev/null
