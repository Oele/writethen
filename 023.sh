export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; until [ -f $n.said ]; do sleep 0.2; done; cat $n.said; unlink $n.said; }
ps 'Start-ScheduledTask -TaskName hand'; sleep 3
icacls 'C:\look\box' | head -5
t <<'H'
screen 1440 900
wait 2
wins
shot a
H

exit 0
