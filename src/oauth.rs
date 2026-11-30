//! "Sign in with Nexus Mods": the OAuth 2.0 authorization code flow with PKCE (RFC 7636)
//! for a public client, as described in Nexus Mods' guide
//! (https://modding.wiki/en/api/oauth2-guide). The browser comes back to a one-shot listener
//! on 127.0.0.1 (RFC 8252 loopback redirect). Only the refresh token is stored (platform
//! secret store); access tokens stay in memory.

use crate::nexus;
use crate::platform;
use crate::store::{lock, now, Msg, Res, Shared};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The client ID Nexus Mods issues for this app. Empty until the app is registered: sign-in
/// stays switched off while it is empty. A public PKCE client has no client secret.
pub const CLIENT_ID: &str = "";
/// The redirect URI registered for this app (a loopback address, as Nexus Mods recommends for
/// desktop apps).
pub const REDIRECT_URI: &str = "http://127.0.0.1:24816/callback";
/// Where users see and revoke the apps that may use their account.
pub const MANAGE_URL: &str = "https://users.nexusmods.com/oauth/authorized_applications";
const LOGIN_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// The OAuth server and this app's registration (tests point it at a local mock).
pub struct Server {
    pub authorize: String,
    pub token: String,
    pub revoke: String,
    pub client_id: String,
    pub redirect: String,
}

impl Server {
    pub fn nexus() -> Server {
        // endpoints from https://users.nexusmods.com/.well-known/openid-configuration
        Server {
            authorize: "https://users.nexusmods.com/oauth/authorize".into(),
            token: "https://users.nexusmods.com/oauth/token".into(),
            revoke: "https://users.nexusmods.com/oauth/revoke".into(),
            client_id: CLIENT_ID.into(),
            redirect: REDIRECT_URI.into(),
        }
    }
}

pub fn configured() -> bool {
    !CLIENT_ID.is_empty()
}

/// The tokens of a signed-in user. Deliberately without Debug/Serialize so they can't end up
/// in logs, error messages or the UI.
#[derive(Clone)]
pub struct Session {
    pub access: String,
    pub refresh: String,
    pub expires_at: f64,
}

impl Session {
    /// A session from the stored refresh token; the access token is fetched on first use.
    pub fn restored(refresh: String) -> Session {
        Session { access: String::new(), refresh, expires_at: 0.0 }
    }
}

fn failed(detail: impl std::fmt::Display) -> Msg {
    Msg::with("login_failed", json!({ "detail": detail.to_string() }))
}

// ---------------------------------------------------------------- PKCE

/// `bytes` random bytes from the OS generator, base64url without padding.
fn random(bytes: usize) -> Res<String> {
    use ring::rand::SecureRandom;
    let mut b = vec![0u8; bytes];
    ring::rand::SystemRandom::new().fill(&mut b).map_err(|_| Msg::with("internal", json!({ "detail": "no secure random numbers" })))?;
    Ok(URL_SAFE_NO_PAD.encode(b))
}

/// The S256 code challenge: BASE64URL(SHA-256(verifier)).
pub fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(ring::digest::digest(&ring::digest::SHA256, verifier.as_bytes()))
}

pub fn authorize_url(s: &Server, challenge: &str, state: &str) -> String {
    let mut u = url::Url::parse(&s.authorize).expect("authorize endpoint is a URL");
    u.query_pairs_mut()
        .append_pair("client_id", &s.client_id)
        .append_pair("response_type", "code")
        .append_pair("scope", "")
        .append_pair("redirect_uri", &s.redirect)
        .append_pair("state", state)
        .append_pair("code_challenge_method", "S256")
        .append_pair("code_challenge", challenge);
    u.into()
}

// ---------------------------------------------------------------- browser sign-in

static ACTIVE: AtomicBool = AtomicBool::new(false);
static CANCEL: AtomicBool = AtomicBool::new(false);

/// True while a sign-in waits for the browser.
pub fn busy() -> bool {
    ACTIVE.load(Ordering::SeqCst)
}

pub fn cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

