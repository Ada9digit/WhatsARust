<p align="center"><img src="assets/icon-256.png" width="128" alt="WhatsAppRS logo"></p>

# WhatsAppRS

**WhatsApp Web in its own small window for Windows, Linux and macOS, with always-on-top and privacy blur.**

[![Build](https://github.com/Ada9digit/WhatsAppRS/actions/workflows/build.yml/badge.svg)](https://github.com/Ada9digit/WhatsAppRS/actions/workflows/build.yml)
![Windows 10/11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6) ![Linux](https://img.shields.io/badge/Linux-x64-FCC624) ![macOS](https://img.shields.io/badge/macOS-Apple%20Silicon-000000)
![License MIT](https://img.shields.io/badge/license-MIT-green)

<p align="center"><img src="docs/screenshot.png" width="760" alt="WhatsAppRS window (names and messages replaced for privacy)"></p>

*Screenshot on Windows. Names, photos and messages are replaced with placeholders.*

<p align="center"><img src="docs/screenshot-blur.png" width="760" alt="Same window with Privacy blur on"></p>

*The same window with Privacy blur on: names, photos and message text are blurred (an illustration made from the screenshot above; the real filter is applied by the page).*

## What this is (honestly)

- **An unofficial add-on for WhatsApp Web.** Not made by, affiliated with or endorsed by WhatsApp or Meta. "WhatsApp" is their trademark.
- **A Rust program wrapped around a browser engine.** `WhatsAppRS.exe` is written in Rust, but it does **not** contain its own browser. It opens the real `web.whatsapp.com` inside Microsoft **Edge WebView2**, the Chromium-based component that comes with Windows 11 (and most Windows 10 PCs). So the app is Rust, the page rendering is Chromium, and the blur filters and call helpers are three small JavaScript files in `app/src/` that the app injects into the page (a web page can only be changed with JavaScript, so that part cannot be Rust). It is **not** "pure Rust" and not a WhatsApp client written from scratch.
- **It does not read, send or store your messages.** You sign in to WhatsApp Web as usual (scan the QR code once). The app only changes how the page looks on your screen.
- **No ban guarantee.** It loads the official web client and does not automate anything, which keeps the risk low, but nobody can promise an account will never be restricted. Do not use it with bots or bulk-messaging tools.

## What it does

| | |
|---|---|
| **Call window (picture-in-picture style)** | Voice and video calls open in their own small window without a title bar or address bar. It starts in the bottom-right corner, you drag it from its top edge, and it can stay **on top** of other windows (**Calls > Call window always on top**, on by default). |
| **Slide to the side** | **Calls > Slide call window to the side**: when the mouse leaves the call window it slides to the nearest screen edge and leaves a thin strip showing. Move the mouse onto the strip to slide it back. |
| **Blur background** | **Calls > Blur background** blurs your own camera picture except a soft oval in the middle. It is not real person detection: if you lean out of the oval, you get blurred too. Takes effect when the camera starts (toggle your camera off and on in the call). |
| **Settings inside the call window** | The small gear in the call window's top-right corner opens the same call options (on top, slide, blur, save diagnostics). |
| **Downloads** | Files go to your Downloads folder by default. **Window > Download folder...** picks another one, **Window > Open download folder** opens it, and the title bar shows the path of the last saved file. Existing names are never overwritten (`file (2).pdf`). |
| **Notifications** | **Window > Notifications** (on by default) lets WhatsApp Web show desktop notifications. Windows may still need notifications allowed in its own settings. Turning it off blocks new requests; one already granted can be revoked in Windows notification settings. |
| **Several accounts** | **Accounts > Add account** creates "Account 2", "Account 3", ... and opens each in its own window with its own sign-in (scan the QR code once per account). **Accounts > Open ...** reopens one; the window title shows which account it is. **Accounts > Open accounts folder** shows where the sign-in data lives: delete a folder there (and its line in `profiles.txt`) to remove an account. Settings, download folder and menu choices are shared by all accounts. |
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

### Linux and macOS (new, untested on real machines)

CI builds both, but a person has not run them yet. Expect rough edges and please open an issue.

**Linux (x64).** Needs WebKitGTK 4.1 (Debian/Ubuntu: `sudo apt install libwebkit2gtk-4.1-0`), `notify-send` for notifications (package `libnotify-bin`) and `xdg-open`.

```sh
curl -L -o WhatsAppRS "https://raw.githubusercontent.com/Ada9digit/WhatsAppRS/main/app/bin/WhatsAppRS-linux-x86_64"
chmod +x WhatsAppRS && ./WhatsAppRS
```

**macOS (Apple Silicon, macOS 11+).** Download `WhatsAppRS-macos-arm64.zip` from `app/bin/` (or the Releases page), unzip, and open `WhatsAppRS.app`. It is not notarized: the first time, right-click the app, choose Open, then confirm (or allow it in System Settings > Privacy & Security). Allow camera and microphone when asked.

Differences from Windows:

- The call window keeps the normal system title bar (move and resize like any window). It still opens in the bottom-right corner and can stay on top. Its options are in the main window's **Calls** menu.
- **Slide to the side** is Windows-only for now.
- The page is rendered by the system WebKit (WebKitGTK / WKWebView), not Chromium. Some WhatsApp Web features, such as voice and video calls, may behave differently or not work at all in WebKit.
- Several accounts: on macOS each extra account needs macOS 14 or newer (older systems share one sign-in). Linux and Windows have no such limit.
- Data is stored in `~/.local/share/WhatsAppRS` (Linux) or `~/Library/Application Support/WhatsAppRS` (macOS). Extensions are Windows-only.

## Check version and update

- **Version:** **Help > About / version** shows the version and the build it came from (the first 7 characters of the commit).
- **Update inside the app:** **Help > Check for updates** asks GitHub whether a newer build is published. If there is one, it asks you; on **Yes** it downloads the build, checks its SHA-256 against the published checksum, swaps the program file and restarts. Your sign-in and settings stay. It only checks when you click; it never updates by itself. Needs `curl` (built into Windows 10/11 and macOS; install it on Linux if missing) and a program folder you can write to. Builds are not code-signed, so you trust this repository as the source.
- **Update by hand:** run the install command for your system again.
- **Latest builds:** the Actions tab of this repository, or the files in `app/bin/`.

## Good to know

- **Calls are the least tested part.** The borderless call window, the slide-to-side behavior and the blur option were written without being able to run Windows here. If a call window looks wrong or a call fails to start, please open an issue.
- **Memory:** it is a full Chromium page, so it uses about as much memory as WhatsApp Web in any Chromium browser. On the author's PC it was around 1.3 GB with a large chat open, roughly on par with Brave with many tabs. It trims memory while minimized, but do not expect a big saving.
- **Blur is visual only.** It does not stop screenshots, screen recording or screen sharing, and WhatsApp can change its page at any time, so a filter (photos are the most fragile) may stop matching until it is updated.
- **Separate sign-in.** The app keeps its own profile in `%LOCALAPPDATA%\WhatsAppRS`, so you scan the QR code once, separately from your browser.
- **Unsigned program.** Windows SmartScreen may warn about it. The file is built by GitHub Actions from this repository.
- **Tested lightly.** Built and run on the author's Windows PC only. Calls, camera and microphone are untested. Please open an issue if something breaks.

## License

MIT. See [LICENSE](LICENSE).
