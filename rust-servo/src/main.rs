use std::error::Error;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[cfg(windows)]
use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
#[cfg(windows)]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, SetWindowPos,
    ShowWindow, HWND_NOTOPMOST, HWND_TOPMOST, SW_MINIMIZE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOACTIVATE, WM_CLOSE,
};

const CONTROL_PORT: u16 = 17381;
const WHATSAPP_ORIGIN: &str = "https://web.whatsapp.com";

fn main() -> Result<(), Box<dyn Error>> {
    let root = app_root()?;
    let shell = find_shell(&root)?;
    let userscripts = root.join("userscripts");
    if !userscripts.join("whatsapp-float.js").is_file() {
        return Err(format!("Userscript not found: {}", userscripts.display()).into());
    }

    let listener = TcpListener::bind(("127.0.0.1", CONTROL_PORT))
        .map_err(|e| format!("Cannot bind local window-control service on 127.0.0.1:{CONTROL_PORT}: {e}"))?;

    let mut command = Command::new(&shell);
    command
        .arg("--no-native-titlebar")
        .arg("--enable-experimental-web-platform-features")
        .arg("--pref=dom_webrtc_enabled=true")
        .arg("--pref=dom_webrtc_transceiver_enabled=true")
        .arg("--pref=dom_serviceworker_enabled=true")
        .arg("--userscripts")
        .arg(&userscripts)
        .arg("--window-size=1280x800")
        .arg("https://web.whatsapp.com/");

    configure_gstreamer(&mut command, &root);
    let mut child = command.spawn().map_err(|e| {
        format!("Failed to launch {}: {e}", shell.display())
    })?;

    let pid = child.id();
    let topmost = Arc::new(AtomicBool::new(false));
    thread::Builder::new()
        .name("whatsapp-float-control".into())
        .spawn(move || control_server(listener, pid, topmost))?;

    let status = child.wait()?;
    if !status.success() {
        return Err(format!("Servoshell exited with status {status}").into());
    }
    Ok(())
}

fn app_root() -> Result<PathBuf, Box<dyn Error>> {
    if let Some(path) = std::env::var_os("WHATSAPP_FLOAT_HOME") {
        return Ok(PathBuf::from(path));
    }
    let executable = std::env::current_exe()?;
    let executable_dir = executable.parent().ok_or("Cannot resolve executable directory")?;
    if executable_dir.join("dist/servoshell.exe").is_file()
        && executable_dir.join("userscripts/whatsapp-float.js").is_file()
    {
        return Ok(executable_dir.to_path_buf());
    }
    let root = executable_dir
        .parent()
        .and_then(Path::parent)
        .ok_or("Cannot resolve application directory")?;
    Ok(root.to_path_buf())
}

fn find_shell(root: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let candidates = [
        root.join("dist/servoshell.exe"),
        root.join("dist/servo.exe"),
        root.join("servoshell.exe"),
    ];
    candidates
        .into_iter()
        .find(|path| path.is_file())
        .ok_or_else(|| {
            format!(
                "Servoshell binary not found. Run build-servoshell.ps1 first. Checked: {}",
                root.join("dist").display()
            )
            .into()
        })
}

fn configure_gstreamer(command: &mut Command, root: &Path) {
    let bin = root.join("dist");
    let plugins = root.join("dist");
    if bin.is_dir() {
        let existing = std::env::var_os("PATH").unwrap_or_default();
        let mut paths = vec![bin];
        paths.extend(std::env::split_paths(&existing));
        if let Ok(path) = std::env::join_paths(paths) {
            command.env("PATH", path);
        }
    }
    if plugins.is_dir() {
        command.env("GST_PLUGIN_PATH", &plugins);
        command.env("GST_PLUGIN_SYSTEM_PATH", &plugins);
        let scanner = root.join("dist/gst-plugin-scanner.exe");
        if scanner.is_file() { command.env("GST_PLUGIN_SCANNER", scanner); }
    }
}

