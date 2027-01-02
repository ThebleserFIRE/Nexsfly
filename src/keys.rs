//! Tasti configurabili: tastiera, tasti laterali del mouse, controller, pulsantiere e tastiere MIDI.
//! Con l'app davanti i tasti li vede la finestra; qui sotto c'e' quello che funziona anche in sottofondo.
use crate::core::{Cmd, Core};
use eframe::egui::{Key, Modifiers};
use std::collections::BTreeMap;
use std::sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc, Arc, Mutex};

/// (nome interno, scritta, tasto di partenza)
pub const ACTS: &[(&str, &str, &str)] = &[
    ("play", "play e pausa", "Space"),
    ("next", "Brano successivo", "Right"),
    ("prev", "Brano precedente", "Left"),
    ("fwd", "Avanti 10 secondi", "Shift+Right"),
    ("back", "Indietro 10 secondi", "Shift+Left"),
    ("up", "Alza il volume", "Up"),
    ("down", "Abbassa il volume", "Down"),
    ("mute", "Muto", ""),
    ("knob", "Volume con una manopola", ""),
    ("like", "Salva nei Brani che ti piacciono", "L"),
    ("shuf", "Casuale", "S"),
    ("rep", "Ripeti tutto", ""),
    ("v1", "Centro", "1"),
    ("v2", "Parola", "2"),
    ("v3", "Testo", "3"),
    ("mini", "mini player", "M"),
    ("full", "schermo intero", "F"),
    ("edit", "modifica la schermata", "E"),
    ("home", "Home", ""),
    ("find", "Cerca", "Slash"),
    ("hide", "nascondi tutto", "H"),
    ("rnd", "stile a caso", "R"),
    ("quit", "Chiudi tutto", ""),
];
pub type Map = BTreeMap<String, [String; 2]>;

