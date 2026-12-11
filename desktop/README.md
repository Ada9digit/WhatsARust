# WhatsApp Float Desktop

Electron-based frameless desktop wrapper for WhatsApp Web.

## Requirements

- Windows 10/11 x64 (primary target)
- Node.js 20 or later
- npm

## Run from source

```powershell
cd desktop
npm install
npm start
```

Build a Windows x64 installer:

```powershell
npm run dist
```

The installer is written to `desktop/dist/`. The GitHub Actions workflow also builds and uploads the installer as an artifact.

## Features

- Frameless Electron window with draggable title strip and native minimize, maximize/restore, and close actions.
- WhatsApp Web loaded from the official `https://web.whatsapp.com/` origin.
- Screen sharing is requested through WhatsApp's own call controls. Electron supplies a native source chooser for the display-capture request and only grants the selected screen/window.
- Local preview visibility toggle. This changes preview visibility only; it does not stop the local camera track.
- Remote video full-view toggle using a best-effort DOM classification heuristic.
- Privacy blur for chat-list rows (names and message previews), conversation-header names, contact photos, and media in the message panel. Hovering a blurred target reveals it temporarily.
- Optional password lock. The password is hashed locally with Node.js scrypt and stored in the app's user-data directory; it is never stored as plaintext or transmitted to a server. A configured lock is shown on app startup.

## Privacy behavior and limits

Privacy blur is a visual shoulder-surfing aid, not encryption or access control for WhatsApp data. It uses WhatsApp Web DOM selectors, which are not a stable public API; a WhatsApp UI update may require selector changes. Hover reveal is intentional and means anyone controlling the pointer can reveal a blurred target. The password lock overlays the app UI; it does not lock the Windows account or protect data from a person with access to the same Windows user profile or application files.

The desktop client adds no analytics, telemetry, or tracking endpoint. WhatsApp Web itself continues to communicate with WhatsApp under its own privacy policy. Local settings are stored in the Electron app's user-data directory.

## Limitations

WhatsApp Web is a third-party application and does not expose a stable public DOM API for call controls. The toolbar locates the screen-share control by accessible label/title text and identifies local video by its muted state. WhatsApp UI changes, localization, or different call layouts may require selector updates. If the local/remote video heuristic does not match a future WhatsApp build, use WhatsApp's native controls.

The app does not bypass WhatsApp permissions, account restrictions, or call security. Camera, microphone, and screen sharing remain subject to user permission and WhatsApp's own call flow. The display source chooser shows screen/window names; the user must explicitly select a source.

This desktop wrapper is additive. The existing browser extension and Win32 native host remain available and are not removed by this migration.
