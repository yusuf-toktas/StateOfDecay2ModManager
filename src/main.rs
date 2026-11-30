#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod archive;
mod font;
mod fontpatch;
mod nexus;
mod oauth;
mod pak;
mod platform;
mod store;

use serde_json::{json, Value};
use std::path::Path;
use std::sync::{Arc, Mutex};
use store::{lock, Hint, Msg, Res, Shared, Store};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

/// Tells the UI to reload its state.
fn changed(app: &AppHandle) {
    let _ = app.emit("changed", ());
}

fn mutate(app: &AppHandle, s: &Shared, f: impl FnOnce(&mut Store) -> Res<Value>) -> Res<Value> {
    let r = f(&mut lock(s));
    changed(app);
    r
}

/// Fetches Nexus info for a freshly installed, Nexus-linked mod.
fn refresh_new(app: &AppHandle, shared: &Shared, r: &Value) {
    if let (Some(_), Some(id)) = (r["nexus_id"].as_u64(), r["id"].as_str()) {
        let (app, shared, id) = (app.clone(), shared.clone(), id.to_string());
        std::thread::spawn(move || {
            if store::refresh_info(&shared, Some(vec![id])).is_ok() {
                changed(&app);
            }
        });
    }
}

/// Runs a download job on its own thread; progress goes to the UI as "tasks" events.
fn spawn_task(
    app: &AppHandle,
    shared: Shared,
    job: impl FnOnce(&Shared, &str, &dyn Fn()) -> Res<Value> + Send + 'static,
) {
    let id = lock(&shared).task_new(Msg::new("task.preparing"));
    changed(app);
    let app = app.clone();
    std::thread::spawn(move || {
        let notify = || {
            let tasks = lock(&shared).tasks.clone();
            let _ = app.emit("tasks", tasks);
        };
        let result = job(&shared, &id, &notify);
        lock(&shared).task_set(&id, |t| {
            t.ended = store::now();
            match &result {
                Ok(r) => {
                    t.state = "done";
                    t.progress = 100;
                    let code = if r["updated"].as_bool() == Some(true) { "task.updated" } else { "task.done" };
                    t.label = Msg::with(code, json!({ "name": r["name"] }));
                }
                Err(e) => {
                    t.state = "error";
                    t.error = Some(e.clone());
                }
            }
        });
        if let Ok(r) = &result {
            refresh_new(&app, &shared, r);
        }
        changed(&app);
    });
}

fn start_nxm(app: &AppHandle, url: String) {
    let shared = app.state::<Shared>().inner().clone();
    spawn_task(app, shared, move |shared, task, notify| {
        let link = nexus::parse_nxm(&url)?;
        store::fetch_install(shared, task, link.mod_id, link.file_id, link.auth, notify)
    });
}

// ---------------------------------------------------------------- commands

#[tauri::command(async)]
fn get_state(s: State<'_, Shared>) -> Value {
    lock(&s).state()
}

#[tauri::command(async)]
fn pick_files(app: AppHandle) -> Vec<String> {
    app.dialog()
        .file()
        .add_filter("Mods", &["zip", "7z", "rar", "pak"])
        .blocking_pick_files()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|f| f.into_path().ok())
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

#[tauri::command(async)]
fn install_paths(app: AppHandle, s: State<'_, Shared>, paths: Vec<String>) -> Vec<Value> {
    let results = paths
        .iter()
        .map(|p| {
            let name = Path::new(p).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            match store::install(&s, Path::new(p), &name, Hint::default()) {
                Ok(r) => {
                    refresh_new(&app, &s, &r);
                    json!({ "ok": r })
                }
                Err(e) => json!({ "name": name, "err": e }),
            }
        })
        .collect();
    changed(&app);
    results
}

#[tauri::command(async)]
fn set_order(app: AppHandle, s: State<'_, Shared>, order: Vec<String>) -> Res<Value> {
    mutate(&app, &s, |st| st.set_order(order))
}

#[tauri::command(async)]
fn toggle_mod(app: AppHandle, s: State<'_, Shared>, id: String, enabled: bool) -> Res<Value> {
    mutate(&app, &s, |st| st.set_enabled(&id, enabled))
}

