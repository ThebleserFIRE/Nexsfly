//! Mini player con trasparenza vera su Windows, qualunque scheda video.
//!
//! Il contesto OpenGL di alcuni portatili (NVIDIA Optimus) ignora la trasparenza: fuori dagli angoli
//! arrotondati resta nero. Qui il disegno di egui finisce in un framebuffer RGBA8 nostro ([`Canvas`]),
//! viene letto e mostrato da una seconda finestra, la "vetrina", con alfa per pixel
//! (`UpdateLayeredWindow`): la compone Windows, OpenGL non c'entra piu'. La finestra di egui resta
//! sotto, con opacita' 1/255: non si vede ma riceve ancora tutti i clic.
//!
//! Uso in `App::update` (vedi `main.rs`):
//! ```ignore
//! self.canvas.begin(ctx, &self.overlay);      // PRIMA di disegnare qualunque cosa
//! ... tutta l'interfaccia ...
//! self.canvas.end(ctx, &self.overlay);        // DOPO tutto il resto
//! ```
//! `enter` e `leave` si chiamano nello stesso fotogramma in cui si mandano i `ViewportCommand`
//! (Decorations, InnerSize, ...), nell'ordine che si vuole. Gli aggiornamenti seguenti li gestisce il modulo.
//!
//! REGOLA per le altre callback OpenGL dell'app: chi cambia framebuffer deve rimettere quello che ha
//! trovato, con [`bound`], e NON `painter.intermediate_fbo()` (che in egui_glow 0.33 e' sempre `None`,
//! cioe' lo schermo: da li' in poi il disegno non arriverebbe piu' alla vetrina).

use eframe::glow::{self, HasContext as _};
use eframe::{egui, egui_glow};
use std::sync::{Arc, Mutex, MutexGuard};

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/* ------------------------------------------------------------------ */
/* parte comune                                                       */
/* ------------------------------------------------------------------ */

/// La vetrina. Su sistemi diversi da Windows non fa nulla.
pub struct Overlay(Arc<sys::Shared>);

impl Default for Overlay {
    fn default() -> Self {
        Self::new()
    }
}

impl Overlay {
    /// Non crea nessuna finestra e nessun thread finche' non si chiama `enter`.
    pub fn new() -> Overlay {
        Overlay(Arc::new(sys::Shared::default()))
    }
    /// Dal thread della UI. La finestra principale diventa invisibile subito; la vetrina compare col
    /// primo fotogramma della misura giusta.
    pub fn enter(&self, hwnd: isize) {
        sys::enter(&self.0, hwnd)
    }
    #[allow(dead_code)]
    /// `px`: RGBA premoltiplicato letto con glReadPixels (riga 0 in basso), misure in pixel fisici.
    pub fn present(&self, w: u32, h: u32, px: Vec<u8>) {
        sys::present(&self.0, w, h, px)
    }
    /// Un buffer gia' usato, da riempire di nuovo.
    #[allow(dead_code)]
    pub fn recycle(&self) -> Option<Vec<u8>> {
        sys::recycle(&self.0)
    }
    /// Dal thread della UI. `active` diventa subito falso; la finestra principale torna visibile dopo il
    /// primo fotogramma intero disegnato alla misura nuova (al massimo 0,4 s), poi sparisce la vetrina.
    pub fn leave(&self) {
        sys::leave(&self.0)
    }
    pub fn active(&self) -> bool {
        sys::active(&self.0)
    }
    /// Vero se la vetrina non funziona su questo PC e si usa il ripiego (finestra ritagliata, bordi netti).
    #[allow(dead_code)]
    pub fn fallback(&self) -> bool {
        sys::fallback(&self.0)
    }
    /// Solo per le prove: finge che UpdateLayeredWindow fallisca. Da chiamare prima di `enter`.
    #[doc(hidden)]
    #[allow(dead_code)]
    pub fn break_for_test(&self) {
        sys::break_for_test(&self.0)
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        sys::close(&self.0)
    }
}

/// HWND della finestra di eframe; `None` sugli altri sistemi.
pub fn hwnd(frame: &eframe::Frame) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
    match frame.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

/// Legge i pixel (RGBA premoltiplicato, riga 0 in basso) dal framebuffer collegato in questo momento.
///
/// Con [`Canvas`] non serve chiamarla a mano. Chi la usa da solo sul back buffer deve sapere che:
/// - va chiamata nell'ULTIMA callback del fotogramma: egui disegna le forme in ordine di livello
///   (Background, Middle, Foreground, Tooltip, Debug) e dentro il livello in ordine di inserimento, quindi
///   la callback va aggiunta con `ctx.layer_painter(egui::LayerId::debug())` come ultima cosa di `update`.
///   In un pannello normale girerebbe prima di menu, popup e suggerimenti;
/// - se il back buffer non ha bit di alfa (vedi [`alpha_bits`]) l'alfa letta e' sempre 255 e gli angoli
///   restano neri. E' lo stesso difetto che si vuole evitare, per questo la via principale e' `Canvas`.
///
/// # Safety
/// Il contesto deve essere corrente su questo thread e `w`x`h` deve stare nel framebuffer.
pub unsafe fn grab(gl: &glow::Context, w: u32, h: u32, buf: &mut Vec<u8>) {
    buf.resize(w as usize * h as usize * 4, 0);
    if buf.is_empty() {
        return;
    }
    gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
    gl.pixel_store_i32(glow::PACK_ALIGNMENT, 4);
    gl.pixel_store_i32(glow::PACK_ROW_LENGTH, 0);
    gl.pixel_store_i32(glow::PACK_SKIP_ROWS, 0);
    gl.pixel_store_i32(glow::PACK_SKIP_PIXELS, 0);
    gl.read_pixels(0, 0, w as i32, h as i32, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(buf)));
}

