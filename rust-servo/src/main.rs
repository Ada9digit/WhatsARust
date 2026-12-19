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
    EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, ReleaseCapture,
    SendMessageW, SetWindowPos, ShowWindow, HTCAPTION, HWND_NOTOPMOST, HWND_TOPMOST,
    SW_MINIMIZE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOACTIVATE, WM_CLOSE, WM_NCLBUTTONDOWN,
};

const INDEX_HTML: &str = include_str!("../app/index.html");
const APP_CSS: &str = include_str!("../app/app.css");
const APP_JS: &str = include_str!("../app/app.js");

fn main() -> Result<(), Box<dyn Error>> {
    let root = app_root()?;
    let shell = find_shell(&root)?;
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let address = listener.local_addr()?;
    let app_url = format!("http://{address}/");
    let expected_host = address.to_string();
    let expected_origin = format!("http://{address}");
    let topmost = Arc::new(AtomicBool::new(false));

    let mut command = Command::new(&shell);
    command
        .arg("--no-native-titlebar")
        .arg("--window-size=1280x800")
        .arg(app_url);
    configure_gstreamer(&mut command, &root);

    let mut child = command.spawn().map_err(|e| {
        format!("Failed to launch {}: {e}", shell.display())
    })?;
    let pid = child.id();
    let server_topmost = Arc::clone(&topmost);
    thread::Builder::new()
        .name("whatsarust-local-app".into())
        .spawn(move || server(listener, server_topmost, pid, expected_host, expected_origin))?;
    let status = child.wait()?;
    if !status.success() {
        return Err(format!("Servoshell exited with status {status}").into());
    }
    Ok(())
}

fn app_root() -> Result<PathBuf, Box<dyn Error>> {
    if let Some(path) = std::env::var_os("WHATSARUST_HOME") {
        return Ok(PathBuf::from(path));
    }
    let executable = std::env::current_exe()?;
    let executable_dir = executable.parent().ok_or("Cannot resolve executable directory")?;
    if executable_dir.join("dist/servoshell.exe").is_file() {
        return Ok(executable_dir.to_path_buf());
    }
    let root = executable_dir.parent().and_then(Path::parent)
        .ok_or("Cannot resolve application directory")?;
    Ok(root.to_path_buf())
}

fn find_shell(root: &Path) -> Result<PathBuf, Box<dyn Error>> {
    [root.join("dist/servoshell.exe"), root.join("dist/servo.exe"), root.join("servoshell.exe")]
        .into_iter()
        .find(|path| path.is_file())
        .ok_or_else(|| format!("Servoshell binary not found under {}", root.display()).into())
}

fn configure_gstreamer(command: &mut Command, root: &Path) {
    let dist = root.join("dist");
    if dist.is_dir() {
        let existing = std::env::var_os("PATH").unwrap_or_default();
        let mut paths = vec![dist.clone()];
        paths.extend(std::env::split_paths(&existing));
        if let Ok(path) = std::env::join_paths(paths) {
            command.env("PATH", path);
        }
        command.env("GST_PLUGIN_PATH", &dist);
        command.env("GST_PLUGIN_SYSTEM_PATH", &dist);
        let scanner = dist.join("gst-plugin-scanner.exe");
        if scanner.is_file() {
            command.env("GST_PLUGIN_SCANNER", scanner);
        }
    }
}

fn server(
    listener: TcpListener,
    topmost: Arc<AtomicBool>,
    pid: u32,
    expected_host: String,
    expected_origin: String,
) {
    for incoming in listener.incoming() {
        let (mut stream, _) = match incoming {
            Ok(connection) => connection,
            Err(_) => continue,
        };
        let state = Arc::clone(&topmost);
        let _ = thread::Builder::new().name("whatsarust-http".into()).spawn(move || {
            let _ = handle_request(&mut stream, &state, pid, &expected_host, &expected_origin);
        });
    }
}

