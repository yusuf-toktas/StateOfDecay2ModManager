//! Operating system specifics: folders, opening links and folders, the nxm:// handler and
//! the secret store for the Nexus Mods sign-in.

use crate::store::{Msg, Res};
use serde_json::json;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const STEAM_APPID: &str = "495420";
pub const PLATFORM: &str = if cfg!(windows) { "windows" } else { "linux" };

pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("SOD2MM_DATA") {
        return PathBuf::from(dir); // separate library (testing, portable use)
    }
    default_data_dir()
}

pub fn no_window(c: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    let _ = c;
}

/// Identity of a path for the deploy manifest (Windows paths are case-insensitive).
pub fn path_key(p: &Path) -> String {
    let s = p.to_string_lossy();
    if cfg!(windows) {
        s.replace('/', "\\").to_lowercase()
    } else {
        s.into_owned()
    }
}

/// Path the OS should start for nxm links (the .AppImage itself when running from one).
pub fn exe_path() -> PathBuf {
    if cfg!(target_os = "linux") {
        if let Some(p) = std::env::var_os("APPIMAGE") {
            return PathBuf::from(p);
        }
    }
    std::env::current_exe().unwrap_or_default()
}

/// The normalized form of an http(s) link that may be opened in the browser; None for
/// anything else (other schemes, missing host, spaces or control characters).
pub fn web_url(s: &str) -> Option<String> {
    if s.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let u = url::Url::parse(s).ok()?;
    (matches!(u.scheme(), "http" | "https") && u.host_str().is_some_and(|h| !h.is_empty())).then(|| u.into())
}

/// Opens a web page in the default browser.
pub fn open_url(url: &str) -> Res<()> {
    let url = web_url(url).ok_or_else(|| Msg::new("bad_url"))?;
    shell_open(url.as_ref(), false)
}

/// Opens an existing folder in the file manager.
pub fn open_folder(dir: &Path) -> Res<()> {
    if !dir.is_absolute() || !dir.is_dir() {
        return Err(Msg::with("folder_missing", json!({ "path": dir })));
    }
    shell_open(dir.as_os_str(), true)
}

/// Hands a link or folder to the desktop. Windows: ShellExecuteW, the documented way to
/// open a URL in the default browser (explorer.exe <url> opens the Documents folder on
/// current Windows 11 builds). `folder` uses the "explore" verb, which only opens folders.
#[cfg(windows)]
fn shell_open(target: &OsStr, folder: bool) -> Res<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide = |s: &OsStr| s.encode_wide().chain(Some(0)).collect::<Vec<u16>>();
    let (file, verb) = (wide(target), wide(OsStr::new(if folder { "explore" } else { "open" })));
    // SAFETY: both strings are NUL-terminated and outlive the calls; COM is initialized (and
    // released) on this thread as ShellExecute's documentation asks.
    let code = unsafe {
        let com = CoInitializeEx(std::ptr::null(), (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32);
        let r = ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL);
        if com >= 0 {
            CoUninitialize();
        }
        r as isize
    };
    if code > 32 {
        Ok(())
    } else {
        Err(Msg::with("internal", json!({ "detail": format!("ShellExecute error {code}") })))
    }
}

#[cfg(not(windows))]
fn shell_open(target: &OsStr, _folder: bool) -> Res<()> {
    use std::process::Stdio;
    let mut c = Command::new("xdg-open");
    c.arg(target).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    host_env(&mut c);
    let mut child = c.spawn().map_err(|e| Msg::with("internal", json!({ "detail": format!("xdg-open: {e}") })))?;
    std::thread::spawn(move || child.wait()); // reap it
    Ok(())
}

/// What a child process must not inherit from an AppImage: variables pointing into its
/// mount (GTK modules, libraries). A browser started with them can fail or crash.
/// Returns (name, None) to remove a variable or (name, Some(value)) to shorten a path list.
#[cfg_attr(windows, allow(dead_code))]
pub fn appimage_env(appdir: &str, vars: impl Iterator<Item = (String, String)>) -> Vec<(String, Option<String>)> {
    vars.filter(|(_, v)| !appdir.is_empty() && v.contains(appdir))
        .map(|(k, v)| {
            let kept: Vec<&str> = v.split(':').filter(|p| !p.is_empty() && !p.starts_with(appdir)).collect();
            (k, (!kept.is_empty()).then(|| kept.join(":")))
        })
        .collect()
}

