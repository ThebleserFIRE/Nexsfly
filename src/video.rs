//! Video e GIF in loop come sfondo. Un thread per video, un solo fotogramma in attesa.
//! Video: Media Foundation (i codec di Windows, caricati solo quando servono). GIF: crate `gif`, un fotogramma alla volta.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::{mpsc, Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Trim {
    pub start: f32,
    /// secondi, 0 = fino alla fine
    pub end: f32,
    /// 0.25..2
    pub speed: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Info {
    pub w: u32,
    pub h: u32,
    pub dur: f32,
}

/// Intervallo minimo fra due fotogrammi mostrati (30 al secondo).
const SLOT: f64 = 1.0 / 30.0;
/// Se nessuno ritira i fotogrammi per questo tempo (finestra nascosta) il thread si ferma finche' non ne viene ritirato uno.
const UNSEEN: Duration = Duration::from_secs(2);

// ---------------------------------------------------------------- Player

struct Ctl {
    quit: bool,
    done: bool,
    paused: bool,
    trim: Trim,
    gen: u32,
    seek: Option<f64>,
    pos: f64,
    info: Info,
    frame: Option<(usize, usize, Vec<u8>)>,
    waiting_since: Option<Instant>,
    free: Option<Vec<u8>>,
}

struct Shared {
    m: Mutex<Ctl>,
    cv: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Ctl> {
        self.m.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn sleep<'a>(&self, g: MutexGuard<'a, Ctl>) -> MutexGuard<'a, Ctl> {
        self.cv.wait(g).unwrap_or_else(|e| e.into_inner())
    }
    /// true = e' ora; false = e' arrivato un comando.
    fn wait_until(&self, due: Instant, gen: u32) -> bool {
        loop {
            let g = self.lock();
            if g.quit || g.paused || g.seek.is_some() || g.gen != gen {
                return false;
            }
            let left = due.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return true;
            }
            // Su Windows le attese sulla condvar scattano ogni ~15 ms: l'ultimo tratto usa sleep, che e' preciso.
            if left > Duration::from_millis(36) {
                drop(self.cv.wait_timeout(g, left - Duration::from_millis(20)));
            } else {
                drop(g);
                std::thread::sleep(left);
            }
        }
    }
}

/// Segnala la fine del thread comunque finisca.
struct Done(Arc<Shared>);
impl Drop for Done {
    fn drop(&mut self) {
        self.0.lock().done = true;
        self.0.cv.notify_all();
    }
}

pub struct Player {
    sh: Arc<Shared>,
    th: Option<JoinHandle<()>>,
}

impl Player {
    /// Apre e avvia un thread. I fotogrammi sono ridotti (mai ingranditi) a stare in max_w x max_h.
    /// `wake` viene chiamata dal thread del video a ogni nuovo fotogramma.
    pub fn open(path: &Path, max_w: u32, max_h: u32, trim: Trim, wake: impl Fn() + Send + 'static) -> Result<Player, String> {
        check_file(path)?;
        let sh = Arc::new(Shared {
            m: Mutex::new(Ctl {
                quit: false,
                done: false,
                paused: false,
                trim,
                gen: 0,
                seek: None,
                pos: if trim.start.is_finite() { trim.start.max(0.0) as f64 } else { 0.0 },
                info: Info { w: 0, h: 0, dur: 0.0 },
                frame: None,
                waiting_since: None,
                free: None,
            }),
            cv: Condvar::new(),
        });
        let (tx, rx) = mpsc::channel();
        let (path, s) = (path.to_path_buf(), sh.clone());
        let th = std::thread::Builder::new()
            .name("video".into())
            .spawn(move || {
                let _done = Done(s.clone());
                let first = open_source(&path, max_w, max_h).and_then(|mut src| {
                    let t = norm(trim, src.dur());
                    jump(&mut *src, t.start, &mut || s.lock().quit)?;
                    Ok(src)
                });
                match first {
                    Err(e) => drop(tx.send(Err(e))),
                    Ok(mut src) => {
                        s.lock().info = src.info();
                        drop(tx.send(Ok(())));
                        play(&mut *src, &s, &wake);
                    }
                }
            })
            .map_err(|_| "Non riesco ad avviare il video".to_string())?;
        let p = Player { sh, th: Some(th) };
        match rx.recv_timeout(Duration::from_secs(15)) {
            Ok(Ok(())) => Ok(p),
            Ok(Err(e)) => Err(e),
            Err(mpsc::RecvTimeoutError::Timeout) => Err("Il video ci mette troppo ad aprirsi".into()),
            Err(_) => Err(ERR_BROKEN.into()),
        }
    }

    /// Misure originali (gia' raddrizzate) e durata in secondi.
    pub fn info(&self) -> Info {
        self.sh.lock().info
    }

    pub fn set_trim(&self, t: Trim) {
        let mut g = self.sh.lock();
        if g.trim != t {
            g.trim = t;
            g.gen = g.gen.wrapping_add(1);
            drop(g);
            self.sh.cv.notify_all();
        }
    }

    pub fn pause(&self, on: bool) {
        let mut g = self.sh.lock();
        if g.paused != on {
            g.paused = on;
            drop(g);
            self.sh.cv.notify_all();
        }
    }

    pub fn seek(&self, sec: f32) {
        if sec.is_finite() {
            let mut g = self.sh.lock();
            g.seek = Some(sec.max(0.0) as f64);
            g.pos = sec.max(0.0) as f64;
            drop(g);
            self.sh.cv.notify_all();
        }
    }

    pub fn pos(&self) -> f32 {
        self.sh.lock().pos as f32
    }

    pub fn take(&self) -> Option<(usize, usize, Vec<u8>)> {
        let mut g = self.sh.lock();
        let f = g.frame.take();
        if g.waiting_since.take().is_some_and(|t| t.elapsed() >= UNSEEN) {
            drop(g);
            self.sh.cv.notify_all();
        }
        f
    }

    pub fn recycle(&self, buf: Vec<u8>) {
        self.sh.lock().free = Some(buf);
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let mut g = self.sh.lock();
        g.quit = true;
        self.sh.cv.notify_all();
        let Some(th) = self.th.take() else { return };
        if th.thread().id() == std::thread::current().id() {
            return;
        }
        // Di solito pochi millisecondi. Se il decoder e' bloccato (disco di rete...) non si blocca l'app.
        let end = Instant::now() + Duration::from_secs(2);
        while !g.done {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return;
            }
            g = match self.sh.cv.wait_timeout(g, left) {
                Ok((g, _)) => g,
                Err(e) => e.into_inner().0,
            };
        }
        drop(g);
        let _ = th.join();
    }
}

#[derive(Clone, Copy)]
struct Cut {
    start: f64,
    end: f64,
    speed: f64,
}

/// Valori sempre sensati, qualunque cosa arrivi.
fn norm(t: Trim, dur: f64) -> Cut {
    let ok = |v: f32, d: f64| if v.is_finite() { v as f64 } else { d };
    let start = ok(t.start, 0.0).clamp(0.0, (dur - 0.1).max(0.0));
    let mut end = ok(t.end, 0.0);
    if end <= 0.0 || end >= dur {
        end = f64::INFINITY;
    } else {
        end = end.max(start + 0.1);
    }
    Cut { start, end, speed: ok(t.speed, 1.0).clamp(0.25, 2.0) }
}

/// Porta la sorgente sul fotogramma che copre `target`. `stop` interrompe: resta il fotogramma raggiunto.
fn jump(src: &mut dyn Source, target: f64, stop: &mut dyn FnMut() -> bool) -> Result<(), String> {
    let target = target.clamp(0.0, (src.dur() - 0.001).max(0.0));
    let (t, _) = src.cur();
    if !(src.has() && t <= target + 0.001 && target - t < 0.3) {
        // Vicino alla fine qualche formato non restituisce nulla: si riparte da un po' prima.
        let mut ok = false;
        for back in [0.0, 1.0, 5.0, f64::INFINITY] {
            src.rewind((target - back).max(0.0))?;
            if src.advance()? {
                ok = true;
                break;
            }
            if back >= target {
                break;
            }
        }
        if !ok {
            return Err(ERR_BROKEN.into());
        }
    }
    loop {
        let (t, d) = src.cur();
        if t + d > target + 0.001 || stop() || !src.advance()? {
            return Ok(());
        }
    }
}

