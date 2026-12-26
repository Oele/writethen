# Makes hand.exe with the compiler that every Windows has.
$ErrorActionPreference = 'Continue'
$net = @("$env:windir\Microsoft.NET\FrameworkArm64\v4.0.30319", "$env:windir\Microsoft.NET\Framework64\v4.0.30319") | Where-Object { Test-Path "$_\csc.exe" } | Select-Object -First 1
$wpf = "$net\WPF"
if (-not (Test-Path "$wpf\UIAutomationClient.dll")) { $wpf = "$env:windir\Microsoft.NET\Framework64\v4.0.30319\WPF" }
& "$net\csc.exe" /nologo /optimize /platform:anycpu "/out:$PWD\hand.exe" "/lib:$wpf" /r:UIAutomationClient.dll /r:UIAutomationTypes.dll /r:WindowsBase.dll /r:System.Drawing.dll /r:System.Windows.Forms.dll hand.cs
exit 0
