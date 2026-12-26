export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
key ctrl+p
wait 3
press front :: Meer instellingen
wait 2
key esc
wait 1
press front :: Afdrukken
wait 3
type Na instellingen⏎
wait 3
key ctrl+p
wait 3
press front :: Afdrukken
wait 3
type Daarna⏎
wait 3
H
cp /c/Users/truus/Documents/Na*.pdf /c/Users/truus/Documents/Daarna*.pdf .

exit 0