#[tauri::command(async)]
fn toggle_file(app: AppHandle, s: State<'_, Shared>, id: String, name: String, enabled: bool) -> Res<Value> {
    mutate(&app, &s, |st| st.set_file(&id, &name, enabled))
}

#[tauri::command(async)]
fn remove_mod(app: AppHandle, s: State<'_, Shared>, id: String) -> Res<Value> {
    mutate(&app, &s, |st| st.remove(&id))
}

#[tauri::command(async)]
fn import_unmanaged(app: AppHandle, s: State<'_, Shared>) -> Res<Value> {
    mutate(&app, &s, |st| st.import_unmanaged())
}

#[tauri::command(async)]
fn redeploy(app: AppHandle, s: State<'_, Shared>) -> Res<Value> {
    mutate(&app, &s, |st| st.deploy(false))
}

#[tauri::command(async)]
fn purge(app: AppHandle, s: State<'_, Shared>) -> Res<Value> {
    mutate(&app, &s, |st| st.deploy(true))
}

#[tauri::command(async)]
fn update_settings(app: AppHandle, s: State<'_, Shared>, patch: Value) -> Res<Value> {
    mutate(&app, &s, |st| st.update_settings(&patch))
}

#[tauri::command(async)]
fn profile_create(app: AppHandle, s: State<'_, Shared>, name: String) -> Res<Value> {
    mutate(&app, &s, |st| st.profile_create(&name))
}

#[tauri::command(async)]
fn profile_switch(app: AppHandle, s: State<'_, Shared>, name: String) -> Res<Value> {
    mutate(&app, &s, |st| st.profile_switch(&name))
}

#[tauri::command(async)]
fn profile_rename(app: AppHandle, s: State<'_, Shared>, from: String, to: String) -> Res<Value> {
    mutate(&app, &s, |st| st.profile_rename(&from, &to))
}

#[tauri::command(async)]
fn profile_delete(app: AppHandle, s: State<'_, Shared>, name: String) -> Res<Value> {
    mutate(&app, &s, |st| st.profile_delete(&name))
}

#[tauri::command(async)]
fn mod_files(s: State<'_, Shared>, id: String) -> Res<Value> {
    lock(&s).files(&id)
}

#[tauri::command(async)]
fn link_mod(app: AppHandle, s: State<'_, Shared>, id: String, text: String) -> Res<Value> {
    let r = store::link(&s, &id, &text);
    changed(&app);
    r
}

#[tauri::command(async)]
fn refresh_all(app: AppHandle, s: State<'_, Shared>) -> Res<Value> {
    let r = store::refresh_info(&s, None);
    changed(&app);
    r
}

#[tauri::command(async)]
fn discover(s: State<'_, Shared>, q: String, sort: String, offset: u64) -> Res<Value> {
    store::discover(&s, &q, &sort, offset)
}

/// "Sign in with Nexus Mods": opens the Nexus Mods page in the browser and waits until the
/// user has allowed (or refused) access there. `ok` / `fail` are shown in the browser tab.
#[tauri::command(async)]
fn nexus_login(app: AppHandle, s: State<'_, Shared>, ok: String, fail: String) -> Res<Value> {
    let r = (|| {
        let open = |url: &str| {
            changed(&app); // the UI shows "waiting for the browser"
            platform::open_url(url)
        };
        let session = oauth::login(&oauth::Server::nexus(), &open, (&ok, &fail))?;
        let data = lock(&s).data.clone();
        if let Err(e) = platform::secret_set(&data, &session.refresh) {
            oauth::revoke(&oauth::Server::nexus(), &session); // not kept: don't leave a live grant behind
            return Err(e);
        }
        let user = nexus::validate(&session.access).ok(); // offline right now: the name comes on the next start
        let mut st = lock(&s);
        st.session = Some(session);
        st.nexus_user = user.clone();
        st.rev += 1;
        Ok(user.unwrap_or(json!({})))
    })();
    changed(&app);
    r
}

#[tauri::command(async)]
fn nexus_login_cancel() {
    oauth::cancel();
}

