//! WhatsAppRS installer: `Install-WhatsAppRS.exe` installs or updates,
//! `Install-WhatsAppRS.exe --uninstall` removes everything it installed.
//!
//! Only files from the `main` branch of the GitHub repo are downloaded (with the
//! `curl.exe` that ships with Windows 10/11), checked, and then swapped in.

use base64::Engine;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const RAW: &str = "https://raw.githubusercontent.com/Ada9digit/WhatsAppRS/main";
const HOST_NAME: &str = "com.ada9digit.whatsappfloat";
const HOST_EXE: &str = "WhatsAppFloat.Host.exe";
const RUNNER_EXE: &str = "WhatsAppRS.Runner.exe";
/// Names used before the project was renamed from WhatsARusT; cleaned up on install/uninstall.
const LEGACY_RUNNER_EXE: &str = "WhatsARusT.Runner.exe";
const EXTENSION_FILES: [&str; 10] = [
    "manifest.json",
    "app.html",
    "app.css",
    "app.js",
    "popup.html",
    "popup.css",
    "popup.js",
    "privacy.js",
    "sw.js",
    "icons/whatsapp-48.png",
];
const REG_KEYS: [&str; 2] = [
    r"HKCU\Software\Google\Chrome\NativeMessagingHosts",
    r"HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts",
];

type Res<T> = Result<T, String>;

/// Chromium extension ID: first 16 bytes of SHA-256(DER public key), nibbles -> 'a'..'p'.
fn extension_id(manifest: &str) -> Res<String> {
    let key = manifest
        .split("\"key\"")
        .nth(1)
        .and_then(|s| s.split('"').nth(1))
        .filter(|k| !k.is_empty())
        .ok_or("The extension manifest has no public key.")?;
    let der = base64::engine::general_purpose::STANDARD
        .decode(key)
        .map_err(|e| format!("The extension key is not valid base64: {e}"))?;
    Ok(Sha256::digest(der)[..16]
        .iter()
        .flat_map(|b| [b >> 4, b & 15])
        .map(|n| (b'a' + n) as char)
        .collect())
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn native_manifest(host_exe: &Path, id: &str) -> String {
    format!(
        "{{\n  \"name\": \"{HOST_NAME}\",\n  \"description\": \"WhatsAppRS Windows Always-on-Top helper\",\n  \"path\": \"{}\",\n  \"type\": \"stdio\",\n  \"allowed_origins\": [\"chrome-extension://{id}/\"]\n}}\n",
        json_escape(&host_exe.to_string_lossy())
    )
}

fn env_path(name: &str) -> Res<PathBuf> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .ok_or_else(|| format!("Environment variable {name} is not set."))
}

fn install_dir() -> Res<PathBuf> {
    Ok(env_path("LOCALAPPDATA")?.join(r"Programs\WhatsAppRS"))
}

fn shortcut_path() -> Res<PathBuf> {
    Ok(env_path("APPDATA")?.join(r"Microsoft\Windows\Start Menu\Programs\WhatsAppRS.lnk"))
}

fn download(url: &str, dest: &Path) -> Res<()> {
    if let Some(dir) = dest.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let status = Command::new("curl.exe")
        .args(["-fsSL", "--retry", "3", "-o"])
        .arg(dest)
        .arg(url)
        .status()
        .map_err(|e| format!("Could not run curl.exe: {e}"))?;
    if !status.success() {
        return Err(format!("Download failed: {url}"));
    }
    match fs::metadata(dest) {
        Ok(m) if m.len() > 0 => Ok(()),
        _ => Err(format!("Downloaded file is empty: {url}")),
    }
}

fn is_windows_exe(path: &Path) -> bool {
    fs::read(path)
        .map(|b| b.starts_with(b"MZ"))
        .unwrap_or(false)
}

/// Removes the install folder and shortcut of the old "WhatsARusT" name, if present.
fn remove_legacy() {
    if let Ok(local) = env_path("LOCALAPPDATA") {
        let _ = fs::remove_dir_all(local.join(r"Programs\WhatsARusT"));
    }
    if let Ok(appdata) = env_path("APPDATA") {
        let _ =
            fs::remove_file(appdata.join(r"Microsoft\Windows\Start Menu\Programs\WhatsARusT.lnk"));
    }
}

