export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
click 750 616
wait 6
shot e1
press front :: Volgende*
wait 1
press front :: Maak een snelkoppeling*
wait 0.3
shot e2
press front :: Volgende*
wait 1
press front :: Installeren
wait 6
shot e3
press front :: Voltooien
wait 0.5
shot f1
wait 1
shot f2
wait 1
shot f3
wait 1
shot f4
wait 2
shot f5
wins
H

exit 0
