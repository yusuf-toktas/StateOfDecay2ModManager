//! Operating system specifics: folders, opening links, the nxm:// handler and the
//! secret store for the Nexus API key.

use crate::store::{Msg, Res};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const STEAM_APPID: &str = "495420";
pub const PLATFORM: &str = if cfg!(windows) { "windows" } else { "linux" };

pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("SOD2MM_DATA") {
        return PathBuf::from(dir); // separate library (testing, portable use)
    }
    let base = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir);
    base.join(if cfg!(windows) { "SoD2ModManager" } else { "sod2-mod-manager" })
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

/// Opens a folder, web link or steam:// link with the system's default handler.
pub fn open(target: &str) -> Res<()> {
    let mut c = Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" });
    c.arg(target);
    c.spawn().map(|_| ()).map_err(|e| Msg::with("internal", json!({ "detail": e.to_string() })))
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
        return open(&format!("steam://rungameid/{STEAM_APPID}"));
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
        let exe = exe_path().to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"");
        let entry = format!(
            "[Desktop Entry]\nType=Application\nName=SoD2 Mod Manager\nExec=\"{exe}\" %u\nNoDisplay=true\nMimeType=x-scheme-handler/nxm;\n"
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
    let _ = Command::new("gtk-launch").arg(prev).arg(url).spawn();
}

// ---------------------------------------------------------------- secret store

/// Where the API key is kept: Windows Credential Manager, or a file only the user can read.
pub const KEY_STORE: &str = if cfg!(windows) { "credman" } else { "file" };

#[cfg(windows)]
mod cred {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::Security::Credentials::*;
    const TARGET: &str = "SoD2ModManager/nexus-api-key";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    pub fn set(secret: &str) -> std::io::Result<()> {
        let (mut target, mut user) = (wide(TARGET), wide("nexus"));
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

    pub fn get() -> Option<String> {
        let target = wide(TARGET);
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

    pub fn delete() {
        let target = wide(TARGET);
        // SAFETY: plain call with a valid, NUL-terminated target name.
        unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) };
    }
}

pub fn secret_get(data: &Path) -> Option<String> {
    #[cfg(windows)]
    {
        let _ = data;
        cred::get()
    }
    #[cfg(not(windows))]
    std::fs::read_to_string(data.join("nexus.key")).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub fn secret_set(data: &Path, value: &str) -> Res<()> {
    let err = |e: std::io::Error| Msg::with("secret", json!({ "detail": e.to_string() }));
    #[cfg(windows)]
    {
        let _ = data;
        cred::set(value).map_err(err)
    }
    #[cfg(not(windows))]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        std::fs::create_dir_all(data).map_err(err)?;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(data.join("nexus.key"))
            .map_err(err)?;
        f.write_all(value.as_bytes()).map_err(err)
    }
}

pub fn secret_delete(data: &Path) {
    #[cfg(windows)]
    {
        let _ = data;
        cred::delete();
    }
    #[cfg(not(windows))]
    let _ = std::fs::remove_file(data.join("nexus.key"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn steam_library_paths() {
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"/home/u/Games\"\n\t}\n}";
        let p = super::vdf_paths(vdf);
        assert_eq!(p, [std::path::PathBuf::from(r"C:\Program Files (x86)\Steam"), std::path::PathBuf::from("/home/u/Games")]);
    }
}
