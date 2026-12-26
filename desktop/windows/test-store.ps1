# Tries out the package for Microsoft's Store as somebody has it who gets WriteThen there: from the Start menu, with
# documents, a newer version, the installer's version before it and beside it, and without it again.
#   test-store.ps1 PACKAGE FROM SETUP LETTER FOLDER
# with the package, the folder that it was made from, the installer, a document that ends in .wn, and a folder for
# pictures. It signs packages with a certificate of its own, which the computer is to trust, so it needs an
# administrator, and a computer on which nobody uses WriteThen: it throws away what that keeps. And the Windows SDK
# with its App Certification Kit, with which Microsoft examines a package too before the Store has it.
param([string]$Package, [string]$From, [string]$Setup, [string]$Letter, [string]$Folder)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$Setup, $Letter, $Folder = (Resolve-Path $Setup).Path, (Resolve-Path $Letter).Path, (Resolve-Path $Folder).Path
$Types = 'HKCU:\Software\Classes'
$Kept = "$env:USERPROFILE\.writethen"
$InAppData = "$env:APPDATA\WriteThen", "$env:LOCALAPPDATA\WriteThen"
# With a dot before it, when it has changes.
$Title = "*$(Split-Path -Leaf $Letter) $([char]0x2013) WriteThen"

function Picture([string]$name) {
    $all = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $picture = New-Object System.Drawing.Bitmap $all.Width, $all.Height
    [System.Drawing.Graphics]::FromImage($picture).CopyFromScreen(0, 0, 0, 0, $picture.Size)
    # A function that asks for one may have a $folder of its own.
    $picture.Save("$script:Folder\$name.png")
}
function Expect([string]$what, [scriptblock]$so, [int]$seconds = 60) {
    $end = (Get-Date).AddSeconds($seconds)
    do {
        if (& $so) { Write-Output "ok    $what"; return }
        Start-Sleep -Milliseconds 200
    } while ((Get-Date) -lt $end)
    Picture 'store-wrong'
    Get-Process WriteThen -ErrorAction Ignore | Format-Table Id, Path, MainWindowTitle -AutoSize | Out-String -Width 300 | Write-Output
    throw "WRONG $what"
}
function Windows { @(Get-Process WriteThen -ErrorAction Ignore | Where-Object MainWindowTitle) }
# To the window. Windows does not let a program come forward by itself that a script has started, so its title gets a
# click then.
function Keys([string]$keys) {
    $window = (Windows)[0].MainWindowHandle
    if ([Shell.Known]::GetForegroundWindow() -ne $window) {
        $place = New-Object Shell.Known+Place
        [Shell.Known]::GetWindowRect($window, [ref]$place) | Out-Null
        [Shell.Known]::SetCursorPos($place.Left + 200, $place.Top + 15) | Out-Null
        [Shell.Known]::mouse_event(2, 0, 0, 0, 0)
        [Shell.Known]::mouse_event(4, 0, 0, 0, 0)
        Start-Sleep 1
    }
    [System.Windows.Forms.SendKeys]::SendWait($keys)
}
function Installed { Get-AppxPackage $Name }
function FromTheStartMenu { Start-Process "shell:AppsFolder\$((Installed).PackageFamilyName)!WriteThen" }
# What WriteThen has in AppData where only its package sees it.
function Private { "$env:LOCALAPPDATA\Packages\$Family\LocalCache" }
function Copies([string]$folder) { @(Get-ChildItem "$folder\unsaved\*\*.wn" -ErrorAction Ignore) }
function Newer([string]$folder, [datetime]$than) { Copies $folder | Where-Object LastWriteTime -gt $than }
# As if nobody had ever used it. WebView2 needs a moment to let go of its files.
function Forget {
    foreach ($place in @($Kept) + $InAppData) {
        foreach ($n in 1..50) {
            if (-not (Test-Path $place)) { break }
            Remove-Item -Recurse -Force $place -ErrorAction Ignore
            Start-Sleep -Milliseconds 200
        }
        if (Test-Path $place) { throw "$place does not go" }
    }
}
# Answers which look it is to have with the other one than it proposes, to have something that is kept.
function Choose([string]$folder) {
    Keys '{RIGHT}{ENTER}'
    Start-Sleep 3
    Test-Path "$folder\preferences.json"
}
# Types in the window in front until there is a copy of its document, and ends the program without a word.
function Leave-Unsaved([string]$folder) {
    $before = Get-Date
    foreach ($n in 1..20) {
        Keys 'x'
        foreach ($m in 1..15) { if (Newer $folder $before) { break }; Start-Sleep -Milliseconds 200 }
        if (Newer $folder $before) { break }
    }
    Get-Process WriteThen | Stop-Process -Force
    Expect "a killed program leaves its copy in $folder" { (Copies $folder).Count -eq 1 -and (Newer $folder $before) -and -not (Get-Process WriteThen -ErrorAction Ignore) }
}
Add-Type -Namespace Shell -Name Known -MemberDefinition @'
public struct Place { public int Left, Top, Right, Bottom; }
[DllImport("user32.dll")]
public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")]
public static extern bool GetWindowRect(IntPtr window, out Place place);
[DllImport("user32.dll")]
public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")]
public static extern void mouse_event(int what, int x, int y, int more, int own);
[DllImport("shlwapi.dll", CharSet = CharSet.Unicode)]
public static extern int AssocQueryString(int flags, int what, string type, string verb, System.Text.StringBuilder text, ref int room);
[DllImport("shell32.dll")]
public static extern void SHChangeNotify(int what, int flags, System.IntPtr one, System.IntPtr two);
'@
# What Windows makes of a type of file: 3 its name, 20 its key in the registry. Where that is "Unknown" it asks.
function Known([string]$type, [int]$what) {
    $room = 1000
    $text = New-Object System.Text.StringBuilder $room
    [Shell.Known]::AssocQueryString(0, $what, $type, $null, $text, [ref]$room) | Out-Null
    $text.ToString()
}

