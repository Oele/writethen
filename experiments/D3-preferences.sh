#!/bin/bash
# D3: File ▸ WriteNow Preferences… (its picture: D1): what straight quotation marks, centimetres
# and Page Setup's Ruler Reduction do. Pictures D3-<variant>-<n> after the steps named "shot";
# all but values, cmsetup and bounds are saved as docs/D3/<variant>.wn. Each after a fresh boot.
#   straight    "a" 'b' typed with the curly marks of the start, then straight ones chosen, then
#               "c" 'd' typed, then a new document with "e" (its picture only)
#   cm          centimetres: the ruler; active; the left margin dragged from 73 to 112, the first
#               line from 73 below it, a tab from 145 to 183, a new tab to 330
#   cmgrid      centimetres: eleven left tabs dragged out of their well to x 170, 181, … 280
#   cmgrid2     the same to 300, 313, … 430
#   cmsetup     centimetres, then Page Setup…
#   values      Page Setup's Ruler Reduction: 99, 95, 90, 85, 81, 75, 70, 60, 101 and 110 tried in
#               turn, each with OK and then ⌘. in case it was refused
#   again       Ruler Reduction 80, OK, a picture, OK again, a picture; ⌘. in case it is still open
#   reduced     Reduce or Enlarge 80 and Ruler Reduction 80, OK, a picture, OK again, a picture
#   reduce      Reduce or Enlarge 80 alone, OK: the ruler; then Page Setup… again
#   seventy     Ruler Reduction 70, OK twice, saved; then
#   back        100 again, OK twice, saved as back.wn (runs with seventy)
#   bounds      0, 5, 15, 200, 255, 300 and 999 tried as in values
#   ruler80     Ruler Reduction 80, then tabs out of the well to x 170, 181, … 280
#   mixed       eleven tabs as in ruler80 at 100 %, then Ruler Reduction 70, saved as mixed70.wn, then
#               100 again, saved as mixed100.wn, then 110, saved as mixed110.wn
#   ruler70     the same with 70
#   cm70        centimetres with Ruler Reduction 70, and tabs as in ruler80
#   limits      5, 10, 300, 500 and 999, each with OK twice and then ⌘. in case the dialog is still
#               open; saved after each as limits5.wn, limits10.wn, …
# In the variants so far one click and four Deletes empty the field: from "100" its last 0 stayed.
#   clean1      99, 95, 81, 75, 49 and 50 typed over the number selected with a double click: a
#               picture, OK, a picture, and ⌘. in case the dialog is still open; saved after each
#               as clean99.wn, …
#   clean2      the same with 255, 299, 301, 400, 999 and 0
#   clean3      the same with 40, 30, 25, 24, 20 and 10
#   binding     Ruler Reduction 50, then a left binding margin of 1 in.; Return answers the alert
#               about the narrower column
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/D3
m() { "$H/m" "$@"; }
ONLY=" $* "
wanted() { [ "$ONLY" = "  " ] || [[ "$ONLY" == *" $1 "* ]]; }
begin() { name=$1; n=0; "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; }
shot() { n=$((n + 1)); m move 790 590; sleep 0.5; m shot "D3-$name-$n" > /dev/null; }
prefs() { m menu 53 9 80 283; sleep 2; m click "$1" "$2"; sleep 0.5; shot; m click 535 367; sleep 1.5; }
setup() { # a value for Ruler Reduction, OK
  m key alt+shift+u; sleep 3; m click 528 310; sleep 0.3
  m key BackSpace BackSpace BackSpace BackSpace; sleep 0.3; m type "$1"; sleep 0.3; m click 603 44; sleep 2
}
saved() { "$H/savedoc" "D3 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"; }
mkdir -p "$OUT"
if wanted straight; then
  begin straight
  m type "\"a\" 'b' "; sleep 0.5; prefs 451 169
  m type "\"c\" 'd'"; sleep 0.5; shot; saved
  m close; m new; m type '"e"'; sleep 0.5; shot
  echo "$name done"
fi
if wanted cm; then
  begin cm
  m type Alpha; sleep 0.5; prefs 451 189; shot
  m click 150 30; sleep 0.8; shot
  m drag 73 36 112 36; sleep 0.8; shot
  m drag 112 41 90 41; sleep 0.8; shot
  m drag 145 36 183 36; sleep 0.8; m drag 227 53 330 36; sleep 0.8; shot
  m click 300 300; sleep 0.8; saved
  echo "$name done"
fi
grid() { # the first tab's x and the step to the next
  local i
  m click 150 30; sleep 0.8
  for i in 0 1 2 3 4 5 6 7 8 9 10; do m drag 227 53 $(( $1 + i * $2 )) 36; sleep 0.6; done
  shot; m click 300 300; sleep 0.8; saved
  echo "$name done"
}
if wanted cmgrid; then begin cmgrid; m type Alpha; prefs 451 189; grid 170 11; fi
if wanted cmgrid2; then begin cmgrid2; m type Alpha; prefs 451 189; grid 300 13; fi
if wanted cmsetup; then
  begin cmsetup
  prefs 451 189; m key alt+shift+u; sleep 3; shot
  echo "$name done"
fi
if wanted values; then
  begin values
  m type Alpha; sleep 0.5
  for v in 99 95 90 85 81 75 70 60 101 110; do setup "$v"; shot; m key alt+period; sleep 1.2; done
  echo "$name done"
fi
field() { m click "$1" "$2"; sleep 0.3; m key BackSpace BackSpace BackSpace BackSpace; sleep 0.3; m type "$3"; sleep 0.3; }
ok() { m click 603 44; sleep 2; shot; }
if wanted again; then
  begin again
  m type Alpha; sleep 0.5; m key alt+shift+u; sleep 3; field 528 310 80; ok; ok
  m key alt+period; sleep 1.2; shot; saved
  echo "$name done"
fi
if wanted reduced; then
  begin reduced
  m type Alpha; sleep 0.5; m key alt+shift+u; sleep 3; field 394 121 80; field 528 310 80; ok; ok
  m key alt+period; sleep 1.2; shot; saved
  echo "$name done"
fi
if wanted reduce; then
  begin reduce
  m type Alpha; sleep 0.5; m key alt+shift+u; sleep 3; field 394 121 80; ok; saved
  m key alt+shift+u; sleep 3; shot; m key alt+period; sleep 1.2
  echo "$name done"
fi
reduction() { m key alt+shift+u; sleep 3; field 528 310 "$1"; ok; ok; }
if wanted seventy; then
  begin seventy
  m type Alpha; sleep 0.5; reduction 70; saved
  name=back; reduction 100; saved
  echo "$name done"
fi
if wanted bounds; then
  begin bounds
  m type Alpha; sleep 0.5
  for v in 0 5 15 200 255 300 999; do setup "$v"; shot; m key alt+period; sleep 1.2; done
  echo "$name done"
fi
if wanted ruler80; then begin ruler80; m type Alpha; sleep 0.5; reduction 80; grid 170 11; fi
if wanted ruler70; then begin ruler70; m type Alpha; sleep 0.5; reduction 70; grid 170 11; fi
if wanted mixed; then
  begin mixed; m type Alpha; sleep 0.5; grid 170 11
  for v in 70 100 110; do name=mixed$v; reduction "$v"; sleep 1; saved; done
  echo "mixed done"
fi
if wanted cm70; then
  begin cm70; m type Alpha; sleep 1; prefs 451 189; shot; reduction 70; grid 170 11
fi
if wanted limits; then
  begin limits; m type Alpha; sleep 0.5
  for v in 5 10 300 500 999; do name=limits$v; n=0; reduction "$v"; m key alt+period; sleep 1.2; shot; saved; done
  echo "limits done"
fi
over() { m dclick "$1" "$2"; sleep 0.3; m type "$3"; sleep 0.3; }
clean() {
  m type Alpha; sleep 0.5
  for v in "$@"; do
    name=clean$v; n=0; m key alt+shift+u; sleep 3; over 520 310 "$v"; shot; ok; m key alt+period; sleep 1.2; saved
  done
  echo "$* done"
}
if wanted clean1; then begin clean1; clean 99 95 81 75 49 50; fi
if wanted clean2; then begin clean2; clean 255 299 301 400 999 0; fi
if wanted clean3; then begin clean3; clean 40 30 25 24 20 10; fi
if wanted binding; then
  begin binding; m type Alpha; sleep 0.5; m key alt+shift+u; sleep 3; over 520 310 50; ok
  m key alt+shift+u; sleep 3; over 451 241 1; shot; ok; m key Return; sleep 1; shot; saved
  echo "binding done"
fi
"$H/wn" stop > /dev/null
