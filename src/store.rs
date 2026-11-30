//! Mod library, profiles and deployment into the game's Saved folder.
//!
//! Mods live in the manager's library; the enabled ones of the active profile are
//! hardlinked (or copied) into Saved in load order:
//!   .pak   -> Saved/Paks/NNN-name_P.pak                (NNN = position; UE4: the larger name wins)
//!   cooked -> Saved/Cooked/WindowsNoEditor/<game path> (the later mod wins)
//! Files the manager didn't place are never deleted; overwritten ones are backed up first.

use crate::{archive, nexus, oauth, pak, platform};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

pub const COOKED_EXT: [&str; 9] = ["uasset", "uexp", "ubulk", "umap", "uptnl", "ufont", "bnk", "wem", "locres"];
pub const ARCHIVES: [&str; 4] = ["zip", "7z", "rar", "pak"];

/// A user-facing message: `code` is translated by the UI (`err.<code>`, `warn.<code>` …).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Msg {
    pub code: String,
    #[serde(default)]
    pub args: Value,
}

impl Msg {
    pub fn new(code: &str) -> Msg {
        Msg { code: code.into(), args: json!({}) }
    }
    pub fn with(code: &str, args: Value) -> Msg {
        Msg { code: code.into(), args }
    }
}

impl From<std::io::Error> for Msg {
    fn from(e: std::io::Error) -> Msg {
        Msg::with("internal", json!({ "detail": e.to_string() }))
    }
}

pub type Res<T> = Result<T, Msg>;
pub type Shared = Arc<Mutex<Store>>;

pub fn lock(s: &Shared) -> MutexGuard<'_, Store> {
    s.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Mod {
    pub id: String,
    pub name: String,
    pub source: String,
    pub installed_at: f64,
    pub version: String,
    pub nexus_id: Option<u64>,
    pub file_id: Option<u64>,
    pub paks: Vec<String>,
    pub cooked: Vec<String>,
    pub disabled_files: Vec<String>,
    pub skipped: Vec<String>,
    pub warnings: Vec<Msg>,
    pub info: Option<Value>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub order: Vec<String>,
    pub enabled: Vec<String>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Db {
    mods: BTreeMap<String, Mod>,
    profiles: BTreeMap<String, Profile>,
    active: String,
}

impl Db {
    /// Every profile lists every mod exactly once; there is always an active profile.
    fn normalize(&mut self) {
        if self.profiles.is_empty() {
            self.profiles.insert("Default".into(), Profile::default());
        }
        if !self.profiles.contains_key(&self.active) {
            self.active = self.profiles.keys().next().unwrap().clone();
        }
        for p in self.profiles.values_mut() {
            let mut seen = HashSet::new();
            p.order.retain(|id| self.mods.contains_key(id) && seen.insert(id.clone()));
            p.order.extend(self.mods.keys().filter(|id| !seen.contains(*id)).cloned());
            p.enabled.retain(|id| self.mods.contains_key(id));
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub saved_dir: String,
    pub game_dir: String,
    pub nxm: bool,
    pub nxm_prev: String,
    pub lang: String,
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            saved_dir: platform::default_saved(),
            game_dir: platform::default_game(),
            nxm: false,
            nxm_prev: String::new(),
            lang: "auto".into(),
            theme: "system".into(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct DeployRec {
    path: String,
    src: String,
    stamp: [u64; 2],
    src_stamp: [u64; 2],
}

#[derive(Clone, Serialize)]
pub struct Task {
    pub id: String,
    pub label: Msg,
    pub progress: u8,
    pub state: &'static str, // running | done | error
    pub error: Option<Msg>,
    #[serde(skip)]
    pub ended: f64,
}

#[derive(Default)]
pub struct Hint {
    pub nexus_id: Option<u64>,
    pub file_id: Option<u64>,
    pub version: Option<String>,
}

pub fn now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

fn stamp_of(p: &Path) -> Option<[u64; 2]> {
    let m = fs::metadata(p).ok()?;
    let t = m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos() as u64;
    Some([m.len(), t])
}

fn file_name(p: &str) -> String {
    p.rsplit(['/', '\\']).next().unwrap_or(p).to_string()
}

/// A file name from the network made safe to create in a folder: no separators, no ':'
/// (drive-relative paths, NTFS streams), no "." / "..", no Windows device names.
fn safe_file_name(name: &str, fallback: &str) -> String {
    let clean: String = file_name(name)
        .chars()
        .map(|c| if c.is_alphanumeric() || " ._-()[]+".contains(c) { c } else { '_' })
        .collect();
    let clean = clean.trim_matches(|c| c == '.' || c == ' ');
    if clean.is_empty() {
        return fallback.to_string();
    }
    let stem = clean.split('.').next().unwrap_or("").to_ascii_uppercase();
    let device = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
        || ((stem.starts_with("COM") || stem.starts_with("LPT")) && stem.len() == 4 && stem.as_bytes()[3].is_ascii_digit());
    if device {
        format!("_{clean}")
    } else {
        clean.to_string()
    }
}

fn ext_of(p: &str) -> String {
    let n = file_name(p);
    n.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default()
}

/// UTC "YYYYMMDD-HHMMSS" without a date crate (civil-from-days).
fn timestamp() -> String {
    let s = now() as i64;
    let (days, rem) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}{m:02}{d:02}-{:02}{:02}{:02}", rem / 3600, rem % 3600 / 60, rem % 60)
}

fn read_json<T: serde::de::DeserializeOwned + Default>(path: &Path) -> T {
    let Ok(text) = fs::read_to_string(path) else { return T::default() };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        // keep a broken file for recovery instead of overwriting it
        let _ = fs::rename(path, path.with_extension(format!("bad-{}", now() as u64)));
        T::default()
    })
}

fn write_json(path: &Path, value: &impl Serialize) -> Res<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(value).map_err(|e| Msg::with("internal", json!({ "detail": e.to_string() })))?)?;
    fs::rename(&tmp, path)?; // atomic: a crash never leaves a half-written file
    Ok(())
}

/// Every regular file under `dir` (symlinks skipped), sorted.
fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            match e.file_type() {
                Ok(t) if t.is_dir() => stack.push(e.path()),
                Ok(t) if t.is_file() => out.push(e.path()),
                _ => {}
            }
        }
    }
    out.sort();
    out
}

fn rel_slash(p: &Path, base: &Path) -> String {
    p.strip_prefix(base).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

/// "Short Night-105-1-0-1600000000.zip" -> ("Short Night", Some(105), "1.0")  (Nexus download names)
pub fn parse_nexus_filename(filename: &str) -> (String, Option<u64>, String) {
    let stem = match filename.rsplit_once('.') {
        Some((s, _)) => s,
        None => filename,
    };
    let mut base = stem;
    if let Some((head, n)) = stem.strip_suffix(')').and_then(|s| s.rsplit_once('(')) {
        if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) {
            base = head.trim_end(); // "name (1).zip" = the same file downloaded twice
        }
    }
    let parts: Vec<&str> = base.split('-').collect();
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let n = parts.len();
    if n >= 3 && digits(parts[n - 1]) && (9..=11).contains(&parts[n - 1].len()) {
        // strict pass: numeric version (Name-140-1-0-2-ts); then any version (Name-88-UpdateV26-ts)
        for strict in [true, false] {
            for k in 1..n - 1 {
                let ver = &parts[k + 1..n - 1];
                if digits(parts[k]) && (!strict || (!ver.is_empty() && ver.iter().all(|v| digits(v)))) {
                    return (parts[..k].join("-").trim().to_string(), parts[k].parse().ok(), ver.join("."));
                }
            }
        }
    }
    (stem.to_string(), None, String::new())
}

