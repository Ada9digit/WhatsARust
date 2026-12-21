//! WhatsARusT native messaging helper.
//!
//! The browser extension talks to this process over stdin/stdout (Chrome
//! Native Messaging: 4-byte native-endian length + JSON). While "always on top"
//! is enabled, every visible Windows window of a supported Chromium browser
//! whose title contains "whatsapp" is kept topmost. Original topmost state is
//! restored when the setting is turned off or the extension disconnects.

use std::io::{self, Read, Write};

const MAX_MESSAGE: u32 = 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    SetTopmost(bool),
    Stop,
    Other,
}

fn parse(msg: &str) -> Command {
    if msg.contains("\"action\":\"stop\"") {
        Command::Stop
    } else if msg.contains("\"action\":\"setTopmost\"") {
        Command::SetTopmost(msg.contains("\"enabled\":true"))
    } else {
        Command::Other
    }
}

/// Lower-case file stem of a path: `C:\...\Chrome.EXE` -> `chrome`.
fn exe_stem(path: &str) -> String {
    let name = path.rsplit(['\\', '/']).next().unwrap_or(path);
    let stem = match name.rfind('.') {
        Some(i) => &name[..i],
        None => name,
    };
    stem.to_lowercase()
}

fn supported(stem: &str) -> bool {
    matches!(
        stem,
        "chrome"
            | "chrome_proxy"
            | "msedge"
            | "brave"
            | "opera"
            | "opera_gx"
            | "vivaldi"
            | "chromium"
    )
}

fn title_matches(title: &str) -> bool {
    title.to_lowercase().contains("whatsapp")
}

/// Reads one framed message. `Ok(None)` means EOF or an invalid length.
fn read_message<R: Read>(r: &mut R) -> io::Result<Option<Vec<u8>>> {
    let mut len = [0u8; 4];
    match r.read_exact(&mut len) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    }
    let n = u32::from_ne_bytes(len);
    if n == 0 || n > MAX_MESSAGE {
        return Ok(None);
    }
    let mut buf = vec![0u8; n as usize];
    r.read_exact(&mut buf)?;
    Ok(Some(buf))
}

fn write_message<W: Write>(w: &mut W, json: &str) -> io::Result<()> {
    w.write_all(&(json.len() as u32).to_ne_bytes())?;
    w.write_all(json.as_bytes())?;
    w.flush()
}

