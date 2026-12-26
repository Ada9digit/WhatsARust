//! Linux and macOS edition: the same WhatsApp Web window, menu, privacy blur, notifications and
//! downloads as the Windows edition. Differences: the call window keeps the normal system title bar
//! (so it can be moved and resized natively) and its settings live in the main window's "Calls" menu;
//! "slide to the side" is Windows-only for now.

use super::*;
use muda::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, Submenu};
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder};
use tao::window::{Icon, Window, WindowBuilder, WindowId};
use wry::{NewWindowFeatures, NewWindowResponse, WebContext, WebView, WebViewBuilder};

#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
#[cfg(target_os = "linux")]
use wry::{WebViewBuilderExtUnix, WebViewExtUnix};
#[cfg(target_os = "macos")]
use wry::{WebViewBuilderExtMacos, WebViewExtMacOS};

#[derive(Debug)]
enum UserEvent {
    Menu(MenuId),
    Call(u32),
    Saved(String),
    Update(UpdateStep),
}

static NOTIFY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Per-user data folder (settings, web data, call diagnostics).
fn base_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let dir = home.map(|h| h.join("Library").join("Application Support"));
    #[cfg(not(target_os = "macos"))]
    let dir = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| home.map(|h| h.join(".local").join("share")));
    dir.map(|d| d.join("WhatsAppRS"))
}

fn open_path(p: &std::path::Path) {
    #[cfg(target_os = "macos")]
    let opener = "open";
    #[cfg(not(target_os = "macos"))]
    let opener = "xdg-open";
    let _ = std::process::Command::new(opener).arg(p).spawn();
}

fn open_external(url: &str) {
    if http_host(url).is_some() {
        open_path(std::path::Path::new(url));
    }
}

/// Desktop notification. The text goes in as arguments or environment variables, never into a script.
fn toast(title: &str, body: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("osascript")
        .args(["-e", "display notification (system attribute \"WAR_B\") with title (system attribute \"WAR_T\")"])
        .env("WAR_T", title)
        .env("WAR_B", body)
        .spawn();
    #[cfg(not(target_os = "macos"))]
    let _ = std::process::Command::new("notify-send")
        .args(["-a", "WhatsAppRS", "--", title, body])
        .spawn();
}

fn pick_folder() -> Option<PathBuf> {
    rfd::FileDialog::new().set_title("Where should WhatsAppRS save downloads?").pick_folder()
}

fn ask_yes_no(text: &str) -> bool {
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Info)
        .set_title("WhatsAppRS update")
        .set_description(text)
        .set_buttons(rfd::MessageButtons::YesNo)
        .show()
        == rfd::MessageDialogResult::Yes
}

fn info_box(text: &str) {
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Info)
        .set_title("WhatsAppRS")
        .set_description(text)
        .show();
}

fn error_box(text: &str) {
    eprintln!("WhatsAppRS: {text}");
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("WhatsAppRS")
        .set_description(text)
        .show();
}

mod call {
    use super::*;

    thread_local! {
        /// One reusable call window (created hidden at start) and the call page shown in it.
        static WIN: RefCell<Option<Window>> = const { RefCell::new(None) };
        static POPUP: RefCell<Option<WebView>> = const { RefCell::new(None) };
    }
    pub static CALL_TOP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

    #[derive(Clone)]
    pub struct Ctx {
        pub send: Arc<dyn Fn(u32) + Send + Sync>,
    }

    pub fn prepare(event_loop: &EventLoop<UserEvent>, icon: Option<Icon>) {
        let w = WindowBuilder::new()
            .with_title("WhatsApp call")
            .with_window_icon(icon)
            .with_inner_size(LogicalSize::new(420.0, 560.0))
            .with_visible(false)
            .build(event_loop);
        if let Ok(w) = w {
            WIN.with(|c| *c.borrow_mut() = Some(w));
        }
    }

    pub fn id() -> Option<WindowId> {
        WIN.with(|w| w.borrow().as_ref().map(|w| w.id()))
    }

    /// Hide the call window and drop its page (ends the call page's media).
    pub fn close() {
        POPUP.with(|p| p.borrow_mut().take());
        WIN.with(|w| {
            if let Some(w) = w.borrow().as_ref() {
                w.set_visible(false);
            }
        });
    }

    pub fn apply_top() {
        let on = CALL_TOP.load(std::sync::atomic::Ordering::Relaxed);
        WIN.with(|w| {
            if let Some(w) = w.borrow().as_ref() {
                w.set_always_on_top(on);
            }
        });
    }

    pub fn request_diag() {
        POPUP.with(|p| {
            if let Some(wv) = p.borrow().as_ref() {
                let _ = wv.evaluate_script("window.__war_diag&&window.__war_diag()");
            }
        });
    }

    pub fn apply_call_settings(s: &Settings) {
        let js = format!("window.__war_call_set&&window.__war_call_set({})", s.call_json());
        POPUP.with(|p| {
            if let Some(wv) = p.borrow().as_ref() {
                let _ = wv.evaluate_script(&js);
            }
        });
    }

