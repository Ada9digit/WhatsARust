<p align="center"><img src="assets/icon-256.png" width="128" alt="WhatsAppRS logo"></p>

# WhatsAppRS

**WhatsApp Web in its own small Windows window, with always-on-top and privacy blur.**

[![Build](https://github.com/Ada9digit/WhatsAppRS/actions/workflows/build-native-host.yml/badge.svg)](https://github.com/Ada9digit/WhatsAppRS/actions/workflows/build-native-host.yml)
![Windows 10/11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)
![License MIT](https://img.shields.io/badge/license-MIT-green)

## What this is (honestly)

- **An unofficial add-on for WhatsApp Web.** Not made by, affiliated with or endorsed by WhatsApp or Meta. "WhatsApp" is their trademark.
- **A Rust program wrapped around a browser engine.** `WhatsAppRS.exe` is written in Rust, but it does **not** contain its own browser. It opens the real `web.whatsapp.com` inside Microsoft **Edge WebView2**, the Chromium-based component that comes with Windows 11 (and most Windows 10 PCs). So the app is Rust, the page rendering is Chromium, and the blur filters are a small piece of JavaScript and CSS. It is **not** "pure Rust" and not a WhatsApp client written from scratch.
- **It does not read, send or store your messages.** You sign in to WhatsApp Web as usual (scan the QR code once). The app only changes how the page looks on your screen.
- **No ban guarantee.** It loads the official web client and does not automate anything, which keeps the risk low, but nobody can promise an account will never be restricted. Do not use it with bots or bulk-messaging tools.

## What it does

| | |
|---|---|
| **Call window (picture-in-picture style)** | Voice and video calls open in their own small window without a title bar or address bar. It starts in the bottom-right corner, you drag it from its top edge, and it can stay **on top** of other windows (**Calls > Call window always on top**, on by default). |
| **Slide to the side** | **Calls > Slide call window to the side**: when the mouse leaves the call window it slides to the nearest screen edge and leaves a thin strip showing. Move the mouse onto the strip to slide it back. |
| **Hide my video preview** | **Calls > Hide my video preview** hides your own small camera picture in the call window. This is a best-effort guess at which video is yours (see below). |
| **Blur background** | **Calls > Blur background** blurs your own camera picture except a soft oval in the middle. It is not real person detection: if you lean out of the oval, you get blurred too. Takes effect when the camera starts (toggle your camera off and on in the call). |
| **Settings inside the call window** | The small gear in the call window's top-right corner opens the same call options (on top, slide, hide preview, blur). |
| **Downloads** | Files go to your Downloads folder by default. **Window > Download folder...** picks another one, **Window > Open download folder** opens it, and the title bar shows the path of the last saved file. Existing names are never overwritten (`file (2).pdf`). |
| **Notifications** | **Window > Notifications** (on by default) lets WhatsApp Web show desktop notifications. Windows may still need notifications allowed in its own settings. Turning it off blocks new requests; one already granted can be revoked in Windows notification settings. |
| **Privacy blur** | Blurs contact names, contact photos, media, chat previews and message text, each on its own. Menu: **Privacy blur**. Hover over a blurred item to reveal it. |
| **Remembers your choices** | Your menu settings are saved between runs. |
| **Links open in your browser** | Anything that is not WhatsApp opens in your default browser, not inside the app. |
| **Extensions (experimental)** | Unpacked Chromium extensions placed in `%LOCALAPPDATA%\WhatsAppRS\extensions\<name>` are loaded. Not tested with many extensions. |

## Install

Open **Command Prompt** and run:

```cmd
curl.exe -L -o WhatsAppRS.exe "https://raw.githubusercontent.com/Ada9digit/WhatsAppRS/main/app/bin/WhatsAppRS.exe"
WhatsAppRS.exe
```

To update, run the same two lines again. To uninstall, delete `WhatsAppRS.exe` and the folder `%LOCALAPPDATA%\WhatsAppRS`.

Needs Windows 10 or 11 (64-bit) and the WebView2 Runtime. If Windows says it is missing, install the "Evergreen" runtime from Microsoft.

## Good to know

- **Calls are the least tested part.** The borderless call window, the slide-to-side behavior and the hide-my-preview option were written without being able to run Windows here. If a call window looks wrong or a call fails to start, please open an issue; the browser-extension edition below is unaffected.
- **Hide my preview is a guess.** WhatsApp does not label which video is you, so the app hides the mirrored picture (or a smaller muted one). It can hide the wrong tile or miss yours if WhatsApp changes its call page.
- **Memory:** it is a full Chromium page, so it uses about as much memory as WhatsApp Web in any Chromium browser. On the author's PC it was around 1.3 GB with a large chat open, roughly on par with Brave with many tabs. It trims memory while minimized, but do not expect a big saving.
- **Blur is visual only.** It does not stop screenshots, screen recording or screen sharing, and WhatsApp can change its page at any time, so a filter (photos are the most fragile) may stop matching until it is updated.
- **Separate sign-in.** The app keeps its own profile in `%LOCALAPPDATA%\WhatsAppRS`, so you scan the QR code once, separately from your browser.
- **Unsigned program.** Windows SmartScreen may warn about it. The file is built by GitHub Actions from this repository.
- **Tested lightly.** Built and run on the author's Windows PC only. Calls, camera and microphone are untested. Please open an issue if something breaks.

## Alternative: browser-extension edition

If you would rather keep using Brave or Chrome (and share its memory with your other tabs), there is also a browser extension with a small tray app and Always-on-Top helper, all Rust except the extension itself (browsers require JavaScript for that part).

```cmd
curl.exe -L -o Install-WhatsAppRS.exe "https://raw.githubusercontent.com/Ada9digit/WhatsAppRS/main/installer/bin/Install-WhatsAppRS.exe"
Install-WhatsAppRS.exe
```

Then, once, in your browser: turn on **Developer mode** on the extensions page, choose **Load unpacked** and pick the extension folder the installer prints. Remove it again with `Install-WhatsAppRS.exe --uninstall`.

## License

MIT. See [LICENSE](LICENSE).