/// Library pak name -> name in Saved/Paks. '_' is dropped: UE4 reads "_<n>_P" as a patch
/// number and would raise the priority behind our back.
pub fn deploy_name(pos: usize, pak_name: &str) -> String {
    let mut stem = &pak_name[..pak_name.len().saturating_sub(4)];
    if stem.ends_with("_P") || stem.ends_with("_p") {
        stem = &stem[..stem.len() - 2];
    }
    let (mut out, mut replaced) = (String::new(), false);
    for c in stem.chars() {
        if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
            out.push(c);
            replaced = false;
        } else if !replaced {
            out.push('-');
            replaced = true;
        }
    }
    let clean = out.trim_matches(|c| c == '-' || c == '.');
    format!("{pos:03}-{}_P.pak", if clean.is_empty() { "mod" } else { clean })
}

/// UE4's read order for a pak in Saved/Paks (FPakPlatformFile::Mount): base 1, a "_P.pak"
/// adds 100 x (patch number + 1); ties mount Z->A and the first mounted wins. Larger wins.
pub fn ue_priority(name: &str) -> (u64, String) {
    let mut order = 1;
    let is_patch = name.len() >= 6 && name.get(name.len() - 6..).is_some_and(|s| s.eq_ignore_ascii_case("_p.pak"));
    if is_patch {
        let end = name.len() - 6;
        // UE starts its backward search one character before the '_', so that one is skipped
        let start = name[..end].char_indices().rev().find(|&(i, c)| c == '_' && i + 1 < end).map(|(i, _)| i);
        let num = start.map(|s| &name[s + 1..end]).unwrap_or("");
        let chunk = match num.parse::<u64>() {
            Ok(n) if n >= 1 && num.bytes().all(|b| b.is_ascii_digit()) => n + 1,
            _ => 1,
        };
        order += 100 * chunk;
    }
    (order, name.to_lowercase())
}

/// True when both versions are known and differ (Nexus page vs installed file).
pub fn has_update(m: &Mod) -> bool {
    fn norm(v: &str) -> String {
        let mut s = String::new();
        for c in v.to_lowercase().chars() {
            if c.is_whitespace() || "._-".contains(c) {
                if !s.ends_with('.') {
                    s.push('.');
                }
            } else {
                s.push(c);
            }
        }
        s.trim_matches(|c| c == '.' || c == 'v').to_string()
    }
    let nexus = norm(m.info.as_ref().and_then(|i| i["version"].as_str()).unwrap_or(""));
    let mine = norm(&m.version);
    !nexus.is_empty() && !mine.is_empty() && nexus != mine
}

