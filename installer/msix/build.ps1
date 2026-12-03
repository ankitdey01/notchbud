# Run from any directory after cargo build --release --target x86_64-pc-windows-msvc.
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$exe = "$root/target/x86_64-pc-windows-msvc/release/notchbud.exe"
if (!(Test-Path $exe)) { throw "Build the x64 MSVC release executable first: $exe" }
$version = ((Get-Content "$root/Cargo.toml" | Select-String '^version\s*=\s*"(\d+\.\d+\.\d+)"' | Select-Object -First 1).Matches.Groups[1].Value) + '.0'
if ($version -notmatch '^\d+\.\d+\.\d+\.0$') { throw 'Expected a three-part Cargo package version' }
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin" -Directory |
    Where-Object { $_.Name -match '^10\.0\.\d+\.0$' -and (Test-Path "$($_.FullName)/x64/makeappx.exe") } |
    Sort-Object { [version]$_.Name } -Descending | Select-Object -First 1
if (!$sdk) { throw 'Windows SDK MakeAppx is required' }
$out = "$root/target/msix"
$stage = "$out/stage"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item "$stage/Assets" -ItemType Directory -Force | Out-Null
Copy-Item $exe "$stage/notchbud.exe"
[xml]$manifest = Get-Content "$PSScriptRoot/AppxManifest.xml"
$manifest.Package.Identity.Version = $version
$manifest.Save("$stage/AppxManifest.xml")
# Resize existing branding without adding an icon library or downloaded assets.
Add-Type -AssemblyName System.Drawing
$source = [System.Drawing.Image]::FromFile("$root/assets/notchbud-logo.png")
try {
    foreach ($asset in @(@('StoreLogo', 50), @('Square44x44Logo', 44), @('Square150x150Logo', 150))) {
        $size = [int]$asset[1]
        $bitmap = [System.Drawing.Bitmap]::new($size, $size)
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        try {
            $graphics.Clear([System.Drawing.Color]::Transparent)
            $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $scale = [Math]::Min($size / $source.Width, $size / $source.Height)
            $width = [int]($source.Width * $scale); $height = [int]($source.Height * $scale)
            $graphics.DrawImage($source, [int](($size-$width)/2), [int](($size-$height)/2), $width, $height)
            $bitmap.Save("$stage/Assets/$($asset[0]).png", [System.Drawing.Imaging.ImageFormat]::Png)
        } finally { $graphics.Dispose(); $bitmap.Dispose() }
    }
} finally { $source.Dispose() }
$package = "$out/Notchbud.LocalTest_${version}_x64.msix"
& "$($sdk.FullName)/x64/makeappx.exe" pack /d $stage /p $package /o
if ($LASTEXITCODE -ne 0) { throw "MakeAppx pack failed: $LASTEXITCODE" }
# Validate the actual archive and compare its executable to the release build.
$unpacked = "$out/unpacked"
if (Test-Path $unpacked) { Remove-Item $unpacked -Recurse -Force }
& "$($sdk.FullName)/x64/makeappx.exe" unpack /p $package /d $unpacked /o
if ($LASTEXITCODE -ne 0) { throw "MakeAppx unpack failed: $LASTEXITCODE" }
if ((Get-FileHash $exe).Hash -ne (Get-FileHash "$unpacked/notchbud.exe").Hash) { throw 'Packaged executable differs from release build' }
[xml]$actual = Get-Content "$unpacked/AppxManifest.xml"
if ($actual.Package.Identity.ProcessorArchitecture -ne 'x64' -or $actual.Package.Identity.Version -ne $version) { throw 'Wrong package architecture/version' }
if ($actual.Package.Applications.Application.Extensions.Extension.StartupTask.Enabled -ne 'true') { throw 'Startup default must be enabled' }
Get-FileHash $package -Algorithm SHA256 | Format-List | Out-File "$out/package-sha256.txt"
Write-Host "Validated unsigned local/test package: $package"
