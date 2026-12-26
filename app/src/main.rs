//! WhatsAppRS standalone window.
//!
//! Shows WhatsApp Web in the system WebView2 control (no browser extension, no
//! separate browser). A small script (`inject.js`) adds the privacy blur filters
//! (called from the native menu bar). Calls open in a borderless, draggable window of our own
//! (optionally always on top and sliding to the screen edge). Settings persist in %LOCALAPPDATA%\\WhatsAppRS\\settings.txt.

#![cfg_attr(windows, windows_subsystem = "windows")]

const HOME: &str = "https://web.whatsapp.com/";

/// Host part of an `http(s)` URL, lower-cased. `None` for other schemes.
fn http_host(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let authority = authority.rsplit('@').next()?;
    let host = authority.split(':').next()?;
    (!host.is_empty()).then(|| host.to_lowercase())
}

/// Pages that stay inside the app window. Everything else opens in the default browser.
fn stays_in_app(url: &str) -> bool {
    if url.starts_with("about:") || url.starts_with("blob:") || url.starts_with("data:") {
        return true;
    }
    match http_host(url) {
        Some(h) => {
            h == "whatsapp.com"
                || h.ends_with(".whatsapp.com")
                || h == "whatsapp.net"
                || h.ends_with(".whatsapp.net")
        }
        None => false,
    }
}


/// Version text shown in Help > About: crate version plus the commit CI built it from, when known.
fn version_text() -> String {
    match option_env!("GITHUB_SHA") {
        Some(sha) if sha.len() >= 7 => format!("{} ({})", env!("CARGO_PKG_VERSION"), &sha[..7]),
        _ => env!("CARGO_PKG_VERSION").to_string(),
    }
}


mod updater;

/// Progress messages from the update threads to the window.
#[derive(Debug)]
enum UpdateStep {
    Info(String),
    Offer { source: String, sha256: String },
    Installed,
    Failed(String),
}

/// Ask GitHub whether a newer build is published (in a background thread).
fn start_check(tx: impl Fn(UpdateStep) + Send + 'static) {
    std::thread::spawn(move || {
        tx(match updater::check() {
            Ok(updater::Check::Newer { source, sha256 }) => UpdateStep::Offer { source, sha256 },
            Ok(updater::Check::Current) => UpdateStep::Info(format!("You have the latest version ({}).", version_text())),
            Ok(updater::Check::DevBuild) => UpdateStep::Info(
                "This copy was not built by GitHub, so it cannot be compared. Install a published build to get updates.".into(),
            ),
            Err(e) => UpdateStep::Info(e),
        })
    });
}

fn start_install(sha256: String, tx: impl Fn(UpdateStep) + Send + 'static) {
    std::thread::spawn(move || {
        tx(match updater::install(&sha256) {
            Ok(()) => UpdateStep::Installed,
            Err(e) => UpdateStep::Failed(e),
        })
    });
}

fn offer_text(source: &str) -> String {
    format!(
        "A newer build is available (commit {}). You have {}.\n\nDownload and install it now? The app restarts afterwards.",
        &source[..source.len().min(7)],
        version_text()
    )
}

const REPO_URL: &str = "https://github.com/Ada9digit/WhatsAppRS";

// ---- accounts (profiles): each one has its own sign-in, kept in its own folder ----

/// Profile name from `--profile NAME` on the command line (default profile is "default").
fn profile_from_args(args: &[String]) -> String {
    args.iter()
        .position(|a| a == "--profile")
        .and_then(|i| args.get(i + 1))
        .and_then(|n| clean_profile(n))
        .unwrap_or_else(|| "default".to_string())
}

/// Letters, digits, space, `_` and `-`, at most 32 characters. Anything else is rejected so a name
/// can never point outside the profiles folder.
fn clean_profile(name: &str) -> Option<String> {
    let n = name.trim();
    let ok = !n.is_empty()
        && n.chars().count() <= 32
        && n.chars().all(|c| c.is_alphanumeric() || c == ' ' || c == '_' || c == '-');
    ok.then(|| n.to_string())
}

/// Profiles listed in `profiles.txt` (one per line). "default" is always first.
fn parse_profiles(text: &str) -> Vec<String> {
    let mut v = vec!["default".to_string()];
    for line in text.lines() {
        if let Some(n) = clean_profile(line) {
            if !v.iter().any(|x| x.eq_ignore_ascii_case(&n)) {
                v.push(n);
            }
        }
    }
    v
}

/// "Account 2", "Account 3", ... the first name not used yet.
fn next_profile_name(existing: &[String]) -> String {
    (2..)
        .map(|i| format!("Account {i}"))
        .find(|n| !existing.iter().any(|x| x.eq_ignore_ascii_case(n)))
        .unwrap()
}

/// Start another copy of this program for the given profile.
fn spawn_profile(name: &str) {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).args(["--profile", name]).spawn();
    }
}

/// Stable 16 bytes for a profile name (macOS keeps each profile's web data in its own store).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn profile_store_id(name: &str) -> [u8; 16] {
    let mut out = [0u8; 16];
    for (k, chunk) in out.chunks_mut(8).enumerate() {
        let mut h: u64 = 0xcbf29ce484222325 ^ (k as u64 * 0x9E37_79B9_7F4A_7C15);
        for b in name.to_lowercase().bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        chunk.copy_from_slice(&h.to_le_bytes());
    }
    out
}

