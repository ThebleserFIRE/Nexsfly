//! Stanza: ascolto insieme a distanza, 2-8 persone. Ognuno suona col proprio account;
//! qui passano solo stato e comandi, cifrati, attraverso un broker MQTT pubblico.
//!
//! Forma a stella: gli ospiti scrivono su un argomento letto solo dall'host, l'host risponde
//! su un argomento letto da tutti gli ospiti. L'elenco dei presenti lo tiene l'host.
//!
//! Fiducia: chi ha il codice ha la chiave per leggere, ma ognuno firma cio' che manda (Ed25519).
//! Il codice nasce dalla firma dell'host e l'id dalla firma di ognuno: nessuno puo' fingersi
//! l'host o un altro ospite, nemmeno con un'app modificata.
//! Chi non ha il codice, broker compreso, vede solo argomenti casuali, orari e dimensioni: puo' al
//! piu' bloccare i messaggi o intasare l'argomento, non leggerli, falsificarli o ripeterli.
//!
//! Due fili con pila piccola: "room" decide e scrive, "room-rx" dorme sulla lettura.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use ring::signature::{Ed25519KeyPair, KeyPair, UnparsedPublicKey, ED25519};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

// ───────────────────────── interfaccia ─────────────────────────

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item { pub uri: String, pub title: String, pub artist: String, pub img: String, pub dur: u64, pub who: String }

#[derive(Clone, Debug, Default)]
pub struct Now {
    pub item: Item,
    pub playing: bool,
    /// Gia' riportata all'istante della lettura.
    pub pos_ms: f64,
    pub queue: Vec<Item>,
    /// Posizione misurata davvero. Falso mentre chi guida ha appena saltato e il suo lettore non ha
    /// ancora risposto: brano e salti valgono gia', le correzioni fini no.
    pub sure: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Cmd {
    Play, Pause, Next, Prev, Seek(u64), Add(Item),
    /// Un brano della coda, per codice: la posizione potrebbe essere cambiata nel viaggio.
    Jump(String),
    Start(Start),
}

/// Far partire una lista di chi ascolta: il primo brano intero, gli altri stretti (codice, titolo,
/// artista, durata). `ctx` serve solo se l'elenco non si riesce a leggere.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Start { pub first: Item, pub rest: Vec<(String, String, String, u64)>, pub ctx: String }

/// Cosa possono fare gli altri. Li decide e li fa rispettare chi ha creato la stanza.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Perm { pub pause: bool, pub skip: bool, pub seek: bool, pub add: bool, pub jump: bool, pub start: bool }

impl Default for Perm { fn default() -> Perm { Perm { pause: true, skip: true, seek: true, add: true, jump: true, start: true } } }

impl Perm {
    pub const NONE: Perm = Perm { pause: false, skip: false, seek: false, add: false, jump: false, start: false };
    pub fn allows(&self, c: &Cmd) -> bool {
        match c {
            Cmd::Play | Cmd::Pause => self.pause,
            Cmd::Next | Cmd::Prev => self.skip,
            Cmd::Seek(_) => self.seek,
            Cmd::Add(_) => self.add,
            Cmd::Jump(_) => self.jump,
            Cmd::Start(_) => self.start,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Member { pub id: u64, pub name: String, /** puo' solo ascoltare */ pub mute: bool }

#[derive(Clone, Debug)]
pub enum Ev { State(Now), Cmd { who: String, cmd: Cmd }, Joined(String), Left(String), Status(Status), HostGone }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status { Connecting, Online, Offline }

pub struct Room { sh: Arc<Shared>, tx: Sender<Msg>, host: bool }

impl Room {
    /// Crea la stanza: chi crea e' l'host. Il codice si conosce solo dopo il primo
    /// `Status::Online`, perche' dice anche su quale broker trovarsi.
    pub fn create(name: &str, perm: Perm, wake: impl Fn() + Send + Sync + 'static) -> Room {
        let r = Self::create_on(default_net(), name, wake);
        r.set_perm(perm);
        r
    }

    pub fn join(code: &str, name: &str, wake: impl Fn() + Send + Sync + 'static) -> Result<Room, String> {
        Self::join_on(default_net(), code, name, wake)
    }

    pub(crate) fn create_on(net: Vec<Broker>, name: &str, wake: impl Fn() + Send + Sync + 'static) -> Room {
        let sign = new_sign();
        let secret = secret_of(sign.public_key().as_ref());
        Self::start(net, secret, sign, None, name, Box::new(wake))
    }

    pub(crate) fn join_on(net: Vec<Broker>, code: &str, name: &str, wake: impl Fn() + Send + Sync + 'static) -> Result<Room, String> {
        let (idx, secret) = parse_code(code)?;
        if idx >= net.len() {
            return Err("Questo codice viene da una versione piu' nuova dell'app: aggiornala.".into());
        }
        Ok(Self::start(net, secret, new_sign(), Some(idx), name, Box::new(wake)))
    }

    fn start(net: Vec<Broker>, secret: String, sign: Ed25519KeyPair, broker: Option<usize>, name: &str, wake: Wake) -> Room {
        let host = broker.is_none();
        let name = clean_name(name);
        let id = id_of(sign.public_key().as_ref());
        let (tx, rx) = channel();
        let sh = Arc::new(Shared {
            m: Mutex::new(Inner {
                code: broker.map(|b| make_code(b, &secret)).unwrap_or_default(),
                roster: vec![Member { id, name: name.clone(), mute: false }],
                name,
                id,
                status: Status::Connecting,
                ready: host,
                ..Default::default()
            }),
            done: Condvar::new(),
            quit: AtomicBool::new(false),
            clock: Mono::new(),
        });
        let (sh2, tx2) = (sh.clone(), tx.clone());
        let spawned = std::thread::Builder::new().name("room".into()).stack_size(STACK).spawn(move || {
            Worker::new(sh2, tx2, rx, net, secret, sign, broker, wake).run();
        });
        if spawned.is_err() {
            let mut g = sh.lock();
            g.status = Status::Offline;
            g.over = true;
            g.problem = Some("Il sistema non riesce ad avviare la stanza.".into());
        }
        Room { sh, tx, host }
    }

    /// Codice da mandare agli amici. Vuoto finche' l'host non e' andato in linea la prima volta.
    pub fn code(&self) -> String { self.sh.lock().code.clone() }
    pub fn is_host(&self) -> bool { self.host }
    pub fn status(&self) -> Status { self.sh.lock().status }
    /// Presenti, me compreso. L'host e' sempre il primo; i nomi doppi diventano "Ada 2".
    pub fn members(&self) -> Vec<Member> { self.sh.lock().roster.clone() }
    pub fn me(&self) -> u64 { self.sh.lock().id }

    /// Cio' che vale per tutti gli ospiti, come l'ha deciso l'host.
    pub fn perm(&self) -> Perm { self.sh.lock().perm }
    /// Cio' che posso fare io: l'host tutto, un ospite zittito niente.
    pub fn can(&self) -> Perm {
        if self.host { return Perm::default(); }
        let g = self.sh.lock();
        if g.roster.iter().any(|m| m.id == g.id && m.mute) { Perm::NONE } else { g.perm }
    }
    /// Solo host.
    pub fn set_perm(&self, p: Perm) {
        if !self.host { return; }
        { let mut g = self.sh.lock(); if g.perm == p { return; } g.perm = p; g.urgent = true; }
        let _ = self.tx.send(Msg::Kick);
    }
    /// Solo host: questa persona puo' solo ascoltare. Resta cosi' anche se esce e rientra con lo stesso nome.
    pub fn set_mute(&self, id: u64, on: bool) { self.order(Order::Mute(id, on)) }
    /// Solo host: fuori, e con quel nome non rientra finche' la stanza e' aperta.
    pub fn kick(&self, id: u64) { self.order(Order::Kick(id)) }
    fn order(&self, o: Order) {
        if !self.host { return; }
        self.sh.lock().orders.push(o);
        let _ = self.tx.send(Msg::Kick);
    }

    /// Solo host. Si puo' chiamare anche a ogni fotogramma: parte subito cio' che cambia
    /// davvero, le piccole correzioni di posizione al massimo una volta al secondo.
    pub fn publish(&self, now: Now) {
        if !self.host { return; }
        let at = self.sh.clock.now();
        let mut g = self.sh.lock();
        if g.over { return; }
        let same = g.raw.as_ref().is_some_and(|r| r.playing == now.playing && r.item == now.item && r.queue == now.queue && r.sure == now.sure);
        let pos = clean_pos(now.pos_ms, now.item.dur);
        let mut kick = false;
        if same {
            if let Some(s) = g.state.as_mut() {
                let off = (pos - s.pos_at(at)).abs();
                s.pos = pos;
                s.at = at;
                if off > 600.0 { g.urgent = true; kick = true; }
                else if off > 120.0 && !g.soft { g.soft = true; kick = true; }
            }
        } else {
            g.state = Some(Wire::from_now(&now, at));
            g.raw = Some(now);
            g.urgent = true;
            kick = true;
        }
        drop(g);
        if kick { let _ = self.tx.send(Msg::Kick); }
    }

    /// Ultimo stato, con la posizione portata a quest'istante. Per un ospite e' `None` finche'
    /// l'orologio non e' sincronizzato (circa un secondo dall'ingresso) e dopo `HostGone`.
    pub fn now(&self) -> Option<Now> { self.sh.lock().now(&self.sh.clock) }

    /// Ospite: manda all'host. Host: il comando torna nella propria coda eventi.
    /// I comandi oltre i 4 al secondo aspettano il loro turno; di piu' `Seek` di fila resta l'ultimo.
    pub fn send(&self, c: Cmd) {
        let Some(mut c) = clean_cmd(c) else { return };
        let mut g = self.sh.lock();
        if g.over { return; }
        if self.host {
            let who = g.name.clone();
            if let Cmd::Add(i) = &mut c { i.who = who.clone(); }
            g.push(Ev::Cmd { who, cmd: c });
        } else {
            if let (Cmd::Seek(n), Some((Cmd::Seek(o), _))) = (&c, g.out.back_mut()) {
                *o = *n;
            } else if g.out.len() < MAX_OUT {
                g.out.push_back((c, Instant::now()));
            }
        }
        drop(g);
        let _ = self.tx.send(if self.host { Msg::Wake } else { Msg::Kick });
    }

    /// Svuota la coda eventi. Uno `State` porta la posizione di adesso, non di quando e' arrivato.
    pub fn events(&self) -> Vec<Ev> {
        let mut g = self.sh.lock();
        let evs: Vec<Ev> = g.events.drain(..).collect();
        let now = g.now(&self.sh.clock);
        drop(g);
        evs.into_iter().filter_map(|e| match e {
            Ev::State(_) => now.clone().map(Ev::State),
            e => Some(e),
        }).collect()
    }

    /// Ospite: andata e ritorno fino all'host. Host: fino al broker.
    pub fn ping_ms(&self) -> Option<u32> { self.sh.lock().ping.map(|p| p.round().clamp(0.0, 60_000.0) as u32) }

    /// Perche' non funziona, in italiano, da mostrare cosi' com'e' (stanza piena, niente rete...).
    #[allow(dead_code)]
    pub fn problem(&self) -> Option<String> { self.sh.lock().problem.clone() }

    /// Chiusa davvero (l'host ha salutato, o era piena); falso se l'host e' solo in silenzio.
    pub fn ended(&self) -> bool { self.sh.lock().over }

    /// Saluta ed esce. Aspetta al massimo 300 ms che il saluto sia partito.
    pub fn leave(&self) {
        if self.sh.quit.swap(true, SeqCst) { return; }
        let _ = self.tx.send(Msg::Kick);
        let mut g = self.sh.lock();
        if g.status == Status::Online && !g.over {
            g = self.sh.done.wait_timeout_while(g, Duration::from_millis(300), |g| !g.over).unwrap_or_else(|e| e.into_inner()).0;
        }
        g.over = true;
        g.status = Status::Offline;
    }
}

impl Drop for Room { fn drop(&mut self) { self.leave(); } }

// ───────────────────────── costanti ─────────────────────────

const STACK: usize = 256 * 1024;
const MAX_MSG: usize = 16 * 1024;
const MAX_MEMBERS: usize = 8;
const MAX_NAME: usize = 30;
/// Brani di una lista fatta partire da un ospite, e quanti byte possono prendere.
const MAX_LIST: usize = 99;
const MAX_LIST_BYTES: usize = 11_000;
const MAX_QUEUE: usize = 20;
const MAX_OUT: usize = 16;
const MAX_PEERS: usize = 256;
const MAX_EVENTS: usize = 256;
const MAX_MS: u64 = 24 * 3600 * 1000;
const STALE_MS: f64 = 15_000.0;
const CMDS_PER_S: usize = 5;
const MAX_WAIT: usize = 8;
const HELLO: Duration = Duration::from_secs(6);
const SILENCE: Duration = Duration::from_secs(20);
const REPEAT: Duration = Duration::from_secs(4);
const MQTT_PING: Duration = Duration::from_secs(20);
const MQTT_PONG_WAIT: Duration = Duration::from_secs(10);
const SETUP_WAIT: Duration = Duration::from_secs(8);
const CMD_LIFE: Duration = Duration::from_secs(5);
const BURST: u32 = 12;
const BURST_GAP: Duration = Duration::from_millis(120);
const READY_SAMPLES: u32 = 6;

// ───────────────────────── broker ─────────────────────────

#[derive(Clone, Debug)]
pub(crate) struct Broker {
    pub host: String,
    pub port: u16,
    pub tls: bool,
    /// Radice in piu' di cui fidarsi: solo per le prove.
    #[cfg(feature = "test")]
    pub ca: Option<std::path::PathBuf>,
}

/// L'ordine e' parte del formato del codice: si puo' solo aggiungere in fondo.
pub(crate) fn public_net() -> Vec<Broker> {
    ["broker.emqx.io", "broker.hivemq.com"].iter().map(|h| Broker {
        host: h.to_string(), port: 8883, tls: true,
        #[cfg(feature = "test")]
        ca: None,
    }).collect()
}

fn default_net() -> Vec<Broker> {
    #[cfg(feature = "test")]
    if let Ok(v) = std::env::var("ROOM_BROKER") {
        let l: Vec<Broker> = v.split(',').filter_map(|s| {
            let (h, p) = s.trim().rsplit_once(':')?;
            Some(Broker { host: h.into(), port: p.parse().ok()?, tls: false, ca: None })
        }).collect();
        if !l.is_empty() { return l; }
    }
    public_net()
}

// ───────────────────────── codice stanza ─────────────────────────
// 20 caratteri base32 di Crockford: 1 broker, 17 segreto (85 bit), 2 di controllo.
// Il controllo e' un Reed-Solomon su GF(32): prende sempre uno o due caratteri sbagliati
// e qualunque scambio fra due caratteri.

const ALPHA: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const SECRET_LEN: usize = 17;
const CODE_LEN: usize = SECRET_LEN + 3;
/// Stanze con la firma. Le app di prima lo leggono come un broker che non conoscono e dicono di aggiornare.
const SIGNED: u8 = 16;

fn rnd<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    // Senza un generatore casuale non c'e' sicurezza: meglio fermarsi che usare byte prevedibili.
    getrandom::fill(&mut b).expect("generatore casuale del sistema non disponibile");
    b
}

fn new_sign() -> Ed25519KeyPair {
    Ed25519KeyPair::from_seed_unchecked(&rnd::<32>()).expect("un seme di 32 byte va sempre bene")
}

/// Il segreto della stanza e' l'impronta della firma dell'host: chi ha il codice sa riconoscerlo.
fn secret_of(public: &[u8]) -> String {
    hash("host", public).iter().take(SECRET_LEN).map(|b| ALPHA[(b & 31) as usize] as char).collect()
}

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut r = 0;
    while b != 0 {
        if b & 1 != 0 { r ^= a; }
        b >>= 1;
        a <<= 1;
        if a & 32 != 0 { a ^= 0x25; }
    }
    r
}

fn hash(label: &str, data: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"nexsfly-room-v2\0");
    h.update(label.as_bytes());
    h.update(b"\0");
    h.update(data);
    h.finalize().into()
}

fn id_of(public: &[u8]) -> u64 {
    let h = hash("id", public);
    u64::from_le_bytes([h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]])
}