    pub fn open(features: NewWindowFeatures, settings_json: String, ctx: Ctx) -> NewWindowResponse {
        // Only one call window at a time.
        POPUP.with(|p| p.borrow_mut().take());
        WIN.with(|cell| {
            let slot = cell.borrow();
            let Some(win) = slot.as_ref() else {
                return NewWindowResponse::Deny;
            };
            let (lw, lh) = features.size.map(|s| (s.width, s.height)).unwrap_or((420.0, 560.0));
            let (lw, lh) = (lw.clamp(280.0, 1400.0), lh.clamp(280.0, 1400.0));
            win.set_inner_size(LogicalSize::new(lw, lh));
            // Picture-in-picture style: bottom-right corner of the screen.
            if let Some(m) = win.current_monitor() {
                let sc = m.scale_factor();
                let (mw, mh) = (m.size().width as f64, m.size().height as f64);
                let x = m.position().x as f64 + (mw - (lw + 24.0) * sc).max(0.0);
                let y = m.position().y as f64 + (mh - (lh + 96.0) * sc).max(0.0);
                win.set_outer_position(PhysicalPosition::new(x, y));
            }
            win.set_always_on_top(CALL_TOP.load(std::sync::atomic::Ordering::Relaxed));
            win.set_visible(true);
            win.set_focus();

            let init = format!(
                "window.__WAR_NATIVE = true;\nwindow.__WAR_CALL = {settings_json};\n{}\n{}",
                include_str!("cam.js"),
                include_str!("call.js")
            );
            let builder = WebViewBuilder::new()
                .with_ipc_handler(move |req| {
                    let body = req.body();
                    if body == "close" {
                        (ctx.send)(9);
                    } else if let Some(text) = body.strip_prefix("diag:") {
                        if let Some(dir) = base_dir() {
                            let _ = std::fs::create_dir_all(&dir);
                            let f = dir.join("call-diagnostics.txt");
                            if std::fs::write(&f, text).is_ok() {
                                open_path(&dir);
                            }
                        }
                    }
                })
                .with_initialization_script(init)
                .with_new_window_req_handler(|url, _| {
                    open_external(&url);
                    NewWindowResponse::Deny
                });
            #[cfg(target_os = "macos")]
            let built = builder
                .with_webview_configuration(features.opener.target_configuration.clone())
                .build(win);
            #[cfg(target_os = "linux")]
            let built = match win.default_vbox() {
                Some(vbox) => builder.with_related_view(features.opener.webview.clone()).build_gtk(vbox),
                None => return NewWindowResponse::Deny,
            };
            match built {
                Ok(wv) => {
                    #[cfg(target_os = "macos")]
                    let inner = objc2::rc::Retained::into_super(wv.webview());
                    #[cfg(target_os = "linux")]
                    let inner = wv.webview();
                    POPUP.with(|p| *p.borrow_mut() = Some(wv));
                    NewWindowResponse::Create { webview: inner }
                }
                Err(_) => {
                    win.set_visible(false);
                    NewWindowResponse::Deny
                }
            }
        })
    }
}