/// User settings, persisted as `key=0/1` lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Settings {
    /// Keep the call window above other windows.
    call_top: bool,
    /// Slide the call window to the screen edge when the mouse leaves it.
    dock: bool,
    /// Blur the area around you in your own camera picture.
    blur_bg: bool,
    /// Let WhatsApp Web show desktop notifications.
    notify: bool,
    names: bool,
    photos: bool,
    media: bool,
    previews: bool,
    text: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            call_top: true,
            dock: false,
            blur_bg: false,
            notify: true,
            names: false,
            photos: false,
            media: false,
            previews: false,
            text: false,
        }
    }
}

impl Settings {
    fn parse(s: &str) -> Self {
        let mut out = Self::default();
        for line in s.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let on = v.trim() == "1";
            match k.trim() {
                "calltop" => out.call_top = on,
                "dock" => out.dock = on,
                "blurbg" => out.blur_bg = on,
                "notify" => out.notify = on,
                "names" => out.names = on,
                "photos" => out.photos = on,
                "media" => out.media = on,
                "previews" => out.previews = on,
                "text" => out.text = on,
                _ => {}
            }
        }
        out
    }

    fn serialize(&self) -> String {
        let b = |v: bool| if v { 1 } else { 0 };
        format!(
            "calltop={}\ndock={}\nblurbg={}\nnotify={}\nnames={}\nphotos={}\nmedia={}\npreviews={}\ntext={}\n",
            b(self.call_top),
            b(self.dock),
            b(self.blur_bg),
            b(self.notify),
            b(self.names),
            b(self.photos),
            b(self.media),
            b(self.previews),
            b(self.text)
        )
    }

    /// JSON understood by `inject.js` (`window.__war.set`).
    fn to_json(&self) -> String {
        format!(
            "{{\"contactNames\":{},\"contactPhotos\":{},\"media\":{},\"messagePreview\":{},\"inChatMessages\":{},\"notify\":{},\"blurBg\":{}}}",
            self.names, self.photos, self.media, self.previews, self.text, self.notify, self.blur_bg
        )
    }

    /// JSON understood by `call.js` (`window.__war_call_set`).
    fn call_json(&self) -> String {
        format!(
            "{{\"blurBg\":{}}}",
            self.blur_bg
        )
    }
}

/// Split the page's `title\u{1}body` notification message (already trimmed by the page, trimmed again here).
fn parse_notify(msg: &str) -> Option<(String, String)> {
    let rest = msg.strip_prefix("notify:")?;
    let (t, b) = rest.split_once('\u{1}').unwrap_or((rest, ""));
    let cut = |s: &str, n: usize| s.chars().filter(|c| *c != '\0').take(n).collect::<String>();
    Some((cut(t, 100), cut(b, 300)))
}

/// `dir/name`, or `dir/name (2).ext` etc. when that already exists.
fn unique_path(
    dir: &std::path::Path,
    name: &str,
    exists: impl Fn(&std::path::Path) -> bool,
) -> std::path::PathBuf {
    // Keep only the file name: never trust a path coming from the page.
    let name = name
        .rsplit(['/', '\\'])
        .next()
        .filter(|n| !n.is_empty() && *n != "." && *n != "..")
        .unwrap_or("download");
    let first = dir.join(name);
    if !exists(&first) {
        return first;
    }
    let p = std::path::Path::new(name);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or(name);
    let ext = p.extension().and_then(|s| s.to_str());
    for n in 2..10_000 {
        let cand = match ext {
            Some(e) => format!("{stem} ({n}).{e}"),
            None => format!("{stem} ({n})"),
        };
        let path = dir.join(cand);
        if !exists(&path) {
            return path;
        }
    }
    first
}