/// Runs the browser sign-in and returns the new session. `open` shows the authorization page
/// (the system browser); `page` is what the browser tab says afterwards (done, failed).
pub fn login(s: &Server, open: &dyn Fn(&str) -> Res<()>, page: (&str, &str)) -> Res<Session> {
    if s.client_id.is_empty() {
        return Err(Msg::new("oauth_unconfigured"));
    }
    if ACTIVE.swap(true, Ordering::SeqCst) {
        return Err(Msg::new("login_busy"));
    }
    struct Idle;
    impl Drop for Idle {
        fn drop(&mut self) {
            ACTIVE.store(false, Ordering::SeqCst);
        }
    }
    let _idle = Idle;
    CANCEL.store(false, Ordering::SeqCst);
    let redirect = url::Url::parse(&s.redirect).map_err(failed)?;
    let port = redirect.port().filter(|_| redirect.scheme() == "http" && redirect.host_str() == Some("127.0.0.1"));
    let port = port.ok_or_else(|| failed("the redirect URI must be http://127.0.0.1:<port>/…"))?;
    // loopback only: nothing outside this computer can reach the listener
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|e| Msg::with("login_port", json!({ "port": port, "detail": e.to_string() })))?;
    let (verifier, state) = (random(32)?, random(16)?);
    open(&authorize_url(s, &challenge(&verifier), &state))?;
    let code = wait_for_code(&listener, redirect.path(), &state, page)?;
    exchange(s, &code, &verifier)
}

