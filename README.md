# WhatsARusT

**WhatsARusT is a lightweight Windows companion and browser extension for WhatsApp Web.** It uses the installed Brave or Chrome process for rendering and browser runtime. It does not bundle Chromium, WebView2, Electron, Servo, .NET, or a JavaScript engine.

## Quick install

Download the [Windows BAT installer](installer/Install-WhatsARusT.bat), then run these commands in Command Prompt:

```cmd
curl.exe -L -o Install-WhatsARusT.bat "https://raw.githubusercontent.com/Ada9digit/WhatsARust/feature/browser-companion/installer/Install-WhatsARusT.bat"
Install-WhatsARusT.bat
```

The installer places files under `%LOCALAPPDATA%\Programs\WhatsARusT`. No administrator permission is required. Follow the one-time **Load unpacked** step shown by the installer.

## What this build does

- Provides a browser-toolbar popup with a WhatsApp-marked **WhatsApp Always on Top** toggle.
- Uses a small Windows Native Messaging helper to apply the Windows topmost window flag to browser windows whose title identifies WhatsApp.
- The companion dashboard remains available for opening WhatsApp Web and controlling five independent privacy filters: contact names, contact photos, media, chat-list message previews, and in-chat message text.
- Saves privacy and Always-on-Top toggle states in browser extension storage.
- Keeps the companion dashboard separate from WhatsApp Web; the dashboard is not required to remain open for the browser extension's Always-on-Top control.

## Install using one downloaded file

Download and run [Install-WhatsARusT.bat](installer/Install-WhatsARusT.bat). The BAT downloads the PowerShell installer and current branch package from this GitHub repository, then installs files under:

`%LOCALAPPDATA%\Programs\WhatsARusT`

No administrator permission or machine-wide installation is required. During setup, the installer derives the extension ID from the stable public key in `manifest.json` and registers the Native Messaging helper for Brave and Chrome automatically. It then opens the browser extensions page. Enable Developer mode, choose **Load unpacked**, and select the exact `extension` folder printed by the installer. No extension ID copy/paste is required.

The browser requires this one-time manual **Load unpacked** step because an unsigned unpacked extension cannot be silently installed by a normal user-level BAT script. Keep the installed extension folder in place. After loading it, the extension service worker connects to Native Messaging and the browser launches the helper automatically. The helper remains active while the browser keeps that connection open; it is not intended to be started manually.

## Always-on-Top behavior

The extension toolbar popup contains a WhatsApp icon and the **WhatsApp Always on Top** toggle. The native helper scans visible top-level windows belonging to supported Chromium browsers every 500 ms and matches windows whose title contains "WhatsApp". It applies `HWND_TOPMOST` while enabled and restores each window's previous topmost state when disabled or when the helper exits. The companion window itself is not the target. The browser must remain running. WhatsApp call pop-out windows are matched only if their browser window title also contains "WhatsApp".

Window matching depends on the browser window title. If a browser version uses a different title for WhatsApp pop-out/call windows, that window may not be detected; verify on the target Windows installation.

## Privacy filter scope and limitations

Privacy filters target chat-list names and avatar containers, the selected conversation title/avatar, message previews, media, and in-chat message text. Hover over a blurred target to reveal it temporarily. Filters use WhatsApp Web DOM selectors and may need maintenance when WhatsApp changes its page structure. They visually obscure content; they do not encrypt or delete data, and they do not protect content from screenshots, screen recording, browser extensions with broader access, or the WhatsApp service itself. Notification content rendered outside the WhatsApp Web page is not controlled.

The extension requests access to `https://web.whatsapp.com/*` so it can apply these filters. It does not extract or transmit page content.

## Requirements

- Windows 10 or Windows 11, x64
- Current Brave or Google Chrome
- Internet access and a WhatsApp account

## Build and validation

GitHub Actions builds the native helper with MSVC on `windows-latest`, validates the extension manifest and JavaScript syntax, and packages the extension. No local compiler or Rust toolchain is required.

## Functional boundary

WhatsARusT is a companion and launcher, not an independent WhatsApp client. The official WhatsApp Web application remains responsible for sign-in, chats, voice/video calls, screen sharing, camera preview, and remote participant display. WhatsApp does not expose a supported public API for implementing a separate personal-account client.

## Limitations requiring Windows verification

- Browser popup appearance and focus behavior vary by Brave/Chrome version and profile policy.
- The Always-on-Top helper identifies WhatsApp windows by browser title; call-window title variants need verification.
- Native Messaging registration and helper behavior must be verified on the target Windows installation.
- Privacy selectors must be checked against the current WhatsApp Web DOM.

## License

See LICENSE.
