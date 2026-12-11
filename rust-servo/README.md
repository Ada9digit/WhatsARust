# WhatsARusT — Rust native core and custom UI

This branch is the first implementation of the approved architecture: a custom HTML/CSS/JavaScript interface owned by WhatsARusT, hosted by a small Rust launcher, with Servo as the renderer. It does **not** navigate to or embed `web.whatsapp.com`.

## Current milestone

- Rust starts Servoshell and serves the bundled custom UI from a loopback-only HTTP listener.
- The UI reports native-core status and exposes native minimize, close, and always-on-top controls.
- The chat list and composer are intentionally inactive. No WhatsApp account, messages, contacts, authentication, or media are fabricated.
- The WhatsApp protocol adapter is not implemented. The current UI is a shell, not yet a functional messaging client.
- The previous WhatsApp Web userscript is no longer loaded by this application.

## Architecture

- `app/`: static HTML, CSS, and JavaScript for the WhatsARusT interface.
- `src/main.rs`: Rust process launcher, loopback HTTP server, and Windows window controls.
- `dist/servoshell.exe`: Servo runtime built separately by `build-servoshell.ps1`.
- The UI and local API are served on an ephemeral `127.0.0.1` port. The server is not bound to the LAN.

## Build on Windows x64

Prerequisites:
- Windows 10/11 x64.
- Visual Studio 2022 C++ build tools, Windows SDK, and C++ ATL.
- Git, Rust toolchain from `rust-toolchain.toml`, Python 3.12, and `uv`.
- Servo's Windows build dependencies, including GStreamer.

From PowerShell:

```powershell
cd rust-servo
.\build-servoshell.ps1
cargo build --release
.\target\release\whatsarust.exe
```

The first Servo build is large and may take hours. The build script uses the pinned Servo revision `e202ff6086a60c754818c2c9b7812b41e2e2fe32`, removes Servoshell's browser toolbar, and packages its Windows runtime files.

## Protocol adapter evaluation

The first candidate is [oxidezap/whatsapp-rust](https://github.com/oxidezap/whatsapp-rust), currently published as version 0.8.0. Its documented API includes QR/pair-code pairing, persistent sessions, encrypted direct/group messaging, media, history sync, and optional VoIP features. It is an unofficial WhatsApp Web protocol implementation, not a Meta-supported SDK.

**Windows is currently an unqualified target in the library's own support matrix.** Its maintained native build/test gates cover Linux; the support document explicitly says Windows and macOS have no maintained OS runner. The crate also declares Rust 1.95 as its minimum supported version. Therefore this dependency is not added to the Windows app yet. The next protocol milestone must first prove a Windows x64 compile/link spike, inspect default-feature and storage requirements, then test QR pairing and a controlled send/receive session. VoIP must be assessed separately.

Using an unofficial client may violate Meta's Terms of Service and could result in account suspension. Review the [crate documentation](https://docs.rs/whatsapp-rust/0.8.0/whatsapp_rust/) and [upstream support qualification](https://github.com/oxidezap/whatsapp-rust/blob/main/agent_docs/support.md) before adoption. No credentials should be entered into this prototype.

Chat sync, message send/receive, attachments, calls, video, and screen sharing are not implemented. Calls and screen sharing remain later milestones because they require a working protocol/session layer and a compatible media stack.

## Acceptance gates

1. Windows x64 build and launch of the custom UI.
2. Native window controls work in the packaged app.
3. Protocol adapter selected and reviewed.
4. Authentication and encrypted session persistence implemented and tested.
5. Chat sync and send/receive tested against a controlled account.
6. Media, voice/video calls, and screen sharing assessed as separate capabilities.

Do not treat this branch as production-ready until these gates have been tested on Windows.

## References

- [Servo project structure](https://book.servo.org/design-documentation/project-structure.html)
- [Servoshell command-line options](https://book.servo.org/trying/running-servoshell.html)
- [Servo Windows build requirements](https://book.servo.org/building/windows.html)