fn kill_running() {
    let _ = Command::new("taskkill")
        .args([
            "/F",
            "/IM",
            RUNNER_EXE,
            "/IM",
            HOST_EXE,
            "/IM",
            LEGACY_RUNNER_EXE,
        ])
        .output();
}

fn reg_set(base: &str, value: &Path) -> Res<()> {
    let ok = Command::new("reg")
        .args([
            "add",
            &format!(r"{base}\{HOST_NAME}"),
            "/ve",
            "/t",
            "REG_SZ",
            "/d",
        ])
        .arg(value)
        .arg("/f")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if ok {
        Ok(())
    } else {
        Err(format!("Could not write registry key under {base}"))
    }
}

fn make_shortcut(lnk: &Path, target: &Path, dir: &Path) -> Res<()> {
    let q = |p: &Path| p.to_string_lossy().replace('\'', "''");
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');$s.TargetPath='{t}';$s.WorkingDirectory='{}';$s.Description='WhatsAppRS';$s.IconLocation='{t},0';$s.Save()",
        q(lnk),
        q(dir),
        t = q(target)
    );
    if let Some(p) = lnk.parent() {
        let _ = fs::create_dir_all(p);
    }
    let ok = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if ok {
        Ok(())
    } else {
        Err("Could not create the Start Menu shortcut.".into())
    }
}

fn find_browser() -> Option<PathBuf> {
    let roots: Vec<PathBuf> = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
        .iter()
        .filter_map(|v| std::env::var_os(v).map(PathBuf::from))
        .collect();
    [
        r"BraveSoftware\Brave-Browser\Application\brave.exe",
        r"Google\Chrome\Application\chrome.exe",
    ]
    .iter()
    .flat_map(|s| roots.iter().map(move |r| r.join(s)))
    .find(|p| p.is_file())
}

fn install() -> Res<()> {
    let dir = install_dir()?;
    let stage = std::env::temp_dir().join(format!("WhatsAppRS-Setup-{}", std::process::id()));
    let _ = fs::remove_dir_all(&stage);

    println!("Downloading WhatsAppRS from GitHub...");
    for f in EXTENSION_FILES {
        download(
            &format!("{RAW}/extension/{f}"),
            &stage.join("extension").join(f),
        )?;
    }
    download(
        &format!("{RAW}/native-host/bin/{HOST_EXE}"),
        &stage.join(HOST_EXE),
    )?;
    download(
        &format!("{RAW}/native-runner/bin/{RUNNER_EXE}"),
        &stage.join(RUNNER_EXE),
    )?;
    for exe in [HOST_EXE, RUNNER_EXE] {
        if !is_windows_exe(&stage.join(exe)) {
            return Err(format!(
                "{exe} is not a valid Windows program. Check the latest GitHub Actions build."
            ));
        }
    }
    let manifest = fs::read_to_string(stage.join("extension").join("manifest.json"))
        .map_err(|e| e.to_string())?;
    let id = extension_id(&manifest)?;

    println!("Closing the old version and replacing it...");
    kill_running();
    remove_legacy();
    let ext_dir = dir.join("extension");
    let host_dir = dir.join("native-host");
    let _ = fs::remove_dir_all(&ext_dir);
    fs::create_dir_all(&host_dir).map_err(|e| e.to_string())?;
    for f in EXTENSION_FILES {
        let to = ext_dir.join(f);
        fs::create_dir_all(to.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::copy(stage.join("extension").join(f), &to)
            .map_err(|e| format!("Could not write {}: {e}", to.display()))?;
    }
    let host_exe = host_dir.join(HOST_EXE);
    let runner_exe = dir.join(RUNNER_EXE);
    fs::copy(stage.join(HOST_EXE), &host_exe)
        .map_err(|e| format!("Could not write {}: {e}", host_exe.display()))?;
    fs::copy(stage.join(RUNNER_EXE), &runner_exe)
        .map_err(|e| format!("Could not write {}: {e}", runner_exe.display()))?;
    let _ = fs::remove_dir_all(&stage);

    let native = host_dir.join("native-host.json");
    fs::write(&native, native_manifest(&host_exe, &id)).map_err(|e| e.to_string())?;
    for base in REG_KEYS {
        reg_set(base, &native)?;
    }
    if let Err(e) = make_shortcut(&shortcut_path()?, &runner_exe, &dir) {
        println!("Warning: {e}");
    }

    println!("\nWhatsAppRS is installed.");
    println!("  Extension folder: {}", ext_dir.display());
    println!("  Desktop runner:   {}", runner_exe.display());
    println!("\nOne-time browser step:");
    println!("  1. Turn on Developer mode on the extensions page.");
    println!("  2. Choose Load unpacked and pick the extension folder above.");
    println!("     (Updating from the old WhatsARusT name? Remove the old entry and load this folder once.)");
    println!("     (Already loaded from this folder? Just press Reload on WhatsAppRS.)");
    println!("  3. Start WhatsAppRS from the Start Menu.");
    if let Some(b) = find_browser() {
        let page = if b.file_name().is_some_and(|n| n == "brave.exe") {
            "brave://extensions"
        } else {
            "chrome://extensions"
        };
        let _ = Command::new(b).args(["--new-window", page]).spawn();
    } else {
        println!("\nBrave or Chrome was not found. Open the extensions page manually.");
    }
    Ok(())
}

fn uninstall() -> Res<()> {
    kill_running();
    remove_legacy();
    for base in REG_KEYS {
        let _ = Command::new("reg")
            .args(["delete", &format!(r"{base}\{HOST_NAME}"), "/f"])
            .output();
    }
    let _ = fs::remove_file(shortcut_path()?);
    let dir = install_dir()?;
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| format!("Could not remove {}: {e}", dir.display()))?;
    }
    println!("WhatsAppRS was removed.");
    println!("Remove the extension itself from brave://extensions or chrome://extensions.");
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Install,
    Uninstall,
    Help,
}