#[cfg(not(windows))]
fn host_env(c: &mut Command) {
    let (Ok(appdir), Some(_)) = (std::env::var("APPDIR"), std::env::var_os("APPIMAGE")) else { return };
    for (k, v) in appimage_env(&appdir, std::env::vars()) {
        match v {
            Some(v) => c.env(k, v),
            None => c.env_remove(k),
        };
    }
}

/// True for the app's own pages (Windows: http(s)://tauri.localhost, Linux: tauri://localhost).
pub fn is_app_url(u: &url::Url) -> bool {
    match u.scheme() {
        "tauri" => u.host_str() == Some("localhost"),
        "http" | "https" => u.host_str() == Some("tauri.localhost"),
        _ => false,
    }
}

// ---------------------------------------------------------------- game folders

pub fn steam_libraries() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    {
        use winreg::{enums::HKEY_CURRENT_USER, RegKey};
        if let Ok(p) = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(r"Software\Valve\Steam")
            .and_then(|k| k.get_value::<String, _>("SteamPath"))
        {
            roots.push(PathBuf::from(p));
        }
        let pf = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into());
        roots.push(Path::new(&pf).join("Steam"));
    }
    #[cfg(not(windows))]
    if let Some(h) = dirs::home_dir() {
        roots.extend([
            h.join(".steam/steam"),
            h.join(".local/share/Steam"),
            h.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        ]);
    }
    let mut libs = Vec::new();
    for root in roots.into_iter().filter(|r| r.is_dir()) {
        if let Ok(text) = std::fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf")) {
            libs.extend(vdf_paths(&text));
        }
        libs.push(root);
    }
    let mut seen = std::collections::HashSet::new();
    libs.retain(|p| seen.insert(path_key(&p.canonicalize().unwrap_or_else(|_| p.clone()))));
    libs
}

/// `"path"  "D:\\SteamLibrary"` lines of Steam's libraryfolders.vdf.
pub fn vdf_paths(text: &str) -> Vec<PathBuf> {
    text.lines()
        .filter_map(|l| {
            let v = l.trim().strip_prefix("\"path\"")?.trim();
            Some(PathBuf::from(v.strip_prefix('"')?.strip_suffix('"')?.replace("\\\\", "\\")))
        })
        .collect()
}

