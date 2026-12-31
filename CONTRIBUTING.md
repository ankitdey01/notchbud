# Contributing to notchbud

Thanks for helping. A few things are specific to this repo, so read this first.

## Repository layout

- `src/main.rs` runs the Windows message loop. `src/shell/` handles preferences and the tray.
- `src/island/` contains motion, rendering and WebView2 integration. The embedded page lives in `ui/`.
- `src/connector/` handles authentication and chat. `src/profile/` handles users and saved sessions.
- `assets/` separates Windows resources, brand artwork and README images.
- `tests/` contains the island, backend and installer suites. Run one with `cargo test --test island`, for example.
- [site](site/README.md) contains the independently deployed Next.js website.

## Setup

- Windows 64 bit. Building and running assume Windows.
- Rust stable toolchain. CI uses stable on `windows-latest` (see `.github/workflows/ci.yml`).
- Microsoft Edge WebView2 Runtime to run the app.
- Inno Setup 6 only if you build the installer.
- A Groq API key (`gsk_...`) or OpenAI-compatible custom endpoint only if you test live chat.

```powershell
git clone https://github.com/ankitdey01/notchbud.git
cd notchbud
cargo test
```

## Running

```powershell
Start-Process powershell -Verb RunAs -ArgumentList '-NoExit', '-Command', "Set-Location -LiteralPath '$((Get-Location).Path)'; cargo run"
```

Always run it this way. Plain `cargo run` leaves the app broken: tray registration is denied, typing does nothing, and links do not open. The elevated shell is the supported test path.

Debug builds keep a console window for log output. Release builds hide it (see `src/main.rs`). For a release binary:

```powershell
cargo build --release
```

For live Groq chat, enter your key in the island. To test a local model, choose
Custom and enter your server's base URL. The defaults are `http://localhost:11434/v1`
for Ollama and `http://localhost:1234/v1` for LM Studio. Leave the key blank if
your server allows it, then select or enter an installed model ID.

To check streaming, chat summaries and title generation without a provider key,
run the worker test against its built-in local server.

```powershell
cargo test --locked --bin notchbud local_reply_compacts_batches_streams_and_titles_through_the_worker
```

## Before you push

```powershell
cargo fmt --all
cargo test
```

`cargo test` is what CI runs on every push and PR. Keep PRs focused, one change per PR, and describe how you tested it.

## Test signal

Keep tests that catch realistic product regressions: credential leakage, stream parsing,
stale replies, session persistence, installer safety, and native input routing. A new
test should name the failure it catches and why existing coverage misses it.

Avoid assertions that restate constants or types, pin source-code spelling or cosmetic
CSS values, duplicate a broader behavior test, or silently pass when local artifacts or
a desktop are missing. Use injected time for state transitions; keep live network,
desktop, and installer checks out of the default suite. The installer end-to-end test
remains explicitly opt-in. Do not remove a useful regression just because it is small.

## UI changes

- The island viewport is small. Always verify visual changes at real content size, never in a tall desktop viewport. Anchoring bugs only show at true height.
- The island sizing constants live in `src/island/state.rs`. Read them before touching `ui/`.
- Keep chat bubbles hugging their text and single line text roomy enough that descenders are not clipped.
- Page contracts are enforced by tests: every `{type: "..."}` intent the page posts needs a Rust arm in `handle_webmsg` (`posted_intents_have_rust_handlers`), and every `el("...")` lookup needs a matching `id` in `index.html` (`js_element_ids_exist_in_html`). Keep the descender-clipping regressions in `tests/island/island_layout.rs`; verify other layout changes at the real island viewport.
- Never expose secrets to the page: `page_state`/`ui_state` must carry config, never keys (see `custom_ui_state_exposes_config_but_never_key`).

## Installer

The version is defined in two places: `Cargo.toml` and `installer/notchbud.iss` (`MyAppVersion`). Keep them in sync.

```powershell
cargo build --release
& "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" installer\notchbud.iss
```

The setup exe lands in `installer/Output/` — gitignored, built by the release workflow, never commit it. The install is per user with no admin rights.

## Release verification and rollback

Before tagging, run the checks above, build the release executable, and check the
island at 420×145 for provider setup, Send/Stop, session reopen, title generation,
and inline errors after an incomplete response. The isolated MSIX workflow checks package
validation, temporary signing, installation, and Start-menu activation; it does
not certify Store eligibility or interactive desktop behavior.

After publishing, verify the tag points to the reviewed commit, the Release job
succeeded, and every advertised asset is present with the expected version.
Watch reported crashes, chat failures, and session persistence regressions.

If a release breaks these flows, stop distributing it and publish a higher patch
version reverting the faulty change. Before any manual downgrade, exit Notchbud
and back up `%APPDATA%\notchbud` (or `NOTCHBUD_DATA_DIR`); older versions may trim
long transcripts when saving. Keep the backup and do not select data deletion in
the uninstaller. MSIX updates must retain their identity and increase their
four-part package version. Verify launch, saved chats, and provider access again
after recovery.

## Releases

Releases are maintainer driven through `.github/workflows/release.yml`:

1. Update the version in `Cargo.toml`, `Cargo.lock`, and `installer/notchbud.iss`.
   For a Store update, also increase the four-part version in
   `installer/msix/StoreIdentity.psd1` (the final part must remain zero).
2. Add the release to [CHANGELOG.md](CHANGELOG.md) on the default branch,
   newest first. Use `## [X.Y.Z] - YYYY-MM-DD`, group changes under headings
   such as `### Added`, `### Changed` and `### Fixed`, and write one plain-text
   `- ` bullet per change. Add the matching release link at the bottom.
   The site uses these bullets for published tags without custom website notes.
3. Commit and push a tag like `v0.1.3`. The tag must match `Cargo.toml` or the workflow fails.
4. The workflow runs tests, builds the x64 executable, installer, and Store MSIX,
   and publishes all three with the MSIX checksum to GitHub Releases.
   The MSIX is an unsigned Partner Center upload artifact, not a sideload installer.
   See [MSIX build and Store submission](installer/msix/README.md) for identity,
   validation, and submission automation setup.