fn control_server(listener: TcpListener, pid: u32, topmost: Arc<AtomicBool>) {
    for incoming in listener.incoming() {
        let Ok(mut stream) = incoming else { continue };
        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
        let _ = handle_request(&mut stream, pid, &topmost);
    }
}

fn handle_request(
    stream: &mut TcpStream,
    pid: u32,
    topmost: &AtomicBool,
) -> std::io::Result<()> {
    let mut request = Vec::with_capacity(2048);
    let mut chunk = [0u8; 1024];
    loop {
        let count = stream.read(&mut chunk)?;
        if count == 0 { break; }
        request.extend_from_slice(&chunk[..count]);
        if request.len() > 8192 { break; }
        if request.windows(4).any(|window| window == b"\r\n\r\n") { break; }
    }

    let text = String::from_utf8_lossy(&request);
    let mut lines = text.split("\r\n");
    let request_line = lines.next().unwrap_or_default();
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let path = parts.next().unwrap_or_default();
    let origin = lines
        .clone()
        .find_map(|line| line.strip_prefix("Origin:").or_else(|| line.strip_prefix("origin:")))
        .map(str::trim);

    if method == "OPTIONS" {
        return response(stream, 204, "No Content", "");
    }
    if origin != Some(WHATSAPP_ORIGIN) {
        return response(stream, 403, "Forbidden", "origin rejected");
    }
    if method != "POST" {
        return response(stream, 405, "Method Not Allowed", "POST required");
    }

    let result = match path {
        "/minimize" => with_window(pid, |hwnd| unsafe { ShowWindow(hwnd, SW_MINIMIZE); }),
        "/close" => with_window(pid, |hwnd| unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0); }),
        "/topmost" => {
            let enable = !topmost.fetch_xor(true, Ordering::SeqCst);
            with_window(pid, |hwnd| unsafe {
                let insert_after = if enable { HWND_TOPMOST } else { HWND_NOTOPMOST };
                SetWindowPos(hwnd, insert_after, 0, 0, 0, 0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            })
        }
        "/drag" => with_window(pid, |hwnd| unsafe {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                ReleaseCapture, SendMessageW, HTCAPTION, WM_NCLBUTTONDOWN,
            };
            ReleaseCapture();
            SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
        }),
        _ => return response(stream, 404, "Not Found", "unknown action"),
    };

    match result {
        Ok(()) => response(stream, 204, "No Content", ""),
        Err(message) => response(stream, 404, "Not Found", message),
    }
}

fn response(stream: &mut TcpStream, status: u16, reason: &str, body: &str) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nAccess-Control-Allow-Origin: {WHATSAPP_ORIGIN}\r\nAccess-Control-Allow-Methods: POST, OPTIONS\r\nAccess-Control-Allow-Private-Network: true\r\nAccess-Control-Allow-Headers: Content-Type\r\nVary: Origin\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(), body
    )
}

#[cfg(windows)]
fn with_window(pid: u32, action: impl FnOnce(HWND)) -> Result<(), &'static str> {
    struct Search { pid: u32, hwnd: HWND }
    unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> BOOL {
        let search = unsafe { &mut *(data as *mut Search) };
        let mut owner_pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, &mut owner_pid) };
        if owner_pid == search.pid && unsafe { IsWindowVisible(hwnd) } != 0 {
            search.hwnd = hwnd;
            0
        } else {
            1
        }
    }
    let mut search = Search { pid, hwnd: std::ptr::null_mut() };
    unsafe { EnumWindows(Some(visit), &mut search as *mut Search as LPARAM) };
    if search.hwnd.is_null() { return Err("Servoshell window not found"); }
    action(search.hwnd);
    Ok(())
}

#[cfg(not(windows))]
fn with_window(_pid: u32, _action: impl FnOnce(*mut std::ffi::c_void)) -> Result<(), &'static str> {
    Err("Window controls are supported on Windows only")
}
