//! Nexus Mods: GraphQL v2 for public mod info (no sign-in needed) and REST v1 for the
//! account and downloads (OAuth access token of the signed-in user, see oauth.rs).

use crate::store::{Msg, Res};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

pub const GAME: &str = "stateofdecay2";
pub const APP: &str = "SoD2ModManager";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const GQL: &str = "https://api.nexusmods.com/v2/graphql";
const V1: &str = "https://api.nexusmods.com/v1";
const MOD_FIELDS: &str = "modId name summary description version author pictureUrl thumbnailUrl endorsements downloads \
                          updatedAt createdAt modCategory { name } uploader { name }";
const CARD_FIELDS: &str = "modId name summary version author thumbnailUrl pictureUrl endorsements downloads updatedAt modCategory { name }";

pub(crate) fn agent(timeout_secs: Option<u64>) -> ureq::Agent {
    ureq::Agent::config_builder()
        .user_agent(format!("{APP}/{VERSION}"))
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_global(timeout_secs.map(Duration::from_secs))
        .build()
        .into()
}

pub(crate) fn map_err(e: ureq::Error) -> Msg {
    match e {
        ureq::Error::StatusCode(401) => Msg::new("nexus_auth"),
        ureq::Error::StatusCode(403) => Msg::new("nexus_forbidden"),
        ureq::Error::StatusCode(404) => Msg::new("nexus_404"),
        ureq::Error::StatusCode(429) => Msg::new("nexus_rate"),
        ureq::Error::StatusCode(code) => Msg::with("nexus_http", json!({ "code": code })),
        other => Msg::with("nexus_offline", json!({ "detail": other.to_string() })),
    }
}

/// GET a REST v1 endpoint as the signed-in user. Only called with api.nexusmods.com URLs,
/// so the token never goes anywhere else.
fn get_json(url: &str, token: &str) -> Res<Value> {
    let mut resp = agent(Some(30))
        .get(url)
        .header("Authorization", format!("Bearer {token}"))
        .header("Application-Name", APP)
        .header("Application-Version", VERSION)
        .call()
        .map_err(map_err)?;
    resp.body_mut().with_config().limit(64 << 20).read_json().map_err(map_err)
}

pub fn gql(query: &str, vars: Value) -> Res<Value> {
    let mut resp = agent(Some(30))
        .post(GQL)
        .header("Application-Name", APP)
        .header("Application-Version", VERSION)
        .send_json(json!({ "query": query, "variables": vars }))
        .map_err(map_err)?;
    let v: Value = resp.body_mut().with_config().limit(64 << 20).read_json().map_err(map_err)?;
    if let Some(e) = v["errors"].get(0) {
        return Err(Msg::with("nexus", json!({ "detail": e["message"].as_str().unwrap_or("?") })));
    }
    Ok(v["data"].clone())
}

/// {modId: info} for several mods in one request.
pub fn mods(ids: &[u64]) -> Res<HashMap<u64, Value>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let list: Vec<String> = ids.iter().map(|i| format!("{{gameDomain: \"{GAME}\", modId: {i}}}")).collect();
    let q = format!("{{ legacyModsByDomain(ids: [{}]) {{ nodes {{ {MOD_FIELDS} }} }} }}", list.join(","));
    let data = gql(&q, json!({}))?;
    Ok(data["legacyModsByDomain"]["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| Some((n["modId"].as_u64()?, n.clone())))
        .collect())
}

pub fn search(text: &str, sort: &str, offset: u64) -> Res<Value> {
    let field = match sort {
        "downloads" => "downloads",
        "new" => "createdAt",
        "updated" => "updatedAt",
        _ => "endorsements",
    };
    let mut filter = format!("gameDomainName: {{value: \"{GAME}\", op: EQUALS}}");
    let mut args = String::from("$o: Int");
    let mut vars = json!({ "o": offset });
    let text: String = text.trim().chars().take(100).collect();
    if !text.is_empty() {
        filter.push_str(", name: {value: $q, op: WILDCARD}");
        args.push_str(", $q: String!");
        vars["q"] = json!(text);
    }
    let q = format!(
        "query({args}) {{ mods(filter: {{{filter}}}, sort: [{{{field}: {{direction: DESC}}}}], count: 24, offset: $o) \
         {{ totalCount nodes {{ {CARD_FIELDS} }} }} }}"
    );
    Ok(gql(&q, vars)?["mods"].clone())
}

/// Account name, Premium status and avatar of the signed-in user.
pub fn validate(token: &str) -> Res<Value> {
    let v = get_json(&format!("{V1}/users/validate.json"), token)?;
    Ok(json!({ "name": v["name"], "premium": v["is_premium"].as_bool().unwrap_or(false), "avatar": v["profile_url"] }))
}

pub struct Nxm {
    pub mod_id: u64,
    pub file_id: u64,
    pub auth: Option<(String, String)>, // download key + expires from the website (free accounts)
}