/// Il framebuffer collegato adesso: da salvare prima di usarne un altro e da rimettere alla fine.
///
/// # Safety
/// Il contesto deve essere corrente su questo thread.
#[allow(dead_code)]
pub unsafe fn bound(gl: &glow::Context) -> Option<glow::Framebuffer> {
    gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING)
}

/// Bit di alfa del framebuffer collegato adesso (0 = trasparenza impossibile da li'). Solo diagnostica.
///
/// # Safety
/// Il contesto deve essere corrente su questo thread.
#[allow(dead_code)]
pub unsafe fn alpha_bits(gl: &glow::Context) -> i32 {
    let at = if bound(gl).is_some() { glow::COLOR_ATTACHMENT0 } else { glow::BACK_LEFT };
    let n = gl.get_framebuffer_attachment_parameter_i32(glow::DRAW_FRAMEBUFFER, at, glow::FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE);
    while gl.get_error() != glow::NO_ERROR {}
    n
}

#[derive(Default)]
struct Fbo {
    id: Option<(glow::Framebuffer, glow::Renderbuffer, u32, u32)>,
    begun: bool,  // begin() chiamata in questo update
    skip: bool,   // cancel() chiamata dopo begin(): questo fotogramma va dritto sullo schermo
    bound: bool,  // il nostro framebuffer e' collegato
    broken: bool, // niente FBO su questa scheda: si legge il back buffer
}

impl Fbo {
    unsafe fn bind(&mut self, gl: &glow::Context, w: u32, h: u32) {
        if self.id.is_some_and(|f| (f.2, f.3) != (w, h)) {
            self.free(gl);
        }
        if self.id.is_none() && !self.broken {
            if let (Ok(f), Ok(r)) = (gl.create_framebuffer(), gl.create_renderbuffer()) {
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(r));
                gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, w as i32, h as i32);
                gl.bind_renderbuffer(glow::RENDERBUFFER, None);
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f));
                gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(r));
                self.id = Some((f, r, w, h));
                if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
                    gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                    self.free(gl);
                    self.broken = true;
                }
            } else {
                self.broken = true;
            }
        }
        if let Some(f) = self.id {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f.0));
            gl.disable(glow::SCISSOR_TEST); // lo riaccende egui dopo ogni callback
            gl.color_mask(true, true, true, true);
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            self.bound = true;
        }
    }
    unsafe fn free(&mut self, gl: &glow::Context) {
        if let Some((f, r, ..)) = self.id.take() {
            gl.delete_framebuffer(f);
            gl.delete_renderbuffer(r);
        }
    }
}

/// Il framebuffer RGBA8 in cui egui disegna il mini player: ha sempre l'alfa, qualunque sia il contesto.
///
/// Funziona perche' `egui_glow::Painter` non tocca mai il framebuffer collegato durante il disegno: la
/// prima callback collega il nostro, l'ultima lo legge, lo copia sullo schermo (serve al ripiego e
/// all'anteprima nella barra delle applicazioni) e rimette quello di prima.
#[derive(Clone, Default)]
pub struct Canvas(Arc<Mutex<Fbo>>);