fn play(src: &mut dyn Source, sh: &Shared, wake: &dyn Fn()) {
    let (mut cut, mut gen) = {
        let g = sh.lock();
        (norm(g.trim, src.dur()), g.gen)
    };
    let mut goto = Some(cut.start); // prossimo salto da fare subito
    let mut first = true; // il primo fotogramma si mostra anche in pausa
    let mut still = false; // un solo fotogramma: niente da animare
    let mut pending = false; // fotogramma decodificato e non ancora mostrato
    let mut gap = 0.0f64; // secondi di video fra l'ultimo mostrato e quello corrente
    let mut credit = 0.0f64; // per restare entro 30 al secondo
    let mut errors = 0u32;
    let mut due = Instant::now(); // quando andava mostrato l'ultimo
    let mut shown_at = due;

    loop {
        // --- comandi
        let mut g = sh.lock();
        loop {
            if g.quit {
                return;
            }
            if let Some(s) = g.seek.take() {
                goto = Some(s);
                break;
            }
            if g.gen != gen {
                gen = g.gen;
                cut = norm(g.trim, src.dur());
                let (pos, dec) = (g.pos, src.cur().0);
                if still || pos < cut.start - 0.001 || pos >= cut.end {
                    goto = Some(cut.start);
                } else if dec >= cut.end {
                    pending = false;
                }
                still = false;
            }
            if first {
                break;
            }
            let unseen = g.waiting_since.is_some_and(|t| t.elapsed() >= UNSEEN);
            if g.paused || unseen || (still && goto.is_none()) {
                g = sh.sleep(g);
                due = Instant::now();
                continue;
            }
            break;
        }
        drop(g);

        // --- salto richiesto: si mostra appena pronto
        if let Some(s) = goto.take() {
            first = false;
            pending = false;
            still = false;
            let t0 = Instant::now();
            let r = jump(src, s, &mut || {
                let g = sh.lock();
                // Trascinando il cursore si fa vedere comunque qualcosa prima di passare al punto nuovo.
                g.quit || (g.seek.is_some() && t0.elapsed() > Duration::from_millis(150))
            });
            if r.is_ok() && show(src, sh, wake) {
                errors = 0;
            } else {
                errors += 1;
                still = errors > 3;
            }
            (gap, credit) = (0.0, 0.0);
            due = Instant::now();
            shown_at = due;
            continue;
        }

        // --- prossimo fotogramma
        if !pending {
            let (t0, d0) = src.cur();
            let got = src.advance();
            let (t, d) = src.cur();
            let add;
            if matches!(got, Ok(true)) && t < cut.end - 0.001 {
                add = (t - t0).max(0.0);
            } else {
                // Fine: si torna all'inizio, tenendo l'ultimo fotogramma per la sua durata.
                if !matches!(got, Ok(true)) {
                    let mut g = sh.lock();
                    if g.info.dur <= 0.0 {
                        g.info.dur = (t0 + d0) as f32;
                    }
                }
                if t0 <= cut.start + 0.001 {
                    still = true; // c'e' un solo fotogramma
                    continue;
                }
                add = ((t0 + d0).min(cut.end) - t0).max(0.0);
                let mut cmd = false;
                let back = jump(src, cut.start, &mut || {
                    let g = sh.lock();
                    cmd = g.quit || g.seek.is_some() || g.gen != gen;
                    cmd
                });
                if back.is_err() || cmd {
                    still = true; // ci pensa il comando arrivato, ripartendo da un punto certo
                    continue;
                }
                // Se tornare indietro ha richiesto tempo non si rincorre: il giro parte intero.
                let want = due + secs((gap + add) / cut.speed);
                let late = Instant::now().saturating_duration_since(want);
                due += late;
            }
            gap += add;
            let add = add / cut.speed;
            credit += add;
            let step = d / cut.speed;
            if credit < SLOT - 0.001 {
                continue; // oltre 30 al secondo
            }
            credit = (credit - SLOT).clamp(0.0, if step > 1.0 / 48.0 { SLOT } else { 0.0 });
            pending = true;
        }

        let mut when = due + secs(gap / cut.speed);
        let late = Instant::now().saturating_duration_since(when);
        if late > Duration::from_millis(500) {
            when += late; // PC in sospensione o troppo lento: si riparte da qui
        } else if late > Duration::from_millis(50) && shown_at.elapsed() < Duration::from_millis(250) {
            pending = false; // in ritardo: si salta
            continue;
        }
        if !sh.wait_until(when, gen) {
            continue;
        }
        if show(src, sh, wake) {
            errors = 0;
        } else {
            errors += 1;
            still = errors > 30;
        }
        due = when;
        shown_at = Instant::now();
        gap = 0.0;
        pending = false;
    }
}

fn secs(s: f64) -> Duration {
    Duration::try_from_secs_f64(s.max(0.0)).unwrap_or(Duration::from_secs(3600)).min(Duration::from_secs(3600))
}

/// Converte il fotogramma corrente e lo mette in attesa.
fn show(src: &mut dyn Source, sh: &Shared, wake: &dyn Fn()) -> bool {
    let mut buf = {
        let mut g = sh.lock();
        g.free.take().unwrap_or_default()
    };
    let size = src.draw(&mut buf);
    let mut g = sh.lock();
    match size {
        Ok((w, h)) => {
            if g.seek.is_none() {
                g.pos = src.cur().0;
            }
            if let Some((_, _, old)) = g.frame.replace((w, h, buf)) {
                g.free = Some(old);
            }
            g.waiting_since.get_or_insert_with(Instant::now);
            drop(g);
            wake();
            true
        }
        Err(_) => {
            g.free = Some(buf);
            false
        }
    }
}

// ---------------------------------------------------------------- miniature e file

/// Un fotogramma (circa al 10%) ridotto a stare in size x size, per le miniature.
pub fn poster(path: &Path, size: u32) -> Option<image::RgbaImage> {
    check_file(path).ok()?;
    let path = path.to_path_buf();
    // Thread a parte: COM va inizializzato a modo suo e chi chiama puo' essere il thread dell'interfaccia.
    std::thread::Builder::new()
        .name("video-poster".into())
        .spawn(move || {
            let mut src = open_source(&path, size, size).ok()?;
            let at = if src.dur().is_finite() { src.dur() * 0.1 } else { 0.0 };
            let t0 = Instant::now();
            jump(&mut *src, at, &mut || t0.elapsed() > Duration::from_secs(5)).ok()?;
            let mut buf = Vec::new();
            let (w, h) = src.draw(&mut buf).ok()?;
            image::RgbaImage::from_raw(w as u32, h as u32, buf)
        })
        .ok()?
        .join()
        .ok()?
}

pub fn is_video(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        ["mp4", "mov", "m4v", "webm", "mkv", "avi", "wmv", "gif"].iter().any(|x| e.eq_ignore_ascii_case(x))
    })
}

const ERR_BROKEN: &str = "Questo file sembra rovinato o incompleto";
#[cfg(windows)]
const ERR_FORMAT: &str = "Questo video usa un formato che Windows non apre: prova con un MP4";

fn check_file(path: &Path) -> Result<(), String> {
    match std::fs::metadata(path) {
        Ok(m) if !m.is_file() => Err("Questo non è un file video".into()),
        Ok(m) if m.len() == 0 => Err("Questo file è vuoto".into()),
        Ok(_) => Ok(()),
        Err(e) => Err(io_err(&e)),
    }
}

fn io_err(e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::NotFound => "Il file non c'è più: forse è stato spostato o cancellato",
        std::io::ErrorKind::PermissionDenied => "Windows non mi lascia leggere questo file",
        _ => "Non riesco a leggere questo file",
    }
    .into()
}

// ---------------------------------------------------------------- sorgenti

trait Source {
    fn info(&self) -> Info;
    /// Infinito se non si sa.
    fn dur(&self) -> f64;
    /// (istante, durata) del fotogramma corrente.
    fn cur(&self) -> (f64, f64);
    fn has(&self) -> bool;
    /// Passa al prossimo; false = fine (il corrente resta).
    fn advance(&mut self) -> Result<bool, String>;
    /// Dopo, il primo `advance` da' un fotogramma a `t` o prima.
    fn rewind(&mut self, t: f64) -> Result<(), String>;
    fn draw(&mut self, out: &mut Vec<u8>) -> Result<(usize, usize), String>;
}