/// Candidate sharing the longest trailing run of path components; None when tied.
fn best_suffix<'a>(candidates: impl Iterator<Item = &'a String>, parts: &[&str]) -> Option<String> {
    let want: Vec<String> = parts.iter().rev().map(|p| p.to_lowercase()).collect();
    let mut scored: Vec<(usize, &String)> = candidates
        .map(|c| {
            let have: Vec<String> = c.to_lowercase().split('/').rev().map(String::from).collect();
            (have.iter().zip(&want).take_while(|(a, b)| a == b).count(), c)
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    match scored.as_slice() {
        [] => None,
        [a, b, ..] if a.0 == b.0 => None,
        [a, ..] => Some(a.1.clone()),
    }
}

/// File list of the game's own paks, to put loose cooked files where the game expects them.
struct GameIndex {
    files: HashMap<String, Vec<String>>,    // file name -> full paths
    dirs: HashMap<String, HashSet<String>>, // last folder name -> folder paths
}

impl GameIndex {
    fn new(game_dir: &str) -> GameIndex {
        let mut gi = GameIndex { files: HashMap::new(), dirs: HashMap::new() };
        if game_dir.is_empty() {
            return gi;
        }
        let paks = Path::new(game_dir).join("StateOfDecay2").join("Content").join("Paks");
        for p in walk(&paks).into_iter().filter(|p| ext_of(&p.to_string_lossy()) == "pak") {
            for f in pak::list_files(&p).unwrap_or_default() {
                let (d, b) = f.rsplit_once('/').unwrap_or(("", &f));
                gi.files.entry(b.to_lowercase()).or_default().push(f.clone());
                let last = d.rsplit('/').next().unwrap_or(d).to_lowercase();
                gi.dirs.entry(last).or_default().insert(d.to_string());
            }
        }
        gi
    }

    fn locate(&self, parts: &[&str]) -> Option<String> {
        let name = parts.last()?.to_lowercase();
        if let Some(hit) = self.files.get(&name).and_then(|c| best_suffix(c.iter(), parts)) {
            return Some(hit);
        }
        if parts.len() > 1 {
            // a new file in a folder the game already has
            let dir = parts[parts.len() - 2].to_lowercase();
            let d = self.dirs.get(&dir).and_then(|c| best_suffix(c.iter(), &parts[..parts.len() - 1]))?;
            return Some(format!("{d}/{}", parts[parts.len() - 1]));
        }
        None
    }
}

pub struct Store {
    pub data: PathBuf,
    lib: PathBuf,
    pub settings: Settings,
    db: Db,
    deployed: BTreeMap<String, DeployRec>,
    pub tasks: Vec<Task>,
    pub rev: u64,
    pub nexus_user: Option<Value>,
    pub session: Option<oauth::Session>,
    /// One-time message for the UI (e.g. the sign-in expired).
    pub notice: Option<Msg>,
    pak_cache: HashMap<(PathBuf, [u64; 2]), Result<Vec<String>, String>>,
    game_index: Option<GameIndex>,
}

impl Store {
    pub fn open(data: PathBuf) -> Store {
        let lib = data.join("mods");
        let _ = fs::create_dir_all(&lib);
        let settings: Settings = read_json(&data.join("settings.json"));
        let mut db: Db = read_json(&data.join("mods.json"));
        db.normalize();
        let deployed = read_json(&data.join("deployed.json"));
        Store {
            data,
            lib,
            settings,
            db,
            deployed,
            tasks: Vec::new(),
            rev: 0,
            nexus_user: None,
            session: None,
            notice: None,
            pak_cache: HashMap::new(),
            game_index: None,
        }
    }

    fn saved(&self) -> PathBuf {
        PathBuf::from(&self.settings.saved_dir)
    }
    fn paks_dir(&self) -> PathBuf {
        self.saved().join("Paks")
    }
    fn cooked_dir(&self) -> PathBuf {
        self.saved().join("Cooked").join("WindowsNoEditor")
    }
    pub fn backup_dir(&self) -> PathBuf {
        self.data.join("backup")
    }
    /// Folder for the "open folder" buttons; true = ours, may be created.
    pub fn folder(&self, which: &str) -> Option<(PathBuf, bool)> {
        Some(match which {
            "paks" => (self.paks_dir(), true),
            "cooked" => (self.cooked_dir(), true),
            "library" => (self.lib.clone(), true),
            "backup" => (self.backup_dir(), true),
            "saved" => (self.saved(), false),
            "game" if !self.settings.game_dir.is_empty() => (PathBuf::from(&self.settings.game_dir), false),
            _ => return None,
        })
    }
    fn prof(&self) -> &Profile {
        &self.db.profiles[&self.db.active]
    }
    fn prof_mut(&mut self) -> &mut Profile {
        self.db.profiles.get_mut(&self.db.active).unwrap()
    }

    pub fn save(&mut self) -> Res<()> {
        write_json(&self.data.join("settings.json"), &self.settings)?;
        write_json(&self.data.join("mods.json"), &self.db)?;
        self.rev += 1;
        Ok(())
    }

    fn get(&self, id: &str) -> Res<&Mod> {
        self.db.mods.get(id).ok_or_else(|| Msg::new("not_found"))
    }

    fn new_id(&self) -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(1);
        loop {
            let t = (now() * 1e9) as u64 ^ N.fetch_add(1, Ordering::Relaxed).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let id = format!("{:08x}", t & 0xffff_ffff);
            if !self.db.mods.contains_key(&id) {
                return id;
            }
        }
    }

    // ---- deployment

    pub fn deploy(&mut self, purge: bool) -> Res<Value> {
        let mut want: BTreeMap<String, (PathBuf, PathBuf)> = BTreeMap::new();
        if !purge {
            let p = self.prof().clone();
            let enabled: HashSet<&String> = p.enabled.iter().collect();
            for (i, id) in p.order.iter().enumerate() {
                let Some(m) = self.db.mods.get(id).filter(|_| enabled.contains(id)) else { continue };
                let off: HashSet<&String> = m.disabled_files.iter().collect();
                for name in m.paks.iter().filter(|n| !off.contains(n)) {
                    let mut t = self.paks_dir().join(deploy_name(i + 1, name));
                    while want.contains_key(&platform::path_key(&t)) {
                        let n = t.file_name().unwrap().to_string_lossy().replace("_P.pak", "-x_P.pak");
                        t = t.with_file_name(n);
                    }
                    want.insert(platform::path_key(&t), (t, self.lib.join(id).join("paks").join(name)));
                }
                for rel in m.cooked.iter().filter(|r| !off.contains(r)) {
                    let t = self.cooked_dir().join(rel);
                    want.insert(platform::path_key(&t), (t, self.lib.join(id).join("cooked").join(rel))); // later mod wins
                }
            }
        }
        let (mut errors, mut backups) = (Vec::new(), 0u32);
        for (key, rec) in self.deployed.clone() {
            let path = PathBuf::from(&rec.path);
            let ours = stamp_of(&path) == Some(rec.stamp);
            let current = want
                .get(&key)
                .is_some_and(|(_, src)| src.to_string_lossy() == rec.src && stamp_of(src) == Some(rec.src_stamp));
            if ours && current {
                want.remove(&key); // already in place
                continue;
            }
            let r = if ours {
                fs::remove_file(&path).map(|_| self.prune(path.parent()))
            } else if path.symlink_metadata().is_ok() {
                self.backup(&path).map(|_| backups += 1) // changed by hand: keep a copy, never delete
            } else {
                Ok(())
            };
            match r {
                Ok(()) => {
                    self.deployed.remove(&key);
                }
                Err(e) => errors.push(format!("{}: {e}", file_name(&rec.path))),
            }
        }
        for (key, (target, src)) in want {
            let placed = (|| -> std::io::Result<()> {
                fs::create_dir_all(target.parent().unwrap())?;
                if target.symlink_metadata().is_ok() {
                    self.backup(&target)?; // somebody else's file: back it up before overwriting
                    backups += 1;
                }
                if fs::hard_link(&src, &target).is_err() {
                    fs::copy(&src, &target)?;
                }
                Ok(())
            })();
            match placed {
                Ok(()) => {
                    let rec = DeployRec {
                        path: target.to_string_lossy().into_owned(),
                        src: src.to_string_lossy().into_owned(),
                        stamp: stamp_of(&target).unwrap_or_default(),
                        src_stamp: stamp_of(&src).unwrap_or_default(),
                    };
                    self.deployed.insert(key, rec);
                }
                Err(e) => errors.push(format!("{}: {e}", file_name(&target.to_string_lossy()))),
            }
        }
        write_json(&self.data.join("deployed.json"), &self.deployed)?;
        self.rev += 1;
        if !errors.is_empty() {
            errors.truncate(4);
            return Err(Msg::with("deploy_partial", json!({ "detail": errors.join("; ") })));
        }
        Ok(json!({ "backups": backups }))
    }

    fn backup(&self, path: &Path) -> std::io::Result<()> {
        let rel = path.strip_prefix(self.saved()).map(Path::to_path_buf).unwrap_or_else(|_| path.file_name().unwrap_or_default().into());
        let dest = self.backup_dir().join(timestamp()).join(rel);
        fs::create_dir_all(dest.parent().unwrap())?;
        if fs::rename(path, &dest).is_err() {
            fs::copy(path, &dest)?;
            fs::remove_file(path)?;
        }
        Ok(())
    }

    /// Removes folders emptied by undeploying, up to (not including) Paks / Cooked / Saved.
    fn prune(&self, mut dir: Option<&Path>) {
        let stop: HashSet<String> = [self.cooked_dir(), self.paks_dir(), self.saved()].iter().map(|p| platform::path_key(p)).collect();
        while let Some(d) = dir {
            if stop.contains(&platform::path_key(d)) || fs::remove_dir(d).is_err() {
                return;
            }
            dir = d.parent();
        }
    }

    // ---- installing

    /// Archive path -> (path under Cooked/WindowsNoEditor, guessed?).
    fn place_cooked(&mut self, rel: &str) -> (String, bool) {
        let parts: Vec<&str> = rel.split('/').filter(|p| !p.is_empty()).collect();
        let low: Vec<String> = parts.iter().map(|p| p.to_lowercase()).collect();
        if let Some(i) = low.iter().rposition(|p| p == "windowsnoeditor") {
            return (parts[i + 1..].join("/"), false);
        }
        for i in 0..low.len().saturating_sub(1) {
            if (low[i] == "stateofdecay2" || low[i] == "engine") && (low[i + 1] == "content" || low[i + 1] == "plugins") {
                return (parts[i..].join("/"), false);
            }
        }
        if let Some(i) = low.iter().position(|p| p == "content") {
            return (format!("StateOfDecay2/{}", parts[i..].join("/")), false);
        }
        if self.game_index.is_none() {
            self.game_index = Some(GameIndex::new(&self.settings.game_dir));
        }
        match self.game_index.as_ref().and_then(|g| g.locate(&parts)) {
            Some(hit) => (hit, false),
            None => (format!("StateOfDecay2/Content/{}", parts.join("/")), true),
        }
    }

    /// Copies the files into <id>.new, then swaps it in for the old folder (no half installs).
    fn store_files(&self, id: &str, paks: &BTreeMap<String, PathBuf>, cooked: &BTreeMap<String, PathBuf>) -> Res<()> {
        let (new, cur, old) = (self.lib.join(format!("{id}.new")), self.lib.join(id), self.lib.join(format!("{id}.old")));
        let _ = fs::remove_dir_all(&new);
        for (sub, files) in [("paks", paks), ("cooked", cooked)] {
            for (key, src) in files {
                let dst = new.join(sub).join(key);
                fs::create_dir_all(dst.parent().unwrap())?;
                fs::copy(src, &dst)?;
            }
        }
        if cur.exists() {
            let _ = fs::remove_dir_all(&old);
            fs::rename(&cur, &old)?;
        }
        fs::rename(&new, &cur)?;
        let _ = fs::remove_dir_all(&old);
        Ok(())
    }

    fn add_to_profiles(&mut self, id: &str) {
        let active = self.db.active.clone();
        for (name, p) in self.db.profiles.iter_mut() {
            p.order.push(id.to_string());
            if *name == active {
                p.enabled.push(id.to_string()); // other profiles get the mod disabled
            }
        }
    }

    pub fn unmanaged(&self) -> (Vec<PathBuf>, Vec<PathBuf>) {
        let mine = |p: &PathBuf| self.deployed.contains_key(&platform::path_key(p));
        let paks = walk(&self.paks_dir()).into_iter().filter(|p| ext_of(&p.to_string_lossy()) == "pak" && !mine(p)).collect();
        let cooked = walk(&self.cooked_dir()).into_iter().filter(|p| !mine(p)).collect();
        (paks, cooked)
    }

    pub fn import_unmanaged(&mut self) -> Res<Value> {
        let (mut paks, cooked) = self.unmanaged();
        paks.sort_by_key(|p| ue_priority(&p.file_name().unwrap_or_default().to_string_lossy()));
        let mut groups: Vec<(String, String, BTreeMap<String, PathBuf>, BTreeMap<String, PathBuf>)> = paks
            .iter()
            .map(|p| {
                let n = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
                let stem = n.strip_suffix(".pak").or_else(|| n.strip_suffix(".PAK")).unwrap_or(&n).to_string();
                (stem, n.clone(), BTreeMap::from([(n, p.clone())]), BTreeMap::new())
            })
            .collect();
        if !cooked.is_empty() {
            let cd = self.cooked_dir();
            let files = cooked.iter().map(|p| (rel_slash(p, &cd), p.clone())).collect();
            groups.push(("Manual cooked files".into(), String::new(), BTreeMap::new(), files));
        }
        let count = groups.len();
        for (name, source, paks, cooked) in groups {
            let id = self.new_id();
            self.store_files(&id, &paks, &cooked)?;
            for src in paks.values().chain(cooked.values()) {
                let _ = fs::remove_file(src); // if this fails, deploy() backs the file up before placing ours
            }
            let m = Mod {
                id: id.clone(),
                name,
                source,
                installed_at: now(),
                paks: paks.keys().cloned().collect(),
                cooked: cooked.keys().cloned().collect(),
                ..Mod::default()
            };
            self.db.mods.insert(id.clone(), m);
            self.add_to_profiles(&id);
        }
        self.save()?;
        let mut r = self.deploy(false)?;
        r["imported"] = json!(count);
        Ok(r)
    }

    // ---- editing

    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Res<Value> {
        self.get(id)?;
        let p = self.prof_mut();
        p.enabled.retain(|x| x != id);
        if enabled {
            p.enabled.push(id.to_string());
        }
        self.save()?;
        self.deploy(false)
    }

    pub fn set_order(&mut self, order: Vec<String>) -> Res<Value> {
        let mut a = order.clone();
        let mut b = self.prof().order.clone();
        a.sort();
        b.sort();
        if a != b {
            return Err(Msg::new("order_changed"));
        }
        self.prof_mut().order = order;
        self.save()?;
        self.deploy(false)
    }

    pub fn set_file(&mut self, id: &str, name: &str, enabled: bool) -> Res<Value> {
        let m = self.db.mods.get_mut(id).ok_or_else(|| Msg::new("not_found"))?;
        if !m.paks.iter().chain(&m.cooked).any(|f| f == name) {
            return Err(Msg::new("file_not_found"));
        }
        m.disabled_files.retain(|f| f != name);
        if !enabled {
            m.disabled_files.push(name.to_string());
        }
        self.save()?;
        self.deploy(false)
    }

    pub fn remove(&mut self, id: &str) -> Res<Value> {
        self.get(id)?;
        self.db.mods.remove(id);
        for p in self.db.profiles.values_mut() {
            p.order.retain(|x| x != id);
            p.enabled.retain(|x| x != id);
        }
        self.save()?;
        let r = self.deploy(false);
        let _ = fs::remove_dir_all(self.lib.join(id));
        r
    }

    // ---- profiles

    pub fn profile_create(&mut self, name: &str) -> Res<Value> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Msg::new("profile_name"));
        }
        if self.db.profiles.contains_key(name) {
            return Err(Msg::new("profile_exists"));
        }
        let copy = self.prof().clone(); // starts as a copy of the current profile
        self.db.profiles.insert(name.to_string(), copy);
        self.db.active = name.to_string();
        self.save()?;
        Ok(json!({}))
    }

    pub fn profile_switch(&mut self, name: &str) -> Res<Value> {
        if !self.db.profiles.contains_key(name) {
            return Err(Msg::new("not_found"));
        }
        self.db.active = name.to_string();
        self.save()?;
        self.deploy(false)
    }

    pub fn profile_rename(&mut self, from: &str, to: &str) -> Res<Value> {
        let to = to.trim();
        if to.is_empty() {
            return Err(Msg::new("profile_name"));
        }
        if self.db.profiles.contains_key(to) {
            return Err(Msg::new("profile_exists"));
        }
        let p = self.db.profiles.remove(from).ok_or_else(|| Msg::new("not_found"))?;
        self.db.profiles.insert(to.to_string(), p);
        if self.db.active == from {
            self.db.active = to.to_string();
        }
        self.save()?;
        Ok(json!({}))
    }

    pub fn profile_delete(&mut self, name: &str) -> Res<Value> {
        if self.db.profiles.len() < 2 {
            return Err(Msg::new("profile_last"));
        }
        self.db.profiles.remove(name).ok_or_else(|| Msg::new("not_found"))?;
        if self.db.active == name {
            self.db.active = self.db.profiles.keys().next().unwrap().clone();
        }
        self.save()?;
        self.deploy(false)
    }

    // ---- information

    fn pak_list(&mut self, path: &Path) -> Result<Vec<String>, String> {
        let Some(st) = stamp_of(path) else { return Err("file missing".into()) };
        self.pak_cache.entry((path.to_path_buf(), st)).or_insert_with(|| pak::list_files(path)).clone()
    }

    /// Assets changed by more than one enabled mod, and which one wins.
    pub fn conflicts(&mut self) -> Vec<Value> {
        // asset without extension (lowercase) -> owner -> (cooked?, priority, display path)
        let mut owners: BTreeMap<String, BTreeMap<String, (bool, (u64, String), String)>> = BTreeMap::new();
        let mut add = |asset: &str, owner: &str, cooked: bool, prio: (u64, String)| {
            let base = asset.rsplit_once('.').map_or(asset, |(b, _)| b);
            owners.entry(base.to_lowercase()).or_default().insert(owner.to_string(), (cooked, prio, base.to_string()));
        };
        let p = self.prof().clone();
        let enabled: HashSet<&String> = p.enabled.iter().collect();
        for (i, id) in p.order.iter().enumerate().filter(|(_, id)| enabled.contains(id)) {
            let Some(m) = self.db.mods.get(id).cloned() else { continue };
            for name in m.paks.iter().filter(|n| !m.disabled_files.contains(n)) {
                let prio = ue_priority(&deploy_name(i + 1, name));
                for f in self.pak_list(&self.lib.join(id).join("paks").join(name)).unwrap_or_default() {
                    add(&f, id, false, prio.clone());
                }
            }
            for rel in m.cooked.iter().filter(|r| !m.disabled_files.contains(r)) {
                add(rel, id, true, (i as u64 + 1, String::new()));
            }
        }
        for path in self.unmanaged().0 {
            let n = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            for f in self.pak_list(&path).unwrap_or_default() {
                add(&f, &format!("ext:{n}"), false, ue_priority(&n));
            }
        }
        owners
            .into_values()
            .filter(|who| who.len() > 1)
            .map(|who| {
                // shortcut: loose cooked files are assumed to beat paks (that's how cooked mods override the game's paks); not verified in-engine
                let winner = who.iter().max_by(|a, b| (a.1 .0, &a.1 .1).cmp(&(b.1 .0, &b.1 .1))).unwrap().0.clone();
                let asset = who.values().next().unwrap().2.clone();
                json!({ "asset": asset, "mods": who.keys().collect::<Vec<_>>(), "winner": winner })
            })
            .collect()
    }

    pub fn files(&mut self, id: &str) -> Res<Value> {
        let m = self.get(id)?.clone();
        let pos = self.prof().order.iter().position(|x| x == id).unwrap_or(0) + 1;
        let paks: Vec<Value> = m
            .paks
            .iter()
            .map(|name| {
                let r = self.pak_list(&self.lib.join(id).join("paks").join(name));
                json!({
                    "name": name,
                    "enabled": !m.disabled_files.contains(name),
                    "deployed_as": deploy_name(pos, name),
                    "files": r.clone().unwrap_or_default().into_iter().take(3000).collect::<Vec<_>>(),
                    "error": r.err().unwrap_or_default(),
                })
            })
            .collect();
        let cooked: Vec<Value> = m.cooked.iter().map(|c| json!({ "name": c, "enabled": !m.disabled_files.contains(c) })).collect();
        Ok(json!({ "paks": paks, "cooked": cooked, "skipped": m.skipped }))
    }

    pub fn state(&mut self) -> Value {
        let conflicts = self.conflicts();
        let mut score: HashMap<String, (u32, u32)> = HashMap::new();
        for c in &conflicts {
            let w = c["winner"].as_str().unwrap_or("");
            for o in c["mods"].as_array().into_iter().flatten().filter_map(|o| o.as_str()) {
                let e = score.entry(o.to_string()).or_default();
                if o == w {
                    e.0 += 1
                } else {
                    e.1 += 1
                }
            }
        }
        let (paks, cooked) = self.unmanaged();
        let t = now();
        self.tasks.retain(|k| k.state == "running" || t - k.ended < 120.0);
        let p = self.prof();
        let mods: Vec<Value> = p
            .order
            .iter()
            .enumerate()
            .filter_map(|(i, id)| {
                let m = self.db.mods.get(id)?;
                let (w, l) = score.get(id).copied().unwrap_or_default();
                let mut v = serde_json::to_value(m).ok()?;
                v["enabled"] = json!(p.enabled.contains(id));
                v["pos"] = json!(i + 1);
                v["wins"] = json!(w);
                v["loses"] = json!(l);
                v["update"] = json!(has_update(m));
                Some(v)
            })
            .collect();
        let s = &self.settings;
        json!({
            "version": nexus::VERSION,
            "rev": self.rev,
            "mods": mods,
            "conflicts": conflicts,
            "tasks": self.tasks,
            "profiles": self.db.profiles.keys().collect::<Vec<_>>(),
            "active": self.db.active,
            "unmanaged": {
                "paks": paks.iter().map(|p| p.file_name().unwrap_or_default().to_string_lossy()).collect::<Vec<_>>(),
                "cooked": cooked.len(),
            },
            "settings": {
                "saved_dir": s.saved_dir, "game_dir": s.game_dir, "nxm": s.nxm, "lang": s.lang, "theme": s.theme,
                "saved_ok": self.saved().is_dir(),
                "game_ok": !s.game_dir.is_empty() && Path::new(&s.game_dir).join("StateOfDecay2").is_dir(),
                "connected": self.session.is_some(), "user": self.nexus_user,
                "login": oauth::busy(), "oauth_ready": oauth::configured(), "manage_url": oauth::MANAGE_URL,
                "key_store": platform::KEY_STORE, "platform": platform::PLATFORM,
            },
            "notice": self.notice.take(),
        })
    }

    pub fn update_settings(&mut self, patch: &Value) -> Res<Value> {
        let lang_ok = |v: &str| v.len() <= 16 && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if patch["lang"].as_str().is_some_and(|v| !lang_ok(v)) || patch["theme"].as_str().is_some_and(|v| !["system", "light", "dark"].contains(&v)) {
            return Err(Msg::new("bad_setting"));
        }
        if let Some(g) = patch["game_dir"].as_str() {
            let g = g.trim();
            if !g.is_empty() && !Path::new(g).join("StateOfDecay2").is_dir() {
                return Err(Msg::new("game_dir"));
            }
            self.settings.game_dir = g.to_string();
            self.game_index = None;
        }
        if let Some(v) = patch["lang"].as_str() {
            self.settings.lang = v.to_string();
        }
        if let Some(v) = patch["theme"].as_str() {
            self.settings.theme = v.to_string();
        }
        if let Some(on) = patch["nxm"].as_bool() {
            platform::set_nxm(on, &mut self.settings.nxm_prev)?;
            self.settings.nxm = on;
        }
        let mut moved = false;
        if let Some(d) = patch["saved_dir"].as_str() {
            let d = d.trim();
            if platform::path_key(Path::new(d)) != platform::path_key(&self.saved()) {
                if !Path::new(d).is_dir() {
                    return Err(Msg::with("folder_missing", json!({ "path": d })));
                }
                self.settings.saved_dir = d.to_string();
                moved = true;
            }
        }
        self.save()?;
        // files deployed to the old Saved folder are removed and placed in the new one
        if moved {
            self.deploy(false)
        } else {
            Ok(json!({}))
        }
    }

    pub fn set_info(&mut self, nodes: &HashMap<u64, Value>) -> Res<()> {
        for m in self.db.mods.values_mut() {
            if let Some(n) = m.nexus_id.and_then(|id| nodes.get(&id)) {
                let mut info = n.clone();
                info["fetched_at"] = json!(now());
                m.info = Some(info);
            }
        }
        self.save()
    }

    pub fn nexus_ids(&self, ids: Option<&[String]>) -> Vec<u64> {
        let mut v: Vec<u64> = self
            .db
            .mods
            .values()
            .filter(|m| ids.is_none_or(|ids| ids.contains(&m.id)))
            .filter_map(|m| m.nexus_id)
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Mods whose Nexus info is missing or older than six hours.
    pub fn stale_ids(&self) -> Vec<String> {
        let t = now();
        self.db
            .mods
            .values()
            .filter(|m| m.nexus_id.is_some())
            .filter(|m| t - m.info.as_ref().and_then(|i| i["fetched_at"].as_f64()).unwrap_or(0.0) > 6.0 * 3600.0)
            .map(|m| m.id.clone())
            .collect()
    }

    pub fn link_mod(&mut self, id: &str, nexus_id: Option<u64>, info: Option<Value>) -> Res<()> {
        let m = self.db.mods.get_mut(id).ok_or_else(|| Msg::new("not_found"))?;
        m.nexus_id = nexus_id;
        m.info = info.map(|mut i| {
            i["fetched_at"] = json!(now());
            i
        });
        self.save()
    }

    // ---- tasks (downloads)

    pub fn task_new(&mut self, label: Msg) -> String {
        let id = self.new_id();
        self.tasks.push(Task { id: id.clone(), label, progress: 0, state: "running", error: None, ended: 0.0 });
        self.rev += 1;
        id
    }

    pub fn task_set(&mut self, id: &str, f: impl FnOnce(&mut Task)) {
        if let Some(t) = self.tasks.iter_mut().find(|t| t.id == id) {
            f(t);
        }
    }
}

