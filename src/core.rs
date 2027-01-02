//! Stato condiviso e lavori in sottofondo. L'interfaccia non aspetta mai la rete.
use crate::{api::*, lang, local, room};
use crate::chase::{Chase, Do, See};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{atomic::*, mpsc, Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

#[derive(Clone, Default, Debug)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub first: String,
    pub aid: String,
    pub album: String,
    pub img: String,
    pub th: String,
    pub dur: u64,
    pub alid: String,
}
#[derive(Clone, Default)]
pub struct Pl {
    /// si possono aggiungere brani
    pub own: bool,
    pub id: String,
    pub uri: String,
    pub name: String,
    pub sub: String,
    pub img: String,
    pub th: String,
}
#[derive(Clone)]
pub struct Line {
    pub t: f64,
    pub end: f64,
    /// tempi delle parole veri, non stimati
    pub sure: bool,
    pub x: String,
    pub w: Vec<(f64, String)>,
}
#[derive(Clone, Default)]
pub struct Panel {
    pub head: Option<Pl>,
    pub query: String,
    pub tracks: Vec<Track>,
    pub cards: Vec<Pl>,
    pub total: usize,
    pub off: usize,
    pub busy: bool,
    pub msg: String,
    /// playlist pronte del genere scelto: ci sono sempre, anche senza la ricerca
    pub base: Vec<Pl>,
    /// Spotify chiede di aspettare: a quest'ora si riprova da soli
    pub again: Option<Instant>,
}
/// Una fila della pagina Esplora.
#[derive(Clone)]
pub struct Shelf {
    pub title: String,
    pub cards: Vec<Pl>,
    pub round: bool,
}
#[derive(Clone)]
pub struct Dj {
    pub blocks: Vec<(String, Vec<Track>)>,
    pub at: usize,
}
#[derive(Clone)]
pub struct Jam {
    pub url: String,
    pub added: Vec<(String, String)>,
    pub stop: Arc<AtomicBool>,
}
pub struct St {
    pub tr: Track,
    pub playing: bool,
    pub pos: f64,
    pub at: Instant,
    pub vol: f32,
    pub online: bool,
    pub started: bool,
    pub hold: Instant,
    pub vol_hold: Instant,
    pub expect: Option<(String, Instant)>,
    /// gli artisti del brano di adesso come li scrive Spotifast: Spotify puo' scriverli in un altro modo
    heard: String,
    last_pos: u64,
    /// posizione meno orologio, ultime letture: una lettura vecchia sbaglia sempre per difetto, quindi vale la piu' alta
    off: Vec<(Instant, f64)>,
    poke: Instant,
    epoch: Instant,
    pub pls: Vec<Pl>,
    pub pl_msg: String,
    pub queue: Vec<Track>,
    pub panel: Option<Panel>,
    pub lyr: Option<Arc<Vec<Line>>>,
    pub lyr_msg: String,
    /// testo intero senza tempi, quando e' l'unica cosa che c'e'
    pub plain: Vec<String>,
    lyr_sf: bool,
    /// righe di Spotify e tempi veri delle parole: si uniscono appena ci sono tutti e due
    sf: Vec<(f64, String)>,
    words: Option<Vec<Line>>,
    pub artist_img: String,
    pub toast: (String, Instant),
    pub logged: bool,
    pub log_msg: String,
    pub logging: bool,
    pub dj: Option<Dj>,
    pub dj_busy: bool,
    pub jam: Option<Jam>,
    pub room: Option<Arc<room::Room>>,
    /// da ospite: quando ho dato io l'ultimo comando alla stanza
    pub room_mine: Option<Instant>,
    /// il mio nome su Spotify, vuoto finche' non si sa
    pub me: String,
    /// 0 in ordine, 1 casuale, 2 casuale con brani nuovi
    pub shuf: u8,
    /// 0 mai, 1 tutto, 2 questo brano
    pub rep: u8,
    pub mode_hold: Instant,
    /// DJ ufficiale: 0 niente, 1 aspetto che parta nell'app di Spotify, 2 sta suonando li'
    pub alex: u8,
    /// brani salvati tra i preferiti, per quel che se ne sa
    pub saved: HashMap<String, bool>,
    /// timer: Some(None) = a fine brano
    pub sleep: Option<Option<Instant>>,
    pub sound: Option<crate::sound::Sound>,
    pub sound_busy: bool,
    pub devices: Vec<(String, String, bool)>,
    pub explore: Arc<Vec<Shelf>>,
    pub explore_busy: bool,
    explored: bool,
    /// da dove viene la musica: uri della playlist, "fav" per i brani salvati, vuoto se non si sa
    pub ctx: String,
    /// partita adesso: quando, e il titolo che suonava prima. Vuoto appena si sente il brano nuovo
    pub ctx_new: Option<(Instant, String)>,
    ctx_ask: Instant,
    ctx_first: bool,
    /// modalita' scelta a canzone iniziata: aspetta la fine, cosi' la musica non si interrompe
    pend: Option<Pend>,
    /// dove deve stare la canzone dopo un cambio di modalita': se torna all'inizio la si rimette li'
    keep: Option<(String, Instant)>,
    shuf_late: bool,
    /// suona un elenco preparato qui (casuale intelligente), non la playlist vera
    listed: bool,
    /// l'elenco intero, l'ultimo brano mandato a Spotify, e da quale brano riprende la playlist quando finisce
    list: Vec<Track>,
    last: String,
    then: Option<Track>,
    /// aggiunti a mano alla coda di Spotify, che non li lascia togliere: se l'ordine cambia si saltano quando arrivano
    added: Vec<String>,
    skip: (Vec<String>, u64),
    ins: usize,
    /// quante volte si e' scelto cosa ascoltare: chi lavora in ritardo vede se nel frattempo e' cambiato
    plays: u64,
    /// quello che si sta ascoltando: brano, ultimo momento in cui suonava, quanto si e' sentito davvero
    hear: (u64, Track, u32, f64, Instant, f64),
    pub stats: Option<Arc<(crate::stats::Span, i64, crate::stats::Sum)>>,
    pub upd: Option<crate::upd::New>,
    pub seq: u64,
    pub serial: u64,
}
/// Il numero e' la modalita': 2 e 3 (coda cambiata a mano) suonano proprio l'elenco, 0 e 1 tornano alla playlist vera dal primo brano dell'elenco.
enum Pend { List(Vec<Track>, u8), Shuf(bool) }
impl Pl {
    /// Come si riconosce la fonte che sta suonando.
    pub fn src(&self) -> &str { if self.uri.is_empty() { "fav" } else { &self.uri } }
}
impl St {
    /// Una playlist parte adesso.
    fn from(&mut self, src: &str) {
        // da ospite la musica la fa partire chi ha creato la stanza
        if self.room.as_ref().is_some_and(|r| !r.is_host()) { return }
        self.ctx = src.to_owned(); self.ctx_new = if src.is_empty() { None } else { Some((Instant::now(), self.tr.title.clone())) };
    }
    /// Questa fonte: 0 non suona, 1 sta partendo, 2 suona, 3 e' in pausa.
    pub fn src_state(&self, src: &str) -> u8 {
        if self.ctx.is_empty() || self.ctx != src { 0 } else if self.ctx_new.as_ref().is_some_and(|c| c.0.elapsed().as_secs() < 12) { 1 } else if self.playing { 2 } else { 3 }
    }
    /// I brani messi in coda a mano che devono ancora suonare.
    fn hand(&self) -> Vec<Track> { self.queue.iter().skip(1).take(self.ins).filter(|t| t.id.starts_with("spotify:")).cloned().collect() }
    fn match_words(&mut self) {
        let Some(w) = &self.words else { return };
        if let Some(l) = if self.sf.is_empty() { Some(w.clone()) } else { crate::align::fit(&self.sf, w) } { self.lyr = Some(Arc::new(l)) }
    }
    pub fn now(&self) -> f64 {
        let p = self.pos + if self.playing { self.at.elapsed().as_secs_f64() * 1000.0 } else { 0.0 };
        p.min(self.tr.dur as f64)
    }
    /// La posizione e' misurata dal lettore, non supposta dopo un comando.
    fn firm(&self) -> bool {
        self.expect.is_none() && self.hold < Instant::now() && (!self.playing || !self.off.is_empty() || self.alex > 0)
    }
    pub fn say(&mut self, t: impl Into<String>) {
        let t: String = t.into();
        self.toast = (lang::t(&t).to_owned(), Instant::now() + Duration::from_secs(5));
    }
}
pub enum Cmd {
    Play(bool),
    Next,
    Prev,
    Seek(u64),
    Vol(u8),
    Jump(usize),
    Shuf(bool),
    Rep(u8),
}
type Job = Box<dyn FnOnce(&Arc<Core>) + Send>;
pub struct Core {
    pub st: Mutex<St>,
    pub api: Api,
    pub ctx: OnceLock<eframe::egui::Context>,
    pub demo: AtomicBool,
    pub stop_login: AtomicBool,
    pub need_artist: AtomicBool,
    /// stiamo chiudendo tutto: Spotifast non va riaperto
    bye: AtomicBool,
    jobs: mpsc::Sender<Job>,
    cmds: mpsc::Sender<Cmd>,
    dev: Mutex<Option<String>>,
    me: OnceLock<std::sync::Weak<Core>>,
}
fn thread(name: &str, f: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().name(name.into()).stack_size(512 * 1024).spawn(f);
}
fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_owned()
}
fn s_(v: &Value) -> String { s(v) }
fn pick(a: &Value, big: bool) -> String {
    let Some(a) = a.as_array() else { return String::new() };
    let i = if big { a.first() } else { a.last() };
    i.map(|i| s(&i["url"])).unwrap_or_default()
}
pub fn track(i: &Value) -> Option<Track> {
    let id = s(&i["uri"]);
    if id.is_empty() || i["is_local"] == true {
        return None;
    }
    let ar = i["artists"].as_array();
    let im = if i["album"]["images"].is_array() { &i["album"]["images"] } else { &i["images"] };
    Some(Track {
        id,
        title: s(&i["name"]),
        artist: ar.map(|a| a.iter().map(|x| s(&x["name"])).collect::<Vec<_>>().join(", ")).unwrap_or_else(|| s(&i["show"]["name"])),
        first: ar.and_then(|a| a.first()).map(|x| s(&x["name"])).unwrap_or_default(),
        aid: ar.and_then(|a| a.first()).map(|x| s(&x["id"])).unwrap_or_default(),
        album: s(&i["album"]["name"]),
        alid: s(&i["album"]["id"]),
        img: pick(im, true),
        th: pick(im, false),
        dur: i["duration_ms"].as_u64().unwrap_or(0),
    })
}
fn pl(i: &Value, sub: String) -> Option<Pl> {
    i.is_object().then(|| Pl { id: s(&i["id"]), uri: s(&i["uri"]), name: s(&i["name"]), sub, img: pick(&i["images"], true), th: pick(&i["images"], false), own: i["collaborative"] == true })
}
pub fn parse_lrc(t: &str) -> Vec<Line> {
    let stamp = |a: &str| -> Option<f64> {
        let (m, s) = a.split_once(':')?;
        Some((m.trim().parse::<f64>().ok()? * 60.0 + s.trim().parse::<f64>().ok()?) * 1000.0)
    };
    let (mut v, mut exact): (Vec<(f64, String)>, HashMap<u64, Vec<(f64, String)>>) = (vec![], HashMap::new());
    for r in t.lines() {
        let (mut rest, mut ts) = (r.trim(), vec![]);
        while let Some((a, b)) = rest.strip_prefix('[').and_then(|x| x.split_once(']')) {
            let Some(x) = stamp(a) else { break };
            ts.push(x);
            rest = b;
        }
        // alcuni testi hanno gia' il tempo di ogni parola: <01:02.30>parola
        let (mut words, mut plain) = (vec![], String::new());
        if rest.contains('<') {
            for p in rest.split('<').skip(1) {
                if let Some((a, w)) = p.split_once('>') {
                    if let (Some(x), false) = (stamp(a), w.trim().is_empty()) {
                        words.push((x, w.trim().to_owned()));
                        plain += w.trim();
                        plain.push(' ');
                    }
                }
            }
        }
        let txt = if words.is_empty() { rest.trim().to_owned() } else { plain.trim().to_owned() };
        for x in ts {
            if !words.is_empty() {
                exact.insert(x as u64, words.clone());
            }
            v.push((x, txt.clone()));
        }
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut l = timed(v);
    for x in &mut l {
        if let Some(w) = exact.remove(&(x.t as u64)) {
            x.end = w.last().map_or(x.end, |w| w.0 + 1600.0);
            x.w = w;
            x.sure = true;
        }
    }
    l
}
/// Per ogni parola: cosa resta togliendo cori ed effetti tra parentesi, tonde o quadre, e segni senza lettere.
pub fn lead(w: &[(f64, String)]) -> Vec<String> {
    let mut deep = 0;
    let all: String = w.iter().map(|w| w.1.as_str()).collect::<Vec<_>>().join(" ");
    // una parentesi mai chiusa non deve mangiarsi il resto della riga
    let closes = all.matches([')', ']', '}', '）', '】']).count();
    let mut left = closes;
    w.iter()
        .map(|w| {
            let mut o = String::new();
            for c in w.1.chars() {
                match c {
                    '(' | '[' | '{' | '（' | '【' => if left > 0 { deep += 1 },
                    ')' | ']' | '}' | '）' | '】' => { deep = (deep - 1).max(0); left = left.saturating_sub(1) }
                    _ if deep == 0 => o.push(c),
                    _ => {}
                }
            }
            if o.chars().any(|c| c.is_alphanumeric()) { o } else { String::new() }
        })
        .collect()
}
/// Quanto dura una parola cantata: conta le sillabe, non le lettere.
fn syl(w: &str) -> f64 {
    let (mut n, mut was) = (0.0, false);
    for c in w.to_lowercase().chars() {
        let v = "aeiouyàèéìòùáíóúäëïöüâêîôûãõåæøаеёиоуыэюя".contains(c);
        if v && !was {
            n += 1.0;
        } else if ('\u{3040}'..'\u{ffef}').contains(&c) {
            n += 1.0;
        } else if c.is_alphabetic() && ('\u{0590}'..'\u{1800}').contains(&c) {
            n += 0.6; // scritture indiane, arabe, thai: le vocali sono segni o non ci sono
        }
        was = v;
    }
    let l = w.to_lowercase();
    if n > 1.0 && l.trim_end_matches(|c: char| !c.is_alphanumeric()).ends_with('e') && l.is_ascii() && l.len() > 3 {
        n -= 0.45; // la "e" finale inglese di solito e' muta
    }
    f64::max(n, 0.7) + if w.ends_with([',', '.', '?', '!', ';', ')']) { 0.55 } else { 0.0 }
}
/// Il servizio da' l'inizio di ogni riga. La velocita' del cantato la ricavo dalle righe piu' fitte della
/// stessa canzone, cosi' nelle righe seguite da una pausa le parole non rallentano.
pub fn timed(v: Vec<(f64, String)>) -> Vec<Line> {
    let cnt: Vec<f64> = v.iter().map(|x| x.1.split_whitespace().map(syl).sum()).collect();
    let mut rate: Vec<f64> = (0..v.len().saturating_sub(1)).filter(|i| cnt[*i] >= 3.0).map(|i| (v[i + 1].0 - v[i].0) / cnt[i]).filter(|r| (60.0..900.0).contains(r)).collect();
    rate.sort_by(f64::total_cmp);
    // valori tarati sui tempi veri di 24 canzoni: quasi tutti finiscono la riga prima di quanto sembra
    let pace = rate.get(rate.len() / 10).copied().unwrap_or(220.0).clamp(70.0, 480.0);
    (0..v.len())
        .map(|i| {
            let (t, x) = v[i].clone();
            let gap = v.get(i + 1).map_or(6000.0, |n| n.0 - t).max(200.0);
            let len = (gap * 0.95).min(cnt[i] * pace * 1.05 + 100.0);
            let mut c = 0.0;
            let w = x.split_whitespace().map(|w| { let a = t + len * c / cnt[i].max(0.7); c += syl(w); (a, w.to_string()) }).collect();
            Line { t, end: (t + len + 900.0).min(t + gap), sure: false, x, w }
        })
        .collect()
}

const DAY: u64 = 86400;
const DENIED: &str = "Chi ha creato la stanza non lo permette";
const LOCKED: &str = "Spotify non mostra i brani di questa playlist, ma puoi premere Riproduci.";
const WAIT: &str = "Spotify chiede di aspettare ancora {}. Riprovo da solo.";
const WAIT_PLAY: &str = "Spotify chiede di aspettare ancora {}. Intanto puoi premere Riproduci.";
/// Gli artisti letti da Spotifast sono quelli di questo brano? Spotify li scrive anche in un altro ordine, o solo in parte.
fn same_artist(a: &str, t: &Track) -> bool {
    a == t.artist || a.split(", ").any(|x| !x.is_empty() && (x == t.first || t.artist.split(", ").any(|y| y.eq_ignore_ascii_case(x))))
}
impl Core {
    pub fn new(demo: bool) -> Arc<Self> {
        let (jobs, jr) = mpsc::channel::<Job>();
        let (cmds, cr) = mpsc::channel::<Cmd>();
        let api = Api::new();
        let n = Instant::now();
        let logged = api.logged();
        let st = St { tr: Track::default(), playing: false, pos: 0.0, at: n, vol: 60.0, online: false, started: false, hold: n, vol_hold: n, expect: None, heard: String::new(), last_pos: u64::MAX, off: vec![], poke: n, epoch: n, pls: vec![], pl_msg: "Carico le playlist…".into(), queue: vec![], panel: None, lyr: None, lyr_msg: String::new(), plain: vec![], lyr_sf: false, sf: vec![], words: None, artist_img: String::new(), toast: (String::new(), n), logged, log_msg: String::new(), logging: false, dj: None, dj_busy: false, jam: None, room: None, room_mine: None, me: String::new(), shuf: 0, rep: 0, mode_hold: n, alex: 0, saved: HashMap::new(), sleep: None, sound: None, sound_busy: false, devices: vec![], explore: Arc::new(vec![]), explore_busy: false, explored: false, ctx: String::new(), ctx_new: None, ctx_ask: n, ctx_first: true, pend: None, keep: None, shuf_late: false, listed: false, list: vec![], last: String::new(), then: None, added: vec![], skip: (vec![], 0), ins: 0, plays: 0, hear: (0, Track::default(), 0, 0.0, n, 0.0), stats: None, upd: None, seq: 0, serial: 0 };
        let c = Arc::new(Core { st: Mutex::new(st), api, ctx: OnceLock::new(), demo: AtomicBool::new(demo), stop_login: AtomicBool::new(false), need_artist: AtomicBool::new(false), bye: AtomicBool::new(false), jobs, cmds, dev: Mutex::new(None), me: OnceLock::new() });
        let _ = c.me.set(Arc::downgrade(&c));
        let jr = Arc::new(Mutex::new(jr));
        for i in 0..3 {
            let (c, jr) = (c.clone(), jr.clone());
            thread(&format!("lavori{i}"), move || loop {
                let j = jr.lock().unwrap().recv();
                match j {
                    Ok(j) => j(&c),
                    Err(_) => return,
                }
                c.wake();
            });
        }
        let d = c.clone();
        thread("comandi", move || d.commands(cr));
        let d = c.clone();
        thread("stato", move || d.watch());
        if logged && !demo {
            c.job(|c| c.playlists());
        }
        c
    }
    pub fn lock(&self) -> MutexGuard<'_, St> {
        self.st.lock().unwrap_or_else(|p| p.into_inner())
    }
    pub fn wake(&self) {
        if let Some(x) = self.ctx.get() {
            x.request_repaint();
        }
    }
    /// Ferma la musica, esce dalle stanze, chiude Spotifast e poi la finestra.
    pub fn quit(self: &Arc<Self>) {
        if self.bye.swap(true, Ordering::Relaxed) { return }
        self.room_leave();
        if self.lock().playing { self.cmd_here(Cmd::Play(false)) }
        self.listen_end();
        let me = self.clone();
        thread("chiudi", move || {
            std::thread::sleep(Duration::from_millis(450)); // il tempo di far arrivare la pausa
            if !me.is_demo() { local::stop() }
            if let Some(x) = me.ctx.get() { x.send_viewport_cmd(eframe::egui::ViewportCommand::Close); x.request_repaint(); }
            // se la finestra non risponde si esce lo stesso
            std::thread::sleep(Duration::from_millis(1200));
            std::process::exit(0);
        });
    }
    pub fn is_demo(&self) -> bool {
        self.demo.load(Ordering::Relaxed)
    }
    pub fn job(&self, f: impl FnOnce(&Arc<Core>) + Send + 'static) {
        let _ = self.jobs.send(Box::new(f));
    }
    fn fail(&self, e: Err) {
        let mut st = self.lock();
        if e.auth {
            st.logged = false;
            st.log_msg = "Accesso scaduto: collega di nuovo Spotify.".into();
            drop(st);
            self.api.logout();
            return;
        }
        st.say(match e.code {
            404 => "Non trovo Spotifast tra i dispositivi: aprilo e riprova",
            403 => "Spotify non permette questo comando adesso",
            429 => "Spotify chiede di aspettare un momento",
            0 => "Connessione a Spotify assente",
            _ => "Comando non riuscito, riprova",
        });
    }

    /* ---- comandi: prima cambia lo schermo, poi parte il comando ---- */
    pub fn cmd(&self, c: Cmd) {
        // da ospite di una stanza i comandi vanno a chi l'ha creata; il volume resta personale
        if let Some(r) = self.guest() {
            let to = match &c {
                Cmd::Play(true) => room::Cmd::Play,
                Cmd::Play(false) => room::Cmd::Pause,
                Cmd::Next => room::Cmd::Next,
                Cmd::Prev => room::Cmd::Prev,
                Cmd::Seek(ms) => room::Cmd::Seek(*ms),
                Cmd::Jump(k) => match self.lock().queue.get(*k) { Some(t) => room::Cmd::Jump(t.id.clone()), None => return },
                Cmd::Vol(_) | Cmd::Rep(_) | Cmd::Shuf(_) => return self.cmd_here(c),
            };
            if !r.can().allows(&to) { return self.lock().say(DENIED) }
            r.send(to);
            // pausa e salti si sentono subito anche qui, senza aspettare il giro
            if let Cmd::Play(_) | Cmd::Seek(_) = c { self.lock().room_mine = Some(Instant::now()); self.cmd_here(c) }
            return;
        }
        self.cmd_here(c)
    }
    fn cmd_here(&self, c: Cmd) {
        // avanti con una scaletta che aspetta: parte quella
        if let Cmd::Next | Cmd::Jump(_) = c {
            let l = { let mut st = self.lock(); match st.pend.take() { Some(Pend::List(l, m)) => Some((l, m)), p => { st.pend = p; None } } };
            if let Some((mut l, m)) = l {
                let k = if let Cmd::Jump(k) = c { k.saturating_sub(1) } else { 0 };
                l.drain(..k.min(l.len().saturating_sub(1)));
                return self.fire(l, m);
            }
        }
        {
            let mut st = self.lock();
            let n = Instant::now();
            let p = st.now();
            match &c {
                Cmd::Play(on) => {
                    st.pos = p;
                    st.at = n;
                    st.playing = *on;
                    st.started |= *on && !st.tr.title.is_empty();
                    st.hold = n + Duration::from_millis(700);
                    st.off.clear();
                    st.poke = n + Duration::from_millis(750);
                }
                Cmd::Next | Cmd::Jump(_) => {
                    let k = if let Cmd::Jump(k) = c { k } else { 1 };
                    if let Some(t) = st.queue.get(k).cloned() {
                        st.queue.drain(..k);
                        drop(st);
                        self.show(t, true);
                        let mut st = self.lock();
                        st.started = true;
                    } else if !self.is_demo() {
                        st.pos = 0.0;
                        st.at = n;
                    }
                }
                Cmd::Prev => {
                    st.pos = 0.0;
                    st.at = n;
                    st.hold = n + Duration::from_millis(500);
                    st.off.clear();
                }
                Cmd::Seek(ms) => {
                    st.pos = *ms as f64;
                    st.at = n;
                    st.hold = n + Duration::from_millis(900);
                    st.off.clear();
                    st.poke = n + Duration::from_millis(950);
                }
                Cmd::Vol(v) => {
                    st.vol = *v as f32;
                    st.vol_hold = n + Duration::from_millis(1500);
                }
                Cmd::Shuf(on) => { st.shuf = *on as u8; st.mode_hold = n + Duration::from_secs(4) }
                Cmd::Rep(r) => { st.rep = *r; st.mode_hold = n + Duration::from_secs(4) }
            }
        }
        if !self.is_demo() {
            let _ = self.cmds.send(c);
        }
    }
    fn commands(self: Arc<Self>, rx: mpsc::Receiver<Cmd>) {
        let mut next: Option<Cmd> = None;
        loop {
            let mut c = match next.take() {
                Some(c) => c,
                None => match rx.recv() {
                    Ok(c) => c,
                    Err(_) => return,
                },
            };
            // mentre trascini volume o barra conta solo l'ultimo valore
            while let Ok(n) = rx.try_recv() {
                match (&c, &n) {
                    (Cmd::Vol(_), Cmd::Vol(_)) | (Cmd::Seek(_), Cmd::Seek(_)) => c = n,
                    _ => {
                        next = Some(n);
                        break;
                    }
                }
            }
            let verb = match &c {
                Cmd::Play(true) => "play".into(),
                Cmd::Play(false) => "pause".into(),
                Cmd::Next | Cmd::Jump(_) => "next".into(),
                Cmd::Prev => "previous".into(),
                Cmd::Seek(ms) => format!("seek-to {ms}"),
                Cmd::Vol(v) => format!("volume-set {v}"),
                Cmd::Shuf(on) => format!("shuffle-set {}", if *on { "on" } else { "off" }),
                Cmd::Rep(r) => format!("repeat-set {}", REP[*r as usize % 3]),
            };
            let times = if let Cmd::Jump(k) = c { k } else { 1 };
            let away = self.lock().alex == 2; // suona l'app di Spotify: si passa dai suoi server
            let mut done = !away;
            for i in 0..if away { 0 } else { times } {
                if i > 0 {
                    std::thread::sleep(Duration::from_millis(120));
                }
                done &= local::ok(&verb);
            }
            if done {
                continue;
            }
            let r = match c {
                Cmd::Play(true) => self.api.call("PUT", "/me/player/play", None),
                Cmd::Play(false) => self.api.call("PUT", "/me/player/pause", None),
                Cmd::Next | Cmd::Jump(_) => (0..times).try_fold(Value::Null, |_, _| self.api.call("POST", "/me/player/next", None)),
                Cmd::Prev => self.api.call("POST", "/me/player/previous", None),
                Cmd::Seek(ms) => self.api.call("PUT", &format!("/me/player/seek?position_ms={ms}"), None),
                Cmd::Vol(v) => self.api.call("PUT", &format!("/me/player/volume?volume_percent={v}"), None),
                Cmd::Shuf(on) => self.api.call("PUT", &format!("/me/player/shuffle?state={on}"), None),
                Cmd::Rep(r) => self.api.call("PUT", &format!("/me/player/repeat?state={}", REP[r as usize % 3]), None),
            };
            if let Err(e) = r {
                self.fail(e);
                self.wake();
            }
        }
    }

    /* ---- cosa sta suonando ---- */
    fn watch(self: Arc<Self>) {
        let (mut tried, mut web) = (false, Instant::now());
        // quante volte di fila Spotifast e Spotify hanno detto che non suona niente
        let mut lost = 0;
        loop {
            self.sleep_step();
            self.pend_step();
            self.listen_step();
            if self.lock().panel.as_ref().is_some_and(|p| !p.busy && p.again.is_some_and(|t| t <= Instant::now())) { self.more() }
            if self.is_demo() {
                std::thread::sleep(Duration::from_millis(300));
                let mut st = self.lock();
                if st.playing && st.tr.dur > 0 && st.now() >= st.tr.dur as f64 {
                    drop(st);
                    self.cmd(Cmd::Next);
                    st = self.lock();
                }
                drop(st);
                continue;
            }
            if self.lock().alex > 0 && self.alex_step(&mut web) {
                std::thread::sleep(Duration::from_millis(300));
                continue;
            }
            // con la finestra nascosta Spotifast aggiorna di rado: un comando innocuo lo sveglia e da' la posizione fresca
            let wake = { let mut st = self.lock(); let w = st.playing && st.online && st.poke < Instant::now(); if w { let k = match (st.room.is_some(), st.off.len() < 4) { (true, true) => 600, (true, _) => 6000, (_, true) => 2000, _ => 12000 }; st.poke = Instant::now() + Duration::from_millis(k); } w };
            if wake && local::ok("volume-by 0") {
                std::thread::sleep(Duration::from_millis(45));
            }
            let r = local::now();
            let on = r.is_some();
            let was = std::mem::replace(&mut self.lock().online, on);
            if was != on {
                self.wake();
            }
            match r {
                Some(Some(n)) => { lost = 0; self.seen(n) }
                Some(None) => { lost = 0; self.halt() }
                None => {
                    if !tried {
                        tried = true;
                        if !self.bye.load(Ordering::Relaxed) { local::start(); }
                    }
                    if self.api.logged() && web < Instant::now() {
                        web = Instant::now() + Duration::from_secs(4);
                        if let Ok(j) = self.api.get("/me/player?additional_types=track,episode") {
                            lost = if j["item"].is_object() { 0 } else { lost + 1 };
                            if let Some(t) = track(&j["item"]) {
                                let n = local::Now { playing: j["is_playing"] == true, title: t.title.clone(), artist: t.artist.clone(), album: t.album.clone(), pos: j["progress_ms"].as_u64().unwrap_or(0), dur: t.dur, vol: j["device"]["volume_percent"].as_f64().unwrap_or(50.0) as f32, art: t.img.clone(), shuf: j["shuffle_state"] == true, rep: rep(&j["repeat_state"]), saved: None };
                                self.seen(n);
                            }
                        }
                    } else if !self.api.logged() { lost += 1 }
                    // Spotifast chiuso e niente che suona altrove: non si resta "in riproduzione" per sempre
                    if lost > if self.api.logged() { 1 } else { 5 } { self.halt() }
                }
            }
            let (fast, room) = { let st = self.lock(); (st.playing || st.expect.is_some() || st.hold > Instant::now(), st.room.is_some()) };
            std::thread::sleep(Duration::from_millis(if room { 180 } else if fast { 350 } else { 900 }));
        }
    }
    /// Non suona piu' niente: ci si ferma dove si era arrivati.
    fn halt(&self) {
        let mut st = self.lock();
        if st.playing && st.hold < Instant::now() && st.expect.is_none() {
            st.pos = st.now();
            st.at = Instant::now();
            st.playing = false;
            self.wake();
        }
    }
    fn seen(self: &Arc<Self>, n: local::Now) {
        let t = Instant::now();
        let mut st = self.lock();
        if st.vol_hold < t {
            st.vol = n.vol;
        }
        if let (Some(v), true) = (n.saved, n.title == st.tr.title && !st.tr.id.is_empty() && st.mode_hold < t) { let id = st.tr.id.clone(); st.saved.insert(id, v); }
        if st.mode_hold < t && st.pend.is_none() {
            // il casuale "intelligente" e' una lista preparata qui: per Spotify il casuale e' spento
            if n.shuf { st.shuf = 1 } else if st.shuf == 1 && !st.listed { st.shuf = 0 }
            st.rep = n.rep;
        }
        if st.keep.as_ref().is_some_and(|k| k.1 < t || k.0 != n.title) { st.keep = None }
        if st.keep.is_some() && st.hold < t && n.pos < 5000 && st.now() > n.pos as f64 + 6000.0 {
            // cambiare modalita' ha fatto ripartire la canzone: si torna subito dov'era, e dalla prossima volta si aspetta la fine
            st.keep = None;
            st.shuf_late = true;
            let p = st.now().max(0.0) as u64;
            drop(st);
            return self.cmd(Cmd::Seek(p));
        }
        let mine = st.ctx_new.is_some();
        // la playlist scelta e' partita davvero: si sente un brano nuovo (o lo stesso, se era gia' il primo)
        if n.playing && st.ctx_new.as_ref().is_some_and(|c| c.1 != n.title || c.0.elapsed().as_millis() > 2500) { st.ctx_new = None; self.wake(); }
        if let Some((e, until)) = &st.expect {
            if *e != n.title && *until > t {
                return;
            }
            // e' il brano appena messo qui: da ora vale anche il modo in cui Spotifast scrive gli artisti
            if *e == n.title && st.tr.title == n.title && st.heard.is_empty() && st.tr.dur.abs_diff(n.dur) < 3000 { st.heard = n.artist.clone() }
            st.expect = None;
        }
        if n.title != st.tr.title || st.heard != n.artist && !same_artist(&n.artist, &st.tr) {
            if st.hold > t {
                return;
            }
            let known = st.queue.iter().find(|q| q.title == n.title && same_artist(&n.artist, q)).or_else(|| st.queue.iter().find(|q| q.title == n.title && n.dur > 0 && q.dur.abs_diff(n.dur) < 2000)).cloned();
            // dalla lista di un amico della stanza i brani arrivano senza immagine
            let known = known.map(|mut k| { if k.img.is_empty() { k.img = n.art.clone(); k.th = n.art.clone() } k });
            let heard = n.artist.clone();
            // musica partita da un'altra parte (o gia' accesa all'avvio): una sola domanda per sapere da quale playlist viene
            let ask = known.is_none() && n.playing && !mine && st.ctx_ask <= t && st.room.is_none() && st.alex == 0 && self.api.logged();
            if ask { st.ctx_first = false; st.ctx_ask = t + Duration::from_secs(20) }
            drop(st);
            if ask { self.job(|c| c.find_ctx()) }
            let tr = known.unwrap_or(Track { first: n.artist.split(", ").next().unwrap_or("").into(), title: n.title, artist: n.artist, album: n.album, img: n.art.clone(), th: n.art, dur: n.dur, ..Default::default() });
            self.show(tr, n.playing);
            let mut st = self.lock();
            st.heard = heard;
            st.pos = n.pos as f64;
            st.at = t;
            st.playing = n.playing;
            st.started |= n.playing;
            st.hold = t;
            self.wake();
            // la canzone e' cambiata da sola: ora la modalita' scelta puo' partire
            match st.pend.take() {
                Some(Pend::List(l, m)) if n.pos < 4000 && n.playing => { drop(st); self.fire(l, m) }
                Some(Pend::Shuf(on)) => { let _ = self.cmds.send(Cmd::Shuf(on)); }
                p => st.pend = p,
            }
            return;
        }
        if n.playing && st.ctx_first && st.ctx_new.is_none() && self.api.logged() {
            st.ctx_first = false;
            if st.ctx.is_empty() && st.room.is_none() { self.job(|c| c.find_ctx()) }
        }
        if n.dur > 0 && st.tr.dur.abs_diff(n.dur) > 1200 {
            st.tr.dur = n.dur; // conta quello che suona davvero
        }
        if st.hold > t {
            return;
        }
        // ripetuta, portata indietro o ripresa da un'altra parte: le misure di prima non valgono piu'
        if n.pos.saturating_add(1500) < st.last_pos && st.last_pos != u64::MAX { st.off.clear() }
        if st.playing != n.playing {
            st.off.clear();
            st.pos = n.pos as f64;
            st.at = t;
            st.playing = n.playing;
            st.started |= n.playing;
            self.wake();
        } else if n.playing && n.pos != st.last_pos {
            let e = n.pos as f64 - t.duration_since(st.epoch).as_secs_f64() * 1000.0;
            st.off.retain(|x| t.duration_since(x.0) < Duration::from_secs(25));
            st.off.push((t, e));
            let best = st.off.iter().map(|x| x.1).fold(f64::MIN, f64::max) + t.duration_since(st.epoch).as_secs_f64() * 1000.0;
            let d = best - st.now();
            if d.abs() > 25.0 {
                // piccoli scarti: si riallinea senza farsi vedere; grandi: subito
                st.pos = st.now() + if d.abs() > 400.0 { d } else { d * 0.5 };
                st.at = t;
            }
        } else if !n.playing && n.pos != st.last_pos {
            st.pos = n.pos as f64;
            st.at = t;
        }
        st.last_pos = n.pos;
    }
    /// La scaletta preparata parte adesso. Pannelli aperti e playlist attiva restano come sono.
    fn fire(&self, mut l: Vec<Track>, m: u8) {
        let mut st = self.lock();
        l.retain(|t| t.id != st.tr.id);
        let Some(first) = l.first().cloned() else { return };
        st.queue = l.iter().take(30).cloned().collect();
        if m < 3 { st.shuf = m; st.then = None }
        st.listed = m >= 2;
        // i brani aggiunti a mano suonano comunque subito dopo il primo: se l'ordine e' quello non si ripetono, altrimenti si saltano
        let mut send = l.clone();
        for a in std::mem::take(&mut st.added) { if send.get(1).is_some_and(|t| t.id == a) { send.remove(1); } else { st.skip.0.push(a) } }
        send.truncate(99);
        st.skip.1 = st.seq + 1;
        st.last = send.last().map(|t| t.title.clone()).unwrap_or_default();
        st.list = if m >= 2 { l.clone() } else { vec![] };
        st.mode_hold = Instant::now() + Duration::from_secs(4);
        st.keep = None;
        let real = (m < 2 && st.ctx.starts_with("spotify:")).then(|| st.ctx.clone());
        drop(st);
        self.show(first, true);
        self.job(move |c| {
            let sh = real.is_some() && m == 1;
            if !local::ok(if sh { "shuffle-set on" } else { "shuffle-set off" }) { let _ = c.api.call("PUT", &format!("/me/player/shuffle?state={sh}"), None); }
            let body = match &real {
                Some(u) => json!({"context_uri": u, "offset": {"uri": l[0].id}}),
                None => json!({"uris": send.iter().map(|t| &t.id).collect::<Vec<_>>()}),
            };
            let go = |fresh| { let q = c.device(fresh).map(|d| format!("?device_id={}", enc(&d))).unwrap_or_default(); c.api.call("PUT", &format!("/me/player/play{q}"), Some(body.clone())) };
            if go(false).or_else(|e| if e.code == 404 || e.code >= 500 { go(true) } else { Err(e) }).is_err() {
                // la musica va avanti da sola: si usa il casuale normale
                let mut st = c.lock();
                st.expect = None;
                if m == 3 { return st.say("Comando non riuscito, riprova") }
                st.listed = m < 2;
                st.shuf = m.min(1);
                st.say(if m == 0 { "In ordine dalla prossima playlist che avvii" } else { "Spotify non ha accettato la scaletta: uso il casuale normale" });
                drop(st);
                let _ = c.cmds.send(Cmd::Shuf(m > 0));
            }
        });
    }
    /// Tiene il conto di quello che si sente davvero e, quando cambia brano, di cosa deve venire dopo.
    fn listen_step(self: &Arc<Self>) {
        let n = Instant::now();
        let mut st = self.lock();
        let (seq, pos) = (st.seq, st.now());
        let dt = n.duration_since(st.hear.4).as_secs_f64().min(3.0) * 1000.0;
        st.hear.4 = n;
        // ripetuta: la posizione torna all'inizio dopo averla sentita quasi tutta
        let again = st.hear.0 == seq && pos < 8000.0 && st.hear.5 > pos + 15_000.0 && st.hear.3 > st.tr.dur as f64 * 0.8;
        let mut done = None;
        let fresh = st.hear.0 != seq;
        if fresh || again {
            let new = (seq, st.tr.clone(), crate::stats::now(), 0.0, n, pos);
            done = Some(std::mem::replace(&mut st.hear, new));
        }
        if st.playing && (st.tr.dur == 0 || pos < st.tr.dur as f64) { st.hear.3 += dt; st.hear.2 = crate::stats::now() }
        st.hear.5 = pos;
        if st.hear.1.id.is_empty() && !st.tr.id.is_empty() { st.hear.1 = st.tr.clone() }
        let mut next = false;
        if fresh {
            st.ins = st.ins.saturating_sub(1);
            let (id, title) = (st.tr.id.clone(), st.tr.title.clone());
            if let Some(k) = st.added.iter().position(|a| *a == id) { st.added.remove(k); }
            if seq > st.skip.1 { if let Some(k) = st.skip.0.iter().position(|a| *a == id) { st.skip.0.remove(k); next = true } }
            if st.listed && st.pend.is_none() && title == st.last {
                // finito l'elenco: il pezzo dopo, oppure di nuovo la playlist
                let rest: Vec<Track> = st.list.iter().rposition(|t| t.id == id).map_or(vec![], |k| st.list[k + 1..].to_vec());
                let m = if st.shuf == 2 { 2 } else { 3 };
                st.pend = if !rest.is_empty() { Some(Pend::List(rest, m)) } else { st.then.take().map(|t| Pend::List(vec![t], (st.shuf == 1) as u8)) };
                if let Some(Pend::List(l, _)) = &st.pend { let q = std::iter::once(st.tr.clone()).chain(l.iter().cloned()).take(30).collect(); st.queue = q; }
            }
        }
        drop(st);
        if next { self.cmd_here(Cmd::Next) }
        if let Some(h) = done { if h.3 > 5000.0 { self.job(move |_| crate::stats::add(&h.1, h.2, h.3 as u32)) } }
        static UPD: Mutex<Option<Instant>> = Mutex::new(None);
        let mut w = UPD.lock().unwrap();
        let at = w.get_or_insert(n + Duration::from_secs(if cfg!(feature = "test") { 3 } else { 20 }));
        if *at <= n { *at = n + Duration::from_secs(12 * 3600); if crate::upd::on() { self.update_check(false) } }
        drop(w);
        // ogni tanto, gli ultimi brani che Spotify ricorda: ci sono anche quelli sentiti dal telefono
        static NEXT: Mutex<Option<Instant>> = Mutex::new(None);
        let mut w = NEXT.lock().unwrap();
        let at = w.get_or_insert(n + Duration::from_secs(if cfg!(feature = "test") { 3 } else { 25 }));
        if *at <= n && self.api.logged() {
            *at = n + Duration::from_secs(2400);
            self.job(|c| if let Ok(j) = c.api.get("/me/player/recently-played?limit=50") { crate::stats::recent(&j); });
        }
    }
    /// Cerca una versione nuova. `ask`: l'ha chiesto l'utente, quindi si risponde sempre.
    pub fn update_check(&self, ask: bool) {
        self.job(move |c| {
            let r = crate::upd::check(c);
            let mut st = c.lock();
            match r {
                Ok(Some(n)) => { if st.upd.as_ref().is_none_or(|u| u.ver != n.ver) { st.say(lang::f("È uscita la versione {}: aggiornala da Personalizza", &[&n.ver])); st.upd = Some(n) } }
                Ok(None) => if ask { st.say("Hai già l'ultima versione") },
                Err(()) => if ask { st.say("Non riesco a controllare: riprova tra poco") },
            }
        });
    }
    /// L'app si chiude: si segna anche il brano a meta'.
    pub fn listen_end(&self) {
        if self.is_demo() { return }
        let h = { let mut st = self.lock(); let h = st.hear.clone(); st.hear.3 = 0.0; h };
        crate::stats::add(&h.1, h.2, h.3 as u32);
    }
    /// Prepara le statistiche di un periodo.
    pub fn stats(&self, span: crate::stats::Span, back: i64) {
        use crate::stats::*;
        self.job(move |c| {
            let demo = c.is_demo();
            let mut s = if demo { crate::demo::stats(span) } else { sum(span, back) };
            let put = |s: &Sum| { c.lock().stats = Some(Arc::new((span, back, s.clone()))); c.wake() };
            put(&s);
            if demo || !c.api.logged() { return }
            // Spotify ha gia' la classifica delle ultime 4 settimane e dell'ultimo anno: vale finche' non ho contato io tutto il periodo
            let today = (now() / 86400) as i64;
            let from = today - if span == Span::Month { 27 } else { 364 };
            if back == 0 && span != Span::Week && s.first > from {
                let r = if span == Span::Month { "short_term" } else { "long_term" };
                let get = |k: &str| c.api.keep(&format!("/me/top/{k}?time_range={r}&limit=50"), DAY / 2).ok().and_then(|j| j["items"].as_array().cloned()).unwrap_or_default();
                let (a, t) = (get("artists"), get("tracks"));
                if !a.is_empty() && !t.is_empty() {
                    // il genere: chi sta piu' in alto pesa di piu'
                    let mut g: HashMap<String, usize> = HashMap::new();
                    for (i, x) in a.iter().enumerate() { for n in x["genres"].as_array().into_iter().flatten() { *g.entry(s_(n)).or_default() += a.len() - i } }
                    if let Some((n, _)) = g.into_iter().filter(|x| !x.0.is_empty()).max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))) {
                        let n = n.chars().next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + &n[f.len_utf8()..]);
                        s.star = Some(Star::Genre(n));
                        s.star_img = pick(&a[0]["images"], true);
                    } else { s.star = None }
                    s.artists = a.iter().map(|x| Top { t: Track { first: s_(&x["name"]), artist: s_(&x["name"]), aid: s_(&x["id"]), img: pick(&x["images"], true), ..Default::default() }, ..Default::default() }).collect();
                    s.songs = t.iter().filter_map(track).map(|t| Top { t, ..Default::default() }).collect();
                    s.theirs = true;
                    return put(&s);
                }
            }
            // le foto dei primi artisti al posto della copertina
            let mut any = false;
            for a in s.artists.iter_mut().take(6).filter(|a| !a.t.aid.is_empty()) {
                if let Ok(j) = c.api.keep(&format!("/artists/{}", enc(&a.t.aid)), 30 * DAY) { let i = pick(&j["images"], true); if !i.is_empty() { a.t.img = i; any = true } }
            }
            if any { put(&s) }
        });
    }
    /// A un soffio dalla fine della canzone fa partire la scaletta che aspetta.
    fn pend_step(&self) {
        let left = |st: &St| if st.playing && st.tr.dur > 0 && st.rep != 2 && !matches!(st.sleep, Some(None)) && matches!(st.pend, Some(Pend::List(..))) { Some(st.tr.dur as f64 - st.now()) } else { None };
        let (Some(ms), seq) = ({ let st = self.lock(); (left(&st), st.seq) }) else { return };
        if ms > 850.0 { return }
        if ms > 420.0 { std::thread::sleep(Duration::from_millis((ms - 420.0) as u64)); }
        let mut st = self.lock();
        if st.seq != seq || left(&st).is_none_or(|m| m > 850.0) { return }
        if let Some(Pend::List(l, m)) = st.pend.take() { drop(st); self.fire(l, m) }
    }
    /// Mette il brano sullo schermo subito e carica il resto in sottofondo.
    fn show(self: &Self, t: Track, playing: bool) {
        let n = Instant::now();
        let mut st = self.lock();
        st.seq += 1;
        st.heard.clear();
        st.off.clear();
        st.poke = n + Duration::from_millis(600);
        let seq = st.seq;
        st.tr = t.clone();
        st.pos = 0.0;
        st.at = n;
        st.playing = playing;
        st.hold = n + Duration::from_millis(300);
        st.expect = Some((t.title.clone(), n + Duration::from_millis(3500)));
        st.lyr = None;
        st.lyr_sf = false;
        st.words = None;
        st.sf.clear();
        st.plain.clear();
        st.lyr_msg = "Cerco il testo…".into();
        // il brano era gia' in coda: si va avanti nella lista, senza richiederla
        match st.queue.iter().position(|q| q.title == t.title) { Some(i) => { st.queue.drain(..i); } None => st.queue = vec![t.clone()] }
        if let Some(d) = &mut st.dj {
            if let Some(b) = d.blocks.iter().position(|b| b.1.iter().any(|x| x.title == t.title)) {
                if b != d.at {
                    d.at = b;
                    let (name, art) = (d.blocks[b].0.clone(), t.first.clone());
                    drop(st);
                    self.job(move |c| c.speak(&format!("E adesso, {name}. Si parte con {art}.")));
                    st = self.lock();
                }
            }
        }
        if self.is_demo() {
            st.expect = None;
            st.lyr = Some(Arc::new(crate::demo::lyrics(&t)));
            return;
        }
        drop(st);
        let tt = t.clone();
        // in un filo suo: un servizio lento non deve tenere fermi i comandi, e i brani saltati non si cercano
        let me = self.ctx_self();
        thread("parole", move || {
            std::thread::sleep(Duration::from_millis(120));
            let Some(c) = me.upgrade() else { return };
            if c.lock().seq != seq { return }
            c.lyrics_sf(seq);
            let r = c.api.lyrics(&tt.title, &tt.first, &tt.album, tt.dur);
            let mut st = c.lock();
            if st.seq != seq { return }
            match r {
                Ok(f) => {
                    st.words = f.words;
                    if !st.lyr_sf { st.lyr = f.lrc.map(|l| parse_lrc(&l)).filter(|l| !l.is_empty()).map(Arc::new); }
                    st.plain = f.plain.map(|p| p.lines().map(|l| l.trim().to_owned()).collect()).unwrap_or_default();
                }
                Err(()) => { st.lyr_msg = "Il servizio dei testi non risponde".into(); drop(st); c.wake(); return }
            }
            st.lyr_msg = "Per questa canzone non c'è un testo a tempo".into();
            st.match_words();
            drop(st);
            c.wake();
        });
        // se Spotifast ha il testo di Spotify lo usa: e' quello giusto per questa versione
        let me = self.ctx_self();
        thread("testo", move || {
            for w in [1200, 1500, 2500, 4000, 8000] {
                std::thread::sleep(Duration::from_millis(w));
                let Some(c) = me.upgrade() else { return };
                if c.lock().seq != seq || c.lyrics_sf(seq) { return }
            }
        });
        if self.api.logged() {
            let me = self.ctx_self();
            thread("coda", move || {
                // Spotify aggiorna la coda con un po' di ritardo: si riprova finche' combacia
                // nella stanza il codice del brano serve subito: senza, gli altri non possono seguire
                let hurry = me.upgrade().is_some_and(|c| { let st = c.lock(); st.room.is_some() && st.tr.id.is_empty() });
                let waits: &[u64] = if hurry { &[250, 400, 700, 1200, 2000, 4000, 6000] } else { &[1800, 2500, 4000, 6000] };
                for w in waits {
                    std::thread::sleep(Duration::from_millis(*w));
                    let Some(c) = me.upgrade() else { return };
                    if c.lock().seq != seq { return }
                    let done = c.refresh_queue();
                    c.wake();
                    if done {
                        // ora si sa di chi e': se prima la foto non si era trovata, si riprova
                        if c.need_artist.load(Ordering::Relaxed) { c.artist() }
                        return;
                    }
                }
            });
            if self.need_artist.load(Ordering::Relaxed) {
                self.job(|c| c.artist());
            }
        }
    }
    fn ctx_self(&self) -> std::sync::Weak<Core> {
        self.me.get().cloned().unwrap_or_default()
    }
    fn lyrics_sf(&self, seq: u64) -> bool {
        let id = self.lock().tr.id.clone();
        let Some(v) = spotifast_lyrics(&id) else { return false };
        let mut st = self.lock();
        if st.seq == seq && !st.lyr_sf { st.lyr = Some(Arc::new(timed(v.clone()))); st.lyr_sf = true; st.sf = v; st.match_words(); }
        drop(st);
        self.wake();
        true
    }
    fn find_ctx(&self) {
        let Ok(j) = self.api.get("/me/player") else { return };
        let u = s(&j["context"]["uri"]);
        let mut st = self.lock();
        if st.ctx_new.is_some() { return }
        // il casuale intelligente e' un elenco preparato qui: per Spotify non ha una playlist, ma la fonte resta quella
        if u.is_empty() && (st.shuf == 2 || st.listed) { return }
        st.listed = false;
        st.ctx = if u.contains("collection") { "fav".into() } else { u };
        drop(st);
        self.wake();
    }
    /// Chiede la coda a Spotify; falso se non combacia ancora col brano.
    pub fn refresh_queue(&self) -> bool {
        if self.guest().is_some() || matches!(self.lock().pend, Some(Pend::List(..))) { return true }
        let Ok(j) = self.api.get("/me/player/queue") else { return false };
        let mut st = self.lock();
        // nel frattempo la coda e' stata cambiata a mano: vale quella
        if matches!(st.pend, Some(Pend::List(..))) { return true }
        let Some(now) = track(&j["currently_playing"]) else { return false };
        if now.title != st.tr.title || !same_artist(&now.artist, &st.tr) && st.tr.dur.abs_diff(now.dur) > 2000 {
            return false;
        }
        let (d, img) = (st.tr.dur, st.tr.img.clone());
        st.tr = now.clone();
        if d > 0 {
            st.tr.dur = d;
        }
        if st.tr.img.is_empty() {
            st.tr.img = img;
        }
        st.queue = std::iter::once(now).chain(j["queue"].as_array().into_iter().flatten().filter_map(track)).take(30).collect();
        true
    }
    pub fn artist(&self) {
        let (mut aid, title, seq) = { let st = self.lock(); (st.tr.aid.clone(), st.tr.title.clone(), st.seq) };
        if title.is_empty() {
            return;
        }
        if aid.is_empty() {
            aid = self.api.get("/me/player/currently-playing").ok().and_then(|j| track(&j["item"])).filter(|t| t.title == title).map(|t| t.aid).unwrap_or_default();
        }
        if aid.is_empty() {
            return;
        }
        if let Ok(j) = self.api.keep(&format!("/artists/{aid}"), 30 * DAY) {
            let mut st = self.lock();
            if st.seq == seq { st.artist_img = j["images"][0]["url"].as_str().unwrap_or("").into() }
        }
    }

    /* ---- far partire la musica ---- */
    fn device(&self, fresh: bool) -> Option<String> {
        if !fresh {
            if let Some(d) = self.dev.lock().unwrap().clone() {
                return Some(d);
            }
        }
        let j = self.api.get("/me/player/devices").ok()?;
        let v: Vec<&Value> = j["devices"].as_array()?.iter().filter(|d| d["id"].is_string() && d["is_restricted"] != true).collect();
        let d = v.iter().find(|d| s(&d["name"]).to_lowercase().contains("spotifast")).or(v.iter().find(|d| d["is_active"] == true)).or(v.iter().find(|d| d["type"] == "Computer")).or(v.first())?;
        let id = s(&d["id"]);
        *self.dev.lock().unwrap() = Some(id.clone());
        Some(id)
    }
    /// `t`: brano da mostrare subito; `rest`: cosa viene dopo, per riempire la coda senza aspettare.
    pub fn play(&self, body: Value, t: Option<Track>, rest: Vec<Track>) {
        if let Some(r) = self.guest() { return self.ask_room(r, &body, t, rest) }
        {
            let mut st = self.lock();
            st.panel = None;
            st.started = true;
            st.pend = None;
            st.listed = false;
            (st.then, st.added, st.skip.0, st.ins) = (None, vec![], vec![], 0);
            st.alex = 0;
            st.plays += 1;
            if let (2, Some(u), false) = (st.shuf, body["context_uri"].as_str().map(str::to_owned), self.is_demo()) {
                // casuale intelligente acceso: appena parte la playlist nuova la rimescolo
                st.mode_hold = Instant::now() + Duration::from_secs(12);
                let n = st.plays;
                self.job(move |c| { std::thread::sleep(Duration::from_millis(1200)); if { let st = c.lock(); st.shuf == 2 && st.plays == n } { let _ = c.smart(Some(u)); } });
            }
            st.list = if body["uris"].is_array() { t.iter().chain(&rest).cloned().collect() } else { vec![] };
            st.from(body["context_uri"].as_str().unwrap_or(""));
            if let Some(t) = &t {
                st.queue = std::iter::once(t.clone()).chain(rest).take(30).collect();
            }
        }
        if let Some(t) = t {
            self.show(t, true);
        }
        if self.is_demo() {
            return;
        }
        self.job(move |c| {
            let whole = body.get("offset").is_none().then(|| s(&body["context_uri"])).filter(|u| !u.is_empty());
            if let Some(u) = whole {
                if local::ok(&format!("play-uri {u}")) {
                    return;
                }
            }
            let go = |fresh| {
                let q = c.device(fresh).map(|d| format!("?device_id={}", enc(&d))).unwrap_or_default();
                c.api.call("PUT", &format!("/me/player/play{q}"), Some(body.clone()))
            };
            let r = go(false).or_else(|e| if e.code == 404 || e.code >= 500 { go(true) } else { Err(e) });
            if let Err(e) = r {
                let mut st = c.lock();
                st.expect = None;
                st.playing = false;
                st.from("");
                drop(st);
                c.fail(e);
            }
        });
    }
    /// Da ospite: la lista o il brano li fa partire chi ha creato la stanza, se l'ha permesso.
    fn ask_room(&self, r: Arc<room::Room>, body: &Value, t: Option<Track>, rest: Vec<Track>) {
        let can = r.can();
        let t = t.filter(|t| !t.id.is_empty());
        let ctx = s(&body["context_uri"]);
        if !can.start {
            let mut st = self.lock();
            match t {
                Some(t) if can.add => { st.say(lang::f("Chiesto alla stanza: {}", &[&t.title])); drop(st); r.send(room::Cmd::Add(item(&t))) }
                None if can.add => st.say("Nella stanza puoi aggiungere singole canzoni"),
                _ => st.say(DENIED),
            }
            return;
        }
        { let mut st = self.lock(); st.panel = None; if let Some(t) = &t { st.say(lang::f("Chiesto alla stanza: {}", &[&t.title])) } }
        // playlist intera: il pannello puo' averne letta solo una parte
        let whole = !ctx.is_empty() && body.get("offset").is_none();
        self.job(move |c| {
            let mut l: Vec<Track> = if whole && !c.is_demo() { c.songs_of(&ctx).unwrap_or_default() } else { vec![] };
            l.retain(|t| !t.id.is_empty());
            if l.is_empty() { l = t.into_iter().chain(rest).filter(|t| !t.id.is_empty()).collect() }
            let first = l.first().map(item).unwrap_or_default();
            if first.uri.is_empty() && ctx.is_empty() { return c.lock().say("Nella stanza puoi aggiungere singole canzoni") }
            r.send(room::Cmd::Start(room::Start { first, rest: l.into_iter().skip(1).take(99).map(|t| (t.id, t.title, t.artist, t.dur)).collect(), ctx }));
        });
    }
    pub fn play_from(&self, i: usize) {
        let (p, liked) = match self.lock().panel.clone() {
            Some(p) => { let l = p.head.as_ref().is_some_and(|h| h.uri.is_empty() || h.uri.contains(":artist:")); (p, l) }
            None => return,
        };
        let Some(t) = p.tracks.get(i).cloned() else { return };
        self.lock().dj = None;
        let rest = p.tracks[i + 1..].to_vec();
        let body = match &p.head {
            Some(h) if !liked => json!({"context_uri": h.uri, "offset": {"uri": t.id}}),
            _ => json!({"uris": p.tracks[i..].iter().take(100).map(|t| &t.id).collect::<Vec<_>>()}),
        };
        // brani salvati e artista: a Spotify arrivano come elenco, ma la fonte e' quella
        let src = p.head.as_ref().map(|h| h.src().to_owned()).unwrap_or_default();
        let old = self.lock().tr.title.clone();
        self.play(body, Some(t), rest);
        let mut st = self.lock();
        if !st.ctx.is_empty() || !src.is_empty() { st.from(&src); if let Some(c) = &mut st.ctx_new { c.1 = old } }
    }
    pub fn play_ctx(&self, uri: &str) {
        self.lock().dj = None;
        self.play(json!({"context_uri": uri}), None, vec![]);
    }
    /// Tutto il pannello aperto, dal primo brano.
    pub fn play_panel(&self, i: usize) {
        let Some(p) = self.lock().panel.clone() else { return };
        match &p.head {
            Some(h) if !h.uri.is_empty() && !self.is_demo() => {
                self.lock().dj = None;
                self.play(json!({"context_uri": h.uri}), p.tracks.first().cloned(), p.tracks.iter().skip(1).cloned().collect())
            }
            _ => self.play_from(i),
        }
    }
    /// Suona una lista di brani gia' pronta.
    pub fn play_songs(&self, v: Vec<Track>) {
        let Some(t) = v.first().cloned() else { return };
        // i brani arrivati dai file vecchi possono non avere il codice
        let v: Vec<Track> = v.into_iter().filter(|t| t.id.starts_with("spotify:track:") || self.is_demo()).collect();
        if v.first().is_none_or(|x| x.title != t.title) { return self.lock().say("Questa canzone non si può avviare da qui") }
        self.lock().dj = None;
        self.play(json!({"uris": v.iter().map(|t| &t.id).collect::<Vec<_>>()}), v.first().cloned(), v[1..].to_vec());
    }
    pub fn play_list(&self, p: &Pl) {
        if self.is_demo() {
            let t = crate::demo::tracks();
            self.play(Value::Null, t.first().cloned(), t[1..].to_vec());
            let mut st = self.lock();
            st.ctx = p.src().to_owned();
            return;
        }
        if !p.uri.is_empty() { return self.play_ctx(&p.uri) }
        self.lock().from("fav");
        self.job(|c| match c.api.keep("/me/tracks?limit=50&offset=0", 60) {
            Ok(j) => {
                let v: Vec<Track> = j["items"].as_array().into_iter().flatten().filter_map(|x| track(&x["track"])).collect();
                if v.is_empty() { return c.lock().say("Non hai ancora brani salvati") }
                c.lock().dj = None;
                c.play(json!({"uris": v.iter().map(|t| &t.id).collect::<Vec<_>>()}), v.first().cloned(), v[1..].to_vec());
                c.lock().from("fav");
            }
            Err(e) => { c.lock().from(""); c.fail(e) }
        });
    }
    pub fn enqueue(&self, t: Track, who: Option<String>) {
        if let Some(r) = self.guest() {
            if !r.can().add { return self.lock().say(DENIED) }
            self.lock().say(lang::f("Chiesto alla stanza: {}", &[&t.title]));
            return r.send(room::Cmd::Add(item(&t)));
        }
        let f = move |c: &Arc<Core>| {
            // entra nella coda subito e si vede; a Spotify si chiede solo se non so ancora cosa viene dopo
            let mine = c.insert(&t, false);
            let r = if mine || c.is_demo() { Ok(Value::Null) } else { c.api.call("POST", &format!("/me/player/queue?uri={}", enc(&t.id)), None) };
            match r {
                Ok(_) => {
                    let mut st = c.lock();
                    if !mine { st.added.push(t.id.clone()) }
                    match who {
                        Some(w) => {
                            st.say(lang::f("{} ha aggiunto {}", &[&w, &t.title]));
                            if let Some(j) = &mut st.jam {
                                j.added.insert(0, (w, t.title.clone()));
                                j.added.truncate(30);
                            }
                        }
                        None => st.say(lang::f("Aggiunta alla coda: {}", &[&t.title])),
                    }
                    drop(st);
                    if mine { return }
                    std::thread::sleep(Duration::from_millis(600));
                    if !c.is_demo() {
                        c.refresh_queue();
                    }
                }
                Err(e) => c.fail(e),
            }
        };
        self.job(f);
    }

    /* ---- playlist e ricerca ---- */
    pub fn playlists(&self) {
        match self.api.keep("/me/playlists?limit=50", 20) {
            Ok(j) => {
                let mut v = vec![Pl { name: lang::t("Brani che ti piacciono").into(), sub: "I tuoi preferiti".into(), own: true, img: "cuore".into(), th: "cuore".into(), ..Default::default() }];
                let me = self.who_am_i();
                v.extend(j["items"].as_array().into_iter().flatten().filter_map(|p| pl(p, s(&p["owner"]["display_name"])).map(|mut l| { l.own |= !me.is_empty() && p["owner"]["id"] == me.as_str(); l })));
                self.lock().pls = v;
            }
            Err(e) => {
                self.lock().pl_msg = "Non riesco a leggere le playlist".into();
                if e.auth {
                    self.fail(e)
                }
            }
        }
    }
    /// Il mio codice su Spotify; intanto si tiene da parte il nome, per la stanza.
    fn who_am_i(&self) -> String {
        let Ok(j) = self.api.keep("/me", 30 * DAY) else { return String::new() };
        let n = s(&j["display_name"]).trim().to_owned();
        if !n.is_empty() { self.lock().me = n }
        s(&j["id"])
    }
    pub fn open(&self, p: Pl) {
        let demo = self.is_demo();
        let mut st = self.lock();
        st.serial += 1;
        st.panel = Some(Panel { head: Some(p), tracks: if demo { crate::demo::tracks() } else { vec![] }, ..Default::default() });
        drop(st);
        if !demo {
            self.more();
        }
    }
    /// Un genere di Esplora: prima le playlist di Spotify gia' pronte, poi quello che trova la ricerca.
    pub fn genre(&self, name: &str, q: String) {
        let mut st = self.lock();
        st.serial += 1;
        let base = ready(name);
        st.panel = Some(Panel { query: q, cards: base.clone(), base, ..Default::default() });
        drop(st);
        if !self.is_demo() { self.more() }
    }
    pub fn search(&self, q: String) {
        let demo = self.is_demo();
        let mut st = self.lock();
        st.serial += 1;
        if q.is_empty() {
            st.panel = None;
            return;
        }
        let old = st.panel.take().filter(|p| p.head.is_none());
        let mut p = old.unwrap_or_default();
        if p.query != q { p.base.clear() }
        p.again = None;
        p.query = q.clone();
        p.off = 0;
        p.busy = false;
        if demo {
            p.tracks = crate::demo::tracks().into_iter().filter(|t| t.title.to_lowercase().contains(&q.to_lowercase())).collect();
            p.msg = if p.tracks.is_empty() { "Nell'anteprima ci sono solo canzoni finte: prova \"neve\"".into() } else { String::new() };
        }
        st.panel = Some(p);
        drop(st);
        if !demo {
            self.more();
        }
    }
    /// Carica la pagina successiva del pannello aperto.
    pub fn more(&self) {
        let mut st = self.lock();
        let ser = st.serial;
        let Some(p) = &mut st.panel else { return };
        if p.busy || (p.off > 0 && p.off >= p.total) {
            return;
        }
        // le playlist ufficiali di Spotify non si possono leggere: inutile chiedere
        if p.head.as_ref().is_some_and(|h| h.id.starts_with("37i9dQZ")) { p.msg = LOCKED.into(); return }
        p.busy = true;
        p.again = None;
        let (h, q, off) = (p.head.clone(), p.query.clone(), p.off);
        drop(st);
        self.job(move |c| {
            let r = match &h {
                Some(h) if h.uri.is_empty() => c.api.keep(&format!("/me/tracks?limit=50&offset={off}"), 60),
                Some(h) if h.uri.contains(":album:") => c.api.keep(&format!("/albums/{}/tracks?limit=50&offset={off}", enc(&h.id)), 30 * DAY),
                Some(h) if h.uri.contains(":artist:") => c.artist_page(h),
                Some(h) => c.api.keep(&format!("/playlists/{}/items?limit=50&offset={off}", enc(&h.id)), 60),
                None => c.api.keep(&format!("/search?q={}&type={}&limit=10&offset={off}", enc(&q.to_lowercase()), if off == 0 { "track,album,playlist" } else { "track" }), DAY),
            };
            let mut st = c.lock();
            if st.serial != ser {
                return;
            }
            let Some(p) = &mut st.panel else { return };
            p.busy = false;
            match r {
                Ok(j) => {
                    let b = if h.is_some() { &j } else { &j["tracks"] };
                    let it = b["items"].as_array().cloned().unwrap_or_default();
                    if off == 0 {
                        p.tracks.clear();
                        p.cards = p.base.clone();
                    }
                    p.tracks.extend(it.iter().filter_map(|x| if h.is_some() { track(if x["item"].is_object() { &x["item"] } else if x["track"].is_object() { &x["track"] } else { x }) } else { track(x) }));
                    if let Some(h) = h.as_ref().filter(|h| h.uri.contains(":album:")) {
                        for t in &mut p.tracks { // nell'album i brani arrivano senza copertina
                            t.alid = h.id.clone();
                            t.img = h.img.clone();
                            t.th = h.th.clone();
                            t.album = h.name.clone();
                        }
                    }
                    p.cards.extend(j["albums"].as_array().into_iter().flatten().filter(|_| h.is_some()).filter_map(|x| pl(x, year(x))));
                    p.off = off + it.len().max(1);
                    p.total = b["total"].as_u64().unwrap_or(0) as usize;
                    if h.is_none() && off == 0 {
                        p.total = p.total.min(100);
                        for (k, f) in [("albums", true), ("playlists", false)] {
                            p.cards.extend(j[k]["items"].as_array().into_iter().flatten().filter_map(|x| pl(x, if f { format!("{} · {}", lang::t("Album"), s(&x["artists"][0]["name"])) } else { "Playlist".into() })).filter(|x| !p.base.iter().any(|b| b.uri == x.uri)));
                        }
                    }
                    p.msg = if p.tracks.is_empty() && p.cards.is_empty() { "Nessun risultato".into() } else { String::new() };
                }
                Err(e) if e.auth => {
                    drop(st);
                    c.fail(e)
                }
                Err(e) if e.code == 429 => {
                    // attese brevi: resta "carico" e riparte da solo, senza messaggi
                    p.again = Some(Instant::now() + Duration::from_secs(e.wait + 1));
                    p.msg = if e.wait <= 12 { "Carico…" } else if h.as_ref().is_some_and(|h| !h.uri.is_empty()) { WAIT_PLAY } else { WAIT }.into();
                }
                Err(e) => p.msg = if h.is_some() && (e.code == 403 || e.code == 404) { LOCKED.into() } else { "Non riesco a caricare, riprova".into() },
            }
        });
    }
    /* ---- cose da fare con un brano ---- */
    /// Un comando che puo' mancare di permesso: chi e' entrato con una versione vecchia deve confermare una volta.
    fn change(self: &Arc<Self>, r: Result<Value, Err>, ok: String) -> bool {
        match r {
            Ok(_) => { self.lock().say(ok); true }
            Err(e) if e.code == 403 && !self.api.can_edit() => {
                self.lock().say("Conferma nel browser il nuovo permesso, poi riprova");
                self.login(self.api.cid());
                false
            }
            Err(e) => { self.fail(e); false }
        }
    }
    /// Cambia quello che viene dopo la canzone di adesso. Si prepara un elenco nostro, che parte quando finisce: quella che suona non si tocca.
    fn edit_queue(&self, f: impl FnOnce(&mut Vec<Track>)) {
        let demo = self.is_demo();
        let mut st = self.lock();
        let n = st.queue.len();
        if n == 0 { return }
        let end = st.queue[n - 1].clone();
        let prev = (n > 2).then(|| st.queue[n - 2].id.clone());
        // quello che viene dopo la parte che si vede
        let (mut tail, mut then, mut real) = (vec![], st.then.take(), false);
        match st.pend.take() {
            Some(Pend::List(l, _)) => tail = l.into_iter().skip(n - 1).collect(),
            _ if st.listed || !st.list.is_empty() => if let Some(k) = st.list.iter().rposition(|t| t.id == end.id) { tail = st.list[k + 1..].to_vec() },
            // la playlist vera: dall'ultimo brano in vista continua lei
            _ => real = n >= 12 && st.ctx.starts_with("spotify:"),
        }
        let mut q = std::mem::take(&mut st.queue);
        f(&mut q);
        if real {
            // l'ultimo spostato piu' su resta dove l'hai messo: la playlist riprende da quello che ora e' in fondo
            let up = q.len() == n && q.last().map(|t| &t.id) == prev.as_ref();
            let k = q.iter().rposition(|t| t.id == end.id).filter(|k| *k > 0 && !up).or((q.len() > 1).then(|| q.len() - 1));
            if let Some(k) = k { then = Some(q.remove(k)) }
        }
        let l: Vec<Track> = q[1..].iter().cloned().chain(tail).collect();
        st.queue = q;
        st.then = then;
        if demo { return }
        if l.is_empty() {
            if let Some(x) = st.then.take() { let m = (st.shuf == 1) as u8; st.pend = Some(Pend::List(vec![x], m)) }
            return;
        }
        st.pend = Some(Pend::List(l, if st.shuf == 2 { 2 } else { 3 }));
    }
    /// Un brano nuovo nella coda: subito dopo (`next`) o dopo gli altri aggiunti a mano. Falso se non suona ancora niente.
    fn insert(&self, t: &Track, next: bool) -> bool {
        if t.id.is_empty() || self.lock().tr.title.is_empty() { return false }
        // la coda vera non e' ancora arrivata: senza, non saprei cosa viene dopo
        if self.lock().queue.len() < 2 && !self.is_demo() { self.refresh_queue(); }
        let k = { let st = self.lock(); if st.queue.len() < 2 { return false } if next { 0 } else { st.ins } };
        self.edit_queue(|q| { let k = (k + 1).min(q.len()); q.insert(k, t.clone()) });
        { let mut st = self.lock(); st.ins = if next { st.ins } else { k } + 1; }
        self.wake();
        true
    }
    /// Sposta (`to`) o toglie (`None`) un brano della coda.
    pub fn queue_move(&self, i: usize, to: Option<usize>) {
        if self.guest().is_some() { return self.lock().say("Nella stanza la coda la sceglie chi l'ha creata") }
        let (n, t) = { let st = self.lock(); (st.queue.len(), st.queue.get(i).cloned()) };
        let Some(t) = t.filter(|_| i > 0 && to != Some(i)) else { return };
        if n < 2 { return }
        let id = t.id.clone();
        self.edit_queue(|q| { if q.get(i).is_none_or(|x| x.id != id) { return } let t = q.remove(i); if let Some(k) = to { q.insert(k.clamp(1, n - 1).min(q.len()), t) } });
        let mut st = self.lock();
        if to.is_none() {
            if i <= st.ins { st.ins -= 1 }
            st.say(lang::f("Tolta dalla coda: {}", &[&t.title]));
            // era l'ultima: se arriva lo stesso si passa oltre
            if st.pend.is_none() && !self.is_demo() { st.skip.0.push(t.id); st.skip.1 = st.seq }
        }
    }
    pub fn play_next(&self, t: &Track) {
        if self.is_demo() || self.guest().is_some() { return self.enqueue(t.clone(), None) }
        let t = t.clone();
        self.job(move |c| if c.insert(&t, true) { c.lock().say("È il prossimo") } else { match c.api.call("POST", &format!("/me/player/queue?uri={}", enc(&t.id)), None) {
            Ok(_) => {
                c.lock().added.push(t.id.clone());
                std::thread::sleep(Duration::from_millis(700));
                c.refresh_queue();
                // Spotify lo mette dopo gli altri aggiunti a mano: se ce ne sono lo dico
                let mut st = c.lock();
                let n = st.queue.iter().skip(1).position(|q| q.id == t.id).unwrap_or(0);
                st.say(if n == 0 { lang::t("È il prossimo").to_owned() } else { lang::f("In coda, dopo altri {} brani", &[&n.to_string()]) });
            }
            Err(e) => c.fail(e),
        } });
    }
    pub fn check_saved(&self, t: &Track) {
        if self.is_demo() || !t.id.starts_with("spotify:track:") || self.lock().saved.contains_key(&t.id) { return }
        let id = t.id.clone();
        self.job(move |c| if let Ok(j) = c.api.get(&format!("/me/library/contains?uris={}", enc(&id))) {
            if let Some(v) = j[0].as_bool() { c.lock().saved.insert(id, v); }
        });
    }
    pub fn save_track(&self, t: &Track, on: bool) {
        let t = t.clone();
        { let mut st = self.lock(); st.saved.insert(t.id.clone(), on); st.mode_hold = Instant::now() + Duration::from_secs(5); }
        if self.is_demo() { return }
        self.job(move |c| {
            let q = format!("/me/library?uris={}", enc(&t.id));
            let r = c.api.call(if on { "PUT" } else { "DELETE" }, &q, None);
            let msg = if on { "Salvato nei Brani che ti piacciono" } else { "Tolto dai Brani che ti piacciono" };
            if !c.change(r, lang::t(msg).into()) { c.lock().saved.insert(t.id, !on); }
        });
    }
    pub fn add_to(&self, l: Pl, t: Track) {
        if self.is_demo() { return self.lock().say(lang::f("Aggiunto a {}", &[&l.name])) }
        if l.uri.is_empty() { return self.save_track(&t, true) }
        self.job(move |c| {
            let r = c.api.call("POST", &format!("/playlists/{}/items", enc(&l.id)), Some(json!({"uris": [t.id]})));
            c.change(r, lang::f("Aggiunto a {}", &[&l.name]));
        });
    }
    pub fn new_list(&self, name: String, t: Track) {
        if self.is_demo() { return }
        self.job(move |c| match c.api.call("POST", "/me/playlists", Some(json!({"name": name, "public": false}))) {
            Ok(j) => {
                if let Some(mut l) = pl(&j, s(&j["owner"]["display_name"])) {
                    l.own = true;
                    if l.img.is_empty() { l.img = t.img.clone(); l.th = t.th.clone() }
                    { let mut st = c.lock(); let at = 1.min(st.pls.len()); st.pls.insert(at, l.clone()); }
                    c.add_to(l, t);
                }
            }
            r => { c.change(r, String::new()); }
        });
    }
    pub fn open_artist(&self, name: String, id: String) {
        let mk = |id: String, img: String, th: String, name: String| Pl { uri: format!("spotify:artist:{id}"), id, name, sub: "Artista".into(), img, th, own: false };
        if self.is_demo() { return self.open(mk("demo".into(), "demo:2".into(), "demo:2".into(), name)) }
        self.job(move |c| {
            let a = if id.is_empty() {
                c.api.keep(&format!("/search?q={}&type=artist&limit=5", enc(&name)), 30 * DAY).ok().and_then(|j| { let v = j["artists"]["items"].as_array()?.clone(); v.iter().find(|a| s(&a["name"]).eq_ignore_ascii_case(&name)).or(v.first()).cloned() })
            } else { c.api.keep(&format!("/artists/{}", enc(&id)), 30 * DAY).ok() };
            match a {
                Some(a) => c.open(mk(s(&a["id"]), pick(&a["images"], true), pick(&a["images"], false), s(&a["name"]))),
                None => c.lock().say("Non trovo questo artista"),
            }
        });
    }
    /// Brani nuovi dello stesso genere o degli stessi artisti.
    fn similar(&self, names: &[(String, String)], have: &std::collections::HashSet<String>, pages: u32) -> Vec<Track> {
        let (mut new, mut seen): (Vec<Track>, _) = (vec![], std::collections::HashSet::new());
        for (i, (n, aid)) in names.iter().enumerate() {
            let g = if i < 3 && !aid.is_empty() { self.api.keep(&format!("/artists/{}", enc(aid)), 30 * DAY).ok().map(|j| s(&j["genres"][0])).unwrap_or_default() } else { String::new() };
            let q = if g.is_empty() { format!("artist:\"{}\"", n.replace('"', "")) } else { format!("genre:\"{g}\"") };
            for p in 0..pages {
                let Ok(j) = self.api.keep(&format!("/search?q={}&type=track&limit=10&offset={}", enc(&q), (rnd() % 3 + p * 3) * 10), 3 * DAY) else { continue };
                new.extend(j["tracks"]["items"].as_array().into_iter().flatten().filter_map(track).filter(|t| { let k = key(t); !have.contains(&k) && seen.insert(k) }));
            }
        }
        shuffle(&mut new);
        new
    }
    pub fn radio(&self, t: &Track) {
        if self.is_demo() || self.guest().is_some() { return }
        self.lock().say("Preparo la radio…");
        let t = t.clone();
        self.job(move |c| {
            let mut names = vec![(t.first.clone(), t.aid.clone())];
            names.extend(t.artist.split(", ").skip(1).map(|n| (n.to_owned(), String::new())));
            names.push((t.first.clone(), String::new()));
            let v = c.similar(&names, &std::iter::once(key(&t)).collect(), 3);
            if v.is_empty() { return c.lock().say("Non trovo brani simili") }
            let all: Vec<Track> = std::iter::once(t).chain(v).take(60).collect();
            c.lock().dj = None;
            c.play(json!({"uris": all.iter().map(|t| &t.id).collect::<Vec<_>>()}), all.first().cloned(), all[1..].to_vec());
        });
    }

    /* ---- timer di spegnimento ---- */
    pub fn sleep(&self, min: Option<u64>) {
        let mut st = self.lock();
        st.sleep = min.map(|m| (m > 0).then(|| Instant::now() + Duration::from_secs(m * 60)));
        st.say(lang::t(if min.is_some() { "Timer attivo" } else { "Timer spento" }));
    }
    fn sleep_step(&self) {
        let (due, vol) = {
            let st = self.lock();
            let due = match st.sleep {
                None => false,
                Some(Some(t)) => t <= Instant::now(),
                Some(None) => st.playing && st.tr.dur > 4000 && st.now() + 1100.0 >= st.tr.dur as f64,
            };
            (due, st.vol)
        };
        if !due { return }
        let fade = self.lock().sleep.take().is_some_and(|s| s.is_some());
        if fade {
            for i in (0..10).rev() { self.cmd(Cmd::Vol((vol * i as f32 / 10.0) as u8)); std::thread::sleep(Duration::from_millis(350)); }
        }
        self.cmd(Cmd::Play(false));
        std::thread::sleep(Duration::from_millis(400));
        if fade { self.cmd(Cmd::Vol(vol as u8)) }
        self.wake();
    }

    /* ---- suono e dispositivi ---- */
    pub fn sound_load(&self) {
        self.lock().sound = crate::sound::read();
        if self.is_demo() {
            let mut st = self.lock();
            st.devices = vec![("a".into(), "Spotifast".into(), true), ("b".into(), "Telefono".into(), false)];
            return;
        }
        self.job(|c| if let Ok(j) = c.api.get("/me/player/devices") {
            let v = j["devices"].as_array().into_iter().flatten().filter(|d| d["id"].is_string()).map(|d| (s(&d["id"]), s(&d["name"]), d["is_active"] == true)).collect();
            c.lock().devices = v;
        });
    }
    pub fn sound_apply(&self, x: crate::sound::Sound) {
        if self.lock().sound_busy { return }
        self.lock().sound_busy = true;
        self.job(move |c| {
            let was = c.api.get("/me/player").unwrap_or_default();
            let (playing, pos) = { let st = c.lock(); (st.playing, st.now()) };
            let ok = crate::sound::apply(&x);
            for _ in 0..24 { std::thread::sleep(Duration::from_millis(500)); if local::send("nowplaying").is_some() { break } }
            // riprende da dov'era
            if playing && ok && !c.is_demo() {
                for _ in 0..8 {
                    std::thread::sleep(Duration::from_millis(1200));
                    let Some(d) = c.device(true) else { continue };
                    let ctx = s(&was["context"]["uri"]);
                    let it = s(&was["item"]["uri"]);
                    let body = if ctx.contains(":playlist:") || ctx.contains(":album:") { json!({"context_uri": ctx, "offset": {"uri": it}, "position_ms": pos as u64}) } else { let q: Vec<String> = c.lock().queue.iter().map(|t| t.id.clone()).collect(); json!({"uris": q, "position_ms": pos as u64}) };
                    if c.api.call("PUT", &format!("/me/player/play?device_id={}", enc(&d)), Some(body)).is_ok() { break }
                }
            }
            let mut st = c.lock();
            st.sound_busy = false;
            st.sound = crate::sound::read();
            st.say(if ok { "Suono aggiornato" } else { "Non riesco a cambiare le impostazioni di Spotifast" });
        });
    }
    pub fn transfer(&self, id: String) {
        for d in &mut self.lock().devices { d.2 = d.0 == id }
        if self.is_demo() { return }
        self.job(move |c| match c.api.call("PUT", "/me/player", Some(json!({"device_ids": [id]}))) {
            Ok(_) => { let away = !c.lock().devices.iter().any(|d| d.0 == id && d.1.to_lowercase().contains("spotifast")); c.lock().alex = if away { 2 } else { 0 } }
            Err(e) => c.fail(e),
        });
    }
    /// Brani e dischi di un artista. Se la ricerca e' ferma si prendono i brani dai suoi ultimi dischi.
    fn artist_page(&self, h: &Pl) -> Result<Value, Err> {
        let t = self.api.keep(&format!("/search?q={}&type=track&limit=10", enc(&format!("artist:\"{}\"", h.name.replace('"', "")))), 3 * DAY);
        let a = self.api.keep(&format!("/artists/{}/albums?include_groups=album,single&limit=10", enc(&h.id)), 3 * DAY);
        let mine = |x: &Value| x["artists"].as_array().is_some_and(|a| a.iter().any(|a| a["id"] == h.id.as_str()));
        let mut it: Vec<Value> = t.as_ref().ok().and_then(|t| t["tracks"]["items"].as_array()).into_iter().flatten().filter(|x| mine(x)).cloned().collect();
        let free = a.as_ref().err().map_or(u64::MAX, |e| e.wait);
        let al: Vec<Value> = a.ok().and_then(|a| a["items"].as_array().cloned()).unwrap_or_default();
        if it.is_empty() {
            for d in al.iter().take(3) {
                let Ok(j) = self.api.keep(&format!("/albums/{}/tracks?limit=50&offset=0", enc(&s(&d["id"]))), 30 * DAY) else { break };
                for mut x in j["items"].as_array().cloned().unwrap_or_default().into_iter().filter(|x| mine(x)) { x["album"] = d.clone(); it.push(x) }
            }
        }
        // si riprova appena si libera una delle due strade
        if let (true, Err(mut e)) = (it.is_empty() && al.is_empty(), t) { e.wait = e.wait.min(free); return Err(e) }
        Ok(json!({"items": it, "total": it.len(), "albums": al}))
    }

    /* ---- Esplora ---- */
    pub fn explore(self: &Arc<Self>) {
        {
            let mut st = self.lock();
            if st.explored || st.explore_busy { return }
            if self.is_demo() {
                let p = crate::demo::playlists();
                st.explore = Arc::new(vec![
                    Shelf { title: "I tuoi artisti".into(), cards: p.iter().rev().cloned().collect(), round: true },
                    Shelf { title: "Nuove uscite".into(), cards: p.clone(), round: false },
                    Shelf { title: "Generi e momenti".into(), cards: genres(), round: false },
                    Shelf { title: "Di tendenza".into(), cards: p[2..].to_vec(), round: false },
                ]);
                st.explored = true;
                return;
            }
            st.explore_busy = true;
            st.explore = Default::default();
        }
        self.job(|c| {
            let put = |t: &str, cards: Vec<Pl>, round| {
                let mut seen = std::collections::HashSet::new();
                let cards: Vec<Pl> = cards.into_iter().filter(|p| !p.img.is_empty() && seen.insert(p.uri.clone())).collect();
                if cards.len() > 1 { Arc::make_mut(&mut c.lock().explore).push(Shelf { title: t.into(), cards, round }); c.wake(); }
            };
            let arr = |j: &Value| j.as_array().cloned().unwrap_or_default();
            let by = |x: &Value| x["artists"].as_array().map(|a| a.iter().map(|a| s(&a["name"])).collect::<Vec<_>>().join(", ")).unwrap_or_default();
            // da poco (serve un permesso che chi e' entrato con le versioni vecchie non ha: in quel caso si salta)
            if let Ok(j) = c.api.keep("/me/player/recently-played?limit=50", 600) {
                put("Ascoltati da poco", arr(&j["items"]).iter().filter_map(|x| pl(&x["track"]["album"], by(&x["track"]["album"]))).collect(), false);
            }
            let top = c.api.keep("/me/top/artists?time_range=medium_term&limit=20", DAY).map(|j| arr(&j["items"])).unwrap_or_default();
            put("I tuoi artisti", top.iter().filter_map(|x| pl(x, "Artista".into())).collect(), true);
            let find = |q: &str, kind: &str, off: u32| c.api.keep(&format!("/search?q={}&type={kind}&limit=10&offset={off}", enc(q)), DAY / 2).map(|j| arr(&j[format!("{kind}s")]["items"])).unwrap_or_default();
            let mut v = find("tag:new", "album", 0);
            v.extend(find("tag:new", "album", 10));
            put("Nuove uscite", v.iter().filter_map(|x| pl(x, by(x))).collect(), false);
            { let mut st = c.lock(); Arc::make_mut(&mut st.explore).push(Shelf { title: "Generi e momenti".into(), cards: genres(), round: false }); }
            put("Di tendenza", ready("Di tendenza"), false);
            let mut v: Vec<(String, Pl)> = vec![];
            for a in top.iter().take(8) {
                // stessa domanda della pagina dell'artista: aperta dopo, e' gia' pronta
                let Ok(j) = c.api.keep(&format!("/artists/{}/albums?include_groups=album,single&limit=10", enc(&s(&a["id"]))), 3 * DAY) else { continue };
                v.extend(arr(&j["items"]).iter().filter_map(|x| Some((s(&x["release_date"]), pl(x, by(x))?))));
            }
            v.sort_by(|a, b| b.0.cmp(&a.0));
            put("Dai tuoi artisti", v.into_iter().map(|x| x.1).take(20).collect(), false);
            if let Ok(j) = c.api.keep("/me/albums?limit=30", DAY / 4) {
                put("Album salvati", arr(&j["items"]).iter().filter_map(|x| pl(&x["album"], by(&x["album"]))).collect(), false);
            }
            let mut st = c.lock();
            st.explore_busy = false;
            st.explored = st.explore.len() > 2;
        });
    }

    /* ---- casuale e ripeti ---- */
    pub fn shuffle(self: &Arc<Self>, m: u8) {
        if self.guest().is_some() { return self.lock().say("Nella stanza l'ordine lo decide chi l'ha creata") }
        if m < 2 {
            let (was, late, on, hand) = {
                let mut st = self.lock();
                let list = matches!(st.pend.take(), Some(Pend::List(..)));
                if !st.listed { st.then = None }
                (st.listed, st.shuf_late && st.playing, m == 1, if list && !st.listed { st.hand() } else { vec![] })
            };
            // i brani messi in coda a mano non si perdono: passano alla coda di Spotify
            if !hand.is_empty() && !self.is_demo() {
                self.job(move |c| for t in hand { if c.api.call("POST", &format!("/me/player/queue?uri={}", enc(&t.id)), None).is_ok() { c.lock().added.push(t.id) } });
            }
            if was {
                // suona l'elenco intelligente: dalla prossima canzone si torna alla playlist vera
                { let mut st = self.lock(); st.shuf = m; st.mode_hold = Instant::now() + Duration::from_secs(6); st.say("Attivo dalla prossima canzone"); }
                if self.is_demo() { return }
                return self.job(move |c| if c.back(m).is_err() {
                    let mut st = c.lock();
                    if st.shuf != m { return }
                    st.say(if on { "Casuale" } else { "In ordine dalla prossima playlist che avvii" });
                    drop(st);
                    c.shuf_soft(on);
                });
            }
            if late {
                // questo lettore riavvia la canzone: si cambia quando finisce
                let mut st = self.lock();
                st.shuf = m;
                st.pend = Some(Pend::Shuf(on));
                return st.say("Attivo dalla prossima canzone");
            }
            { let mut st = self.lock(); st.keep = Some((st.tr.title.clone(), Instant::now() + Duration::from_secs(4))); }
            self.cmd(Cmd::Shuf(on));
            self.lock().say(if on { "Casuale" } else { "In ordine" });
            return;
        }
        { let mut st = self.lock(); st.shuf = 2; st.mode_hold = Instant::now() + Duration::from_secs(6); st.say("Casuale intelligente: cerco brani nuovi simili ai tuoi…"); }
        if self.is_demo() { return }
        self.job(|c| if let Err(m) = c.smart(None) { let mut st = c.lock(); if st.shuf != 2 { return } st.shuf = 1; st.say(m); drop(st); c.shuf_soft(true); });
    }
    /// Accende o spegne il casuale normale; se questo lettore fa ripartire la canzone, aspetta che finisca.
    fn shuf_soft(&self, on: bool) {
        let mut st = self.lock();
        if st.shuf_late && st.playing { st.pend = Some(Pend::Shuf(on)); return }
        st.keep = Some((st.tr.title.clone(), Instant::now() + Duration::from_secs(4)));
        drop(st);
        let _ = self.cmds.send(Cmd::Shuf(on));
    }
    /// I brani di una playlist, di un album o dei preferiti; vuoto se la fonte non si sa.
    fn songs_of(&self, uri: &str) -> Result<Vec<Track>, crate::api::Err> {
        let id = enc(uri.rsplit(':').next().unwrap_or(""));
        let path = if uri.contains(":playlist:") { format!("/playlists/{id}/items") } else if uri.contains(":album:") { format!("/albums/{id}/tracks") } else if uri == "fav" || uri.contains("collection") { "/me/tracks".into() } else { return Ok(vec![]) };
        let mut v: Vec<Track> = vec![];
        for p in 0..4 {
            let j = self.api.keep(&format!("{path}?limit=50&offset={}", p * 50), 60)?;
            let it = j["items"].as_array().cloned().unwrap_or_default();
            v.extend(it.iter().filter_map(|x| track(if x["item"].is_object() { &x["item"] } else if x["track"].is_object() { &x["track"] } else { x })));
            if it.len() < 50 { break }
        }
        Ok(v)
    }
    /// Dal casuale intelligente alla playlist vera, in ordine o mescolata: parte con la prossima canzone.
    fn back(&self, m: u8) -> Result<(), ()> {
        let uri = self.lock().ctx.clone();
        let mut v = self.songs_of(&uri).map_err(|_| ())?;
        let mut st = self.lock();
        if st.shuf != m || !st.listed { return Ok(()) } // nel frattempo hai scelto altro
        let cur = st.tr.id.clone();
        if m == 1 { shuffle(&mut v) } else if let Some(i) = v.iter().position(|t| t.id == cur).or_else(|| {
            // suona un brano aggiunto: si riprende dopo l'ultimo della playlist che e' in coda prima degli altri
            let q = st.queue.iter().find(|q| v.iter().any(|t| t.id == q.id))?;
            v.iter().position(|t| t.id == q.id)?.checked_sub(1)
        }) { let n = v.len(); v.rotate_left((i + 1) % n) }
        v.retain(|t| t.id != cur);
        if v.is_empty() { return Err(()) }
        let hand = st.hand();
        v.retain(|t| !hand.iter().any(|h| h.id == t.id));
        v.splice(0..0, hand);
        st.queue = std::iter::once(st.tr.clone()).chain(v.iter().cloned()).take(30).collect();
        st.pend = Some(Pend::List(v, m));
        Ok(())
    }
    /// Mescola la playlist e ogni tre brani ne mette uno nuovo dello stesso genere o degli stessi artisti.
    /// `from`: la playlist appena avviata, se si sa.
    fn smart(&self, from: Option<String>) -> Result<(), String> {
        let no = |_| "Non riesco a leggere la playlist: uso il casuale normale".to_owned();
        let plays = self.lock().plays;
        let mut uri = match from { Some(u) => u, None => s(&self.api.get("/me/player").map_err(no)?["context"]["uri"]) };
        // mentre suona l'elenco intelligente Spotify non sa piu' la playlist, qui si'
        if uri.is_empty() { uri = self.lock().ctx.clone() }
        let mut mine = self.songs_of(&uri).map_err(no)?;
        if mine.is_empty() { mine = self.lock().queue.clone() }
        let cur = self.lock().tr.clone();
        mine.retain(|t| t.id != cur.id);
        if mine.is_empty() || cur.id.is_empty() { return Err("Avvia prima una playlist".into()) }
        shuffle(&mut mine);
        let have: std::collections::HashSet<String> = mine.iter().chain([&cur]).map(key).collect();
        let mut names: Vec<(String, String)> = vec![];
        for t in std::iter::once(&cur).chain(&mine) {
            if !t.first.is_empty() && names.len() < 5 && !names.iter().any(|n| n.0 == t.first) { names.push((t.first.clone(), t.aid.clone())) }
        }
        let mut new = self.similar(&names, &have, 1);
        let fresh = new.len().min(mine.len() / 3 + 1);
        let mut all = vec![];
        for (i, t) in mine.into_iter().take(90).enumerate() {
            all.push(t);
            if i % 3 == 1 { if let Some(n) = new.pop() { all.push(n) } }
        }
        let mut st = self.lock();
        if st.shuf != 2 || st.plays != plays { return Ok(()) } // nel frattempo hai scelto altro
        st.mode_hold = Instant::now() + Duration::from_secs(3);
        let hand = st.hand();
        all.retain(|t| t.id != st.tr.id && !hand.iter().any(|h| h.id == t.id));
        all.splice(0..0, hand);
        st.queue = std::iter::once(st.tr.clone()).chain(all.iter().cloned()).take(30).collect();
        st.say(if fresh > 0 { "Casuale intelligente: ho aggiunto brani nuovi tra i tuoi" } else { "Casuale: non ho trovato brani nuovi da aggiungere" });
        st.pend = Some(Pend::List(all, 2));
        Ok(())
    }

    /* ---- DJ ufficiale: suona nell'app di Spotify, qui si vede e si comanda ---- */
    pub fn alex(self: &Arc<Self>) {
        { let mut st = self.lock(); st.alex = 1; st.dj = None; }
        open_url(ALEX);
        self.job(|c| {
            // appena l'app compare tra i dispositivi provo ad avviarlo; se Spotify dice di no basta premere play li'
            for _ in 0..12 {
                std::thread::sleep(Duration::from_millis(1200));
                if c.lock().alex != 1 { return }
                let Ok(j) = c.api.get("/me/player/devices") else { continue };
                let Some(d) = j["devices"].as_array().into_iter().flatten().find(|d| d["type"] == "Computer" && d["id"].is_string() && !s(&d["name"]).to_lowercase().contains("spotifast")).map(|d| s(&d["id"])) else { continue };
                let _ = c.api.call("PUT", &format!("/me/player/play?device_id={}", enc(&d)), Some(json!({"context_uri": ALEX})));
                return;
            }
        });
    }
    pub fn alex_open(&self) {
        open_url("spotify:");
    }
    /// Riporta la musica su Spotifast.
    pub fn alex_stop(&self) {
        self.lock().alex = 0;
        self.job(|c| if let Some(d) = c.device(true) { let _ = c.api.call("PUT", "/me/player", Some(json!({"device_ids": [d], "play": false}))); });
    }
    /// Segue la musica che esce dall'app di Spotify. Vero finche' comanda lei.
    fn alex_step(self: &Arc<Self>, web: &mut Instant) -> bool {
        if *web > Instant::now() { return self.lock().alex == 2 }
        *web = Instant::now() + Duration::from_millis(2600);
        let Ok(j) = self.api.get("/me/player?additional_types=track,episode") else { return self.lock().alex == 2 };
        let away = j["device"]["id"].is_string() && !s(&j["device"]["name"]).to_lowercase().contains("spotifast");
        let was = self.lock().alex;
        if !away || (was == 1 && j["is_playing"] != true) {
            if was == 2 && !j["device"]["id"].is_null() { self.lock().alex = 0 }
            return false;
        }
        if was == 1 { let mut st = self.lock(); st.alex = 2; st.online = true; st.say("DJ partito: lo comandi anche da qui"); }
        // mentre il DJ parla non c'e' un brano: resta quello di prima
        if let Some(t) = track(&j["item"]) {
            self.seen(local::Now { playing: j["is_playing"] == true, title: t.title.clone(), artist: t.artist.clone(), album: t.album.clone(), pos: j["progress_ms"].as_u64().unwrap_or(0), dur: t.dur, vol: j["device"]["volume_percent"].as_f64().unwrap_or(50.0) as f32, art: t.img.clone(), shuf: j["shuffle_state"] == true, rep: rep(&j["repeat_state"]), saved: None });
        }
        true
    }
    pub fn login(&self, cid: String) {
        self.stop_login.store(false, Ordering::Relaxed);
        {
            let mut st = self.lock();
            st.logging = true;
            st.log_msg = "Conferma l'accesso nel browser…".into();
        }
        self.job(move |c| {
            let r = c.api.login(&cid, &c.stop_login);
            let mut st = c.lock();
            st.logging = false;
            match r {
                Ok(()) => {
                    st.logged = true;
                    st.log_msg.clear();
                    drop(st);
                    c.playlists();
                    c.refresh_queue();
                }
                Err(m) => st.log_msg = m,
            }
        });
    }

    /* ---- stanza a distanza ---- */
    pub fn guest(&self) -> Option<Arc<room::Room>> {
        self.lock().room.clone().filter(|r| !r.is_host())
    }
    /// Il nome e' quello di Spotify; `typed` vale solo se Spotify non lo dice.
    fn room_name(&self, typed: String) -> String {
        if self.lock().me.is_empty() && !self.is_demo() && self.api.logged() { self.who_am_i(); }
        let me = self.lock().me.clone();
        if me.is_empty() { typed } else { me }
    }
    pub fn room_create(self: &Arc<Self>, name: String, perm: room::Perm) {
        self.room_leave();
        let c = self.clone();
        thread("entra", move || { let (n, c2) = (c.room_name(name), c.clone()); c.room_run(room::Room::create(&n, perm, move || c2.wake())) });
    }
    pub fn room_join(self: &Arc<Self>, code: String, name: String) {
        if code.trim().is_empty() { return self.lock().say("Scrivi il codice della stanza") }
        self.room_leave();
        let c = self.clone();
        thread("entra", move || {
            let (n, c2) = (c.room_name(name), c.clone());
            match room::Room::join(code.trim(), &n, move || c2.wake()) {
                Ok(r) => { { let mut st = c.lock(); (st.dj, st.pend, st.then, st.ins) = (None, None, None, 0); } c.room_run(r) }
                Err(e) => c.lock().say(e),
            }
            c.wake();
        });
    }
    pub fn room_leave(&self) {
        let r = self.lock().room.take();
        if let Some(r) = r { self.job(move |_| r.leave()) }
    }
    fn room_run(self: &Arc<Self>, r: room::Room) {
        let r = Arc::new(r);
        let old = self.lock().room.replace(r.clone());
        if let Some(o) = old { self.job(move |_| o.leave()) }
        let c = self.clone();
        thread("stanza", move || {
            let mut g = Guest { c: Chase::new(Instant::now()), plan: vec![] };
            // casuale e ripeti di chi ascolta farebbero partire altri brani: spenti qui dentro, rimessi all'uscita
            let was = { let st = c.lock(); (st.shuf, st.rep) };
            let modes = !r.is_host() && !c.is_demo();
            if modes && was.0 > 0 { c.cmd_here(Cmd::Shuf(false)) }
            if modes && was.1 > 0 { c.cmd_here(Cmd::Rep(0)) }
            while c.lock().room.as_ref().is_some_and(|x| Arc::ptr_eq(x, &r)) {
                for e in r.events() { c.room_event(&r, e) }
                if r.is_host() { c.room_host(&r) } else { c.room_guest(&r, &mut g) }
                std::thread::sleep(Duration::from_millis(50));
            }
            if modes && was.0 > 0 { c.cmd_here(Cmd::Shuf(true)) }
            if modes && was.1 > 0 { c.cmd_here(Cmd::Rep(was.1)) }
        });
    }
    fn room_event(&self, r: &room::Room, e: room::Ev) {
        use room::{Cmd as R, Ev};
        match e {
            Ev::Joined(n) => self.lock().say(lang::f("{} è nella stanza", &[&n])),
            Ev::Left(n) => self.lock().say(lang::f("{} è uscito dalla stanza", &[&n])),
            Ev::HostGone if r.ended() => { let mut st = self.lock(); st.room = None; st.say(r.problem().unwrap_or_else(|| "La stanza è stata chiusa".into())); }
            Ev::HostGone => self.lock().say("Chi ha creato la stanza non risponde: aspetto che torni"),
            Ev::Cmd { who, cmd } if r.is_host() => match cmd {
                R::Play => self.cmd(Cmd::Play(true)),
                R::Pause => self.cmd(Cmd::Play(false)),
                R::Next => self.cmd(Cmd::Next),
                R::Prev => self.cmd(Cmd::Prev),
                R::Seek(ms) => self.cmd(Cmd::Seek(ms)),
                R::Add(i) => self.enqueue(from_item(&i), Some(who)),
                R::Jump(u) => { let k = self.lock().queue.iter().skip(1).position(|t| t.id == u); if let Some(k) = k { self.cmd(Cmd::Jump(k + 1)) } }
                R::Start(x) => {
                    self.lock().dj = None;
                    if x.first.uri.is_empty() { self.play(json!({"context_uri": x.ctx}), None, vec![]) } else {
                        let rest: Vec<Track> = x.rest.into_iter().map(|(uri, title, artist, dur)| from_item(&room::Item { uri, title, artist, dur, ..Default::default() })).collect();
                        let t = from_item(&x.first);
                        self.play(json!({"uris": std::iter::once(&t).chain(&rest).map(|t| &t.id).collect::<Vec<_>>()}), Some(t), rest);
                    }
                    self.lock().say(lang::f("{} ha scelto la musica", &[&who]));
                }
            },
            Ev::Status(room::Status::Offline) => if let Some(p) = r.problem() { self.lock().say(p) },
            _ => {}
        }
        self.wake();
    }
    fn room_host(&self, r: &room::Room) {
        let st = self.lock();
        if st.tr.id.is_empty() { return }
        // brano e salti partono subito, anche se il mio lettore non ha ancora risposto
        let n = room::Now { item: item(&st.tr), playing: st.playing, pos_ms: st.now(), queue: st.queue.iter().skip(1).take(12).map(item).collect(), sure: self.is_demo() || st.firm() };
        drop(st);
        r.publish(n);
    }
    /// L'ospite insegue: stesso brano, stessa pausa, stesso punto. Cosa fare lo decide `chase`.
    fn room_guest(&self, r: &room::Room, g: &mut Guest) {
        let Some(n) = r.now() else { return };
        if n.item.uri.is_empty() { return }
        let demo = self.is_demo();
        let queue: Vec<Track> = std::iter::once(&n.item).chain(&n.queue).map(from_item).collect();
        let t = Instant::now();
        let (what, prev, quick) = {
            let mut st = self.lock();
            if let Some(m) = st.room_mine.take() { g.c.touched(m) }
            let same = st.tr.title == n.item.title;
            let pos = st.now();
            let loaded = demo || st.expect.is_none();
            let see = See {
                uri: &n.item.uri, playing: n.playing, pos: n.pos_ms, sure: n.sure, same,
                my_playing: st.playing, my_pos: pos, my_left: if st.tr.dur > 0 { st.tr.dur as f64 - pos } else { f64::MAX },
                loaded, firm: !demo && st.online && st.firm(), steady: st.off.len() > 2,
            };
            let what = g.c.step(&see, t);
            if same && what != Do::Track && (st.queue.len() != queue.len() || st.queue.iter().zip(&queue).skip(1).any(|(a, b)| a.id != b.id)) {
                let first = st.tr.clone();
                st.queue = std::iter::once(first).chain(queue.iter().skip(1).cloned()).collect();
                self.wake();
            }
            (what, st.tr.id.clone(), loaded && st.online && st.alex == 0 && st.playing && n.playing)
        };
        match what {
            Do::Nothing => {
                if demo { let mut st = self.lock(); if (st.now() - n.pos_ms).abs() > 200.0 && st.tr.title == n.item.title { st.pos = n.pos_ms; st.at = t; } }
            }
            Do::Adopt => self.lock().started = true,
            Do::Play(on) => self.cmd_here(Cmd::Play(on)),
            Do::Seek(p) => self.cmd_here(Cmd::Seek(if n.item.dur > 0 { p.min(n.item.dur as f64) } else { p } as u64)),
            Do::Track => {
                { let mut st = self.lock(); st.queue = queue.clone(); st.started = true; }
                self.show(queue[0].clone(), n.playing);
                { let mut st = self.lock(); st.pos = n.pos_ms; st.at = t; }
                if demo { return }
                // il brano e' gia' il prossimo nel mio lettore: "avanti" e' molto piu' svelto che chiederlo a Spotify
                if quick && g.plan.windows(2).any(|w| w[0] == prev && w[1] == n.item.uri) {
                    let _ = self.cmds.send(Cmd::Next);
                    g.c.started(Instant::now(), false);
                    return;
                }
                let uris: Vec<String> = queue.iter().map(|t| t.id.clone()).collect();
                let go = |fresh| {
                    let q = self.device(fresh).map(|d| format!("?device_id={}", enc(&d))).unwrap_or_default();
                    // intanto chi guida puo' essere andato avanti, o gia' altrove
                    let p = r.now().filter(|x| x.item.uri == n.item.uri).map_or(n.pos_ms, |x| x.pos_ms) + if n.playing { g.c.lead } else { 0.0 };
                    self.api.call("PUT", &format!("/me/player/play{q}"), Some(json!({"uris": uris, "position_ms": p as u64})))
                };
                if let Err(e) = go(false).or_else(|e| if e.code == 404 || e.code >= 500 { go(true) } else { Err(e) }) { self.fail(e) }
                g.plan = uris;
                g.c.started(Instant::now(), true);
            }
        }
    }

    /* ---- DJ di Nexsfly ---- */
    pub fn dj_start(&self) {
        if self.guest().is_some() { return self.lock().say("Nella stanza la musica la guida chi l'ha creata") }
        {
            let mut st = self.lock();
            if st.dj_busy {
                return;
            }
            st.dj_busy = true;
        }
        self.job(|c| {
            let mut pools: Vec<(&str, Vec<Track>)> = vec![];
            if c.is_demo() {
                let t = crate::demo::tracks();
                pools = vec![("i tuoi preferiti del momento", t[..3].to_vec()), ("un salto nel passato", t[3..].to_vec())];
            } else {
                let g = |p: &str, k: &str| -> Vec<Track> { c.api.get(p).ok().and_then(|j| j["items"].as_array().map(|a| a.iter().filter_map(|x| track(if k.is_empty() { x } else { &x[k] })).collect())).unwrap_or_default() };
                pools.push(("i tuoi preferiti del momento", g("/me/top/tracks?time_range=short_term&limit=50", "")));
                pools.push(("i tuoi classici di sempre", g("/me/top/tracks?time_range=long_term&limit=50", "")));
                let n = c.api.get("/me/tracks?limit=1").ok().and_then(|j| j["total"].as_u64()).unwrap_or(0);
                if n > 0 {
                    let o = rnd() as u64 % n.saturating_sub(49).max(1);
                    pools.push(("qualcosa che avevi salvato", g(&format!("/me/tracks?limit=50&offset={o}"), "track")));
                }
                pools.push(("quello che giri ultimamente", g("/me/top/tracks?time_range=medium_term&limit=50", "")));
            }
            let mut used = std::collections::HashSet::new();
            for p in &mut pools {
                shuffle(&mut p.1);
            }
            pools.retain(|p| !p.1.is_empty());
            let mut blocks = vec![];
            for _ in 0..3 {
                for (n, v) in &mut pools {
                    let mut b = vec![];
                    while b.len() < 4 {
                        let Some(t) = v.pop() else { break };
                        if used.insert(t.id.clone()) {
                            b.push(t);
                        }
                    }
                    if !b.is_empty() {
                        blocks.push((n.to_string(), b));
                    }
                }
            }
            let mut st = c.lock();
            st.dj_busy = false;
            if blocks.is_empty() {
                st.say("Non ho abbastanza ascolti per il DJ: salva qualche brano tra i preferiti");
                return;
            }
            let first = blocks[0].0.clone();
            st.dj = Some(Dj { blocks, at: 0 });
            drop(st);
            c.dj_play(0);
            c.job(move |c| c.speak(&format!("Ciao, sono il tuo DJ. Cominciamo con {first}.")));
        });
    }
    pub fn dj_play(&self, at: usize) {
        let all: Vec<Track> = {
            let mut st = self.lock();
            let Some(d) = &mut st.dj else { return };
            let at = at % d.blocks.len();
            d.at = at;
            d.blocks[at..].iter().flat_map(|b| b.1.clone()).collect()
        };
        self.play(json!({"uris": all.iter().map(|t| &t.id).collect::<Vec<_>>()}), all.first().cloned(), all[1..].to_vec());
    }
    pub fn dj_next(&self) {
        let (at, name) = {
            let st = self.lock();
            let Some(d) = &st.dj else { return };
            let a = (d.at + 1) % d.blocks.len();
            (a, d.blocks[a].0.clone())
        };
        self.dj_play(at);
        self.job(move |c| c.speak(&format!("Cambiamo aria: {name}.")));
    }
    /// Abbassa la musica, parla con la voce di Windows, rialza.
    fn speak(&self, t: &str) {
        if !VOICE.load(Ordering::Relaxed) || !lang::italian() || self.is_demo() {
            return;
        }
        std::thread::sleep(Duration::from_millis(700));
        let v = self.lock().vol;
        self.lock().vol_hold = Instant::now() + Duration::from_secs(20);
        local::ok(&format!("volume-set {}", (v * 0.35) as u8));
        voice(t);
        let now = self.lock().vol;
        local::ok(&format!("volume-set {}", now as u8));
        self.lock().vol_hold = Instant::now() + Duration::from_millis(1500);
    }
}
const REP: [&str; 3] = ["off", "context", "track"];
const ALEX: &str = "spotify:playlist:37i9dQZF1EYkqdzj48dyYq";
fn rep(v: &Value) -> u8 {
    REP.iter().position(|r| v == r).unwrap_or(0) as u8
}
fn year(x: &Value) -> String {
    let k = match x["album_type"].as_str() { Some("single") => lang::t("Singolo"), Some("compilation") => lang::t("Raccolta"), _ => lang::t("Album") };
    format!("{k} · {}", x["release_date"].as_str().unwrap_or("").get(..4).unwrap_or(""))
}
fn genres() -> Vec<Pl> {
    ["Rap italiano", "Pop", "Hip hop", "Trap", "Rock", "Dance", "Latina", "R&B", "Indie", "Anni 2000", "Allenamento", "Chill", "Gaming", "In macchina", "Festa", "Studio", "Phonk", "K-pop"].iter().map(|n| Pl { id: n.to_string(), uri: format!("genere:{n}"), name: n.to_string(), ..Default::default() }).collect()
}
/// Playlist ufficiali pronte per un genere.
fn ready(g: &str) -> Vec<Pl> {
    use crate::lists::*;
    GENRES.iter().find(|x| x.0 == g).map(|x| x.1.iter().map(|i| { let (id, n) = LISTS[*i]; Pl { id: id.into(), uri: format!("spotify:playlist:{id}"), name: n.into(), sub: lang::t("Playlist di Spotify").into(), img: format!("lista:{id}"), th: format!("lista:{id}"), own: false } }).collect()).unwrap_or_default()
}
fn key(t: &Track) -> String {
    format!("{}|{}", t.title.to_lowercase(), t.first.to_lowercase())
}
/// `plan`: i brani che il mio lettore ha gia' in fila, nell'ordine.
struct Guest { c: Chase, plan: Vec<String> }
fn item(t: &Track) -> room::Item {
    room::Item { uri: t.id.clone(), title: t.title.clone(), artist: t.artist.clone(), img: t.img.clone(), dur: t.dur, who: String::new() }
}
fn from_item(i: &room::Item) -> Track {
    Track { id: i.uri.clone(), title: i.title.clone(), artist: i.artist.clone(), first: i.artist.split(", ").next().unwrap_or("").into(), img: i.img.clone(), th: i.img.clone(), dur: i.dur, ..Default::default() }
}
pub static VOICE: AtomicBool = AtomicBool::new(true);
#[cfg(windows)]
fn voice(t: &str) {
    use windows::core::HSTRING;
    use windows::Win32::{Media::Speech::*, System::Com::*};
    let x = t.replace('&', "e").replace(['<', '>'], " ");
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        if let Ok(v) = CoCreateInstance::<_, ISpVoice>(&SpVoice, None, CLSCTX_ALL) {
            let it = HSTRING::from(format!("<lang langid=\"410\">{x}</lang>"));
            if v.Speak(&it, SPF_IS_XML.0 as u32, None).is_err() {
                let _ = v.Speak(&HSTRING::from(x), 0, None);
            }
        }
        CoUninitialize();
    }
}
#[cfg(not(windows))]
fn voice(t: &str) {
    eprintln!("voce: {t}");
}
pub fn rnd() -> u32 {
    let mut b = [0u8; 4];
    let _ = getrandom::fill(&mut b);
    u32::from_le_bytes(b)
}
fn shuffle<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, rnd() as usize % (i + 1));
    }
}