#[tauri::command(async)]
fn nexus_logout(app: AppHandle, s: State<'_, Shared>) {
    oauth::logout(&s);
    changed(&app);
}

/// One-click download: Premium downloads directly; otherwise the Nexus files page opens and its
/// "Mod Manager Download" button comes back to us as an nxm:// link.
#[tauri::command(async)]
fn download_mod(app: AppHandle, s: State<'_, Shared>, nid: u64) -> Res<Value> {
    let premium = {
        let st = lock(&s);
        st.session.is_some() && st.nexus_user.as_ref().and_then(|u| u["premium"].as_bool()) == Some(true)
    };
    let page = format!("https://www.nexusmods.com/{}/mods/{nid}?tab=files", nexus::GAME);
    if !premium {
        platform::open_url(&page)?;
        return Ok(json!({ "opened": true }));
    }
    spawn_task(&app, s.inner().clone(), move |shared, task, notify| {
        match store::with_token(shared, |t| nexus::main_file(t, nid))? {
            Some(file_id) => store::fetch_install(shared, task, nid, file_id, None, notify),
            None => {
                let _ = platform::open_url(&page);
                Err(Msg::new("no_main_file"))
            }
        }
    });
    Ok(json!({ "started": true }))
}

#[tauri::command(async)]
fn open_url(url: String) -> Res<()> {
    platform::open_url(&url)
}

#[tauri::command(async)]
fn open_dir(s: State<'_, Shared>, which: String) -> Res<()> {
    let (path, ours) = lock(&s).folder(&which).ok_or_else(|| Msg::new("unknown_folder"))?;
    if ours {
        std::fs::create_dir_all(&path)?;
    }
    platform::open_folder(&path)
}

#[tauri::command(async)]
fn launch_game(s: State<'_, Shared>) -> Res<()> {
    let dir = lock(&s).settings.game_dir.clone();
    platform::launch(&dir)
}

/// Builds the font patch from the game's own fonts and installs it as a mod (see fontpatch.rs).
#[tauri::command(async)]
fn build_font_patch(app: AppHandle, s: State<'_, Shared>) {
    spawn_task(&app, s.inner().clone(), |shared, task, notify| {
        lock(shared).task_set(task, |t| t.label = Msg::new("task.fonts"));
        notify();
        let paks = Path::new(&lock(shared).settings.game_dir).join("StateOfDecay2").join("Content").join("Paks");
        let tmp = tempfile::tempdir()?;
        let out = tmp.path().join(fontpatch::FILE);
        fontpatch::build(&paks, &out)?;
        store::install(shared, &out, fontpatch::FILE, Hint::default())
    });
}

// ---------------------------------------------------------------- startup

fn startup(app: AppHandle, nxm: Option<String>) {
    let shared = app.state::<Shared>().inner().clone();
    let data = lock(&shared).data.clone();
    // personal API keys are no longer used (Nexus Mods asked apps to use OAuth): delete it
    if platform::legacy_secret_delete(&data) {
        lock(&shared).notice = Some(Msg::new("notice.legacyKey"));
    }
    if let Some(refresh) = platform::secret_get(&data).filter(|_| oauth::configured()) {
        lock(&shared).session = Some(oauth::Session::restored(refresh));
        changed(&app);
        match oauth::access_token(&shared).and_then(|t| nexus::validate(&t)) {
            Ok(user) => lock(&shared).nexus_user = Some(user),
            Err(e) if e.code == "session_expired" => lock(&shared).notice = Some(e),
            Err(_) => {} // offline: the stored sign-in stays and is used later
        }
    }
    changed(&app);
    let _ = lock(&shared).deploy(false); // repairs files removed or changed by hand
    changed(&app);
    if let Some(url) = nxm {
        start_nxm(&app, url);
    }
    let stale = lock(&shared).stale_ids();
    if !stale.is_empty() && store::refresh_info(&shared, Some(stale)).is_ok() {
        changed(&app);
    }
}