pub fn is_ours(url: &str) -> bool {
    url.to_ascii_lowercase().starts_with(&format!("nxm://{GAME}/"))
}

/// nxm://stateofdecay2/mods/140/files/9999?key=..&expires=..&user_id=..
pub fn parse_nxm(url: &str) -> Res<Nxm> {
    let other = || Msg::new("nxm_other");
    if !is_ours(url) {
        return Err(other());
    }
    let rest = &url[6..];
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();
    let [_, "mods", m, "files", f] = parts.as_slice() else { return Err(other()) };
    let (mod_id, file_id) = (m.parse().map_err(|_| other())?, f.parse().map_err(|_| other())?);
    let param = |name: &str| {
        query
            .split('&')
            .filter_map(|kv| kv.split_once('='))
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.to_string())
            .filter(|v| v.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.~%".contains(&b)))
    };
    let auth = param("key").zip(param("expires"));
    Ok(Nxm { mod_id, file_id, auth })
}

pub fn file_info(token: &str, mod_id: u64, file_id: u64) -> Res<Value> {
    get_json(&format!("{V1}/games/{GAME}/mods/{mod_id}/files/{file_id}.json"), token)
}

/// The file a one-click download should take: the primary file, or the only MAIN file.
/// None when the author offers several main files to choose from.
pub fn main_file(token: &str, mod_id: u64) -> Res<Option<u64>> {
    let v = get_json(&format!("{V1}/games/{GAME}/mods/{mod_id}/files.json?category=main"), token)?;
    let files = v["files"].as_array().cloned().unwrap_or_default();
    if let Some(p) = files.iter().find(|f| f["is_primary"].as_bool() == Some(true)) {
        return Ok(p["file_id"].as_u64());
    }
    let mains: Vec<&Value> = files.iter().filter(|f| f["category_name"].as_str() == Some("MAIN")).collect();
    Ok(if mains.len() == 1 { mains[0]["file_id"].as_u64() } else { None })
}

pub fn download_links(token: &str, mod_id: u64, file_id: u64, auth: Option<&(String, String)>) -> Res<Vec<String>> {
    let mut url = format!("{V1}/games/{GAME}/mods/{mod_id}/files/{file_id}/download_link.json");
    if let Some((k, e)) = auth {
        url.push_str(&format!("?key={k}&expires={e}"));
    }
    let v = get_json(&url, token)?;
    Ok(v.as_array().into_iter().flatten().filter_map(|l| l["URI"].as_str().map(String::from)).collect())
}

/// Percent-encodes what http::Uri refuses (CDN links can contain spaces).
fn encode_url(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~:/?#[]@!$&'()*+,;=%".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

pub fn download(uri: &str, dest: &Path, mut progress: impl FnMut(u8)) -> Res<()> {
    let uri = encode_url(uri);
    if !uri.starts_with("https://") {
        return Err(Msg::new("bad_download"));
    }
    let resp = agent(None).get(&uri).call().map_err(map_err)?;
    let total: u64 = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok()?.parse().ok())
        .unwrap_or(0);
    let mut reader = resp.into_body().into_reader();
    let mut file = std::fs::File::create(dest)?;
    let (mut buf, mut done, mut last) = (vec![0u8; 1 << 16], 0u64, 0u8);
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])?;
        done += n as u64;
        if total > 0 {
            let p = (done * 100 / total).min(100) as u8;
            if p != last {
                last = p;
                progress(p);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nxm_links() {
        let l = parse_nxm("nxm://stateofdecay2/mods/140/files/9999?key=abc-1&expires=1700000000&user_id=5").unwrap();
        assert_eq!((l.mod_id, l.file_id), (140, 9999));
        assert_eq!(l.auth, Some(("abc-1".into(), "1700000000".into())));
        assert!(parse_nxm("nxm://StateOfDecay2/mods/1/files/2").unwrap().auth.is_none());
        assert_eq!(parse_nxm("nxm://skyrimspecialedition/mods/1/files/2").err(), Some(Msg::new("nxm_other")));
        assert!(parse_nxm("nxm://stateofdecay2/mods/x/files/2").is_err());
        assert!(parse_nxm("nxm://stateofdecay2/mods/1/files/2?key=a\"b&expires=1").unwrap().auth.is_none());
    }

    #[test]
    fn errors() {
        assert_eq!(map_err(ureq::Error::StatusCode(401)).code, "nexus_auth"); // token rejected: refresh / sign in again
        assert_eq!(map_err(ureq::Error::StatusCode(429)).code, "nexus_rate");
        assert_eq!(map_err(ureq::Error::StatusCode(502)).args["code"], 502);
    }

    #[test]
    fn url_encoding() {
        assert_eq!(encode_url("https://cf.example/a b/ç.zip?x=1"), "https://cf.example/a%20b/%C3%A7.zip?x=1");
    }
}