/* ---- immagini: scaricate a parte, ridotte subito, tenute solo se servono ---- */
pub type Pix = (usize, usize, Vec<u8>);
pub struct Imgs {
    tx: mpsc::Sender<(String, u32, bool)>,
    rx: mpsc::Receiver<(String, u32, Option<Pix>)>,
    pub tex: HashMap<(String, u32), (Option<eframe::egui::TextureHandle>, u64)>,
}
impl Imgs {
    pub fn new(core: &Arc<Core>) -> Self {
        let (tx, r) = mpsc::channel::<(String, u32, bool)>();
        let (t, rx) = mpsc::channel();
        let r = Arc::new(Mutex::new(r));
        for i in 0..2 {
            let (c, r, t) = (core.clone(), r.clone(), t.clone());
            thread(&format!("immagini{i}"), move || loop {
                let Ok((u, sz, round)) = r.lock().unwrap().recv() else { return };
                let p = fetch(&c, &u, sz, round);
                let _ = t.send((u, sz, p));
                c.wake();
            });
        }
        Self { tx, rx, tex: HashMap::new() }
    }
    pub fn pump(&mut self, ctx: &eframe::egui::Context, frame: u64) {
        while let Ok((u, sz, p)) = self.rx.try_recv() {
            let h = p.map(|(w, h, d)| ctx.load_texture("i", eframe::egui::ColorImage::from_rgba_unmultiplied([w, h], &d), eframe::egui::TextureOptions::LINEAR));
            self.tex.insert((u, sz), (h, frame));
        }
        // al massimo 16 MB di copertine: se ne vanno per prime quelle che non si vedono da piu' tempo
        if frame % 60 == 0 {
            self.tex.retain(|k, v| v.1 + 120 > frame || k.1 <= 400);
            let size = |k: &(String, u32)| (k.1 * k.1 * 4) as usize;
            let mut tot: usize = self.tex.iter().filter(|x| x.1.0.is_some()).map(|x| size(x.0)).sum();
            if tot > 16 << 20 {
                let mut old: Vec<_> = self.tex.iter().filter(|x| x.1.1 + 120 < frame).map(|x| (x.1.1, x.0.clone())).collect();
                old.sort();
                for (_, k) in old { if tot < 12 << 20 { break } tot = tot.saturating_sub(size(&k)); self.tex.remove(&k); }
            }
        }
    }
    /// Copertina con gli angoli interi, della misura che serve davvero sullo schermo (`px`): ne' sgranata ne' schiacciata.
    pub fn raw(&mut self, u: &str, px: f32, frame: u64) -> Option<eframe::egui::TextureId> {
        const S: [u32; 7] = [65, 97, 129, 193, 289, 431, 640];
        let i = S.iter().position(|s| *s as f32 >= px * 0.97).unwrap_or(S.len() - 1);
        self.get(u, S[i], frame).or_else(|| S.iter().rev().find_map(|s| self.tex.get(&(u.to_owned(), *s)).and_then(|t| t.0.as_ref()).map(|h| h.id())))
    }
    pub fn get(&mut self, u: &str, sz: u32, frame: u64) -> Option<eframe::egui::TextureId> {
        if u.is_empty() {
            return None;
        }
        if let Some(v) = self.tex.get_mut(&(u.to_owned(), sz)) {
            v.1 = frame;
            return v.0.as_ref().map(|h| h.id());
        }
        self.tex.insert((u.to_owned(), sz), (None, frame));
        let _ = self.tx.send((u.to_owned(), sz, sz <= 512 && sz % 2 == 0)); // misura dispari: angoli interi, li taglia chi disegna
        None
    }
}
/// Quanto sono tondi gli angoli di una copertina, rispetto al lato: di piu' quelle piccole delle liste.
pub fn curve(px: u32) -> f32 { if px <= 160 { 0.17 } else { 0.09 } }
/// Ogni immagine diventa un quadrato della misura richiesta, con gli angoli gia' arrotondati.
fn fetch(c: &Core, u: &str, sz: u32, round: bool) -> Option<Pix> {
    let im = raw_image(c, u)?;
    let m = im.width().min(im.height());
    let im = image::imageops::crop_imm(&im, (im.width() - m) / 2, (im.height() - m) / 2, m, m).to_image();
    let mut im = image::imageops::resize(&im, sz, sz, image::imageops::FilterType::CatmullRom);
    if round {
        let (s, r) = (sz as f32, sz as f32 * curve(sz));
        for (x, y, p) in im.enumerate_pixels_mut() {
            let q = |v: f32| (r + 1.0 - v).max(v - (s - r - 1.0)).max(0.0); // un pixel vuoto attorno: bordi lisci anche inclinati
            let d = (q(x as f32 + 0.5).powi(2) + q(y as f32 + 0.5).powi(2)).sqrt();
            p.0[3] = ((r - d + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    Some((sz as usize, sz as usize, im.into_raw()))
}
pub fn raw_image(c: &Core, u: &str) -> Option<image::RgbaImage> {
    if u == "cuore" {
        return Some(crate::demo::heart());
    }
    if let Some(k) = u.strip_prefix("demo:") {
        return Some(crate::demo::art(k.parse().ok()?));
    }
    // copertina di una playlist ufficiale: l'indirizzo cambia spesso, lo dice la scheda pubblica di Spotify
    if let Some(k) = u.strip_prefix("lista:") {
        static SEEN: Mutex<Vec<(String, String)>> = Mutex::new(vec![]);
        let hit = SEEN.lock().unwrap().iter().find(|x| x.0 == k).map(|x| x.1.clone());
        let v = match hit {
            Some(v) => v,
            None => {
                let j: Value = c.api.agent().get(&format!("https://open.spotify.com/oembed?url=https://open.spotify.com/playlist/{k}")).call().ok()?.into_json().ok()?;
                let v = j["thumbnail_url"].as_str()?.to_owned();
                SEEN.lock().unwrap().push((k.into(), v.clone()));
                v
            }
        };
        return if v.starts_with("https://") { raw_image(c, &v) } else { None };
    }
    if !u.starts_with("https://") && !(cfg!(feature = "test") && u.starts_with("http://127.")) {
        return None;
    }
    // i file cosi' come arrivano, piccoli: ricomparire non costa un altro viaggio in rete
    static KEEP: Mutex<Vec<(String, Arc<Vec<u8>>)>> = Mutex::new(vec![]);
    let hit = { let mut k = KEEP.lock().unwrap(); k.iter().position(|x| x.0 == u).map(|i| { let x = k.remove(i); let b = x.1.clone(); k.push(x); b }) };
    let b = match hit {
        Some(b) => b,
        None => {
            let mut b = vec![];
            std::io::Read::read_to_end(&mut std::io::Read::take(c.api.agent().get(u).call().ok()?.into_reader(), 8_000_000), &mut b).ok()?;
            b.shrink_to_fit();
            let b = Arc::new(b);
            let mut k = KEEP.lock().unwrap();
            k.push((u.to_owned(), b.clone()));
            while k.iter().map(|x| x.1.len()).sum::<usize>() > 4 << 20 { k.remove(0); }
            b
        }
    };
    image::load_from_memory(&b).ok().map(|i| i.to_rgba8())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "usa la rete"]
    fn copertine_ufficiali() {
        let c = Core::new(true);
        for g in crate::lists::GENRES { for p in ready(g.0) { assert!(raw_image(&c, &p.img).is_some(), "{} {}", p.name, p.id); } }
    }
    #[test]
    fn stesso_brano_artisti_scritti_diversi() {
        let c = Core::new(true);
        let now = |title: &str, artist: &str| local::Now { playing: true, title: title.into(), artist: artist.into(), pos: 30_000, dur: 200_000, ..Default::default() };
        let see = |n: local::Now| { { let mut st = c.lock(); st.hold = Instant::now() - Duration::from_millis(1); st.expect = None; } c.seen(n); c.lock().seq };
        // Spotify scrive tutti gli artisti, Spotifast solo alcuni o in un altro ordine
        for (full, heard) in [("Lume, Porto Vecchio", "Lume"), ("Wolfgang Amadeus Mozart, Orchestra di Prova", "Orchestra di Prova, Wolfgang Amadeus Mozart"), ("Beyoncé", "Beyonce")] {
            let first = see(now("Sonata", heard));
            let t = Track { id: "spotify:track:1".into(), title: "Sonata".into(), artist: full.into(), first: full.split(", ").next().unwrap().into(), dur: 200_000, ..Default::default() };
            { let mut st = c.lock(); st.tr = t.clone(); st.queue = vec![t.clone()]; } // quello che fa refresh_queue
            for _ in 0..4 { assert_eq!(see(now("Sonata", heard)), first, "riparte: {full} / {heard}"); }
            assert_eq!(c.lock().tr.id, t.id);
            see(now("Altra", "Altri"));
        }
        // stesso titolo ma davvero un'altra canzone: deve cambiare, e non prendere i dati di quella di prima
        let a = see(now("Ninna nanna", "Lume"));
        let old = Track { id: "x".into(), title: "Ninna nanna".into(), artist: "Lume".into(), first: "Lume".into(), dur: 200_000, ..Default::default() };
        { let mut st = c.lock(); st.tr = old.clone(); st.queue = vec![old]; }
        let b = see(local::Now { dur: 90_000, ..now("Ninna nanna", "Kappa Due") });
        assert!(b > a);
        let t = c.lock().tr.clone();
        assert_eq!((t.artist.as_str(), t.id.as_str()), ("Kappa Due", ""));
    }
    #[test]
    fn parole() {
        let l = parse_lrc("[00:01.00] uno due tre quattro cinque\n[00:02.50] sei sette otto nove dieci\n[00:04.00] riga prima di una pausa lunga\n[00:20.00] fine\n[00:30.00] <00:30.10>ciao <00:30.90>mondo");
        assert_eq!(l.len(), 5);
        assert!(l[2].w.last().unwrap().0 < 7500.0, "le parole non si stirano nella pausa: {:?}", l[2].w);
        assert!(l.iter().all(|x| x.w.windows(2).all(|a| a[0].0 < a[1].0)));
        assert_eq!(l[4].w[1], (30900.0, "mondo".into()));
        assert_eq!(l[4].x, "ciao mondo");
        let f = |t: &str| lead(&t.split_whitespace().map(|w| (0.0, w.to_string())).collect::<Vec<_>>()).join("|");
        assert_eq!(f("andiamo via (eh eh eh) adesso [coro] ♪"), "andiamo|via||||adesso||");
        assert_eq!(f("(tutti insieme)"), "|");
        assert_eq!(f("ciao(oh) bello, aperta (e mai chiusa"), "ciao|bello,|aperta|e|mai|chiusa");
    }
}
