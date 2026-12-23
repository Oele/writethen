#!/bin/bash
# P16: date and time fields (Insert Date/Time… as Updating Marker) on paper. Each variant once,
# in a new document of a fresh WriteNow; the host's time is noted when the fields go in
# (docs/P16/<v>.times), the window photographed (P16-<v>-before), and after the clock's minute
# has moved on, photographed again (P16-<v>-after), printed to PostScript (docs/P16/<v>.ps)
# and saved (docs/P16/<v>.wn); the time just before printing goes in the times file too:
#   body    "On ", date marker, Return, "At ", time marker, Return, "Fixed ", fixed date
#   header  Insert New Header "Date ", date marker, " time ", time marker; Document View,
#           "Body"
#   shown   as body, with Show Markers on when printing
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/P16
m() { "$H/m" "$@"; }
view() { m key "$1"; sleep 1.5; }
format() { m menu 135 9 180 "$1"; sleep 0.8; }
# The Date/Time dialog's radio buttons: Date 363,186, Time 363,203, Fixed Text 363,227,
# Updating Marker 363,244 (MK1); it starts with its last choice, so each is clicked.
datetime() { format 155; sleep 1; for c in "$@"; do m click 363 "$c"; sleep 0.3; done; m key Return; sleep 1; }
date_marker() { datetime 186 244; }
time_marker() { datetime 203 244; }
fixed_date() { datetime 186 227; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  echo "fields $(date '+%Y-%m-%d %H:%M:%S')" > "$OUT/$name.times"
  for c in "$@"; do eval "$c"; sleep 0.4; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "P16-$name-before" > /dev/null
  # Wait until the minute has moved on by at least one.
  sleep $((62 - 10#$(date +%S))); sleep 60
  m move 790 590; sleep 0.5; m shot "P16-$name-after" > /dev/null
  echo "print $(date '+%Y-%m-%d %H:%M:%S')" >> "$OUT/$name.times"
  if "$H/printps" "P16 $name.ps" "$OUT/$name.ps"; then echo "$name printed"; else echo "$name: no PostScript"; fi
  "$H/savedoc" "P16 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
variant body "m type 'On '" "date_marker" "m key Return" "m type 'At '" "time_marker" \
  "m key Return" "m type 'Fixed '" "fixed_date"
variant header "view alt+shift+h" "m type 'Date '" "date_marker" "m type ' time '" "time_marker" \
  "view alt+d" "m type Body"
variant shown "m type 'On '" "date_marker" "m key Return" "m type 'At '" "time_marker" \
  "m key Return" "m type 'Fixed '" "fixed_date" "m key alt+y"
"$H/wn" stop > /dev/null
