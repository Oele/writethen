export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
whoami; cmd /c ver
ps 'Get-ComputerInfo OsName,OsVersion,WindowsProductName,CsTotalPhysicalMemory,OsLanguage,OsUILanguage | fl; Get-WinUserLanguageList | fl LanguageTag,InputMethodTips; Get-Culture; Get-WinHomeLocation; Get-WinSystemLocale; reg query HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System /v EnableLUA; reg query HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer /v SmartScreenEnabled; reg query HKLM\SOFTWARE\Policies\Microsoft\Windows\System; Get-Printer | ft Name,DriverName; Get-MpComputerStatus | fl AMRunningMode,RealTimeProtectionEnabled'
hand <<'H'
screen
wins
shot start
H
ls -la /c/Users; ls "/c/Program Files (x86)/Microsoft/" "/c/Program Files (x86)/Microsoft/EdgeWebView/Application" 2>/dev/null

exit 0