#[cfg_attr(not(windows), allow(dead_code))]
/// Where a docked window rests: the x of its left edge, given the monitor work area.
/// Returns `(shown_x, hidden_x, left_side)`.
fn dock_positions(
    win_left: i32,
    win_w: i32,
    work_left: i32,
    work_right: i32,
    sliver: i32,
) -> (i32, i32, bool) {
    let left_side = (win_left + win_w / 2) < (work_left + work_right) / 2;
    if left_side {
        (work_left, work_left - win_w + sliver, true)
    } else {
        (work_right - win_w, work_right - sliver, false)
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
/// One animation step of `cur` toward `target`: a third of the distance, at least 1 px.
fn slide_step(cur: i32, target: i32) -> i32 {
    let d = target - cur;
    if d == 0 {
        return cur;
    }
    let step = (d / 3).abs().max(1) * d.signum();
    cur + step
}

#[cfg(windows)]
mod call {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::num::NonZeroIsize;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::Relaxed};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    use wry::raw_window_handle::{
        HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
    };
    use wry::{
        NewWindowFeatures, NewWindowResponse, WebView, WebViewBuilder, WebViewBuilderExtWindows,
        WebViewExtWindows,
    };

    const CLASS: &str = "WhatsAppRS.CallHost";
    const TIMER_ID: usize = 1;
    const SLIVER: i32 = 18;
    const HIDE_AFTER_TICKS: u32 = 25;

    pub static CALL_TOP: AtomicBool = AtomicBool::new(true);
    pub static DOCK: AtomicBool = AtomicBool::new(false);
    static SCALE_PCT: AtomicU32 = AtomicU32::new(100);
    static CALL_HWND: AtomicIsize = AtomicIsize::new(0);
    static MENU_OPEN: AtomicBool = AtomicBool::new(false);

    /// Shared state for the in-call settings menu.
    #[derive(Clone)]
    pub struct Ctx {
        pub settings: std::sync::Arc<std::sync::Mutex<Settings>>,
        pub send: std::sync::Arc<dyn Fn(u32) + Send + Sync>,
    }

    thread_local! {
        /// Call webviews must stay alive while their window exists.
        static POPUPS: RefCell<Vec<(isize, WebView)>> = const { RefCell::new(Vec::new()) };
        static LEAVE_TICKS: Cell<u32> = const { Cell::new(0) };
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    struct Host(isize);

    impl HasWindowHandle for Host {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            let h =
                Win32WindowHandle::new(NonZeroIsize::new(self.0).ok_or(HandleError::Unavailable)?);
            Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(h)) })
        }
    }

    pub fn configure(s: &Settings, scale: f64) {
        CALL_TOP.store(s.call_top, Relaxed);
        DOCK.store(s.dock, Relaxed);
        SCALE_PCT.store((scale * 100.0) as u32, Relaxed);
    }

    /// Drop webviews whose window is gone.
    fn prune() {
        POPUPS.with(|p| {
            p.borrow_mut()
                .retain(|(h, _)| unsafe { IsWindow(*h as HWND) } != 0)
        });
        let cur = CALL_HWND.load(Relaxed);
        if cur != 0 && unsafe { IsWindow(cur as HWND) } == 0 {
            CALL_HWND.store(0, Relaxed);
        }
    }

    pub fn apply_top() {
        prune();
        let h = CALL_HWND.load(Relaxed);
        if h != 0 {
            unsafe {
                SetWindowPos(
                    h as HWND,
                    if CALL_TOP.load(Relaxed) {
                        HWND_TOPMOST
                    } else {
                        HWND_NOTOPMOST
                    },
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }

    pub fn apply_dock() {
        prune();
        let h = CALL_HWND.load(Relaxed);
        if h == 0 {
            return;
        }
        unsafe {
            if DOCK.load(Relaxed) {
                SetTimer(h as HWND, TIMER_ID, 30, None);
            } else {
                KillTimer(h as HWND, TIMER_ID);
                reveal(h as HWND);
            }
        }
    }

    /// Ask every call page to describe its videos; the page answers with a `diag:` message.
    pub fn request_diag() {
        POPUPS.with(|p| {
            for (_, wv) in p.borrow().iter() {
                let _ = wv.evaluate_script("window.__war_diag&&window.__war_diag()");
            }
        });
    }

    pub fn apply_call_settings(s: &Settings) {
        let js = format!(
            "window.__war_call_set&&window.__war_call_set({})",
            s.call_json()
        );
        POPUPS.with(|p| {
            for (_, wv) in p.borrow().iter() {
                let _ = wv.evaluate_script(&js);
            }
        });
    }

    unsafe fn work_area(hwnd: HWND) -> RECT {
        let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(mon, &mut mi);
        mi.rcWork
    }

    unsafe fn move_x(hwnd: HWND, x: i32, y: i32) {
        SetWindowPos(
            hwnd,
            null_mut(),
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }

    /// Put a docked window fully back on screen.
    unsafe fn reveal(hwnd: HWND) {
        let mut r: RECT = std::mem::zeroed();
        GetWindowRect(hwnd, &mut r);
        let wa = work_area(hwnd);
        let w = r.right - r.left;
        let x = r.left.clamp(wa.left, (wa.right - w).max(wa.left));
        if x != r.left {
            move_x(hwnd, x, r.top);
        }
    }

    /// Native settings menu shown from the gear button inside the call window.
    unsafe fn show_menu(hwnd: HWND, ctx: &Ctx) {
        let s = match ctx.settings.lock() {
            Ok(s) => *s,
            Err(_) => return,
        };
        let items: [(usize, &str, bool); 4] = [
            (1, "Always on top", s.call_top),
            (2, "Slide to the side", s.dock),
            (3, "Blur background", s.blur_bg),
            (4, "Save call diagnostics", false),
        ];
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        for (id, text, on) in items {
            AppendMenuW(
                menu,
                MF_STRING | if on { MF_CHECKED } else { 0 },
                id,
                wide(text).as_ptr(),
            );
        }
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        MENU_OPEN.store(true, Relaxed);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            null(),
        );
        MENU_OPEN.store(false, Relaxed);
        DestroyMenu(menu);
        if cmd > 0 {
            (ctx.send)(cmd as u32);
        }
    }

    unsafe fn tick(hwnd: HWND) {
        if !DOCK.load(Relaxed) || MENU_OPEN.load(Relaxed) {
            return;
        }
        let mut r: RECT = std::mem::zeroed();
        GetWindowRect(hwnd, &mut r);
        let wa = work_area(hwnd);
        let w = r.right - r.left;
        let (shown_x, hidden_x, left_side) = dock_positions(r.left, w, wa.left, wa.right, SLIVER);
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        let inside =
            pt.x >= r.left - 2 && pt.x <= r.right + 2 && pt.y >= r.top - 2 && pt.y <= r.bottom + 2;
        let hidden = if left_side {
            r.left < wa.left
        } else {
            r.right > wa.right
        };

        let target = if inside {
            LEAVE_TICKS.with(|c| c.set(0));
            if hidden {
                shown_x
            } else {
                r.left
            }
        } else if hidden {
            hidden_x
        } else {
            let n = LEAVE_TICKS.with(|c| {
                c.set(c.get() + 1);
                c.get()
            });
            if n >= HIDE_AFTER_TICKS {
                hidden_x
            } else {
                r.left
            }
        };
        let x = slide_step(r.left, target);
        if x != r.left {
            move_x(hwnd, x, r.top);
        }
    }

    unsafe extern "system" fn host_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            WM_TIMER if wp == TIMER_ID => {
                tick(hwnd);
                0
            }
            WM_DESTROY => {
                KillTimer(hwnd, TIMER_ID);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }

    unsafe fn create_host(features: &NewWindowFeatures) -> isize {
        let instance = GetModuleHandleW(null());
        let class = wide(CLASS);
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.hInstance = instance;
        wc.lpfnWndProc = Some(host_proc);
        wc.lpszClassName = class.as_ptr();
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        wc.hIcon = LoadIconW(instance, 1usize as *const u16);
        RegisterClassExW(&wc); // fails harmlessly with "already exists" after the first call

        let scale = SCALE_PCT.load(Relaxed) as f64 / 100.0;
        let (lw, lh) = features
            .size
            .map(|s| (s.width, s.height))
            .unwrap_or((420.0, 560.0));
        let w = (lw.clamp(280.0, 1400.0) * scale) as i32;
        let h = (lh.clamp(280.0, 1400.0) * scale) as i32;
        let mut wa: RECT = std::mem::zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut wa as *mut _ as *mut _, 0);
        // Picture-in-picture style: bottom-right corner of the screen.
        let x = (wa.right - w - 24).max(wa.left);
        let y = (wa.bottom - h - 24).max(wa.top);

        let ex = WS_EX_APPWINDOW
            | if CALL_TOP.load(Relaxed) {
                WS_EX_TOPMOST
            } else {
                0
            };
        let hwnd = CreateWindowExW(
            ex,
            class.as_ptr(),
            wide("WhatsApp call").as_ptr(),
            WS_POPUP | WS_THICKFRAME | WS_VISIBLE,
            x,
            y,
            w,
            h,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        hwnd as isize
    }

    /// Open a call (or other in-app popup) in our own borderless window instead of the browser-style popup.
    pub fn open(features: NewWindowFeatures, settings_json: String, ctx: Ctx) -> NewWindowResponse {
        prune();
        // Only one call window at a time: close a stale one before opening the next.
        let stale = CALL_HWND.swap(0, Relaxed);
        if stale != 0 {
            unsafe { PostMessageW(stale as HWND, WM_CLOSE, 0, 0) };
        }
        let hwnd = unsafe { create_host(&features) };
        if hwnd == 0 {
            return NewWindowResponse::Deny;
        }
        let init = format!(
            "window.__WAR_CALL = {settings_json};\n{}\n{}",
            include_str!("cam.js"),
            include_str!("call.js")
        );
        // A call page that closes itself leaves our host window empty: close it too.
        let built = WebViewBuilder::new()
            .with_ipc_handler(move |req| {
                if req.body() == "close" {
                    unsafe { PostMessageW(hwnd as HWND, WM_CLOSE, 0, 0) };
                } else if let Some(text) = req.body().strip_prefix("diag:") {
                    if let Some(d) = std::env::var_os("LOCALAPPDATA") {
                        let dir = std::path::PathBuf::from(d).join("WhatsAppRS");
                        let _ = std::fs::create_dir_all(&dir);
                        let f = dir.join("call-diagnostics.txt");
                        let _ = std::fs::write(&f, text);
                        let _ = std::process::Command::new("explorer")
                            .arg(format!("/select,{}", f.display()))
                            .spawn();
                    }
                } else if req.body() == "menu" {
                    unsafe { show_menu(hwnd as HWND, &ctx) };
                }
            })
            .with_environment(features.opener.environment.clone())
            .with_initialization_script(init)
            .with_new_window_req_handler(|url, _| {
                super::win_open_external(&url);
                NewWindowResponse::Deny
            })
            .build(&Host(hwnd));
        match built {
            Ok(wv) => {
                let inner = wv.webview();
                POPUPS.with(|p| p.borrow_mut().push((hwnd, wv)));
                CALL_HWND.store(hwnd, Relaxed);
                if DOCK.load(Relaxed) {
                    unsafe { SetTimer(hwnd as HWND, TIMER_ID, 30, None) };
                }
                NewWindowResponse::Create { webview: inner }
            }
            Err(_) => {
                unsafe { DestroyWindow(hwnd as HWND) };
                NewWindowResponse::Deny
            }
        }
    }
}

#[cfg(windows)]
fn win_open_external(url: &str) {
    if http_host(url).is_some() {
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn();
    }
}

#[cfg(windows)]
mod win {
    use super::*;
    use muda::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, Submenu};
    use std::sync::Mutex;
    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tao::platform::windows::WindowExtWindows;
    use tao::window::{Icon, WindowBuilder};
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_YESNO};
    use wry::{
        MemoryUsageLevel, NewWindowResponse, WebContext, WebViewBuilder, WebViewBuilderExtWindows,
        WebViewExtWindows,
    };

    #[derive(Debug)]
    enum UserEvent {
        Menu(MenuId),
        Call(u32),
        Saved(String),
        Update(UpdateStep),
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    static NOTIFY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

    /// Windows toast through PowerShell. Text goes in environment variables, never into the script.
    fn toast(title: &str, body: &str) {
        use std::os::windows::process::CommandExt;
        const SCRIPT: &str = "[Windows.UI.Notifications.ToastNotificationManager,Windows.UI.Notifications,ContentType=WindowsRuntime]|Out-Null;\
$x=[Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent(1);\
$t=$x.GetElementsByTagName('text');\
$t.Item(0).AppendChild($x.CreateTextNode($env:WAR_T))|Out-Null;\
$t.Item(1).AppendChild($x.CreateTextNode($env:WAR_B))|Out-Null;\
$n=[Windows.UI.Notifications.ToastNotification]::new($x);\
[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\\WindowsPowerShell\\v1.0\\powershell.exe').Show($n)";
        let _ = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", SCRIPT])
            .env("WAR_T", title)
            .env("WAR_B", body)
            .creation_flags(0x0800_0000)
            .spawn();
    }

    fn pick_folder(owner: isize) -> Option<std::path::PathBuf> {
        use windows_sys::Win32::System::Com::CoTaskMemFree;
        use windows_sys::Win32::UI::Shell::{
            SHBrowseForFolderW, SHGetPathFromIDListW, BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS,
            BROWSEINFOW,
        };
        unsafe {
            let title = wide("Where should WhatsAppRS save downloads?");
            let mut bi: BROWSEINFOW = std::mem::zeroed();
            bi.hwndOwner = owner as _;
            bi.lpszTitle = title.as_ptr();
            bi.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE;
            let pidl = SHBrowseForFolderW(&bi);
            if pidl.is_null() {
                return None;
            }
            let mut buf = [0u16; 1024];
            let ok = SHGetPathFromIDListW(pidl, buf.as_mut_ptr()) != 0;
            CoTaskMemFree(pidl as _);
            if !ok {
                return None;
            }
            let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            Some(std::path::PathBuf::from(String::from_utf16_lossy(&buf[..n])))
        }
    }

    fn ask_yes_no(text: &str) -> bool {
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                wide(text).as_ptr(),
                wide("WhatsAppRS update").as_ptr(),
                MB_YESNO | MB_ICONQUESTION,
            ) == IDYES
        }
    }

    fn info_box(text: &str) {
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                wide(text).as_ptr(),
                wide("WhatsAppRS").as_ptr(),
                MB_OK | MB_ICONINFORMATION,
            )
        };
    }

    fn error_box(text: &str) {
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                wide(text).as_ptr(),
                wide("WhatsAppRS").as_ptr(),
                MB_OK | MB_ICONERROR,
            )
        };
    }

    pub fn run() {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(|d| std::path::PathBuf::from(d).join("WhatsAppRS"));
        updater::cleanup_old();
        let settings_path = base.as_ref().map(|b| b.join("settings.txt"));
        let args: Vec<String> = std::env::args().collect();
        let profile = profile_from_args(&args);
        let profiles_file = base.as_ref().map(|b| b.join("profiles.txt"));
        let mut profiles = parse_profiles(
            &profiles_file
                .as_ref()
                .and_then(|p| std::fs::read_to_string(p).ok())
                .unwrap_or_default(),
        );
        let title = if profile == "default" {
            "WhatsAppRS".to_string()
        } else {
            format!("WhatsAppRS - {profile}")
        };
        let mut settings = settings_path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| Settings::parse(&s))
            .unwrap_or_default();

        NOTIFY.store(settings.notify, std::sync::atomic::Ordering::Relaxed);
        // Download folder: remembered in a small file next to the settings.
        let dir_file = base.as_ref().map(|b| b.join("download-folder.txt"));
        let default_dir = std::env::var_os("USERPROFILE")
            .map(|u| std::path::PathBuf::from(u).join("Downloads"))
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let down_dir = std::sync::Arc::new(Mutex::new(
            dir_file
                .as_ref()
                .and_then(|p| std::fs::read_to_string(p).ok())
                .map(|s| std::path::PathBuf::from(s.trim()))
                .filter(|p| p.is_dir())
                .unwrap_or(default_dir),
        ));

        let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
        let call_proxy = Mutex::new(event_loop.create_proxy());
        let upd_proxy = event_loop.create_proxy();
        let proxy = Mutex::new(event_loop.create_proxy());
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
            if let Ok(p) = proxy.lock() {
                let _ = p.send_event(UserEvent::Menu(e.id));
            }
        })));

        let icon =
            Icon::from_rgba(include_bytes!("../../assets/icon64.rgba").to_vec(), 64, 64).ok();
        let window = match WindowBuilder::new()
            .with_title(&title)
            .with_window_icon(icon)
            .with_inner_size(LogicalSize::new(1100.0, 760.0))
            .build(&event_loop)
        {
            Ok(w) => w,
            Err(e) => return error_box(&format!("Could not create the window: {e}")),
        };
        call::configure(&settings, window.scale_factor());

        // Native menu bar: no dependence on the WhatsApp page layout.
        let menu = Menu::new();
        let window_menu = Submenu::new("&Window", true);
        let reload = MenuItem::new("&Reload", true, None);
        let notify = CheckMenuItem::new("&Notifications", true, settings.notify, None);
        let pick_dir = MenuItem::new("Download &folder...", true, None);
        let open_dir = MenuItem::new("&Open download folder", true, None);
        let calls_menu = Submenu::new("&Calls", true);
        let call_top =
            CheckMenuItem::new("Call window always on &top", true, settings.call_top, None);
        let dock = CheckMenuItem::new("&Slide call window to the side", true, settings.dock, None);
        let blur_bg = CheckMenuItem::new("&Blur background", true, settings.blur_bg, None);
        let privacy_menu = Submenu::new("&Privacy blur", true);
        let names = CheckMenuItem::new("Contact &names", true, settings.names, None);
        let photos = CheckMenuItem::new("Contact &photos", true, settings.photos, None);
        let media = CheckMenuItem::new("&Media", true, settings.media, None);
        let previews = CheckMenuItem::new("Chat p&reviews", true, settings.previews, None);
        let text = CheckMenuItem::new("Message &text", true, settings.text, None);
        let _ = window_menu.append(&reload);
        let _ = window_menu.append(&notify);
        let _ = window_menu.append(&pick_dir);
        let _ = window_menu.append(&open_dir);
        let _ = calls_menu.append(&call_top);
        let _ = calls_menu.append(&dock);
        let _ = calls_menu.append(&blur_bg);
        for item in [&names, &photos, &media, &previews, &text] {
            let _ = privacy_menu.append(item);
        }
        let _ = menu.append(&window_menu);
        let _ = menu.append(&calls_menu);
        // Accounts: every account is its own sign-in in its own window (its own program instance).
        let accounts_menu = Submenu::new("&Accounts", true);
        let mut acct_items: Vec<(MenuItem, String)> = Vec::new();
        for n in &profiles {
            let label = if *n == profile { format!("{n} (this window)") } else { format!("Open {n}") };
            let it = MenuItem::new(label, *n != profile, None);
            let _ = accounts_menu.append(&it);
            acct_items.push((it, n.clone()));
        }
        let add_acct = MenuItem::new("&Add account", true, None);
        let accts_dir = MenuItem::new("Open accounts &folder", true, None);
        let _ = accounts_menu.append(&add_acct);
        let _ = accounts_menu.append(&accts_dir);
        let help_menu = Submenu::new("&Help", true);
        let about = MenuItem::new("&About / version", true, None);
        let updates = MenuItem::new("Check for &updates", true, None);
        let _ = help_menu.append(&about);
        let _ = help_menu.append(&updates);
        let _ = menu.append(&privacy_menu);
        let _ = menu.append(&accounts_menu);
        let _ = menu.append(&help_menu);
        let _ = unsafe { menu.init_for_hwnd(window.hwnd()) };

        let data_dir = base.as_ref().map(|b| {
            if profile == "default" {
                b.join("WebView2-ext")
            } else {
                b.join("profiles").join(&profile).join("WebView2")
            }
        });
        let extensions = base.as_ref().map(|b| b.join("extensions"));
        if let Some(dir) = &extensions {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut context = WebContext::new(data_dir);

        let init_script = format!(
            "window.__WAR_INIT = {};\n{}\n{}",
            settings.to_json(),
            include_str!("cam.js"),
            include_str!("inject.js")
        );
        let mut builder = WebViewBuilder::new_with_web_context(&mut context)
            .with_browser_extensions_enabled(true);
        if let Some(dir) = extensions {
            builder = builder.with_extensions_path(dir);
        }
        let live_settings = std::sync::Arc::new(Mutex::new(settings));
        let for_popup = live_settings.clone();
        let dl_dir = down_dir.clone();
        let done_proxy = Mutex::new(event_loop.create_proxy());
        let call_ctx = call::Ctx {
            settings: live_settings.clone(),
            send: std::sync::Arc::new(move |c| {
                if let Ok(p) = call_proxy.lock() {
                    let _ = p.send_event(UserEvent::Call(c));
                }
            }),
        };
        let built = builder
            .with_url(HOME)
            .with_ipc_handler(|req| {
                if let Some((t, b)) = parse_notify(req.body()) {
                    toast(&t, &b);
                }
            })
            .with_permission_handler(|kind| match kind {
                wry::PermissionKind::Notifications => {
                    if NOTIFY.load(std::sync::atomic::Ordering::Relaxed) {
                        wry::PermissionResponse::Allow
                    } else {
                        wry::PermissionResponse::Deny
                    }
                }
                _ => wry::PermissionResponse::Default,
            })
            .with_download_started_handler(move |_url, path| {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("download")
                    .to_string();
                let dir = dl_dir.lock().map(|d| d.clone()).unwrap_or_default();
                let _ = std::fs::create_dir_all(&dir);
                *path = unique_path(&dir, &name, |p| p.exists());
                true
            })
            .with_download_completed_handler(move |_url, saved, ok| {
                if let (true, Some(p), Ok(tx)) = (ok, saved, done_proxy.lock()) {
                    let _ = tx.send_event(UserEvent::Saved(p.display().to_string()));
                }
            })
            .with_initialization_script(init_script)
            .with_navigation_handler(|url| {
                if stays_in_app(&url) {
                    true
                } else {
                    win_open_external(&url);
                    false
                }
            })
            .with_new_window_req_handler(move |url, features| {
                if stays_in_app(&url) {
                    let json = for_popup
                        .lock()
                        .map(|s| s.call_json())
                        .unwrap_or_else(|_| "{}".into());
                    call::open(features, json, call_ctx.clone())
                } else {
                    win_open_external(&url);
                    NewWindowResponse::Deny
                }
            })
            .build(&window);

        let webview = match built {
            Ok(w) => w,
            Err(e) => {
                return error_box(&format!(
                    "Could not start WebView2: {e}\n\nInstall the Microsoft Edge WebView2 Runtime from microsoft.com and try again."
                ))
            }
        };

        event_loop.run(move |event, _, control_flow| {
            *control_flow = ControlFlow::Wait;
            match event {
                Event::WindowEvent {
                    event: WindowEvent::CloseRequested,
                    ..
                } => *control_flow = ControlFlow::Exit,
                // Trim WebView2 memory while the window is minimized.
                Event::WindowEvent {
                    event: WindowEvent::Resized(_),
                    ..
                } => {
                    let level = if window.is_minimized() {
                        MemoryUsageLevel::Low
                    } else {
                        MemoryUsageLevel::Normal
                    };
                    let _ = webview.set_memory_usage_level(level);
                }
                Event::UserEvent(UserEvent::Saved(p)) => {
                    window.set_title(&format!("{title} - saved: {p}"));
                }
                Event::UserEvent(UserEvent::Update(step)) => match step {
                    UpdateStep::Info(t) => info_box(&t),
                    UpdateStep::Offer { source, sha256 } => {
                        if ask_yes_no(&offer_text(&source)) {
                            let p = upd_proxy.clone();
                            start_install(sha256, move |s| {
                                let _ = p.send_event(UserEvent::Update(s));
                            });
                        }
                    }
                    UpdateStep::Installed => {
                        info_box("Updated. WhatsAppRS restarts now.");
                        updater::relaunch();
                        *control_flow = ControlFlow::Exit;
                    }
                    UpdateStep::Failed(e) => info_box(&format!("The update failed: {e}")),
                },
                Event::UserEvent(ue) => {
                    let id = match ue {
                        UserEvent::Menu(id) => id,
                        UserEvent::Saved(_) | UserEvent::Update(_) => return,
                        UserEvent::Call(4) => {
                            call::request_diag();
                            return;
                        }
                        UserEvent::Call(c) => {
                            let it = match c {
                                1 => &call_top,
                                2 => &dock,
                                _ => &blur_bg,
                            };
                            it.set_checked(!it.is_checked());
                            it.id().clone()
                        }
                    };
                    if id == *reload.id() {
                        let _ = webview.evaluate_script("location.reload()");
                        return;
                    }
                    if id == *add_acct.id() {
                        let name = next_profile_name(&profiles);
                        profiles.push(name.clone());
                        if let Some(f) = &profiles_file {
                            if let Some(d) = f.parent() {
                                let _ = std::fs::create_dir_all(d);
                            }
                            let _ = std::fs::write(f, profiles[1..].join("\n"));
                        }
                        let it = MenuItem::new(format!("Open {name}"), true, None);
                        let _ = accounts_menu.insert(&it, acct_items.len());
                        acct_items.push((it, name.clone()));
                        spawn_profile(&name);
                        return;
                    }
                    if let Some(n) = acct_items.iter().find(|(it, _)| id == *it.id()).map(|(_, n)| n.clone()) {
                        spawn_profile(&n);
                        return;
                    }
                    if id == *accts_dir.id() {
                        if let Some(b) = &base {
                            let d = b.join("profiles");
                            let _ = std::fs::create_dir_all(&d);
                            let _ = std::process::Command::new("explorer").arg(&d).spawn();
                        }
                        return;
                    }
                    if id == *about.id() {
                        info_box(&format!("WhatsAppRS {}\nAccount: {profile}\n\nUnofficial add-on for WhatsApp Web.\n{REPO_URL}", version_text()));
                        return;
                    }
                    if id == *updates.id() {
                        let p = upd_proxy.clone();
                        start_check(move |s| {
                            let _ = p.send_event(UserEvent::Update(s));
                        });
                        return;
                    }
                    let mut chat_changed = false;
                    if id == *open_dir.id() {
                        let dir = down_dir.lock().map(|d| d.clone()).unwrap_or_default();
                        let _ = std::process::Command::new("explorer").arg(dir).spawn();
                        return;
                    } else if id == *pick_dir.id() {
                        if let Some(d) = pick_folder(window.hwnd() as isize) {
                            if let Some(f) = &dir_file {
                                let _ = std::fs::write(f, d.display().to_string());
                            }
                            if let Ok(mut cur) = down_dir.lock() {
                                *cur = d;
                            }
                        }
                        return;
                    } else if id == *notify.id() {
                        settings.notify = notify.is_checked();
                        NOTIFY.store(settings.notify, std::sync::atomic::Ordering::Relaxed);
                        chat_changed = true;
                    } else if id == *call_top.id() {
                        settings.call_top = call_top.is_checked();
                        call::CALL_TOP
                            .store(settings.call_top, std::sync::atomic::Ordering::Relaxed);
                        call::apply_top();
                    } else if id == *dock.id() {
                        settings.dock = dock.is_checked();
                        call::DOCK.store(settings.dock, std::sync::atomic::Ordering::Relaxed);
                        call::apply_dock();
                    } else if id == *blur_bg.id() {
                        settings.blur_bg = blur_bg.is_checked();
                        call::apply_call_settings(&settings);
                    } else if id == *names.id() {
                        settings.names = names.is_checked();
                        chat_changed = true;
                    } else if id == *photos.id() {
                        settings.photos = photos.is_checked();
                        chat_changed = true;
                    } else if id == *media.id() {
                        settings.media = media.is_checked();
                        chat_changed = true;
                    } else if id == *previews.id() {
                        settings.previews = previews.is_checked();
                        chat_changed = true;
                    } else if id == *text.id() {
                        settings.text = text.is_checked();
                        chat_changed = true;
                    } else {
                        return;
                    }
                    if let Ok(mut live) = live_settings.lock() {
                        *live = settings;
                    }
                    if chat_changed {
                        let _ = webview.evaluate_script(&format!(
                            "window.__war&&window.__war.set({})",
                            settings.to_json()
                        ));
                    }
                    if let Some(p) = &settings_path {
                        let _ = std::fs::write(p, settings.serialize());
                    }
                }
                _ => {}
            }
        });
    }
}
#[cfg(windows)]
fn main() {
    win::run();
}

