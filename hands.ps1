# The hands of the other user.
$net = @("$env:windir\Microsoft.NET\FrameworkArm64\v4.0.30319", "$env:windir\Microsoft.NET\Framework64\v4.0.30319") | Where-Object { Test-Path "$_\csc.exe" } | Select-Object -First 1
& "$net\csc.exe" /nologo /optimize /target:winexe /platform:anycpu /out:C:\look\handw.exe "/lib:$net\WPF" "/lib:$env:windir\Microsoft.NET\Framework64\v4.0.30319\WPF" /r:UIAutomationClient.dll /r:UIAutomationTypes.dll /r:WindowsBase.dll /r:System.Drawing.dll /r:System.Windows.Forms.dll C:\look\hand.cs
New-Item -ItemType Directory -Force C:\look\box | Out-Null
Copy-Item C:\look\handw.exe C:\Users\Public\handw.exe
Unregister-ScheduledTask -TaskName hand -Confirm:$false -ErrorAction Ignore
$do = New-ScheduledTaskAction -Execute C:\Users\Public\handw.exe -Argument 'serve C:\look\box'
$who = New-ScheduledTaskPrincipal -UserId truus -LogonType Interactive -RunLevel Limited
$how = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit 0
Register-ScheduledTask -TaskName hand -Action $do -Principal $who -Settings $how | Format-List TaskName, State
Start-ScheduledTask -TaskName hand
