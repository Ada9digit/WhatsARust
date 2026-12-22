//! WhatsAppRS tray runner.
//!
//! Puts an icon in the notification area and opens the extension dashboard or
//! WhatsApp Web in an installed Brave or Chrome app window. No browser engine
//! is bundled; the installed browser does the rendering.

#![cfg_attr(windows, windows_subsystem = "windows")]

/// Must match the ID derived from `key` in extension/manifest.json (checked in CI).
const EXTENSION_ID: &str = "gllehlbaneemahmebmkhnjjceaaehojk";

fn dashboard_url() -> String {
    format!("chrome-extension://{EXTENSION_ID}/app.html")
}

const WHATSAPP_URL: &str = "https://web.whatsapp.com/";

/// Browser candidates in preference order (Brave first), relative to each root.
const BROWSER_SUFFIXES: [&str; 2] = [
    r"BraveSoftware\Brave-Browser\Application\brave.exe",
    r"Google\Chrome\Application\chrome.exe",
];

#[cfg(windows)]
mod app {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::ptr::{null, null_mut};
    use windows_sys::core::PCWSTR;
    use windows_sys::Win32::Foundation::{
        GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, WPARAM,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Registry::{
        RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ,
    };
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_SETVERSION,
        NOTIFYICONDATAW, NOTIFYICON_VERSION_4,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const CLASS: &str = "WhatsAppRS.NativeRunner";
    const MUTEX: &str = "Local\\WhatsAppRS.NativeRunner";
    const TRAY_MSG: u32 = WM_APP + 1;
    const ID_OPEN_APP: usize = 1001;
    const ID_OPEN_WA: usize = 1002;
    const ID_EXIT: usize = 1003;

    /// The icon embedded in this exe (resource id 1), or the stock icon if missing.
    fn app_icon() -> HICON {
        unsafe {
            let icon = LoadIconW(GetModuleHandleW(null()), 1usize as PCWSTR);
            if (icon as usize) != 0 {
                icon
            } else {
                LoadIconW(null_mut(), IDI_APPLICATION)
            }
        }
    }

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn message_box(owner: HWND, text: &str, flags: u32) {
        unsafe { MessageBoxW(owner, w(text).as_ptr(), w("WhatsAppRS").as_ptr(), flags) };
    }

    fn registry_path(key: &str) -> Option<PathBuf> {
        for root in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
            let mut buf = vec![0u16; 32768];
            let mut bytes = (buf.len() * 2) as u32;
            let rc = unsafe {
                RegGetValueW(
                    root as HKEY,
                    w(key).as_ptr(),
                    null(),
                    RRF_RT_REG_SZ,
                    null_mut(),
                    buf.as_mut_ptr().cast(),
                    &mut bytes,
                )
            };
            if rc == 0 {
                let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
                let p = PathBuf::from(String::from_utf16_lossy(&buf[..len]));
                if p.is_file() {
                    return Some(p);
                }
            }
        }
        None
    }

    fn browser_path() -> Option<PathBuf> {
        for name in ["brave.exe", "chrome.exe"] {
            let key = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{name}");
            if let Some(p) = registry_path(&key) {
                return Some(p);
            }
        }
        let roots: Vec<PathBuf> = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
            .iter()
            .filter_map(|v| std::env::var_os(v).map(PathBuf::from))
            .collect();
        BROWSER_SUFFIXES
            .iter()
            .flat_map(|s| roots.iter().map(move |r| r.join(s)))
            .find(|p| Path::new(p).is_file())
    }

    fn open_url(owner: HWND, url: &str) {
        let Some(browser) = browser_path() else {
            message_box(
                owner,
                "Brave or Google Chrome was not found. Install one of these browsers and try again.",
                MB_OK | MB_ICONWARNING,
            );
            return;
        };
        if std::process::Command::new(browser)
            .arg(format!("--app={url}"))
            .spawn()
            .is_err()
        {
            message_box(owner, "Could not start the browser.", MB_OK | MB_ICONERROR);
        }
    }

