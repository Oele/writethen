export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
hand <<'H'
press Microsoft account :: Next
wait 2
shot a
press Microsoft account :: Accept
wait 4
shot b
wins
H
cat /c/look/lang.txt

exit 0
