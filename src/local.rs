//! Comandi diretti a Spotifast su questo PC (porta loopback protetta da token).
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::PathBuf;
use std::time::Duration;

fn root() -> Option<PathBuf> {
    #[cfg(feature = "test")]
    if let Ok(p) = std::env::var("SCENA_SF") {
        return Some(p.into());
    }
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("paolino/spotifast/data/instance"))
}

/// Copia installata per prima, poi le eventuali copie portatili.
fn keys() -> Vec<PathBuf> {
    let Some(r) = root() else { return vec![] };
    let mut v = vec![r.join("instance.key")];
    if let Ok(d) = std::fs::read_dir(&r) {
        v.extend(d.flatten().filter(|e| e.path().is_dir()).map(|e| e.path().join("instance.key")));
    }
    v
}

fn ask(key: &PathBuf, verb: &str) -> Option<String> {
    let text = std::fs::read_to_string(key).ok()?;
    let mut l = text.lines();
    let port: u16 = l.next()?.parse().ok()?;
    let token = l.next()?;
    let mut s = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), Duration::from_millis(300)).ok()?;
    s.set_nodelay(true).ok()?;
    s.set_read_timeout(Some(Duration::from_millis(900))).ok()?;
    s.set_write_timeout(Some(Duration::from_millis(500))).ok()?;
    s.write_all(format!("{token}\nspotifast:{verb}\n").as_bytes()).ok()?;
    let (mut out, mut b) = (Vec::new(), [0u8; 2048]);
    while !out.contains(&b'\n') && out.len() < 200_000 {
        match s.read(&mut b) {
            Ok(0) | Err(_) => break,
            Ok(n) => out.extend_from_slice(&b[..n]),
        }
    }
    let line = String::from_utf8_lossy(&out);
    Some(line.lines().next()?.strip_prefix("spotifast:")?.to_owned())
}

pub fn send(verb: &str) -> Option<String> {
    keys().iter().find_map(|k| ask(k, verb))
}
pub fn ok(verb: &str) -> bool {
    send(verb).as_deref() == Some("ok")
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Now {
    pub playing: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub pos: u64,
    pub dur: u64,
    pub vol: f32,
    pub art: String,
    pub shuf: bool,
    pub rep: u8,
    pub saved: Option<bool>,
}
/// Esterno None: Spotifast non risponde. Interno None: niente in riproduzione.
pub fn now() -> Option<Option<Now>> {
    let r = send("nowplaying")?;
    let r = r.strip_prefix("now ")?;
    let f: Vec<&str> = r.split('\t').collect();
    if f.len() < 9 {
        return Some(None);
    }
    Some(Some(Now {
        playing: f[0] == "playing",
        title: f[1].into(),
        artist: f[2].into(),
        album: f[3].into(),
        pos: f[4].parse().unwrap_or(0),
        dur: f[5].parse().unwrap_or(0),
        vol: f[6].parse().unwrap_or(50.0),
        art: f.get(9).copied().unwrap_or("").into(),
        shuf: f[7] == "on",
        rep: match f[8] { "context" => 1, "track" => 2, _ => 0 },
        saved: match f.get(10) { Some(&"yes") => Some(true), Some(&"no") => Some(false), _ => None },
    }))
}

/// Chiude Spotifast del tutto, anche accanto all'orologio.
pub fn stop() {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("taskkill").args(["/IM", "spotifast.exe", "/F", "/T"]).creation_flags(0x0800_0000).status();
    }
}
/// Avvia Spotifast nascosto accanto all'orologio, se e' installato.
pub fn start() -> bool {
    let mut c = vec![];
    for (v, p) in [("LOCALAPPDATA", "Programs/Spotifast/spotifast.exe"), ("ProgramFiles", "Spotifast/spotifast.exe")] {
        if let Some(d) = std::env::var_os(v) {
            c.push(PathBuf::from(d).join(p));
        }
    }
    c.iter().any(|p| p.exists() && std::process::Command::new(p).arg("--start-hidden").spawn().is_ok())
}