/// Installs a .pak or an archive. Extraction runs without the lock; storing and deploying with it.
pub fn install(shared: &Shared, archive_path: &Path, filename: &str, hint: Hint) -> Res<Value> {
    let filename = file_name(filename);
    let ext = ext_of(&filename);
    if !ARCHIVES.contains(&ext.as_str()) {
        return Err(Msg::new("unsupported"));
    }
    let (name, parsed_id, parsed_ver) = parse_nexus_filename(&filename);
    let nexus_id = hint.nexus_id.or(parsed_id);
    let version = hint.version.filter(|v| !v.is_empty()).unwrap_or(parsed_ver);
    let tmp = tempfile::Builder::new().prefix("sod2mm-").tempdir()?;
    let files: Vec<(String, PathBuf)> = if ext == "pak" {
        vec![(filename.clone(), archive_path.to_path_buf())]
    } else {
        archive::extract(archive_path, tmp.path())?;
        walk(tmp.path()).into_iter().map(|p| (rel_slash(&p, tmp.path()), p)).collect()
    };

    let mut st = lock(shared);
    let mut paks: BTreeMap<String, PathBuf> = BTreeMap::new();
    let (mut placed, mut skipped, mut dupes, mut pak_dirs) = (Vec::new(), Vec::new(), Vec::new(), HashSet::new());
    for (rel, p) in &files {
        let e = ext_of(rel);
        if e == "pak" {
            let base = file_name(rel);
            let parent = rel.rsplit_once('/').map_or("", |(d, _)| d);
            pak_dirs.insert(parent.to_string());
            let key = if paks.contains_key(&base) {
                let k = format!("{}-{base}", file_name(parent)); // same name in another option folder
                dupes.push(k.clone());
                k
            } else {
                base
            };
            paks.insert(key, p.clone());
        } else if COOKED_EXT.contains(&e.as_str()) {
            let (target, guess) = st.place_cooked(rel);
            placed.push((rel.clone(), p.clone(), target, guess));
        } else {
            skipped.push(rel.clone());
        }
    }
    // X.uexp / X.ubulk go next to X.uasset when only that one could be located
    let stem = |r: &str| r.rsplit_once('.').map_or(r, |(s, _)| s).to_lowercase();
    let sure: HashMap<String, String> = placed
        .iter()
        .filter(|x| !x.3)
        .map(|(r, _, t, _)| (stem(r), t.rsplit_once('/').map_or("", |(d, _)| d).to_string()))
        .collect();
    let (mut cooked, mut guessed): (BTreeMap<String, PathBuf>, Vec<String>) = (BTreeMap::new(), Vec::new());
    for (rel, p, mut target, mut guess) in placed {
        if guess {
            if let Some(d) = sure.get(&stem(&rel)) {
                target = format!("{d}/{}", file_name(&rel));
                guess = false;
            }
        }
        if cooked.contains_key(&target) {
            skipped.push(rel);
            continue;
        }
        if guess {
            guessed.push(target.clone());
        }
        cooked.insert(target, p);
    }
    if paks.is_empty() && cooked.is_empty() {
        return Err(Msg::new("no_mod_files"));
    }
    let mut warnings = Vec::new();
    if pak_dirs.len() > 1 {
        warnings.push(Msg::new("variants"));
    }
    if let Some(first) = guessed.first() {
        warnings.push(Msg::with("guessed", json!({ "n": guessed.len(), "path": first })));
    }
    let old = st
        .db
        .mods
        .values()
        .find(|m| (nexus_id.is_some() && m.nexus_id == nexus_id && m.name == name) || m.source == filename)
        .cloned();
    let id = old.as_ref().map(|m| m.id.clone()).unwrap_or_else(|| st.new_id());
    st.store_files(&id, &paks, &cooked)?;
    skipped.truncate(300);
    let rec = Mod {
        id: id.clone(),
        name: name.clone(),
        source: filename,
        installed_at: now(),
        version,
        nexus_id,
        file_id: hint.file_id,
        paks: paks.keys().cloned().collect(),
        cooked: cooked.keys().cloned().collect(),
        disabled_files: dupes,
        skipped,
        warnings: warnings.clone(),
        info: old.as_ref().and_then(|o| o.info.clone()), // an update keeps position, state and Nexus info
    };
    if old.is_none() {
        st.add_to_profiles(&id);
    }
    st.db.mods.insert(id.clone(), rec);
    st.save()?;
    let r = st.deploy(false)?;
    Ok(json!({ "id": id, "name": name, "updated": old.is_some(), "warnings": warnings, "backups": r["backups"], "nexus_id": nexus_id }))
}

