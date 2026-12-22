//! WhatsAppRS standalone window.
//!
//! Shows WhatsApp Web in the system WebView2 control (no browser extension, no
//! separate browser). A small script (`inject.js`) adds the privacy blur filters
//! (called from the native menu bar). Settings persist in %LOCALAPPDATA%\\WhatsAppRS\\settings.txt.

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

/// User settings, persisted as `key=0/1` lines.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Settings {
    pin: bool,
    names: bool,
    photos: bool,
    media: bool,
    previews: bool,
    text: bool,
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
                "pin" => out.pin = on,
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
            "pin={}\nnames={}\nphotos={}\nmedia={}\npreviews={}\ntext={}\n",
            b(self.pin),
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
            "{{\"contactNames\":{},\"contactPhotos\":{},\"media\":{},\"messagePreview\":{},\"inChatMessages\":{}}}",
            self.names, self.photos, self.media, self.previews, self.text
        )
    }
}

#[cfg(windows)]
mod win {
    use super::*;
    use muda::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, Submenu};
    use std::process::Command;
    use std::sync::Mutex;
    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tao::platform::windows::WindowExtWindows;
    use tao::window::{Icon, WindowBuilder};
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    use wry::{
        MemoryUsageLevel, NewWindowResponse, WebContext, WebViewBuilder, WebViewBuilderExtWindows,
        WebViewExtWindows,
    };

    #[derive(Debug)]
    enum UserEvent {
        Menu(MenuId),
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
        let base = std::env::var_os("LOCALAPPDATA")
            .map(|d| std::path::PathBuf::from(d).join("WhatsAppRS"));
        let settings_path = base.as_ref().map(|b| b.join("settings.txt"));
        let mut settings = settings_path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| Settings::parse(&s))
            .unwrap_or_default();

        let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
        let proxy = Mutex::new(event_loop.create_proxy());
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
            if let Ok(p) = proxy.lock() {
                let _ = p.send_event(UserEvent::Menu(e.id));
            }
        })));

        let icon =
            Icon::from_rgba(include_bytes!("../../assets/icon64.rgba").to_vec(), 64, 64).ok();
        let window = match WindowBuilder::new()
            .with_title("WhatsAppRS")
            .with_window_icon(icon)
            .with_inner_size(LogicalSize::new(1100.0, 760.0))
            .with_always_on_top(settings.pin)
            .build(&event_loop)
        {
            Ok(w) => w,
            Err(e) => return error_box(&format!("Could not create the window: {e}")),
        };

        // Native menu bar: no dependence on the WhatsApp page layout.
        let menu = Menu::new();
        let window_menu = Submenu::new("&Window", true);
        let pin = CheckMenuItem::new("Always on &top", true, settings.pin, None);
        let reload = MenuItem::new("&Reload", true, None);
        let privacy_menu = Submenu::new("&Privacy blur", true);
        let names = CheckMenuItem::new("Contact &names", true, settings.names, None);
        let photos = CheckMenuItem::new("Contact &photos", true, settings.photos, None);
        let media = CheckMenuItem::new("&Media", true, settings.media, None);
        let previews = CheckMenuItem::new("Chat p&reviews", true, settings.previews, None);
        let text = CheckMenuItem::new("Message &text", true, settings.text, None);
        let _ = window_menu.append(&pin);
        let _ = window_menu.append(&reload);
        for item in [&names, &photos, &media, &previews, &text] {
            let _ = privacy_menu.append(item);
        }
        let _ = menu.append(&window_menu);
        let _ = menu.append(&privacy_menu);
        let _ = unsafe { menu.init_for_hwnd(window.hwnd()) };

        let data_dir = base.as_ref().map(|b| b.join("WebView2-ext"));
        let extensions = base.as_ref().map(|b| b.join("extensions"));
        if let Some(dir) = &extensions {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut context = WebContext::new(data_dir);

        let init_script = format!(
            "window.__WAR_INIT = {};\n{}",
            settings.to_json(),
            include_str!("inject.js")
        );
        let mut builder = WebViewBuilder::new_with_web_context(&mut context)
            .with_browser_extensions_enabled(true);
        if let Some(dir) = extensions {
            builder = builder.with_extensions_path(dir);
        }
        let built = builder
            .with_url(HOME)
            .with_initialization_script(init_script)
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
                Event::UserEvent(UserEvent::Menu(id)) => {
                    if id == *reload.id() {
                        let _ = webview.evaluate_script("location.reload()");
                        return;
                    }
                    if id == *pin.id() {
                        settings.pin = pin.is_checked();
                        window.set_always_on_top(settings.pin);
                    } else if id == *names.id() {
                        settings.names = names.is_checked();
                    } else if id == *photos.id() {
                        settings.photos = photos.is_checked();
                    } else if id == *media.id() {
                        settings.media = media.is_checked();
                    } else if id == *previews.id() {
                        settings.previews = previews.is_checked();
                    } else if id == *text.id() {
                        settings.text = text.is_checked();
                    } else {
                        return;
                    }
                    let _ = webview.evaluate_script(&format!(
                        "window.__war&&window.__war.set({})",
                        settings.to_json()
                    ));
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
    fn settings_roundtrip_and_json() {
        let s = Settings {
            pin: true,
            names: true,
            photos: false,
            media: true,
            previews: false,
            text: true,
        };
        assert_eq!(Settings::parse(&s.serialize()), s);
        assert_eq!(Settings::parse("garbage\nx=1\n"), Settings::default());
        let j = s.to_json();
        assert!(j.contains("\"contactNames\":true") && j.contains("\"contactPhotos\":false"));
    }
}
