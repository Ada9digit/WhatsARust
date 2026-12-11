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

## Limitations

WhatsApp Web is a third-party application and does not expose a stable public DOM API for call controls. The toolbar locates the screen-share control by accessible label/title text and identifies local video by its muted state. WhatsApp UI changes, localization, or different call layouts may require selector updates. If the local/remote video heuristic does not match a future WhatsApp build, use WhatsApp's native controls.

The app does not bypass WhatsApp permissions, account restrictions, or call security. Camera, microphone, and screen sharing remain subject to user permission and WhatsApp's own call flow. The display source chooser shows screen/window names; the user must explicitly select a source.

This desktop wrapper is additive. The existing browser extension and Win32 native host remain available and are not removed by this migration.