function Types {
    '.wn', '.mw', '.rtf', '.docx' | ForEach-Object {
        Write-Output ('      {0} is a "{1}" ({2})' -f $_, (Known $_ 3), (Known $_ 20))
    }
}

foreach ($place in @($Kept) + $InAppData) {
    if ((Test-Path $place) -and -not $env:CI) { throw "Somebody uses WriteThen here: $place" }
}
$who = ConvertFrom-StringData (Get-Content -Raw "$PSScriptRoot\store\identity.txt")
$Name = $who.Name
$signer = New-SelfSignedCertificate -Type CodeSigningCert -Subject $who.Publisher -CertStoreLocation Cert:\CurrentUser\My
Export-Certificate -Cert $signer -FilePath "$env:TEMP\writethen-test.cer" | Out-Null
$trusted = Import-Certificate "$env:TEMP\writethen-test.cer" -CertStoreLocation Cert:\LocalMachine\TrustedPeople
$tool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" | Select-Object -Last 1
function Sign([string]$package) {
    & $tool.FullName sign /q /fd SHA256 /sha1 $signer.Thumbprint $package | Out-Null
    if ($LASTEXITCODE) { throw "$package is not signed" }
}
$Signed, $Newer = "$env:TEMP\WriteThen.msix", "$env:TEMP\WriteThen-newer.msix"
Copy-Item $Package $Signed
Sign $Signed

