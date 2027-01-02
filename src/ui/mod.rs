//! Interfaccia.
mod bars;
mod center;
mod drawer;
mod editor;
mod explore;
mod guide;
mod help;
mod kit;
mod menu;
mod mini;
mod modify;
mod panel;
#[cfg(feature = "test")]
mod shots;
mod side;
mod stats;
use crate::{cfg::*, lang, core::*, fx::{self, Back}, overlay, shaders::FXS, video, word};
use eframe::egui::*;
pub use kit::*;
pub use modify::E;
use std::collections::HashMap;
use std::sync::{atomic::Ordering::Relaxed, mpsc, Arc};
use std::time::{Duration, Instant};

enum Bg {
    Cover(u64, Pix, [[f32; 3]; 3]),
    Photo(String, Option<Pix>),
    Poster(String, Pix),
    Sheet(Pix),
}
/// Cosa si vede a tutto schermo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage { Off, All, Text, Word, Cover, Disc, Cd, Story, Ring, Back }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pop { No, Dj, Jam, What, Stage, Shuf, Home, Look, Past }
/// Una domanda prima di cancellare qualcosa.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ask { Tab(usize), All, Logout, Quit }

pub struct App {
    pub c: Arc<Core>,
    pub cfg: Cfg,
    saved: Cfg,
    save_at: Option<Instant>,
    pub fx: fx::Shared,
    pub im: Imgs,
    pub frame: u64,
    pub dt: f32,
    pub busy: bool,
    pub springs: HashMap<Id, Sp>,
    pub last_glide: HashMap<&'static str, Rect>,
    bg: (mpsc::Sender<Bg>, mpsc::Receiver<Bg>),
    bg_key: String,
    ph_key: String,
    bg_seq: u64,
    blur_tex: Option<TextureHandle>,
    posters: HashMap<String, Option<TextureHandle>>,
    sheet: (bool, Option<TextureHandle>), // anteprime di sfondi ed effetti, solo a pannello aperto
    hub: Arc<crate::keys::Hub>,
    looks: Vec<word::Word>, // i nomi degli stili pronti, disegnati col loro carattere
    learn: Option<(&'static str, usize)>,
    ask: Option<Ask>,
    jam_help: bool,
    find: bool,
    trim_at: Instant,
    vid: Option<(String, video::Player)>,
    vid_err: String,
    cover_cols: [[f32; 3]; 3],
    pub cols: [[f32; 3]; 3],
    tfont: (u8, String, Option<(u8, String)>),
    /// caratteri asiatici da caricare: vuoto nessuno, altrimenti la lingua che viene per prima
    cjk: &'static str,
    /// quali testi ho gia' guardato per capire se servono
    seen: (u64, usize, usize),
    home: bool,
    started: bool,
    ci: usize,
    scroll: [f32; 2],
    shelf: [side::Shelf2; 2],
    hold: Option<side::Hold>,
    /// ritmo dei fotogrammi: media, se il fotogramma prima era di seguito, da quando va male o bene, quanto aspettare prima di riprovare
    pace: (f32, bool, Instant, Instant, f32),
    view_at: Instant,
    /// lettere latine del testo che si vede: si rifanno solo quando cambia
    low_of: (std::sync::Weak<Vec<Line>>, Arc<Vec<String>>),
    pub song: (u64, Instant),
    /// riga cantata e dove doveva stare: per non saltare quando cambiano le misure
    roll_at: ((u64, Option<usize>), f32),
    word: word::Word,
    word_at: (usize, usize, Instant),
    q: String,
    q_at: Option<Instant>,
    q_focus: bool,
    filter: u8,
    last_pan: Option<Panel>,
    pan_at: Instant,
    pan_rect: Rect,
    open: bool,
    tab: usize,
    sub: usize,
    cat: usize,
    pop: Pop,
    pop_from: Rect,
    pop_last: Pop,
    stage: Stage,
    stage_at: Instant,
    edit: Option<Media>,
    cid: String,
    room_code: String,
    jam_far: bool,
    /// stanza: impostazioni aperte, altezza della finestra, chi si sta per espellere
    jam_set: bool,
    jam_h: f32,
    jam_kick: Option<u64>,
    /// il mouse e' stato premuto con un menu o una domanda davanti: quel clic non chiude altro
    over: bool,
    /// le statistiche erano aperte al fotogramma prima
    stats_was: bool,
    mouse: Instant,
    mini: bool,
    mini_opt: bool,
    mini_ready: bool,
    full_rect: Option<Rect>,
    full_max: bool,
    mini_pos: Option<Pos2>,
    pub glassw: overlay::Overlay,
    pub canvas: overlay::Canvas,
    hwnd: Option<isize>,
    spin: f32,
    bare: bool,
    qr: Option<(String, TextureHandle)>,
    front: (String, Instant),
    /// pagina della home: 0 playlist, 1 esplora, 2 statistiche
    page: u8,
    sta: stats::Page,
    /// dove comincia la fila di pulsanti sopra la barra
    nav_y: f32,
    auto: Option<bool>,
    /// la guida: aperta a mano, la pagina, da che lato si arriva, quanto e' alta, il logo
    guide: bool,
    step_at: usize,
    guide_dir: f32,
    guide_h: f32,
    guide_logo: Option<TextureHandle>,
    menu: Option<menu::Menu>,
    menu_clip: Rect,
    /// stile salvato a cui si sta cambiando nome: quale, il testo, appena aperto
    ren: Option<(usize, String, bool)>,
    snd: Option<crate::sound::Sound>,
    /// ho chiesto di incollare il codice di uno stile
    paste: Option<Instant>,
    /// playlist di cui si sceglie lo stile: fonte e nome
    look_of: (String, String),
    /// va a batteria? e quando l'ho guardato
    low: (bool, Option<Instant>),
    tlang: String,
    exp_at: Instant,
    modify: bool,
    moving: bool,
    was_home: bool,
    sel: Option<E>,
    spots: HashMap<E, Rect>,
    /// dove starebbero senza gli spostamenti
    spots0: HashMap<E, Rect>,
    /// opzioni del pezzo aperte, e dove hai messo il pannello
    mod_opt: bool,
    mod_at: Option<Pos2>,
    /// spazio libero al centro
    mid_at: Rect,
    pull: Vec2,
    stuck: Vec2,
    undo: Vec<Cfg>,
    redo: Vec<Cfg>,
    snap: Cfg,
}
/// Lingua asiatica di un testo: kana e hangul dicono subito quale, i soli ideogrammi seguono la lingua dell'app.
pub fn asian(t: &str) -> Option<&'static str> {
    let mut han = false;
    for c in t.chars() {
        match c as u32 {
            0x3040..=0x30FF | 0x31F0..=0x31FF | 0xFF66..=0xFF9F => return Some("ja"),
            0x1100..=0x11FF | 0x3130..=0x318F | 0xA960..=0xA97F | 0xAC00..=0xD7FF => return Some("ko"),
            0x2E80..=0x303F | 0x3100..=0x312F | 0x3190..=0x9FFF | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFFEF | 0x20000..=0x3FFFF => han = true,
            _ => {}
        }
    }
    han.then(|| match lang::code() { c @ ("ja" | "ko" | "zh-TW") => c, _ => "zh-CN" })
}
/// Quanto abbassare un carattere di riserva perche' poggi sulla stessa riga di `base`: egui centra le altezze, e i caratteri asiatici finivano in alto.
fn lower(base: &[u8], b: &[u8]) -> f32 {
    let m = |b: &[u8]| rustybuzz::Face::from_slice(b, 0).map(|f| {
        let u = f.units_per_em() as f32;
        (f.ascender() as f32 / u, (f.ascender() as f32 - f.descender() as f32 + f.line_gap() as f32) / u)
    });
    m(base).zip(m(b)).map_or(0.0, |((a, h), (a2, h2))| (a - a2 - (h - h2) / 2.0).clamp(-0.4, 0.4))
}
pub fn fonts(ctx: &Context, c: &Cfg, cjk: &str) {
    let t = &c.text;
    let mut d = FontDefinitions::default();
    let dirs = word::dirs();
    let mut add = |names: &[&str], key: &str| {
        for b in names.iter().filter_map(|n| dirs.iter().find_map(|d| word::map(&format!("{d}{n}")))) {
            d.font_data.insert(key.into(), Arc::new(FontData::from_static(b)));
            return true;
        }
        false
    };
    let base = add(&["segoeui.ttf"], "base");
    let bold = add(&["seguisb.ttf", "segoeuib.ttf"], "bold");
    let sym = add(&["seguisym.ttf"], "sym");
    // giapponese, coreano, cinese: il primo e' quello della lingua scelta (gli ideogrammi hanno forme diverse)
    let mut asia: Vec<&str> = vec![];
    if !cjk.is_empty() {
        let mut v = vec![("ja", &["YuGothM.ttc", "YuGothB.ttc", "meiryo.ttc", "msgothic.ttc"][..]), ("ko", &["malgun.ttf", "malgunbd.ttf", "gulim.ttc"][..]), ("zh-CN", &["msyh.ttc", "msyhbd.ttc", "simsun.ttc", "simsunb.ttf"][..]), ("zh-TW", &["msjh.ttc", "msjhbd.ttc", "mingliub.ttc"][..])];
        v.sort_by_key(|x| x.0 != cjk);
        for (k, f) in v { if add(f, k) { asia.push(k) } }
    }
    if let Some(b) = d.font_data.get("base").cloned() {
        for a in &asia {
            if let Some(f) = d.font_data.get_mut(*a) {
                let y = lower(&b.font, &f.font);
                Arc::make_mut(f).tweak.y_offset_factor = y;
            }
        }
    }
    let txt = word::bytes(t.font, &t.file).map(|b| d.font_data.insert("txt".into(), Arc::new(FontData::from_static(b)))).is_some();
    // il carattere della parola serve qui solo per le frasi intere: la parola da sola si disegna a parte
    let big = c.phrase && word::bytes(c.word.font, &c.word.file).map(|b| d.font_data.insert("big".into(), Arc::new(FontData::from_static(b)))).is_some();
    let fall = d.families[&FontFamily::Proportional].clone();
    let mk = |k: &str, on: bool| {
        let mut v: Vec<String> = vec![];
        if on { v.push(k.into()) }
        if base { v.push("base".into()) }
        v.extend(fall.clone());
        if sym { v.push("sym".into()) }
        v.extend(asia.iter().map(|a| a.to_string()));
        v
    };
    let (p, bb, ww, pp) = (mk("base", false), mk("bold", bold), mk("txt", txt), mk("big", big));
    d.families.insert(FontFamily::Proportional, p);
    d.families.insert(FontFamily::Name("b".into()), bb);
    d.families.insert(FontFamily::Name("t".into()), ww);
    d.families.insert(FontFamily::Name("p".into()), pp);
    ctx.set_fonts(d);
}

