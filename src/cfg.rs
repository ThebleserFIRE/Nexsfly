//! Impostazioni salvate e temi pronti.
use serde::{Deserialize, Serialize};
pub fn dir() -> std::path::PathBuf {
    let d = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME")).map(std::path::PathBuf::from).unwrap_or_default().join("Nexsfly");
    // chi usava il vecchio nome ritrova accesso e stile
    for old in ["SpotifyFix", "Scena"].map(|n| d.with_file_name(n)) {
        if !d.exists() && old.exists() {
            let _ = std::fs::rename(&old, &d);
        }
    }
    let _ = std::fs::create_dir_all(&d);
    d
}
/// Aspetto di parola e testo, ognuno col suo.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Txt {
    pub font: u8,
    pub file: String,
    pub size: f32,
    pub col: u8, // 0 bianco, 1 dalla copertina, 2 mio
    pub rgb: [u8; 3],
    pub upper: bool,
    pub glow: f32,
    pub fx: u8,
    pub center: bool, // versioni vecchie
    pub al: u8, // 0 sinistra, 1 centro, 2 destra
    pub reach: f32, // quante righe si vedono prima di sfumare
    pub dim: f32,
}
impl Default for Txt {
    fn default() -> Self {
        Self { font: 0, file: String::new(), size: 1.0, col: 0, rgb: [255, 210, 120], upper: false, glow: 0.35, fx: 0, center: false, al: 0, reach: 1.0, dim: 0.5 }
    }
}
/// Foto, GIF o video dell'utente con le sue modifiche.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Media {
    pub path: String,
    pub start: f32,
    pub end: f32,
    pub speed: f32,
    pub zoom: f32,
    pub x: f32,
    pub y: f32,
    pub flip: bool,
    pub bright: f32,
    pub contrast: f32,
    pub sat: f32,
    pub blur: f32,
    pub tint: f32,
    pub vign: f32,
}
impl Default for Media {
    fn default() -> Self {
        Self { path: String::new(), start: 0.0, end: 0.0, speed: 1.0, zoom: 1.0, x: 0.0, y: 0.0, flip: false, bright: 1.0, contrast: 1.0, sat: 1.0, blur: 0.0, tint: 0.0, vign: 0.15 }
    }
}
impl Media {
    pub fn name(&self) -> String {
        std::path::Path::new(&self.path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    }
    pub fn look(&self) -> crate::fx::Look {
        crate::fx::Look { zoom: self.zoom, x: self.x, y: self.y, flip: self.flip, bright: self.bright, contrast: self.contrast, sat: self.sat, blur: self.blur, tint: self.tint, vign: self.vign }
    }
}
/// Spostamento e misura di un pezzo della schermata, in frazioni della finestra.
#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct El {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub off: bool,
}
pub const ELS: usize = 19;
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Cfg {
    /// cosa possono fare gli altri nelle mie stanze
    pub perm: crate::room::Perm,
    pub scene: String,
    pub over: String,
    pub speed: f32,
    pub dens: f32,
    pub ospeed: f32,
    pub odens: f32,
    pub ohome: bool, // animazioni ed effetti anche nella home
    pub dark: f32,
    pub bg: u8, // 0 copertina, 1 artista, 2 foto o video mio
    pub media: Vec<Media>,
    pub cur: usize,
    pub photo: String, // versioni vecchie
    pub auto: bool,
    pub accent: [u8; 3],
    pub view: u8,  // 0 al centro, 1 parola, 2 testo
    pub what: u8,  // al centro: 0 copertina, 1 vinile, 2 CD, 3 storia, 4 anello, 5 niente
    pub csize: f32,
    pub word: Txt,
    pub text: Txt,
    pub spot: bool, // testo come su Spotify
    pub queue: bool,
    pub lists: bool,
    pub swap: bool,
    pub lstyle: u8, // 0 vetro, 1 inclinate, 2 senza sfondo
    pub lw: [f32; 2],
    pub ls: [f32; 2],
    pub tilt: f32,
    pub ctilt: f32,
    pub round: f32,
    pub clear: f32, // trasparenza del vetro
    pub blur: f32,
    pub hide: bool,
    pub fps60: bool,
    pub quality: f32,
    pub stop_pause: bool,
    pub save_bg: bool,
    pub calm: bool,
    pub shift: i32,
    pub ssize: f32,
    pub sbg: bool,
    pub fav: Vec<String>,
    pub recent: Vec<String>,
    pub mshape: u8, // 0 barra, 1 scheda, 2 quadrato, 3 vinile, 4 disco, 5 pillola
    pub msize: u8,
    pub mbg: u8, // 0 copertina, 1 colori, 2 scuro, 3 mio, 4 trasparente
    pub mcol: [u8; 3],
    pub mround: f32, // 0..1, 1 = tondo perfetto
    pub martist: bool,
    pub mprog: bool,
    pub meq: bool,
    pub voice: bool,
    pub name: String,
    pub els: Vec<El>,
    pub dockl: u8, // 0 comandi al centro come Spotify, 1 compatta
    pub dmodes: bool,
    pub dglass: bool,
    pub keys: std::collections::BTreeMap<String, [String; 2]>, // solo i tasti cambiati: [tastiera, dispositivo]
    pub kglob: bool, // anche con l'app in sottofondo
    pub asked: bool, // lingua gia' scelta al primo avvio
    pub toured: bool, // guida gia' vista fino in fondo
    pub lang: String, // vuota = come Windows
    pub skip: bool, // in Parola salta cori ed effetti tra parentesi
    pub dtime: bool,
    pub mine: Vec<(String, String)>,
    #[serde(deserialize_with = "latin_only")]
    pub tr: u8, // sotto al testo: 0 niente, 2 lettere latine
    pub trs: f32, // grandezza rispetto alla riga
    pub phrase: bool, // in Parola: falso una parola alla volta, vero una frase alla volta
    pub batt: bool, // piu' leggera senza caricatore
    pub pst: std::collections::BTreeMap<String, String>, // stile di una playlist: fonte, stile
    pub pon: String, // playlist di cui si vede lo stile adesso
    pub base: String, // lo stile da rimettere quando finisce
}
/// Fino alla 3.4 c'era anche la traduzione (1 da sola, 3 insieme alle lettere latine): resta solo la parte delle lettere.
fn latin_only<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u8, D::Error> { Ok(u8::deserialize(d)? & 2) }
impl Default for Cfg {
    fn default() -> Self {
        Self {
            perm: Default::default(), scene: String::new(), over: String::new(), speed: 1.0, dens: 0.6, ospeed: 1.0, odens: 0.6, ohome: false, dark: 0.3, bg: 0, media: vec![], cur: 0, photo: String::new(), auto: true, accent: [255, 122, 60],
            view: 0, what: 0, csize: 1.0, word: Txt { al: 1, ..Default::default() }, text: Txt { glow: 0.0, ..Default::default() }, spot: false,
            queue: true, lists: true, swap: false, lstyle: 1, lw: [280.0, 280.0], ls: [1.0, 1.0], tilt: 20.0, ctilt: 34.0, round: 20.0, clear: 0.7, blur: 0.6,
            hide: false, fps60: true, quality: 0.7, stop_pause: true, save_bg: true, calm: false, shift: 0, ssize: 1.0, sbg: true, fav: vec![], recent: vec![],
            mshape: 0, msize: 0, mbg: 0, mcol: [27, 32, 54], mround: 0.45, martist: true, mprog: true, meq: true, voice: true, name: String::new(), els: vec![El::default(); ELS], dockl: 0, dmodes: true, dglass: true, keys: Default::default(), kglob: false, lang: String::new(), toured: false, asked: false, skip: true, dtime: true, mine: vec![], tr: 0, trs: 0.62, phrase: false, batt: true, pst: Default::default(), pon: String::new(), base: String::new(),
        }
    }
}
impl Cfg {
    pub fn load() -> Self {
        let p = dir().join("stile.json");
        let mut c: Self = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice(&b).inspect_err(|_| {
            // rovinato: se ne tiene una copia, prima che il prossimo salvataggio lo copra
            let _ = std::fs::copy(&p, dir().join("stile.bak"));
        }).ok()).unwrap_or_default();
        if !c.photo.is_empty() {
            let path = std::mem::take(&mut c.photo);
            c.media.push(Media { path, ..Default::default() });
        }
        if c.mround > 1.0 {
            c.mround = 0.45; // prima era in pixel
        }
        for t in [&mut c.word, &mut c.text] { if std::mem::take(&mut t.center) { t.al = 1 } }
        c.els.resize(ELS, El::default());
        c.cur = c.cur.min(c.media.len().saturating_sub(1));
        if c.bg == 2 && c.media.is_empty() {
            c.bg = 0;
        }
        c
    }
    pub fn save(&self) {
        // le prove non toccano le impostazioni vere
        #[cfg(feature = "test")]
        if std::env::var_os("SCENA_FOTO").is_some() { return }
        if let Ok(j) = serde_json::to_vec_pretty(self) {
            // prima da parte, poi al suo posto: se il PC si spegne a meta' resta quello di prima
            let t = dir().join("stile.json.tmp");
            if std::fs::write(&t, j).is_ok() { let _ = std::fs::rename(&t, dir().join("stile.json")); }
        }
    }
    /// Cambia l'aspetto lasciando stare vista, mini player e prestazioni.
    pub fn theme(&mut self, t: Cfg) {
        let k = self.clone();
        *self = Cfg {
            perm: k.perm, view: k.view, what: k.what, csize: k.csize, media: k.media, cur: k.cur, mshape: k.mshape, msize: k.msize, fps60: k.fps60, quality: k.quality, stop_pause: k.stop_pause, save_bg: k.save_bg, calm: k.calm,
            shift: k.shift, voice: k.voice, mine: k.mine, queue: k.queue, lists: k.lists, swap: k.swap, lw: k.lw, ls: k.ls, name: k.name, fav: k.fav, recent: k.recent, ssize: k.ssize, sbg: k.sbg, hide: k.hide, lstyle: k.lstyle, tilt: k.tilt, els: k.els, dockl: k.dockl, dmodes: k.dmodes, dglass: k.dglass, keys: k.keys, kglob: k.kglob, ohome: k.ohome, lang: k.lang, asked: k.asked, toured: k.toured, skip: k.skip, dtime: k.dtime, tr: k.tr, trs: k.trs, phrase: k.phrase, batt: k.batt, pst: k.pst, pon: k.pon, base: k.base, ..t
        };
        if self.bg == 2 && self.media.is_empty() {
            self.bg = 0;
        }
    }
}
/// Lo stile da solo: soltanto quello che cambia l'aspetto e che e' diverso dal normale. Serve per salvarlo, darlo a una playlist, mandarlo a un amico.
impl Cfg {
    pub fn look(&self) -> String {
        let mut c = Cfg::default();
        c.theme(self.clone());
        c.bg = self.bg; // `theme` lo toglie a chi non ha foto, e qui non ce ne sono mai
        let (c, d) = (serde_json::to_value(&c).unwrap_or_default(), serde_json::to_value(Cfg::default()).unwrap_or_default());
        let o: serde_json::Map<String, serde_json::Value> = c.as_object().into_iter().flatten().filter(|(k, v)| d.get(k.as_str()) != Some(v)).map(|(k, v)| (k.clone(), v.clone())).collect();
        serde_json::Value::Object(o).to_string()
    }
    pub fn wear(&mut self, j: &str) -> bool {
        let Ok(c) = serde_json::from_str::<Cfg>(j) else { return false };
        self.theme(c);
        true
    }
    /// Codice da mandare a un amico: nome e stile, compressi. Foto e caratteri tuoi restano sul tuo PC.
    pub fn code(name: &str, j: &str) -> String {
        use base64::Engine;
        use std::io::Write;
        let mut c: Cfg = serde_json::from_str(j).unwrap_or_default();
        c.word.file.clear();
        c.text.file.clear();
        c.photo.clear();
        if c.bg == 2 { c.bg = 0 }
        let mut z = flate2::write::DeflateEncoder::new(vec![], flate2::Compression::best());
        let _ = z.write_all(serde_json::json!([name, c.look()]).to_string().as_bytes());
        format!("NEXSFLY-{}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(z.finish().unwrap_or_default()))
    }
    /// Legge un codice ricevuto. Arriva da fuori: si prendono solo valori sensati.
    pub fn decode(t: &str) -> Option<(String, String)> {
        use base64::Engine;
        use std::io::Read;
        let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
        let t = &t[t.find("NEXSFLY-")? + 8..];
        let t: String = t.chars().take_while(|c| c.is_ascii_alphanumeric() || "-_".contains(*c)).take(20_000).collect();
        let b = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(t).ok()?;
        let mut o = String::new();
        flate2::read::DeflateDecoder::new(&b[..]).take(60_000).read_to_string(&mut o).ok()?;
        let (n, j): (String, String) = serde_json::from_str(&o).ok()?;
        let mut c: Cfg = serde_json::from_str(&j).ok()?;
        for v in [&mut c.scene, &mut c.over] { if !crate::shaders::FXS.iter().any(|f| f.id == v.as_str()) { v.clear() } }
        let k = |v: &mut f32, a: f32, b: f32| *v = if v.is_finite() { v.clamp(a, b) } else { a };
        for t in [&mut c.word, &mut c.text] {
            t.file.clear();
            t.font = t.font.min(crate::word::FONTS.len() as u8 - 1);
            (t.fx, t.al, t.col) = (t.fx.min(9), t.al.min(2), t.col.min(2));
            k(&mut t.size, 0.4, 1.8); k(&mut t.glow, 0.0, 1.0); k(&mut t.reach, 0.5, 2.0); k(&mut t.dim, 0.1, 0.9);
        }
        c.photo.clear();
        c.bg = c.bg.min(1);
        c.mbg = c.mbg.min(4);
        for (v, a, b) in [(&mut c.speed, 0.1, 3.0), (&mut c.ospeed, 0.1, 3.0), (&mut c.dens, 0.1, 1.0), (&mut c.odens, 0.1, 1.0), (&mut c.dark, 0.0, 1.0), (&mut c.clear, 0.0, 1.0), (&mut c.blur, 0.0, 1.0), (&mut c.round, 0.0, 60.0), (&mut c.ctilt, 0.0, 60.0), (&mut c.mround, 0.0, 1.0)] { k(v, a, b) }
        let n: String = n.chars().filter(|c| !c.is_control()).take(40).collect();
        Some((if n.trim().is_empty() { "?".into() } else { n.trim().into() }, c.look()))
    }
}
/// Una sezione del pannello torna com'era all'inizio, le altre restano.
impl Cfg {
    pub fn reset(&mut self, tab: usize) {
        let d = Cfg::default();
        match tab {
            0 => { self.auto = d.auto; self.accent = d.accent; self.clear = d.clear; self.blur = d.blur }
            1 => { self.scene = d.scene; self.bg = d.bg; self.dark = d.dark; self.speed = d.speed; self.dens = d.dens }
            7 => { self.over = d.over; self.ospeed = d.ospeed; self.odens = d.odens; self.ohome = d.ohome }
            2 => { self.word = d.word; self.text = d.text; self.spot = d.spot; self.shift = d.shift; self.skip = d.skip; self.tr = d.tr; self.trs = d.trs; self.phrase = d.phrase }
            3 => {
                (self.els, self.dockl, self.dmodes, self.dglass, self.dtime, self.what, self.csize) = (d.els, d.dockl, d.dmodes, d.dglass, d.dtime, d.what, d.csize);
                (self.lists, self.queue, self.swap, self.lstyle, self.tilt, self.lw, self.ls, self.ctilt) = (d.lists, d.queue, d.swap, d.lstyle, d.tilt, d.lw, d.ls, d.ctilt);
                (self.hide, self.calm, self.ssize, self.round) = (d.hide, d.calm, d.ssize, d.round);
            }
            4 => (self.mshape, self.msize, self.mbg, self.mcol, self.mround, self.martist, self.mprog, self.meq) = (d.mshape, d.msize, d.mbg, d.mcol, d.mround, d.martist, d.mprog, d.meq),
            8 => { self.keys = d.keys; self.kglob = d.kglob }
            5 => (self.fps60, self.save_bg, self.stop_pause, self.quality, self.batt) = (d.fps60, d.save_bg, d.stop_pause, d.quality, d.batt),
            _ => *self = Cfg { perm: self.perm, pst: std::mem::take(&mut self.pst), mine: std::mem::take(&mut self.mine), media: std::mem::take(&mut self.media), name: std::mem::take(&mut self.name), recent: std::mem::take(&mut self.recent), fav: std::mem::take(&mut self.fav), lang: std::mem::take(&mut self.lang), asked: self.asked, toured: self.toured, ..d },
        }
    }
}
/// Stili pronti per le scritte: nome, carattere, colore (0 bianco, 1 copertina, 2 quello dato), maiuscolo, bagliore, righe spente, entrata della parola, effetto delle righe.
type Look = (&'static str, u8, u8, [u8; 3], bool, f32, f32, u8, u8);
pub const LOOKS: &[Look] = &[
    ("Pulito", 0, 0, [255; 3], false, 0.0, 0.5, 2, 0),
    ("Concerto", 3, 1, [255; 3], true, 0.8, 0.6, 4, 1),
    ("Cinema", 2, 0, [255; 3], true, 0.15, 0.7, 2, 2),
    ("Notte", 1, 0, [255; 3], false, 0.5, 0.65, 2, 2),
    ("Elegante", 4, 2, [255, 226, 178], false, 0.1, 0.55, 1, 0),
    ("Città neon", 9, 2, [255, 84, 190], true, 1.0, 0.65, 7, 1),
    ("Fumetto", 10, 2, [255, 222, 74], false, 0.0, 0.5, 3, 1),
    ("Codice", 5, 2, [92, 240, 150], false, 0.4, 0.6, 9, 1),
    ("A mano", 11, 0, [255; 3], false, 0.1, 0.5, 6, 0),
    ("Sogno", 12, 2, [255, 190, 224], false, 0.7, 0.6, 2, 2),
    ("Festa", 6, 1, [255; 3], false, 0.9, 0.45, 8, 1),
    ("Inverno", 7, 2, [176, 222, 255], false, 0.55, 0.6, 1, 2),
];
impl Txt {
    /// Cambia lo stile, non la grandezza ne' la posizione.
    pub fn look(&mut self, l: &Look, word: bool) {
        *self = Txt { font: l.1, file: String::new(), col: l.2, rgb: if l.2 == 2 { l.3 } else { self.rgb }, upper: l.4, glow: l.5, dim: l.6, fx: if word { l.7 } else { l.8 }, ..self.clone() };
    }
    pub fn is(&self, l: &Look, word: bool) -> bool {
        let mut t = self.clone();
        t.look(l, word);
        t == *self
    }
}
pub const THEMES: &[&str] = &["Copertina", "Concerto", "Città neon", "Tempesta", "Galassia", "Blocchi", "Seta", "Lava", "Inverno", "Hacker", "Aurora", "Ciliegi"];
pub fn theme(i: usize) -> Cfg {
    let d = Cfg::default();
    let s = |x: &str| x.to_owned();
    let t = |font: u8, fx: u8| (Txt { font, fx, al: 1, ..Default::default() }, Txt { font, glow: 0.0, ..Default::default() });
    let mk = |font, fx, c: Cfg| { let (word, text) = t(font, fx); Cfg { word, text, ..c } };
    match i {
        1 => mk(0, 0, Cfg { bg: 1, dark: 0.45, ..d }),
        2 => mk(3, 4, Cfg { scene: s("griglia"), auto: false, accent: [255, 61, 154], dark: 0.1, ..d }),
        3 => mk(0, 2, Cfg { bg: 1, over: s("pioggia"), odens: 0.8, dark: 0.55, ..d }),
        4 => mk(0, 0, Cfg { scene: s("galassia"), dark: 0.05, ..d }),
        5 => mk(5, 3, Cfg { scene: s("blocchi"), auto: false, accent: [79, 168, 61], round: 4.0, mround: 0.05, dark: 0.25, ..d }),
        6 => mk(4, 1, Cfg { scene: s("seta"), dark: 0.15, ..d }),
        7 => mk(3, 3, Cfg { scene: s("lava"), dark: 0.1, ..d }),
        8 => mk(1, 1, Cfg { bg: 1, over: s("neve"), ..d }),
        9 => mk(5, 6, Cfg { scene: s("codice"), auto: false, accent: [47, 224, 122], round: 6.0, mround: 0.1, dark: 0.15, ..d }),
        10 => mk(0, 7, Cfg { scene: s("aurora"), over: s("cadenti"), dark: 0.0, ..d }),
        11 => mk(4, 2, Cfg { bg: 1, over: s("petali"), auto: false, accent: [255, 143, 176], dark: 0.25, ..d }),
        _ => d,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codice_dello_stile() {
        let mut c = Cfg { scene: "lava".into(), dark: 0.2, lang: "en".into(), name: "Persona".into(), bg: 2, ..Default::default() };
        c.word.file = "C:/x.ttf".into();
        let t = Cfg::code("Notte viola", &c.look());
        assert!(t.len() < 300, "{}", t.len());
        let (n, j) = Cfg::decode(&format!(" ecco: {t}\n")).unwrap();
        let mut d = Cfg { lang: "it".into(), ..Default::default() };
        assert!(d.wear(&j));
        assert_eq!((n.as_str(), d.scene.as_str(), d.dark, d.lang.as_str(), d.bg, d.word.file.as_str()), ("Notte viola", "lava", 0.2, "it", 0, ""));
        assert!(!c.look().contains("Persona"));
        let bad = Cfg::code("x", r#"{"scene":"non esiste","dark":99,"word":{"font":250,"size":9000}}"#);
        let mut e = Cfg::default();
        e.wear(&Cfg::decode(&bad).unwrap().1);
        assert!(e.scene.is_empty() && e.dark <= 1.0 && e.word.size <= 1.8 && (e.word.font as usize) < crate::word::FONTS.len());
        assert!(Cfg::decode("NEXSFLY-!!").is_none() && Cfg::decode("ciao").is_none());
    }
    #[test]
    fn impostazioni_con_la_vecchia_traduzione() {
        for (old, new) in [(0, 0), (1, 0), (2, 2), (3, 2)] {
            let c: Cfg = serde_json::from_str(&format!(r#"{{"scene":"lava","tr":{old},"trl":"en","trs":0.8,"mail":"a@b.c"}}"#)).unwrap();
            assert_eq!((c.tr, c.trs, c.scene.as_str()), (new, 0.8, "lava"));
            assert!(!serde_json::to_string(&c).unwrap().contains("a@b.c"));
        }
        assert_eq!(serde_json::from_str::<Cfg>("{}").unwrap(), Cfg::default());
    }
    #[test]
    fn ripristina_solo_una_sezione() {
        let mut c = Cfg { scene: "lava".into(), over: "neve".into(), clear: 0.1, lang: "en".into(), mshape: 3, ..Default::default() };
        c.text.al = 2;
        c.reset(1);
        assert_eq!((c.scene.as_str(), c.over.as_str(), c.text.al, c.mshape), ("", "neve", 2, 3));
        c.reset(7);
        assert_eq!((c.over.as_str(), c.clear), ("", 0.1));
        c.reset(99);
        assert_eq!((c.clear, c.mshape, c.text.al, c.lang.as_str()), (0.7, 0, 0, "en"));
    }
}