/// Flags used by the installers: --register-nxm, --unregister-nxm, --purge [--delete-data].
fn cli(args: &[String]) -> bool {
    let has = |f: &str| args.iter().any(|a| a == f);
    if !(has("--register-nxm") || has("--unregister-nxm") || has("--purge")) {
        return false;
    }
    let mut st = Store::open(platform::data_dir());
    if has("--register-nxm") || has("--unregister-nxm") {
        let on = has("--register-nxm");
        if platform::set_nxm(on, &mut st.settings.nxm_prev).is_ok() {
            st.settings.nxm = on;
            let _ = st.save();
        }
    }
    if has("--purge") {
        let _ = st.deploy(true);
        if has("--delete-data") {
            platform::secret_delete(&st.data);
            platform::legacy_secret_delete(&st.data);
            let _ = std::fs::remove_dir_all(&st.data);
        }
    }
    true
}

/// The main window. Its webview may only show the app's own pages: any other navigation or
/// new window (a link opened with the middle button or the context menu, say) goes to the
/// system browser instead, and only for http(s) links.
fn main_window(app: &tauri::App) -> tauri::Result<()> {
    let external = |url: &tauri::Url| {
        if platform::web_url(url.as_str()).is_some() {
            let _ = platform::open_url(url.as_str());
        }
    };
    tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::default())
        .title("SoD2 Mod Manager")
        .inner_size(1360.0, 860.0)
        .min_inner_size(900.0, 600.0)
        .center()
        .on_navigation(move |url| {
            let ours = platform::is_app_url(url);
            if !ours {
                external(url);
            }
            ours
        })
        .on_new_window(move |url, _| {
            external(&url);
            tauri::webview::NewWindowResponse::Deny
        })
        .build()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    /// Every translation has exactly the English keys and the same {placeholders}.
    #[test]
    fn locales_match_english() {
        use std::collections::BTreeSet;
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/locales");
        let load = |name: &str| -> serde_json::Map<String, serde_json::Value> {
            let text = std::fs::read_to_string(dir.join(name)).unwrap();
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
        };
        let holes = |s: &str| -> BTreeSet<String> {
            s.split('{').skip(1).filter_map(|p| p.split_once('}').map(|(h, _)| h.to_string())).collect()
        };
        let en = load("en.json");
        let mut count = 0;
        for entry in std::fs::read_dir(&dir).unwrap().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let tr = load(&name);
            assert_eq!(tr.keys().collect::<Vec<_>>(), en.keys().collect::<Vec<_>>(), "{name}: keys differ from en.json");
            for (k, v) in &en {
                let (a, b) = (holes(v.as_str().unwrap()), holes(tr[k].as_str().unwrap()));
                assert_eq!(a, b, "{name}: placeholders of {k}");
            }
            count += 1;
        }
        assert!(count >= 16, "expected at least the 16 shipped languages, found {count}");
    }
}

fn is_nxm(a: &str) -> bool {
    a.to_ascii_lowercase().starts_with("nxm://")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if cli(&args) {
        return;
    }
    let nxm = args.iter().find(|a| is_nxm(a)).cloned();
    if let Some(url) = nxm.as_deref().filter(|u| !nexus::is_ours(u)) {
        // another game's link: hand it to the previous handler (e.g. Vortex) and quit
        platform::forward_nxm(url, &Store::open(platform::data_dir()).settings.nxm_prev);
        return;
    }
    let shared: Shared = Arc::new(Mutex::new(Store::open(platform::data_dir())));
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if let Some(url) = argv.iter().find(|a| is_nxm(a) && nexus::is_ours(a)) {
                start_nxm(app, url.clone());
            }
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.show();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .manage(shared)
        .invoke_handler(tauri::generate_handler![
            get_state,
            pick_files,
            install_paths,
            set_order,
            toggle_mod,
            toggle_file,
            remove_mod,
            import_unmanaged,
            redeploy,
            purge,
            update_settings,
            profile_create,
            profile_switch,
            profile_rename,
            profile_delete,
            mod_files,
            link_mod,
            refresh_all,
            discover,
            nexus_login,
            nexus_login_cancel,
            nexus_logout,
            download_mod,
            open_url,
            open_dir,
            launch_game,
            build_font_patch,
        ])
        .setup(move |app| {
            main_window(app)?;
            let handle = app.handle().clone();
            std::thread::spawn(move || startup(handle, nxm));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to start SoD2 Mod Manager");
}
