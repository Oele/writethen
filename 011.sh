export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
ps 'Set-Culture nl-NL; Set-WinHomeLocation -GeoId 176; $l = New-WinUserLanguageList nl-NL; $l[0].InputMethodTips.Clear(); $l[0].InputMethodTips.Add("0413:00020409"); Set-WinUserLanguageList $l -Force; Get-WinUserLanguageList | fl LanguageTag,InputMethodTips; Set-TimeZone -Id "W. Europe Standard Time"; reg query "HKCU\Control Panel\Desktop" /v PreferredUILanguages; reg query "HKCU\Control Panel\Desktop" /v PreferredUILanguagesPending; reg query "HKCU\Control Panel\Desktop\MuiCached"'
hand <<'H'
screen 1440 900
wait 1
shot desk
H
sed -n '21,80p' /c/look/lang.txt

exit 0
