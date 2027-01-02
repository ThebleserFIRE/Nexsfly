//! Versioni nuove: le cerca tra le pubblicazioni del progetto su GitHub, le scarica e le installa.
use crate::core::Core;
use sha2::Digest;
use std::io::Read;
use std::sync::Arc;

/// "utente/progetto". Vuoto: il progetto non e' ancora pubblicato e l'app non cerca niente.
pub const REPO: &str = match option_env!("NEXSFLY_REPO") { Some(r) => r, None => "" };
#[derive(Clone, Default, Debug)]
pub struct New { pub ver: String, url: String, sha: String, /// da 0 a 1 mentre scarica
    pub got: Option<f32>, pub err: bool }

fn repo() -> String {
    #[cfg(feature = "test")]
    if let Ok(r) = std::env::var("SCENA_REPO") { return r }
    REPO.into()
}
fn api() -> String {
    #[cfg(feature = "test")]
    if let Ok(b) = std::env::var("SCENA_API") { return b }
    "https://api.github.com".into()
}
fn newer(a: &str, b: &str) -> bool {
    let n = |s: &str| s.trim_start_matches(['v', 'V']).split('.').map(|x| x.chars().take_while(char::is_ascii_digit).collect::<String>().parse::<u32>().unwrap_or(0)).chain([0, 0, 0]).take(3).collect::<Vec<_>>();
    n(a) > n(b)
}
pub fn on() -> bool { !repo().is_empty() }
/// C'e' una versione piu' nuova di questa? Serve il programma di installazione con la sua impronta: senza, non la propone.
pub fn check(c: &Core) -> Result<Option<New>, ()> {
    let r = repo();
    if r.is_empty() { return Ok(None) }
    let j: serde_json::Value = c.api.agent().get(&format!("{}/repos/{r}/releases/latest", api())).set("User-Agent", concat!("Nexsfly/", env!("CARGO_PKG_VERSION"))).set("Accept", "application/vnd.github+json").call().map_err(|_| ())?.into_json().map_err(|_| ())?;
    Ok(read(&j, &r, env!("CARGO_PKG_VERSION")))
}
fn read(j: &serde_json::Value, repo: &str, mine: &str) -> Option<New> {
    let ver = j["tag_name"].as_str()?.trim_start_matches(['v', 'V']).to_owned();
    if !newer(&ver, mine) || j["draft"] == true || j["prerelease"] == true { return None }
    let a = j["assets"].as_array()?.iter().find(|a| a["name"].as_str().is_some_and(|n| n.to_lowercase().ends_with(".exe")))?;
    let (url, sha) = (a["browser_download_url"].as_str()?, a["digest"].as_str()?.strip_prefix("sha256:")?);
    // solo dal nostro progetto
    if !url.starts_with(&format!("https://github.com/{repo}/releases/download/")) || sha.len() != 64 { return None }
    Some(New { ver, url: url.into(), sha: sha.to_lowercase(), ..Default::default() })
}
/// Scarica, controlla che sia proprio il file pubblicato, lo avvia e si chiude: l'installatore riapre l'app.
pub fn install(c: &Arc<Core>) {
    let Some(n) = c.lock().upd.clone().filter(|n| n.got.is_none()) else { return };
    c.lock().upd = Some(New { got: Some(0.0), err: false, ..n.clone() });
    c.job(move |c| {
        let r = fetch(c, &n);
        match r {
            Some(p) => {
                c.listen_end();
                if std::process::Command::new(&p).args(["/S", "/RIAVVIA"]).spawn().is_ok() { if let Some(x) = c.ctx.get() { x.send_viewport_cmd(eframe::egui::ViewportCommand::Close); x.request_repaint(); } } else { c.lock().upd = Some(New { err: true, ..n.clone() }) }
            }
            None => c.lock().upd = Some(New { err: true, ..n.clone() }),
        }
    });
}
fn fetch(c: &Arc<Core>, n: &New) -> Option<std::path::PathBuf> {
    let r = ureq::AgentBuilder::new().timeout_connect(std::time::Duration::from_secs(10)).timeout_read(std::time::Duration::from_secs(30)).build().get(&n.url).call().ok()?;
    let all = r.header("Content-Length").and_then(|v| v.parse::<usize>().ok()).unwrap_or(5_000_000).max(1);
    let (mut b, mut buf, mut rd) = (vec![], [0u8; 65536], r.into_reader().take(80_000_000));
    loop {
        let k = rd.read(&mut buf).ok()?;
        if k == 0 { break }
        b.extend_from_slice(&buf[..k]);
        if let Some(u) = &mut c.lock().upd { u.got = Some((b.len() as f32 / all as f32).min(1.0)) }
        c.wake();
    }
    if sha2::Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect::<String>() != n.sha { return None }
    let d = std::env::temp_dir().join(format!("nexsfly-{}", crate::api::random(9)));
    std::fs::create_dir_all(&d).ok()?;
    let p = d.join("Nexsfly Setup.exe");
    std::fs::write(&p, b).ok()?;
    Some(p)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versioni() {
        assert!(newer("3.10.0", "3.9.9") && newer("v4", "3.9") && !newer("3.2.0", "3.2.0") && !newer("3.1.9", "3.2"));
        let j = |u: &str, d: &str| serde_json::json!({"tag_name": "v9.0.0", "assets": [{"name": "Nexsfly.Setup.exe", "browser_download_url": u, "digest": d}]});
        let h = format!("sha256:{}", "a".repeat(64));
        assert!(read(&j("https://github.com/a/b/releases/download/v9/x.exe", &h), "a/b", "3.2.0").is_some());
        assert!(read(&j("https://altro.com/x.exe", &h), "a/b", "3.2.0").is_none());
        assert!(read(&j("https://github.com/a/b/releases/download/v9/x.exe", ""), "a/b", "3.2.0").is_none());
    }
}