/// Resto della divisione per (x+2)(x+4).
fn check(vals: &[u8]) -> [u8; 2] {
    let (mut hi, mut lo) = (0u8, 0u8);
    for &v in vals {
        let f = v ^ hi;
        hi = lo ^ gf_mul(f, 6);
        lo = gf_mul(f, 8);
    }
    [hi, lo]
}

fn val(c: char) -> Option<u8> {
    let c = match c.to_ascii_uppercase() { 'O' => '0', 'I' | 'L' => '1', c => c };
    ALPHA.iter().position(|&a| a as char == c).map(|p| p as u8)
}

pub(crate) fn make_code(broker: usize, secret: &str) -> String {
    let mut v: Vec<u8> = vec![(broker & 15) as u8 | SIGNED];
    v.extend(secret.chars().filter_map(val));
    let c = check(&v);
    v.extend(c);
    let mut out = String::from("FIX");
    for (i, d) in v.iter().enumerate() {
        if i % 4 == 0 { out.push('-'); }
        out.push(ALPHA[(d & 31) as usize] as char);
    }
    out
}

/// Tollera minuscole, spazi, trattini mancanti o di altro tipo, O/0 e I/L/1, "FIX" assente.
pub(crate) fn parse_code(s: &str) -> Result<(usize, String), String> {
    if s.trim().is_empty() { return Err("Scrivi il codice della stanza.".into()); }
    let all: Vec<char> = s.chars().filter(|c| c.is_alphanumeric()).take(200).collect();
    let pre = all.len() == CODE_LEN + 3 && all.iter().take(3).collect::<String>().eq_ignore_ascii_case("FIX");
    let body = if pre { &all[3..] } else { &all[..] };
    if body.len() < CODE_LEN { return Err("Il codice e' incompleto: manca qualche carattere.".into()); }
    if body.len() > CODE_LEN { return Err("Il codice e' troppo lungo: copia solo quello che inizia con FIX.".into()); }
    let mut v = Vec::with_capacity(CODE_LEN);
    for &c in body {
        v.push(val(c).ok_or_else(|| format!("Il carattere \"{c}\" non puo' stare in un codice stanza."))?);
    }
    let (data, sum) = v.split_at(CODE_LEN - 2);
    if check(data)[..] != *sum { return Err("Codice sbagliato: ricontrollalo o fattelo rimandare.".into()); }
    let secret = data[1..].iter().map(|d| ALPHA[(d & 31) as usize] as char).collect();
    if data[0] & SIGNED == 0 { return Err("Questo codice viene da una versione vecchia dell'app: chi ha creato la stanza deve aggiornarla.".into()); }
    Ok(((data[0] & 15) as usize, secret))
}

// ───────────────────────── pulizia di cio' che arriva ─────────────────────────

fn clean_text(s: &str, max: usize) -> String {
    let mut out = String::new();
    let (mut n, mut gap) = (0, false);
    for c in s.chars() {
        // controlli, direzione del testo, larghezza zero (ma non U+200D, che unisce le emoji)
        let bad = matches!(c, '\u{00AD}' | '\u{200B}' | '\u{200C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}' | '\u{FEFF}' | '\u{FFF0}'..='\u{FFFB}' | '\u{E0000}'..='\u{E007F}');
        if c.is_whitespace() || c.is_control() { gap = n > 0; continue; }
        if bad { continue; }
        if gap {
            if n + 2 > max { break; }
            out.push(' ');
            n += 1;
            gap = false;
        }
        if n + 1 > max { break; }
        out.push(c);
        n += 1;
    }
    out
}

