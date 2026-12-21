# WhatsARusT

**Keep WhatsApp Web always on top, and blur what's private. A small, free Windows companion written in Rust.**

[![Build](https://github.com/Ada9digit/WhatsARust/actions/workflows/build-native-host.yml/badge.svg)](https://github.com/Ada9digit/WhatsARust/actions/workflows/build-native-host.yml)
![Windows 10/11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)
![Rust](https://img.shields.io/badge/made%20with-Rust-orange)
![License MIT](https://img.shields.io/badge/license-MIT-green)

## Why you will like it

| | |
|---|---|
| **Always on top** | One click in the toolbar keeps your WhatsApp window above every other window. Turn it off and everything goes back exactly as it was. |
| **Five privacy blurs** | Blur contact names, photos, media, chat previews and message text, each on its own. Hover over a blurred item to peek. |
| **Tiny and native** | Tray app and helper are native Rust programs (about 300 KB each). No Electron, no bundled browser, no .NET. |
| **Uses your browser** | Works with the Brave or Chrome you already have. Sign-in, chats and calls stay in the official WhatsApp Web. |
| **Free, no admin needed** | Open source (MIT). Installs into your own user folder. |

## Install or update

Open **Command Prompt** and run:

```cmd
curl.exe -L -o Install-WhatsARusT.bat "https://raw.githubusercontent.com/Ada9digit/WhatsARust/main/installer/Install-WhatsARusT.bat"
Install-WhatsARusT.bat
```

Running it again later **updates**: the old version is closed and removed, the new one is installed.

**One-time browser step** (your browser does not allow this to be automatic):

1. On the extensions page the installer opens, turn on **Developer mode**.
2. Choose **Load unpacked** and pick the `extension` folder shown by the installer.
3. Start **WhatsARusT** from the Start Menu. After an update, press **Reload** on the extension.

## Use it

- **Toolbar icon:** toggle **Always on Top** and the five privacy blurs.
- **Tray icon:** double-click for the dashboard; right-click for *Open WhatsApp Web* or *Exit*.
- **Blurred item:** hover to reveal it for a moment.

## Uninstall

```cmd
curl.exe -L -o Uninstall-WhatsARusT.bat "https://raw.githubusercontent.com/Ada9digit/WhatsARust/main/installer/Uninstall-WhatsARusT.bat"
Uninstall-WhatsARusT.bat
```

## Good to know

- Needs Windows 10 or 11 (x64), Brave or Chrome (Brave is preferred), and a WhatsApp account.
- The extension must be loaded in your browser's **default profile**.
- The blur filters hide content on screen only. They do not stop screenshots, screen recording or other extensions, and they may need an update when WhatsApp changes its page.
- The extension only runs on `web.whatsapp.com`, and it does not read or send your chats anywhere.
- Always on top finds windows by their title ("WhatsApp"), so call windows with other titles may not be pinned.
- Install is confirmed working. Tray behavior and Always on Top are not yet confirmed on every Windows setup. Please open an issue if something does not work.

## License

MIT. See [LICENSE](LICENSE).