impl App {
    pub fn new(cc: &eframe::CreationContext, c: Arc<Core>) -> Self {
        let ctx = &cc.egui_ctx;
        let _ = c.ctx.set(ctx.clone());
        let cfg = Cfg::load();
        lang::set(&cfg.lang);
        let cjk = if lang::asian(&cfg.lang) { lang::code() } else if !cfg.asked { "ja" } else { "" };
        fonts(ctx, &cfg, cjk);
        ctx.set_theme(Theme::Dark);
        ctx.style_mut(|s| {
            let v = &mut s.visuals;
            v.panel_fill = Color32::TRANSPARENT;
            v.override_text_color = Some(Color32::WHITE);
            v.widgets.inactive.weak_bg_fill = wh(0.11);
            v.widgets.inactive.bg_fill = wh(0.14);
            v.widgets.hovered.weak_bg_fill = wh(0.2);
            v.widgets.hovered.bg_fill = wh(0.2);
            for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
                w.corner_radius = CornerRadius::same(13);
                w.bg_stroke = Stroke::NONE;
                w.expansion = 0.0;
                w.fg_stroke = Stroke::new(2.0_f32, Color32::WHITE);
            }
            v.extreme_bg_color = bl(0.3);
            v.text_cursor.stroke = Stroke::new(2.0_f32, Color32::WHITE);
            v.window_fill = Color32::from_rgb(26, 29, 40);
            v.popup_shadow = epaint::Shadow { offset: [0, 3], blur: 12, spread: 0, color: bl(0.35) };
            v.window_stroke = Stroke::new(1.0_f32, wh(0.14));
            s.spacing.item_spacing = vec2(6.0, 7.0);
            s.spacing.button_padding = vec2(13.0, 7.0);
            s.spacing.scroll = style::ScrollStyle::thin();
            s.text_styles.insert(TextStyle::Body, rg(14.0));
            s.text_styles.insert(TextStyle::Button, rg(14.0));
        });
        let im = Imgs::new(&c);
        let n = Instant::now();
        VOICE.store(cfg.voice, Relaxed);
        let (demo, cid) = (c.is_demo(), c.api.cid());
        let base = [[0.62, 0.38, 0.3], [0.3, 0.2, 0.42], [1.0, 0.84, 0.66]];
        let hub = crate::keys::Hub::new(&c, &cfg.keys, cfg.kglob);
        let mut a = App {
            sheet: (false, None), hub, looks: vec![], learn: None, ask: None, jam_help: false, jam_set: false, jam_h: 260.0, jam_kick: None, over: false, stats_was: false, find: false, trim_at: n, c, snap: cfg.clone(), page: 0, sta: Default::default(), nav_y: 0.0, auto: None, guide: false, step_at: if cfg.asked && !cid.is_empty() { guide::LINK } else { 0 }, guide_dir: 1.0, guide_h: 250.0, guide_logo: None, menu: None, menu_clip: Rect::EVERYTHING, ren: None, snd: None, paste: None, look_of: Default::default(), low: (false, None), tlang: cfg.lang.clone(), exp_at: n, modify: false, moving: false, was_home: false, sel: None, spots: HashMap::new(), spots0: HashMap::new(), mod_opt: false, mod_at: None, mid_at: Rect::NOTHING, pull: Vec2::ZERO, stuck: Vec2::ZERO, undo: vec![], redo: vec![], saved: cfg.clone(), tfont: (cfg.text.font, cfg.text.file.clone(), cfg.phrase.then(|| (cfg.word.font, cfg.word.file.clone()))), cfg, save_at: None, fx: fx::Fx::new(), im, frame: 0, dt: 0.016, busy: false, springs: HashMap::new(), last_glide: HashMap::new(),
            bg: mpsc::channel(), bg_key: String::new(), ph_key: String::new(), bg_seq: 0, blur_tex: None, posters: HashMap::new(), vid: None, vid_err: String::new(), cover_cols: base, cols: base, cjk, seen: (u64::MAX, 0, 0),
            home: true, started: false, ci: 0, scroll: [0.0; 2], shelf: Default::default(), hold: None, pace: (1.0 / 60.0, false, n, n, 6.0), view_at: n, song: (0, n), roll_at: ((0, None), 0.0), word: Default::default(), word_at: (usize::MAX, 0, n), low_of: Default::default(), q: String::new(), q_at: None, q_focus: false, filter: 0,
            last_pan: None, pan_at: n, pan_rect: Rect::NOTHING, open: false, tab: 0, sub: 0, cat: 0, pop: Pop::No, pop_from: Rect::NOTHING, pop_last: Pop::No, stage: Stage::Off, stage_at: n, edit: None, cid, room_code: String::new(), jam_far: false,
            mouse: n, mini: false, mini_opt: false, mini_ready: false, full_rect: None, full_max: false, mini_pos: None, glassw: overlay::Overlay::new(), canvas: Default::default(), hwnd: None, spin: 0.0, bare: false, qr: None, front: (String::new(), n),
        };
        if demo {
            a.start_demo();
        }
        a
    }
    pub fn start_demo(&mut self) {
        self.c.demo.store(true, Relaxed);
        let mut st = self.c.lock();
        st.pls = crate::demo::playlists();
        st.online = true;
        self.ci = 3;
    }
    pub fn scene(id: &str) -> Option<usize> {
        FXS.iter().position(|f| f.id == id)
    }
    /// Lo sfondo scelto dall'utente, con le modifiche in corso se l'editor e' aperto.
    fn media(&self) -> Option<&Media> {
        self.edit.as_ref().or_else(|| if self.cfg.bg == 2 && self.cfg.scene.is_empty() { self.cfg.media.get(self.cfg.cur) } else { None })
    }

    /* ---------------- immagini, colori, video ---------------- */
    fn prepare(&mut self, ctx: &Context, seq: u64, img: &str, aimg: &str, run: bool) {
        self.im.pump(ctx, self.frame);
        self.word.rest();
        let want = (self.cfg.text.font, self.cfg.text.file.clone(), self.cfg.phrase.then(|| (self.cfg.word.font, self.cfg.word.file.clone())));
        if self.tlang != self.cfg.lang {
            self.tlang = self.cfg.lang.clone();
            lang::set(&self.tlang);
            if lang::asian(&self.tlang) { self.cjk = lang::code() }
            fonts(ctx, &self.cfg, self.cjk);
        }
        if (self.open && self.tab == 5 || !self.cfg.asked) && self.cjk.is_empty() {
            self.cjk = "ja"; // l'elenco delle lingue ha anche nomi asiatici
            fonts(ctx, &self.cfg, self.cjk);
        }
        if want != self.tfont {
            self.tfont = want;
            fonts(ctx, &self.cfg, self.cjk);
        }
        if img != self.bg_key && !img.is_empty() {
            self.bg_key = img.into();
            let (u, tx) = (img.to_owned(), self.bg.0.clone());
            self.c.job(move |c| {
                if let Some(i) = raw_image(c, &u) {
                    let (p, k) = fx::digest(&i);
                    let _ = tx.send(Bg::Cover(seq, p, k));
                }
            });
        }
        // foto dell'artista, foto o video dell'utente
        let m = self.media().cloned();
        let (want, mine) = match (&m, self.cfg.bg) {
            (Some(m), _) => (m.path.clone(), true),
            (None, 1) => (aimg.to_owned(), false),
            _ => (String::new(), false),
        };
        if want != self.ph_key {
            let had = !self.ph_key.is_empty();
            self.ph_key = want.clone();
            self.vid = None;
            self.vid_err.clear();
            if want.is_empty() {
                if had { self.bg_key.clear() }
            } else if mine && video::is_video(std::path::Path::new(&want)) {
                let (c, m) = (self.c.clone(), m.clone().unwrap_or_default());
                match video::Player::open(std::path::Path::new(&want), 1280, 720, video::Trim { start: m.start, end: m.end, speed: m.speed }, move || c.wake()) {
                    Ok(p) => self.vid = Some((want, p)),
                    Err(e) => self.vid_err = e,
                }
            } else {
                let tx = self.bg.0.clone();
                self.c.job(move |c| {
                    let i = if mine { image::ImageReader::open(&want).ok().and_then(|r| r.with_guessed_format().ok()).and_then(|r| r.decode().ok()).map(|i| i.to_rgba8()) } else { raw_image(c, &want) };
                    let p = i.map(|i| {
                        let (w, h) = i.dimensions();
                        let k = (1920.0 / w as f32).min(1200.0 / h as f32).min(1.0);
                        let i = if k < 1.0 { image::imageops::resize(&i, ((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1), image::imageops::FilterType::Triangle) } else { i };
                        (i.width() as usize, i.height() as usize, i.into_raw())
                    });
                    let _ = tx.send(Bg::Photo(want, p));
                });
            }
        }
        if let (Some((_, p)), Some(m)) = (&self.vid, &m) {
            p.set_trim(video::Trim { start: m.start, end: m.end, speed: m.speed });
            p.pause(!run && self.edit.is_none());
            let mut f = self.fx.lock().unwrap();
            if let Some(b) = f.spare.take() {
                p.recycle(b);
            }
            if let Some(n) = p.take() {
                f.stream = Some(n);
            }
        }
        while let Ok(b) = self.bg.1.try_recv() {
            let mut f = self.fx.lock().unwrap();
            match b {
                Bg::Cover(s, p, k) if s >= self.bg_seq => {
                    self.bg_seq = s;
                    self.cover_cols = k;
                    self.blur_tex = Some(ctx.load_texture("blur", ColorImage::from_rgba_unmultiplied([p.0, p.1], &p.2), TextureOptions::LINEAR));
                    if self.ph_key.is_empty() {
                        f.new_pix = Some(p);
                        f.fade = 0.0;
                    }
                }
                Bg::Photo(k, p) if k == self.ph_key => match p {
                    Some(p) => {
                        f.new_pix = Some(p);
                        f.fade = 0.0;
                    }
                    None => self.vid_err = "Non riesco ad aprire questo file: prova con JPG, PNG, GIF o MP4".into(),
                },
                Bg::Sheet(p) => if self.sheet.0 { self.sheet.1 = Some(ctx.load_texture("anteprime", ColorImage::from_rgba_unmultiplied([p.0, p.1], &p.2), TextureOptions::LINEAR)) },
                Bg::Poster(k, p) => {
                    self.posters.insert(k, Some(ctx.load_texture("poster", ColorImage::from_rgba_unmultiplied([p.0, p.1], &p.2), TextureOptions::LINEAR)));
                }
                _ => {}
            }
        }
        if !self.vid_err.is_empty() {
            let e = std::mem::take(&mut self.vid_err);
            self.c.lock().say(e);
        }
        let goal = if self.cfg.auto { self.cover_cols } else {
            let a = self.cfg.accent.map(|v| v as f32 / 255.0);
            [a, [a[2] * 0.6 + 0.08, a[0] * 0.35 + 0.05, a[1] * 0.5 + 0.25], a.map(|v| v * 0.5 + 0.5)]
        };
        let k = 1.0 - (-self.dt * 4.0).exp();
        for i in 0..3 {
            for j in 0..3 {
                let d = goal[i][j] - self.cols[i][j];
                self.busy |= d.abs() > 0.004;
                self.cols[i][j] += d * k;
            }
        }
    }
    /// Miniatura quadrata di una foto o di un video dell'utente.
    fn poster(&mut self, path: &str) -> Option<TextureId> {
        if let Some(p) = self.posters.get(path) {
            return p.as_ref().map(|t| t.id());
        }
        self.posters.insert(path.into(), None);
        let (k, tx) = (path.to_owned(), self.bg.0.clone());
        self.c.job(move |_| {
            let p = std::path::Path::new(&k);
            let i = if video::is_video(p) { video::poster(p, 320) } else { image::ImageReader::open(p).ok().and_then(|r| r.with_guessed_format().ok()).and_then(|r| r.decode().ok()).map(|i| i.thumbnail(420, 320).to_rgba8()) };
            if let Some(i) = i {
                let (w, h) = i.dimensions();
                let (cw, ch) = if w * 9 > h * 16 { (h * 16 / 9, h) } else { (w, w * 9 / 16) };
                let i = image::imageops::crop_imm(&i, (w - cw) / 2, (h - ch) / 2, cw.max(1), ch.max(1)).to_image();
                let _ = tx.send(Bg::Poster(k, (i.width() as usize, i.height() as usize, i.into_raw())));
            }
        });
        None
    }
}