#[cfg(not(windows))]
mod unix;
#[cfg(not(windows))]
fn main() {
    unix::run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts() {
        assert_eq!(
            http_host("https://Web.WhatsApp.com/x?y=1").as_deref(),
            Some("web.whatsapp.com")
        );
        assert_eq!(
            http_host("https://user@evil.com:8080/p").as_deref(),
            Some("evil.com")
        );
        assert_eq!(http_host("file:///c:/x"), None);
    }

    #[test]
    fn navigation_policy() {
        assert!(stays_in_app("https://web.whatsapp.com/"));
        assert!(stays_in_app("https://static.whatsapp.net/rsrc.php/a.js"));
        assert!(stays_in_app("blob:https://web.whatsapp.com/abc"));
        assert!(!stays_in_app("https://example.com/"));
        assert!(!stays_in_app("https://whatsapp.com.evil.com/"));
        assert!(!stays_in_app("https://evilwhatsapp.com/"));
        assert!(!stays_in_app("javascript:alert(1)"));
    }

    #[test]
    fn settings_roundtrip_and_json() {
        let s = Settings {
            call_top: false,
            dock: true,
            blur_bg: true,
            notify: false,
            names: true,
            photos: false,
            media: true,
            previews: false,
            text: true,
        };
        assert_eq!(Settings::parse(&s.serialize()), s);
        assert!(
            Settings::default().call_top,
            "call window is on top by default"
        );
        assert_eq!(Settings::parse("garbage\nx=1\n"), Settings::default());
        let j = s.to_json();
        assert!(j.contains("\"contactNames\":true") && j.contains("\"contactPhotos\":false"));
        assert_eq!(s.call_json(), "{\"blurBg\":true}");
    }

    #[test]
    fn notify_messages() {
        assert_eq!(
            parse_notify("notify:Ann\u{1}hi there"),
            Some(("Ann".into(), "hi there".into()))
        );
        assert_eq!(parse_notify("notify:x"), Some(("x".into(), "".into())));
        assert_eq!(parse_notify("close"), None);
    }

    #[test]
    fn download_names() {
        use std::path::{Path, PathBuf};
        let d = Path::new("dl");
        assert_eq!(unique_path(d, "a.pdf", |_| false), PathBuf::from("dl/a.pdf"));
        let taken = |p: &Path| p == Path::new("dl/a.pdf") || p == Path::new("dl/a (2).pdf");
        assert_eq!(unique_path(d, "a.pdf", taken), PathBuf::from("dl/a (3).pdf"));
        assert_eq!(unique_path(d, "../../evil.exe", |_| false), PathBuf::from("dl/evil.exe"));
        assert_eq!(unique_path(d, "..", |_| false), PathBuf::from("dl/download"));
        assert_eq!(unique_path(d, "noext", |p| p == Path::new("dl/noext")), PathBuf::from("dl/noext (2)"));
    }

    #[test]
    fn profiles() {
        let a = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(profile_from_args(&a(&["x"])), "default");
        assert_eq!(profile_from_args(&a(&["x", "--profile", "Work"])), "Work");
        assert_eq!(profile_from_args(&a(&["x", "--profile", "../evil"])), "default");
        assert_eq!(clean_profile("  Ana 2 "), Some("Ana 2".into()));
        assert_eq!(clean_profile("a/b"), None);
        assert_eq!(clean_profile(""), None);
        assert_eq!(clean_profile(&"x".repeat(33)), None);
        assert_eq!(parse_profiles("Work\nwork\n../x\nHome\n"), a(&["default", "Work", "Home"]));
        assert_eq!(next_profile_name(&a(&["default"])), "Account 2");
        assert_eq!(next_profile_name(&a(&["default", "account 2"])), "Account 3");
        assert_ne!(profile_store_id("a"), profile_store_id("b"));
        assert_eq!(profile_store_id("A"), profile_store_id("a"));
    }

    #[test]
    fn dock_geometry() {
        // 400 wide window near the left of a 0..1920 work area
        assert_eq!(dock_positions(100, 400, 0, 1920, 18), (0, -382, true));
        // near the right edge
        assert_eq!(dock_positions(1400, 400, 0, 1920, 18), (1520, 1902, false));
    }

    #[test]
    fn slide_steps_converge() {
        let (mut x, target) = (0, 300);
        for _ in 0..100 {
            x = slide_step(x, target);
        }
        assert_eq!(x, target);
        assert_eq!(slide_step(5, 5), 5);
        assert_eq!(slide_step(0, -1), -1);
    }
}
