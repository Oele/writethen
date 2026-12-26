# Makes the package for Microsoft's Store from the program that build.sh has made: pack.ps1 FROM TO BUILD, with the
# folder of the program and its licences, the name of the package, and the build's number. It needs the tools of the
# Windows SDK. The package is not signed: the Store does that, and test-store.ps1 for itself.
param([string]$From, [string]$To, [int]$Build)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$kit = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64" | Sort-Object { [version]$_.Parent.Name } | Select-Object -Last 1
function Kit([string]$tool) {
    # What it says goes to the error stream too, which is no reason to stop.
    $ErrorActionPreference = 'Continue'
    $said = & "$($kit.FullName)\$tool.exe" @args 2>&1 | Out-String
    if ($LASTEXITCODE) { throw "$tool $args`n$said" }
}

$tree = "$To.tree"
if (Test-Path $tree) { Remove-Item -Recurse $tree }
Copy-Item -Recurse $From $tree
$tree = (Resolve-Path $tree).Path

# The pictures come from the icon, which has the picture of mac/icon.svg in sizes up to 256.
$icon = [IO.File]::ReadAllBytes("$PSScriptRoot\..\writethen.ico")
$pictures = @{}
foreach ($n in 0..([BitConverter]::ToUInt16($icon, 4) - 1)) {
    $length, $at = 8, 12 | ForEach-Object { [BitConverter]::ToInt32($icon, 6 + 16 * $n + $_) }
    $png = New-Object byte[] $length
    [Array]::Copy($icon, $at, $png, 0, $length)
    $picture = [Drawing.Image]::FromStream((New-Object IO.MemoryStream (, $png)))
    $pictures[$picture.Width] = @{ Png = $png; Picture = $picture }
}
$logos = New-Item -ItemType Directory "$tree\logos"
# In the taskbar and in lists: as it is, without a plate behind it, whatever the colour there.
foreach ($size in $pictures.Keys) {
    foreach ($form in '', '_altform-unplated', '_altform-lightunplated') {
        [IO.File]::WriteAllBytes("$logos\App.targetsize-$size$form.png", $pictures[$size].Png)
    }
}
# On a tile, which is larger than the picture on it, and where a screen is finer than usual.
foreach ($logo in @{ Name = 'App'; Size = 44; Part = 1 }, @{ Name = 'Store'; Size = 50; Part = 1 }, @{ Name = 'Tile'; Size = 150; Part = 0.5 }) {
    foreach ($scale in 100, 125, 150, 200, 400) {
        $size = [int][Math]::Floor($logo.Size * $scale / 100 + 0.5)
        $within = [int]($size * $logo.Part)
        $canvas = New-Object Drawing.Bitmap $size, $size
        $graphics = [Drawing.Graphics]::FromImage($canvas)
        $graphics.InterpolationMode = 'HighQualityBicubic'
        $graphics.PixelOffsetMode = 'HighQuality'
        $edge = [int](($size - $within) / 2)
        $graphics.DrawImage($pictures[256].Picture, $edge, $edge, $within, $within)
        $graphics.Dispose()
        $canvas.Save("$logos\$($logo.Name).scale-$scale.png")
    }
}

# The Store wants a first number that is not 0, and keeps the last for itself. The build's number is what rises.
$known = ConvertFrom-StringData (Get-Content -Raw "$PSScriptRoot\identity.txt")
$known.Version = "1.0.$Build.0"
$manifest = Get-Content -Raw -Encoding UTF8 "$PSScriptRoot\AppxManifest.xml"
foreach ($name in $known.Keys) { $manifest = $manifest.Replace("@$name@", [Security.SecurityElement]::Escape($known[$name])) }
[IO.File]::WriteAllText("$tree\AppxManifest.xml", $manifest)

Copy-Item -Recurse "$PSScriptRoot\strings" $tree
Kit makepri new /pr $tree /cf "$PSScriptRoot\priconfig.xml" /mn "$tree\AppxManifest.xml" /of "$tree\resources.pri" /o
Remove-Item -Recurse "$tree\strings"
Kit makeappx pack /o /d $tree /p $To
Remove-Item -Recurse $tree
if ($known.Name -like 'PLACEHOLDER*') { Write-Output "${To}: with placeholders for its name, which the Store refuses" }