fn open_source(path: &Path, max_w: u32, max_h: u32) -> Result<Box<dyn Source>, String> {
    let max = (max_w.max(1), max_h.max(1));
    let mut magic = [0u8; 4];
    let mut f = File::open(path).map_err(|e| io_err(&e))?;
    // Conta il contenuto, non il nome: molte "gif" scaricate sono in realta' mp4.
    if f.read_exact(&mut magic).is_ok() && &magic == b"GIF8" {
        return Ok(Box::new(Gif::open(f, max)?));
    }
    drop(f);
    open_video(path, max)
}

#[cfg(windows)]
fn open_video(path: &Path, max: (u32, u32)) -> Result<Box<dyn Source>, String> {
    Ok(Box::new(mf::Mf::open(path, max)?))
}

#[cfg(not(windows))]
fn open_video(path: &Path, _max: (u32, u32)) -> Result<Box<dyn Source>, String> {
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("gif")) {
        return Err(ERR_BROKEN.into());
    }
    Err("I video funzionano su Windows".into())
}

// ---------------------------------------------------------------- GIF

struct Gif {
    file: File,
    dec: Option<gif::Decoder<File>>,
    w: usize,
    h: usize,
    canvas: Vec<u8>, // RGBA, sempre opaco
    idx: Vec<u8>,
    saved: Vec<u8>, // solo per il ripristino "come prima"
    undo: Option<([usize; 4], bool)>,
    next: f64,
    cur: (f64, f64),
    has: bool,
    dur: f64,
    render: Render,
}

fn gif_delay(cs: u16) -> f64 {
    if cs <= 1 { 0.1 } else { cs as f64 / 100.0 }
}

impl Gif {
    fn open(file: File, max: (u32, u32)) -> Result<Gif, String> {
        // Giro veloce senza decodificare: durata e controllo che ci sia almeno un fotogramma.
        let mut scan = Self::decoder(&file, true)?;
        let (w, h) = (scan.width() as usize, scan.height() as usize);
        if w == 0 || h == 0 {
            return Err(ERR_BROKEN.into());
        }
        if w * h > 4096 * 4096 {
            return Err("Questa GIF è troppo grande".into());
        }
        let mut dur = 0.0;
        while let Ok(Some(f)) = scan.next_frame_info() {
            dur += gif_delay(f.delay);
        }
        if dur <= 0.0 {
            return Err(ERR_BROKEN.into());
        }
        drop(scan);
        let render = Render::new(Fmt::Rgba, [0, 0, w, h], (w as f64, h as f64), max, 0, Matrix::default());
        let mut canvas = vec![0; w * h * 4];
        clear(&mut canvas, w, [0, 0, w, h]);
        Ok(Gif {
            file,
            dec: None,
            w,
            h,
            canvas,
            idx: Vec::new(),
            saved: Vec::new(),
            undo: None,
            next: 0.0,
            cur: (0.0, 0.1),
            has: false,
            dur,
            render,
        })
    }

    fn decoder(file: &File, skip: bool) -> Result<gif::Decoder<File>, String> {
        let mut f = file.try_clone().map_err(|e| io_err(&e))?;
        f.seek(SeekFrom::Start(0)).map_err(|e| io_err(&e))?;
        let mut o = gif::DecodeOptions::new();
        o.set_color_output(gif::ColorOutput::Indexed);
        o.set_memory_limit(gif::MemoryLimit::Bytes(std::num::NonZeroU64::MIN.saturating_add(64 << 20)));
        o.skip_frame_decoding(skip);
        o.allow_unknown_blocks(true);
        o.read_info(f).map_err(|_| ERR_BROKEN.to_string())
    }
}

/// Riempie di nero un rettangolo x0,y0,x1,y1.
fn clear(canvas: &mut [u8], w: usize, r: [usize; 4]) {
    for y in r[1]..r[3] {
        if let Some(row) = canvas.get_mut((y * w + r[0]) * 4..(y * w + r[2]) * 4) {
            row.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[0, 0, 0, 255]));
        }
    }
}

impl Source for Gif {
    fn info(&self) -> Info {
        Info { w: self.w as u32, h: self.h as u32, dur: self.dur as f32 }
    }
    fn dur(&self) -> f64 {
        self.dur
    }
    fn cur(&self) -> (f64, f64) {
        self.cur
    }
    fn has(&self) -> bool {
        self.has
    }

    fn rewind(&mut self, t: f64) -> Result<(), String> {
        if self.dec.is_some() && self.has && self.cur.0 <= t {
            return Ok(()); // piu' avanti: basta proseguire
        }
        self.dec = None;
        self.dec = Some(Self::decoder(&self.file, false)?);
        self.undo = None;
        self.next = 0.0;
        self.has = false;
        clear(&mut self.canvas, self.w, [0, 0, self.w, self.h]);
        Ok(())
    }

    fn advance(&mut self) -> Result<bool, String> {
        let Some(dec) = self.dec.as_mut() else { return Ok(false) };
        // Un errore a meta' file vale come fine: si tengono i fotogrammi buoni.
        let (rect, fw, delay, dispose, clear_ix) = match dec.next_frame_info() {
            Ok(Some(f)) => {
                let (l, t) = (f.left as usize, f.top as usize);
                let r = [l.min(self.w), t.min(self.h), (l + f.width as usize).min(self.w), (t + f.height as usize).min(self.h)];
                (r, f.width as usize, gif_delay(f.delay), f.dispose, f.transparent)
            }
            _ => return Ok(false),
        };
        let need = dec.buffer_size();
        if need > 64 << 20 {
            return Ok(false);
        }
        self.idx.clear();
        self.idx.resize(need, clear_ix.unwrap_or(0));
        if dec.read_into_buffer(&mut self.idx).is_err() {
            return Ok(false);
        }
        // Prima si sistema il fotogramma precedente.
        let w = self.w;
        if let Some((r, restore)) = self.undo.take() {
            if restore {
                let n = (r[2] - r[0]) * 4;
                for (k, y) in (r[1]..r[3]).enumerate() {
                    let at = (y * w + r[0]) * 4;
                    if let (Some(d), Some(s)) = (self.canvas.get_mut(at..at + n), self.saved.get(k * n..(k + 1) * n)) {
                        d.copy_from_slice(s);
                    }
                }
            } else {
                clear(&mut self.canvas, w, r);
            }
        }
        match dispose {
            gif::DisposalMethod::Background => self.undo = Some((rect, false)),
            gif::DisposalMethod::Previous => {
                self.saved.clear();
                for y in rect[1]..rect[3] {
                    if let Some(s) = self.canvas.get((y * w + rect[0]) * 4..(y * w + rect[2]) * 4) {
                        self.saved.extend_from_slice(s);
                    }
                }
                self.undo = Some((rect, true));
            }
            _ => {}
        }
        let pal = dec.palette().unwrap_or(&[]);
        let mut lut = [[0u8, 0, 0, 255]; 256];
        for (l, p) in lut.iter_mut().zip(pal.chunks_exact(3)) {
            l[..3].copy_from_slice(p);
        }
        let clear_ix = clear_ix.map_or(-1, |c| c as i32);
        if fw > 0 {
            for (y, src) in (rect[1]..rect[3]).zip(self.idx.chunks_exact(fw)) {
                if let Some(dst) = self.canvas.get_mut((y * w + rect[0]) * 4..(y * w + rect[2]) * 4) {
                    for (d, &i) in dst.chunks_exact_mut(4).zip(src) {
                        if i as i32 != clear_ix {
                            d.copy_from_slice(&lut[i as usize]);
                        }
                    }
                }
            }
        }
        self.cur = (self.next, delay);
        self.next += delay;
        self.has = true;
        Ok(true)
    }

    fn draw(&mut self, out: &mut Vec<u8>) -> Result<(usize, usize), String> {
        self.render.draw(&Pic { data: &self.canvas, first: 0, pitch: (self.w * 4) as isize, rows: self.h }, out)
    }
}

// ---------------------------------------------------------------- riduzione e colori

#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(dead_code)] // su Linux si usa solo Rgba
enum Fmt {
    Nv12,
    P010,
    Bgrx,
    Rgba,
}

/// Immagine in memoria: `first` = inizio della riga 0, `pitch` puo' essere negativo, `rows` = righe prima del piano colore.
struct Pic<'a> {
    data: &'a [u8],
    first: usize,
    pitch: isize,
    rows: usize,
}