impl Canvas {
    /// Prima cosa di `update`, prima di qualunque pannello. Se la vetrina non e' attiva non fa nulla.
    pub fn begin(&self, ctx: &egui::Context, ov: &Overlay) {
        let on = ov.active();
        { let mut f = lock(&self.0); (f.begun, f.skip) = (on, false); }
        if on {
            let me = self.0.clone();
            self.add(ctx, egui::LayerId::background(), move |i, p| unsafe {
                let [w, h] = i.screen_size_px;
                let mut f = lock(&me);
                if w > 0 && h > 0 && !f.skip {
                    f.bind(p.gl(), w, h);
                }
            });
        }
    }
    /// Da chiamare con `leave`: il resto di questo fotogramma e' gia' la schermata grande e non passa dal mini player.
    pub fn cancel(&self) {
        let mut f = lock(&self.0);
        (f.begun, f.skip) = (false, true);
    }
    /// Ultima cosa di `update`, dopo popup, menu e suggerimenti.
    pub fn end(&self, ctx: &egui::Context, ov: &Overlay) {
        if !std::mem::take(&mut lock(&self.0).begun) {
            return; // enter() chiamata a meta' di questo fotogramma: si parte dal prossimo
        }
        let (me, sh) = (self.0.clone(), ov.0.clone());
        self.add(ctx, egui::LayerId::debug(), move |i, p| unsafe {
            let gl: &glow::Context = p.gl();
            let mut f = lock(&me);
            let [w, h] = i.screen_size_px;
            if w == 0 || h == 0 {
                return;
            }
            let fbo = if f.bound { f.id } else { None };
            if let Some(x) = fbo {
                debug_assert!(bound(gl) == Some(x.0), "overlay: una callback ha cambiato framebuffer senza rimetterlo (usa overlay::bound)");
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(x.0));
            }
            let mut px = sys::recycle(&sh).unwrap_or_default();
            grab(gl, w, h, &mut px);
            sys::present(&sh, w, h, px);
            if let Some(x) = fbo {
                gl.disable(glow::SCISSOR_TEST);
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(x.0));
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None);
                gl.blit_framebuffer(0, 0, w as i32, h as i32, 0, 0, w as i32, h as i32, glow::COLOR_BUFFER_BIT, glow::NEAREST);
                gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                f.bound = false;
            }
        });
    }
    /// Libera la memoria video (facoltativo: per esempio dopo `leave`, in `on_exit`).
    ///
    /// # Safety
    /// Il contesto deve essere corrente su questo thread.
    #[allow(dead_code)]
    pub unsafe fn free(&self, gl: &glow::Context) {
        lock(&self.0).free(gl)
    }
    fn add(&self, ctx: &egui::Context, layer: egui::LayerId, f: impl Fn(egui::PaintCallbackInfo, &egui_glow::Painter) + Send + Sync + 'static) {
        let rect = ctx.viewport_rect();
        ctx.layer_painter(layer).with_clip_rect(rect).add(egui::PaintCallback { rect, callback: Arc::new(egui_glow::CallbackFn::new(f)) });
    }
}

/* ------------------------------------------------------------------ */
/* altri sistemi                                                      */
/* ------------------------------------------------------------------ */

#[cfg(not(windows))]
mod sys {
    use std::sync::Arc;
    #[derive(Default)]
    pub struct Shared;
    pub fn enter(_: &Arc<Shared>, _: isize) {}
    pub fn present(_: &Arc<Shared>, _: u32, _: u32, _: Vec<u8>) {}
    pub fn recycle(_: &Arc<Shared>) -> Option<Vec<u8>> {
        None
    }
    pub fn leave(_: &Arc<Shared>) {}
    pub fn active(_: &Arc<Shared>) -> bool {
        false
    }
    pub fn fallback(_: &Arc<Shared>) -> bool {
        false
    }
    pub fn break_for_test(_: &Arc<Shared>) {}
    pub fn close(_: &Arc<Shared>) {}
}

/* ------------------------------------------------------------------ */
/* Windows                                                            */
/* ------------------------------------------------------------------ */