fn wait_for_code(listener: &TcpListener, path: &str, state: &str, page: (&str, &str)) -> Res<String> {
    listener.set_nonblocking(true)?;
    let end = Instant::now() + LOGIN_TIMEOUT;
    loop {
        if CANCEL.load(Ordering::SeqCst) {
            return Err(Msg::new("login_cancelled"));
        }
        if Instant::now() > end {
            return Err(Msg::new("login_timeout"));
        }
        match listener.accept() {
            Ok((stream, _)) => {
                if let Some(result) = callback(stream, path, state, page) {
                    return result;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => return Err(e.into()),
        }
    }
}

/// Answers one request to the listener. Some(result) for the callback of this sign-in (its
/// `state` matches); None for anything else (favicon, stray or forged requests), which is
/// refused while the sign-in keeps waiting.
fn callback(mut stream: TcpStream, path: &str, state: &str, page: (&str, &str)) -> Option<Res<String>> {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let (mut head, mut buf) = (Vec::new(), [0u8; 2048]);
    while !head.windows(4).any(|w| w == b"\r\n\r\n") && head.len() < 16 * 1024 {
        match stream.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => head.extend_from_slice(&buf[..n]),
        }
    }
    let text = String::from_utf8_lossy(&head);
    let target = text.lines().next().and_then(|l| l.strip_prefix("GET ")).and_then(|r| r.split(' ').next()).unwrap_or("");
    let url = Some(target).filter(|t| t.starts_with('/')).and_then(|t| url::Url::parse(&format!("http://127.0.0.1{t}")).ok());
    let Some(url) = url.filter(|u| u.path() == path) else {
        respond(&mut stream, "404 Not Found", "");
        return None;
    };
    let q: HashMap<String, String> = url.query_pairs().into_owned().collect();
    if q.get("state").map(String::as_str) != Some(state) {
        respond(&mut stream, "400 Bad Request", page.1);
        return None;
    }
    let result = match (q.get("code").filter(|c| !c.is_empty()), q.get("error")) {
        (Some(code), None) => Ok(code.clone()),
        (_, Some(e)) if e == "access_denied" => Err(Msg::new("login_denied")),
        (_, e) => Err(failed(q.get("error_description").or(e).map_or("no authorization code", |s| s.as_str()))),
    };
    let (status, text) = if result.is_ok() { ("200 OK", page.0) } else { ("400 Bad Request", page.1) };
    respond(&mut stream, status, text);
    Some(result)
}

fn respond(stream: &mut TcpStream, status: &str, text: &str) {
    let esc = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let body = if text.is_empty() {
        String::new()
    } else {
        format!(
            "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"color-scheme\" content=\"light dark\">\
             <title>SoD2 Mod Manager</title></head><body style=\"font:16px system-ui,sans-serif;max-width:36em;margin:15vh auto;padding:0 16px\">\
             <h1 style=\"font-size:20px\">SoD2 Mod Manager</h1><p>{esc}</p></body></html>"
        )
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
         Referrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
}

// ---------------------------------------------------------------- tokens

fn post_form(url: &str, form: &[(&str, &str)]) -> Res<Value> {
    let mut resp = nexus::agent(Some(30))
        .post(url)
        .header("Application-Name", nexus::APP)
        .header("Application-Version", nexus::VERSION)
        .send_form(form.iter().copied())
        .map_err(|e| match e {
            ureq::Error::StatusCode(400 | 401) => Msg::new("session_expired"), // invalid_grant: expired or revoked
            e => nexus::map_err(e),
        })?;
    let text = resp.body_mut().with_config().limit(1 << 20).read_to_string().map_err(nexus::map_err)?;
    if text.trim().is_empty() {
        return Ok(Value::Null); // revocation answers with an empty body
    }
    serde_json::from_str(&text).map_err(|_| failed("unexpected answer from Nexus Mods"))
}

fn session_from(v: &Value, old_refresh: Option<&str>) -> Res<Session> {
    let access = v["access_token"].as_str().filter(|t| !t.is_empty()).ok_or_else(|| failed("no access token"))?;
    if v["token_type"].as_str().is_some_and(|t| !t.eq_ignore_ascii_case("bearer")) {
        return Err(failed("unexpected token type"));
    }
    // the refresh token may rotate; when none comes back the old one stays valid
    let refresh = v["refresh_token"].as_str().filter(|t| !t.is_empty()).or(old_refresh).ok_or_else(|| failed("no refresh token"))?;
    let life = v["expires_in"].as_f64().unwrap_or(3600.0).clamp(60.0, 30.0 * 86400.0);
    Ok(Session { access: access.into(), refresh: refresh.into(), expires_at: now() + life })
}

fn exchange(s: &Server, code: &str, verifier: &str) -> Res<Session> {
    let form = [
        ("grant_type", "authorization_code"),
        ("client_id", s.client_id.as_str()),
        ("redirect_uri", s.redirect.as_str()),
        ("code", code),
        ("code_verifier", verifier),
        ("scope", ""),
    ];
    let v = post_form(&s.token, &form).map_err(|e| if e.code == "session_expired" { failed("Nexus Mods refused the authorization code") } else { e })?;
    session_from(&v, None)
}

pub fn refresh(s: &Server, refresh_token: &str) -> Res<Session> {
    let form = [("grant_type", "refresh_token"), ("client_id", s.client_id.as_str()), ("refresh_token", refresh_token)];
    session_from(&post_form(&s.token, &form)?, Some(refresh_token))
}

/// Asks the server to revoke both tokens (RFC 7009). Best effort: the local copy is deleted
/// either way, and users can also revoke the app on the Nexus Mods website.
pub fn revoke(s: &Server, session: &Session) {
    for (token, hint) in [(&session.refresh, "refresh_token"), (&session.access, "access_token")] {
        if !token.is_empty() {
            let _ = post_form(&s.revoke, &[("token", token), ("token_type_hint", hint), ("client_id", &s.client_id)]);
        }
    }
}

/// A valid access token, refreshed shortly before it expires. Fails with `need_login` when
/// signed out, and with `session_expired` (signing out) when the refresh token is refused.
pub fn access_token(shared: &Shared) -> Res<String> {
    access_token_with(shared, &Server::nexus())
}

pub fn access_token_with(shared: &Shared, s: &Server) -> Res<String> {
    static REFRESHING: Mutex<()> = Mutex::new(());
    let _one = REFRESHING.lock().unwrap_or_else(|e| e.into_inner()); // refresh tokens may rotate: one refresh at a time
    let old = lock(shared).session.clone().ok_or_else(|| Msg::new("need_login"))?;
    if !old.access.is_empty() && old.expires_at - 60.0 > now() {
        return Ok(old.access);
    }
    let result = refresh(s, &old.refresh);
    let mut st = lock(shared);
    if st.session.as_ref().is_none_or(|cur| cur.refresh != old.refresh) {
        return Err(Msg::new("need_login")); // signed out (or in again) meanwhile
    }
    match result {
        Ok(new) => {
            if new.refresh != old.refresh {
                let _ = platform::secret_set(&st.data, &new.refresh); // if this fails, the next start asks to sign in again
            }
            let access = new.access.clone();
            st.session = Some(new);
            Ok(access)
        }
        Err(e) if e.code == "session_expired" => {
            platform::secret_delete(&st.data);
            st.session = None;
            st.nexus_user = None;
            st.rev += 1;
            Err(e)
        }
        Err(e) => Err(e),
    }
}

/// Makes the next access_token() refresh, after Nexus Mods rejected the current one.
pub fn expire(shared: &Shared) {
    if let Some(s) = lock(shared).session.as_mut() {
        s.expires_at = 0.0;
    }
}

/// Signs out: forgets the tokens here, deletes the stored one and revokes them at Nexus Mods.
pub fn logout(shared: &Shared) {
    let (session, data) = {
        let mut st = lock(shared);
        st.nexus_user = None;
        st.rev += 1;
        (st.session.take(), st.data.clone())
    };
    platform::secret_delete(&data);
    if let Some(s) = session {
        revoke(&Server::nexus(), &s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;
    use std::sync::Arc;
    use std::thread;

    /// login() uses process-wide flags: its tests run one at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn pkce_values() {
        // RFC 7636, appendix B
        assert_eq!(challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        let (a, b) = (random(32).unwrap(), random(32).unwrap());
        assert_eq!(a.len(), 43); // the RFC's minimum length, 256 bits
        assert!(a.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'));
        assert_ne!(a, b);
        let s = Server { client_id: "my app".into(), redirect: "http://127.0.0.1:1/cb".into(), ..Server::nexus() };
        let u = url::Url::parse(&authorize_url(&s, "CH", "ST")).unwrap();
        let q: HashMap<String, String> = u.query_pairs().into_owned().collect();
        assert_eq!(u.as_str().split('?').next(), Some("https://users.nexusmods.com/oauth/authorize"));
        assert_eq!((q["client_id"].as_str(), q["response_type"].as_str(), q["redirect_uri"].as_str()), ("my app", "code", "http://127.0.0.1:1/cb"));
        assert_eq!((q["state"].as_str(), q["code_challenge"].as_str(), q["code_challenge_method"].as_str(), q["scope"].as_str()), ("ST", "CH", "S256", ""));
    }

    #[test]
    fn token_answers() {
        let v = json!({ "access_token": "a", "refresh_token": "r", "expires_in": 21600, "token_type": "Bearer" });
        let s = session_from(&v, None).unwrap();
        assert_eq!((s.access.as_str(), s.refresh.as_str()), ("a", "r"));
        assert!((s.expires_at - now() - 21600.0).abs() < 5.0);
        assert_eq!(session_from(&json!({ "access_token": "a2" }), Some("r")).unwrap().refresh, "r"); // no rotation
        assert!(session_from(&json!({ "access_token": "a" }), None).is_err());
        assert!(session_from(&json!({ "refresh_token": "r" }), None).is_err());
        assert!(session_from(&json!({ "access_token": "a", "refresh_token": "r", "token_type": "mac" }), None).is_err());
        assert!(session_from(&json!({ "access_token": "a", "refresh_token": "r", "expires_in": 1 }), None).unwrap().expires_at > now() + 30.0);
    }

    // ---- a tiny OAuth server

    struct Req {
        method: String,
        path: String,
        params: HashMap<String, String>,
    }

    fn read_request(s: &mut TcpStream) -> Req {
        let (mut data, mut buf) = (Vec::new(), [0u8; 4096]);
        let end = loop {
            let n = s.read(&mut buf).unwrap();
            data.extend_from_slice(&buf[..n]);
            if let Some(i) = data.windows(4).position(|w| w == b"\r\n\r\n") {
                break i + 4;
            }
        };
        let head = String::from_utf8_lossy(&data[..end]).to_string();
        let len: usize = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap())).unwrap_or(0);
        while data.len() < end + len {
            let n = s.read(&mut buf).unwrap();
            data.extend_from_slice(&buf[..n]);
        }
        let mut first = head.lines().next().unwrap().split(' ');
        let (method, target) = (first.next().unwrap().to_string(), first.next().unwrap().to_string());
        let u = url::Url::parse(&format!("http://x{target}")).unwrap();
        let mut params: HashMap<String, String> = u.query_pairs().into_owned().collect();
        params.extend(url::form_urlencoded::parse(&data[end..end + len]).into_owned());
        Req { method, path: u.path().to_string(), params }
    }

    fn reply(s: &mut TcpStream, status: &str, extra: &str, body: &str) {
        let _ = write!(s, "HTTP/1.1 {status}\r\n{extra}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    }

    /// Serves /authorize (redirects to the callback with code "CODE1"), /token and /revoke like
    /// Nexus Mods does, checking the PKCE verifier. Returns the server and the request log.
    fn mock(redirect: &str) -> (Server, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let log = Arc::new(Mutex::new(Vec::new()));
        let (log2, redirect2) = (log.clone(), redirect.to_string());
        thread::spawn(move || {
            let mut challenge_seen = String::new();
            for mut s in listener.incoming().flatten() {
                let r = read_request(&mut s);
                let p = |k: &str| r.params.get(k).cloned().unwrap_or_default();
                log2.lock().unwrap().push(format!("{} {} {}", r.method, r.path, p("grant_type")));
                match (r.method.as_str(), r.path.as_str()) {
                    ("GET", "/authorize") => {
                        assert_eq!((p("client_id").as_str(), p("response_type").as_str(), p("code_challenge_method").as_str()), ("test-client", "code", "S256"));
                        assert_eq!(p("redirect_uri"), redirect2);
                        challenge_seen = p("code_challenge");
                        let to = format!("{redirect2}?code=CODE1&state={}", p("state"));
                        reply(&mut s, "302 Found", &format!("Location: {to}\r\n"), "");
                    }
                    ("POST", "/token") if p("grant_type") == "authorization_code" => {
                        let ok = p("code") == "CODE1" && p("client_id") == "test-client" && p("redirect_uri") == redirect2 && challenge(&p("code_verifier")) == challenge_seen;
                        if ok {
                            reply(&mut s, "200 OK", "", r#"{"access_token":"access-1","refresh_token":"refresh-1","expires_in":21600,"token_type":"Bearer"}"#);
                        } else {
                            reply(&mut s, "400 Bad Request", "", r#"{"error":"invalid_grant"}"#);
                        }
                    }
                    ("POST", "/token") => match p("refresh_token").as_str() {
                        "refresh-1" => reply(&mut s, "200 OK", "", r#"{"access_token":"access-2","refresh_token":"refresh-2","expires_in":3600,"token_type":"bearer"}"#),
                        "refresh-2" => reply(&mut s, "200 OK", "", r#"{"access_token":"access-3","expires_in":3600}"#),
                        _ => reply(&mut s, "400 Bad Request", "", r#"{"error":"invalid_grant"}"#),
                    },
                    ("POST", "/revoke") => {
                        log2.lock().unwrap().push(format!("revoked {} {}", p("token_type_hint"), p("token")));
                        reply(&mut s, "200 OK", "", "");
                    }
                    _ => reply(&mut s, "404 Not Found", "", ""),
                }
            }
        });
        let server = Server {
            authorize: format!("{base}/authorize"),
            token: format!("{base}/token"),
            revoke: format!("{base}/revoke"),
            client_id: "test-client".into(),
            redirect: redirect.into(),
        };
        (server, log)
    }

    fn free_port() -> u16 {
        TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
    }

    /// A "browser" that follows the authorization page's redirect back to the app.
    fn browser(url: &str) -> Res<()> {
        let url = url.to_string();
        thread::spawn(move || {
            let _ = ureq::get(&url).call();
        });
        Ok(())
    }

    fn get(url: &str) -> (u16, String) {
        let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).build().into();
        let mut r = agent.get(url).call().unwrap();
        (r.status().as_u16(), r.body_mut().read_to_string().unwrap_or_default())
    }

    #[test]
    fn browser_sign_in_end_to_end() {
        let _s = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let redirect = format!("http://127.0.0.1:{}/callback", free_port());
        let (server, log) = mock(&redirect);
        let s = login(&server, &browser, ("signed in", "failed")).unwrap();
        assert_eq!((s.access.as_str(), s.refresh.as_str()), ("access-1", "refresh-1"));
        assert!(log.lock().unwrap().iter().any(|l| l == "POST /token authorization_code"));
        assert!(!busy());
    }

    #[test]
    fn forged_or_stray_callbacks_are_refused() {
        let _s = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let port = free_port();
        let redirect = format!("http://127.0.0.1:{port}/callback");
        let (server, _) = mock(&redirect);
        // first a forged callback with a wrong state and a stray request, then the real one
        let open = move |url: &str| {
            let url = url.to_string();
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(200));
                assert_eq!(get(&format!("http://127.0.0.1:{port}/callback?code=EVIL&state=wrong")).0, 400);
                assert_eq!(get(&format!("http://127.0.0.1:{port}/favicon.ico")).0, 404);
                let _ = ureq::get(&url).call();
            });
            Ok(())
        };
        assert_eq!(login(&server, &open, ("ok", "no")).unwrap().access, "access-1");
    }

    #[test]
    fn denied_cancelled_busy_port_and_unconfigured() {
        let _s = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let port = free_port();
        let redirect = format!("http://127.0.0.1:{port}/callback");
        let (server, _) = mock(&redirect);
        // the user presses "Cancel" on Nexus Mods
        let deny = move |url: &str| {
            let state = url::Url::parse(url).unwrap().query_pairs().find(|(k, _)| k == "state").unwrap().1.to_string();
            thread::spawn(move || get(&format!("http://127.0.0.1:{port}/callback?error=access_denied&state={state}")));
            Ok(())
        };
        assert_eq!(login(&server, &deny, ("ok", "no")).err().map(|e| e.code), Some("login_denied".into()));
        // the user cancels in the app; meanwhile a second sign-in is refused
        let h = thread::spawn(move || {
            let s = Server { redirect: format!("http://127.0.0.1:{port}/callback"), ..mock(&redirect).0 };
            login(&s, &|_| Ok(()), ("ok", "no"))
        });
        while !busy() {
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(login(&server, &|_| Ok(()), ("", "")).err().map(|e| e.code), Some("login_busy".into()));
        cancel();
        assert_eq!(h.join().unwrap().err().map(|e| e.code), Some("login_cancelled".into()));
        // the port is taken
        let _taken = TcpListener::bind(("127.0.0.1", port)).unwrap();
        assert_eq!(login(&server, &|_| Ok(()), ("", "")).err().map(|e| e.code), Some("login_port".into()));
        // not registered yet, or a redirect URI that isn't loopback
        let none = Server { client_id: String::new(), ..Server::nexus() };
        assert_eq!(login(&none, &|_| Ok(()), ("", "")).err().map(|e| e.code), Some("oauth_unconfigured".into()));
        let remote = Server { client_id: "x".into(), redirect: "https://example.com/cb".into(), ..Server::nexus() };
        assert_eq!(login(&remote, &|_| Ok(()), ("", "")).err().map(|e| e.code), Some("login_failed".into()));
    }

    #[test]
    fn refresh_rotation_expiry_and_sign_out() {
        let dir = tempfile::tempdir().unwrap();
        let shared: Shared = Arc::new(Mutex::new(Store::open(dir.path().to_path_buf())));
        let (server, log) = mock("http://127.0.0.1:9/callback");
        assert_eq!(access_token_with(&shared, &server).err().map(|e| e.code), Some("need_login".into()));
        // a restored session refreshes on first use; the rotated refresh token is stored
        lock(&shared).session = Some(Session::restored("refresh-1".into()));
        assert_eq!(access_token_with(&shared, &server).unwrap(), "access-2");
        assert_eq!(platform::secret_get(dir.path()).as_deref(), Some("refresh-2"));
        assert_eq!(access_token_with(&shared, &server).unwrap(), "access-2"); // still valid: no request
        expire(&shared);
        assert_eq!(access_token_with(&shared, &server).unwrap(), "access-3"); // no rotation this time
        assert_eq!(lock(&shared).session.as_ref().unwrap().refresh, "refresh-2");
        // revoked on the website: the refresh is refused and the app signs out
        lock(&shared).session = Some(Session::restored("revoked".into()));
        assert_eq!(access_token_with(&shared, &server).err().map(|e| e.code), Some("session_expired".into()));
        assert!(lock(&shared).session.is_none() && platform::secret_get(dir.path()).is_none());
        // revocation sends both tokens
        revoke(&server, &Session { access: "A".into(), refresh: "R".into(), expires_at: 0.0 });
        let l = log.lock().unwrap();
        assert!(l.contains(&"revoked refresh_token R".to_string()) && l.contains(&"revoked access_token A".to_string()));
        platform::secret_delete(dir.path());
    }
}