    fn show_menu(hwnd: HWND) {
        unsafe {
            let menu = CreatePopupMenu();
            if (menu as usize) == 0 {
                return;
            }
            AppendMenuW(menu, MF_STRING, ID_OPEN_APP, w("Open WhatsAppRS").as_ptr());
            AppendMenuW(menu, MF_STRING, ID_OPEN_WA, w("Open WhatsApp Web").as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, ID_EXIT, w("Exit").as_ptr());
            let mut pt = std::mem::zeroed();
            GetCursorPos(&mut pt);
            SetForegroundWindow(hwnd);
            TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON | TPM_BOTTOMALIGN | TPM_LEFTALIGN,
                pt.x,
                pt.y,
                0,
                hwnd,
                null(),
            );
            DestroyMenu(menu);
            PostMessageW(hwnd, WM_NULL, 0, 0);
        }
    }

    fn tray_data(hwnd: HWND) -> NOTIFYICONDATAW {
        let mut d: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        d.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        d.hWnd = hwnd;
        d.uID = 1;
        d
    }

    fn add_tray(hwnd: HWND) {
        let mut d = tray_data(hwnd);
        d.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        d.uCallbackMessage = TRAY_MSG;
        d.hIcon = app_icon();
        for (i, c) in "WhatsAppRS".encode_utf16().enumerate() {
            d.szTip[i] = c;
        }
        unsafe {
            Shell_NotifyIconW(NIM_ADD, &d);
            d.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            Shell_NotifyIconW(NIM_SETVERSION, &d);
        }
    }

    unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            WM_CREATE => {
                add_tray(hwnd);
                0
            }
            TRAY_MSG => {
                match (lp as u32) & 0xFFFF {
                    WM_RBUTTONUP | WM_CONTEXTMENU => show_menu(hwnd),
                    WM_LBUTTONDBLCLK => open_url(hwnd, &dashboard_url()),
                    _ => {}
                }
                0
            }
            WM_COMMAND => match wp & 0xFFFF {
                ID_OPEN_APP => {
                    open_url(hwnd, &dashboard_url());
                    0
                }
                ID_OPEN_WA => {
                    open_url(hwnd, WHATSAPP_URL);
                    0
                }
                ID_EXIT => {
                    DestroyWindow(hwnd);
                    0
                }
                _ => DefWindowProcW(hwnd, msg, wp, lp),
            },
            WM_DESTROY => {
                Shell_NotifyIconW(NIM_DELETE, &tray_data(hwnd));
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }

    pub fn run() -> i32 {
        unsafe {
            // Single instance: a second launch asks the first to open the dashboard.
            let _mutex = CreateMutexW(null(), 1, w(MUTEX).as_ptr());
            if (_mutex as usize) == 0 {
                return 1;
            }
            let class = w(CLASS);
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let existing = FindWindowW(class.as_ptr(), null());
                if (existing as usize) != 0 {
                    PostMessageW(existing, WM_COMMAND, ID_OPEN_APP, 0);
                }
                return 0;
            }

            let instance = GetModuleHandleW(null());
            let mut wc: WNDCLASSEXW = std::mem::zeroed();
            wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
            wc.hInstance = instance;
            wc.lpfnWndProc = Some(wnd_proc);
            wc.lpszClassName = class.as_ptr();
            wc.hIcon = app_icon();
            if RegisterClassExW(&wc) == 0 {
                return 1;
            }
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                w("WhatsAppRS").as_ptr(),
                0,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if (hwnd as usize) == 0 {
                return 1;
            }

            open_url(hwnd, &dashboard_url());
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            msg.wParam as i32
        }
    }
}

#[cfg(windows)]
fn main() {
    std::process::exit(app::run());
}

#[cfg(not(windows))]
fn main() {
    eprintln!("WhatsAppRS.Runner only runs on Windows.");
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashboard_url_uses_extension_id() {
        assert_eq!(
            dashboard_url(),
            "chrome-extension://gllehlbaneemahmebmkhnjjceaaehojk/app.html"
        );
    }

    #[test]
    fn brave_is_preferred_over_chrome() {
        assert!(BROWSER_SUFFIXES[0].ends_with("brave.exe"));
        assert!(BROWSER_SUFFIXES[1].ends_with("chrome.exe"));
    }

    /// The ID must equal the one Chromium derives from the manifest public key:
    /// first 16 bytes of SHA-256(DER key), each nibble mapped to 'a'..'p'.
    #[test]
    fn extension_id_matches_manifest_key() {
        use base64::Engine;
        use sha2::{Digest, Sha256};
        let manifest = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../extension/manifest.json"
        ))
        .unwrap();
        let key = manifest
            .split("\"key\"")
            .nth(1)
            .and_then(|s| s.split('"').nth(1))
            .unwrap();
        let der = base64::engine::general_purpose::STANDARD
            .decode(key)
            .unwrap();
        let id: String = Sha256::digest(der)[..16]
            .iter()
            .flat_map(|b| [b >> 4, b & 15])
            .map(|n| (b'a' + n) as char)
            .collect();
        assert_eq!(id, EXTENSION_ID);
    }
}
