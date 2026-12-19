# WhatsARusT

**WhatsARusT is a lightweight Windows desktop companion and browser extension for WhatsApp Web.** Its native runner provides a system-tray entry point. The installed Brave or Chrome process provides rendering, JavaScript, WebRTC, authentication, chats, and calls. No Chromium, WebView2, Electron, Servo, .NET, or JavaScript engine is bundled.

## Quick install

Download and run the [Windows BAT installer](installer/Install-WhatsARusT.bat):

```cmd
curl.exe -L -o Install-WhatsARusT.bat "https://raw.githubusercontent.com/Ada9digit/WhatsARust/main/installer/Install-WhatsARusT.bat"
Install-WhatsARusT.bat
```

Files are installed under `%LOCALAPPDATA%\Programs\WhatsARusT`. Administrator permission is not required.

**Updating:** run the same installer again. It closes the running old version, deletes the old `extension` folder, and installs the newest version from `main`. After an update, open the browser extensions page and press **Reload** on WhatsARusT. If you have never loaded the extension, follow First-run setup below.

## Desktop runner

The installer places `WhatsARusT.Runner.exe` in the installation directory and creates a Start Menu shortcut.

- Double-click the tray icon to open the WhatsARusT dashboard.
- Right-click the tray icon to open the dashboard, open WhatsApp Web, or exit the runner.
- The runner opens extension UI in a Brave or Chrome app window. It does not render web content itself.
- The runner is single-instance and stays in the Windows notification area until Exit is selected.
- The runner checks the standard Brave and Chrome installation locations and prefers Brave when both are installed.

The extension must first be loaded into the browser's **default profile** using the one-time **Load unpacked** step. The runner targets that profile; a separately loaded extension in another browser profile will not be visible to it. Keep the installed extension directory in place.

## First-run setup

1. Run the BAT installer.
2. On the browser extensions page opened by the installer, enable Developer mode.
3. Select **Load unpacked** and choose the exact `extension` directory printed by the installer.
4. Launch **WhatsARusT** from the Windows Start Menu.
5. Double-click the tray icon to reopen the dashboard. Right-click it to open WhatsApp Web or exit.

The manual **Load unpacked** step is required because a normal user-level BAT installer cannot silently install an unsigned unpacked extension in a consumer browser profile. The installer derives the extension ID from the stable public key in `manifest.json` and registers the Native Messaging helper for Brave and Chrome automatically.

## What this build does

- Native Windows system-tray runner for opening and focusing the companion dashboard.
- Browser-toolbar popup with a WhatsApp **Always on Top** toggle.
- Native Messaging helper that applies the Windows topmost flag to visible Chromium browser windows whose title contains "WhatsApp".
- Five independent visual privacy filters: contact names, contact photos, media, chat-list message previews, and in-chat message text.
- Persistent privacy and Always-on-Top settings in browser extension storage.

## Always-on-Top behavior

The extension service worker starts `WhatsAppFloat.Host.exe` through Native Messaging. The helper scans visible top-level windows belonging to supported Chromium browsers every 500 ms and matches window titles containing "WhatsApp". It applies `HWND_TOPMOST` while enabled and restores each window's previous topmost state when disabled or when the helper exits. The dashboard itself is not the target. The browser must remain running. Call pop-out windows are included only if their title contains "WhatsApp".

## Privacy filter scope and limitations

Privacy filters target chat-list names and avatar containers, the selected conversation title/avatar, message previews, media, and in-chat message text. Hover over a blurred target to reveal it temporarily. Filters use WhatsApp Web DOM selectors and may need maintenance when WhatsApp changes its page structure. They visually obscure content; they do not encrypt or delete data, and they do not protect content from screenshots, screen recording, browser extensions with broader access, or the WhatsApp service itself. Notification content rendered outside the WhatsApp Web page is not controlled.

The extension requests access to `https://web.whatsapp.com/*` to apply these filters. It does not extract or transmit page content.

## Requirements

- Windows 10 or Windows 11, x64
- Current Brave or Google Chrome, with the extension loaded in the default profile
- Internet access and a WhatsApp account

## Build and validation

GitHub Actions compiles both Windows executables with MSVC on `windows-latest`, validates installer scripts and extension JavaScript, and packages build artifacts. No local compiler or Rust toolchain is required.

## Functional boundary

WhatsARusT is a desktop companion and launcher, not an independent WhatsApp client. The official WhatsApp Web application remains responsible for sign-in, chats, voice/video calls, screen sharing, camera preview, and remote participant display. WhatsApp does not expose a supported public API for implementing a separate personal-account client.

## Limitations requiring Windows verification

- Browser app-window launch depends on the extension being loaded in the default browser profile.
- Browser selection prefers Brave, then Chrome; profile selection is not configurable in this runner version.
- Always-on-Top window matching depends on browser window titles; call-window title variants need verification.
- Native Messaging registration, tray behavior, and helper behavior must be verified on the target Windows installation.
- Privacy selectors must be checked against the current WhatsApp Web DOM.

## License

See LICENSE.