/// Refreshes Nexus info for the given mods (all when None). Network runs without the lock.
pub fn refresh_info(shared: &Shared, ids: Option<Vec<String>>) -> Res<Value> {
    let nids = lock(shared).nexus_ids(ids.as_deref());
    let nodes = nexus::mods(&nids)?;
    if !nodes.is_empty() {
        lock(shared).set_info(&nodes)?;
    }
    Ok(json!({ "count": nodes.len() }))
}

/// Links a mod to a Nexus page ("https://…/stateofdecay2/mods/140" or "140"); empty text unlinks.
pub fn link(shared: &Shared, id: &str, text: &str) -> Res<Value> {
    let text = text.trim();
    if text.is_empty() {
        lock(shared).link_mod(id, None, None)?;
        return Ok(json!({}));
    }
    let lower = text.to_lowercase();
    let num = match lower.split_once("nexusmods.com/stateofdecay2/mods/") {
        Some((_, rest)) => rest.split(|c: char| !c.is_ascii_digit()).next().unwrap_or(""),
        None => text.trim_start_matches('#'),
    };
    let nid: u64 = num
        .parse()
        .map_err(|_| Msg::with("bad_link", json!({ "example": "https://www.nexusmods.com/stateofdecay2/mods/140" })))?;
    let mut nodes = nexus::mods(&[nid])?;
    let info = nodes.remove(&nid).ok_or_else(|| Msg::with("no_such_mod", json!({ "id": nid })))?;
    lock(shared).link_mod(id, Some(nid), Some(info))?;
    Ok(json!({}))
}