/// Il tasto di un'azione: `dev` 0 tastiera, 1 dispositivo.
pub fn of<'a>(m: &'a Map, act: &str, dev: usize) -> &'a str {
    match m.get(act) {
        Some(v) => &v[dev],
        None if dev == 0 => ACTS.iter().find(|a| a.0 == act).map_or("", |a| a.2),
        None => "",
    }
}
/// Assegna un tasto; se era di un'altra azione glielo toglie e dice quale.
pub fn set(m: &mut Map, act: &str, dev: usize, k: &str) -> Option<&'static str> {
    let old = if k.is_empty() { None } else { ACTS.iter().find(|a| a.0 != act && of(m, a.0, dev) == k) };
    for (a, v) in old.map(|o| (o.0, "")).into_iter().chain([(act, k)]) {
        let mut x = [of(m, a, 0).to_owned(), of(m, a, 1).to_owned()];
        x[dev] = v.to_owned();
        if dev == 0 && x[1].is_empty() && ACTS.iter().any(|d| d.0 == a && d.2 == x[0]) { m.remove(a); } else { m.insert(a.to_owned(), x); }
    }
    old.map(|o| o.1)
}
pub fn name(k: Key, m: Modifiers) -> String {
    let mut o = String::new();
    if m.ctrl || m.command { o += "Ctrl+" }
    if m.alt { o += "Alt+" }
    // su tante tastiere i segni si fanno gia' con Maiusc
    if m.shift && !sign(k) { o += "Shift+" }
    o + k.name()
}
fn sign(k: Key) -> bool {
    matches!(k, Key::Slash | Key::Questionmark | Key::Plus | Key::Minus | Key::Equals | Key::Colon | Key::Semicolon | Key::Comma | Key::Period | Key::Quote | Key::Backtick | Key::Backslash | Key::Pipe | Key::OpenBracket | Key::CloseBracket | Key::OpenCurlyBracket | Key::CloseCurlyBracket | Key::Exclamationmark)
}
pub fn find(m: &Map, dev: usize, k: &str) -> Option<&'static str> {
    ACTS.iter().find(|a| of(m, a.0, dev) == k).map(|a| a.0)
}
/// Come si scrive un tasto sullo schermo.
pub fn show(k: &str) -> String {
    let t = crate::lang::t;
    if let Some(b) = k.strip_prefix("pad:").or(k.strip_prefix("xpad:")) {
        const X: [&str; 10] = ["A", "B", "X", "Y", "LB", "RB", "Back", "Start", "L3", "R3"];
        let b: u32 = b.parse().unwrap_or(0);
        let x = k.starts_with('x');
        return (0..32).filter(|i| b >> i & 1 == 1).map(|i| match i { 28 => "↑".into(), 29 => "→".into(), 30 => "↓".into(), 31 => "←".into(), i if x && i < 10 => X[i].to_owned(), i => format!("{}", i + 1) }).collect::<Vec<_>>().join(" + ");
    }
    if let Some(r) = k.strip_prefix("midi:") {
        let mut r = r.split(':');
        let (a, n) = (r.next().unwrap_or(""), r.nth(1).unwrap_or(""));
        return format!("MIDI {}{n}", if a == "cc" { "CC " } else { "" });
    }
    k.split('+').map(|p| match p {
        "Space" => t("Spazio").to_owned(),
        "ArrowLeft" | "Left" => "←".into(), "ArrowRight" | "Right" => "→".into(), "ArrowUp" | "Up" => "↑".into(), "ArrowDown" | "Down" => "↓".into(),
        "Slash" => "/".into(), "Comma" => ",".into(), "Period" => ".".into(), "Plus" => "+".into(), "Minus" => "-".into(),
        "Mouse4" => "Mouse 4".into(), "Mouse5" => "Mouse 5".into(),
        "MediaPlay" => "⏯".into(), "MediaNext" => "⏭".into(), "MediaPrev" => "⏮".into(), "MediaStop" => "⏹".into(),
        "VolumeUp" => "Vol +".into(), "VolumeDown" => "Vol -".into(), "VolumeMute" => "Vol 0".into(),
        p => p.to_owned(),
    }).collect::<Vec<_>>().join(" + ")
}
pub const MEDIA: [(&str, u32); 7] = [("MediaPlay", 0xB3), ("MediaNext", 0xB0), ("MediaPrev", 0xB1), ("MediaStop", 0xB2), ("VolumeUp", 0xAF), ("VolumeDown", 0xAE), ("VolumeMute", 0xAD)];
/// (modificatori, tasto) per Windows. In sottofondo solo combinazioni e tasti speciali: una lettera da sola serve per scrivere.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn hot(k: &str) -> Option<(u32, u32)> {
    if let Some(m) = MEDIA.iter().find(|m| m.0 == k) { return Some((0, m.1)) }
    let (mut m, mut last) = (0u32, "");
    for p in k.split('+') { match p { "Alt" => m |= 1, "Ctrl" => m |= 2, "Shift" => m |= 4, p => last = p } }
    let b = last.as_bytes();
    let f = last.strip_prefix('F').and_then(|n| n.parse::<u32>().ok()).filter(|n| (1..=24).contains(n));
    let vk = match last {
        _ if f.is_some() => 0x6F + f.unwrap_or(0),
        _ if b.len() == 1 && b[0].is_ascii_alphanumeric() => b[0].to_ascii_uppercase() as u32,
        "Space" => 0x20, "ArrowLeft" | "Left" => 0x25, "ArrowUp" | "Up" => 0x26, "ArrowRight" | "Right" => 0x27, "ArrowDown" | "Down" => 0x28,
        "PageUp" => 0x21, "PageDown" => 0x22, "End" => 0x23, "Home" => 0x24, "Insert" => 0x2D, "Delete" => 0x2E,
        _ => return None,
    };
    (m & 3 != 0 || f.is_some()).then_some((m, vk))
}
/// Che cosa dice un messaggio MIDI: (nome del comando, valore 0..127).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn midi(d: u32) -> Option<(String, u8)> {
    let (s, a, b) = (d as u8, (d >> 8) as u8 & 127, (d >> 16) as u8 & 127);
    match s >> 4 {
        9 if b > 0 => Some((format!("midi:note:{}:{a}", s & 15), b)),
        11 => Some((format!("midi:cc:{}:{a}", s & 15), b)),
        _ => None,
    }
}
/// Il comando del controller che scatta adesso: quello con piu' tasti tra quelli tenuti premuti.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn pad(m: &Map, now: u32, was: u32) -> Option<&'static str> {
    if now & !was == 0 { return None }
    ACTS.iter().filter_map(|a| {
        let k = of(m, a.0, 1);
        let b: u32 = k.strip_prefix("pad:").or(k.strip_prefix("xpad:"))?.parse().ok()?;
        (b != 0 && now & b == b && was & b != b).then_some((b.count_ones(), a.0))
    }).max_by_key(|x| x.0).map(|x| x.1)
}

