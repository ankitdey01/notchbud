# Notchbud x64 MSIX

The tag-triggered GitHub release builds one x64 executable for the portable EXE,
Inno Setup installer, and Microsoft Store MSIX. It attaches the unsigned Store
package and its SHA-256 checksum alongside both EXEs.

## Microsoft Store submission

On a Windows x64 machine with Rust stable, the MSVC tools, and Windows SDK:

```powershell
cargo build --locked --release --target x86_64-pc-windows-msvc
./installer/msix/build.ps1 -Store
```

The Store package and checksum are under `target/msix-store/`. The manifest
uses the published `AnkitDey.Notchbud` identity from `StoreIdentity.psd1`. The
Store package version is independent of Cargo and Git tags. For GitHub release
`v0.1.10`, the package is `Notchbud.Store_1.0.3.0_x64.msix`, an update from Store
version `1.0.2.0`. Before each subsequent Store release, increase the version
in `StoreIdentity.psd1` above the last published package, keeping the fourth
part at `0` and retaining the package identity.

Upload the `.msix` to the existing Notchbud product's **Packages** page in
Partner Center. MakeAppx verifies the archive as part of the build. Partner
Center runs submission validation and certification, including review of the
`runFullTrust` capability. Microsoft signs the package for Store distribution
after certification. Use the EXE assets for direct downloads.
[Package upload](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/upload-app-packages) ·
[Store readiness checklist](https://learn.microsoft.com/en-us/windows/apps/publish/store-readiness-checklist)

### Optional Store submission automation

The release workflow ends at GitHub. For future Store automation, associate a
Microsoft Entra tenant with Partner Center and assign an Entra application the
Manager role in Partner Center. Configure the Microsoft Store Developer CLI
using the tenant ID, Partner Center seller ID, Entra application client ID, and client
secret (or certificate). Set the Store product ID from Partner Center separately
from the manifest identity. Keep credentials in GitHub Actions secrets or a
secret manager. After configuring credentials on the runner, the CLI can upload
the package and leave a draft for review.
[Microsoft Store Developer CLI for GitHub Actions](https://learn.microsoft.com/en-us/windows/apps/publish/msstore-dev-cli/github-actions)

```powershell
msstore reconfigure --tenantId $env:PARTNER_CENTER_TENANT_ID --sellerId $env:PARTNER_CENTER_SELLER_ID --clientId $env:PARTNER_CENTER_CLIENT_ID --clientSecret $env:PARTNER_CENTER_CLIENT_SECRET
msstore publish './target/msix-store/Notchbud.Store_1.0.3.0_x64.msix' --appId $env:STORE_PRODUCT_ID --noCommit
```

Review and submit the draft in Partner Center to start certification.

## Isolated local smoke test

The MSIX workflow runs on relevant PRs and on manual dispatch. Its unsigned
`notchbud-msix-x64-unsigned-local-test` artifact uses the separate test identity
`Notchbud.LocalTest` / `CN=Notchbud Local Test`. The same package can be built from
the repository with `./installer/msix/build.ps1` after the x64 release build.
Local test packages land in `target/msix/` with the Cargo version plus `.0`.

Both build modes use Windows SDK MakeAppx to validate and unpack the archive,
then compare the packaged executable hash with the release build. Both package
the executable, manifest, and PNG assets resized from the project logo. The
app requires a separately installed WebView2 Evergreen Runtime on a clean PC.

Unsigned packages cannot be installed normally. The workflow test-signs a copy
with an ephemeral certificate, trusts it only on the disposable runner, installs
it for that user, and activates `PackageFamilyName!Notchbud` (the Start-menu
entry point). It verifies that the process stays alive with the expected package
identity, then removes the app and certificate. The signed copy and private key
are not uploaded. See the separate smoke-report artifact for actual results.
`smoke.ps1` changes certificate trust and installs/launches the app: run it only
in a disposable Windows VM with an elevated Windows PowerShell session.

## Start with Windows

The packaged desktop StartupTask is **ON by default**, via `Enabled="true"`.
Windows requires the app to be launched once (or enabled in Windows Startup
settings) before startup activation. The existing tray toggle reads the actual
StartupTask state and uses its API to disable/enable. It never writes the Run key
or re-enables the task on launch. A task disabled in Windows Settings/Task Manager
can only be re-enabled there; the app respects that state and policy restrictions.
An app disable remains disabled until the user explicitly enables it again.
The non-MSIX registry startup behavior is unchanged.

References: [Microsoft StartupTask documentation](https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.startuptask)
and [package identity detection](https://learn.microsoft.com/en-us/windows/msix/detect-package-identity).

## Interactive acceptance checks still required

Use a disposable Windows 10/11 x64 desktop with WebView2 and launch the installed
app through Start. Stop any non-MSIX Notchbud instance first (the single-instance
mutex is shared). Verify the real island, tray, typing, links, provider setup,
and chat. CONTRIBUTING.md documents an elevated shell for testing the unpackaged
app; a packaged Start-menu launch is a different path and CI process liveness
alone does not prove those interactions work.

1. Fresh install: launch once, confirm the tray startup checkbox is checked,
   then sign out/in and confirm startup activation.
2. Disable in the app, restart and sign out/in: it must stay off. Explicitly
   enable in the app and verify startup again.
3. Disable in Windows Startup settings, relaunch, and try the in-app toggle:
   it must remain off until explicitly enabled in Windows settings.
4. Repeat disabled-state checks after installing a higher package version with
   the same identity. Verify uninstall removes the startup registration.

CI cannot establish these interactive/login/update behaviors or Store eligibility.
