export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
sed -n '18,80p' /c/look/lang.txt
tasklist | grep -i -E 'tiworker|trusted|setup|lpk|mousoc|wuau'

exit 0