fn handle_request(
    stream: &mut TcpStream,
    topmost: &AtomicBool,
    pid: u32,
    expected_host: &str,
    expected_origin: &str,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut request = Vec::with_capacity(2048);
    let mut chunk = [0u8; 1024];
    loop {
        let count = stream.read(&mut chunk)?;
        if count == 0 { break; }
        request.extend_from_slice(&chunk[..count]);
        if request.len() > 8192 || request.windows(4).any(|w| w == b"\r\n\r\n") { break; }
    }
    let text = String::from_utf8_lossy(&request);
    let mut lines = text.split("\r\n");
    let mut parts = lines.next().unwrap_or_default().split_whitespace();
    let method = parts.next().unwrap_or_default();
    let path = parts.next().unwrap_or("/");
    let mut host = None;
    let mut origin = None;
    for line in lines {
        if let Some(value) = line.strip_prefix("Host:").or_else(|| line.strip_prefix("host:")) {
            host = Some(value.trim());
        }
        if let Some(value) = line.strip_prefix("Origin:").or_else(|| line.strip_prefix("origin:")) {
            origin = Some(value.trim());
        }
    }
    if host != Some(expected_host) || (method == "POST" && origin != Some(expected_origin)) {
        return response(stream, 403, "Forbidden", "text/plain; charset=utf-8", "Request origin rejected");
    }

    match (method, path) {
        ("GET", "/" | "/index.html") => response(stream, 200, "OK", "text/html; charset=utf-8", INDEX_HTML),
        ("GET", "/app.css") => response(stream, 200, "OK", "text/css; charset=utf-8", APP_CSS),
        ("GET", "/app.js") => response(stream, 200, "OK", "text/javascript; charset=utf-8", APP_JS),
        ("GET", "/api/status") => response(stream, 200, "OK", "application/json", r#"{"app":"WhatsARusT","renderer":"Servo","protocol":"not_configured"}"#),
        ("POST", "/api/window/minimize") => window_response(stream, minimize_window(pid)),
        ("POST", "/api/window/close") => window_response(stream, close_window(pid)),
        ("POST", "/api/window/drag") => window_response(stream, begin_window_drag(pid)),
        ("POST", "/api/window/topmost") => {
            let enabled = !topmost.load(Ordering::SeqCst);
            let result = set_topmost(pid, enabled);
            if result.is_ok() { topmost.store(enabled, Ordering::SeqCst); }
            window_response(stream, result)
        }
        _ => response(stream, 404, "Not Found", "text/plain; charset=utf-8", "Not found"),
    }
}

fn window_response(stream: &mut TcpStream, result: Result<(), &'static str>) -> std::io::Result<()> {
    match result {
        Ok(()) => response(stream, 204, "No Content", "text/plain", ""),
        Err(message) => response(stream, 503, "Unavailable", "text/plain; charset=utf-8", message),
    }
}

#[cfg(windows)]
fn minimize_window(pid: u32) -> Result<(), &'static str> {
    with_window(pid, |hwnd| unsafe { ShowWindow(hwnd, SW_MINIMIZE); })
}
#[cfg(not(windows))]
fn minimize_window(_pid: u32) -> Result<(), &'static str> {
    Err("Native window controls are supported on Windows only")
}

#[cfg(windows)]
fn close_window(pid: u32) -> Result<(), &'static str> {
    with_window(pid, |hwnd| unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0); })
}
#[cfg(not(windows))]
fn close_window(_pid: u32) -> Result<(), &'static str> {
    Err("Native window controls are supported on Windows only")
}

#[cfg(windows)]
fn begin_window_drag(pid: u32) -> Result<(), &'static str> {
    with_window(pid, |hwnd| unsafe {
        ReleaseCapture();
        SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
    })
}
#[cfg(not(windows))]
fn begin_window_drag(_pid: u32) -> Result<(), &'static str> {
    Err("Native window controls are supported on Windows only")
}

#[cfg(windows)]
fn set_topmost(pid: u32, enabled: bool) -> Result<(), &'static str> {
    with_window(pid, |hwnd| unsafe {
        let after = if enabled { HWND_TOPMOST } else { HWND_NOTOPMOST };
        SetWindowPos(hwnd, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    })
}
#[cfg(not(windows))]
fn set_topmost(_pid: u32, _enabled: bool) -> Result<(), &'static str> {
    Err("Native window controls are supported on Windows only")
}

#[cfg(windows)]
fn with_window(pid: u32, action: impl FnOnce(HWND)) -> Result<(), &'static str> {
    struct Search { process_id: u32, hwnd: HWND }
    unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> BOOL {
        let search = unsafe { &mut *(data as *mut Search) };
        let mut owner = 0;
        unsafe { GetWindowThreadProcessId(hwnd, &mut owner) };
        if owner == search.process_id && unsafe { IsWindowVisible(hwnd) } != 0 {
            search.hwnd = hwnd;
            0
        } else { 1 }
    }
    let mut search = Search { process_id: pid, hwnd: std::ptr::null_mut() };
    unsafe { EnumWindows(Some(visit), &mut search as *mut Search as LPARAM) };
    if search.hwnd.is_null() { return Err("Application window not found"); }
    action(search.hwnd);
    Ok(())
}

fn response(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    content_type: &str,
    body: &str,
) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{}",
        body.len(), body
    )
}