pub fn run() {
    updater::cleanup_old();
    let base = base_dir();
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
    call::CALL_TOP.store(settings.call_top, std::sync::atomic::Ordering::Relaxed);
    if let Some(b) = &base {
        let _ = std::fs::create_dir_all(b);
    }

    let dir_file = base.as_ref().map(|b| b.join("download-folder.txt"));
    let default_dir = std::env::var_os("HOME")
        .map(|u| PathBuf::from(u).join("Downloads"))
        .unwrap_or_else(|| PathBuf::from("."));
    let down_dir = Arc::new(Mutex::new(
        dir_file
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| PathBuf::from(s.trim()))
            .filter(|p| p.is_dir())
            .unwrap_or(default_dir),
    ));

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let call_proxy = Mutex::new(event_loop.create_proxy());
    let upd_proxy = event_loop.create_proxy();
    let proxy = Mutex::new(event_loop.create_proxy());
    MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
        if let Ok(p) = proxy.lock() {
            let _ = p.send_event(UserEvent::Menu(e.id));
        }
    })));

    let icon = Icon::from_rgba(include_bytes!("../../assets/icon64.rgba").to_vec(), 64, 64).ok();
    let window = match WindowBuilder::new()
        .with_title(&title)
        .with_window_icon(icon.clone())
        .with_inner_size(LogicalSize::new(1100.0, 760.0))
        .build(&event_loop)
    {
        Ok(w) => w,
        Err(e) => return error_box(&format!("Could not create the window: {e}")),
    };
    call::prepare(&event_loop, icon);

    // Native menu bar.
    let menu = Menu::new();
    #[cfg(target_os = "macos")]
    {
        use muda::PredefinedMenuItem;
        let app = Submenu::new("WhatsAppRS", true);
        let _ = app.append(&PredefinedMenuItem::about(None, None));
        let _ = app.append(&PredefinedMenuItem::separator());
        let _ = app.append(&PredefinedMenuItem::hide(None));
        let _ = app.append(&PredefinedMenuItem::quit(None));
        let edit = Submenu::new("Edit", true);
        for it in [
            PredefinedMenuItem::undo(None),
            PredefinedMenuItem::redo(None),
            PredefinedMenuItem::separator(),
            PredefinedMenuItem::cut(None),
            PredefinedMenuItem::copy(None),
            PredefinedMenuItem::paste(None),
            PredefinedMenuItem::select_all(None),
        ] {
            let _ = edit.append(&it);
        }
        let _ = menu.append(&app);
        let _ = menu.append(&edit);
    }
    let window_menu = Submenu::new("&Window", true);
    let reload = MenuItem::new("&Reload", true, None);
    let notify = CheckMenuItem::new("&Notifications", true, settings.notify, None);
    let pick_dir = MenuItem::new("Download &folder...", true, None);
    let open_dir = MenuItem::new("&Open download folder", true, None);
    let calls_menu = Submenu::new("&Calls", true);
    let call_top = CheckMenuItem::new("Call window always on &top", true, settings.call_top, None);
    let blur_bg = CheckMenuItem::new("&Blur background", true, settings.blur_bg, None);
    let diag = MenuItem::new("Save call &diagnostics", true, None);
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
    let _ = calls_menu.append(&blur_bg);
    let _ = calls_menu.append(&diag);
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
    #[cfg(target_os = "macos")]
    menu.init_for_nsapp();
    #[cfg(target_os = "linux")]
    let _ = menu.init_for_gtk_window(window.gtk_window(), window.default_vbox());

    let mut context = WebContext::new(base.as_ref().map(|b| {
        if profile == "default" {
            b.join("webdata")
        } else {
            b.join("profiles").join(&profile).join("webdata")
        }
    }));
    let init_script = format!(
        "window.__WAR_INIT = {};\n{}\n{}",
        settings.to_json(),
        include_str!("cam.js"),
        include_str!("inject.js")
    );
    let live_settings = Arc::new(Mutex::new(settings));
    let for_popup = live_settings.clone();
    let dl_dir = down_dir.clone();
    let done_proxy = Mutex::new(event_loop.create_proxy());
    let call_ctx = call::Ctx {
        send: Arc::new(move |c| {
            if let Ok(p) = call_proxy.lock() {
                let _ = p.send_event(UserEvent::Call(c));
            }
        }),
    };
    let builder = WebViewBuilder::new_with_web_context(&mut context);
    // macOS has no data folder option: each non-default account gets its own WebKit data store (macOS 14+).
    #[cfg(target_os = "macos")]
    let builder = if profile == "default" {
        builder
    } else {
        use wry::WebViewBuilderExtDarwin;
        builder.with_data_store_identifier(profile_store_id(&profile))
    };
    let builder = builder
        .with_url(HOME)
        .with_ipc_handler(|req| {
            if let Some((t, b)) = parse_notify(req.body()) {
                toast(&t, &b);
            }
        })
        .with_download_started_handler(move |_url, path| {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("download").to_string();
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
                open_external(&url);
                false
            }
        })
        .with_new_window_req_handler(move |url, features| {
            if stays_in_app(&url) {
                let json = for_popup.lock().map(|s| s.call_json()).unwrap_or_else(|_| "{}".into());
                call::open(features, json, call_ctx.clone())
            } else {
                open_external(&url);
                NewWindowResponse::Deny
            }
        });
    #[cfg(target_os = "macos")]
    let built = builder.build(&window);
    #[cfg(target_os = "linux")]
    let built = match window.default_vbox() {
        Some(vbox) => builder.build_gtk(vbox),
        None => return error_box("Could not create the window layout."),
    };
    let webview = match built {
        Ok(w) => w,
        Err(e) => {
            return error_box(&format!(
                "Could not start the web view: {e}\n\nOn Linux install WebKitGTK 4.1 (for example the package libwebkit2gtk-4.1-0)."
            ))
        }
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                window_id,
                ..
            } => {
                if Some(window_id) == call::id() {
                    call::close();
                } else {
                    *control_flow = ControlFlow::Exit;
                }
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
                    UserEvent::Call(9) => {
                        call::close();
                        return;
                    }
                    UserEvent::Call(4) => {
                        call::request_diag();
                        return;
                    }
                    UserEvent::Call(_) => return,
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
                        open_path(&d);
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
                if id == *diag.id() {
                    call::request_diag();
                    return;
                }
                let mut chat_changed = false;
                if id == *open_dir.id() {
                    let dir = down_dir.lock().map(|d| d.clone()).unwrap_or_default();
                    open_path(&dir);
                    return;
                } else if id == *pick_dir.id() {
                    if let Some(d) = pick_folder() {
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
                    call::CALL_TOP.store(settings.call_top, std::sync::atomic::Ordering::Relaxed);
                    call::apply_top();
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
                    let _ = webview.evaluate_script(&format!("window.__war&&window.__war.set({})", settings.to_json()));
                }
                if let Some(p) = &settings_path {
                    let _ = std::fs::write(p, settings.serialize());
                }
            }
            _ => {}
        }
    });
}
