export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
ps 'Stop-ScheduledTask -TaskName hand -ErrorAction Ignore; Get-Process handw -ErrorAction Ignore | Stop-Process'
rm -f /c/look/box/*
cmd /c 'start /machine arm64 /min /wait powershell -ExecutionPolicy Bypass -File C:\look\hands.ps1'
sleep 3; tasklist | grep handw
T=80 t <<'H'
screen 1440 900
wait 2
wins
shot a
H

exit 0