fn parse_args<I: Iterator<Item = String>>(mut args: I) -> Action {
    match args.next().as_deref() {
        None | Some("install") | Some("--install") => Action::Install,
        Some("uninstall") | Some("--uninstall") => Action::Uninstall,
        _ => Action::Help,
    }
}

fn main() {
    let result = match parse_args(std::env::args().skip(1)) {
        Action::Install => install(),
        Action::Uninstall => uninstall(),
        Action::Help => {
            println!("Install-WhatsAppRS.exe            install or update\nInstall-WhatsAppRS.exe --uninstall remove WhatsAppRS");
            return;
        }
    };
    if let Err(e) = result {
        eprintln!("\nError: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(p: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(p)
    }

    #[test]
    fn id_matches_runner_constant() {
        let manifest = fs::read_to_string(repo("extension/manifest.json")).unwrap();
        let runner = fs::read_to_string(repo("native-runner/src/main.rs")).unwrap();
        let id = extension_id(&manifest).unwrap();
        assert!(runner.contains(&format!("EXTENSION_ID: &str = \"{id}\"")));
        assert_eq!(id.len(), 32);
    }

    #[test]
    fn file_list_matches_extension_folder() {
        fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
            for e in fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    walk(&p, base, out);
                } else {
                    out.push(
                        p.strip_prefix(base)
                            .unwrap()
                            .to_string_lossy()
                            .replace('\\', "/"),
                    );
                }
            }
        }
        let base = repo("extension");
        let mut on_disk = Vec::new();
        walk(&base, &base, &mut on_disk);
        on_disk.sort();
        let mut listed: Vec<String> = EXTENSION_FILES.iter().map(|s| s.to_string()).collect();
        listed.sort();
        assert_eq!(on_disk, listed);
    }

    #[test]
    fn manifest_json_escapes_path() {
        let j = native_manifest(Path::new(r"C:\Users\A B\host.exe"), "abc");
        assert!(j.contains(r#""path": "C:\\Users\\A B\\host.exe""#));
        assert!(j.contains(r#"chrome-extension://abc/"#));
    }

    #[test]
    fn missing_key_is_an_error() {
        assert!(extension_id("{}").is_err());
    }

    #[test]
    fn args() {
        let a = |v: &[&str]| parse_args(v.iter().map(|s| s.to_string()));
        assert_eq!(a(&[]), Action::Install);
        assert_eq!(a(&["--uninstall"]), Action::Uninstall);
        assert_eq!(a(&["--x"]), Action::Help);
    }
}