impl Pic<'_> {
    fn line(&self, y: usize) -> &[u8] {
        let at = self.first as isize + self.pitch * y as isize;
        usize::try_from(at).ok().and_then(|a| self.data.get(a..)).unwrap_or(&[])
    }
}

/// Da quali pixel e con che pesi (somma 256) nasce ogni pixel ridotto: media di area, bilineare se si ingrandisce.
struct Axis {
    taps: Vec<(u32, u32, u32)>, // primo pixel, primo peso, quanti
    w: Vec<u16>,
    same: Option<usize>, // nessuna riduzione: scostamento
    hi: usize,
}

impl Axis {
    /// `n` pixel dal tratto [from, from+len) di una riga; si leggono solo i pixel lo..hi.
    fn new(from: f64, len: f64, lo: usize, hi: usize, n: usize) -> Axis {
        let r = len / n as f64;
        let mut a = Axis { taps: Vec::with_capacity(n), w: Vec::new(), same: None, hi };
        for i in 0..n {
            let (s, e) = (from + i as f64 * r, from + (i + 1) as f64 * r);
            let (first, count, at) = (|| {
                if r >= 1.0 {
                    let f = (s + 1e-6).floor().max(lo as f64) as usize;
                    let l = ((e - 1e-6).ceil().max(0.0) as usize).min(hi);
                    (f.min(hi.saturating_sub(1)), l.saturating_sub(f).max(1), s)
                } else {
                    let c = ((s + e) / 2.0 - 0.5).clamp(lo as f64, hi.saturating_sub(1) as f64);
                    (c as usize, if (c as usize) + 1 < hi { 2 } else { 1 }, c)
                }
            })();
            let w0 = a.w.len() as u32;
            let mut done = 0u32;
            for k in 0..count {
                // somma cumulata, cosi' il totale fa sempre 256
                let upto = if k + 1 == count {
                    1.0
                } else if r >= 1.0 {
                    ((first + k + 1) as f64 - at) / r
                } else {
                    1.0 - at.fract()
                };
                let q = ((upto * 256.0).round().clamp(0.0, 256.0) as u32).max(done);
                a.w.push((q - done) as u16);
                done = q;
            }
            a.taps.push((first as u32, w0, count as u32));
        }
        if (r - 1.0).abs() < 1e-9 && from.fract() == 0.0 && from as usize + n <= hi {
            a.same = Some(from as usize);
        }
        a
    }

    fn weights(&self, t: (u32, u32, u32)) -> &[u16] {
        self.w.get(t.1 as usize..(t.1 + t.2) as usize).unwrap_or(&[])
    }
}

/// Una riga ridotta. C = canali, S = byte per canale (2 = P010, conta il byte alto).
fn scale_row<const C: usize, const S: usize>(p: &Pic, y0: usize, y: usize, ay: &Axis, ax: &Axis, acc: &mut Vec<u16>, out: &mut [u8]) {
    acc.clear();
    acc.resize(ax.hi * C, 0);
    let Some(&t) = ay.taps.get(y) else { return };
    for (k, &w) in ay.weights(t).iter().enumerate() {
        let src = p.line(y0 + t.0 as usize + k);
        if w == 0 {
            continue;
        }
        if S == 1 {
            acc.iter_mut().zip(src).for_each(|(a, &b)| *a = a.wrapping_add(b as u16 * w));
        } else {
            acc.iter_mut().zip(src.chunks_exact(2)).for_each(|(a, b)| *a = a.wrapping_add(b[1] as u16 * w));
        }
    }
    if let Some(off) = ax.same {
        let from = acc.get(off * C..).unwrap_or(&[]);
        out.iter_mut().zip(from).for_each(|(o, &a)| *o = ((a as u32 + 128) >> 8) as u8);
        return;
    }
    for (o, &t) in out.chunks_exact_mut(C).zip(&ax.taps) {
        let mut s = [1u32 << 15; C];
        let from = acc.get(t.0 as usize * C..).unwrap_or(&[]);
        for (px, &w) in from.chunks_exact(C).zip(ax.weights(t)) {
            for c in 0..C {
                s[c] += px[c] as u32 * w as u32;
            }
        }
        for c in 0..C {
            o[c] = (s[c] >> 16) as u8;
        }
    }
}

/// YUV -> RGB in virgola fissa (13 bit).
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Matrix {
    y0: i32,
    y: i32,
    rv: i32,
    gu: i32,
    gv: i32,
    bu: i32,
}

#[cfg(any(windows, test))]
impl Matrix {
    /// kr, kb dello standard (709: 0.2126 0.0722); full = livelli 0-255.
    fn new(kr: f64, kb: f64, full: bool) -> Matrix {
        let kg = 1.0 - kr - kb;
        let (ys, cs) = if full { (1.0, 1.0) } else { (255.0 / 219.0, 255.0 / 224.0) };
        let q = |v: f64| (v * 8192.0).round() as i32;
        Matrix {
            y0: if full { 0 } else { 16 },
            y: q(ys),
            rv: q(2.0 * (1.0 - kr) * cs),
            gu: q(-2.0 * kb * (1.0 - kb) / kg * cs),
            gv: q(-2.0 * kr * (1.0 - kr) / kg * cs),
            bu: q(2.0 * (1.0 - kb) * cs),
        }
    }
}

struct Render {
    fmt: Fmt,
    crop: [usize; 4], // x, y, w, h
    size: (usize, usize), // prima di raddrizzare
    turns: u32,           // quarti di giro in senso orario
    ax: Axis,
    ay: Axis,
    uv: Option<(Axis, Axis)>,
    m: Matrix,
    acc: Vec<u16>,
    luma: Vec<u8>,
    chroma: Vec<u8>,
    lines: Vec<u8>,
}

/// Misure finali: dentro max, mai piu' grandi dell'originale.
fn fit(w: f64, h: f64, max: (u32, u32)) -> (usize, usize) {
    let k = (max.0 as f64 / w).min(max.1 as f64 / h).min(1.0);
    (((w * k).round() as usize).max(1), ((h * k).round() as usize).max(1))
}

impl Render {
    /// crop = parte visibile; shown = misure con i pixel quadrati, prima di raddrizzare.
    fn new(fmt: Fmt, crop: [usize; 4], shown: (f64, f64), max: (u32, u32), turns: u32, m: Matrix) -> Render {
        let max = if turns % 2 == 1 { (max.1, max.0) } else { max };
        let size = fit(shown.0, shown.1, max);
        let [x, y, w, h] = crop;
        let uv = matches!(fmt, Fmt::Nv12 | Fmt::P010).then(|| {
            let half = |from: usize, len: usize, n: usize| {
                Axis::new(from as f64 / 2.0, len as f64 / 2.0, from / 2, (from + len).div_ceil(2), n)
            };
            (half(x, w, size.0), half(y, h, size.1))
        });
        Render {
            fmt,
            crop,
            size,
            turns: turns % 4,
            ax: Axis::new(x as f64, w as f64, x, x + w, size.0),
            ay: Axis::new(y as f64, h as f64, y, y + h, size.1),
            uv,
            m,
            acc: Vec::new(),
            luma: vec![0; if matches!(fmt, Fmt::Nv12 | Fmt::P010) { size.0 } else { 0 }],
            chroma: vec![0; if matches!(fmt, Fmt::Nv12 | Fmt::P010) { size.0 * 2 } else { 0 }],
            lines: Vec::new(),
        }
    }

