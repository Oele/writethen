export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
key enter
wait 0.8
wins
tofront Naamloos –
wait 0.8
shot c0
key enter
wait 0.8
wins
type  Verder schrijven.
wait 0.4
shot c1
key ctrl+q
wait 1.5
shot c2
wins
press front :: Annuleren
wait 1
shot c3
wins
key ctrl+q
wait 1.2
press front :: Niet opslaan
wait 1.5
shot c4
wins
H

exit 0