pub fn default_game() -> String {
    steam_libraries()
        .into_iter()
        .map(|l| l.join("steamapps").join("common").join("StateOfDecay2"))
        .find(|g| g.join("StateOfDecay2").is_dir())
        .map(|g| g.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn default_saved() -> String {
    let mut candidates: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    if let Some(la) = dirs::data_local_dir() {
        candidates.push(la.join(r"StateOfDecay2\Saved")); // Steam / Epic
        candidates.push(la.join(r"Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved"));
    }
    #[cfg(not(windows))]
    for lib in steam_libraries() {
        // Proton keeps the game's AppData inside the library's compatdata prefix.
        candidates.push(lib.join(format!(
            "steamapps/compatdata/{STEAM_APPID}/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved"
        )));
    }
    candidates
        .iter()
        .find(|p| p.is_dir())
        .or(candidates.first())
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn launch(game_dir: &str) -> Res<()> {
    if game_dir.is_empty() {
        return Err(Msg::new("game_not_found"));
    }
    let g = Path::new(game_dir);
    let steam = g.parent().and_then(Path::parent).map(|apps| apps.join(format!("appmanifest_{STEAM_APPID}.acf")));
    if steam.is_some_and(|m| m.exists()) {
        return shell_open(OsStr::new(&format!("steam://rungameid/{STEAM_APPID}")), false);
    }
    let exe = g.join("StateOfDecay2.exe");
    if cfg!(windows) && exe.exists() {
        Command::new(&exe).current_dir(g).spawn().map_err(|e| Msg::with("internal", json!({ "detail": e.to_string() })))?;
        return Ok(());
    }
    Err(Msg::new("game_not_found"))
}

// ---------------------------------------------------------------- nxm:// handler

#[cfg(windows)]
pub fn set_nxm(enable: bool, prev: &mut String) -> Res<()> {
    use winreg::{enums::*, RegKey};
    let err = |e: std::io::Error| Msg::with("internal", json!({ "detail": e.to_string() }));
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let current: String = RegKey::predef(HKEY_CLASSES_ROOT)
        .open_subkey(r"nxm\shell\open\command")
        .and_then(|k| k.get_value(""))
        .unwrap_or_default();
    let ours = format!("\"{}\" \"%1\"", exe_path().display());
    if enable {
        if !current.is_empty() && current != ours {
            *prev = current; // e.g. Vortex: other games' links are passed to it
        }
        let (k, _) = hkcu.create_subkey(r"Software\Classes\nxm").map_err(err)?;
        k.set_value("", &"URL:NXM Protocol").map_err(err)?;
        k.set_value("URL Protocol", &"").map_err(err)?;
        let (c, _) = hkcu.create_subkey(r"Software\Classes\nxm\shell\open\command").map_err(err)?;
        c.set_value("", &ours).map_err(err)?;
    } else if current == ours {
        if prev.is_empty() {
            let _ = hkcu.delete_subkey_all(r"Software\Classes\nxm");
        } else {
            let (c, _) = hkcu.create_subkey(r"Software\Classes\nxm\shell\open\command").map_err(err)?;
            c.set_value("", &prev.as_str()).map_err(err)?;
            prev.clear();
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn set_nxm(enable: bool, prev: &mut String) -> Res<()> {
    const DESKTOP: &str = "sod2-mod-manager-nxm.desktop";
    let err = |e: std::io::Error| Msg::with("internal", json!({ "detail": e.to_string() }));
    let apps = dirs::data_dir().unwrap_or_default().join("applications");
    let current = Command::new("xdg-mime")
        .args(["query", "default", "x-scheme-handler/nxm"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let set_default = |desktop: &str| Command::new("xdg-mime").args(["default", desktop, "x-scheme-handler/nxm"]).status();
    if enable {
        if !current.is_empty() && current != DESKTOP {
            *prev = current;
        }
        std::fs::create_dir_all(&apps).map_err(err)?;
        let exe = desktop_exec_arg(&exe_path().to_string_lossy()).ok_or_else(|| Msg::new("internal"))?;
        let entry = format!(
            "[Desktop Entry]\nType=Application\nName=SoD2 Mod Manager\nExec={exe} %u\nNoDisplay=true\nMimeType=x-scheme-handler/nxm;\n"
        );
        std::fs::write(apps.join(DESKTOP), entry).map_err(err)?;
        set_default(DESKTOP).map_err(err)?;
    } else {
        if current == DESKTOP && !prev.is_empty() {
            let _ = set_default(prev);
            prev.clear();
        }
        let _ = std::fs::remove_file(apps.join(DESKTOP));
    }
    let _ = Command::new("update-desktop-database").arg(&apps).status();
    Ok(())
}

/// Passes another game's nxm link to the handler that was registered before us.
pub fn forward_nxm(url: &str, prev: &str) {
    let safe = url.bytes().all(|b| b.is_ascii_alphanumeric() || b"/:?=&%._~+-".contains(&b));
    if prev.is_empty() || !safe {
        return;
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let line = prev.replace("%1", url);
        let (program, args) = match line.strip_prefix('"').and_then(|r| r.split_once('"')) {
            Some((p, rest)) => (p.to_string(), rest.to_string()),
            None => match line.split_once(' ') {
                Some((p, rest)) => (p.to_string(), rest.to_string()),
                None => (line.clone(), String::new()),
            },
        };
        let _ = Command::new(program).raw_arg(args.trim()).spawn();
    }
    #[cfg(not(windows))]
    {
        let mut c = Command::new("gtk-launch");
        c.arg(prev).arg(url);
        host_env(&mut c);
        let _ = c.spawn();
    }
}

/// A path as one quoted argument of a desktop entry's Exec key (quoting rules of the Desktop
/// Entry spec, then the string escape that doubles backslashes; '%' doubled). None for paths
/// with control characters, which can't be written there.
#[cfg_attr(windows, allow(dead_code))]
pub fn desktop_exec_arg(path: &str) -> Option<String> {
    if path.chars().any(char::is_control) {
        return None;
    }
    let mut quoted = String::new();
    for c in path.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            quoted.push('\\');
        }
        quoted.push(c);
    }
    Some(format!("\"{}\"", quoted.replace('\\', "\\\\").replace('%', "%%")))
}

// ---------------------------------------------------------------- secret store

/// Where the sign-in (the OAuth refresh token) is kept: Windows Credential Manager, or a
/// file only the user can read.
pub const KEY_STORE: &str = if cfg!(windows) { "credman" } else { "file" };

/// Credential Manager entry / file name of the sign-in. A library other than the default
/// one (SOD2MM_DATA) gets its own entry, so test and portable copies never share it.
fn secret_name(data: &Path) -> String {
    let base = if cfg!(windows) { "SoD2ModManager/nexus-oauth" } else { "nexus-oauth.token" };
    if cfg!(windows) && path_key(data) != path_key(&default_data_dir()) {
        return format!("{base}/{}", path_key(data));
    }
    base.to_string()
}

/// The personal API key stored by versions before 2.2.0 (always in the default library).
const LEGACY_SECRET: &str = if cfg!(windows) { "SoD2ModManager/nexus-api-key" } else { "nexus.key" };

fn default_data_dir() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir);
    base.join(if cfg!(windows) { "SoD2ModManager" } else { "sod2-mod-manager" })
}

#[cfg(windows)]
mod cred {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::Security::Credentials::*;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    pub fn set(name: &str, secret: &str) -> std::io::Result<()> {
        let (mut target, mut user) = (wide(name), wide("nexus"));
        let cred = CREDENTIALW {
            Flags: 0,
            Type: CRED_TYPE_GENERIC,
            TargetName: target.as_mut_ptr(),
            Comment: std::ptr::null_mut(),
            LastWritten: FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 },
            CredentialBlobSize: secret.len() as u32,
            CredentialBlob: secret.as_ptr() as *mut u8,
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            AttributeCount: 0,
            Attributes: std::ptr::null_mut(),
            TargetAlias: std::ptr::null_mut(),
            UserName: user.as_mut_ptr(),
        };
        // SAFETY: every pointer in `cred` outlives the call; CredWriteW copies the data.
        if unsafe { CredWriteW(&cred, 0) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }

    pub fn get(name: &str) -> Option<String> {
        let target = wide(name);
        let mut p: *mut CREDENTIALW = std::ptr::null_mut();
        // SAFETY: on success `p` points to a CREDENTIALW owned by the system until CredFree.
        unsafe {
            if CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut p) == 0 {
                return None;
            }
            let c = &*p;
            let bytes = std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize).to_vec();
            CredFree(p as *const _);
            String::from_utf8(bytes).ok()
        }
    }

    /// True when an entry was there.
    pub fn delete(name: &str) -> bool {
        let target = wide(name);
        // SAFETY: plain call with a valid, NUL-terminated target name.
        unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) != 0 }
    }
}