pub struct Hub {
    core: Arc<Core>,
    map: Mutex<(Map, bool)>,
    pub devs: Mutex<Vec<String>>,
    /// aspetto il prossimo tasto per assegnarlo
    learn: AtomicBool,
    got: Mutex<Option<(usize, String)>>,
    /// pannello Tasti aperto: aggiorno l'elenco dei dispositivi
    watch: AtomicBool,
    focus: AtomicBool,
    ui: Mutex<mpsc::Receiver<&'static str>>,
    #[cfg_attr(not(windows), allow(dead_code))]
    tx: mpsc::Sender<&'static str>,
    #[cfg(windows)]
    tid: std::sync::atomic::AtomicU32,
}
impl Hub {
    pub fn new(core: &Arc<Core>, m: &Map, glob: bool) -> Arc<Hub> {
        let (tx, rx) = mpsc::channel();
        let h = Arc::new(Hub { core: core.clone(), map: Mutex::new((m.clone(), glob)), devs: Mutex::new(vec![]), learn: AtomicBool::new(false), got: Mutex::new(None), watch: AtomicBool::new(false), focus: AtomicBool::new(true), ui: Mutex::new(rx), tx, #[cfg(windows)] tid: Default::default() });
        #[cfg(windows)]
        {
            let h = h.clone();
            let _ = std::thread::Builder::new().name("tasti".into()).stack_size(128 << 10).spawn(move || win::run(h));
        }
        h
    }
    fn poke(&self) {
        #[cfg(windows)]
        unsafe { let _ = windows::Win32::UI::WindowsAndMessaging::PostThreadMessageW(self.tid.load(Relaxed), 0x8001, Default::default(), Default::default()); }
    }
    pub fn update(&self, m: &Map, glob: bool) { *self.map.lock().unwrap() = (m.clone(), glob); self.poke() }
    pub fn learn(&self, on: bool) { if self.learn.swap(on, Relaxed) != on { *self.got.lock().unwrap() = None; self.poke() } }
    pub fn watch(&self, on: bool) { if self.watch.swap(on, Relaxed) != on { self.poke() } }
    pub fn focus(&self, on: bool) { self.focus.store(on, Relaxed) }
    pub fn got(&self) -> Option<(usize, String)> { self.got.lock().unwrap().take() }
    /// Azioni che toccano la finestra, arrivate da fuori.
    pub fn take(&self) -> Option<&'static str> { self.ui.lock().unwrap().try_recv().ok() }
    #[cfg_attr(not(windows), allow(dead_code))]
    fn fire(&self, act: &'static str, v: Option<u8>) {
        if !core_act(&self.core, act, v) { let _ = self.tx.send(act); self.core.wake() }
    }
    #[cfg_attr(not(windows), allow(dead_code))]
    fn heard(&self, dev: usize, k: String) { *self.got.lock().unwrap() = Some((dev, k)); self.learn.store(false, Relaxed); self.core.wake() }
}
/// Le azioni sulla musica: funzionano anche con la finestra ridotta a icona. Falso se l'azione e' della finestra.
pub fn core_act(c: &Arc<Core>, act: &str, v: Option<u8>) -> bool {
    static MUTE: Mutex<f32> = Mutex::new(0.0);
    let (playing, vol, pos, dur, tr, rep, shuf) = { let s = c.lock(); (s.playing, s.vol, s.now(), s.tr.dur, s.tr.clone(), s.rep, s.shuf) };
    let set = |v: f32| c.cmd(Cmd::Vol(v.clamp(0.0, 100.0).round() as u8));
    match act {
        "play" => c.cmd(Cmd::Play(!playing)),
        "next" => c.cmd(Cmd::Next),
        "prev" => c.cmd(Cmd::Prev),
        "fwd" => c.cmd(Cmd::Seek((pos + 10_000.0).min(dur as f64 - 500.0).max(0.0) as u64)),
        "back" => c.cmd(Cmd::Seek((pos - 10_000.0).max(0.0) as u64)),
        "up" => set(vol + 5.0),
        "down" => set(vol - 5.0),
        "knob" => if let Some(v) = v { set(v as f32 / 1.27) },
        "mute" => { let mut m = MUTE.lock().unwrap(); if vol > 0.5 { *m = vol; set(0.0) } else { set(if *m > 0.0 { *m } else { 40.0 }) } }
        "like" => if !tr.id.is_empty() { let on = c.lock().saved.get(&tr.id) == Some(&true); c.save_track(&tr, !on) },
        "shuf" => c.shuffle(if shuf == 0 { 1 } else { 0 }),
        "quit" => c.quit(),
        "rep" => c.cmd(Cmd::Rep(if rep == 0 { 1 } else { 0 })),
        _ => return false,
    }
    c.wake();
    true
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::time::{Duration, Instant};
    use windows::Win32::Media::{Audio::*, Multimedia::*};
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*};
    const MIM_DATA: u32 = 0x3C3;
    struct Pad { id: u32, xbox: bool, was: u32, most: u32, rep: Instant }

    unsafe fn read(id: u32) -> Option<u32> {
        let mut j = JOYINFOEX { dwSize: std::mem::size_of::<JOYINFOEX>() as u32, dwFlags: (JOY_RETURNBUTTONS | JOY_RETURNPOV) as u32, ..Default::default() };
        if joyGetPosEx(id, &mut j) != 0 { return None }
        let (b, p) = (j.dwButtons & 0x0FFF_FFFF, j.dwPOV);
        // la crocetta arriva come angolo: la tratto come quattro tasti
        Some(b | if p > 36000 { 0 } else { 1 << (28 + ((p + 4500) / 9000) % 4) })
    }
    fn text(b: &[u16]) -> String { String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]) }

    pub fn run(h: Arc<Hub>) {
        unsafe {
            h.tid.store(GetCurrentThreadId(), Relaxed);
            let mut m = MSG::default();
            let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE); // crea la coda dei messaggi
            let (mut dirty, mut keys, mut pads, mut mid) = (true, Vec::<(i32, String)>::new(), Vec::<Pad>::new(), Vec::<(u32, HMIDIIN)>::new());
            // per i comandi MIDI: l'ultimo valore di ogni manopola, e quali apparecchi c'erano
            let (mut last, mut wired) = (std::collections::HashMap::<String, u8>::new(), Vec::<String>::new());
            let (mut scan, mut want) = (Instant::now() - Duration::from_secs(9), (false, false, false));
            loop {
                if dirty {
                    dirty = false;
                    let (map, glob) = h.map.lock().unwrap().clone();
                    for (i, _) in keys.drain(..) { let _ = UnregisterHotKey(None, i); }
                    let learn = h.learn.load(Relaxed);
                    let list: Vec<String> = if learn { MEDIA.iter().map(|m| m.0.to_owned()).collect() } else {
                        ACTS.iter().map(|a| of(&map, a.0, 0)).filter(|k| !k.is_empty() && (glob || MEDIA.iter().any(|m| m.0 == *k))).map(str::to_owned).collect()
                    };
                    for (i, k) in list.into_iter().enumerate() {
                        let Some((md, vk)) = hot(&k) else { continue };
                        let md = HOT_KEY_MODIFIERS(md | if k.ends_with("Up") || k.ends_with("Down") { 0 } else { MOD_NOREPEAT.0 });
                        if RegisterHotKey(None, i as i32 + 1, md, vk).is_ok() { keys.push((i as i32 + 1, k)) }
                    }
                    let any = |p: &str| ACTS.iter().any(|a| of(&map, a.0, 1).starts_with(p));
                    want = (learn || any("pad:") || any("xpad:"), learn || any("midi:"), h.watch.load(Relaxed));
                    scan = Instant::now() - Duration::from_secs(9);
                    if !want.1 { for (_, x) in mid.drain(..) { midiInStop(x); midiInClose(x); } }
                }
                // chi e' collegato: ogni tanto, e solo se serve
                if (want.0 || want.1 || want.2) && scan.elapsed() > Duration::from_secs(if want.2 { 2 } else { 5 }) {
                    scan = Instant::now();
                    let mut names = vec![];
                    let old: Vec<(u32, u32)> = pads.iter().map(|p| (p.id, p.was)).collect();
                    pads.clear();
                    for id in 0..joyGetNumDevs().min(16) {
                        let Some(b) = read(id) else { continue };
                        let mut c = JOYCAPSW::default();
                        joyGetDevCapsW(id as usize, &mut c, std::mem::size_of::<JOYCAPSW>() as u32);
                        let (v, n) = (c.wMid, c.szPname);
                        let n = text(&n);
                        names.push(if v == 0x45E { "Controller Xbox".to_owned() } else if v == 0x54C { "Controller PlayStation".into() } else if n.is_empty() || n.contains("Microsoft") { "Controller".into() } else { n });
                        pads.push(Pad { id, xbox: v == 0x45E, was: old.iter().find(|o| o.0 == id).map_or(b, |o| o.1), most: 0, rep: Instant::now() });
                    }
                    let n = midiInGetNumDevs();
                    let list: Vec<String> = (0..n).map(|i| { let mut c = MIDIINCAPSW::default(); midiInGetDevCapsW(i as usize, &mut c, std::mem::size_of::<MIDIINCAPSW>() as u32); let n = c.szPname; text(&n) }).collect();
                    // staccato e riattaccato qualcosa: i numeri cambiano, si ricomincia da capo
                    if list != wired { for (_, x) in mid.drain(..) { midiInStop(x); midiInClose(x); } wired = list; last.clear() }
                    for i in 0..n {
                        let mut c = MIDIINCAPSW::default();
                        midiInGetDevCapsW(i as usize, &mut c, std::mem::size_of::<MIDIINCAPSW>() as u32);
                        let n = c.szPname;
                        names.push(text(&n));
                        if want.1 && !mid.iter().any(|m| m.0 == i) {
                            let mut x = HMIDIIN::default();
                            if midiInOpen(&mut x, i, Some(GetCurrentThreadId() as usize), None, CALLBACK_THREAD) == 0 { midiInStart(x); mid.push((i, x)) }
                        }
                    }
                    let mut d = h.devs.lock().unwrap();
                    if *d != names { *d = names; drop(d); h.core.wake() }
                }
                let wait = if want.0 && !pads.is_empty() { 16 } else if want.0 || want.1 || want.2 { 1000 } else { INFINITE };
                MsgWaitForMultipleObjectsEx(None, wait, QS_ALLINPUT, MSG_WAIT_FOR_MULTIPLE_OBJECTS_EX_FLAGS(0));
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    match m.message {
                        WM_QUIT => return,
                        0x8001 => dirty = true,
                        WM_HOTKEY => if let Some(k) = keys.iter().find(|k| k.0 as usize == m.wParam.0).map(|k| k.1.clone()) {
                            if h.learn.load(Relaxed) { h.heard(0, k); dirty = true } else if let Some(a) = { let g = h.map.lock().unwrap(); find(&g.0, 0, &k) } { h.fire(a, None) }
                        },
                        MIM_DATA => if let Some((k, v)) = midi(m.lParam.0 as u32) {
                            if h.learn.load(Relaxed) { h.heard(1, k); dirty = true } else {
                                let a = { let g = h.map.lock().unwrap(); find(&g.0, 1, &k) };
                                // una manopola conta come un tasto solo quando passa la meta', non a ogni scatto
                                let was = if k.contains(":cc:") { last.insert(k.clone(), v).unwrap_or(0) } else { 0 };
                                if let Some(a) = a { if a == "knob" || !k.contains(":cc:") || (v >= 64 && was < 64) { h.fire(a, Some(v)) } }
                            }
                        },
                        _ => { DispatchMessageW(&m); }
                    }
                }
                if !want.0 { continue }
                let (learn, here) = (h.learn.load(Relaxed), h.focus.load(Relaxed));
                for p in &mut pads {
                    let Some(b) = read(p.id) else { scan = Instant::now() - Duration::from_secs(9); continue };
                    if learn {
                        // vale la combinazione piu' ricca, decisa quando lasci i tasti
                        if b & !p.was != 0 || p.most != 0 { p.most |= b }
                        if b == 0 && p.most != 0 { let k = format!("{}:{}", if p.xbox { "xpad" } else { "pad" }, p.most); p.most = 0; h.heard(1, k); dirty = true }
                    } else {
                        let g = h.map.lock().unwrap().clone();
                        if here || g.1 {
                            let hold = b != 0 && b == p.was && p.rep.elapsed() > Duration::from_millis(160);
                            let a = pad(&g.0, b, p.was).or_else(|| if hold { pad(&g.0, b, 0).filter(|a| matches!(*a, "up" | "down")) } else { None });
                            if let Some(a) = a { h.fire(a, None); p.rep = Instant::now() + Duration::from_millis(if hold { 0 } else { 240 }) }
                        }
                    }
                    p.was = b;
                }
            }
        }
    }
    const INFINITE: u32 = u32::MAX;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tasti() {
        let mut m = Map::new();
        assert_eq!(of(&m, "play", 0), "Space");
        assert_eq!(set(&mut m, "next", 0, "Space"), Some("play e pausa"));
        assert_eq!((find(&m, 0, "Space"), of(&m, "play", 0)), (Some("next"), ""));
        set(&mut m, "next", 0, "Right");
        set(&mut m, "play", 0, "Space");
        assert!(m.is_empty(), "tornato ai tasti di partenza: niente da salvare");
        set(&mut m, "play", 1, "xpad:1");
        set(&mut m, "next", 1, "xpad:65");
        assert_eq!((pad(&m, 1, 0), pad(&m, 65, 64), pad(&m, 65, 65), pad(&m, 2, 0)), (Some("play"), Some("next"), None, None));
        assert_eq!((show("xpad:65"), show("pad:268435456")), ("A + Back".into(), "↑".into()));
        assert_eq!((hot("Ctrl+Alt+P"), hot("F13"), hot("P"), hot("Shift+A"), hot("MediaNext")), (Some((3, 0x50)), Some((0, 0x7C)), None, None, Some((0, 0xB0))));
        assert_eq!((midi(0x403C90), midi(0x003C90), midi(0x7F07B2)), (Some(("midi:note:0:60".into(), 64)), None, Some(("midi:cc:2:7".into(), 127))));
        assert_eq!(name(Key::ArrowLeft, Modifiers::SHIFT), format!("Shift+{}", Key::ArrowLeft.name()));
        for a in ACTS.iter().filter(|a| !a.2.is_empty()) { assert!(Key::from_name(a.2.rsplit('+').next().unwrap()).is_some(), "{}", a.2); }
    }
}