fn clean_name(s: &str) -> String {
    let n = clean_text(s, MAX_NAME);
    if n.is_empty() { "Ospite".into() } else { n }
}

pub(crate) fn good_uri(u: &str) -> bool {
    ["spotify:track:", "spotify:episode:"].iter().any(|p| {
        u.strip_prefix(p).is_some_and(|id| id.len() == 22 && id.bytes().all(|b| b.is_ascii_alphanumeric()))
    })
}

fn good_ctx(u: &str) -> bool {
    ["playlist", "album", "artist", "show"].iter().any(|k| {
        u.strip_prefix("spotify:").and_then(|u| u.strip_prefix(k)).and_then(|u| u.strip_prefix(':'))
            .is_some_and(|id| id.len() == 22 && id.bytes().all(|b| b.is_ascii_alphanumeric()))
    })
}

pub(crate) fn good_img(u: &str) -> bool {
    let Some(rest) = u.strip_prefix("https://") else { return false };
    if u.len() > 300 || !u.bytes().all(|b| b.is_ascii_alphanumeric() || b"/.:-_~%?=&+,".contains(&b)) { return false; }
    let host = rest.split(['/', '?']).next().unwrap_or("").to_ascii_lowercase();
    let sub = |d: &str| host.strip_suffix(d).is_some_and(|h| {
        h.split('.').all(|l| !l.is_empty() && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
    });
    sub(".scdn.co") || sub(".spotifycdn.com")
}

fn clean_item(i: &Item) -> Item {
    Item {
        uri: if good_uri(&i.uri) { i.uri.clone() } else { String::new() },
        title: clean_text(&i.title, 120),
        artist: clean_text(&i.artist, 120),
        img: if good_img(&i.img) { i.img.clone() } else { String::new() },
        dur: i.dur.min(MAX_MS),
        who: clean_text(&i.who, MAX_NAME),
    }
}

fn clean_pos(p: f64, dur: u64) -> f64 {
    let top = if dur > 0 { dur.min(MAX_MS) } else { MAX_MS } as f64;
    if p.is_finite() { p.clamp(0.0, top) } else { 0.0 }
}

fn clean_cmd(c: Cmd) -> Option<Cmd> {
    Some(match c {
        Cmd::Seek(n) => Cmd::Seek(n.min(MAX_MS)),
        Cmd::Add(i) => {
            let i = clean_item(&i);
            if i.uri.is_empty() { return None; }
            Cmd::Add(i)
        }
        Cmd::Jump(u) => if good_uri(&u) { Cmd::Jump(u) } else { return None },
        Cmd::Start(s) => {
            let first = clean_item(&s.first);
            let ctx = if good_ctx(&s.ctx) { s.ctx } else { String::new() };
            if first.uri.is_empty() && ctx.is_empty() { return None; }
            let mut left = MAX_LIST_BYTES;
            let rest = if first.uri.is_empty() { vec![] } else {
                s.rest.into_iter().filter(|x| good_uri(&x.0)).take(MAX_LIST)
                    .map(|(u, t, a, d)| (u, clean_text(&t, 80), clean_text(&a, 60), d.min(MAX_MS)))
                    .take_while(|x| {
                        let n = serde_json::to_vec(x).map_or(usize::MAX, |v| v.len() + 1);
                        let ok = n <= left;
                        left = left.saturating_sub(n);
                        ok
                    }).collect()
            };
            Cmd::Start(Start { first, rest, ctx })
        }
        c => c,
    })
}

// ───────────────────────── messaggi ─────────────────────────

/// Stato come viaggia: `pos` valeva all'istante `at` dell'orologio dell'host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Wire { i: Item, p: bool, pos: f64, at: f64, q: Vec<Item>, k: bool }

impl Wire {
    fn from_now(n: &Now, at: f64) -> Wire {
        Wire { i: n.item.clone(), p: n.playing, pos: n.pos_ms, at, q: n.queue.clone(), k: n.sure }.clean()
    }
    fn clean(self) -> Wire {
        let i = clean_item(&self.i);
        Wire {
            pos: clean_pos(self.pos, i.dur),
            i,
            p: self.p,
            k: self.k,
            at: if self.at.is_finite() { self.at } else { 0.0 },
            q: self.q.iter().take(MAX_QUEUE).map(clean_item).filter(|i| !i.uri.is_empty()).collect(),
        }
    }
    fn pos_at(&self, host_ms: f64) -> f64 {
        clean_pos(self.pos + if self.p { host_ms - self.at } else { 0.0 }, self.i.dur)
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) enum Body {
    /// Ospite: "ci sono", ed e' anche l'andata della misura dell'orologio.
    Hi { n: String, t0: f64 },
    /// Host: risposta a `Hi` di `to`.
    Pong { to: u64, t0: f64, t1: f64, full: bool },
    /// `m`: chi c'e' (id, nome, puo' solo ascoltare).
    St { s: Option<Wire>, m: Vec<(u64, String, bool)>, p: Perm },
    Cmd(Cmd),
    Bye,
    /// Host: `to` e' stato mandato via.
    Out { to: u64 },
    /// L'host la manda a se stesso per vedere se il broker inoltra davvero.
    Probe,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Env {
    /// mittente
    pub f: u64,
    /// numero progressivo
    pub s: u64,
    /// ora del mittente (suo orologio monotono, ms)
    pub t: f64,
    /// ospiti: ultima ora dell'host vista. Dimostra che il messaggio e' fresco senza fidarsi
    /// dell'ora di Windows.
    pub a: f64,
    pub b: Body,
}

const WIRE_V: u8 = 3;
/// Davanti al testo cifrato: chiave pubblica (32) e firma (64).
const SIG: usize = 96;

fn derive(label: &str, secret: &str) -> [u8; 32] { hash(label, secret.as_bytes()) }

/// Cio' che si firma: anche l'argomento, cosi' un messaggio non vale dall'altra parte.
fn signed(topic: &str, plain: &[u8]) -> Vec<u8> { [b"nexsfly-msg-v2\0", topic.as_bytes(), b"\0", plain].concat() }

pub(crate) struct Keys {
    pub to_host: String,
    pub to_guests: String,
    aead: XChaCha20Poly1305,
    secret: String,
    sign: Ed25519KeyPair,
}

impl Keys {
    pub fn new(secret: &str, sign: Ed25519KeyPair) -> Keys {
        let hex = |b: [u8; 32]| b.iter().take(16).map(|x| format!("{x:02x}")).collect::<String>();
        Keys {
            to_host: hex(derive("topic-host", secret)),
            to_guests: hex(derive("topic-guests", secret)),
            aead: XChaCha20Poly1305::new(&derive("key", secret).into()),
            secret: secret.into(),
            sign,
        }
    }
    pub fn id(&self) -> u64 { id_of(self.sign.public_key().as_ref()) }
    /// L'argomento entra nei dati autenticati: un messaggio non si puo' rispedire dall'altra parte.
    pub fn seal(&self, topic: &str, env: &Env) -> Option<Vec<u8>> {
        let plain = serde_json::to_vec(env).ok()?;
        if plain.len() + SIG + 41 > MAX_MSG { return None; }
        let sig = self.sign.sign(&signed(topic, &plain));
        let plain = [self.sign.public_key().as_ref(), sig.as_ref(), &plain].concat();
        let nonce = rnd::<24>();
        let ct = self.aead.encrypt(XNonce::from_slice(&nonce), Payload { msg: &plain, aad: topic.as_bytes() }).ok()?;
        let mut out = Vec::with_capacity(25 + ct.len());
        out.push(WIRE_V);
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&ct);
        Some(out)
    }
    /// Il messaggio, solo se la firma e' di chi dice di averlo mandato, e se quella firma e' dell'host.
    pub fn open(&self, topic: &str, data: &[u8]) -> Option<(Env, bool)> {
        if data.len() > MAX_MSG || data.len() < 41 || data[0] != WIRE_V { return None; }
        let plain = self.aead.decrypt(XNonce::from_slice(&data[1..25]), Payload { msg: &data[25..], aad: topic.as_bytes() }).ok()?;
        if plain.len() <= SIG { return None; }
        let (head, text) = plain.split_at(SIG);
        let (public, sig) = head.split_at(32);
        UnparsedPublicKey::new(&ED25519, public).verify(&signed(topic, text), sig).ok()?;
        let e: Env = serde_json::from_slice(text).ok()?;
        (e.f == id_of(public) && e.t.is_finite() && e.a.is_finite()).then(|| (e, secret_of(public) == self.secret))
    }
}

/// Finestra scorrevole dei numeri gia' visti di un mittente.
#[derive(Default)]
pub(crate) struct Replay { top: u64, seen: u64 }

impl Replay {
    pub fn fresh(&mut self, s: u64) -> bool {
        if s == 0 { return false; }
        if s > self.top {
            let d = s - self.top;
            self.seen = if d >= 64 { 1 } else { (self.seen << d) | 1 };
            self.top = s;
            return true;
        }
        let d = self.top - s;
        if d >= 64 || self.seen >> d & 1 == 1 { return false; }
        self.seen |= 1 << d;
        true
    }
}

/// Al massimo `n` volte in un secondo qualsiasi.
#[derive(Default)]
struct Rate(VecDeque<Instant>);

impl Rate {
    fn free_at(&mut self, n: usize, now: Instant) -> Option<Instant> {
        while self.0.front().is_some_and(|t| now.saturating_duration_since(*t) >= Duration::from_secs(1)) { self.0.pop_front(); }
        if self.0.len() < n { None } else { self.0.front().map(|t| *t + Duration::from_secs(1)) }
    }
    fn take(&mut self, n: usize, now: Instant) -> bool {
        let ok = self.free_at(n, now).is_none();
        if ok { self.0.push_back(now); }
        ok
    }
}

// ───────────────────────── orologio ─────────────────────────

/// Millisecondi monotoni con origine casuale: non rivela da quanto e' acceso il PC.
struct Mono { start: Instant, base: f64 }

impl Mono {
    fn new() -> Mono { Mono { start: Instant::now(), base: (u32::from_le_bytes(rnd()) >> 2) as f64 } }
    fn at(&self, i: Instant) -> f64 { self.base + i.saturating_duration_since(self.start).as_secs_f64() * 1000.0 }
    fn now(&self) -> f64 { self.at(Instant::now()) }
}

/// Scarto fra orologio dell'host e mio (host = mio + off).
///
/// Ogni andata da' `scarto + ritardo`, ogni ritorno `ritardo - scarto`. Invece di tenere il giro
/// piu' breve tengo l'andata piu' breve e il ritorno piu' breve, anche di giri diversi: con ritardi
/// ballerini converge molto prima, e come ritorno vale qualunque messaggio dell'host.
#[derive(Default)]
pub(crate) struct ClockSync { fwd: VecDeque<(f64, f64)>, back: VecDeque<(f64, f64)>, off: Option<f64>, n: u32 }

impl ClockSync {
    const WINDOW: f64 = 180_000.0;

    fn push(q: &mut VecDeque<(f64, f64)>, at: f64, v: f64) {
        while q.front().is_some_and(|f| at - f.0 > Self::WINDOW || at < f.0) || q.len() >= 128 { q.pop_front(); }
        // coda monotona: il primo e' sempre il minimo della finestra
        while q.back().is_some_and(|b| b.1 >= v) { q.pop_back(); }
        q.push_back((at, v));
    }

    /// Un giro completo. Ritorna true se un orologio e' saltato (sospensione del PC).
    pub fn round(&mut self, t0: f64, t1: f64, t2: f64, t3: f64) -> bool {
        Self::push(&mut self.fwd, t3, t1 - t0);
        Self::push(&mut self.back, t3, t3 - t2);
        self.n += 1;
        let jumped = self.broken();
        if jumped {
            *self = ClockSync { n: 1, ..Default::default() };
            self.fwd.push_back((t3, t1 - t0));
            self.back.push_back((t3, t3 - t2));
        }
        self.update();
        jumped
    }

    /// Solo il ritorno: un messaggio qualunque dell'host.
    pub fn one_way(&mut self, t2: f64, t3: f64) -> bool {
        if self.off.is_none() { return false; }
        Self::push(&mut self.back, t3, t3 - t2);
        if self.broken() {
            self.fwd.clear();
            self.back.clear();
            self.n = 0;
            return true;
        }
        self.update();
        false
    }

    /// Andata + ritorno piu' brevi fanno un giro: se e' negativo i campioni vecchi non valgono piu'.
    fn broken(&self) -> bool {
        matches!((self.fwd.front(), self.back.front()), (Some(f), Some(b)) if f.1 + b.1 < -10.0)
    }

    fn update(&mut self) {
        let (Some(f), Some(b)) = (self.fwd.front(), self.back.front()) else { return };
        let target = (f.1 - b.1) / 2.0;
        self.off = Some(match self.off {
            // a regime si muove piano: la posizione non fa scatti udibili
            Some(o) if self.n > BURST => o + ((target - o) * 0.25).clamp(-10.0, 10.0),
            _ => target,
        });
    }

    pub fn host_ms(&self, mine: f64) -> Option<f64> { self.off.map(|o| mine + o) }
}

// ───────────────────────── stato condiviso con l'interfaccia ─────────────────────────

type Wake = Box<dyn Fn() + Send + Sync>;

struct Shared { m: Mutex<Inner>, done: Condvar, quit: AtomicBool, clock: Mono }

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Inner> { self.m.lock().unwrap_or_else(|e| e.into_inner()) }
}

enum Order { Mute(u64, bool), Kick(u64) }

struct Inner {
    name: String,
    id: u64,
    code: String,
    status: Status,
    roster: Vec<Member>,
    perm: Perm,
    orders: Vec<Order>,
    state: Option<Wire>,
    /// host: ultimo `publish` tale e quale, per capire in fretta se e' cambiato qualcosa
    raw: Option<Now>,
    urgent: bool,
    soft: bool,
    sync: ClockSync,
    ready: bool,
    events: VecDeque<Ev>,
    out: VecDeque<(Cmd, Instant)>,
    ping: Option<f64>,
    problem: Option<String>,
    over: bool,
}

impl Default for Inner {
    fn default() -> Inner {
        Inner {
            name: String::new(), id: 0, code: String::new(), status: Status::Connecting, roster: vec![], perm: Perm::default(), orders: vec![], state: None, raw: None,
            urgent: false, soft: false, sync: ClockSync::default(), ready: false, events: VecDeque::new(), out: VecDeque::new(),
            ping: None, problem: None, over: false,
        }
    }
}

impl Inner {
    fn push(&mut self, e: Ev) {
        // uno State in attesa basta: `events` ci mette comunque quello attuale
        if matches!(e, Ev::State(_)) { self.events.retain(|x| !matches!(x, Ev::State(_))); }
        if self.events.len() >= MAX_EVENTS { self.events.pop_front(); }
        self.events.push_back(e);
    }
    fn set_status(&mut self, s: Status) -> bool {
        if self.status == s { return false; }
        self.status = s;
        self.push(Ev::Status(s));
        true
    }
    /// L'host tiene `sync` vuoto: il suo orologio e' quello di riferimento.
    fn now(&self, clock: &Mono) -> Option<Now> {
        if !self.ready { return None; }
        let s = self.state.as_ref()?;
        let t = clock.now();
        let t = self.sync.host_ms(t).unwrap_or(t);
        Some(Now { item: s.i.clone(), playing: s.p, pos_ms: s.pos_at(t), queue: s.q.clone(), sure: s.k })
    }
}

// ───────────────────────── MQTT 3.1.1 ─────────────────────────

pub(crate) mod mqtt {
    /// Oltre questa misura un pacchetto viene saltato senza tenerlo in memoria.
    const MAX_PKT: usize = super::MAX_MSG + 512;

    #[derive(Debug, PartialEq)]
    pub enum Pkt { Connack(u8), Suback(bool), Publish { topic: String, data: Vec<u8> }, Pong, Other }

    fn pack(head: u8, body: &[&[u8]]) -> Vec<u8> {
        let mut n: usize = body.iter().map(|b| b.len()).sum();
        let mut out = Vec::with_capacity(n + 5);
        out.push(head);
        loop {
            let b = (n & 127) as u8;
            n >>= 7;
            out.push(if n > 0 { b | 128 } else { b });
            if n == 0 { break; }
        }
        for b in body { out.extend_from_slice(b); }
        out
    }
    fn len(s: &str) -> [u8; 2] { (s.len() as u16).to_be_bytes() }

    pub fn connect(id: &str, keep_s: u16) -> Vec<u8> {
        pack(0x10, &[&[0, 4], b"MQTT", &[4, 2], &keep_s.to_be_bytes(), &len(id), id.as_bytes()])
    }
    pub fn subscribe(topic: &str) -> Vec<u8> { pack(0x82, &[&[0, 1], &len(topic), topic.as_bytes(), &[0]]) }
    pub fn publish(topic: &str, data: &[u8]) -> Vec<u8> { pack(0x30, &[&len(topic), topic.as_bytes(), data]) }
    pub const PING: [u8; 2] = [0xC0, 0];
    pub const DISCONNECT: [u8; 2] = [0xE0, 0];

    #[derive(Default)]
    pub struct Parser { buf: Vec<u8>, skip: usize }

    impl Parser {
        /// Err = flusso senza senso, chiudere la connessione.
        pub fn feed(&mut self, mut d: &[u8], out: &mut Vec<Pkt>) -> Result<(), ()> {
            if self.skip > 0 {
                let n = self.skip.min(d.len());
                self.skip -= n;
                d = &d[n..];
            }
            self.buf.extend_from_slice(d);
            let mut used = 0;
            loop {
                let b = &self.buf[used..];
                let (mut rem, mut n, mut done) = (0usize, 1usize, false);
                while n < b.len() && n <= 4 {
                    rem |= ((b[n] & 127) as usize) << (7 * (n - 1));
                    n += 1;
                    if b[n - 1] & 128 == 0 { done = true; break; }
                }
                if !done {
                    if n > 4 { return Err(()); }
                    break;
                }
                if rem > MAX_PKT {
                    let have = b.len() - n;
                    if have >= rem { used += n + rem; continue; }
                    self.skip = rem - have;
                    used = self.buf.len();
                    break;
                }
                if b.len() < n + rem { break; }
                out.push(parse(b[0], &b[n..n + rem])?);
                used += n + rem;
            }
            self.buf.drain(..used);
            Ok(())
        }
    }

    fn parse(h: u8, b: &[u8]) -> Result<Pkt, ()> {
        Ok(match h >> 4 {
            2 if b.len() == 2 => Pkt::Connack(b[1]),
            3 => {
                let n = u16::from_be_bytes([*b.first().ok_or(())?, *b.get(1).ok_or(())?]) as usize;
                let topic = std::str::from_utf8(b.get(2..2 + n).ok_or(())?).map_err(|_| ())?.to_string();
                let skip = if h >> 1 & 3 > 0 { 2 } else { 0 };
                Pkt::Publish { topic, data: b.get(2 + n + skip..).ok_or(())?.to_vec() }
            }
            9 if b.len() == 3 => Pkt::Suback(b[2] < 128),
            13 => Pkt::Pong,
            4..=7 | 11 => Pkt::Other,
            _ => return Err(()),
        })
    }
}

use mqtt::Pkt;

// ───────────────────────── connessione ─────────────────────────

enum Msg {
    /// Qualcosa da fare nello stato condiviso.
    Kick,
    /// Solo svegliare l'interfaccia.
    Wake,
    Net(u32, Pkt, Instant),
    Closed(u32),
}

struct Conn { tcp: TcpStream, tls: Option<Mutex<rustls::ClientConnection>> }

fn bad(e: impl std::fmt::Display) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, e.to_string()) }