fn read_secret(data: &Path, name: &str) -> Option<String> {
    #[cfg(windows)]
    let s = {
        let _ = data;
        cred::get(name)
    };
    #[cfg(not(windows))]
    let s = std::fs::read_to_string(data.join(name)).ok();
    s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

fn delete_secret(data: &Path, name: &str) -> bool {
    #[cfg(windows)]
    {
        let _ = data;
        cred::delete(name)
    }
    #[cfg(not(windows))]
    std::fs::remove_file(data.join(name)).is_ok()
}

pub fn secret_get(data: &Path) -> Option<String> {
    read_secret(data, &secret_name(data))
}

pub fn secret_set(data: &Path, value: &str) -> Res<()> {
    let err = |e: std::io::Error| Msg::with("secret", json!({ "detail": e.to_string() }));
    #[cfg(windows)]
    {
        cred::set(&secret_name(data), value).map_err(err)
    }
    #[cfg(not(windows))]
    {
        use std::io::Write;
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        std::fs::create_dir_all(data).map_err(err)?;
        let path = data.join(secret_name(data));
        let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&path).map_err(err)?;
        // mode() only applies to new files: an existing one is narrowed too
        f.set_permissions(std::fs::Permissions::from_mode(0o600)).map_err(err)?;
        f.write_all(value.as_bytes()).map_err(err)
    }
}

pub fn secret_delete(data: &Path) {
    delete_secret(data, &secret_name(data));
}