    fn row(&mut self, p: &Pic, y: usize, out: &mut [u8]) {
        let acc = &mut self.acc;
        match (self.fmt, &self.uv) {
            (Fmt::Nv12 | Fmt::P010, Some((cx, cy))) => {
                if self.fmt == Fmt::Nv12 {
                    scale_row::<1, 1>(p, 0, y, &self.ay, &self.ax, acc, &mut self.luma);
                    scale_row::<2, 1>(p, p.rows, y, cy, cx, acc, &mut self.chroma);
                } else {
                    scale_row::<1, 2>(p, 0, y, &self.ay, &self.ax, acc, &mut self.luma);
                    scale_row::<2, 2>(p, p.rows, y, cy, cx, acc, &mut self.chroma);
                }
                let m = self.m;
                for ((o, &l), c) in out.chunks_exact_mut(4).zip(&self.luma).zip(self.chroma.chunks_exact(2)) {
                    let l = (l as i32 - m.y0) * m.y + 4096;
                    let (u, v) = (c[0] as i32 - 128, c[1] as i32 - 128);
                    o[0] = ((l + m.rv * v) >> 13).clamp(0, 255) as u8;
                    o[1] = ((l + m.gu * u + m.gv * v) >> 13).clamp(0, 255) as u8;
                    o[2] = ((l + m.bu * u) >> 13).clamp(0, 255) as u8;
                    o[3] = 255;
                }
            }
            (f, _) => {
                scale_row::<4, 1>(p, 0, y, &self.ay, &self.ax, acc, out);
                if f == Fmt::Bgrx {
                    out.chunks_exact_mut(4).for_each(|o| o.swap(0, 2));
                }
                out.chunks_exact_mut(4).for_each(|o| o[3] = 255);
            }
        }
    }

    fn draw(&mut self, p: &Pic, out: &mut Vec<u8>) -> Result<(usize, usize), String> {
        // Tutto quello che si leggera' deve stare nella memoria ricevuta.
        let [cx, cy, cw, ch] = self.crop;
        let px = match self.fmt {
            Fmt::Nv12 => 1,
            Fmt::P010 => 2,
            _ => 4,
        };
        let yuv = self.uv.is_some();
        let bytes = if yuv { (cx + cw).next_multiple_of(2) * px } else { (cx + cw) * px };
        let fits = |y: usize, n: usize| p.line(y).len() >= n;
        let last = cy + ch - 1;
        if !(fits(0, 1) && fits(last, (cx + cw) * px) && (!yuv || fits(p.rows + last / 2, bytes))) {
            return Err(ERR_BROKEN.into());
        }

        let (w, h) = self.size;
        let (ow, oh) = if self.turns % 2 == 1 { (h, w) } else { (w, h) };
        if out.len() != ow * oh * 4 {
            out.clear();
            out.shrink_to(ow * oh * 4);
            out.resize(ow * oh * 4, 255);
        }
        if self.turns == 0 {
            for (y, o) in out.chunks_exact_mut(w * 4).enumerate() {
                self.row(p, y, o);
            }
            return Ok((ow, oh));
        }
        // Ruotati: 8 righe alla volta, per non saltare di continuo in memoria.
        let mut lines = std::mem::take(&mut self.lines);
        lines.resize(w * 4 * 8, 0);
        for y0 in (0..h).step_by(8) {
            let n = (h - y0).min(8);
            for (k, l) in lines.chunks_exact_mut(w * 4).take(n).enumerate() {
                self.row(p, y0 + k, l);
            }
            for x in 0..w {
                for k in 0..n {
                    let y = y0 + k;
                    let (dx, dy) = match self.turns {
                        1 => (h - 1 - y, x),
                        2 => (w - 1 - x, h - 1 - y),
                        _ => (y, w - 1 - x),
                    };
                    let (d, s) = ((dy * ow + dx) * 4, (k * w + x) * 4);
                    if let (Some(d), Some(s)) = (out.get_mut(d..d + 4), lines.get(s..s + 4)) {
                        d.copy_from_slice(s);
                    }
                }
            }
        }
        self.lines = lines;
        Ok((ow, oh))
    }
}

// ---------------------------------------------------------------- Media Foundation

