# WhatsApp Float — Rust + Servoshell

This branch replaces the direct Servo embedder proof of concept with the upstream Servoshell desktop runtime. It remains isolated from `main` and from the Electron implementation.

## Architecture

- `whatsapp-float-servo.exe` is a small Rust launcher and local native-window controller.
- `dist/servoshell.exe` is built from the pinned Servo source revision.
- Servoshell owns the browser engine, input dispatch, window/render loop, site storage, and GStreamer media integration.
- The Servo GUI browser chrome is patched out; the window is frameless and the WhatsApp Float controls are injected by `userscripts/whatsapp-float.js`.
- A loopback-only HTTP control endpoint on `127.0.0.1:17381` handles drag, minimize, close, and always-on-top. It accepts requests only when the browser Origin is exactly `https://web.whatsapp.com`.

## Build on Windows x64

Prerequisites:
- Windows 10/11 x64.
- Visual Studio 2022 C++ build tools, Windows SDK, and C++ ATL.
- Git, Rust toolchain from `rust-toolchain.toml`, Python 3.12, and `uv`.
- Servo's Windows build dependencies, including GStreamer. The build script runs Servo's bootstrap step by default.

From PowerShell:

```powershell
cd rust-servo
.\build-servoshell.ps1
cargo build --release
.\target\release\whatsapp-float-servo.exe
```

The first Servo build is large and may take hours. The build script checks out Servo revision:

`e202ff6086a60c754818c2c9b7812b41e2e2fe32`

It applies the small frameless UI patch, builds Servoshell with the production profile, and copies the binary and Servo's curated Windows runtime DLLs/plugins into `dist/`. Do not replace the pinned revision without revalidating the patch and command-line options.

The CI workflow builds the same Windows package and uploads `whatsapp-float-servo-windows-x64.zip` as an artifact.

## Controls

- **Share**: locates and activates WhatsApp's own screen-share control during a call. It does not fabricate a media stream or bypass WhatsApp's permission flow.
- **Hide self / Show self**: hides or restores the local video preview element. It does not stop the camera track.
- **Remote full**: expands the largest detected non-local video element to the viewport.
- **Blur ON/OFF**: applies privacy blur to selected chat-list, contact, and message-media selectors. Hover reveals blurred content.
- **Top**: toggles always-on-top.
- **− / ×**: minimize or close the native window.
- Drag the empty area of the floating toolbar to move the frameless window.

The privacy and preview toggles persist in WhatsApp Web's local storage. WhatsApp DOM selectors are heuristic and may need updates when WhatsApp changes its interface.

## Compatibility and limitations

This is a Servoshell-based integration, not a claim that WhatsApp Web is fully supported by Servo.

- Servo's WebRTC preferences are enabled at launch; Servoshell is built with its default GStreamer media feature.
- Camera/microphone permission prompts, actual media capture, WebRTC calls, and screen capture depend on the Servo revision and installed GStreamer runtime.
- The Share button activates WhatsApp's own UI. If Servo does not implement the required `getDisplayMedia()` path, screen sharing will not work; the button cannot add that engine capability.
- The local preview detector uses video element mute state and local track settings. It is heuristic.
- Remote full-view uses the largest detected non-local video element. WhatsApp layout changes can invalidate this heuristic.
- Password lock from the Electron prototype is not represented as a security feature here. A password prompt stored in page local storage would not be a trustworthy OS-level lock.
- The loopback control endpoint is restricted by Origin and binds only to localhost. It is not exposed on the LAN.
- No Chromium, Chrome, Electron, or WebView2 fallback is used.

## Acceptance gates

1. Windows x64 Servoshell build completes and launches the frameless window.
2. WhatsApp Web renders, accepts mouse/keyboard input, and can log in.
3. Login/session state survives restart.
4. Camera and microphone permissions work and a real WhatsApp call connects.
5. WhatsApp screen sharing works through its native call control.
6. Hide/show local preview, remote full view, privacy blur, topmost, drag, minimize, and close work during an active call.

Until gates 2–5 pass on a Windows machine with camera, microphone, and a second WhatsApp participant, call and screen-share compatibility must be treated as unverified.

## References

- [Servo project structure — Servoshell is the example browser](https://book.servo.org/design-documentation/project-structure.html)
- [Servoshell command-line options](https://book.servo.org/trying/running-servoshell.html)
- [Servo Windows build requirements](https://book.servo.org/building/windows.html)
- [Servo embedding overview and media build notes](https://book.servo.org/embedding/overview.html)
- [Servo experimental web-platform features](https://book.servo.org/design-documentation/experimental-features.html)
