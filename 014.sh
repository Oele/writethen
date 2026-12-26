export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
sed -n '21,80p' /c/look/lang.txt
cd $WORK && powershell -ExecutionPolicy Bypass -File hand.ps1; hand front
date
tail -1 /c/Windows/Logs/CBS/CBS.log

exit 0