#[cfg(windows)]
mod win {
    use super::{exe_stem, supported, title_matches};
    use std::collections::{HashMap, HashSet};
    use std::sync::Mutex;
    use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowLongPtrW, GetWindowTextLengthW, GetWindowTextW,
        GetWindowThreadProcessId, IsWindow, IsWindowVisible, SetWindowPos, GWL_EXSTYLE,
        HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WS_EX_TOPMOST,
    };

    /// Window handle -> was it already topmost before we touched it.
    pub type Saved = Mutex<HashMap<usize, bool>>;

    unsafe fn process_stem(pid: u32) -> Option<String> {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if (h as usize) == 0 {
            return None;
        }
        let mut buf = vec![0u16; 32768];
        let mut n = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut n);
        CloseHandle(h);
        if ok == 0 {
            return None;
        }
        Some(exe_stem(&String::from_utf16_lossy(&buf[..n as usize])))
    }

    unsafe extern "system" fn collect(hwnd: HWND, param: LPARAM) -> i32 {
        let out = &mut *(param as *mut Vec<usize>);
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return 1;
        }
        let mut buf = vec![0u16; len as usize + 1];
        let copied = GetWindowTextW(hwnd, buf.as_mut_ptr(), len + 1);
        if copied <= 0 {
            return 1;
        }
        if !title_matches(&String::from_utf16_lossy(&buf[..copied as usize])) {
            return 1;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid != 0 && process_stem(pid).is_some_and(|s| supported(&s)) {
            out.push(hwnd as usize);
        }
        1
    }

    fn set_topmost(h: usize, on: bool) {
        unsafe {
            SetWindowPos(
                h as HWND,
                if on { HWND_TOPMOST } else { HWND_NOTOPMOST },
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    pub fn restore(h: usize, was_topmost: bool) {
        if unsafe { IsWindow(h as HWND) } != 0 {
            set_topmost(h, was_topmost);
        }
    }

    /// One pass: pin matching windows when `enabled`, release anything else.
    pub fn scan(saved: &Saved, enabled: bool) {
        let mut found: Vec<usize> = Vec::new();
        unsafe { EnumWindows(Some(collect), &mut found as *mut _ as LPARAM) };
        let targets: HashSet<usize> = found.into_iter().collect();
        let mut map = saved.lock().unwrap_or_else(|e| e.into_inner());

        map.retain(|&h, &mut was| {
            let keep = enabled && targets.contains(&h);
            if !keep {
                restore(h, was);
            }
            keep
        });
        if !enabled {
            return;
        }
        for &h in &targets {
            map.entry(h).or_insert_with(|| {
                let style = unsafe { GetWindowLongPtrW(h as HWND, GWL_EXSTYLE) } as u32;
                style & WS_EX_TOPMOST != 0
            });
            set_topmost(h, true);
        }
    }

    pub fn restore_all(saved: &Saved) {
        let mut map = saved.lock().unwrap_or_else(|e| e.into_inner());
        for (h, was) in map.drain() {
            restore(h, was);
        }
    }
}

#[cfg(windows)]
fn main() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    let running = Arc::new(AtomicBool::new(true));
    let topmost = Arc::new(AtomicBool::new(false));
    let saved: Arc<win::Saved> = Arc::new(Mutex::new(Default::default()));

    let worker = {
        let (running, topmost, saved) = (running.clone(), topmost.clone(), saved.clone());
        std::thread::spawn(move || {
            while running.load(Ordering::Relaxed) {
                win::scan(&saved, topmost.load(Ordering::Relaxed));
                std::thread::sleep(Duration::from_millis(500));
            }
        })
    };

    let (mut stdin, mut stdout) = (io::stdin().lock(), io::stdout().lock());
    if write_message(&mut stdout, r#"{"type":"ready"}"#).is_ok() {
        while let Ok(Some(data)) = read_message(&mut stdin) {
            match parse(&String::from_utf8_lossy(&data)) {
                Command::SetTopmost(on) => topmost.store(on, Ordering::Relaxed),
                Command::Stop => break,
                Command::Other => {}
            }
            if write_message(&mut stdout, r#"{"type":"ack"}"#).is_err() {
                break;
            }
        }
    }

    running.store(false, Ordering::Relaxed);
    let _ = worker.join();
    win::restore_all(&saved);
}

#[cfg(not(windows))]
fn main() {
    eprintln!("WhatsAppFloat.Host only runs on Windows.");
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_commands() {
        assert_eq!(
            parse(r#"{"action":"setTopmost","enabled":true}"#),
            Command::SetTopmost(true)
        );
        assert_eq!(
            parse(r#"{"action":"setTopmost","enabled":false}"#),
            Command::SetTopmost(false)
        );
        assert_eq!(parse(r#"{"action":"stop"}"#), Command::Stop);
        assert_eq!(parse(r#"{"action":"ping"}"#), Command::Other);
    }

    #[test]
    fn stems_and_browsers() {
        assert_eq!(
            exe_stem(r"C:\Program Files\Google\Chrome\Application\Chrome.EXE"),
            "chrome"
        );
        assert_eq!(exe_stem("brave"), "brave");
        assert!(supported("brave") && supported("msedge") && !supported("notepad"));
        assert!(title_matches("(3) WhatsApp - Brave") && !title_matches("Inbox"));
    }

    #[test]
    fn framing_roundtrip_and_limits() {
        let mut buf = Vec::new();
        write_message(&mut buf, r#"{"type":"ack"}"#).unwrap();
        assert_eq!(
            read_message(&mut &buf[..]).unwrap().unwrap(),
            br#"{"type":"ack"}"#
        );
        assert!(read_message(&mut &[][..]).unwrap().is_none());
        assert!(read_message(&mut &0u32.to_ne_bytes()[..])
            .unwrap()
            .is_none());
        assert!(read_message(&mut &(MAX_MESSAGE + 1).to_ne_bytes()[..])
            .unwrap()
            .is_none());
    }
}