impl eframe::App for App {
    /// La tavola dei caratteri di egui e' larga quanto la scheda video permette (16384 punti): 2048 bastano e pesa un ottavo.
    fn raw_input_hook(&mut self, _: &Context, i: &mut RawInput) {
        i.max_texture_side = Some(2048);
        #[cfg(feature = "test")]
        shots::feed(i);
    }
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        [0.0; 4]
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.glassw.leave();
        self.cfg.save();
        self.c.listen_end();
        let st = self.c.lock();
        if let Some(j) = &st.jam {
            j.stop.store(true, Relaxed);
        }
        if let Some(r) = &st.room {
            r.leave();
        }
    }
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        if self.hwnd.is_none() {
            self.hwnd = overlay::hwnd(frame);
        }
        #[cfg(feature = "test")]
        let t00 = Instant::now();
        self.canvas.begin(ctx, &self.glassw);
        if self.frame == 2 && std::env::args().any(|a| a == "--avvio") { ctx.send_viewport_cmd(ViewportCommand::Minimized(true)) }
        self.frame += 1;
        self.busy = false;
        self.keep_place(ctx);
        #[cfg(feature = "test")]
        self.shots(ctx);
        self.rhythm(ctx.input(|i| i.unstable_dt));
        let (tr, playing, pos, vol, seq, aimg, started, logged) = {
            let s = self.c.lock();
            (s.tr.clone(), s.playing, s.now(), s.vol, s.seq, s.artist_img.clone(), s.started, s.logged)
        };
        if started && !self.started {
            self.home = false;
        }
        self.started = started;
        if self.song.0 != seq {
            self.song = (seq, Instant::now());
            self.word_at.0 = usize::MAX;
            self.springs.remove(&Id::new("roll"));
        }
        self.scripts(ctx, seq);
        let focus = ctx.input(|i| i.focused);
        self.hub.focus(focus);
        let min = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        let anim = playing || !self.cfg.stop_pause || tr.title.is_empty();
        // in secondo piano si risparmia, ma non mentre ci passi sopra col mouse
        let over = self.mouse.elapsed().as_secs_f32() < 2.5 && ctx.input(|i| i.pointer.has_pointer());
        let lazy = !focus && !over && self.cfg.save_bg && self.stage == Stage::Off;
        // all'avvio lo sfondo e' la copertina della playlist davanti
        let front = if tr.img.is_empty() && self.home { self.c.lock().pls.get(self.ci).map(|p| p.img.clone()).unwrap_or_default() } else { String::new() };
        if front != self.front.0 { self.front = (front, Instant::now()) }
        let (seq, img) = if self.front.0.is_empty() { (seq, tr.img.clone()) } else if self.front.1.elapsed().as_millis() > 220 { (seq, self.front.0.clone()) } else { ctx.request_repaint_after(Duration::from_millis(240)); (seq, self.bg_key.clone()) };
        self.prepare(ctx, seq, &img, &aimg, anim && !min && !self.mini && !lazy);
        self.c.need_artist.store(self.cfg.bg == 1 && self.cfg.scene.is_empty(), Relaxed);
        if ctx.input(|i| i.pointer.delta() != Vec2::ZERO || i.pointer.any_down() || i.events.iter().any(|e| matches!(e, Event::Key { .. } | Event::MouseWheel { .. }))) {
            self.mouse = Instant::now();
        }
        let ready = logged || self.c.is_demo();
        self.keys(ctx, ready && !self.guide);
        if playing {
            self.spin += self.dt * 0.9;
        }
        // file trascinati sulla finestra
        let drop: Vec<String> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.as_ref()).map(|p| p.to_string_lossy().into_owned()).collect());
        if let Some(f) = drop.into_iter().next() {
            self.add_media(f);
        }
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            if self.mini {
                self.mini_ui(ui, &tr, playing, pos, vol);
            } else {
                self.full_ui(ui, &tr, playing, pos, vol, anim, ready);
            }
        });
        self.paste_look(ctx);
        self.playlist_look();
        self.battery(anim);
        self.history(ctx);
        if self.cfg != self.saved {
            self.saved = self.cfg.clone();
            self.save_at = Some(Instant::now() + Duration::from_millis(700));
        }
        if self.save_at.is_some_and(|t| t < Instant::now()) {
            self.save_at = None;
            self.cfg.save();
        }
        self.canvas.end(ctx, &self.glassw);
        // ogni tanto, e quando l'app va da parte, restituisce a Windows la memoria che non usa piu'
        if self.trim_at.elapsed().as_secs() > if min || self.mini { 20 } else { 45 } { self.trim_at = Instant::now(); crate::pc::trim(min) }
        // quanto spesso ridisegnare: il meno possibile
        let wait = if min { 2000 } else if self.busy { 0 } else if self.mini {
            if !playing { 1000 } else if matches!(self.cfg.mshape, 3 | 4) { 33 } else if self.cfg.meq { 66 } else { 500 }
        } else if anim && lazy { 100 } else if anim { if self.cfg.fps60 && !self.low.0 { 0 } else { 33 } } else { 1000 };
        self.pace.1 = wait == 0;
        #[cfg(feature = "test")]
        if std::env::var_os("SCENA_RITMO").is_some() {
            static T: std::sync::Mutex<(f32, f32)> = std::sync::Mutex::new((0.0, 0.0));
            let mut t = T.lock().unwrap();
            let ms = t00.elapsed().as_secs_f32() * 1000.0;
            *t = (t.0 + ms, t.1.max(ms));
            if self.frame % 60 == 0 { let f = self.fx.lock().unwrap(); eprintln!("calcolo {:.2} ms (max {:.2}), ritmo {:.1} ms, sfondo {:.1} ms, gradino {}, molle {}", t.0 / 60.0, t.1, self.pace.0 * 1000.0, f.cost, f.step_down, self.springs.len()); *t = (0.0, 0.0); }
        }
        ctx.request_repaint_after(Duration::from_millis(wait));
    }
}
impl App {
    /// Il codice incollato entra tra i tuoi stili e si vede subito.
    fn paste_look(&mut self, ctx: &Context) {
        let Some(t) = self.paste else { return };
        let got = ctx.input(|i| i.events.iter().find_map(|e| if let Event::Paste(t) = e { Some(t.clone()) } else { None }));
        if got.is_none() && t.elapsed().as_millis() < 900 { self.busy = true; return }
        self.paste = None;
        match got.as_deref().and_then(Cfg::decode) {
            Some((n, j)) => {
                self.cfg.wear(&j);
                let n = if self.cfg.mine.iter().any(|m| m.0 == n) { (2..).map(|k| format!("{n} {k}")).find(|x| !self.cfg.mine.iter().any(|m| m.0 == *x)).unwrap_or(n) } else { n };
                self.c.lock().say(lang::f("Stile aggiunto: {}", &[&n]));
                self.cfg.mine.push((n, j));
            }
            None => self.c.lock().say("Negli appunti non c'è un codice di Nexsfly: copialo e riprova"),
        }
    }
    /// Quando parte una playlist con un suo stile lo mette; quando finisce rimette quello di prima. I ritocchi fatti nel frattempo restano alla playlist.
    fn playlist_look(&mut self) {
        if self.modify || self.edit.is_some() || (self.cfg.pst.is_empty() && self.cfg.pon.is_empty()) { return }
        let src = { let s = self.c.lock(); if s.ctx_new.is_some() && !s.playing { return } s.ctx.clone() };
        if src.is_empty() { return }
        let want = if self.cfg.pst.contains_key(&src) { src } else { String::new() };
        if want == self.cfg.pon { return }
        let look = self.cfg.look();
        if self.cfg.pon.is_empty() { self.cfg.base = look } else if let Some(v) = self.cfg.pst.get_mut(&self.cfg.pon) { *v = look }
        let j = if want.is_empty() { std::mem::take(&mut self.cfg.base) } else { self.cfg.pst[&want].clone() };
        self.cfg.wear(&j);
        self.cfg.pon = want;
        self.word_at.0 = usize::MAX;
    }
    fn battery(&mut self, _anim: bool) {
        if self.low.1.is_some_and(|t| t.elapsed().as_secs() < 5) { return }
        let first = self.low.1.is_none();
        self.low.1 = Some(Instant::now());
        let on = self.cfg.batt && crate::pc::on_battery();
        if on != self.low.0 {
            self.low.0 = on;
            if on && !first { self.c.lock().say("A batteria: sfondo ed effetti più leggeri") }
        }
    }
    /// Giapponese, cinese, coreano: i caratteri si caricano appena servono, guardando testo, coda, playlist e ricerca e non solo il titolo.
    fn scripts(&mut self, ctx: &Context, seq: u64) {
        let new = {
            let s = self.c.lock();
            let n = s.lyr.as_ref().map_or(0, |l| Arc::as_ptr(l) as usize) ^ s.plain.len();
            let m = s.queue.first().map_or(0, |q| q.title.len()) + s.queue.len() * 31 + s.pls.len() * 977 + s.panel.as_ref().map_or(0, |p| p.tracks.len() * 7919 + p.cards.len() * 104729 + p.query.len()) + s.explore.len() * 15485863;
            if self.seen == (seq, n, m) { return }
            self.seen = (seq, n, m);
            // il testo della canzone decide la lingua, il resto solo se serve
            let t = s.lyr.iter().flat_map(|l| l.iter().map(|l| &l.x)).chain(&s.plain).chain([&s.tr.title, &s.tr.artist]);
            let song = t.fold(None, |a: Option<&str>, x| match (a, asian(x)) { (Some("ja" | "ko"), _) => a, (_, Some(b)) => Some(b), _ => a });
            let rest = || s.queue.iter().chain(s.panel.iter().flat_map(|p| &p.tracks)).flat_map(|t| [&t.title, &t.artist, &t.album]).chain(s.pls.iter().chain(s.panel.iter().flat_map(|p| p.cards.iter().chain(&p.head))).chain(s.explore.iter().flat_map(|e| &e.cards)).flat_map(|p| [&p.name, &p.sub])).find_map(|x| asian(x));
            match song { Some(l) => l, None if self.cjk.is_empty() => rest().unwrap_or(""), _ => "" }
        };
        if !new.is_empty() && new != self.cjk {
            self.cjk = new;
            fonts(ctx, &self.cfg, new);
        }
    }
    /// Tempo passato dall'ultimo fotogramma, ripulito dai sobbalzi, e finezza dello sfondo regolata su quanto regge la scheda video.
    fn rhythm(&mut self, raw: f32) {
        let m = self.pace.0;
        if !self.pace.1 {
            // si riparte da fermi: il tempo passato a non fare niente non conta
            self.dt = m.min(1.0 / 60.0);
            self.pace.2 = Instant::now();
            self.pace.3 = Instant::now();
            return;
        }
        let raw = raw.clamp(0.001, 0.1);
        self.pace.0 = m + (raw.min(m * 2.5) - m) * 0.08;
        // lo schermo mostra i fotogrammi a ritmo fisso: meglio la media che il valore ballerino
        self.dt = if (raw - m).abs() < m * 0.45 { self.pace.0 } else { raw.min(0.05) };
        let (slow, now) = (self.pace.0 > 0.0188, Instant::now());
        if slow { self.pace.3 = now } else { self.pace.2 = now }
        let mut f = self.fx.lock().unwrap();
        if !f.live() { f.step_down = 0; return }
        if slow && self.pace.2.elapsed().as_secs_f32() > 0.6 && f.step_down + 1 < fx::STEPS.len() && (f.cost == 0.0 || f.cost > 3.5) {
            f.step_down += 1;
            (self.pace.2, self.pace.3) = (now, now);
            self.pace.4 = (self.pace.4 * 1.5).min(120.0);
        } else if !slow && f.step_down > 0 && self.pace.3.elapsed().as_secs_f32() > self.pace.4 {
            // si torna piu' fini solo se la scheda video ha margine
            let k = fx::STEPS[f.step_down - 1] / fx::STEPS[f.step_down];
            if f.cost > 0.0 && f.cost * k * k < 6.0 { f.step_down -= 1; }
            self.pace.3 = now;
        }
    }
    fn keys(&mut self, ctx: &Context, ready: bool) {
        if self.cfg.keys != self.saved.keys || self.cfg.kglob != self.saved.kglob { self.hub.update(&self.cfg.keys, self.cfg.kglob) }
        while let Some(a) = self.hub.take() { if ready { self.act(ctx, a) } }
        let seen: Vec<(Option<Key>, String)> = ctx.input(|i| i.events.iter().filter_map(|e| match e {
            Event::Key { key, pressed: true, repeat, modifiers, .. } if !*repeat || matches!(key, Key::ArrowUp | Key::ArrowDown) => Some((Some(*key), crate::keys::name(*key, *modifiers))),
            Event::PointerButton { button: PointerButton::Extra1, pressed: true, .. } => Some((None, "Mouse4".into())),
            Event::PointerButton { button: PointerButton::Extra2, pressed: true, .. } => Some((None, "Mouse5".into())),
            _ => None,
        }).collect());
        // sto aspettando un tasto da assegnare: va li' e da nessun'altra parte
        if let Some((act, _)) = self.learn {
            let got = self.hub.got().or_else(|| seen.first().map(|k| (0, if k.0 == Some(Key::Escape) { String::new() } else { k.1.clone() })));
            if let Some((d, k)) = got {
                self.learn = None;
                self.hub.learn(false);
                // un tasto di controller finisce sempre nella colonna dei dispositivi, e viceversa
                if !k.is_empty() { if let Some(o) = crate::keys::set(&mut self.cfg.keys, act, d, &k) { self.c.lock().say(lang::f("Prima era di: {}", &[lang::t(o)])) } }
            }
            return;
        }
        if ctx.wants_keyboard_input() || !ready { return }
        for (_, k) in &seen { if let Some(a) = crate::keys::find(&self.cfg.keys, 0, k) { self.act(ctx, a) } }
        let k = |k| ctx.input(|i| i.key_pressed(k) && !i.modifiers.any());
        if k(Key::F11) { self.act(ctx, "full") }
        if self.ren.is_some() { return } // Esc qui annulla solo il nome nuovo
        if self.menu.is_some() { return }
        if k(Key::Escape) {
            if self.ask.take().is_some() {}
            else if self.pop != Pop::No { self.pop = Pop::No }
            else if self.open { self.open = false }
            else if self.modify { if self.sel.take().is_none() { self.end_modify() } }
            else if self.edit.is_some() { self.edit = None }
            else if self.c.lock().panel.take().is_some() {}
            else if self.stage != Stage::Off { self.set_stage(ctx, Stage::Off) }
            else if self.home && self.page == 2 { self.sta.list = None }
        }
    }
    /// Fa un'azione, da qualunque tasto o dispositivo arrivi.
    pub fn act(&mut self, ctx: &Context, a: &str) {
        if crate::keys::core_act(&self.c, a, None) { return }
        match a {
            "mini" => if self.edit.is_none() { self.go_mini(ctx, !self.mini) },
            "full" => if !self.mini { let s = if self.stage == Stage::Off { Stage::All } else { Stage::Off }; self.set_stage(ctx, s) },
            "hide" => self.bare ^= true,
            "edit" => if !self.mini && self.edit.is_none() { if self.modify { self.end_modify() } else { self.start_modify() } },
            "rnd" => self.surprise(),
            "home" => if !self.mini { self.home ^= true; self.c.lock().panel = None },
            "quit" => self.c.quit(),
            "find" => if !self.mini { self.find = true },
            "v1" | "v2" | "v3" => { let n = a.as_bytes()[1] - b'1'; if self.cfg.view != n { self.cfg.view = n; self.view_at = Instant::now() } self.home = self.home && !self.started }
            _ => {}
        }
    }
    /// Suggerimento col tasto assegnato adesso: "Mini player (M)".
    pub fn tip(&self, t: &str, act: &str) -> String {
        let k = crate::keys::of(&self.cfg.keys, act, 0);
        if k.is_empty() { lang::t(t).to_owned() } else { format!("{} ({})", lang::t(t), crate::keys::show(k)) }
    }
    pub fn set_stage(&mut self, ctx: &Context, s: Stage) {
        if (s == Stage::Off) != (self.stage == Stage::Off) {
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(s != Stage::Off));
        }
        if s != self.stage { self.stage_at = Instant::now(); self.view_at = Instant::now(); self.word_at.0 = usize::MAX; self.springs.remove(&Id::new("roll")); }
        self.stage = s;
        self.pop = Pop::No;
        self.open = false;
        self.c.lock().panel = None;
        if s != Stage::Off && s != Stage::All { self.home = false }
    }
    pub fn surprise(&mut self) {
        let r = |n: usize| rnd() as usize % n;
        let sc = r(4) < 3;
        let pick = |o: bool| { let v: Vec<_> = FXS.iter().filter(|f| f.over == o).collect(); v[r(v.len())].id.to_string() };
        let f = r(word::FONTS.len()) as u8;
        let t = Cfg {
            scene: if sc { pick(false) } else { String::new() }, over: if !sc || r(3) == 0 { pick(true) } else { String::new() },
            word: Txt { font: f, fx: r(9) as u8, al: 1, ..Default::default() }, text: Txt { font: f, glow: 0.0, fx: r(3) as u8, ..Default::default() },
            round: [4.0, 12.0, 20.0, 30.0][r(4)], ctilt: [0.0, 20.0, 34.0, 50.0][r(4)], dark: if sc { 0.12 } else { 0.3 }, ..Default::default()
        };
        self.cfg.theme(t);
    }

    #[allow(clippy::too_many_arguments)]
    fn full_ui(&mut self, ui: &mut Ui, tr: &Track, playing: bool, pos: f64, vol: f32, anim: bool, ready: bool) {
        let w = ui.max_rect();
        if self.modify { self.spots.clear() }
        if ui.input(|i| i.pointer.primary_pressed()) { self.over = self.menu.is_some() || self.ask.is_some() || self.pop != Pop::No || Popup::is_any_open(ui.ctx()) }
        // statistiche: ogni volta che ci rientri ripartono da capo
        let here = self.home && self.page == 2 && self.stage != Stage::Back;
        if here && !self.stats_was { self.stats_fresh() }
        self.stats_was = here;
        let pan = self.c.lock().panel.as_ref().map(|p| (p.query.clone(), p.head.as_ref().map(|h| h.uri.clone())));
        let ctx = ui.ctx().clone();
        let p = ui.painter().clone();
        let solo = !matches!(self.stage, Stage::Off | Stage::All);
        let text_on = (!self.home) && ready && self.edit.is_none() && (self.stage == Stage::Text || (!solo && self.cfg.view == 2));
        let flat = self.sp("flat", if self.cfg.spot && text_on { 1.0 } else { 0.0 }, 8.0);
        let m = self.media().cloned();
        // copertina chiara: piu' velo, cosi' il bianco delle scritte si legge sempre
        let lum = self.cover_cols.iter().map(|c| c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11).sum::<f32>() / 3.0;
        // nella home niente animazioni ne' effetti: solo lo sfondo, tranquillo
        let calm = if self.cfg.ohome || self.edit.is_some() { 0.0 } else { 1.0 - self.sp_now("mix") };
        let plain = Self::scene(&self.cfg.scene).is_none() && m.is_none();
        let light = ((lum - 0.42) * 1.5).clamp(0.0, 0.55) * if plain { 1.0 } else { calm };
        let light = self.sp("velo", light, 4.0);
        let d = (self.cfg.dark + light + 0.25 * self.sp_now("esplora") * (1.0 - self.sp_now("mix"))) * (1.0 - flat);
        let sk = if solo { 0.4 } else { 1.0 };
        let dark = if self.edit.is_some() { [0.0; 3] } else { [d * 0.6, (0.16 + d * 0.3) * sk, (0.26 + d * 0.4) * sk].map(|v| v.min(1.0)) };
        {
            let mut f = self.fx.lock().unwrap();
            f.back = match (&m, self.edit.is_some(), Self::scene(&self.cfg.scene)) {
                (_, false, Some(k)) => Back::Scene(k),
                (Some(_), _, _) => Back::Video,
                _ if self.cfg.bg == 1 && !self.ph_key.is_empty() => Back::Photo,
                _ => Back::Cover,
            };
            f.look = m.as_ref().map(|m| m.look()).unwrap_or_default();
            f.over = if self.edit.is_some() { None } else { Self::scene(&self.cfg.over) };
            f.dens = self.cfg.dens;
            f.odens = self.cfg.odens;
            f.calm = calm;
            f.dark = dark;
            self.busy |= std::mem::take(&mut f.wait) || f.moving();
            f.quality = if m.is_some() || self.cfg.bg == 1 { 1.0 } else if self.low.0 { self.cfg.quality.min(0.45) } else { self.cfg.quality };
            f.cols = self.cols;
            f.flat = flat;
            f.blur = 0.2 + self.cfg.blur * 1.6;
            if anim { f.t = (f.t + self.dt * self.cfg.speed) % 5000.0; f.ot = (f.ot + self.dt * self.cfg.ospeed) % 5000.0 }
            f.step(self.dt);
            if f.fade < 1.0 { f.fade = (f.fade + self.dt * 1.1).min(1.0); self.busy = true }
        }
        p.rect_filled(w, 0.0, Color32::from_rgb(12, 14, 20));
        p.add(fx::full(&self.fx, w));
        if self.edit.is_some() {
            return self.editor_ui(ui, w);
        }
        if !self.cfg.asked {
            return self.lang_ui(ui, w);
        }
        if !ready && self.stage != Stage::Off { self.set_stage(&ui.ctx().clone(), Stage::Off) }
        if !ready || self.guide {
            return self.guide_ui(ui, w, ready);
        }
        let idle = self.mouse.elapsed().as_secs_f32();
        let hide = !self.modify && (self.cfg.hide || self.stage != Stage::Off) && idle > 3.0 && !self.open && self.pop == Pop::No && !self.q_focus && self.menu.is_none() && self.ask.is_none();
        if hide && ui.rect_contains_pointer(w) { ctx.set_cursor_icon(CursorIcon::None) }
        if (self.cfg.hide || self.stage != Stage::Off) && !hide { ctx.request_repaint_after(Duration::from_millis(300)) }
        if solo {
            self.stage_ui(ui, w, tr, pos, playing, vol, hide);
            if self.modify { self.modify_ui(ui, w) }
            self.ask_ui(ui, w);
            self.toast(&p, w);
            return;
        }
        let show = self.sp("show", if hide || self.bare { 0.0 } else { 1.0 }, 12.0) * if self.sta.photo() { 0.0 } else { 1.0 };
        let mix = self.sp("mix", if self.home { 0.0 } else { 1.0 }, HERO);
        // colonne: playlist, centro, coda
        let sides = self.side_rects(w, mix * if self.cfg.hide || self.stage != Stage::Off { 1.0 } else { show });
        // una colonna spostata lontano dal suo bordo non stringe piu' il centro
        // vale per tutte e due, da qualunque lato le abbia messe, anche una sopra l'altra
        let (mut l, mut rr) = (w.left(), w.right());
        for r in [sides.0, sides.1].into_iter().flatten().filter(|r| r.height() > w.height() * 0.24) {
            if r.right() < w.center().x - 120.0 { l = l.max(r.right()) } else if r.left() > w.center().x + 120.0 { rr = rr.min(r.left()) }
        }
        let mid = Rect::from_min_max(pos2(l, w.top()), pos2(rr, w.bottom()));
        let block = self.c.lock().panel.is_some() || self.open || self.pop != Pop::No || self.modify;
        if mix < 0.995 && !self.bare {
            let (x, y) = (self.sp("esplora", if self.page == 1 { 1.0 } else { 0.0 }, 15.0), self.sp("statpag", if self.page == 2 { 1.0 } else { 0.0 }, 15.0));
            let out = (1.0 - mix * 1.8).clamp(0.0, 1.0);
            if x.max(y) < 0.98 { ui.scope(|ui| { ui.set_opacity(1.0 - x.max(y)); self.carousel(ui, w, mix, block || self.page != 0) }); }
            if x > 0.02 { self.explore_ui(ui, w, x * out, block || self.page != 1 || !self.home) }
            if y > 0.02 { self.stats_ui(ui, w, y * out, block || self.page != 2 || !self.home) }
        }
        if mix > 0.005 {
            self.center_ui(ui, w, mid, mix, tr, pos, playing, block);
            if !self.bare {
                self.sides_ui(ui, w, sides, mix, block, playing);
            }
        }
        if show > 0.02 {
            ui.scope(|ui| {
                ui.set_opacity(show);
                self.dock(ui, w, tr, playing, pos, vol, show);
            });
        }
        self.panel_ui(ui, mid);
        if show > 0.02 {
            ui.scope(|ui| {
                ui.set_opacity(show);
                self.top(ui, w, mid, show);
            });
        }
        // un clic fuori dal bordo chiude la ricerca, tranne sul suo campo
        if pan.is_some() && !self.open && !self.q_focus && self.sp_now("pannello") > 0.9 && self.out_click(ui, self.pan_rect) {
            let mut st = self.c.lock();
            if st.panel.as_ref().map(|p| (p.query.clone(), p.head.as_ref().map(|h| h.uri.clone()))) == pan { st.panel = None }
        }
        self.pop_ui(ui, w);
        if self.modify { self.modify_ui(ui, w) }
        self.drawer_ui(ui, w);
        self.menu_ui(ui, w);
        self.ask_ui(ui, w);
        self.toast(&p, mid);
    }
    /// Clic (non trascinamento) fuori da `r`, senza niente davanti. Si guarda al rilascio: cosi' il pulsante che apre chiude anche.
    fn out_click(&self, ui: &Ui, r: Rect) -> bool {
        !self.over && ui.input(|i| i.pointer.primary_clicked() && i.pointer.interact_pos().is_some_and(|q| !r.contains(q)))
    }
    fn toast(&mut self, p: &Painter, w: Rect) {
        let st = self.c.lock();
        let left = st.toast.1.saturating_duration_since(Instant::now()).as_secs_f32();
        let msg = if left > 0.0 { st.toast.0.clone() } else if !st.online && !self.c.is_demo() && st.tr.title.is_empty() { lang::t("Apri Spotifast: la musica esce da lì").into() } else { String::new() };
        drop(st);
        let k = self.sp("toast", if msg.is_empty() || left < 0.3 && left > 0.0 { 0.0 } else { 1.0 }, 17.0);
        if left > 0.0 { self.busy |= left < 0.5 }
        if !msg.is_empty() && k > 0.02 {
            let g = lay(p, &msg, b(14.0), wh(k), w.width() - 60.0);
            let r = Rect::from_center_size(pos2(w.center().x, w.bottom() - 173.0 + 12.0 * (1.0 - k)), (g.size() + vec2(36.0, 22.0)) * (0.95 + 0.05 * k));
            self.glass(p, r, 22.0, k, 0.35);
            p.galley(r.center() - g.size() / 2.0, g, Color32::WHITE);
        }
    }

    /// Primo avvio: la lingua, ognuna scritta nella sua.
    fn lang_ui(&mut self, ui: &mut Ui, w: Rect) {
        let k = self.sp_from("linguaui", 0.0, 1.0, SOFT);
        let r = Rect::from_center_size(w.center() + vec2(0.0, 14.0 * (1.0 - k)), vec2(700.0, (w.height() - 90.0).min(600.0)));
        let p = ui.painter().clone();
        self.glass(&p, r, 32.0, k, 0.34);
        icon(&p, I::Globe, pos2(r.center().x, r.top() + 46.0), 32.0, wh(k));
        mid(&p, pos2(r.center().x, r.top() + 84.0), "Language", b(25.0), wh(k), 400.0);
        let cur = if self.cfg.lang.is_empty() { lang::guess() } else { self.cfg.lang.clone() };
        let mut all: Vec<(&str, &str)> = std::iter::once(("it", "Italiano")).chain(lang::LANGS.iter().map(|l| (l.0, l.1))).collect();
        all.sort_by_key(|l| (l.0 != cur, l.0 != "en"));
        let hot = self.hot();
        let mut u = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(r.min + vec2(26.0, 112.0), r.max - vec2(20.0, 20.0))).id_salt("linguasc"));
        u.set_opacity(k);
        u.spacing_mut().item_spacing = Vec2::ZERO;
        let mut go = None;
        let mut hr = None;
        ScrollArea::vertical().auto_shrink(false).show(&mut u, |ui| {
            let cw = (ui.available_width() - 8.0) / 3.0;
            for (ri, row) in all.chunks(3).enumerate() {
                let (q, _) = ui.allocate_exact_size(vec2(cw * 3.0, 48.0), Sense::hover());
                for (i, (c, n)) in row.iter().enumerate() {
                    let e = self.sp_from(("lin", ri.min(9)), 0.0, if k > 0.1 + 0.07 * ri.min(9) as f32 { 1.0 } else { 0.0 }, 15.0);
                    let b0 = Rect::from_min_size(q.min + vec2(i as f32 * cw, 8.0 * (1.0 - e)), vec2(cw - 7.0, 42.0));
                    let rs = ui.interact(b0, Id::new(("lin", c)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                    let on = *c == cur;
                    if rs.hovered() && !on { hr = Some(b0) }
                    let p = ui.painter();
                    p.rect_filled(b0, 21.0, if on { hot } else { wh(0.08 * e) });
                    mid(p, b0.center(), n, if on { b(14.5) } else { rg(14.5) }, if on { INK } else { wh(e) }, cw - 26.0);
                    if rs.clicked() { go = Some(c.to_string()) }
                }
            }
            let p = ui.painter().clone();
            self.glide(&p, "glin", hr, 21.0, k);
        });
        if let Some(c) = go { self.cfg.lang = c; self.cfg.asked = true }
    }
}