fn tls_config(_b: &Broker) -> io::Result<rustls::ClientConfig> {
    #[allow(unused_mut)]
    let mut roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
    #[cfg(feature = "test")]
    if let Some(p) = &_b.ca {
        use rustls::pki_types::pem::PemObject;
        roots.add(rustls::pki_types::CertificateDer::from_pem_file(p).map_err(bad)?).map_err(bad)?;
    }
    // lo stesso motore che l'app usa gia' tramite ureq (sconsigliato solo perche' non e' post-quantistico)
    #[allow(deprecated)]
    let ring = Arc::new(rustls::crypto::ring::default_provider());
    Ok(rustls::ClientConfig::builder_with_provider(ring).with_safe_default_protocol_versions().map_err(bad)?
        .with_root_certificates(roots).with_no_client_auth())
}

impl Conn {
    fn dial(b: &Broker, quit: &AtomicBool) -> io::Result<Conn> {
        let mut tcp = Err(bad("nessun indirizzo"));
        for a in (b.host.as_str(), b.port).to_socket_addrs()?.take(4) {
            if quit.load(SeqCst) { return Err(bad("uscita")); }
            tcp = TcpStream::connect_timeout(&a, Duration::from_secs(4));
            if tcp.is_ok() { break; }
        }
        let tcp = tcp?;
        tcp.set_nodelay(true)?;
        tcp.set_write_timeout(Some(Duration::from_secs(8)))?;
        tcp.set_read_timeout(Some(Duration::from_secs(6)))?;
        let tls = if b.tls {
            let name = rustls::pki_types::ServerName::try_from(b.host.clone()).map_err(bad)?;
            let mut c = rustls::ClientConnection::new(Arc::new(tls_config(b)?), name).map_err(bad)?;
            let end = Instant::now() + Duration::from_secs(10);
            while c.is_handshaking() {
                if Instant::now() > end { return Err(bad("TLS troppo lento")); }
                c.complete_io(&mut &tcp)?;
            }
            Some(Mutex::new(c))
        } else { None };
        // Il broker risponde ai PING ogni 20 s: un minuto di silenzio vuol dire linea morta.
        tcp.set_read_timeout(Some(Duration::from_secs(60)))?;
        Ok(Conn { tcp, tls })
    }