try {
    $kit = "${env:ProgramFiles(x86)}\Windows Kits\10\App Certification Kit\appcert.exe"
    & $kit reset | Out-Null
    & $kit test -appxpackagepath $Signed -reportoutputpath "$Folder\store-examined.xml" | Out-Null
    $examined = ([xml](Get-Content -Raw "$Folder\store-examined.xml")).REPORT
    $wanting = @($examined.REQUIREMENTS.REQUIREMENT.TEST | Where-Object { $_.RESULT.InnerText.Trim() -ne 'PASS' })
    # It finds the names of programs in ours, as Rust can start others, and warns of a Windows that allows only the
    # Store's (S mode). WriteThen starts only itself, in its self-test.
    $wanting | ForEach-Object { Write-Output ('      not passed: {0} (optional: {1})' -f $_.GetAttribute('NAME'), $_.GetAttribute('OPTIONAL')) }
    Expect 'the App Certification Kit passes it' { $examined.OVERALL_RESULT -eq 'PASS' -and -not ($wanting | Where-Object { $_.GetAttribute('NAME') -ne 'Blocked executables' }) } 1

    # Somebody new. Another program opens .rtf and .docx, as Word does.
    Forget
    New-Item -Force "$Types\Another.document\shell\open\command" -Value '"C:\Windows\notepad.exe" "%1"' | Out-Null
    '.rtf', '.docx' | ForEach-Object { New-Item -Force "$Types\$_" -Value 'Another.document' | Out-Null }
    [Shell.Known]::SHChangeNotify(0x08000000, 0, [IntPtr]::Zero, [IntPtr]::Zero)
    Types
    Add-AppxPackage $Signed
    $Family = (Installed).PackageFamilyName
    Installed | Format-List PackageFullName, InstallLocation, Status | Out-String | Write-Output
    Get-ChildItem (Installed).InstallLocation | Format-Table Name, Length | Out-String | Write-Output
    Expect 'the Start menu has it' { (Get-StartApps WriteThen).AppID -eq "$Family!WriteThen" }
    Expect 'WriteThen is what opens .wn and .mw' { -not ('.wn', '.mw' | Where-Object { (Known $_ 20) -notlike 'AppX*' }) }
    Types
    Expect 'but it does not take .rtf and .docx from another program' { -not ('.rtf', '.docx' | Where-Object { (Known $_ 20) -like 'AppX*' }) }
    Expect 'it is only offered for them' { -not ('.rtf', '.docx' | Where-Object { -not ((Get-Item "$Types\$_\OpenWithProgids").Property -like 'AppX*') }) }

    FromTheStartMenu
    Expect 'it starts from there' { (Windows).MainWindowTitle -like 'Untitled*' }
    Expect 'as the package has it' { (Windows).Path -eq "$((Installed).InstallLocation)\WriteThen.exe" }
    Start-Sleep 5
    Picture 'store-first'
    Expect 'what is chosen is kept, where only the package sees it' { Choose "$(Private)\Roaming\WriteThen" }
    Invoke-Item $Letter
    Expect 'a document opens by its type, in the same program' { (Windows).MainWindowTitle -like $Title -and (Windows).Count -eq 1 }
    Expect 'nothing is where the installer''s version would have it' { -not ($InAppData | Where-Object { Test-Path $_ }) }
    Start-Sleep 3
    Picture 'store-opened'
    $before = Get-Content -Raw "$(Private)\Roaming\WriteThen\preferences.json"
    Leave-Unsaved $Kept

    $build = ([version](Installed).Version).Build
    & "$PSScriptRoot\store\pack.ps1" $From $Newer ($build + 1)
    Sign $Newer
    Add-AppxPackage $Newer
    Expect 'a newer one takes its place' { ([version](Installed).Version).Build -eq $build + 1 }
    FromTheStartMenu
    Expect 'which brings back what was not saved' { (Windows).MainWindowTitle -like $Title }
    Expect 'with the preferences' { (Get-Content -Raw "$(Private)\Roaming\WriteThen\preferences.json") -eq $before }
    Start-Sleep 5
    Picture 'store-newer'
    Get-Process WriteThen | Stop-Process -Force

    # All that the program can do, where it is now.
    $program = "$((Installed).InstallLocation)\WriteThen.exe"
    $tried = Start-Process $program '--selftest', "`"$Folder\package`"" -Wait -PassThru -RedirectStandardOutput "$Folder\package.txt"
    $lines = Get-Content "$Folder\package.txt"
    $lines | Where-Object { $_ -like 'WRONG*' }
    Expect "the self-test in the package: $(@($lines -like 'ok*').Count) times right, $($lines[-1])" { $tried.ExitCode -eq 0 -and $lines[-1] -eq 'all right' } 1

    # Removed, with a document that nobody has saved.
    $words = 'zaaigoed'
    [IO.File]::WriteAllText("$Kept\learned-words", $words)
    $there = (Private)
    Remove-AppxPackage (Installed).PackageFullName
    Expect 'nothing of it is left but what the user wrote' { -not (Installed) -and -not (Test-Path $there) -and (Copies $Kept).Count -eq 1 -and (Test-Path "$Kept\learned-words") }
    Expect 'nor of its types' { -not ('.wn', '.mw' | Where-Object { (Known $_ 20) -like 'AppX*' }) }

    # The installer's version after it, then beside it.
    Start-Process $Setup '/VERYSILENT /SUPPRESSMSGBOXES' -Wait
    Types
    $own = "$env:LOCALAPPDATA\Programs\WriteThen\WriteThen.exe"
    Start-Process $own
    Expect 'the installer''s version brings it back too' { (Windows).MainWindowTitle -like $Title -and (Windows).Path -eq $own }
    Add-AppxPackage $Signed
    FromTheStartMenu
    Expect 'both are one program' { (Windows).MainWindowTitle -like 'Untitled*' -and @(Get-Process WriteThen).Count -eq 1 -and (Windows).Path -eq $own }
    Start-Sleep 3
    Picture 'store-both'
    Get-Process WriteThen | Stop-Process -Force
    Remove-AppxPackage (Installed).PackageFullName

    # Somebody who had the installer's version first.
    Forget
    Start-Process $own "`"$Letter`""
    Expect 'the installer''s version opens it' { (Windows).MainWindowTitle -like $Title }
    Expect 'and keeps what is chosen' { Choose "$env:APPDATA\WriteThen" }
    Leave-Unsaved "$env:LOCALAPPDATA\WriteThen"
    [IO.File]::WriteAllText("$env:APPDATA\WriteThen\learned-words", $words)
    Add-AppxPackage $Signed
    FromTheStartMenu
    Expect 'the Store''s version brings back what that did not save' { (Windows).MainWindowTitle -like $Title -and (Windows).Path -ne $own }
    Expect 'knows its words' { (Get-Content -Raw "$Kept\learned-words" -ErrorAction Ignore) -eq $words }
    Expect 'and has its preferences' { -not (Test-Path "$(Private)\Roaming\WriteThen\preferences.json") }
    Start-Sleep 5
    Picture 'store-after-setup'
    # They have some folders together, and the installer has the program that it replaces quit first.
    $running = (Windows).Id
    $again = Start-Process $Setup '/VERYSILENT /SUPPRESSMSGBOXES' -Wait -PassThru
    Expect 'the installer leaves the Store''s version alone' { $again.ExitCode -eq 0 -and (Windows).Id -eq $running }
    Start-Process "$(Split-Path $own)\unins000.exe" '/VERYSILENT /SUPPRESSMSGBOXES' -Wait
    Expect 'its own version goes while the Store''s runs' { -not (Test-Path $own) -and (Windows).Id -eq $running -and (Windows).MainWindowTitle -like $Title }
    # It has told that the document was brought back.
    Keys '{ENTER}'
    Start-Sleep 1
    Leave-Unsaved $Kept
    FromTheStartMenu
    Expect 'and the Store''s goes on with the same' { (Windows).MainWindowTitle -like $Title -and (Test-Path "$env:APPDATA\WriteThen\preferences.json") }
    Start-Sleep 5
    Picture 'store-alone-again'
    Get-Process WriteThen | Stop-Process -Force
} finally {
    Get-Process WriteThen -ErrorAction Ignore | Stop-Process -Force
    if (Installed) { Remove-AppxPackage (Installed).PackageFullName }
    'Another.document', '.rtf', '.docx' | ForEach-Object { Remove-Item -Recurse -Force "$Types\$_" -ErrorAction Ignore }
    Remove-Item $signer.PSPath, "Cert:\LocalMachine\TrustedPeople\$($trusted.Thumbprint)"
}
Write-Output 'all right'
