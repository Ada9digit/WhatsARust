# WhatsARusT

**WhatsARusT is a lightweight Windows companion window for WhatsApp Web.** It uses the installed Brave or Chrome process for rendering and browser runtime. It does not bundle Chromium, WebView2, Electron, Servo, .NET, or a JavaScript engine.

## What this build does

- Opens a dedicated WhatsARusT companion window from the browser extension button.
- Opens or focuses WhatsApp Web in a separate browser popup.
- Keeps the companion window above other windows when the optional Windows Native Messaging helper is installed.
- Automatically applies Always-on-Top to browser windows heuristically identified as WhatsApp call windows.
- Provides minimize and close controls for the companion window.
- Keeps the companion UI separate from WhatsApp Web; it does not inject or read message contents, contacts, credentials, or page DOM.

## Important functional boundary

WhatsARusT currently acts as a companion and launcher, not an independent WhatsApp client. The official WhatsApp Web application remains responsible for sign-in, chats, voice/video calls, screen sharing, camera preview, remote participant display, and WhatsApp privacy controls. These functions are not exposed through a supported public API for personal WhatsApp accounts. Implementing a separate client for them would require an unsupported private protocol or reverse engineering and is not included.

The companion's custom UI does not embed web.whatsapp.com. It launches the official service in a separate browser window. Browser permission prompts for camera, microphone, and screen sharing are handled by Brave/Chrome and WhatsApp Web.

## Requirements

- Windows 10 or Windows 11, x64
- Current Brave or Google Chrome
- Internet access and a WhatsApp account
- Optional: native helper built by GitHub Actions for Windows Always-on-Top integration

## Install from source

1. Open brave://extensions or chrome://extensions.
2. Enable Developer mode and choose **Load unpacked**.
3. Select this repository's extension directory.
4. Copy the extension ID shown by the browser.
5. Download the WhatsARusT-Windows-x64 artifact from GitHub Actions, then place WhatsAppFloat.Host.exe at native-host/bin/WhatsAppFloat.Host.exe.
6. Run installer/Install-WhatsAppFloat.bat, enter the extension ID, and restart the browser.
7. Click the extension icon to open WhatsARusT. Use **Open WhatsApp Web** to open the official service in its own window.

The native helper installer registers the host for Brave, Chrome, Edge, Vivaldi, and Chromium. Extension installation remains a manual browser step.

## Build

GitHub Actions builds the native helper with MSVC on windows-latest, validates the extension manifest and JavaScript syntax, and packages the extension. No local compiler or Rust toolchain is required.

Create a version tag such as v4.0.0 to build the Windows release packages. The MSI is a per-user package of the extension and helper files; the browser extension still requires manual loading and native-host registration.

## Limitations requiring Windows verification

- Browser popup appearance and focus behavior vary by Brave/Chrome version and profile policy.
- Always-on-Top call-window detection relies on browser window titles and is heuristic.
- Native Messaging registration and helper behavior must be verified on the target Windows installation.
- Closing the browser process stops the companion because the browser supplies its runtime.
- No independent chat UI, custom call controls, preview blur, remote-video fullscreen, or screen-share controls are implemented in this companion release.

## License

See LICENSE.