    fn send(&self, d: &[u8]) -> io::Result<()> {
        match &self.tls {
            None => (&self.tcp).write_all(d),
            Some(m) => {
                let mut c = m.lock().unwrap_or_else(|e| e.into_inner());
                c.writer().write_all(d)?;
                while c.wants_write() { c.write_tls(&mut &self.tcp)?; }
                Ok(())
            }
        }
    }

    fn close(&self) { let _ = self.tcp.shutdown(Shutdown::Both); }

    /// Filo di lettura: dorme nella `read`, cosi' l'ora d'arrivo e' precisa e da fermo non consuma.
    fn read_loop(&self, gen: u32, tx: &Sender<Msg>) -> io::Result<()> {
        let mut buf = vec![0u8; 4096];
        let mut plain = vec![0u8; if self.tls.is_some() { 4096 } else { 0 }];
        let mut par = mqtt::Parser::default();
        let mut pkts = Vec::new();
        loop {
            let n = match (&self.tcp).read(&mut buf) {
                Ok(0) => return Ok(()),
                Ok(n) => n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            };
            let at = Instant::now();
            match &self.tls {
                None => par.feed(&buf[..n], &mut pkts).map_err(|_| bad("MQTT"))?,
                Some(m) => {
                    let mut c = m.lock().unwrap_or_else(|e| e.into_inner());
                    let mut s = &buf[..n];
                    while !s.is_empty() {
                        if c.read_tls(&mut s)? == 0 { return Ok(()); }
                        c.process_new_packets().map_err(bad)?;
                        loop {
                            match c.reader().read(&mut plain) {
                                Ok(0) => return Ok(()),
                                Ok(k) => par.feed(&plain[..k], &mut pkts).map_err(|_| bad("MQTT"))?,
                                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                                Err(e) => return Err(e),
                            }
                        }
                    }
                    while c.wants_write() { c.write_tls(&mut &self.tcp)?; }
                }
            }
            for p in pkts.drain(..) {
                if tx.send(Msg::Net(gen, p, at)).is_err() { return Ok(()); }
            }
        }
    }
}

// ───────────────────────── filo principale ─────────────────────────

#[derive(PartialEq, Clone, Copy)]
enum Phase { Connack, Suback, Probe, Up }

struct Link { conn: Arc<Conn>, phase: Phase, since: Instant, ping_at: Instant, ping_sent: Option<Instant> }

#[derive(Default)]
struct Peer {
    replay: Replay,
    name: Option<String>,
    /// il nome come l'ha scritto lui, senza il numero dei doppioni
    raw: String,
    mute: bool,
    gone: bool,
    /// mandato via dall'host: se insiste glielo si ripete
    out: bool,
    last: Option<Instant>,
    cmds: Rate,
    his: Rate,
    /// comandi oltre il limite: aspettano, e oltre MAX_WAIT si buttano
    wait: VecDeque<Cmd>,
}

struct Worker {
    sh: Arc<Shared>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    net: Vec<Broker>,
    secret: String,
    broker: Option<usize>,
    wake: Wake,
    keys: Keys,
    host: bool,
    id: u64,
    seq: u64,
    cid: String,
    link: Option<Link>,
    gen: u32,
    tries: u32,
    next_dial: Instant,
    probe_idx: usize,
    dirty: bool,
    end: bool,
    // host
    peers: HashMap<u64, Peer>,
    order: Vec<u64>,
    banned: HashSet<String>,
    muted: HashSet<String>,
    last_state: Instant,
    // ospite
    host_id: Option<u64>,
    host_replay: Replay,
    host_last: Instant,
    host_here: bool,
    gone_sent: bool,
    ack: f64,
    known: Vec<Member>,
    pending: VecDeque<(f64, Instant)>,
    first_pong: Option<Instant>,
    burst: u32,
    next_hi: Instant,
    out: Rate,
}

impl Worker {
    fn new(sh: Arc<Shared>, tx: Sender<Msg>, rx: Receiver<Msg>, net: Vec<Broker>, secret: String, sign: Ed25519KeyPair, broker: Option<usize>, wake: Wake) -> Worker {
        let now = Instant::now();
        let keys = Keys::new(&secret, sign);
        Worker {
            id: keys.id(),
            keys,
            host: broker.is_none(),
            seq: 0,
            cid: format!("fx{:016x}", u64::from_le_bytes(rnd())),
            link: None, gen: 0, tries: 0, next_dial: now, probe_idx: 0, dirty: false, end: false,
            peers: HashMap::new(), order: vec![], banned: HashSet::new(), muted: HashSet::new(), last_state: now,
            host_id: None, host_replay: Replay::default(), host_last: now, host_here: false, gone_sent: false, ack: 0.0,
            known: vec![], pending: VecDeque::new(), first_pong: None, burst: 0, next_hi: now, out: Rate::default(),
            sh, tx, rx, net, secret, broker, wake,
        }
    }

    fn run(mut self) {
        while !self.end && !self.sh.quit.load(SeqCst) {
            if self.link.is_none() && Instant::now() >= self.next_dial { self.dial(); }
            self.timers();
            if std::mem::take(&mut self.dirty) { (self.wake)(); }
            if self.end { break; }
            let wait = self.deadline().saturating_duration_since(Instant::now());
            let mut m = match self.rx.recv_timeout(wait) {
                Ok(m) => Some(m),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break,
            };
            while let Some(x) = m {
                match x {
                    Msg::Kick => {}
                    Msg::Wake => self.dirty = true,
                    Msg::Closed(g) => if g == self.gen && self.link.is_some() { self.drop_link(); },
                    Msg::Net(g, p, at) => if g == self.gen && self.link.is_some() { self.packet(p, at); },
                }
                if self.end || self.sh.quit.load(SeqCst) { break; }
                m = self.rx.try_recv().ok();
            }
        }
        self.finish();
    }

