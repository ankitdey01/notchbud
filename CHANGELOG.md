# Changelog

All notable changes to notchbud are recorded here, newest first.
Release notes with downloads live at <https://notchbud.vercel.app/releases>.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.10] - 2026-12-30

### Changed

- Chat errors now appear inline and stay in saved chats alongside partial replies.
- If Groq rejects your key during a chat, the error stays visible until you go back to reconnect.

### Removed

- Removed the Retry button. If a reply reaches the model's output limit, ask Notchbud to continue in a follow-up message.

### Fixed

- Chat titles use the prompt and reply from a successful exchange, even when an earlier reply failed or stopped partway through.

## [0.1.9] - 2026-12-13

### Added

- Paste a screenshot or copied image with Ctrl+V in Home or Chat.
- Preview, remove or replace an image before sending your question.

### Changed

- The expanded island is now 420 × 145, with more space for chat history.
- Long chats and streamed replies use fewer repeated text scans and copies.

### Fixed

- Sending while an image loads no longer clears your draft.
- Attachment and reply errors appear together.
- Screenshots no longer appear in the wrong chat if you switch chats during capture.
- Display names stay within 30 characters after capitalization.
- Concurrent profile saves no longer interfere with each other.
- The uninstaller asks before deleting chats.
- The updater only offers a setup file matching the advertised version.

## [0.1.8] - 2026-12-10

### Added

- Older messages are summarized to fit each model's context limit while saved chats keep the full transcript.
- Custom and local providers can generate topic-based chat titles alongside Groq.
- GitHub releases now include an x64 MSIX built for the existing Microsoft Store identity, starting with package version `1.0.1.0`.

### Changed

- The Send button becomes Stop during generation.
- Context progress uses plain language without a technical token counter.
- Native local-model discovery does not send the configured API bearer key.

### Fixed

- You can recover incomplete replies after an interruption or when the model reaches its output limit.
- Groq GPT-OSS uses low reasoning effort for summaries to leave room for the summary itself.
- Fixed provider model discovery, completion limits and auxiliary session headers.
- Removed the blank strip above chat history.
- Reduced the work needed to stream replies in long conversations.

## [0.1.7] - 2026-11-26

### Added

- Connect a custom OpenAI-compatible endpoint by entering a base URL, API key and model ID.
- Setup validates the key and lists chat models. You can also enter a model ID manually.
- Local servers such as Ollama and LM Studio can use a blank key. Remote URLs require HTTPS.
- Switch providers in Settings → Edit connection while keeping your chat history and current connection during setup.

### Changed

- Auto-updates prefer the versioned installer asset.
- Saved logins use a new format. You need to sign in once after updating.

### Fixed

- Windows shortcuts such as Win+V and Win+D work while the island is active.
- Holding Shift now types the correct character, including `"`.
- Setup shows a rejected custom key on the key step before you start a chat.

## [0.1.6] - 2026-11-24

### Added

- The WebView sleeps after 5 idle seconds and wakes on hover to reduce idle memory use.
- Replies keep running while you browse the island. A notification appears when a hidden reply finishes.

### Fixed

- Closing the island mid-stream no longer drops part of a reply.

## [0.1.5] - 2026-11-23

### Changed

- Rebuilt the installer with the new version. App behavior stayed the same.

## [0.1.4] - 2026-11-23

### Added

- The app checks GitHub Releases and updates itself.

### Changed

- Refreshed README, screenshots, and contributing guide.

## [0.1.3] - 2026-11-18

### Added

- Hover to open a floating island at the top of your screen.
- Streaming answers from Groq, billed to your own API key.
- Saved chats with auto titles, plus notifications when replies land.
- Screenshot questions about anything visible on your screen.
- Sealed key storage, a per-user installer, and release builds from CI.

[0.1.10]: https://github.com/ankitdey01/notchbud/releases/tag/v0.1.10
[0.1.9]: https://github.com/ankitdey01/notchbud/releases/tag/v0.1.9
[0.1.8]: https://github.com/ankitdey01/notchbud/releases/tag/v0.1.8
[0.1.7]: https://github.com/ankitdey01/notchbud/releases/tag/v0.1.7
[0.1.6]: https://github.com/ankitdey01/notchbud/releases/tag/v0.1.6
[0.1.5]: https://github.com/ankitdey01/notchbud/releases/tag/v0.1.5
[0.1.4]: https://github.com/ankitdey01/notchbud/releases/tag/v0.1.4
[0.1.3]: https://github.com/ankitdey01/notchbud/releases/tag/v0.1.3
