//! Jam di Nexsfly: una pagina sul Wi-Fi di casa dove gli amici aggiungono brani alla coda.
use crate::{api::*, core::*};
use serde_json::json;
use std::io::{Read, Write};
use std::net::*;
use std::sync::{atomic::*, Arc};
use std::time::{Duration, Instant};
const PAGE: &str = include_str!("jam.html");

pub fn start(c: &Arc<Core>) {
    let ip = UdpSocket::bind("0.0.0.0:0").and_then(|s| { s.connect("1.1.1.1:80")?; s.local_addr() }).map(|a| a.ip()).ok();
    let Some(ip) = ip.filter(|i| !i.is_loopback()) else {
        c.lock().say("Collega il PC al Wi-Fi di casa per fare una Jam");
        return;
    };
    let Ok(l) = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 8991)).or_else(|_| TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0))) else {
        c.lock().say("Non riesco ad aprire la Jam");
        return;
    };
    let port = l.local_addr().map(|a| a.port()).unwrap_or(8991);
    let (key, stop) = (random(9), Arc::new(AtomicBool::new(false)));
    c.lock().jam = Some(Jam { url: format!("http://{ip}:{port}/{key}/"), added: vec![], stop: stop.clone() });
    let _ = l.set_nonblocking(true);
    let c = c.clone();
    let live = Arc::new(AtomicUsize::new(0));
    let last = Arc::new(std::sync::Mutex::new(Instant::now() - Duration::from_secs(9)));
    std::thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            let Ok((s, _)) = l.accept() else {
                std::thread::sleep(Duration::from_millis(60));
                continue;
            };
            if live.load(Ordering::Relaxed) >= 12 {
                continue;
            }
            live.fetch_add(1, Ordering::Relaxed);
            let (c, k, live2, last) = (c.clone(), key.clone(), live.clone(), last.clone());
            let r = std::thread::Builder::new().stack_size(256 * 1024).spawn(move || {
                let _ = serve(&c, s, &k, &last);
                live2.fetch_sub(1, Ordering::Relaxed);
            });
            if r.is_err() {
                live.fetch_sub(1, Ordering::Relaxed);
            }
        }
    });
}
fn serve(c: &Arc<Core>, mut s: TcpStream, key: &str, last: &std::sync::Mutex<Instant>) -> std::io::Result<()> {
    s.set_nonblocking(false)?;
    s.set_read_timeout(Some(Duration::from_secs(2)))?;
    s.set_write_timeout(Some(Duration::from_secs(5)))?;
    let (mut b, mut n) = ([0u8; 4096], 0);
    while n < b.len() && !b[..n].windows(4).any(|w| w == b"\r\n\r\n") {
        match s.read(&mut b[n..])? {
            0 => break,
            k => n += k,
        }
    }
    let rq = String::from_utf8_lossy(&b[..n]).into_owned();
    let mut w = rq.split(' ');
    let (m, url) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    let (path, q) = url.split_once('?').unwrap_or((url, ""));
    let arg = |k: &str| q.split('&').find_map(|p| p.strip_prefix(&format!("{k}="))).map(dec).unwrap_or_default();
    let (mut code, mut ty, mut body) = ("404 Not Found", "text/plain", String::new());
    if let Some(p) = path.strip_prefix(&format!("/{key}/")) {
        code = "200 OK";
        ty = "application/json";
        match (m, p) {
            ("GET", "") => (ty, body) = ("text/html; charset=utf-8", PAGE.to_owned()),
            ("GET", "now") => {
                let st = c.lock();
                body = json!({"t": st.tr.title, "a": st.tr.artist, "i": if st.tr.img.starts_with("https") { &st.tr.img } else { "" }, "q": st.queue.iter().skip(1).take(8).map(|t| json!({"t": t.title, "a": t.artist})).collect::<Vec<_>>()}).to_string();
            }
            ("GET", "cerca") => {
                let q: String = arg("q").chars().take(80).collect();
                // una ricerca per volta e con calma: le richieste di chi ha aperto la Jam non vanno finite
                static LAST: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);
                let mut g = LAST.lock().unwrap();
                if let Some(w) = g.and_then(|l| Duration::from_millis(700).checked_sub(l.elapsed())) { std::thread::sleep(w) }
                *g = Some(Instant::now());
                drop(g);
                let v: Vec<Track> = if c.is_demo() { crate::demo::tracks() } else { c.api.keep(&format!("/search?q={}&type=track&limit=10", enc(&q.to_lowercase())), 86400).ok().and_then(|j| j["tracks"]["items"].as_array().map(|a| a.iter().filter_map(track).collect())).unwrap_or_default() };
                body = json!(v.iter().map(|t| json!({"u": t.id, "t": t.title, "a": t.artist, "i": t.th})).collect::<Vec<_>>()).to_string();
            }
            ("POST", "metti") => {
                let (u, t) = (arg("u"), arg("t"));
                let good = u.strip_prefix("spotify:track:").is_some_and(|i| i.len() == 22 && i.bytes().all(|b| b.is_ascii_alphanumeric())) || (c.is_demo() && u.starts_with("demo"));
                let mut l = last.lock().unwrap();
                if !good {
                    code = "400 Bad Request";
                } else if l.elapsed() < Duration::from_millis(1200) {
                    code = "429 Too Many Requests";
                } else {
                    *l = Instant::now();
                    let clean = |x: String, n| x.chars().filter(|c| !c.is_control()).take(n).collect::<String>();
                    let who = clean(arg("n"), 20);
                    c.enqueue(Track { id: u, title: clean(t, 80), ..Default::default() }, Some(if who.trim().is_empty() { "Un amico".into() } else { who }));
                    body = "{}".into();
                }
            }
            _ => code = "404 Not Found",
        }
    }
    write!(s, "HTTP/1.1 {code}\r\nContent-Type: {ty}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{body}", body.len())
}