    /// Saluto, DISCONNECT, poi si aspetta che chiuda il broker: chiudere noi con dati non letti
    /// potrebbe far perdere l'ultimo messaggio (RST).
    fn finish(mut self) {
        let up = self.link.as_ref().is_some_and(|l| l.phase == Phase::Up);
        if up { self.post(Body::Bye); }
        if let Some(l) = &self.link {
            let _ = l.conn.send(&mqtt::DISCONNECT);
            let _ = l.conn.tcp.shutdown(Shutdown::Write);
        }
        {
            let mut g = self.sh.lock();
            g.over = true;
            g.set_status(Status::Offline);
        }
        self.sh.done.notify_all();
        (self.wake)();
        if let Some(l) = self.link.take() {
            let end = Instant::now() + Duration::from_millis(1500);
            loop {
                match self.rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
                    Ok(Msg::Closed(g)) if g == self.gen => break,
                    Ok(_) => {}
                    Err(_) => break,
                }
            }
            l.conn.close();
        }
    }

    // ── connessione

    fn dial(&mut self) {
        let idx = self.broker.unwrap_or(self.probe_idx);
        let Some(b) = self.net.get(idx).cloned() else { self.end = true; return };
        self.gen = self.gen.wrapping_add(1);
        let r = Conn::dial(&b, &self.sh.quit).and_then(|c| {
            let c = Arc::new(c);
            let (c2, tx, gen) = (c.clone(), self.tx.clone(), self.gen);
            std::thread::Builder::new().name("room-rx".into()).stack_size(STACK).spawn(move || {
                let _ = c2.read_loop(gen, &tx);
                let _ = tx.send(Msg::Closed(gen));
            })?;
            if let Err(e) = c.send(&mqtt::connect(&self.cid, 45)) { c.close(); return Err(e); }
            Ok(c)
        });
        let now = Instant::now();
        match r {
            Ok(conn) => self.link = Some(Link { conn, phase: Phase::Connack, since: now, ping_at: now + MQTT_PING, ping_sent: None }),
            Err(_) => self.failed(),
        }
    }

    fn drop_link(&mut self) {
        let Some(l) = self.link.take() else { return };
        l.conn.close();
        // una linea durata poco non azzera l'attesa: evita di martellare un broker che ci caccia
        if l.phase == Phase::Up && l.since.elapsed() > Duration::from_secs(30) { self.tries = 0; }
        self.failed();
    }

    fn failed(&mut self) {
        let now = Instant::now();
        // l'host che non ha ancora un codice prova subito il broker seguente
        if self.broker.is_none() {
            self.probe_idx = (self.probe_idx + 1) % self.net.len().max(1);
            if self.probe_idx != 0 { self.next_dial = now; return; }
        }
        let base = 1000u64 << self.tries.min(5);
        let wait = base.min(30_000) * (75 + u64::from(rnd::<1>()[0]) * 50 / 255) / 100;
        self.tries += 1;
        self.next_dial = now + Duration::from_millis(wait);
        let mut g = self.sh.lock();
        g.problem = Some("Collegamento assente: riprovo da solo.".into());
        g.ping = None;
        self.dirty |= g.set_status(Status::Offline);
    }

    fn online(&mut self, at: Instant) {
        let now = Instant::now();
        if let Some(l) = &mut self.link { l.phase = Phase::Up; l.since = now; l.ping_at = now; }
        {
            let mut g = self.sh.lock();
            if self.broker.is_none() {
                self.broker = Some(self.probe_idx);
                g.code = make_code(self.probe_idx, &self.secret);
            }
            g.problem = None;
            g.set_status(Status::Online);
            g.urgent = self.host;
        }
        self.dirty = true;
        // il silenzio durante la mia caduta non e' colpa degli altri
        for p in self.peers.values_mut() { if p.name.is_some() { p.last = Some(at); } }
        self.host_last = at;
        self.pending.clear();
        self.burst = BURST;
        self.next_hi = now;
    }

    fn raw(&mut self, d: &[u8]) -> bool {
        let Some(l) = &self.link else { return false };
        if l.conn.send(d).is_ok() { return true; }
        self.drop_link();
        false
    }

    fn post(&mut self, b: Body) -> bool {
        self.seq += 1;
        let topic = if self.host && !matches!(b, Body::Probe) { self.keys.to_guests.clone() } else { self.keys.to_host.clone() };
        let env = Env { f: self.id, s: self.seq, t: self.sh.clock.now(), a: self.ack, b };
        let Some(d) = self.keys.seal(&topic, &env) else { return false };
        self.raw(&mqtt::publish(&topic, &d))
    }

    // ── scadenze

    fn deadline(&mut self) -> Instant {
        let now = Instant::now();
        let Some(l) = &self.link else { return self.next_dial };
        if l.phase != Phase::Up { return l.since + SETUP_WAIT; }
        let mut d = l.ping_sent.map_or(l.ping_at, |s| s + MQTT_PONG_WAIT);
        if self.host {
            if !self.order.is_empty() { d = d.min(self.state_due()); }
            for p in self.peers.values_mut() {
                if let (Some(_), Some(t)) = (&p.name, p.last) { d = d.min(t + SILENCE); }
                if !p.wait.is_empty() { d = d.min(p.cmds.free_at(CMDS_PER_S, now).unwrap_or(now)); }
            }
        } else {
            d = d.min(self.next_hi);
            if !self.gone_sent { d = d.min(self.host_last + SILENCE); }
            let life = self.sh.lock().out.front().map(|o| o.1 + CMD_LIFE);
            if let Some(life) = life {
                let slot = if self.ack > 0.0 { self.out.free_at(CMDS_PER_S - 1, now).unwrap_or(now) } else { life };
                d = d.min(slot.min(life));
            }
        }
        d
    }

    fn state_due(&self) -> Instant {
        let g = self.sh.lock();
        self.last_state + if g.urgent { Duration::from_millis(50) } else if g.soft { Duration::from_secs(1) } else { REPEAT }
    }

    fn timers(&mut self) {
        let now = Instant::now();
        let Some(l) = &mut self.link else { return };
        if l.phase != Phase::Up {
            if now >= l.since + SETUP_WAIT { self.drop_link(); }
            return;
        }
        match l.ping_sent {
            Some(s) if now >= s + MQTT_PONG_WAIT => { self.drop_link(); return; }
            None if now >= l.ping_at => {
                l.ping_sent = Some(now);
                if !self.raw(&mqtt::PING) { return; }
            }
            _ => {}
        }
        if self.host { self.host_timers(now) } else { self.guest_timers(now) }
    }

    fn host_timers(&mut self, now: Instant) {
        let late: Vec<u64> = self.order.iter().copied().filter(|id| {
            self.peers.get(id).and_then(|p| p.last).is_none_or(|t| now >= t + SILENCE)
        }).collect();
        for id in late { self.remove(id, false); }
        let orders = std::mem::take(&mut self.sh.lock().orders);
        for o in orders {
            match o {
                Order::Mute(id, on) => {
                    let Some(p) = self.peers.get_mut(&id).filter(|p| p.name.is_some()) else { continue };
                    p.mute = on;
                    if on { p.wait.clear(); self.muted.insert(p.raw.clone()); } else { self.muted.remove(&p.raw); }
                    self.roster_changed();
                }
                Order::Kick(id) => {
                    let Some(p) = self.peers.get_mut(&id).filter(|p| p.name.is_some()) else { continue };
                    p.out = true;
                    self.banned.insert(p.raw.clone());
                    self.post(Body::Out { to: id });
                    self.remove(id, true);
                }
            }
        }
        self.run_cmds(now);
        if self.order.is_empty() {
            let mut g = self.sh.lock();
            g.urgent = false;
            g.soft = false;
        } else if now >= self.state_due() {
            self.send_state();
        }
    }

    fn guest_timers(&mut self, now: Instant) {
        if now >= self.next_hi {
            let n = self.sh.lock().name.clone();
            let t0 = self.sh.clock.now();
            self.pending.push_back((t0, now));
            if self.pending.len() > 40 { self.pending.pop_front(); }
            self.next_hi = now + if self.burst > 0 { self.burst -= 1; BURST_GAP } else { HELLO };
            if !self.post(Body::Hi { n, t0 }) && self.link.is_none() { return; }
        }
        if !self.gone_sent && now >= self.host_last + SILENCE { self.host_gone(); }
        loop {
            let c = {
                let mut g = self.sh.lock();
                while g.out.front().is_some_and(|o| now >= o.1 + CMD_LIFE) { g.out.pop_front(); }
                if self.ack <= 0.0 || g.out.is_empty() || !self.out.take(CMDS_PER_S - 1, now) { break; }
                g.out.pop_front()
            };
            if let Some((c, _)) = c { if !self.post(Body::Cmd(c)) { break; } }
        }
    }

    // ── arrivi

    fn packet(&mut self, p: Pkt, at: Instant) {
        let Some(l) = &mut self.link else { return };
        match (p, l.phase) {
            (Pkt::Connack(0), Phase::Connack) => {
                l.phase = Phase::Suback;
                let t = if self.host { &self.keys.to_host } else { &self.keys.to_guests };
                let d = mqtt::subscribe(t);
                self.raw(&d);
            }
            (Pkt::Suback(true), Phase::Suback) => {
                if self.host {
                    l.phase = Phase::Probe;
                    self.post(Body::Probe);
                } else {
                    self.online(at);
                }
            }
            (Pkt::Connack(_) | Pkt::Suback(_), _) => self.drop_link(),
            (Pkt::Pong, _) => {
                if let Some(s) = l.ping_sent.take() {
                    l.ping_at = at + MQTT_PING;
                    if self.host { self.set_ping(at.saturating_duration_since(s).as_secs_f64() * 1000.0); }
                }
            }
            (Pkt::Publish { topic, data }, ph) => {
                let mine = if self.host { &self.keys.to_host } else { &self.keys.to_guests };
                if topic != *mine { return; }
                let Some((e, from_host)) = self.keys.open(&topic, &data) else { return };
                if self.host {
                    if e.f == self.id {
                        if ph == Phase::Probe && matches!(e.b, Body::Probe) && e.s == self.seq { self.online(at); }
                    } else if ph == Phase::Up { self.from_guest(e, at); }
                } else if ph == Phase::Up && from_host { self.from_host(e, at); }
            }
            (Pkt::Other, _) => {}
        }
    }

    fn set_ping(&mut self, ms: f64) {
        let mut g = self.sh.lock();
        g.ping = Some(g.ping.map_or(ms, |p| p + (ms - p) * 0.3));
    }

    // ── host

    fn from_guest(&mut self, e: Env, at: Instant) {
        if !self.peers.contains_key(&e.f) && self.peers.len() >= MAX_PEERS {
            // via il piu' vecchio non presente: i suoi messaggi ripetuti restano comunque scaduti
            let old = self.peers.iter().filter(|p| p.1.name.is_none()).min_by_key(|p| p.1.last).map(|p| *p.0);
            match old { Some(k) => { self.peers.remove(&k); } None => return }
        }
        let t1 = self.sh.clock.at(at);
        let fresh = e.a > 0.0 && (-50.0..=STALE_MS).contains(&(t1 - e.a));
        let room = self.order.len() + 1 < MAX_MEMBERS;
        let p = self.peers.entry(e.f).or_default();
        if !p.replay.fresh(e.s) { return; }
        if p.gone {
            if p.out && matches!(e.b, Body::Hi { .. }) && p.his.take(2, at) { self.post(Body::Out { to: e.f }); }
            return;
        }
        if fresh || p.last.is_none() { p.last = Some(at); }
        match e.b {
            Body::Hi { n, t0 } => {
                if !t0.is_finite() || !p.his.take(20, at) { return; }
                let full = p.name.is_none() && !room;
                // si entra solo dopo aver dimostrato di leggere le risposte di adesso
                let enter = fresh && !full && p.name.is_none();
                let n = clean_name(&n);
                let raw = n.to_lowercase();
                if enter && self.banned.contains(&raw) {
                    (p.gone, p.out) = (true, true);
                    self.post(Body::Pong { to: e.f, t0, t1, full });
                    self.post(Body::Out { to: e.f });
                    return;
                }
                if enter {
                    let name = self.free_name(&n);
                    let mute = self.muted.contains(&raw);
                    if let Some(p) = self.peers.get_mut(&e.f) { (p.name, p.raw, p.mute) = (Some(name.clone()), raw, mute); }
                    self.order.push(e.f);
                    self.sh.lock().push(Ev::Joined(name));
                    self.roster_changed();
                }
                self.post(Body::Pong { to: e.f, t0, t1, full });
            }
            Body::Cmd(c) => {
                if !fresh || p.name.is_none() || p.wait.len() >= MAX_WAIT { return; }
                let Some(cmd) = clean_cmd(c) else { return };
                p.wait.push_back(cmd);
                self.run_cmds(at);
            }
            Body::Bye if fresh => self.remove(e.f, true),
            _ => {}
        }
    }

    fn run_cmds(&mut self, now: Instant) {
        let perm = self.sh.lock().perm;
        for p in self.peers.values_mut() {
            let Some(who) = &p.name else { continue };
            while !p.wait.is_empty() && p.cmds.take(CMDS_PER_S, now) {
                let Some(mut cmd) = p.wait.pop_front() else { break };
                // vale anche per un'app modificata: decide questo PC, non il suo
                if p.mute || !perm.allows(&cmd) { continue; }
                if let Cmd::Add(i) = &mut cmd { i.who = who.clone(); }
                self.sh.lock().push(Ev::Cmd { who: who.clone(), cmd });
                self.dirty = true;
            }
        }
    }

    fn free_name(&self, n: &str) -> String {
        let g = self.sh.lock();
        let used = |x: &str| g.roster.iter().any(|r| r.name.to_lowercase() == x.to_lowercase());
        if !used(n) { return n.into(); }
        (2..).map(|i| format!("{} {i}", clean_text(n, MAX_NAME - 2))).find(|x| !used(x)).unwrap_or_default()
    }

    fn remove(&mut self, id: u64, gone: bool) {
        self.order.retain(|x| *x != id);
        let Some(p) = self.peers.get_mut(&id) else { return };
        p.gone = gone;
        p.wait.clear();
        if let Some(n) = p.name.take() {
            self.sh.lock().push(Ev::Left(n));
            self.roster_changed();
        }
    }

    fn roster_changed(&mut self) {
        let all: Vec<Member> = self.order.iter().filter_map(|i| { let p = self.peers.get(i)?; Some(Member { id: *i, name: p.name.clone()?, mute: p.mute }) }).collect();
        let mut g = self.sh.lock();
        g.roster = std::iter::once(Member { id: self.id, name: g.name.clone(), mute: false }).chain(all).collect();
        g.urgent = true;
        drop(g);
        self.dirty = true;
    }

    fn send_state(&mut self) {
        let (mut s, m, p) = {
            let mut g = self.sh.lock();
            g.urgent = false;
            g.soft = false;
            (g.state.clone(), g.roster.iter().map(|m| (m.id, m.name.clone(), m.mute)).collect::<Vec<_>>(), g.perm)
        };
        if let Some(s) = &mut s {
            // riportata ad ora: chi riceve non deve sommare secondi di deriva
            let t = self.sh.clock.now();
            s.pos = s.pos_at(t);
            s.at = t;
            // titoli pieni di emoji potrebbero sforare i 16 KB: si accorcia la coda
            let size = |s: &Wire| serde_json::to_vec(s).map_or(0, |v| v.len());
            while !s.q.is_empty() && size(s) > MAX_MSG - 2048 { s.q.pop(); }
        }
        self.last_state = Instant::now();
        self.post(Body::St { s, m, p });
    }

    // ── ospite

    fn from_host(&mut self, e: Env, at: Instant) {
        if self.host_id.is_some_and(|h| h != e.f) { return; }
        let t3 = self.sh.clock.at(at);
        let mine = if let Body::Pong { to, t0, .. } = &e.b {
            *to == self.id && {
                let had = self.pending.len();
                self.pending.retain(|p| p.0 != *t0);
                had != self.pending.len()
            }
        } else { false };
        if !mine {
            // prima della mia prima risposta non so che ore sono dall'host: non mi fido di nulla
            let Some(h) = self.sh.lock().sync.host_ms(t3) else { return };
            if !(-2000.0..=STALE_MS).contains(&(h - e.t)) { return; }
        }
        if !self.host_replay.fresh(e.s) { return; }
        self.host_id = Some(e.f);
        self.ack = self.ack.max(e.t);
        self.host_last = at;
        match e.b {
            Body::Pong { t0, t1, full, .. } if mine => {
                let rtt = (t3 - t0) - (e.t - t1);
                if !t1.is_finite() || t1 > e.t || !(-10.0..STALE_MS).contains(&rtt) { return; }
                if full { return self.over("La stanza è piena (massimo 8 persone)"); }
                let jumped = self.sh.lock().sync.round(t0, t1, e.t, t3);
                self.resync(jumped);
                self.set_ping(rtt.max(0.0));
                let first = *self.first_pong.get_or_insert(at);
                let mut g = self.sh.lock();
                if !g.ready && (g.sync.n >= READY_SAMPLES || at.saturating_duration_since(first) > Duration::from_millis(2500)) {
                    g.ready = true;
                    if let Some(n) = g.now(&self.sh.clock) {
                        g.push(Ev::State(n));
                        self.dirty = true;
                    }
                }
            }
            Body::Bye => self.over("La stanza è stata chiusa"),
            Body::Out { to } if to == self.id => self.over("Chi ha creato la stanza ti ha tolto"),
            b => {
                let jumped = self.sh.lock().sync.one_way(e.t, t3);
                self.resync(jumped);
                if let Body::St { s, m, p } = b { self.new_state(s, m, p); }
            }
        }
    }

    fn resync(&mut self, jumped: bool) {
        if jumped { self.burst = BURST; self.next_hi = Instant::now(); }
    }

    fn new_state(&mut self, s: Option<Wire>, m: Vec<(u64, String, bool)>, p: Perm) {
        let m: Vec<Member> = m.into_iter().take(MAX_MEMBERS).map(|(id, n, mute)| Member { id, name: clean_name(&n), mute }).collect();
        let s = s.map(Wire::clean);
        let mut g = self.sh.lock();
        if g.perm != p { g.perm = p; self.dirty = true; }
        if m != self.known {
            if self.host_here {
                for o in &self.known { if !m.iter().any(|x| x.id == o.id) { g.push(Ev::Left(o.name.clone())); } }
                for o in &m { if o.id != self.id && !self.known.iter().any(|x| x.id == o.id) { g.push(Ev::Joined(o.name.clone())); } }
            }
            g.roster = m.clone();
            if !m.iter().any(|x| x.id == self.id) { let me = Member { id: self.id, name: g.name.clone(), mute: false }; g.roster.push(me); }
            self.known = m;
            self.dirty = true;
        }
        if !self.host_here {
            self.host_here = true;
            self.gone_sent = false;
            g.problem = None;
            if let Some(h) = self.known.first() { g.push(Ev::Joined(h.name.clone())); }
            self.dirty = true;
        }
        // evento solo se cambia qualcosa davvero; le correzioni minute si vedono da `now()`
        let t = self.sh.clock.now();
        let t = g.sync.host_ms(t).unwrap_or(t);
        let news = match (&g.state, &s) {
            (Some(a), Some(b)) => a.i != b.i || a.p != b.p || a.q != b.q || (a.pos_at(t) - b.pos_at(t)).abs() > 250.0,
            (a, b) => a.is_some() != b.is_some(),
        };
        g.state = s;
        if news && g.ready {
            if let Some(n) = g.now(&self.sh.clock) { g.push(Ev::State(n)); }
            self.dirty = true;
        }
    }

    /// Host in silenzio: lo si aspetta ancora, puo' tornare.
    fn host_gone(&mut self) {
        self.gone_sent = true;
        self.host_here = false;
        self.known.clear();
        let mut g = self.sh.lock();
        g.state = None;
        g.ping = None;
        g.roster = vec![Member { id: self.id, name: g.name.clone(), mute: false }];
        g.problem = Some("L'host non risponde: aspetto che torni.".into());
        g.push(Ev::HostGone);
        drop(g);
        self.dirty = true;
    }

    fn over(&mut self, why: &str) {
        self.sh.lock().over = true;
        self.host_gone();
        self.sh.lock().problem = Some(why.into());
        self.end = true;
    }
}

