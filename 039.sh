export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
press front :: Bestand
wait 0.6
shot m1
key esc
press front :: Opmaak
wait 0.6
shot m2
key esc
press front :: Letterstijl
wait 0.6
shot m3
key esc
press front :: Beeld
wait 0.6
shot m4
key esc
press front :: Help
wait 0.6
shot m5
key esc
press front :: Bewerken
wait 0.6
shot m6
key esc esc
H

exit 0
