export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
move 500 600
wheel -9
wait 1
press Download het installatieprogramma
wait 6
shot dl1
click 892 199
wait 1.5
shot dl2
click 975 254
wait 2
shot dl3
click 876 537
wait 1.5
shot dl4
click 842 571
wait 4
shot dl5
wins
H
ps 'Get-Content C:\Users\truus\Downloads\WriteThen-windows-x64-setup.exe -Stream Zone.Identifier'

exit 0