pub fn discover(shared: &Shared, text: &str, sort: &str, offset: u64) -> Res<Value> {
    let mut r = nexus::search(text, sort, offset)?;
    r["installed"] = json!(lock(shared).nexus_ids(None));
    Ok(r)
}

/// Runs a Nexus Mods API call with a valid access token of the signed-in user. A token Nexus
/// Mods rejects is refreshed on the next call.
pub fn with_token<T>(shared: &Shared, f: impl FnOnce(&str) -> Res<T>) -> Res<T> {
    let token = oauth::access_token(shared)?;
    f(&token).inspect_err(|e| {
        if e.code == "nexus_auth" {
            oauth::expire(shared);
        }
    })
}

/// Downloads one file from Nexus and installs it, reporting progress on the task.
pub fn fetch_install(
    shared: &Shared,
    task: &str,
    mod_id: u64,
    file_id: u64,
    auth: Option<(String, String)>,
    notify: &dyn Fn(),
) -> Res<Value> {
    let info = with_token(shared, |t| nexus::file_info(t, mod_id, file_id))?;
    let fname = safe_file_name(info["file_name"].as_str().unwrap_or(""), &format!("{mod_id}-{file_id}.zip"));
    let shown = info["name"].as_str().unwrap_or(&fname).to_string();
    lock(shared).task_set(task, |t| t.label = Msg::with("task.downloading", json!({ "name": shown })));
    notify();
    let links = with_token(shared, |t| nexus::download_links(t, mod_id, file_id, auth.as_ref()))?;
    let uri = links.first().ok_or_else(|| Msg::new("no_download"))?;
    let tmp = tempfile::Builder::new().prefix("sod2mm-dl-").tempdir()?;
    let dest = tmp.path().join(&fname);
    nexus::download(uri, &dest, |p| {
        lock(shared).task_set(task, |t| t.progress = p);
        notify();
    })?;
    lock(shared).task_set(task, |t| t.label = Msg::with("task.installing", json!({ "name": shown })));
    notify();
    let hint = Hint { nexus_id: Some(mod_id), file_id: Some(file_id), version: info["version"].as_str().map(String::from) };
    install(shared, &dest, &fname, hint)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn pure_helpers() {
        assert_eq!(parse_nexus_filename("Short Night-105-1-0-1600000000.zip"), ("Short Night".into(), Some(105), "1.0".into()));
        assert_eq!(
            parse_nexus_filename("Light-Bright's improved Flashlight-140-1-0-2-1610458158.7z"),
            ("Light-Bright's improved Flashlight".into(), Some(140), "1.0.2".into())
        );
        assert_eq!(parse_nexus_filename("Item-999-Stacks-88-1-0-1600000000.zip"), ("Item-999-Stacks".into(), Some(88), "1.0".into()));
        assert_eq!(
            parse_nexus_filename("999 Stacks of Items-88-UpdateV26-1630667101 (1).rar"),
            ("999 Stacks of Items".into(), Some(88), "UpdateV26".into())
        );
        assert_eq!(parse_nexus_filename("Mod-140-1600000000.zip"), ("Mod".into(), Some(140), String::new()));
        assert_eq!(parse_nexus_filename("MyMod_P.pak"), ("MyMod_P".into(), None, String::new()));
        assert_eq!(deploy_name(3, "My_Mod_2_P.pak"), "003-My-Mod-2_P.pak");
        assert_eq!(deploy_name(12, "Türkçe Yama.pak"), "012-T-rk-e-Yama_P.pak");
        assert_eq!(ue_priority("Mod.pak").0, 1);
        assert_eq!(ue_priority("Mod_P.pak").0, 101);
        assert_eq!(ue_priority("Mod_2_P.pak").0, 301);
        assert_eq!(ue_priority("Mod_0_P.pak").0, 101);
        let best = ["002-b_P.pak", "010-a_P.pak", "001-z_P.pak"].into_iter().max_by_key(|n| ue_priority(n)).unwrap();
        assert_eq!(best, "010-a_P.pak");
        let m = |v: &str, n: &str| Mod { version: v.into(), info: Some(json!({ "version": n })), ..Mod::default() };
        assert!(has_update(&m("1.0.2", "v1.0.3")));
        assert!(!has_update(&m("1-0-2", "1.0.2")));
        assert!(!has_update(&m("", "2.0")));
        assert_eq!(timestamp().len(), 15);
        assert_eq!(safe_file_name("Short Night-105-1-0-1600000000.zip", "x"), "Short Night-105-1-0-1600000000.zip");
        assert_eq!(safe_file_name("C:evil.zip", "x"), "C_evil.zip");
        assert_eq!(safe_file_name("..\\..\\up/mod.7z", "x"), "mod.7z");
        assert_eq!(safe_file_name("mod.zip:stream", "x"), "mod.zip_stream");
        assert_eq!(safe_file_name("..", "1-2.zip"), "1-2.zip");
        assert_eq!(safe_file_name("CON.zip", "x"), "_CON.zip");
    }

    fn zip_file(path: &Path, members: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(fs::File::create(path).unwrap());
        let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        for (name, data) in members {
            z.start_file(*name, opt).unwrap();
            z.write_all(data).unwrap();
        }
        z.finish().unwrap();
    }

    /// Load and stability check: 300 pak mods (each overriding a shared asset), reordered,
    /// toggled, redeployed. Run with `cargo test --release stress -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn stress_many_mods() {
        use std::time::Instant;
        let dir = tempfile::tempdir().unwrap();
        let (saved, data) = (dir.path().join("Saved"), dir.path().join("data"));
        fs::create_dir_all(&saved).unwrap();
        fs::create_dir_all(&data).unwrap();
        fs::write(data.join("settings.json"), json!({ "saved_dir": saved, "game_dir": "" }).to_string()).unwrap();
        let shared: Shared = Arc::new(Mutex::new(Store::open(data.clone())));
        let t = Instant::now();
        for i in 0..300 {
            let p = dir.path().join(format!("Mod{i}.pak"));
            fs::write(&p, pak::make_pak(&["Items/Shared.uasset", &format!("Items/Own{i}.uasset")])).unwrap();
            install(&shared, &p, &format!("Mod{i}.pak"), Hint::default()).unwrap();
        }
        let install_time = t.elapsed();
        let mut st = lock(&shared);
        let t = Instant::now();
        let s = st.state();
        let state_time = t.elapsed();
        let t = Instant::now();
        st.state();
        let warm_state = t.elapsed(); // pak contents are cached by size and time stamp
        assert_eq!(s["mods"].as_array().unwrap().len(), 300);
        assert_eq!(s["conflicts"].as_array().unwrap().len(), 1); // the shared asset; the last mod wins
        let mut order = st.prof().order.clone();
        order.reverse();
        let t = Instant::now();
        st.set_order(order).unwrap();
        let reorder_time = t.elapsed();
        let ids = st.prof().order.clone();
        for id in ids.iter().step_by(3) {
            st.set_enabled(id, false).unwrap();
        }
        let t = Instant::now();
        st.deploy(false).unwrap(); // nothing to do: all in place
        let idle_deploy = t.elapsed();
        assert_eq!(walk(&saved.join("Paks")).len(), 200);
        st.deploy(true).unwrap();
        assert!(walk(&saved.join("Paks")).is_empty());
        st.deploy(false).unwrap();
        assert_eq!(walk(&saved.join("Paks")).len(), 200);
        println!("300 installs {install_time:?}, first state() {state_time:?}, next state() {warm_state:?}, reorder+redeploy {reorder_time:?}, idle deploy {idle_deploy:?}");
    }

    fn mod_by<'a>(st: &'a Value, id: &str) -> &'a Value {
        st["mods"].as_array().unwrap().iter().find(|m| m["id"] == id).unwrap()
    }

    #[test]
    fn library_deploy_profiles() {
        let dir = tempfile::tempdir().unwrap();
        let t = dir.path();
        let (saved, game, data) = (t.join("Saved"), t.join("Game"), t.join("data"));
        fs::create_dir_all(&saved).unwrap();
        fs::create_dir_all(game.join("StateOfDecay2/Content/Paks")).unwrap();
        fs::write(
            game.join("StateOfDecay2/Content/Paks/pakchunk0-WindowsNoEditor.pak"),
            pak::make_pak(&["Art/VisualTimeOfDayCurve.uasset", "GameSystems/Loot/Table.uasset", "UI/A/Icon.uasset", "UI/B/Icon.uasset"]),
        )
        .unwrap();
        fs::create_dir_all(&data).unwrap();
        let settings = json!({ "saved_dir": saved, "game_dir": game });
        fs::write(data.join("settings.json"), settings.to_string()).unwrap();
        let shared: Shared = Arc::new(Mutex::new(Store::open(data.clone())));
        let (paks, cooked) = (saved.join("Paks"), saved.join("Cooked/WindowsNoEditor"));

        {
            let mut st = lock(&shared);
            assert_eq!(st.place_cooked("Mod/StateOfDecay2/Content/Items/A.uasset"), ("StateOfDecay2/Content/Items/A.uasset".into(), false));
            assert_eq!(st.place_cooked("WindowsNoEditor/StateOfDecay2/Content/B.uasset"), ("StateOfDecay2/Content/B.uasset".into(), false));
            assert_eq!(st.place_cooked("Foo/Content/C.uasset"), ("StateOfDecay2/Content/C.uasset".into(), false));
            assert_eq!(st.place_cooked("VisualTimeOfDayCurve.uasset"), ("StateOfDecay2/Content/Art/VisualTimeOfDayCurve.uasset".into(), false));
            assert_eq!(st.place_cooked("Wrap/GameSystems/Loot/New.uexp"), ("StateOfDecay2/Content/GameSystems/Loot/New.uexp".into(), false));
            assert!(st.place_cooked("Icon.uasset").1); // two equal candidates: guessed
            assert_eq!(st.place_cooked("A/Icon.uasset"), ("StateOfDecay2/Content/UI/A/Icon.uasset".into(), false));
        }

        // pak mod in a Nexus-named zip
        let gun = pak::make_pak(&["Items/Gun.uasset"]);
        let z1 = t.join("Gun-12-1-0-1600000000.zip");
        zip_file(&z1, &[("GunMod/Gun_P.pak", &gun), ("readme.txt", b"hi")]);
        let r1 = install(&shared, &z1, "Gun-12-1-0-1600000000.zip", Hint::default()).unwrap();
        let id1 = r1["id"].as_str().unwrap().to_string();
        assert!(paks.join("001-Gun_P.pak").exists());
        {
            let st = lock(&shared);
            let m = st.get(&id1).unwrap();
            assert_eq!((m.name.as_str(), m.nexus_id, m.version.as_str()), ("Gun", Some(12), "1.0"));
            assert_eq!(m.skipped, ["readme.txt"]);
        }

        // second mod touching the same asset: lower in the list wins
        let other = t.join("Other.pak");
        fs::write(&other, pak::make_pak(&["Items/Gun.uasset"])).unwrap();
        let id2 = install(&shared, &other, "Other.pak", Hint::default()).unwrap()["id"].as_str().unwrap().to_string();
        assert!(paks.join("002-Other_P.pak").exists());
        {
            let mut st = lock(&shared);
            let c = st.conflicts();
            assert_eq!(c.len(), 1);
            assert_eq!((c[0]["winner"].as_str().unwrap(), c[0]["asset"].as_str().unwrap()), (id2.as_str(), "StateOfDecay2/Content/Items/Gun"));
            st.set_order(vec![id2.clone(), id1.clone()]).unwrap();
            assert!(paks.join("001-Other_P.pak").exists() && paks.join("002-Gun_P.pak").exists() && !paks.join("001-Gun_P.pak").exists());
            assert_eq!(st.conflicts()[0]["winner"], id1.as_str());
        }

        // cooked mod: an unmanaged file at the same path is backed up; .uexp follows its .uasset
        let target = cooked.join("StateOfDecay2/Content/Art/VisualTimeOfDayCurve.uasset");
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, b"manual").unwrap();
        assert_eq!(lock(&shared).unmanaged().1, [target.clone()]);
        let z3 = t.join("night.zip");
        zip_file(&z3, &[("Short Night/VisualTimeOfDayCurve.uasset", b"mod"), ("Short Night/VisualTimeOfDayCurve.uexp", b"x")]);
        let r3 = install(&shared, &z3, "night.zip", Hint::default()).unwrap();
        let id3 = r3["id"].as_str().unwrap().to_string();
        assert_eq!(r3["backups"], 1);
        assert!(r3["warnings"].as_array().unwrap().is_empty());
        assert_eq!(fs::read(&target).unwrap(), b"mod");
        assert!(cooked.join("StateOfDecay2/Content/Art/VisualTimeOfDayCurve.uexp").exists());
        let backed: Vec<Vec<u8>> = walk(&data.join("backup")).iter().map(|p| fs::read(p).unwrap()).collect();
        assert_eq!(backed, [b"manual".to_vec()]);
        lock(&shared).set_enabled(&id3, false).unwrap();
        assert!(!target.exists() && !cooked.join("StateOfDecay2").exists()); // emptied folders removed

        // reinstalling the same file = update: id and position kept, content replaced
        zip_file(&z3, &[("Short Night/VisualTimeOfDayCurve.uasset", b"mod v2")]);
        lock(&shared).set_enabled(&id3, true).unwrap();
        let r3b = install(&shared, &z3, "night.zip", Hint::default()).unwrap();
        assert_eq!((r3b["id"].as_str().unwrap(), r3b["updated"].as_bool().unwrap()), (id3.as_str(), true));
        assert_eq!(fs::read(&target).unwrap(), b"mod v2");

        // "pick one" archive: the second file with the same name comes disabled
        let z4 = t.join("opt.zip");
        let o = pak::make_pak(&["Items/Opt.uasset"]);
        zip_file(&z4, &[("2x/Opt_P.pak", &o), ("5x/Opt_P.pak", &o)]);
        let r4 = install(&shared, &z4, "opt.zip", Hint::default()).unwrap();
        let id4 = r4["id"].as_str().unwrap().to_string();
        assert_eq!(r4["warnings"][0]["code"], "variants");
        assert_eq!(lock(&shared).get(&id4).unwrap().disabled_files, ["5x-Opt_P.pak"]);
        let count = |prefix: &str| fs::read_dir(&paks).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(prefix)).count();
        assert_eq!(count("004-"), 1);
        lock(&shared).remove(&id4).unwrap();
        assert_eq!(count("004-"), 0);

        // profiles: a new profile starts as a copy; switching redeploys
        {
            let mut st = lock(&shared);
            st.profile_create("Vanilla-ish").unwrap();
            st.set_enabled(&id1, false).unwrap();
            assert!(!paks.join("002-Gun_P.pak").exists());
            st.profile_switch("Default").unwrap();
            assert!(paks.join("002-Gun_P.pak").exists());
            assert_eq!(st.profile_create("Default").err(), Some(Msg::new("profile_exists")));
            st.profile_rename("Vanilla-ish", "Light").unwrap();
            st.profile_delete("Light").unwrap();
            assert_eq!(st.profile_delete("Default").err(), Some(Msg::new("profile_last")));
        }

        // a pak dropped in by hand -> import
        fs::write(paks.join("zzz_Manual_P.pak"), pak::make_pak(&["Items/Gun.uasset"])).unwrap();
        {
            let mut st = lock(&shared);
            assert_eq!(st.unmanaged().0, [paks.join("zzz_Manual_P.pak")]);
            assert!(st.conflicts().iter().any(|c| c["winner"] == "ext:zzz_Manual_P.pak")); // 'z' sorts after digits
            st.import_unmanaged().unwrap();
            assert!(st.unmanaged().0.is_empty() && paks.join("004-zzz-Manual_P.pak").exists());
        }

        // a deployed file edited by hand is backed up, not deleted
        fs::OpenOptions::new().append(true).open(paks.join("001-Other_P.pak")).unwrap().write_all(b"edit").unwrap();
        let before = walk(&data.join("backup")).len();
        lock(&shared).set_enabled(&id2, false).unwrap();
        assert!(!paks.join("001-Other_P.pak").exists() && walk(&data.join("backup")).len() > before);

        // vanilla and back
        {
            let mut st = lock(&shared);
            st.deploy(true).unwrap();
            assert!(walk(&paks).is_empty() && walk(&cooked).is_empty());
            st.deploy(false).unwrap();
            let names: Vec<String> = walk(&paks).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
            assert_eq!(names, ["002-Gun_P.pak", "004-zzz-Manual_P.pak"]);
            assert!(target.exists());
            let state = st.state();
            assert_eq!(mod_by(&state, &id2)["enabled"], false);
            assert_eq!(state["profiles"], json!(["Default"]));
        }

        // persistence
        let again = Store::open(data);
        assert_eq!(again.prof().order, lock(&shared).prof().order);
        assert_eq!(again.deployed.len(), lock(&shared).deployed.len());
    }
}
