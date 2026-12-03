# x64 MSIX (local/test only)

This is a separate Windows SDK MakeAppx build. The Inno Setup installer and
GitHub release workflow are unchanged. The MSIX workflow runs on relevant PRs
and can be dispatched manually after it is on the default branch. It uploads an
**unsigned** `notchbud-msix-x64-unsigned-local-test` artifact, not a release.

On a Windows x64 machine with Rust stable, the MSVC tools, and Windows SDK:

```powershell
cargo test --locked --target x86_64-pc-windows-msvc
cargo build --locked --release --target x86_64-pc-windows-msvc
./installer/msix/build.ps1
```

The package under `target/msix/` contains the release executable, a manifest,
and PNG assets resized from the existing logo. Its four-part version comes from
Cargo.toml (`0.1.7` becomes `0.1.7.0`). MakeAppx validates and unpacks it; the
script compares the packaged executable hash with the build output. WebView2
Evergreen Runtime is a prerequisite, as for the existing executable; it is not
bundled. A clean Windows machine may need that runtime installed first.

## Identity, signing, and installation

`Notchbud.LocalTest` / `CN=Notchbud Local Test` is deliberately a **local test
identity**, not a Partner Center identity. The package is not Store-ready or
certified. A Store submission requires the actual reserved identity/publisher,
appropriate branding metadata, capability review (`runFullTrust`), and Windows
App Certification Kit / Partner Center validation. Do not submit this artifact.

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
