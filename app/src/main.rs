//! WhatsAppRS standalone window.
//!
//! Shows WhatsApp Web in the system WebView2 control (no browser extension, no
//! separate browser). A small script (`inject.js`) adds the privacy blur filters
//! and an always-on-top switch; the switch reaches Rust through the webview IPC.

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

/// `Some("pin:1")` style IPC message to a pin state.
fn parse_pin(msg: &str) -> Option<bool> {
    match msg {
        "pin:1" => Some(true),
        "pin:0" => Some(false),
        _ => None,
    }
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::process::Command;
    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tao::window::WindowBuilder;
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    use wry::{NewWindowResponse, WebContext, WebViewBuilder, WebViewBuilderExtWindows};

    #[derive(Debug)]
    enum UserEvent {
        Pin(bool),
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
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

    fn open_external(url: &str) {
        if http_host(url).is_some() {
            let _ = Command::new("rundll32")
                .args(["url.dll,FileProtocolHandler", url])
                .spawn();
        }
    }

    pub fn run() {
        let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
        let proxy = event_loop.create_proxy();
        let window = match WindowBuilder::new()
            .with_title("WhatsAppRS")
            .with_inner_size(LogicalSize::new(1100.0, 760.0))
            .build(&event_loop)
        {
            Ok(w) => w,
            Err(e) => return error_box(&format!("Could not create the window: {e}")),
        };

        // Unpacked Chromium extensions placed in %LOCALAPPDATA%\WhatsAppRS\extensions\<name> are loaded.
        // The profile folder name changed when extensions were enabled (WebView2 requires a separate profile).
        let base = std::env::var_os("LOCALAPPDATA")
            .map(|d| std::path::PathBuf::from(d).join("WhatsAppRS"));
        let extensions = base.as_ref().map(|b| b.join("extensions"));
        if let Some(dir) = &extensions {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut context = WebContext::new(base.map(|b| b.join("WebView2-ext")));

        let mut builder = WebViewBuilder::new_with_web_context(&mut context)
            .with_browser_extensions_enabled(true);
        if let Some(dir) = extensions {
            builder = builder.with_extensions_path(dir);
        }
        let built = builder
            .with_url(HOME)
            .with_initialization_script(include_str!("inject.js"))
            .with_ipc_handler(move |req| {
                if let Some(on) = parse_pin(req.body()) {
                    let _ = proxy.send_event(UserEvent::Pin(on));
                }
            })
            .with_navigation_handler(|url| {
                if stays_in_app(&url) {
                    true
                } else {
                    open_external(&url);
                    false
                }
            })
            .with_new_window_req_handler(|url, _| {
                if stays_in_app(&url) {
                    NewWindowResponse::Allow
                } else {
                    open_external(&url);
                    NewWindowResponse::Deny
                }
            })
            .build(&window);

        let _webview = match built {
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
                Event::UserEvent(UserEvent::Pin(on)) => window.set_always_on_top(on),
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
fn main() {
    eprintln!("WhatsAppRS only runs on Windows.");
    std::process::exit(1);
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
    fn pin_messages() {
        assert_eq!(parse_pin("pin:1"), Some(true));
        assert_eq!(parse_pin("pin:0"), Some(false));
        assert_eq!(parse_pin("x"), None);
    }
}
