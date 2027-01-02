//! Solo per le prove: fotografa le schermate da sola, senza toccare mouse e tastiera.
//! `SCENA_FOTO=elenco.txt`: una riga per foto, "nome chiave=valore ...". Le foto finiscono accanto all'elenco.
use super::*;
use std::sync::{Mutex, OnceLock};
struct Job { dir: std::path::PathBuf, v: Vec<String>, at: usize, t: Option<Instant>, sent: bool, last: String }
/// Un gruppo di eventi per fotogramma.
static EV: Mutex<Vec<Vec<Event>>> = Mutex::new(vec![]);
pub fn feed(raw: &mut RawInput) { let mut q = EV.lock().unwrap(); if !q.is_empty() { raw.events.extend(q.remove(0)); } }
static JOB: OnceLock<Option<Mutex<Job>>> = OnceLock::new();
impl App {
    pub fn shots(&mut self, ctx: &Context) {
        let Some(j) = JOB.get_or_init(|| {
            let p = std::path::PathBuf::from(std::env::var_os("SCENA_FOTO")?);
            let v = std::fs::read_to_string(&p).ok()?.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).map(str::to_owned).collect();
            Some(Mutex::new(Job { dir: p.parent()?.to_owned(), v, at: 0, t: None, sent: false, last: String::new() }))
        }) else { return };
        let mut j = j.lock().unwrap();
        ctx.request_repaint();
        // due copie nella stessa stanza: brano e punto di ognuna, per misurare quanto sono lontane
        if std::env::var_os("SCENA_TEMPO").is_some() {
            let s = self.c.lock();
            eprintln!("T {} {:.0} {} {}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis()), s.now(), s.playing, s.tr.title);
        }
        if std::env::var_os("SCENA_DOVE").is_some() {
            let w = ctx.input(|i| { let w = i.viewport(); format!("mini {} {:?} {:?} min {:?} max {:?} scr {:?}", self.mini, w.outer_rect, w.inner_rect, w.minimized, w.maximized, i.content_rect().size()) });
            if w != j.last { eprintln!("{} {w}", self.frame); j.last = w }
        }
        if self.frame == 1 { ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos2(-6000.0, 40.0))) }
        if self.frame < 20 { return }
        let Some(l) = j.v.get(j.at).cloned() else { std::process::exit(0) };
        let mut w = l.split_whitespace();
        let name = w.next().unwrap_or("foto").to_owned();
        let Some(t) = j.t else {
            j.t = Some(Instant::now());
            for a in w { let (k, v) = a.split_once('=').unwrap_or((a, "")); self.shot_set(ctx, k, v) }
            return;
        };
        let wait = l.split_whitespace().find_map(|a| a.strip_prefix("sec=")).and_then(|v| v.parse().ok()).unwrap_or(1.1);
        if !j.sent && t.elapsed().as_secs_f32() > wait { j.sent = true; ctx.send_viewport_cmd(ViewportCommand::Screenshot(UserData::default())) }
        let img = ctx.input(|i| i.events.iter().find_map(|e| if let Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None }));
        if let Some(i) = img.filter(|_| j.sent) {
            let b: Vec<u8> = i.pixels.iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
            if let Some(m) = image::RgbImage::from_raw(i.size[0] as u32, i.size[1] as u32, b) { let _ = m.save(j.dir.join(format!("{name}.png"))); }
            (j.at, j.t, j.sent) = (j.at + 1, None, false);
        }
    }
    fn shot_set(&mut self, ctx: &Context, k: &str, v: &str) {
        let n = v.parse::<usize>().unwrap_or(0);
        let f = v.parse::<f32>().unwrap_or(0.0);
        match k {
            "size" => if let Some((a, b)) = v.split_once('x') { ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(a.parse().unwrap_or(1180.0), b.parse().unwrap_or(720.0)))) },
            "lang" => self.cfg.lang = v.into(),
            "asked" => self.cfg.asked = n > 0,
            "guide" => if v == "no" { self.guide = false } else { self.guide = true; self.guide_page(n) },
            "cid" => self.cid = v.into(),
            "log" => self.c.lock().log_msg = v.replace('_', " "),
            "logging" => self.c.lock().logging = n > 0,
            "demo" => if n > 0 { self.start_demo() } else { self.c.demo.store(false, Relaxed); self.c.lock().online = false },
            "home" => self.home = n > 0,
            "page" => { self.page = n as _; self.home = true; if n == 2 { self.stats_open() } }
            "view" => { self.cfg.view = n as u8; self.home = false; self.view_at = Instant::now() }
            "open" => if v == "no" { self.open = false } else { self.open = true; self.tab = n },
            "sub" => self.sub = n,
            // mouse finto: "click=300,200", "scroll=400" sotto l'ultimo punto
            "at" | "click" => if let Some((a, b)) = v.split_once(',') {
                let p = pos2(a.parse().unwrap_or(0.0), b.parse().unwrap_or(0.0));
                let b = |pressed| vec![Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }];
                let mut q = EV.lock().unwrap();
                q.push(vec![Event::PointerMoved(p)]);
                q.push(vec![]);
                if k == "click" { q.push(b(true)); q.push(b(false)); }
            },
            "scroll" => EV.lock().unwrap().push(vec![Event::MouseWheel { unit: MouseWheelUnit::Point, delta: vec2(0.0, -f), modifiers: Modifiers::NONE }]),
            "theme" => self.cfg.theme(crate::cfg::theme(n)),
            "phrase" => self.cfg.phrase = n > 0,
            "font" => { self.cfg.word.font = n as u8; self.cfg.text.font = n as u8 }
            "fx" => self.cfg.word.fx = n as u8,
            "righe" => self.cfg.text.fx = n as u8, // 1 = parola per parola
            "glow" => self.cfg.text.glow = f,
            "pos" => if let Some((a, b)) = v.split_once(',') { ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos2(a.parse().unwrap_or(0.0), b.parse().unwrap_or(0.0)))) },
            "intero" => self.set_stage(ctx, if n > 0 { Stage::All } else { Stage::Off }),
            "max" => ctx.send_viewport_cmd(ViewportCommand::Maximized(n > 0)),
            "dove" => ctx.input(|i| { let w = i.viewport(); eprintln!("{v}: mini {} finestra {:?} dentro {:?} massima {:?}", self.mini, w.outer_rect, w.inner_rect.map(|r| r.size()), w.maximized) }),
            "tr" => self.cfg.tr = n as u8,
            "act" => self.act(ctx, v),
            "pop" => { self.pop_from = Rect::from_center_size(ctx.content_rect().center_top() + vec2(60.0, 40.0), vec2(60.0, 44.0)); self.pop = [Pop::No, Pop::Dj, Pop::Jam, Pop::What, Pop::Stage, Pop::Shuf, Pop::Home, Pop::Look, Pop::Past][n.min(8)] }
            // stanza vera su un server di prova: "stanza=crea" scrive il codice in un file, "stanza=entra" lo legge
            "me" => self.c.lock().me = v.into(),
            "stanza" => { let f = std::env::temp_dir().join("nexsfly_prova_stanza.txt"); match v {
                "crea" => self.c.room_create("Prova".into(), self.cfg.perm),
                "codice" => if let Some(r) = self.c.lock().room.clone() { let _ = std::fs::write(f, r.code()); },
                "entra" => self.c.room_join(std::fs::read_to_string(f).unwrap_or_default(), "Prova".into()),
                "muto" => if let Some(r) = self.c.lock().room.clone() { if let Some(m) = r.members().last() { r.set_mute(m.id, true) } },
                _ => self.jam_set = v == "regole",
            } }
            "ask" => self.ask = [None, Some(Ask::Tab(2)), Some(Ask::All), Some(Ask::Quit), Some(Ask::Logout)][n.min(4)],
            "song" => { let p = crate::demo::playlists(); self.c.play_list(&p[n % p.len()]); self.home = false }
            "panel" => { let p = crate::demo::playlists(); self.c.open(p[n % p.len()].clone()) }
            "search" => { self.q = v.into(); self.c.search(v.into()) }
            "mod" => if n > 0 { self.start_modify() } else { self.end_modify() },
            "stage" => self.stage = [Stage::Off, Stage::All, Stage::Text, Stage::Word, Stage::Cover, Stage::Disc, Stage::Cd, Stage::Story, Stage::Ring, Stage::Back][n.min(9)],
            "what" => { self.cfg.what = n as _; self.cfg.view = 0; self.home = false }
            "say" => self.c.lock().say(v.replace('_', " ")),
            "lyr" => {
                let t: &[&str] = match v {
                    "ko" => &["너의 목소리를 기억해", "밤의 거리에 비가 내려"],
                    "zh" => &["这个城市下着雨", "我还记得你的声音"],
                    "ja" => &["夜の街に雨が降る", "君の声を思い出す", "遠い空へ歌おう"],
                    "ru" => &["Тихо падает снег", "Я помню твой голос", "Мы поём до утра"],
                    "hi" => &["रात की गलियों में बारिश", "तेरी आवाज़ याद आती है", "दूर आसमान तक गाएँ"],
                    "ar" => &["المطر ينزل على المدينة", "أتذكر صوتك في الليل", "نغني حتى الصباح"],
                    "lungo" => &["Questa è una riga davvero molto lunga per vedere come va a capo quando la finestra è piccola e le parole sono tante", "Corta", "Un'altra riga abbastanza lunga da occupare più spazio del solito"],
                    _ => &["Oggi è un giorno qualunque", "Ma la radio suona piano"],
                };
                let l = crate::core::timed((0..30).map(|i| (i as f64 * 3000.0, t[i % t.len()].to_owned())).collect());
                self.c.lock().lyr = Some(Arc::new(l));
            }
            _ => {}
        }
    }
}
