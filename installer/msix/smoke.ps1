# Isolated Windows CI only: temporary certificate, per-user package, real app entry point.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$out = "$root/target/msix"
$report = "$out/smoke-report.txt"
'Isolated MSIX smoke test (not Store certification)' | Set-Content $report
$cert = $null; $trusted = $null; $installed = $null; $appProcess = $null
try {
    $sdk = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin" -Directory |
        Where-Object { $_.Name -match '^10\.0\.\d+\.0$' -and (Test-Path "$($_.FullName)/x64/signtool.exe") } |
        Sort-Object { [version]$_.Name } -Descending | Select-Object -First 1
    if (!$sdk) { throw 'Windows SDK SignTool is required' }
    $unsigned = Get-ChildItem "$out/*.msix" | Select-Object -First 1
    $signed = "$out/smoke-signed.msix"
    Copy-Item $unsigned.FullName $signed
    $cert = New-SelfSignedCertificate -Type Custom -Subject 'CN=Notchbud Local Test' -KeyUsage DigitalSignature -FriendlyName 'Notchbud ephemeral CI test' -CertStoreLocation 'Cert:\CurrentUser\My' -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}')
    Export-Certificate -Cert $cert -FilePath "$out/smoke.cer" | Out-Null
    $trusted = Import-Certificate -FilePath "$out/smoke.cer" -CertStoreLocation 'Cert:\LocalMachine\TrustedPeople'
    & "$($sdk.FullName)/x64/signtool.exe" sign /fd SHA256 /s My /sha1 $cert.Thumbprint $signed
    if ($LASTEXITCODE -ne 0) { throw "SignTool sign failed: $LASTEXITCODE" }
    & "$($sdk.FullName)/x64/signtool.exe" verify /pa /v $signed
    if ($LASTEXITCODE -ne 0) { throw "SignTool verify failed: $LASTEXITCODE" }
    'PASS: temporary test signature verified' | Add-Content $report
    Add-AppxPackage -Path $signed
    $installed = Get-AppxPackage -Name Notchbud.LocalTest
    if (!$installed) { throw 'Package not registered for this user' }
    "PASS: installed $($installed.PackageFullName)" | Add-Content $report
    # Activate the same AUMID used by the Start menu, rather than launching the raw exe.
    Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
[ComImport, Guid("2e941141-7f97-4756-ba1d-9decde894a3d"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IApplicationActivationManager {
    [PreserveSig] int ActivateApplication([MarshalAs(UnmanagedType.LPWStr)] string id, [MarshalAs(UnmanagedType.LPWStr)] string args, uint options, out uint pid);
}
public static class PackageLaunch {
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode)]
    public static extern int GetPackageFullName(IntPtr process, ref uint length, StringBuilder name);
    public static uint Activate(string id) {
        var manager = (IApplicationActivationManager)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("45BA127D-10A8-46EA-8AB7-56EA9078943C")));
        try { uint pid; Marshal.ThrowExceptionForHR(manager.ActivateApplication(id, null, 0, out pid)); return pid; }
        finally { Marshal.ReleaseComObject(manager); }
    }
}
'@
    $appPid = [PackageLaunch]::Activate("$($installed.PackageFamilyName)!Notchbud")
    Start-Sleep -Seconds 15
    $appProcess = Get-Process -Id $appPid -ErrorAction Stop
    if ($appProcess.HasExited) { throw 'Packaged app exited after activation' }
    [uint32]$length = 0
    $status = [PackageLaunch]::GetPackageFullName($appProcess.Handle, [ref]$length, $null)
    if ($status -ne 122) { throw "Process has no package identity: $status" }
    $name = New-Object System.Text.StringBuilder ([int]$length)
    $status = [PackageLaunch]::GetPackageFullName($appProcess.Handle, [ref]$length, $name)
    if ($status -ne 0 -or $name.ToString() -ne $installed.PackageFullName) { throw 'Activated process identity mismatch' }
    "PASS: Start-menu AUMID activation; process $appPid alive after 15s with correct package identity" | Add-Content $report
    'NOT VERIFIED: visual rendering, tray interaction, typing, links, provider login, in-app toggle, Windows Settings opt-out, actual sign-in startup, update persistence. Test on an interactive Windows desktop.' | Add-Content $report
} catch {
    "FAIL: $($_.Exception.Message)" | Add-Content $report
    throw
} finally {
    if ($appProcess -and !$appProcess.HasExited) { Stop-Process -Id $appProcess.Id -Force }
    if ($installed) { Remove-AppxPackage -Package $installed.PackageFullName }
    if ($trusted) { Remove-Item "Cert:\LocalMachine\TrustedPeople\$($trusted.Thumbprint)" }
    if ($cert) { Remove-Item "Cert:\CurrentUser\My\$($cert.Thumbprint)" }
    Remove-Item "$out/smoke-signed.msix", "$out/smoke.cer" -ErrorAction SilentlyContinue
    Get-Content $report
}