// ───────────────────────── prove ─────────────────────────

#[cfg(all(test, feature = "test"))]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// Broker MQTT minimo: ogni messaggio va a chi e' iscritto a quell'argomento.
    fn broker() -> Vec<Broker> {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let subs: Arc<Mutex<Vec<(Vec<u8>, TcpStream)>>> = Default::default();
        std::thread::spawn(move || for s in l.incoming() {
            let (mut s, subs) = (s.unwrap(), subs.clone());
            std::thread::spawn(move || -> io::Result<()> {
                loop {
                    let mut h = [0u8; 1];
                    s.read_exact(&mut h)?;
                    let (mut raw, mut n, mut k) = (vec![h[0]], 0usize, 0);
                    loop {
                        let mut b = [0u8; 1];
                        s.read_exact(&mut b)?;
                        raw.push(b[0]);
                        n |= ((b[0] & 127) as usize) << (7 * k);
                        k += 1;
                        if b[0] & 128 == 0 { break; }
                    }
                    let mut d = vec![0u8; n];
                    s.read_exact(&mut d)?;
                    match h[0] >> 4 {
                        1 => s.write_all(&[0x20, 2, 0, 0])?,
                        8 => {
                            let t = d[4..4 + d[3] as usize].to_vec();
                            subs.lock().unwrap().push((t, s.try_clone()?));
                            s.write_all(&[0x90, 3, 0, 1, 0])?;
                        }
                        3 => {
                            let t = d[2..2 + d[1] as usize].to_vec();
                            raw.extend(&d);
                            for (_, c) in subs.lock().unwrap().iter_mut().filter(|x| x.0 == t) { let _ = c.write_all(&raw); }
                        }
                        12 => s.write_all(&[0xD0, 0])?,
                        _ => {}
                    }
                }
            });
        });
        vec![Broker { host: "127.0.0.1".into(), port, tls: false, ca: None }]
    }

    fn until(what: &str, f: impl Fn() -> bool) {
        let end = Instant::now() + Duration::from_secs(10);
        while !f() { assert!(Instant::now() < end, "mai successo: {what}"); std::thread::sleep(Duration::from_millis(20)); }
    }

    fn names(r: &Room) -> Vec<String> { r.members().into_iter().map(|m| m.name).collect() }

    fn song(t: &str) -> Now {
        Now { item: Item { uri: "spotify:track:0123456789abcdefghijAB".into(), title: t.into(), dur: 200_000, ..Default::default() }, playing: true, ..Default::default() }
    }

    #[test]
    fn firma_legata_al_codice() {
        let sign = new_sign();
        let secret = secret_of(sign.public_key().as_ref());
        let (host, guest) = (Keys::new(&secret, sign), Keys::new(&secret, new_sign()));
        let env = |f| Env { f, s: 1, t: 1.0, a: 1.0, b: Body::Bye };
        let t = host.to_guests.clone();
        assert!(guest.open(&t, &host.seal(&t, &env(host.id())).unwrap()).unwrap().1);
        // con il codice in mano, ma senza la firma dell'host
        assert!(!guest.open(&t, &guest.seal(&t, &env(guest.id())).unwrap()).unwrap().1);
        assert!(guest.open(&t, &guest.seal(&t, &env(host.id())).unwrap()).is_none());
        // un messaggio vero dell'host, cifrato di nuovo per l'altro argomento
        let m = host.seal(&t, &env(host.id())).unwrap();
        let plain = guest.aead.decrypt(XNonce::from_slice(&m[1..25]), Payload { msg: &m[25..], aad: t.as_bytes() }).unwrap();
        let ct = guest.aead.encrypt(XNonce::from_slice(&[7; 24]), Payload { msg: &plain, aad: guest.to_host.as_bytes() }).unwrap();
        assert!(host.open(&guest.to_host, &[&[WIRE_V][..], &[7; 24], &ct].concat()).is_none());
    }

    #[test]
    fn codici() {
        let c = make_code(1, &secret_of(&[3; 32]));
        assert_eq!(parse_code(&c.to_lowercase()).unwrap(), (1, secret_of(&[3; 32])));
        // le stanze di prima: primo carattere senza il segno della firma
        let mut v = vec![0u8; CODE_LEN - 2];
        v.extend(check(&v.clone()));
        let old: String = v.iter().map(|d| ALPHA[*d as usize] as char).collect();
        assert!(parse_code(&old).unwrap_err().contains("vecchia"));
    }

    #[test]
    fn nessuno_si_finge_un_altro() {
        let net = broker();
        let host = Room::create_on(net.clone(), "Ada", || {});
        until("codice", || !host.code().is_empty());
        host.publish(song("Vera"));
        let guest = Room::join_on(net.clone(), &host.code(), "Bea", || {}).unwrap();
        until("la canzone arriva", || guest.now().is_some_and(|n| n.item.title == "Vera"));
        until("presenti", || names(&host) == ["Ada", "Bea"] && names(&guest) == ["Ada", "Bea"]);
        host.events();

        // app modificata: ha il codice, conosce gli id e scrive quello che vuole
        let bad = Keys::new(&parse_code(&host.code()).unwrap().1, new_sign());
        let host_id = { let g = guest.sh.lock(); g.state.as_ref().unwrap().at };
        let mut c = TcpStream::connect(("127.0.0.1", net[0].port)).unwrap();
        c.write_all(&mqtt::connect("cattivo", 45)).unwrap();
        c.write_all(&mqtt::subscribe(&bad.to_guests)).unwrap();
        c.set_read_timeout(Some(Duration::from_secs(8))).unwrap();
        let (mut par, mut buf, mut seen) = (mqtt::Parser::default(), [0u8; 4096], None);
        while seen.is_none() {
            let (n, mut p) = (c.read(&mut buf).unwrap(), vec![]);
            par.feed(&buf[..n], &mut p).unwrap();
            for p in p { if let Pkt::Publish { topic, data } = p { if let Some((Env { f, b: Body::St { m, .. }, .. }, true)) = bad.open(&topic, &data) { seen = Some((f, m[1].0)); } } }
        }
        let (ada, bea) = seen.unwrap();
        let mut send = |topic: &str, f: u64, s: u64, b: Body| {
            let d = bad.seal(topic, &Env { f, s, t: host_id + 2000.0, a: host_id, b }).unwrap();
            c.write_all(&mqtt::publish(topic, &d)).unwrap();
        };
        for (i, f) in [ada, bad.id()].into_iter().enumerate() {
            let s = 100_000 + i as u64 * 10;
            send(&bad.to_guests, f, s, Body::St { s: Some(Wire::from_now(&song("Falsa"), host_id)), m: vec![(ada, "Falso".into(), false)], p: Perm::NONE });
            send(&bad.to_guests, f, s + 1, Body::Bye);
        }
        send(&bad.to_host, bea, 100_000, Body::Cmd(Cmd::Next));
        send(&bad.to_host, bea, 100_001, Body::Bye);
        std::thread::sleep(Duration::from_millis(600));
        assert!(!guest.ended());
        assert_eq!(guest.now().unwrap().item.title, "Vera");
        assert_eq!(names(&guest), ["Ada", "Bea"]);
        assert_eq!(names(&host), ["Ada", "Bea"]);
        assert_eq!(guest.can(), Perm::default());
        assert!(host.events().iter().all(|e| !matches!(e, Ev::Cmd { .. } | Ev::Left(_))));

        // e quelli veri funzionano ancora
        guest.send(Cmd::Pause);
        until("comando vero", || host.events().iter().any(|e| matches!(e, Ev::Cmd { who, cmd: Cmd::Pause } if who == "Bea")));
        host.leave();
        until("saluto vero", || guest.ended());
    }

    #[test]
    fn permessi_ed_espulsione() {
        let net = broker();
        let host = Room::create_on(net.clone(), "Ada", || {});
        until("codice", || !host.code().is_empty());
        host.publish(song("Vera"));
        let bea = Room::join_on(net.clone(), &host.code(), "Bea", || {}).unwrap();
        let ugo = Room::join_on(net.clone(), &host.code(), "Ugo", || {}).unwrap();
        until("presenti", || names(&host).len() == 3 && names(&bea).len() == 3 && names(&ugo).len() == 3 && bea.now().is_some());
        let id = |n: &str| host.members().iter().find(|m| m.name == n).unwrap().id;
        let got = |c: &Cmd| host.events().into_iter().any(|e| matches!(e, Ev::Cmd { cmd, .. } if cmd == *c));

        // i saltelli vietati non passano nemmeno se l'app li manda lo stesso, il resto si'
        host.set_perm(Perm { skip: false, ..Default::default() });
        until("permessi arrivati", || !bea.can().skip && bea.can().pause);
        host.events();
        bea.send(Cmd::Next);
        bea.send(Cmd::Seek(5000));
        let (mut seek, mut next) = (false, false);
        until("salto permesso", || got(&Cmd::Seek(5000)));
        host.events().iter().for_each(|e| if let Ev::Cmd { cmd, .. } = e { seek |= *cmd == Cmd::Seek(5000); next |= *cmd == Cmd::Next; });
        assert!(!next && !seek);

        // una lista lunga parte, tagliata a quanto ci sta
        let rest = vec![("spotify:track:0123456789abcdefghijAB".to_string(), "Titolo 😀😀😀😀😀😀😀😀😀😀".repeat(9), "Artista".repeat(9), 1u64); 300];
        bea.send(Cmd::Start(Start { first: song("Prima").item, rest, ctx: String::new() }));
        let n = std::cell::Cell::new(0);
        until("lista", || { for e in host.events() { if let Ev::Cmd { cmd: Cmd::Start(s), .. } = e { n.set(s.rest.len()); } } n.get() > 0 });
        assert!(n.get() > 20 && n.get() <= MAX_LIST, "{}", n.get());

        // solo ascolto per uno, gli altri no
        host.set_mute(id("Ugo"), true);
        until("zittito", || ugo.can() == Perm::NONE && bea.can().pause);
        ugo.send(Cmd::Pause);
        std::thread::sleep(Duration::from_millis(400));
        assert!(!got(&Cmd::Pause));

        // fuori, e con quel nome non rientra
        host.kick(id("Ugo"));
        until("fuori", || ugo.ended() && names(&host) == ["Ada", "Bea"] && names(&bea) == ["Ada", "Bea"]);
        assert!(ugo.problem().unwrap().contains("tolto"));
        let again = Room::join_on(net, &host.code(), "ugo", || {}).unwrap();
        until("respinto", || again.ended());
        assert_eq!(names(&host), ["Ada", "Bea"]);
        assert!(!bea.ended());
    }

    /// Un salto di chi guida deve arrivare subito agli altri.
    #[test]
    fn salto_arriva_subito() {
        let net = broker();
        let host = Room::create_on(net.clone(), "Ada", || {});
        until("codice", || !host.code().is_empty());
        host.publish(song("Una"));
        let g = Room::join_on(net, &host.code(), "Bea", || {}).unwrap();
        until("arriva", || g.now().is_some());
        for (t, pos) in [("Una", 90_000.0), ("Due", 0.0), ("Due", 30_000.0)] {
            host.publish(Now { pos_ms: pos, ..song(t) });
            let at = Instant::now();
            until("salto", || g.now().is_some_and(|n| n.item.title == t && (n.pos_ms - pos).abs() < 400.0));
            assert!(at.elapsed() < Duration::from_millis(300), "{:?}", at.elapsed());
        }
    }
}