/// Deletes the personal API key older versions stored. Only for the default library: the key
/// was global, and a test or portable copy must not remove the installed app's key.
/// True when a key was found and removed.
pub fn legacy_secret_delete(data: &Path) -> bool {
    if path_key(data) != path_key(&default_data_dir()) {
        return false;
    }
    let found = read_secret(data, LEGACY_SECRET).is_some();
    delete_secret(data, LEGACY_SECRET);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_links_open_in_the_browser() {
        assert_eq!(web_url("https://www.nexusmods.com/stateofdecay2/mods/1?tab=files").as_deref(), Some("https://www.nexusmods.com/stateofdecay2/mods/1?tab=files"));
        assert_eq!(web_url("HTTP://Example.com").as_deref(), Some("http://example.com/"));
        // what reaches the shell is the normalized, percent-encoded form
        assert_eq!(web_url("https://x.com/\"a\"/ç?q=<b>").as_deref(), Some("https://x.com/%22a%22/%C3%A7?q=%3Cb%3E"));
        for bad in [
            "",
            "file:///C:/Windows/System32/calc.exe",
            "C:\\Windows\\System32",
            "javascript:alert(1)",
            "steam://rungameid/1",
            "nxm://stateofdecay2/mods/1/files/2",
            "https://a b.com",
            "https://x.com/\n/y",
            "http://",
            "//example.com",
        ] {
            assert_eq!(web_url(bad), None, "{bad:?}");
        }
        assert!(matches!(open_url("file:///etc/passwd"), Err(m) if m.code == "bad_url"));
        assert!(matches!(open_folder(Path::new("relative/dir")), Err(m) if m.code == "folder_missing"));
    }

    #[test]
    fn app_pages_are_told_apart_from_the_web() {
        let u = |s: &str| url::Url::parse(s).unwrap();
        assert!(is_app_url(&u("http://tauri.localhost/index.html")) && is_app_url(&u("tauri://localhost/")));
        assert!(!is_app_url(&u("https://www.nexusmods.com/")) && !is_app_url(&u("http://localhost:8080/")) && !is_app_url(&u("tauri://evil/")));
    }

    #[test]
    fn appimage_children_get_the_host_environment() {
        let vars = [
            ("GTK_PATH", "/tmp/.mount_x/usr/lib/gtk-3.0"),
            ("XDG_DATA_DIRS", "/tmp/.mount_x/usr/share:/usr/local/share:/usr/share"),
            ("HOME", "/home/u"),
        ]
        .map(|(k, v)| (k.to_string(), v.to_string()));
        let got = appimage_env("/tmp/.mount_x", vars.into_iter());
        assert_eq!(got, [("GTK_PATH".to_string(), None), ("XDG_DATA_DIRS".to_string(), Some("/usr/local/share:/usr/share".to_string()))]);
        assert!(appimage_env("", [("A".to_string(), "x".to_string())].into_iter()).is_empty());
    }

    #[test]
    fn desktop_entry_exec_quoting() {
        assert_eq!(desktop_exec_arg("/opt/SoD2.AppImage").unwrap(), "\"/opt/SoD2.AppImage\"");
        assert_eq!(desktop_exec_arg("/a b/$x`y\"%").unwrap(), "\"/a b/\\\\$x\\\\`y\\\\\"%%\"");
        assert_eq!(desktop_exec_arg("/a\\b").unwrap(), "\"/a\\\\\\\\b\"");
        assert!(desktop_exec_arg("/a\nb").is_none());
    }

    #[test]
    fn secret_store_roundtrip() {
        // a non-default library: its own entry, and the legacy key of the real app is left alone
        let dir = tempfile::tempdir().unwrap();
        struct Cleanup<'a>(&'a Path);
        impl Drop for Cleanup<'_> {
            fn drop(&mut self) {
                secret_delete(self.0);
            }
        }
        let _c = Cleanup(dir.path());
        if cfg!(windows) {
            assert_ne!(secret_name(dir.path()), secret_name(&default_data_dir()));
        }
        assert_eq!(secret_get(dir.path()), None);
        secret_set(dir.path(), "refresh-1").unwrap();
        assert_eq!(secret_get(dir.path()).as_deref(), Some("refresh-1"));
        secret_set(dir.path(), "refresh-2").unwrap();
        assert_eq!(secret_get(dir.path()).as_deref(), Some("refresh-2"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(dir.path().join(secret_name(dir.path()))).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        assert!(!legacy_secret_delete(dir.path()));
        secret_delete(dir.path());
        assert_eq!(secret_get(dir.path()), None);
    }

    #[test]
    fn steam_library_paths() {
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"/home/u/Games\"\n\t}\n}";
        let p = super::vdf_paths(vdf);
        assert_eq!(p, [std::path::PathBuf::from(r"C:\Program Files (x86)\Steam"), std::path::PathBuf::from("/home/u/Games")]);
    }
}
