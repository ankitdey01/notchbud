# Run from any directory after cargo build --release --target x86_64-pc-windows-msvc.
[CmdletBinding()]
param([switch]$Store)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = (Resolve-Path -LiteralPath "$PSScriptRoot/../..").ProviderPath
$exe = "$root/target/x86_64-pc-windows-msvc/release/notchbud.exe"
if (!(Test-Path $exe)) { throw "Build the x64 MSVC release executable first: $exe" }
[xml]$manifest = Get-Content -Raw "$PSScriptRoot/AppxManifest.xml"
$out = "$root/target/msix"
$packageName = 'Notchbud.LocalTest'
if ($Store) {
    $identity = Import-PowerShellDataFile "$PSScriptRoot/StoreIdentity.psd1"
    $version = [version]$identity.Version
    if ($version.Major -lt 1 -or $version.Revision -ne 0 -or
        @(($version.Major, $version.Minor, $version.Build) | Where-Object { $_ -lt 0 -or $_ -gt 65535 }).Count) {
        throw 'Expected a valid Microsoft Store version ending in .0'
    }
    $manifest.Package.Identity.Name = $identity.Name
    $manifest.Package.Identity.Publisher = $identity.Publisher
    $manifest.Package.Properties.DisplayName = 'Notchbud'
    $manifest.Package.Properties.PublisherDisplayName = $identity.PublisherDisplayName
    $manifest.Package.Applications.Application.VisualElements.DisplayName = 'Notchbud'
    $phoneIdentity = $manifest.CreateElement('mp', 'PhoneIdentity', 'http://schemas.microsoft.com/appx/2014/phone/manifest')
    $phoneIdentity.SetAttribute('PhoneProductId', $identity.PhoneProductId)
    $phoneIdentity.SetAttribute('PhonePublisherId', $identity.PhonePublisherId)
    [void]$manifest.Package.AppendChild($phoneIdentity)
    $out = "$root/target/msix-store"
    $packageName = 'Notchbud.Store'
} else {
    $cargoVersion = Select-String -Path "$root/Cargo.toml" -Pattern '^version\s*=\s*"(\d+\.\d+\.\d+)"' | Select-Object -First 1
    if (!$cargoVersion) { throw 'Expected a three-part Cargo package version' }
    $version = $cargoVersion.Matches[0].Groups[1].Value + '.0'
}
$manifest.Package.Identity.Version = [string]$version
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin" -Directory |
    Where-Object { $_.Name -match '^10\.0\.\d+\.0$' -and (Test-Path "$($_.FullName)/x64/makeappx.exe") } |
    Sort-Object { [version]$_.Name } -Descending | Select-Object -First 1
if (!$sdk) { throw 'Windows SDK MakeAppx is required' }
$stage = "$out/stage"
$unpacked = "$out/unpacked"
# Reject junctions/symlinks before recursively clearing packaging scratch directories.
foreach ($path in @("$root/target", $out, $stage, $unpacked)) {
    if (Test-Path -LiteralPath $path) {
        $item = Get-Item -LiteralPath $path -Force
        if (!$item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
            !$item.FullName.StartsWith("$root\", [StringComparison]::OrdinalIgnoreCase)) {
            throw "Unexpected packaging directory: $path"
        }
    }
}
if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
New-Item "$stage/Assets" -ItemType Directory -Force | Out-Null
Copy-Item $exe "$stage/notchbud.exe"
$manifest.Save("$stage/AppxManifest.xml")
# Resize existing branding without adding an icon library or downloaded assets.
Add-Type -AssemblyName System.Drawing
$source = [System.Drawing.Image]::FromFile("$root/assets/brand/notchbud-logo.png")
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
$package = "$out/${packageName}_${version}_x64.msix"
& "$($sdk.FullName)/x64/makeappx.exe" pack /d $stage /p $package /o
if ($LASTEXITCODE -ne 0) { throw "MakeAppx pack failed: $LASTEXITCODE" }
# Validate the actual archive and compare its executable to the release build.
if (Test-Path -LiteralPath $unpacked) { Remove-Item -LiteralPath $unpacked -Recurse -Force }
& "$($sdk.FullName)/x64/makeappx.exe" unpack /p $package /d $unpacked /o
if ($LASTEXITCODE -ne 0) { throw "MakeAppx unpack failed: $LASTEXITCODE" }
if ((Get-FileHash $exe).Hash -ne (Get-FileHash "$unpacked/notchbud.exe").Hash) { throw 'Packaged executable differs from release build' }
[xml]$actual = Get-Content "$unpacked/AppxManifest.xml"
if ($actual.Package.Identity.ProcessorArchitecture -ne 'x64' -or $actual.Package.Identity.Version -ne [string]$version -or
    $actual.Package.Identity.Name -cne $manifest.Package.Identity.Name -or
    $actual.Package.Identity.Publisher -cne $manifest.Package.Identity.Publisher -or
    $actual.Package.Properties.PublisherDisplayName -cne $manifest.Package.Properties.PublisherDisplayName) {
    throw 'Wrong package architecture, version, or publisher identity'
}
if ($actual.Package.Applications.Application.Extensions.Extension.StartupTask.Enabled -ne 'true') { throw 'Startup default must be enabled' }
if ($Store) {
    $hash = (Get-FileHash -LiteralPath $package -Algorithm SHA256).Hash
    "$hash  $(Split-Path -Leaf $package)" | Set-Content "$package.sha256" -Encoding ascii
    Write-Host "Validated unsigned Store submission package: $package"
} else {
    Get-FileHash $package -Algorithm SHA256 | Format-List | Out-File "$out/package-sha256.txt"
    Write-Host "Validated unsigned local/test package: $package"
}