#[cfg(windows)]
#[allow(non_upper_case_globals)] // i nomi vengono da Windows
mod mf {
    use super::{fit, Fmt, Info, Matrix, Path, Pic, Render, Source, ERR_BROKEN, ERR_FORMAT};
    use std::mem::transmute;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicU8, Ordering};
    use std::sync::OnceLock;
    use windows::core::{s, w, Interface, GUID, HRESULT, HSTRING, PCWSTR};
    use windows::Win32::Foundation::{
        ERROR_FILE_NOT_FOUND, ERROR_HANDLE_EOF, ERROR_LOCK_VIOLATION, ERROR_PATH_NOT_FOUND, ERROR_SHARING_VIOLATION, E_ACCESSDENIED,
        E_NOINTERFACE, E_NOTIMPL, E_OUTOFMEMORY, REGDB_E_CLASSNOTREG,
    };
    use windows::Win32::Media::MediaFoundation::*;
    use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};

    /// Solo per le prove: 0 = normale, 1 = salta la lettura diretta, 2 = forza RGB32, 3 = RGB32 col processore base.
    pub static FORCE: AtomicU8 = AtomicU8::new(0);

    const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;

    /// Funzioni caricate al primo video: niente DLL in RAM se non servono, e l'app parte anche
    /// sulle edizioni "N" di Windows, dove Media Foundation manca.
    struct Api {
        startup: unsafe extern "system" fn(u32, u32) -> HRESULT,
        shutdown: unsafe extern "system" fn() -> HRESULT,
        attributes: unsafe extern "system" fn(*mut Option<IMFAttributes>, u32) -> HRESULT,
        media_type: unsafe extern "system" fn(*mut Option<IMFMediaType>) -> HRESULT,
        file: unsafe extern "system" fn(MF_FILE_ACCESSMODE, MF_FILE_OPENMODE, MF_FILE_FLAGS, PCWSTR, *mut Option<IMFByteStream>) -> HRESULT,
        from_url: unsafe extern "system" fn(PCWSTR, *mut core::ffi::c_void, *mut Option<IMFSourceReader>) -> HRESULT,
        from_stream: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut Option<IMFSourceReader>) -> HRESULT,
    }

    fn api() -> Option<&'static Api> {
        static API: OnceLock<Option<Api>> = OnceLock::new();
        API.get_or_init(|| unsafe {
            let plat = LoadLibraryExW(w!("mfplat.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let rw = LoadLibraryExW(w!("mfreadwrite.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            Some(Api {
                startup: transmute(GetProcAddress(plat, s!("MFStartup"))?),
                shutdown: transmute(GetProcAddress(plat, s!("MFShutdown"))?),
                attributes: transmute(GetProcAddress(plat, s!("MFCreateAttributes"))?),
                media_type: transmute(GetProcAddress(plat, s!("MFCreateMediaType"))?),
                file: transmute(GetProcAddress(plat, s!("MFCreateFile"))?),
                from_url: transmute(GetProcAddress(rw, s!("MFCreateSourceReaderFromURL"))?),
                from_stream: transmute(GetProcAddress(rw, s!("MFCreateSourceReaderFromByteStream"))?),
            })
        })
        .as_ref()
    }

    /// COM e Media Foundation accesi per questo thread.
    struct Session(&'static Api, bool);
    impl Session {
        fn new() -> Result<Session, String> {
            let api = api().ok_or("A questo Windows mancano i componenti per i video: installa il \"Media Feature Pack\"")?;
            unsafe {
                let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
                let hr = (api.startup)(MF_VERSION, MFSTARTUP_LITE);
                if hr.is_err() {
                    if com {
                        CoUninitialize();
                    }
                    return Err(explain(hr));
                }
                Ok(Session(api, com))
            }
        }
    }
    impl Drop for Session {
        fn drop(&mut self) {
            unsafe {
                let _ = (self.0.shutdown)();
                if self.1 {
                    CoUninitialize();
                }
            }
        }
    }

    fn explain(hr: HRESULT) -> String {
        match hr {
            MF_E_UNSUPPORTED_BYTESTREAM_TYPE | MF_E_TOPO_CODEC_NOT_FOUND | MF_E_INVALIDMEDIATYPE | MF_E_UNSUPPORTED_SCHEME
            | MF_E_UNSUPPORTED_FORMAT | MF_E_NO_MORE_TYPES | E_NOTIMPL | E_NOINTERFACE | REGDB_E_CLASSNOTREG => ERR_FORMAT.into(),
            MF_E_INVALIDSTREAMNUMBER => "In questo file non ci sono immagini, solo audio".into(),
            MF_E_INVALID_FILE_FORMAT | MF_E_INVALID_STREAM_DATA | MF_E_INVALID_FORMAT | MF_E_UNEXPECTED | MF_E_END_OF_STREAM
            | MF_E_CANNOT_PARSE_BYTESTREAM | MF_E_ASF_PARSINGINCOMPLETE => {
                ERR_BROKEN.into()
            }
            MF_E_DRM_UNSUPPORTED | MF_E_TOPO_CANNOT_FIND_DECRYPTOR | MF_E_LICENSE_INCORRECT_RIGHTS | MF_E_NO_PMP_HOST => {
                "Questo video è protetto e non si può usare".into()
            }
            E_OUTOFMEMORY => "Non c'è abbastanza memoria per aprire questo video".into(),
            E_ACCESSDENIED => "Windows non mi lascia leggere questo file".into(),
            h if h == ERROR_FILE_NOT_FOUND.to_hresult() || h == ERROR_PATH_NOT_FOUND.to_hresult() => {
                "Il file non c'è più: forse è stato spostato o cancellato".into()
            }
            h if h == ERROR_SHARING_VIOLATION.to_hresult() || h == ERROR_LOCK_VIOLATION.to_hresult() => {
                "Un altro programma sta usando questo file: chiudilo e riprova".into()
            }
            h if h == ERROR_HANDLE_EOF.to_hresult() => ERR_BROKEN.into(),
            h => format!("Windows non riesce ad aprire questo video (codice {:08X}): prova con un MP4", h.0),
        }
    }

    fn err(e: windows::core::Error) -> String {
        explain(e.code())
    }

    /// Come va letto quello che esce dal decoder.
    struct Layout {
        fmt: Fmt,
        h: usize,
        stride: i32,
        min_stride: usize,
    }

    pub struct Mf {
        // l'ordine conta: prima si chiudono gli oggetti, poi la sessione
        sample: Option<IMFSample>,
        reader: IMFSourceReader,
        native: IMFMediaType,
        render: Render,
        layout: Layout,
        info: Info,
        max: (u32, u32),
        processed: bool,
        cur: (f64, f64),
        base: f64, // istante del primo fotogramma: alcuni file non partono da zero
        frame_d: f64,
        has: bool,
        dur: f64,
        _session: Rc<Session>,
    }

    fn u32_of(t: &IMFMediaType, k: &GUID) -> Option<u32> {
        unsafe { t.GetUINT32(k).ok() }
    }
    fn pair(t: &IMFMediaType, k: &GUID) -> Option<(u32, u32)> {
        let v = unsafe { t.GetUINT64(k).ok()? };
        let (a, b) = ((v >> 32) as u32, v as u32);
        (a > 0 && b > 0).then_some((a, b))
    }
    fn aperture(t: &IMFMediaType) -> Option<[usize; 4]> {
        for k in [&MF_MT_MINIMUM_DISPLAY_APERTURE, &MF_MT_GEOMETRIC_APERTURE] {
            // MFVideoArea: due scostamenti (frazione u16, intero i16) e due misure i32
            let mut b = [0u8; 16];
            let mut n = 0u32;
            if unsafe { t.GetBlob(k, &mut b, Some(&mut n)) }.is_ok() && n == 16 {
                let off = |i: usize| i16::from_le_bytes([b[i], b[i + 1]]).max(0) as usize;
                let len = |i: usize| i32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]).max(0) as usize;
                let a = [off(2), off(6), len(8), len(12)];
                if a[2] > 0 && a[3] > 0 {
                    return Some(a);
                }
            }
        }
        None
    }
    /// Parte visibile di un fotogramma w x h: i codec lavorano a blocchi e aggiungono bordi (1080 -> 1088).
    fn visible(cur: &IMFMediaType, native: &IMFMediaType, w: usize, h: usize) -> [usize; 4] {
        let ok = |a: &[usize; 4]| a[0] + a[2] <= w && a[1] + a[3] <= h;
        if let Some(a) = aperture(cur).or_else(|| aperture(native)).filter(ok) {
            return a;
        }
        match pair(native, &MF_MT_FRAME_SIZE) {
            Some((nw, nh)) => {
                let (nw, nh) = (nw as usize, nh as usize);
                if nw <= w && nh <= h && w - nw < 64 && h - nh < 64 { [0, 0, nw, nh] } else { [0, 0, w, h] }
            }
            None => [0, 0, w, h],
        }
    }
    fn pixel_ratio(t: &IMFMediaType) -> f64 {
        let (a, b) = pair(t, &MF_MT_PIXEL_ASPECT_RATIO).unwrap_or((1, 1));
        let r = a as f64 / b as f64;
        if (0.2..5.0).contains(&r) { r } else { 1.0 }
    }
    /// MF dice di quanto l'immagine e' girata in senso antiorario: si raddrizza in senso orario.
    fn turns(t: &IMFMediaType) -> u32 {
        u32_of(t, &MF_MT_VIDEO_ROTATION).unwrap_or(0) / 90 % 4
    }

    impl Mf {
        pub fn open(path: &Path, max: (u32, u32)) -> Result<Mf, String> {
            let session = Rc::new(Session::new()?);
            let full = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
            let url = HSTRING::from(full.as_os_str());
            let force = FORCE.load(Ordering::Relaxed);

            // 1) Direttamente cio' che esce dal decoder (NV12): meno di meta' della RAM di RGB32 e niente conversione
            //    dell'intero fotogramma; colori e riduzione li fa `Render` solo sui fotogrammi mostrati.
            // 2) Se il decoder non lo da', si passa dal processore video di Windows, gia' ridotto se possibile.
            let mut last = ERR_FORMAT.to_string();
            let plans: [(Option<GUID>, &[GUID]); 3] = [
                (None, &[MFVideoFormat_NV12, MFVideoFormat_P010]),
                (Some(MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING), &[MFVideoFormat_NV12, MFVideoFormat_RGB32]),
                (Some(MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING), &[MFVideoFormat_RGB32]),
            ];
            for (i, (flag, formats)) in plans.iter().enumerate() {
                if (i == 0 && force > 0) || (i == 1 && force == 3) {
                    continue;
                }
                let formats = if i == 1 && force == 2 { &formats[1..] } else { *formats };
                let (reader, native) = Self::reader(session.0, &url, flag.as_ref())?;
                for f in formats {
                    match unsafe { Self::choose(session.0, &reader, &native, f, max, i == 1) } {
                        Ok(()) => match Self::start(session.clone(), reader, native, max, i > 0) {
                            Ok(m) => return Ok(m),
                            Err(e) => {
                                last = e;
                                break;
                            }
                        },
                        Err(e) => last = err(e),
                    }
                }
            }
            Err(last)
        }

        fn reader(api: &Api, url: &HSTRING, flag: Option<&GUID>) -> Result<(IMFSourceReader, IMFMediaType), String> {
            unsafe {
                let mut attrs: Option<IMFAttributes> = None;
                if let Some(flag) = flag {
                    (api.attributes)(&mut attrs, 1).ok().map_err(err)?;
                    if let Some(a) = &attrs {
                        a.SetUINT32(flag, 1).map_err(err)?;
                    }
                }
                let raw = attrs.as_ref().map_or(std::ptr::null_mut(), |a| a.as_raw());
                let mut reader: Option<IMFSourceReader> = None;
                let hr = (api.from_url)(PCWSTR(url.as_ptr()), raw, &mut reader);
                if hr.is_err() || reader.is_none() {
                    // Nomi con caratteri strani o estensione sbagliata: si riprova passando il file aperto.
                    reader = None;
                    let mut s: Option<IMFByteStream> = None;
                    let ok = (api.file)(MF_ACCESSMODE_READ, MF_OPENMODE_FAIL_IF_NOT_EXIST, MF_FILEFLAGS_NONE, PCWSTR(url.as_ptr()), &mut s);
                    if let (true, Some(s)) = (ok.is_ok(), s) {
                        let _ = (api.from_stream)(s.as_raw(), raw, &mut reader);
                    }
                }
                let reader = reader.ok_or_else(|| explain(if hr.is_err() { hr } else { MF_E_INVALIDMEDIATYPE }))?;
                let _ = reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false);
                reader.SetStreamSelection(VIDEO, true).map_err(err)?;
                let native = reader.GetNativeMediaType(VIDEO, 0).map_err(err)?;
                Ok((reader, native))
            }
        }

        unsafe fn choose(api: &Api, reader: &IMFSourceReader, native: &IMFMediaType, f: &GUID, max: (u32, u32), resize: bool) -> windows::core::Result<()> {
            let make = || -> windows::core::Result<IMFMediaType> {
                let mut t: Option<IMFMediaType> = None;
                (api.media_type)(&mut t).ok()?;
                let t = t.ok_or(windows::core::Error::from(MF_E_INVALIDMEDIATYPE))?;
                t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                t.SetGUID(&MF_MT_SUBTYPE, f)?;
                Ok(t)
            };
            if let (true, 0, Some((w, h))) = (resize, turns(native), pair(native, &MF_MT_FRAME_SIZE)) {
                let (ow, oh) = fit(w as f64 * pixel_ratio(native), h as f64, max);
                let (ow, oh) = (ow.next_multiple_of(2), oh.next_multiple_of(2));
                if ow < w as usize {
                    let t = make()?;
                    t.SetUINT64(&MF_MT_FRAME_SIZE, (ow as u64) << 32 | oh as u64)?;
                    t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, 1 << 32 | 1)?;
                    if reader.SetCurrentMediaType(VIDEO, None, &t).is_ok() {
                        return Ok(());
                    }
                }
            }
            reader.SetCurrentMediaType(VIDEO, None, &make()?)
        }

        fn start(session: Rc<Session>, reader: IMFSourceReader, native: IMFMediaType, max: (u32, u32), processed: bool) -> Result<Mf, String> {
            let dur = unsafe { reader.GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE.0 as u32, &MF_PD_DURATION) }
                .ok()
                .and_then(|v| u64::try_from(&v).ok())
                .filter(|&d| d > 0 && d < i64::MAX as u64)
                .map_or(f64::INFINITY, |d| d as f64 / 1e7);
            let frame_d = pair(&native, &MF_MT_FRAME_RATE).map_or(1.0 / 30.0, |(a, b)| (b as f64 / a as f64).clamp(0.001, 10.0));
            let (layout, render, info) = Self::layout(&reader, &native, max, processed)?;
            let mut m = Mf {
                sample: None,
                reader,
                native,
                render,
                layout,
                info: Info { dur: if dur.is_finite() { dur as f32 } else { 0.0 }, ..info },
                max,
                processed,
                cur: (0.0, frame_d),
                base: 0.0,
                frame_d,
                has: false,
                dur,
                _session: session,
            };
            // Il primo fotogramma si legge subito: se il file non va lo si scopre qui.
            if !unsafe { m.read() }.unwrap_or(false) {
                return Err("Windows non riesce a leggere questo video: è rovinato o ha un formato insolito. Prova con un MP4 (H.264)".into());
            }
            m.base = m.cur.0;
            m.cur.0 = 0.0;
            Ok(m)
        }

        /// Legge il formato d'uscita attuale (puo' cambiare anche a meta' video).
        fn layout(reader: &IMFSourceReader, native: &IMFMediaType, max: (u32, u32), processed: bool) -> Result<(Layout, Render, Info), String> {
            let t = unsafe { reader.GetCurrentMediaType(VIDEO) }.map_err(err)?;
            let sub = unsafe { t.GetGUID(&MF_MT_SUBTYPE) }.map_err(err)?;
            let (w, h) = pair(&t, &MF_MT_FRAME_SIZE).ok_or(ERR_FORMAT)?;
            if w > 16384 || h > 16384 {
                return Err("Questo video è troppo grande".into());
            }
            let (w, h) = (w as usize, h as usize);
            let (fmt, min_stride) = match sub {
                MFVideoFormat_NV12 => (Fmt::Nv12, w.next_multiple_of(2)),
                MFVideoFormat_P010 => (Fmt::P010, w.next_multiple_of(2) * 2),
                MFVideoFormat_RGB32 => (Fmt::Bgrx, w * 4),
                _ => return Err(ERR_FORMAT.into()),
            };
            // RGB32 senza indicazioni e' capovolto per tradizione di Windows.
            let stride = match u32_of(&t, &MF_MT_DEFAULT_STRIDE).map(|s| s as i32) {
                Some(s) if s != 0 => s,
                _ if fmt == Fmt::Bgrx => -(min_stride as i32),
                _ => min_stride as i32,
            };
            let crop = visible(&t, native, w, h);

            let (nw, nh) = pair(native, &MF_MT_FRAME_SIZE).map_or((w, h), |(a, b)| (a as usize, b as usize));
            let mut turn = turns(native);
            if processed && turn > 0 {
                // Il processore video potrebbe averlo gia' raddrizzato.
                let swapped = turn % 2 == 1 && nw != nh && (w > h) != (nw > nh);
                if swapped || u32_of(&t, &MF_MT_VIDEO_ROTATION) == Some(0) {
                    turn = 0;
                }
            }
            // Misure vere: quelle del file, non quelle eventualmente ridotte dal processore.
            let src = if processed { visible(native, native, nw, nh) } else { crop };
            let par = pixel_ratio(if pair(&t, &MF_MT_PIXEL_ASPECT_RATIO).is_some() && !processed { &t } else { native });
            let real = (src[2] as f64 * par, src[3] as f64);
            let swap = |a: f64, b: f64, yes: bool| if yes { (b, a) } else { (a, b) };
            let (iw, ih) = swap(real.0, real.1, turns(native) % 2 == 1);
            let info = Info { w: iw.round() as u32, h: ih.round() as u32, dur: 0.0 };
            let shown = swap(iw, ih, turn % 2 == 1);

            let pick = |k: &GUID| u32_of(&t, k).filter(|&v| v != 0).or_else(|| u32_of(native, k)).unwrap_or(0) as i32;
            let (kr, kb) = match MFVideoTransferMatrix(pick(&MF_MT_YUV_MATRIX)) {
                MFVideoTransferMatrix_BT709 => (0.2126, 0.0722),
                MFVideoTransferMatrix_BT601 => (0.299, 0.114),
                MFVideoTransferMatrix_SMPTE240M => (0.212, 0.087),
                MFVideoTransferMatrix_BT2020_10 | MFVideoTransferMatrix_BT2020_12 => (0.2627, 0.0593),
                _ if nh.min(nw) >= 720 => (0.2126, 0.0722),
                _ => (0.299, 0.114),
            };
            let full = pick(&MF_MT_VIDEO_NOMINAL_RANGE) == MFNominalRange_0_255.0;
            let render = Render::new(fmt, crop, shown, max, turn, Matrix::new(kr, kb, full));
            Ok((Layout { fmt, h, stride, min_stride }, render, info))
        }

        unsafe fn read(&mut self) -> Result<bool, String> {
            for _ in 0..2000 {
                let (mut flags, mut time, mut sample) = (0u32, 0i64, None);
                self.reader.ReadSample(VIDEO, 0, None, Some(&mut flags), Some(&mut time), Some(&mut sample)).map_err(err)?;
                if flags & MF_SOURCE_READERF_ERROR.0 as u32 != 0 {
                    return Err(ERR_BROKEN.into());
                }
                if flags & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32 != 0 {
                    let (layout, render, info) = Self::layout(&self.reader, &self.native, self.max, self.processed)?;
                    (self.layout, self.render) = (layout, render);
                    self.info = Info { dur: self.info.dur, ..info };
                }
                if let Some(s) = sample {
                    let d = s.GetSampleDuration().ok().filter(|&d| d > 0).map_or(self.frame_d, |d| d as f64 / 1e7);
                    self.cur = (time as f64 / 1e7 - self.base, d.min(10.0));
                    self.sample = Some(s);
                    self.has = true;
                    return Ok(true);
                }
                if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                    return Ok(false);
                }
            }
            Ok(false)
        }
    }

    impl Source for Mf {
        fn info(&self) -> Info {
            self.info
        }
        fn dur(&self) -> f64 {
            self.dur
        }
        fn cur(&self) -> (f64, f64) {
            self.cur
        }
        fn has(&self) -> bool {
            self.has
        }
        fn advance(&mut self) -> Result<bool, String> {
            unsafe { self.read() }
        }
        fn rewind(&mut self, t: f64) -> Result<(), String> {
            self.has = false;
            // Senza aggiungere `base`: meglio arrivare un filo prima e proseguire che saltare dei fotogrammi.
            let to = PROPVARIANT::from((t * 1e7) as i64);
            unsafe { self.reader.SetCurrentPosition(&GUID::zeroed(), &to) }.map_err(err)
        }

        fn draw(&mut self, out: &mut Vec<u8>) -> Result<(usize, usize), String> {
            let s = self.sample.as_ref().ok_or(ERR_BROKEN)?;
            let l = &self.layout;
            unsafe {
                let one = s.GetBufferCount().map_err(err)? == 1;
                let buf = if one { s.GetBufferByIndex(0) } else { s.ConvertToContiguousBuffer() }.map_err(err)?;
                // Di solito la memoria del decoder si legge sul posto, col suo passo vero.
                if let Ok(b) = buf.cast::<IMF2DBuffer2>() {
                    let (mut row, mut pitch, mut start, mut len) = (std::ptr::null_mut(), 0i32, std::ptr::null_mut(), 0u32);
                    if b.Lock2DSize(MF2DBuffer_LockFlags_Read, &mut row, &mut pitch, &mut start, &mut len).is_ok() {
                        let r = if start.is_null() || (row as usize) < start as usize || pitch == 0 {
                            Err(ERR_BROKEN.to_string())
                        } else {
                            let data = std::slice::from_raw_parts(start, len as usize);
                            let pic = Pic { data, first: row as usize - start as usize, pitch: pitch as isize, rows: chroma_row(l, pitch.unsigned_abs() as usize, data.len()) };
                            self.render.draw(&pic, out)
                        };
                        let _ = b.Unlock2D();
                        return r;
                    }
                }
                let (mut ptr, mut len) = (std::ptr::null_mut(), 0u32);
                buf.Lock(&mut ptr, None, Some(&mut len)).map_err(err)?;
                let r = if ptr.is_null() {
                    Err(ERR_BROKEN.to_string())
                } else {
                    let data = std::slice::from_raw_parts(ptr, len as usize);
                    let total = |p: usize| if l.fmt == Fmt::Bgrx { p * l.h } else { p * l.h * 3 / 2 };
                    let mut p = (l.stride.unsigned_abs() as usize).max(l.min_stride);
                    if total(p) > data.len() {
                        p = l.min_stride;
                    }
                    let (first, pitch) = if l.stride < 0 { (p * l.h.saturating_sub(1), -(p as isize)) } else { (0, p as isize) };
                    self.render.draw(&Pic { data, first, pitch, rows: chroma_row(l, p, data.len()) }, out)
                };
                let _ = buf.Unlock();
                r
            }
        }
    }

    /// Riga dove comincia il colore: dopo le righe di luce, arrotondate a pari se c'e' posto.
    fn chroma_row(l: &Layout, pitch: usize, len: usize) -> usize {
        let even = l.h.next_multiple_of(2);
        if pitch * (even + even / 2) <= len { even } else { l.h }
    }
}

