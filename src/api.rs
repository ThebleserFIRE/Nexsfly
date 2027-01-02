//! Accesso a Spotify (PKCE) e Web API.
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Digest;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const REDIRECT: &str = "http://127.0.0.1:8990/callback";
const SCOPE: &str = "user-read-playback-state user-modify-playback-state user-read-currently-playing playlist-read-private user-library-read user-top-read user-read-recently-played user-library-modify playlist-modify-private playlist-modify-public";

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Tok {
    pub cid: String,
    access: String,
    refresh: String,
    exp: u64,
    #[serde(default)]
    scope: String,
}
#[derive(Debug, Clone, Default)]
pub struct Err {
    pub code: u16,
    pub auth: bool,
    /// secondi da aspettare, quando Spotify lo chiede
    pub wait: u64,
}
pub struct Api {
    ag: ureq::Agent,
    tok: Mutex<Tok>,
    /// quello che la finestra chiede di continuo (collegato, Client ID, permessi), a parte: `tok` resta occupato mentre si rinnova l'accesso
    who: Mutex<(bool, String, bool)>,
    /// fino a quando non chiedere: "" vale per tutto, le altre voci per un solo tipo di richiesta
    wait: Mutex<HashMap<String, u64>>,
}
fn who(t: &Tok) -> (bool, String, bool) { (!t.refresh.is_empty(), t.cid.clone(), t.scope.contains("playlist-modify-private")) }
fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}
fn base(real: &str) -> String {
    #[cfg(feature = "test")]
    if let Ok(b) = std::env::var("SCENA_API") {
        return real.replace("https://api.spotify.com", &b).replace("https://accounts.spotify.com", &b).replace("https://lrclib.net", &b);
    }
    real.to_owned()
}
pub fn random(n: usize) -> String {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).expect("numeri casuali");
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}
pub fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
pub fn dec(s: &str) -> String {
    let b = s.as_bytes();
    let (mut o, mut i) = (vec![], 0);
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                if let Some(v) = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    o.push(v);
                    i += 2;
                }
            }
            b'+' => o.push(b' '),
            c => o.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&o).into_owned()
}

