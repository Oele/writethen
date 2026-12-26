export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
hand <<'H'
click 867 657
wait 3
shot a
click 867 657
wait 4
shot b
wins
H
ls -la /c/look; cat /c/look/lang.txt | tail -5; tasklist | grep -i powersh
cat /c/look/lang.ps1

exit 0