// Chi fa cosa:
// - il thread della UI possiede la principale: solo lui le cambia stile, opacita' e ritaglio. Un gancio
//   sulla sua WndProc (`hook`) riceve le richieste del thread della vetrina e gli dice quando si muove;
// - il thread della vetrina possiede la vetrina e legge soltanto la posizione della principale. Non manda
//   mai messaggi bloccanti alla UI, quindi i due non possono aspettarsi a vicenda.
//
// winit 0.30: `set_window_level`, `set_decorations`, `set_resizable`, `set_visible`... passano tutte da
// `WindowFlags::apply_diff`, che riscrive per intero GWL_EXSTYLE con `SetWindowLongW` e non conosce
// WS_EX_LAYERED (lo mette solo con `set_cursor_hittest(false)`): lo stile sparirebbe e la principale
// tornerebbe visibile per un attimo. Il gancio lo rimette dentro WM_STYLECHANGING, cioe' prima che il
// cambio avvenga: l'opacita' non si perde mai. Il thread controlla comunque a ogni giro.
#[cfg(windows)]
mod sys {
    use super::lock;
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU8, Ordering::SeqCst};
    use std::sync::{Arc, Mutex, OnceLock};
    use std::time::{Duration, Instant};
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::*;
    use windows::Win32::Graphics::{Dwm::*, Gdi::*};
    use windows::Win32::UI::WindowsAndMessaging::*;

    const IDLE: u8 = 0; // finestra normale
    const ACTIVE: u8 = 1; // vetrina in uso
    const LEAVING: u8 = 2; // leave() chiamata, la principale e' ancora invisibile
    const RESTORED: u8 = 3; // principale di nuovo visibile, la vetrina sta per sparire

    // richieste dal thread della vetrina al gancio (wparam)
    const ASK_RESTORE: usize = 1;
    const ASK_STRIP: usize = 2;
    const ASK_FALLBACK: usize = 3;
    const ASK_REASSERT: usize = 4;

    const PROP: PCWSTR = w!("Nexsfly.Vetrina");
    const PROP_ORIG: PCWSTR = w!("Nexsfly.Vetrina.Proc");

    type Frame = (i32, i32, Vec<u8>);

    #[derive(Default)]
    struct Slot {
        frame: Option<Frame>,
        free: Vec<Vec<u8>>,
    }
    #[derive(Default)]
    pub struct Shared {
        phase: AtomicU8,
        epoch: AtomicU32, // cambia a ogni enter()
        main: AtomicIsize,
        view: AtomicIsize,
        paints: AtomicU32,
        drawn: Mutex<(i32, i32)>, // misura dell'ultimo fotogramma arrivato
        started: AtomicBool,
        quit: AtomicBool,
        fallback: AtomicBool,
        fake_fail: AtomicBool,
        slot: Mutex<Slot>,
        left: Mutex<Option<Instant>>,
        region: Mutex<Vec<RECT>>,
    }

    fn h(x: isize) -> HWND {
        HWND(x as *mut c_void)
    }
    fn ask_id() -> u32 {
        static ID: OnceLock<u32> = OnceLock::new();
        *ID.get_or_init(|| unsafe { RegisterWindowMessageW(w!("Nexsfly.Vetrina.Ask")) })
    }
    impl Shared {
        fn phase(&self) -> u8 {
            self.phase.load(SeqCst)
        }
        fn wake(&self) {
            let v = self.view.load(SeqCst);
            if v != 0 {
                unsafe { _ = PostMessageW(Some(h(v)), WM_NULL, WPARAM(0), LPARAM(0)) };
            }
        }
        fn ask(&self, what: usize) {
            unsafe { _ = PostMessageW(Some(h(self.main.load(SeqCst))), ask_id(), WPARAM(what), LPARAM(0)) };
        }
        fn give(&self, v: Vec<u8>) {
            let mut s = lock(&self.slot);
            if s.free.len() < 3 {
                s.free.push(v);
            }
        }
    }

    pub fn active(s: &Arc<Shared>) -> bool {
        s.phase() == ACTIVE
    }
    pub fn fallback(s: &Arc<Shared>) -> bool {
        s.fallback.load(SeqCst)
    }
    pub fn break_for_test(s: &Arc<Shared>) {
        s.fake_fail.store(true, SeqCst)
    }
    pub fn recycle(s: &Arc<Shared>) -> Option<Vec<u8>> {
        lock(&s.slot).free.pop()
    }
    pub fn present(s: &Arc<Shared>, w: u32, h: u32, px: Vec<u8>) {
        if !active(s) || w == 0 || h == 0 || px.len() < w as usize * h as usize * 4 {
            return s.give(px);
        }
        *lock(&s.drawn) = (w as i32, h as i32);
        let old = lock(&s.slot).frame.replace((w as i32, h as i32, px));
        if let Some(o) = old {
            s.give(o.2);
        }
        if fallback(s) {
            s.ask(ASK_FALLBACK);
        } else {
            s.wake();
        }
    }

    pub fn enter(s: &Arc<Shared>, hwnd: isize) {
        unsafe {
            if hwnd == 0 || !IsWindow(Some(h(hwnd))).as_bool() {
                return;
            }
            let old = s.main.load(SeqCst);
            if old != hwnd && s.phase() != IDLE {
                normal(s, h(old));
            }
            if s.phase() == ACTIVE {
                return;
            }
            install(s, h(hwnd));
            s.main.store(hwnd, SeqCst);
            s.fallback.store(false, SeqCst);
            lock(&s.slot).frame = None;
            *lock(&s.drawn) = (0, 0);
            s.paints.store(0, SeqCst);
            s.epoch.fetch_add(1, SeqCst);
            s.phase.store(ACTIVE, SeqCst); // prima dello stile: da qui il gancio lo difende
            ghost(h(hwnd));
            if !s.started.swap(true, SeqCst) {
                let me = s.clone();
                if std::thread::Builder::new().name("vetrina".into()).spawn(move || run(me)).is_err() {
                    s.started.store(false, SeqCst);
                    s.fallback.store(true, SeqCst);
                    s.ask(ASK_FALLBACK);
                }
            }
            s.wake();
        }
    }

    pub fn leave(s: &Arc<Shared>) {
        if s.phase() != ACTIVE {
            return;
        }
        let m = h(s.main.load(SeqCst));
        unsafe {
            if fallback(s) {
                return normal(s, m);
            }
            s.paints.store(0, SeqCst);
            *lock(&s.left) = Some(Instant::now());
            s.phase.store(LEAVING, SeqCst);
            _ = RedrawWindow(Some(m), None, None, RDW_INTERNALPAINT);
        }
        s.wake();
    }

    pub fn close(s: &Arc<Shared>) {
        // Di solito succede mentre l'app si chiude: la principale resta invisibile e la vetrina ferma
        // finche' la finestra non viene distrutta, cosi' non si vede nessun lampo.
        leave(s);
        s.quit.store(true, SeqCst);
        s.wake();
    }

    /* ---- principale: tutto dal thread della UI ---- */

    unsafe fn dwm(m: HWND, what: DWMWINDOWATTRIBUTE, v: u32) {
        _ = DwmSetWindowAttribute(m, what, &v as *const u32 as *const c_void, 4);
    }
    /// Invisibile ma cliccabile.
    unsafe fn ghost(m: HWND) {
        let ex = GetWindowLongPtrW(m, GWL_EXSTYLE);
        if ex & WS_EX_LAYERED.0 as isize == 0 {
            SetWindowLongPtrW(m, GWL_EXSTYLE, ex | WS_EX_LAYERED.0 as isize);
        }
        _ = SetLayeredWindowAttributes(m, COLORREF(0), 1, LWA_ALPHA);
        // niente filo di bordo ne' angoli di Windows 11 attorno al rettangolo invisibile
        dwm(m, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE);
        dwm(m, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND.0 as u32);
    }
    /// Di nuovo opaca, ma ancora "layered": lo stile si toglie quando la vetrina e' sparita.
    unsafe fn opaque(s: &Shared, m: HWND) {
        _ = SetLayeredWindowAttributes(m, COLORREF(0), 255, LWA_ALPHA);
        dwm(m, DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT);
        dwm(m, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT.0 as u32);
        s.phase.store(RESTORED, SeqCst);
        s.wake();
    }
    unsafe fn strip(m: HWND) {
        let ex = GetWindowLongPtrW(m, GWL_EXSTYLE);
        if ex & WS_EX_LAYERED.0 as isize != 0 {
            SetWindowLongPtrW(m, GWL_EXSTYLE, ex & !(WS_EX_LAYERED.0 as isize));
            _ = RedrawWindow(Some(m), None, None, RDW_INVALIDATE | RDW_ERASE | RDW_FRAME | RDW_ALLCHILDREN | RDW_INTERNALPAINT);
        }
    }
    /// Tutto normale subito, senza passaggi.
    unsafe fn normal(s: &Shared, m: HWND) {
        s.phase.store(IDLE, SeqCst);
        if IsWindow(Some(m)).as_bool() {
            _ = SetLayeredWindowAttributes(m, COLORREF(0), 255, LWA_ALPHA);
            strip(m);
            if !std::mem::take(&mut *lock(&s.region)).is_empty() {
                SetWindowRgn(m, None, true);
            }
            dwm(m, DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT);
            dwm(m, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT.0 as u32);
        }
        s.wake();
    }

    /// Ripiego: la principale torna visibile, ritagliata sulla forma vera di quello che c'e' disegnato
    /// (non serve sapere il raggio). Bordi netti, ma niente nero.
    unsafe fn cut(s: &Shared, m: HWND) {
        let Some((w, hh, px)) = lock(&s.slot).frame.take() else { return };
        let rows = (0..hh).rev().map(|y| &px[(y * w * 4) as usize..][..(w * 4) as usize]);
        let mut rc: Vec<RECT> = vec![];
        for (y, row) in rows.enumerate() {
            let (y, mut x) = (y as i32, 0);
            let solid = |x: i32| row[(x * 4 + 3) as usize] >= 128;
            while x < w {
                if !solid(x) {
                    x += 1;
                    continue;
                }
                let a = x;
                while x < w && solid(x) {
                    x += 1;
                }
                // righe uguali una sotto l'altra: un rettangolo solo
                match rc.iter_mut().rev().take(8).find(|r| r.left == a && r.right == x && r.bottom == y) {
                    Some(r) => r.bottom = y + 1,
                    None => rc.push(RECT { left: a, top: y, right: x, bottom: y + 1 }),
                }
            }
        }
        s.give(px);
        if rc.is_empty() {
            return; // fotogramma vuoto: meglio tenere la forma di prima che sparire
        }
        if *lock(&s.region) != rc {
            // il ritaglio parte dall'angolo della finestra, il disegno da quello dell'area client
            let (mut o, mut wr) = (POINT::default(), RECT::default());
            _ = ClientToScreen(m, &mut o);
            _ = GetWindowRect(m, &mut wr);
            let all = CreateRectRgn(0, 0, 0, 0);
            for r in &rc {
                let one = CreateRectRgn(r.left, r.top, r.right, r.bottom);
                CombineRgn(Some(all), Some(all), Some(one), RGN_OR);
                _ = DeleteObject(one.into());
            }
            _ = OffsetRgn(all, o.x - wr.left, o.y - wr.top);
            if SetWindowRgn(m, Some(all), true) == 0 {
                _ = DeleteObject(all.into()); // se riesce, la regione diventa di Windows
            }
            *lock(&s.region) = rc;
        }
        strip(m);
        dwm(m, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE);
        dwm(m, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND.0 as u32);
    }

    unsafe fn install(s: &Arc<Shared>, m: HWND) {
        let old = GetPropW(m, PROP).0 as *const Shared;
        if old == Arc::as_ptr(s) {
            return;
        }
        if SetPropW(m, PROP, Some(HANDLE(Arc::into_raw(s.clone()) as *mut c_void))).is_err() {
            drop(Arc::from_raw(Arc::as_ptr(s)));
            return; // senza gancio si va avanti lo stesso: il thread controlla da solo
        }
        if !old.is_null() {
            drop(Arc::from_raw(old)); // un Overlay di prima sulla stessa finestra: il gancio c'e' gia'
            return;
        }
        let orig = GetWindowLongPtrW(m, GWLP_WNDPROC);
        _ = SetPropW(m, PROP_ORIG, Some(HANDLE(orig as *mut c_void)));
        SetWindowLongPtrW(m, GWLP_WNDPROC, hook as *const () as isize);
        // Non lo si toglie piu': altri potrebbero essersi agganciati sopra. Da fermo costa niente.
    }

    unsafe fn size(m: HWND) -> (i32, i32) {
        let mut r = RECT::default();
        _ = GetClientRect(m, &mut r);
        (r.right, r.bottom)
    }

    unsafe extern "system" fn hook(m: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        let orig: WNDPROC = std::mem::transmute(GetPropW(m, PROP_ORIG).0);
        let go = || CallWindowProcW(orig, m, msg, wp, lp);
        let p = GetPropW(m, PROP).0 as *const Shared;
        if p.is_null() {
            return go();
        }
        if msg == WM_NCDESTROY {
            _ = RemovePropW(m, PROP);
            _ = RemovePropW(m, PROP_ORIG);
            let s = Arc::from_raw(p);
            s.phase.store(IDLE, SeqCst);
            s.main.store(0, SeqCst);
            s.wake();
            return go();
        }
        // una copia nostra: durante go() un altro Overlay potrebbe prendere il posto di questo
        Arc::increment_strong_count(p);
        let s = Arc::from_raw(p);
        let ph = s.phase();
        if msg == ask_id() {
            match (wp.0, ph) {
                (ASK_RESTORE, LEAVING) => opaque(&s, m),
                (ASK_STRIP, RESTORED) => {
                    s.phase.store(IDLE, SeqCst);
                    strip(m);
                    s.wake();
                }
                (ASK_FALLBACK, ACTIVE) => cut(&s, m),
                (ASK_REASSERT, ACTIVE) if !s.fallback.load(SeqCst) => ghost(m),
                _ => {}
            }
            return LRESULT(0);
        }
        match msg {
            WM_STYLECHANGING if wp.0 as i32 == GWL_EXSTYLE.0 && ph != IDLE && !s.fallback.load(SeqCst) => {
                (*(lp.0 as *mut STYLESTRUCT)).styleNew |= WS_EX_LAYERED.0;
                go()
            }
            WM_PAINT if ph == LEAVING || ph == ACTIVE => {
                let a = size(m);
                let r = go(); // eframe disegna e scambia i buffer qui dentro
                if s.phase() == LEAVING {
                    // Il primo e' il fotogramma che ha chiamato leave(), ancora piccolo. Torna visibile
                    // solo dopo un fotogramma nato e finito alla misura nuova.
                    if s.paints.fetch_add(1, SeqCst) >= 1 && a == size(m) {
                        opaque(&s, m);
                    } else {
                        _ = RedrawWindow(Some(m), None, None, RDW_INTERNALPAINT);
                    }
                } else if s.phase() == ACTIVE {
                    // Manca ancora il fotogramma della misura giusta (appena entrati, o dopo un cambio di
                    // misura): si ridisegna subito invece di aspettare il prossimo giro dell'app.
                    if *lock(&s.drawn) == size(m) {
                        s.paints.store(0, SeqCst);
                    } else if s.paints.fetch_add(1, SeqCst) < 8 {
                        _ = RedrawWindow(Some(m), None, None, RDW_INTERNALPAINT);
                    }
                }
                r
            }
            WM_WINDOWPOSCHANGED | WM_SHOWWINDOW | WM_SIZE if ph == ACTIVE => {
                let r = go();
                s.wake(); // anche durante il trascinamento modale
                r
            }
            _ => go(),
        }
    }

    /* ---- vetrina: tutto dal suo thread ---- */

    unsafe extern "system" fn view_proc(v: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_CLOSE => LRESULT(0),
            _ => DefWindowProcW(v, msg, wp, lp),
        }
    }

    struct View {
        wnd: HWND,
        dc: HDC,
        bmp: HBITMAP,
        old: HGDIOBJ,
        bits: *mut u32,
        size: (i32, i32),
        last: Vec<u8>, // fotogramma mostrato, per saltare quelli uguali
        pos: (i32, i32),
        epoch: u32,
        have: bool,
        shown: bool,
        dirty: bool,
        worked: bool,
        failing: Option<Instant>,
        odd: Option<Instant>, // da quando la principale ha una misura diversa dal fotogramma
        moved: Instant,
        zfix: Instant,
        cloak: (Instant, bool),
    }

    fn run(s: Arc<Shared>) {
        unsafe {
            let cls = w!("NexsflyVetrina");
            let wc = WNDCLASSW { lpfnWndProc: Some(view_proc), lpszClassName: cls, ..Default::default() };
            RegisterClassW(&wc); // se c'e' gia' va bene
            let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let wnd = CreateWindowExW(ex, cls, w!(""), WS_POPUP, 0, 0, 1, 1, None, None, None, None);
            let dc = CreateCompatibleDC(None);
            let (Ok(wnd), false) = (wnd, dc.is_invalid()) else {
                s.fallback.store(true, SeqCst);
                s.started.store(false, SeqCst);
                return s.ask(ASK_FALLBACK);
            };
            let on: u32 = 1;
            _ = DwmSetWindowAttribute(wnd, DWMWA_TRANSITIONS_FORCEDISABLED, &on as *const u32 as *const c_void, 4);
            s.view.store(wnd.0 as isize, SeqCst);
            let now = Instant::now();
            let mut v = View {
                wnd,
                dc,
                bmp: HBITMAP::default(),
                old: HGDIOBJ::default(),
                bits: std::ptr::null_mut(),
                size: (0, 0),
                last: vec![],
                pos: (0, 0),
                epoch: 0,
                have: false,
                shown: false,
                dirty: false,
                worked: false,
                failing: None,
                odd: None,
                moved: now,
                zfix: now - Duration::from_secs(1),
                cloak: (now - Duration::from_secs(1), false),
            };
            let mut m = MSG::default();
            loop {
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    if m.message == WM_DISPLAYCHANGE {
                        v.dirty = v.have;
                    }
                    DispatchMessageW(&m);
                }
                let wait = v.step(&s);
                if s.quit.load(SeqCst) {
                    let late = lock(&s.left).is_none_or(|t| t.elapsed() > Duration::from_millis(1500));
                    if s.phase() == IDLE || late {
                        break;
                    }
                }
                MsgWaitForMultipleObjectsEx(None, wait, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            }
            s.view.store(0, SeqCst);
            v.hide();
            v.free();
            _ = DeleteDC(v.dc);
            _ = DestroyWindow(v.wnd);
        }
    }

    impl View {
        unsafe fn hide(&mut self) {
            if self.shown {
                _ = ShowWindow(self.wnd, SW_HIDE);
                self.shown = false;
            }
        }
        unsafe fn free(&mut self) {
            if !self.bmp.is_invalid() {
                SelectObject(self.dc, self.old);
                _ = DeleteObject(self.bmp.into());
                self.bmp = HBITMAP::default();
            }
            self.size = (0, 0);
            self.last = vec![];
            self.have = false;
            self.dirty = false;
        }
        /// RGBA dal basso -> BGRA dall'alto, nella bitmap della vetrina.
        unsafe fn fill(&mut self, s: &Shared, (w, hh, px): Frame) -> bool {
            if self.have && self.size == (w, hh) && self.last == px {
                s.give(px);
                return true;
            }
            if self.size != (w, hh) || self.bmp.is_invalid() {
                let bi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -hh, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
                    ..Default::default()
                };
                let mut p = std::ptr::null_mut();
                let Ok(b) = CreateDIBSection(None, &bi, DIB_RGB_COLORS, &mut p, None, 0) else {
                    s.give(px);
                    return false;
                };
                self.free();
                self.old = SelectObject(self.dc, b.into());
                (self.bmp, self.bits, self.size) = (b, p as *mut u32, (w, hh));
            }
            _ = GdiFlush(); // GDI potrebbe stare ancora leggendo la bitmap
            let w = w as usize;
            let out = std::slice::from_raw_parts_mut(self.bits, w * hh as usize);
            for (d, r) in out.chunks_exact_mut(w).zip(px[..w * hh as usize * 4].chunks_exact(w * 4).rev()) {
                for (d, p) in d.iter_mut().zip(r.chunks_exact(4)) {
                    // i colori additivi di egui hanno alfa piu' bassa del colore: senza il massimo la somma
                    // col desktop andrebbe oltre 255 e farebbe macchie
                    let a = p[3].max(p[0]).max(p[1]).max(p[2]);
                    *d = u32::from_le_bytes([p[2], p[1], p[0], a]);
                }
            }
            s.give(std::mem::replace(&mut self.last, px));
            self.have = true;
            self.dirty = true;
            true
        }
        unsafe fn push(&mut self, s: &Shared, at: (i32, i32)) -> bool {
            let bf = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let (p, z, o) = (POINT { x: at.0, y: at.1 }, SIZE { cx: self.size.0, cy: self.size.1 }, POINT::default());
            !s.fake_fail.load(SeqCst) && UpdateLayeredWindow(self.wnd, None, Some(&p), Some(&z), Some(self.dc), Some(&o), COLORREF(0), Some(&bf), ULW_ALPHA).is_ok()
        }
        /// Subito sopra la principale, ne' piu' su ne' piu' giu'.
        unsafe fn order(&mut self, m: HWND) {
            const KEEP: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(SWP_NOMOVE.0 | SWP_NOSIZE.0 | SWP_NOACTIVATE.0 | SWP_NOOWNERZORDER.0 | SWP_NOSENDCHANGING.0);
            let top = |w: HWND| GetWindowLongPtrW(w, GWL_EXSTYLE) & WS_EX_TOPMOST.0 as isize != 0;
            let prev = GetWindow(m, GW_HWNDPREV).unwrap_or_default();
            if prev == self.wnd || self.zfix.elapsed() < Duration::from_millis(5) {
                return;
            }
            self.zfix = Instant::now();
            let after = if top(m) {
                if !top(self.wnd) {
                    _ = SetWindowPos(self.wnd, Some(HWND_TOPMOST), 0, 0, 0, 0, KEEP);
                }
                if prev.is_invalid() { HWND_TOPMOST } else { prev }
            } else if prev.is_invalid() || top(prev) {
                HWND_NOTOPMOST
            } else {
                prev
            };
            _ = SetWindowPos(self.wnd, Some(after), 0, 0, 0, 0, KEEP);
        }
        unsafe fn fail(&mut self, s: &Shared) {
            // Con lo schermo bloccato o la scheda che riparte puo' fallire per un po': se prima andava si
            // insiste piu' a lungo.
            let t = *self.failing.get_or_insert_with(Instant::now);
            if t.elapsed() > Duration::from_millis(if self.worked { 3000 } else { 120 }) {
                self.hide();
                let (w, hh) = self.size;
                let mut slot = lock(&s.slot);
                if slot.frame.is_none() && self.have {
                    slot.frame = Some((w, hh, std::mem::take(&mut self.last)));
                }
                drop(slot);
                s.fallback.store(true, SeqCst);
                s.ask(ASK_FALLBACK);
            }
        }

        /// Un giro. Restituisce i millisecondi da aspettare (un messaggio sveglia comunque prima).
        unsafe fn step(&mut self, s: &Shared) -> u32 {
            let (ph, ep) = (s.phase(), s.epoch.load(SeqCst));
            if ep != self.epoch {
                self.epoch = ep;
                self.hide();
                self.free();
                (self.failing, self.odd) = (None, None);
            }
            let m = h(s.main.load(SeqCst));
            match ph {
                ACTIVE => {}
                LEAVING => {
                    // l'ultima immagine resta ferma dov'e' finche' la principale non e' pronta
                    let t = lock(&s.left).map_or(0, |t| t.elapsed().as_millis() as u32);
                    if t >= 400 {
                        s.ask(ASK_RESTORE);
                        return 100;
                    }
                    return 400 - t;
                }
                RESTORED => {
                    // due composizioni del desktop con la principale visibile sotto, poi via la vetrina
                    let t = Instant::now();
                    _ = DwmFlush();
                    _ = DwmFlush();
                    if let Some(r) = Duration::from_millis(20).checked_sub(t.elapsed()) {
                        std::thread::sleep(r);
                    }
                    if s.phase() == RESTORED && s.epoch.load(SeqCst) == ep {
                        self.hide();
                        self.free();
                        s.ask(ASK_STRIP);
                    }
                    return 200;
                }
                _ => {
                    self.hide();
                    self.free();
                    return u32::MAX;
                }
            }
            if s.fallback.load(SeqCst) {
                self.hide();
                return u32::MAX;
            }
            let f = lock(&s.slot).frame.take();
            if let Some(f) = f {
                if !self.fill(s, f) {
                    self.fail(s);
                    return 30;
                }
            }
            if self.cloak.0.elapsed() > Duration::from_millis(250) {
                // su un altro desktop virtuale la principale e' "coperta", non nascosta
                let mut c = 0u32;
                _ = DwmGetWindowAttribute(m, DWMWA_CLOAKED, &mut c as *mut u32 as *mut c_void, 4);
                self.cloak = (Instant::now(), c != 0);
            }
            if self.cloak.1 || !IsWindowVisible(m).as_bool() || IsIconic(m).as_bool() {
                self.hide();
                self.odd = None;
                return 60;
            }
            // stile tolto da qualcuno senza passare dal gancio
            let mut alpha = 0u8;
            let lay = GetWindowLongPtrW(m, GWL_EXSTYLE) & WS_EX_LAYERED.0 as isize != 0;
            if !lay || GetLayeredWindowAttributes(m, None, Some(&mut alpha), None).is_err() || alpha != 1 {
                s.ask(ASK_REASSERT);
            }
            if !self.have {
                return 30;
            }
            let (mut o, now) = (POINT::default(), Instant::now());
            _ = ClientToScreen(m, &mut o);
            let at = (o.x, o.y);
            // Misura cambiata: posizione e immagine nuove vanno mostrate insieme, quindi si aspetta il
            // fotogramma giusto (ma non per sempre).
            if size(m) != self.size {
                let t = *self.odd.get_or_insert(now);
                if t.elapsed() < Duration::from_millis(150) {
                    return 8;
                }
            } else {
                self.odd = None;
            }
            if at != self.pos {
                self.moved = now;
            }
            if self.dirty || !self.shown || self.failing.is_some() {
                if !self.push(s, at) {
                    self.fail(s);
                    return 30;
                }
                self.failing = None;
                self.worked = true;
                self.dirty = false;
                self.pos = at;
            } else if at != self.pos {
                _ = SetWindowPos(self.wnd, None, at.0, at.1, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOSENDCHANGING);
                self.pos = at;
            }
            self.order(m);
            if !self.shown {
                _ = SetWindowPos(self.wnd, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW);
                self.shown = true;
                self.order(m);
            }
            if self.moved.elapsed() < Duration::from_millis(200) { 8 } else { 30 }
        }
    }
}