fn waits() -> HashMap<String, u64> {
    std::fs::read(crate::cfg::dir().join("attese.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
/// Cartella delle risposte tenute. La prima volta butta quelle vecchie e, se sono tante, le meno recenti.
fn shelf() -> std::path::PathBuf {
    static ONCE: std::sync::Once = std::sync::Once::new();
    let d = crate::cfg::dir().join("risposte");
    ONCE.call_once(|| {
        let mut v: Vec<_> = std::fs::read_dir(&d).into_iter().flatten().flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
        v.sort_by(|a, b| b.0.cmp(&a.0));
        for (i, (t, p)) in v.iter().enumerate() {
            if i >= 300 || t.elapsed().is_ok_and(|e| e.as_secs() > 40 * 86400) { let _ = std::fs::remove_file(p); }
        }
    });
    let _ = std::fs::create_dir_all(&d);
    d
}
/// Toglie gli elenchi di Paesi: lunghi e mai usati.
fn slim(v: &mut Value) {
    match v {
        Value::Array(a) => a.iter_mut().for_each(slim),
        Value::Object(o) => { o.remove("available_markets"); o.values_mut().for_each(slim) }
        _ => {}
    }
}
/// Tipo di richiesta: Spotify conta a parte la ricerca, gli artisti, gli album...
fn family(m: &str, path: &str) -> String {
    let p = path.split('?').next().unwrap_or("");
    let v: Vec<&str> = p.trim_matches('/').split('/').collect();
    let p = if v.len() > 1 && ["artists", "albums", "playlists"].contains(&v[0]) { std::iter::once(v[0]).chain(["*"]).chain(v[2..].iter().copied()).collect::<Vec<_>>().join("/") } else { v.join("/") };
    format!("{} {p}", if m == "GET" { "leggi" } else { "scrivi" })
}

/// Su Windows i dati di accesso sono cifrati per questo utente (DPAPI).
#[cfg(windows)]
fn seal(data: &[u8], open: bool) -> Option<Vec<u8>> {
    use windows::Win32::{Foundation::*, Security::Cryptography::*};
    unsafe {
        let i = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
        let mut o = CRYPT_INTEGER_BLOB::default();
        if open {
            CryptUnprotectData(&i, None, None, None, None, 1, &mut o).ok()?
        } else {
            CryptProtectData(&i, None, None, None, None, 1, &mut o).ok()?
        }
        let v = std::slice::from_raw_parts(o.pbData, o.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(o.pbData as _)));
        Some(v)
    }
}
#[cfg(not(windows))]
fn seal(data: &[u8], _: bool) -> Option<Vec<u8>> {
    Some(data.to_vec())
}
fn file() -> std::path::PathBuf {
    crate::cfg::dir().join("accesso.bin")
}

impl Api {
    pub fn new() -> Self {
        let tok = std::fs::read(file()).ok().and_then(|b| seal(&b, true)).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { ag: ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(8)).timeout(Duration::from_secs(20)).build(), who: Mutex::new(who(&tok)), tok: Mutex::new(tok), wait: Mutex::new(waits()) }
    }
    pub fn agent(&self) -> &ureq::Agent {
        &self.ag
    }
    pub fn logged(&self) -> bool {
        self.who.lock().unwrap().0
    }
    pub fn cid(&self) -> String {
        self.who.lock().unwrap().1.clone()
    }
    /// L'accesso permette di cambiare preferiti e playlist?
    pub fn can_edit(&self) -> bool {
        self.who.lock().unwrap().2
    }
    pub fn logout(&self) {
        let mut t = self.tok.lock().unwrap();
        *t = Tok { cid: t.cid.clone(), ..Default::default() };
        save(&t);
        *self.who.lock().unwrap() = who(&t);
        drop(t);
        self.forget();
    }
    fn token(&self, t: &mut Tok, form: &[(&str, &str)]) -> Result<(), Err> {
        let j: Value = match self.ag.post(&base("https://accounts.spotify.com/api/token")).send_form(form) {
            Ok(r) => r.into_json().map_err(|_| Err::default())?,
            Result::Err(ureq::Error::Status(c, _)) => return Result::Err(Err { code: c, auth: c < 500 && c != 429, wait: 0 }),
            Result::Err(_) => return Result::Err(Err::default()),
        };
        t.access = j["access_token"].as_str().unwrap_or("").into();
        t.exp = now() + j["expires_in"].as_u64().unwrap_or(3600).saturating_sub(60);
        if let Some(s) = j["scope"].as_str() {
            t.scope = s.into();
        }
        if let Some(r) = j["refresh_token"].as_str() {
            t.refresh = r.into();
        }
        save(t);
        Ok(())
    }
    fn access(&self, force: bool) -> Result<String, Err> {
        let mut t = self.tok.lock().unwrap();
        if t.refresh.is_empty() {
            return Result::Err(Err { code: 401, auth: true, wait: 0 });
        }
        if force || now() >= t.exp {
            let (c, r) = (t.cid.clone(), t.refresh.clone());
            self.token(&mut t, &[("client_id", &c), ("grant_type", "refresh_token"), ("refresh_token", &r)])?;
            *self.who.lock().unwrap() = who(&t);
        }
        Ok(t.access.clone())
    }
    pub fn get(&self, p: &str) -> Result<Value, Err> {
        self.call("GET", p, None)
    }
    /// Come `get`, ma tiene la risposta sul PC per `ttl` secondi: Spotify da' a ogni persona un numero limitato di richieste.
    /// Se Spotify non risponde va bene anche una risposta piu' vecchia.
    pub fn keep(&self, p: &str, ttl: u64) -> Result<Value, Err> {
        let f = shelf().join(format!("{}.json", &sha2::Sha256::digest(p.as_bytes()).iter().take(12).map(|b| format!("{b:02x}")).collect::<String>()));
        let old = std::fs::read(&f).ok().and_then(|b| serde_json::from_slice::<(u64, Value)>(&b).ok()).filter(|o| o.0 <= now());
        if let Some(o) = old.as_ref().filter(|o| now() - o.0 < ttl) { return Ok(o.1.clone()) }
        match self.get(p) {
            Ok(mut j) => {
                slim(&mut j);
                let _ = serde_json::to_vec(&(now(), &j)).map(|b| std::fs::write(&f, b));
                Ok(j)
            }
            Result::Err(e) => match old { Some(o) if !e.auth && e.code != 403 && e.code != 404 => Ok(o.1), _ => Result::Err(e) },
        }
    }
    /// Account cambiato: via le risposte tenute e le attese.
    fn forget(&self) {
        self.wait.lock().unwrap().clear();
        let _ = std::fs::remove_file(crate::cfg::dir().join("attese.json"));
        let _ = std::fs::remove_dir_all(shelf());
    }
    pub fn call(&self, m: &str, path: &str, body: Option<Value>) -> Result<Value, Err> {
        let fam = family(m, path);
        if let Some(wait) = { let w = self.wait.lock().unwrap(); ["", &fam].iter().filter_map(|k| w.get(*k)?.checked_sub(now())).filter(|s| *s > 0).max() } {
            return Result::Err(Err { code: 429, auth: false, wait });
        }
        for attempt in 0..2 {
            let a = self.access(attempt > 0)?;
            let rq = self.ag.request(m, &base(&format!("https://api.spotify.com/v1{path}"))).set("Authorization", &format!("Bearer {a}"));
            let rs = match &body {
                Some(b) => rq.send_json(b.clone()),
                None if m == "GET" => rq.call(),
                None => rq.set("Content-Length", "0").send_bytes(&[]),
            };
            return match rs {
                Ok(r) if r.status() == 204 || m != "GET" => Ok(Value::Null),
                Ok(r) => r.into_json().map_err(|_| Err::default()),
                Result::Err(ureq::Error::Status(401, _)) if attempt == 0 => continue,
                Result::Err(ureq::Error::Status(c, r)) => {
                    let mut wait = 0;
                    if c == 429 {
                        wait = r.header("Retry-After").and_then(|v| v.parse().ok()).unwrap_or(5u64).max(1);
                        // scorta finita: riguarda solo questo tipo di richiesta, il resto continua a funzionare
                        let own = wait > 120 || r.into_string().is_ok_and(|b| b.contains("QUOTA_EXCEEDED"));
                        let mut w = self.wait.lock().unwrap();
                        w.retain(|_, t| *t > now());
                        w.insert(if own { fam.clone() } else { String::new() }, now() + wait);
                        let _ = serde_json::to_vec(&*w).map(|b| std::fs::write(crate::cfg::dir().join("attese.json"), b));
                    }
                    Result::Err(Err { code: c, auth: c == 401, wait })
                }
                Result::Err(_) => Result::Err(Err::default()),
            };
        }
        unreachable!()
    }
    /// Apre il browser, aspetta il ritorno su 127.0.0.1:8990 e salva l'accesso.
    pub fn login(&self, cid: &str, stop: &std::sync::atomic::AtomicBool) -> Result<(), String> {
        if cid.len() != 32 || !cid.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Result::Err("Il Client ID è fatto di 32 lettere e numeri: ricopialo dalla dashboard.".into());
        }
        let l = std::net::TcpListener::bind("127.0.0.1:8990").map_err(|_| "La porta 8990 è occupata: chiudi la vecchia Nexsfly e riprova.")?;
        l.set_nonblocking(true).map_err(|e| e.to_string())?;
        let (ver, st) = (random(48), random(18));
        let ch = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(ver.as_bytes()));
        open_url(&base(&format!("https://accounts.spotify.com/authorize?client_id={cid}&response_type=code&redirect_uri={}&scope={}&code_challenge_method=S256&code_challenge={ch}&state={st}", enc(REDIRECT), enc(SCOPE))));
        let end = Instant::now() + Duration::from_secs(300);
        while Instant::now() < end && !stop.load(std::sync::atomic::Ordering::Relaxed) {
            let Ok((mut s, _)) = l.accept() else {
                std::thread::sleep(Duration::from_millis(80));
                continue;
            };
            let _ = s.set_nonblocking(false);
            let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
            let mut b = [0u8; 4096];
            let n = s.read(&mut b).unwrap_or(0);
            let rq = String::from_utf8_lossy(&b[..n]).into_owned();
            let path = rq.split(' ').nth(1).unwrap_or("").to_owned();
            let q = |k: &str| path.split_once('?').and_then(|(_, q)| q.split('&').find_map(|p| p.strip_prefix(&format!("{k}=")).map(dec)));
            let mine = path.starts_with("/callback") && q("state").as_deref() == Some(&st);
            let res = match (mine, q("code")) {
                (false, _) => None,
                (true, None) => Some(Result::Err("Accesso annullato, riprova.".to_owned())),
                (true, Some(code)) => {
                    let mut t = Tok { cid: cid.into(), ..Default::default() };
                    let r = self.token(&mut t, &[("client_id", cid), ("grant_type", "authorization_code"), ("code", &code), ("redirect_uri", REDIRECT), ("code_verifier", &ver)]);
                    Some(match r {
                        Ok(()) => {
                            let w = who(&t);
                            *self.tok.lock().unwrap() = t;
                            *self.who.lock().unwrap() = w;
                            self.forget();
                            Ok(())
                        }
                        _ => Result::Err("Spotify non ha accettato l'accesso: controlla Client ID e Redirect URI.".to_owned()),
                    })
                }
            };
            let msg = match &res {
                Some(Ok(())) => "Fatto! Puoi chiudere questa scheda e tornare su Nexsfly.",
                Some(_) => "Accesso non riuscito: torna su Nexsfly e riprova.",
                None => "",
            };
            let html = format!("<!doctype html><meta charset=utf-8><title>Nexsfly</title><body style='background:#0c0e16;color:#fff;font:20px Segoe UI,sans-serif;display:grid;place-items:center;height:90vh'>{msg}");
            let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}", html.len());
            if let Some(r) = res {
                return r;
            }
        }
        Result::Err(if stop.load(std::sync::atomic::Ordering::Relaxed) { "Accesso annullato, riprova." } else { "Tempo scaduto: premi di nuovo Collega." }.into())
    }
    /// Testo da LRCLIB: a righe, intero e, quando c'e', coi tempi veri di ogni parola.
    /// Prova il titolo esatto, poi quello ripulito, poi cerca e sceglie la versione piu' vicina.
    pub fn lyrics(&self, title: &str, artist: &str, album: &str, dur: u64) -> Result<Found, ()> {
        let ask = |path: String| -> Result<Option<Value>, ()> {
            for i in 0..3 {
                match self.ag.get(&base(&format!("https://lrclib.net/api/{path}"))).set("User-Agent", concat!("Nexsfly/", env!("CARGO_PKG_VERSION"))).call() {
                    Ok(r) => return Ok(r.into_json::<Value>().ok()),
                    Result::Err(ureq::Error::Status(404 | 400, _)) => return Ok(None),
                    Result::Err(_) if i < 2 => std::thread::sleep(Duration::from_millis(900 + 900 * i)),
                    Result::Err(_) => {}
                }
            }
            Result::Err(())
        };
        let text = |j: &Value, k: &str| j[k].as_str().filter(|t| !t.trim().is_empty()).map(str::to_owned);
        let (ct, ca) = (clean(title), artist.split([',', '&', ';']).next().unwrap_or(artist).trim().to_owned());
        let secs = dur as f64 / 1000.0;
        let mut o = Found::default();
        let first = ask(format!("get?track_name={}&artist_name={}&album_name={}&duration={}", enc(title), enc(artist), enc(album), dur / 1000));
        if let Ok(Some(j)) = &first {
            o.lrc = text(j, "syncedLyrics");
            o.plain = text(j, "plainLyrics");
            o.words = text(j, "lyricsfile").and_then(|t| crate::align::parse(&t, 1.0));
            if o.words.is_some() { return Ok(o) }
        }
        let (mut best, mut exact): (Option<(f64, String)>, Option<(f64, Vec<crate::core::Line>)>) = (None, None);
        // nessuna ricerca ha risposto: non vuol dire che il testo non c'e'
        let mut failed = true;
        let tempo = quick(title);
        for q in [format!("search?track_name={}&artist_name={}", enc(&ct), enc(&ca)), format!("search?q={}", enc(&format!("{ca} {ct}")))] {
            let r = ask(q);
            failed &= r.is_err();
            let Ok(Some(j)) = r else { continue };
            for x in j.as_array().into_iter().flatten() {
                let (t, a, d) = (x["trackName"].as_str().unwrap_or(""), x["artistName"].as_str().unwrap_or(""), x["duration"].as_f64().unwrap_or(0.0));
                if !alike(&clean(t), &ct) || !alike(a, &ca) { continue }
                if o.plain.is_none() { o.plain = text(x, "plainLyrics") }
                // stessa registrazione: durata quasi uguale. Versione veloce o rallentata: i tempi si scalano
                let same = quick(t) == tempo;
                let gap = (d - secs).abs();
                let (pts, k) = if secs <= 0.0 || d <= 0.0 { (40.0, 1.0) } else if gap <= 4.0 { (gap - if same { 5.0 } else { 0.0 }, 1.0) } else if (tempo || quick(t)) && !same && (0.55..1.7).contains(&(secs / d)) { (20.0 + gap * 0.1, secs / d) } else if gap <= 12.0 && same { (12.0 + gap, 1.0) } else { continue };
                if (pts < 0.0 || k != 1.0) && exact.as_ref().is_none_or(|b| pts < b.0) {
                    if let Some(w) = text(x, "lyricsfile").and_then(|t| crate::align::parse(&t, k)) { exact = Some((pts, w)) }
                }
                let Some(l) = text(x, "syncedLyrics") else { continue };
                if best.as_ref().is_none_or(|b| pts < b.0) { best = Some((pts, if k == 1.0 { l } else { scale(&l, k) })) }
            }
            if exact.as_ref().is_some_and(|b| b.0 < 0.0) { break }
        }
        o.words = exact.map(|e| e.1);
        if o.lrc.is_none() { o.lrc = best.map(|b| b.1) }
        if failed && o.lrc.is_none() && o.words.is_none() && o.plain.is_none() { return Result::Err(()) }
        Ok(o)
    }
}
#[derive(Default)]
pub struct Found {
    pub lrc: Option<String>,
    pub plain: Option<String>,
    pub words: Option<Vec<crate::core::Line>>,
}
/// Toglie dal titolo quello che il player aggiunge: "(feat. X)", "- Remastered 2011", "(Speed Up)".
fn clean(t: &str) -> String {
    const NOISE: [&str; 26] = ["feat", "ft.", "with ", "con ", "remaster", "version", "versione", "edit", "live", "mono", "stereo", "deluxe", "bonus", "explicit", "sped", "speed", "slow", "nightcore", "reverb", "acoustic", "mix", "prod", "official", "anniversary", "from ", "ultra"];
    let noisy = |x: &str| { let x = x.to_lowercase(); NOISE.iter().any(|n| x.contains(n)) };
    let mut o = String::new();
    let mut rest = t;
    while let Some(i) = rest.find(['(', '[']) {
        let end = if rest[i..].starts_with('(') { ')' } else { ']' };
        let Some(j) = rest[i..].find(end) else { break };
        o += if noisy(&rest[i..i + j]) { rest[..i].trim_end() } else { &rest[..i + j + 1] };
        rest = &rest[i + j + 1..];
    }
    o += rest;
    if let Some(i) = o.find(" - ").filter(|i| noisy(&o[i + 3..])) { o.truncate(i) }
    let low = o.to_lowercase();
    if low.len() == o.len() { if let Some(i) = [" feat", " ft."].iter().filter_map(|k| low.find(k)).min() { o.truncate(i) } }
    let o = o.trim();
    if o.is_empty() { t.trim().into() } else { o.into() }
}
/// Versione accelerata o rallentata?
fn quick(t: &str) -> bool {
    let t = t.to_lowercase();
    ["sped", "speed up", "slowed", "nightcore", "speed-up"].iter().any(|k| t.contains(k))
}
fn alike(a: &str, b: &str) -> bool {
    let n = |x: &str| x.to_lowercase().chars().filter(|c| c.is_alphanumeric()).map(|c| match c { 'à' | 'á' | 'â' | 'ä' => 'a', 'è' | 'é' | 'ê' | 'ë' => 'e', 'ì' | 'í' | 'î' | 'ï' => 'i', 'ò' | 'ó' | 'ô' | 'ö' | 'ø' => 'o', 'ù' | 'ú' | 'û' | 'ü' => 'u', 'ё' => 'е', c => c }).collect::<String>();
    let (a, b) = (n(a), n(b));
    !a.is_empty() && !b.is_empty() && (a == b || a.contains(&b) || b.contains(&a))
}
/// Moltiplica tutti i tempi di un testo LRC.
fn scale(l: &str, k: f64) -> String {
    let mut o = String::new();
    for r in l.lines() {
        let mut rest = r;
        while let Some(i) = rest.find(['[', '<']) {
            let end = if rest[i..].starts_with('[') { ']' } else { '>' };
            let Some(j) = rest[i..].find(end) else { break };
            let t = rest[i + 1..i + j].split_once(':').and_then(|(m, s)| Some(m.trim().parse::<f64>().ok()? * 60.0 + s.trim().parse::<f64>().ok()?));
            o += &rest[..i];
            match t {
                Some(t) => { let t = t * k; o += &format!("{}{:02}:{:05.2}{end}", &rest[i..i + 1], (t / 60.0) as u32, t % 60.0) }
                None => o += &rest[i..i + j + 1],
            }
            rest = &rest[i + j + 1..];
        }
        o += rest;
        o.push('\n');
    }
    o
}
/// Il testo che Spotifast ha gia' preso da Spotify e tiene sul PC: se c'e' e' quello giusto per questa versione.
pub fn spotifast_lyrics(id: &str) -> Option<Vec<(f64, String)>> {
    let id = id.strip_prefix("spotify:track:").filter(|i| i.bytes().all(|b| b.is_ascii_alphanumeric()))?;
    #[cfg(feature = "test")]
    let dir = std::env::var("SCENA_SF_LYR").map(std::path::PathBuf::from).ok();
    #[cfg(not(feature = "test"))]
    let dir: Option<std::path::PathBuf> = None;
    let dir = dir.or_else(|| Some(std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("paolino/spotifast/cache/lyrics")))?;
    ["spotify-v2-", "spotify-"].iter().find_map(|p| {
        let j: Value = serde_json::from_slice(&std::fs::read(dir.join(format!("{p}{id}.json"))).ok()?).ok()?;
        let f = &j["found"];
        if f["synced"] != true { return None }
        let v: Vec<(f64, String)> = f["lines"].as_array()?.iter().filter_map(|l| Some((l["at_ms"].as_f64()?, l["text"].as_str()?.to_owned()))).collect();
        (!v.is_empty()).then_some(v)
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "usa la rete"]
    fn parole_vere() {
        let a = Api::new();
        for (t, r, al, d) in [("World's A Fuck", "Sematary", "Rainbow Bridge 3", 178_000), ("Sprinter", "Dave", "Sprinter", 229_000), ("COMË N GO", "Yeat", "2093", 160_000), ("Not Like Us", "Kendrick Lamar", "Not Like Us", 274_000), ("Trance (with Travis Scott & Young Thug)", "Metro Boomin", "HEROES & VILLAINS", 194_000), ("Nonstop", "Drake", "Scorpion", 238_000), ("Panic", "EsDeeKid", "Rebel", 150_000), ("Runaway", "Kanye West", "My Beautiful Dark Twisted Fantasy", 547_000)] {
            let f = a.lyrics(t, r, al, d).unwrap();
            println!("{t}: righe {} parole {:?}", f.lrc.is_some(), f.words.map(|w| (w.len(), w.iter().filter(|l| l.sure).count())));
        }
    }
    #[test]
    fn famiglie() {
        assert_eq!(family("GET", "/artists/abc/albums?limit=4"), "leggi artists/*/albums");
        assert_eq!(family("GET", "/search?q=x"), "leggi search");
        assert_ne!(family("GET", "/artists/abc"), family("GET", "/artists/abc/albums"));
        assert_ne!(family("PUT", "/me/player"), family("GET", "/me/player"));
    }
    #[test]
    fn titoli_e_tempi() {
        assert_eq!(clean("Мой мармеладный (Speed Up)"), "Мой мармеладный");
        assert_eq!(clean("What It Is (Block Boy) (with Kodak Black)"), "What It Is (Block Boy)");
        assert_eq!(clean("Song - Remastered 2011"), "Song");
        assert_eq!(clean("A - B"), "A - B");
        assert!(quick("X (Sped Up)") && !quick("X"));
        assert!(alike("Beyoncé", "beyonce") && !alike("Queen", "Abba"));
        assert_eq!(scale("[01:00.00] ciao <01:10.00>x", 0.5), "[00:30.00] ciao <00:35.00>x\n");
    }
}
fn save(t: &Tok) {
    if let Some(b) = serde_json::to_vec(t).ok().and_then(|j| seal(&j, false)) {
        let _ = std::fs::write(file(), b);
    }
}
#[cfg(windows)]
pub fn open_url(u: &str) {
    use windows::core::{w, HSTRING};
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(u), None, None, SW_SHOWNORMAL);
    }
}
#[cfg(not(windows))]
pub fn open_url(u: &str) {
    #[cfg(feature = "test")]
    if std::env::var("SCENA_API").is_ok() {
        let u = u.to_owned();
        std::thread::spawn(move || ureq::get(&u).call().map(|_| ()).ok());
        return;
    }
    let _ = std::process::Command::new("xdg-open").arg(u).spawn();
}
