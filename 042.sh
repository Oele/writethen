export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
press front :: OK
wait 0.5
type . Met vriendelijke groet,⏎⏎Truus
wait 0.3
shot a1
key ctrl+home
wait 0.2
press front :: Gecentreerd
wait 0.4
shot a2
key ctrl+z
wait 0.3
# het lineaal: de eerste regel naar rechts
click 300 300
drag 247 129 304 129
wait 0.5
shot a3
key ctrl+z
wait 0.4
shot a4
tree 16 front
H

exit 0
