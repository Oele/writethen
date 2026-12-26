export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
dclick 400 248
wait 4
wins
shot x1
right 720 743
wait 1.5
shot x2
key esc esc
wait 0.5
key ctrl+n
wait 2.5
tofront Documenten
wait 0.5
size 0 0 500 400
wins
tofront Naamloos
size 420 100 600 600
wait 0.5
tofront Documenten
wait 0.5
shot x3
drag 270 178 700 400
wait 2.5
shot x4
wins
H

exit 0