#[cfg(windows)]
#[doc(hidden)]
#[allow(unused_imports)] // solo per il programma di prova
pub use mf::FORCE;

#[cfg(test)]
mod prove {
    use super::*;

    /// Quattro angoli colorati: rosso, verde / blu, bianco (16x8 dentro un fotogramma 32x16 con bordo verde acido).
    fn nv12(pitch: usize) -> (Vec<u8>, usize) {
        let (rows, mut d) = (16, vec![0u8; pitch * 24]);
        let yuv = [(63u8, 102u8, 240u8), (173, 42, 26), (32, 240, 118), (235, 128, 128)]; // BT.709 limitato
        for y in 0..8 {
            for x in 0..16 {
                let c = yuv[(y / 4) * 2 + x / 8];
                d[y * pitch + x] = c.0;
                let uv = (rows + y / 2) * pitch + x / 2 * 2;
                (d[uv], d[uv + 1]) = (c.1, c.2);
            }
        }
        (d, rows)
    }
    const R: [u8; 3] = [255, 0, 0];
    const G: [u8; 3] = [0, 255, 0];
    const B: [u8; 3] = [0, 0, 255];
    const W: [u8; 3] = [255, 255, 255];

    fn corners(out: &[u8], w: usize, h: usize) -> Vec<[u8; 3]> {
        [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)].iter().map(|&(x, y)| {
            let i = (y * w + x) * 4;
            assert_eq!(out[i + 3], 255);
            [out[i], out[i + 1], out[i + 2]]
        }).collect()
    }
    fn near(a: &[[u8; 3]], b: [[u8; 3]; 4]) {
        for (a, b) in a.iter().zip(b) {
            assert!(a.iter().zip(b).all(|(&a, b)| a.abs_diff(b) <= 3), "{a:?} invece di {b:?}");
        }
    }

    #[test]
    fn rotazioni_colori_ritaglio() {
        let m = Matrix::new(0.2126, 0.0722, false);
        let (d, rows) = nv12(40);
        // 90 antiorario nel file = si raddrizza in senso orario: in alto a sinistra finisce l'angolo in basso a sinistra
        for (turns, want, size) in [(0, [R, G, B, W], (16, 8)), (1, [B, R, W, G], (8, 16)), (2, [W, B, G, R], (16, 8)), (3, [G, W, R, B], (8, 16))] {
            for max in [(99, 99), (if turns % 2 == 1 { 4 } else { 8 }, 99)] {
                let mut r = Render::new(Fmt::Nv12, [0, 0, 16, 8], (16.0, 8.0), max, turns, m);
                let mut out = Vec::new();
                let (w, h) = r.draw(&Pic { data: &d, first: 0, pitch: 40, rows }, &mut out).unwrap();
                assert_eq!((w, h), if max.0 == 99 { size } else { (size.0 / 2, size.1 / 2) });
                near(&corners(&out, w, h), want);
            }
        }
    }

    #[test]
    fn bgrx_capovolto_e_p010() {
        // riga 0 in fondo alla memoria (stride negativo)
        let mut d = vec![0u8; 4 * 4 * 2];
        for (i, c) in [B, W, R, G].iter().enumerate() {
            let at = (i / 2) * 16 + (i % 2) * 8;
            for k in [0, 4] {
                d[at + k..at + k + 3].copy_from_slice(&[c[2], c[1], c[0]]);
            }
        }
        let mut out = Vec::new();
        let mut r = Render::new(Fmt::Bgrx, [0, 0, 4, 2], (4.0, 2.0), (4, 2), 0, Matrix::default());
        let (w, h) = r.draw(&Pic { data: &d, first: 16, pitch: -16, rows: 2 }, &mut out).unwrap();
        near(&corners(&out, w, h), [R, G, B, W]);

        let (d8, rows) = nv12(16);
        let d10: Vec<u8> = d8.iter().flat_map(|&b| [0, b]).collect();
        let mut r = Render::new(Fmt::P010, [0, 0, 16, 8], (16.0, 8.0), (16, 8), 0, Matrix::new(0.2126, 0.0722, false));
        let (w, h) = r.draw(&Pic { data: &d10, first: 0, pitch: 32, rows }, &mut out).unwrap();
        near(&corners(&out, w, h), [R, G, B, W]);
    }

    #[test]
    fn memoria_troppo_corta_non_rompe() {
        let (d, rows) = nv12(40);
        for n in [0, 1, 100, 700, 800] {
            let mut r = Render::new(Fmt::Nv12, [0, 0, 16, 8], (16.0, 8.0), (16, 8), 1, Matrix::default());
            assert!(r.draw(&Pic { data: &d[..n.min(d.len())], first: 0, pitch: 40, rows }, &mut Vec::new()).is_err() || n == 800);
        }
    }

    #[test]
    fn pesi_sempre_256() {
        for (n_in, n_out) in [(1920, 1280), (1920, 1919), (3840, 7), (10000, 1), (1, 1), (540, 1080), (1, 5), (853, 640)] {
            let a = Axis::new(0.0, n_in as f64, 0, n_in, n_out);
            for &t in &a.taps {
                assert_eq!(a.weights(t).iter().map(|&w| w as u32).sum::<u32>(), 256);
                assert!((t.0 + t.2) as usize <= n_in, "{n_in} {n_out} {t:?}");
            }
        }
    }

    #[test]
    fn taglio_sempre_sensato() {
        for s in [0.0, -1.0, 5.0, 99.0, f32::NAN, f32::INFINITY] {
            for e in [0.0, -1.0, 2.0, 5.0, 99.0, f32::NAN] {
                for v in [0.0, 1.0, 9.0, f32::NAN] {
                    for d in [0.04, 6.0, f64::INFINITY] {
                        let c = norm(Trim { start: s, end: e, speed: v }, d);
                        assert!(c.start >= 0.0 && c.start < d && c.end > c.start + 0.09 && (0.25..=2.0).contains(&c.speed));
                    }
                }
            }
        }
    }
}
