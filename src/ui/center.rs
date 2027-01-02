//! Il centro: caroselli, copertina, vinile, CD, storia, parola e testo, e le stesse cose a tutto schermo.
use super::*;
pub const WHAT: &[(&str, I)] = &[("Copertina", I::Cover), ("Vinile", I::Disc), ("CD", I::Cd), ("Storia", I::Story), ("Anello", I::Ring), ("Niente", I::None)];

impl App {
    /// Scaffale delle playlist: copertine intere, riflesso sotto, nome solo per quella davanti.
    pub fn carousel(&mut self, ui: &mut Ui, w: Rect, mix: f32, block: bool) {
        let (pls, msg) = { let s = self.c.lock(); (s.pls.clone(), s.pl_msg.clone()) };
        let a = Rect::from_min_max(pos2(w.left(), w.top() + 84.0), pos2(w.right(), w.bottom() - 120.0));
        if pls.is_empty() {
            mid(ui.painter(), a.center(), lang::t(&msg), b(20.0), wh(0.85 * (1.0 - mix)), a.width());
            return;
        }
        let ctx = ui.ctx().clone();
        let act = self.home && !block;
        if act && ui.rect_contains_pointer(a) {
            let s = ctx.input(|i| i.events.iter().map(|e| if let Event::MouseWheel { delta, .. } = e { delta.y + delta.x } else { 0.0 }).sum::<f32>());
            if s != 0.0 { self.ci = if s > 0.0 { self.ci.saturating_sub(1) } else { (self.ci + 1).min(pls.len() - 1) } }
        }
        self.ci = self.ci.min(pls.len() - 1);
        let x = { let t = self.ci as f32; self.sp("scaffale", t, 12.0) };
        let cw = (a.height() * 0.66).min(a.width() * 0.31).min(460.0);
        let fade = (1.0 - mix * 1.8).clamp(0.0, 1.0);
        let c0 = pos2(a.center().x - a.width() * 0.32 * mix, a.top() + cw * 0.5 + (a.height() - cw * 1.34).max(0.0) * 0.45);
        let k0 = 1.0 - 0.5 * mix;
        let mouse = ctx.input(|i| i.pointer.hover_pos());
        let mut ord: Vec<usize> = (0..pls.len()).filter(|i| (*i as f32 - x).abs() < 3.6).collect();
        ord.sort_by(|i, j| (*j as f32 - x).abs().total_cmp(&(*i as f32 - x).abs()));
        for i in ord {
            let d = i as f32 - x;
            let n = d.abs();
            let soft = d.clamp(-1.0, 1.0);
            let al = fade * (1.0 - (n - 2.4).max(0.0) / 1.1).clamp(0.0, 1.0);
            if al <= 0.01 { continue }
            let c = c0 + vec2((soft * 0.74 + (d - soft) * 0.46) * cw, 0.0) * k0;
            let hitr = Rect::from_center_size(c, vec2(cw * if n < 0.5 { 1.0 } else { 0.5 }, cw) * k0);
            let hv = act && mouse.is_some_and(|m| hitr.contains(m) && (n < 0.5 || (m.x - c0.x).abs() > cw * 0.5));
            let h = self.sp(("carta", i), if hv { 1.0 } else { 0.0 }, 16.0);
            // la copertina davanti si inclina verso il mouse
            let lean = if n < 0.5 { mouse.map_or(0.0, |m| ((m.x - c.x) / cw).clamp(-0.5, 0.5)) * h * 0.3 } else { 0.0 };
            let sc = k0 * (1.0 - 0.15 * n.min(1.0) - 0.06 * (n - 1.0).max(0.0)) * (1.0 + 0.03 * h);
            let (f, _) = rot_y(Pos2::ZERO, cw * 2.7, soft * self.cfg.ctilt.to_radians() + lean);
            let map = move |q: Pos2| c + f((q.to_vec2() * sc).to_pos2()).to_vec2();
            let r = Rect::from_center_size(Pos2::ZERO, Vec2::splat(cw));
            let rad = cw * 0.09;
            let p = ui.painter();
            let sh = epaint::Shadow { offset: [0, 20], blur: 60, spread: 0, color: bl(0.45) }.as_shape(r.shrink(6.0), rad);
            p.extend(warp(&ctx, vec![sh.into()], &map, al, 1.0));
            let img = self.im.get(&pls[i].img, if n < 1.5 { 512 } else { 320 }, self.frame).or_else(|| self.im.get(&pls[i].img, 320, self.frame));
            let dim = 1.0 - 0.3 * n.min(1.0) + 0.2 * h * n.min(1.0);
            let shade = move |a: f32| { let v = (dim * 255.0 * a) as u8; Color32::from_rgba_premultiplied(v, v, v, (255.0 * a) as u8) };
            match img {
                Some(t) => {
                    let gap = 5.0;
                    let m = Rect::from_min_size(pos2(r.left(), r.bottom() + gap), vec2(cw, cw * 0.3));
                    let al = al * p.opacity();
                    let v = vec![tile(t, m, Rect::from_min_max(pos2(0.0, 1.0), pos2(1.0, 0.7)), &map, |u| shade(0.26 * al * (1.0 - u.y).powi(2))), tile(t, r, uv(), &map, |_| shade(al))];
                    p.add(fx::fine(&self.fx, p.clip_rect(), v));
                }
                None => p.extend(warp(&ctx, vec![epaint::RectShape::filled(r, rad, Color32::from_rgb(38, 41, 54)).into()], &map, al, 1.0)),
            }
            p.extend(warp(&ctx, vec![Shape::rect_stroke(r, rad, Stroke::new(1.0_f32, wh(0.16 + 0.2 * h)), StrokeKind::Inside)], &map, al, 1.0));
            // la playlist che suona: il tondo in basso a destra sulla copertina
            let st = self.c.lock().src_state(pls[i].src());
            let bk = self.sp(("fontec", i), if st > 0 { 1.0 } else { 0.0 }, 15.0);
            if bk > 0.02 {
                self.busy |= st == 1;
                let run = st == 1 || self.c.lock().playing;
                let v = badge(r.right_bottom() - vec2(1.0, 1.0) * cw * 0.1, cw * 0.052 * (0.7 + 0.3 * bk), bk, st, 0.0, if run { ui.input(|i| i.time) } else { 0.0 });
                ui.painter().extend(warp(&ctx, v, &map, al, 1.0));
            }
            let p = ui.painter();
            let ta = al * (1.0 - n * 2.0).clamp(0.0, 1.0);
            if ta > 0.01 {
                let y = c.y + cw * 0.5 * k0 + 20.0;
                drift(d != 0.0 || going(mix));
                mid(p, pos2(c.x, y + 14.0), &pls[i].name, b(25.0), wh(ta), a.width() * 0.6);
                mid(p, pos2(c.x, y + 39.0), lang::t(&pls[i].sub), rg(14.0), wh(0.75 * ta), a.width() * 0.5);
                drift(false);
            }
            if act {
                let rs = ui.interact(hitr, Id::new(("card", i)), Sense::click());
                if hv { ctx.set_cursor_icon(CursorIcon::PointingHand) }
                if rs.clicked() && hv { if i == self.ci { self.open_list(pls[i].clone()) } else { self.ci = i } }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn center_ui(&mut self, ui: &mut Ui, w: Rect, m: Rect, mix: f32, tr: &Track, pos: f64, playing: bool, block: bool) {
        let a = ((mix - 0.3) / 0.7).clamp(0.0, 1.0);
        let va = out(self.view_at.elapsed().as_secs_f32() / 0.4);
        self.busy |= va < 1.0;
        // tra la ricerca in alto e i pulsanti in basso, senza toccarli
        let low = if self.nav_y > m.top() + 250.0 { self.nav_y - 12.0 } else { m.bottom() - 148.0 };
        let c = Rect::from_min_max(pos2(m.left() + 24.0, m.top() + 78.0), pos2(m.right() - 24.0, low));
        self.mid_at = c;
        match self.cfg.view {
            0 => {
                let k = { let t = self.cfg.csize; self.sp("csize", t, 20.0) };
                let s0 = (c.height() * 0.8).min(c.width() * 0.8).min(560.0);
                let q = self.place(E::Art, Rect::from_center_size(c.center(), Vec2::splat(s0)), w);
                if self.gone(E::Art) { return }
                let c = q;
                let s = q.width().min(q.height()) * k * (0.94 + 0.06 * va);
                // rotella sulla copertina: piu' grande o piu' piccola
                if !block && self.cfg.what != 5 && ui.rect_contains_pointer(Rect::from_center_size(c.center(), Vec2::splat(s))) {
                    let d = ui.input(|i| i.raw_scroll_delta.y);
                    if d != 0.0 { self.cfg.csize = (self.cfg.csize + d.signum() * 0.06).clamp(0.4, 1.35) }
                }
                self.art(ui, c.center(), s, self.cfg.what, true, tr, pos, playing, a * va);
            }
            1 => {
                let q = self.place(E::Word, Rect::from_center_size(pos2(m.center().x, w.center().y - 10.0), vec2(c.width() + 20.0, c.height())), w);
                if !self.gone(E::Word) { self.word_ui(ui, q, pos, playing, a * va, self.cfg.word.size) }
            }
            _ => {
                let l0 = c;
                let lc = self.place(E::Text, l0, w);
                if self.gone(E::Text) { return }
                let c = lc;
                // il centro resta quello dello schermo finche' non sposti il testo
                let cy = (w.center().y + lc.center().y - l0.center().y).max(lc.top() + 30.0).min(lc.bottom() - 30.0);
                self.lines_ui(ui, lc, cy, pos, a * va, (c.width() * 0.034).clamp(18.0, 28.0) * self.cfg.text.size, lc.height() * 0.38);
            }
        }
    }

    /* ---------------- cosa c'e' al centro ---------------- */
    #[allow(clippy::too_many_arguments)]
    pub fn art(&mut self, ui: &Ui, c: Pos2, s: f32, what: u8, sleeve: bool, tr: &Track, pos: f64, playing: bool, a: f32) {
        if what == 5 || a < 0.01 || (tr.title.is_empty() && !self.modify) { return }
        let p = ui.painter().clone();
        let e = out(self.song.1.elapsed().as_secs_f32() / 0.6);
        self.busy |= e < 1.0;
        let t = self.fx.lock().unwrap().t;
        let c = c + vec2(0.0, if self.cfg.calm { 0.0 } else { (t * 0.7).sin() * 5.0 });
        let a = a * e;
        let s = s * (0.93 + 0.07 * e);
        let img = self.im.raw(&tr.img, s * p.ctx().pixels_per_point(), self.frame);
        let run = self.sp("gira", if playing { 1.0 } else { 0.0 }, 5.0);
        match what {
            0 => {
                let k = self.sp("respiro", if playing { 1.0 } else { 0.9 }, 9.0);
                let r = Rect::from_center_size(c, Vec2::splat(s * k));
                glow(&p, r, s, self.cols[0], a);
                cover(&p, r, img, a, s * 0.0025 * self.cfg.round);
            }
            1 if sleeve => {
                // il disco esce dalla custodia quando suona
                let q = s * 0.78;
                let o = q * 0.3 * run;
                disc(&p, c + vec2(-o * 0.5 + q * 0.5 * run + q * 0.06, 0.0), q * 0.47, img, self.spin, a);
                let r = Rect::from_center_size(c - vec2(o * 0.9, 0.0), Vec2::splat(q));
                glow(&p, r, s, self.cols[0], a * 0.8);
                cover(&p, r, img, a, q * 0.03);
            }
            1 => {
                shadow(&p, Rect::from_center_size(c, Vec2::splat(s * 0.94)), s * 0.5, 90, 20, 0.5 * a);
                disc(&p, c, s * 0.5, img, self.spin, a);
            }
            2 => {
                shadow(&p, Rect::from_center_size(c, Vec2::splat(s * 0.94)), s * 0.5, 90, 20, 0.45 * a);
                cd(&p, c, s * 0.5, img, self.spin, a);
            }
            3 => self.story(&p, c, s, img, tr, pos, a),
            _ => {
                let r0 = s * 0.31;
                let n = 96;
                for i in 0..n {
                    let th = i as f32 / n as f32 * std::f32::consts::TAU;
                    let m = (i as f32 - n as f32 / 2.0).abs();
                    let v = ((m * 0.33 + t * 1.9).sin() * 0.5 + 0.5) * ((m * 0.13 - t * 1.1).sin() * 0.5 + 0.5) + 0.22 * ((m * 0.9 + t * 3.3).sin() * 0.5 + 0.5);
                    let l = s * (0.012 + 0.15 * v * run);
                    let d = vec2((th - 1.5708).cos(), (th - 1.5708).sin());
                    let k = i as f32 / n as f32 * 2.0;
                    let k = if k > 1.0 { 2.0 - k } else { k };
                    let cc = [0, 1, 2].map(|j| mixf(self.cols[2][j], self.cols[0][j], k));
                    p.line_segment([c + d * (r0 + s * 0.03), c + d * (r0 + s * 0.03 + l)], Stroke::new(s * 0.0105, col(cc).gamma_multiply(a)));
                }
                circle(&p, c, r0, img, 0.0, a);
                p.circle_stroke(c, r0, Stroke::new(1.5_f32, wh(0.2 * a)));
            }
        }
    }
    /// Scheda come quelle delle canzoni nelle storie.
    #[allow(clippy::too_many_arguments)]
    fn story(&mut self, p: &Painter, c: Pos2, s: f32, img: Option<TextureId>, tr: &Track, pos: f64, a: f32) {
        let (w, h) = (s * 0.66, s);
        let r = Rect::from_center_size(c, vec2(w, h));
        self.glass(p, r, w * 0.09, a, 0.0);
        let m = w * 0.075;
        let ir = Rect::from_min_size(r.min + Vec2::splat(m), Vec2::splat(w - 2.0 * m));
        cover(p, ir, img, a, w * 0.05);
        let u = w / 330.0;
        let y = ir.bottom() + 17.0 * u;
        put(p, pos2(ir.left(), y), &tr.title, b(21.0 * u), wh(a), ir.width());
        put(p, pos2(ir.left(), y + 27.0 * u), &tr.artist, rg(15.0 * u), wh(0.78 * a), ir.width());
        let by = y + 61.0 * u;
        let f = if tr.dur > 0 { (pos / tr.dur as f64) as f32 } else { 0.0 };
        let bar = Rect::from_min_size(pos2(ir.left(), by), vec2(ir.width(), 4.5 * u));
        p.rect_filled(bar, 3.0, wh(0.26 * a));
        p.rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * f.clamp(0.0, 1.0), bar.height())), 3.0, wh(a));
        put(p, pos2(ir.left(), by + 11.0 * u), &time(pos), rg(11.5 * u), wh(0.7 * a), 60.0 * u);
        let g = lay(p, &format!("-{}", time((tr.dur as f64 - pos).max(0.0))), rg(11.5 * u), wh(0.7 * a), 70.0 * u);
        p.galley(pos2(ir.right() - g.size().x, by + 11.0 * u), g, Color32::WHITE);
        // riga che si sta cantando
        let st = self.c.lock();
        let now = pos + 110.0 + self.cfg.shift as f64;
        let l = st.lyr.as_ref().and_then(|l| l.iter().rposition(|x| x.t <= now).map(|i| l[i].x.clone())).unwrap_or_default();
        drop(st);
        let set = if crate::shape::complex(&l) { crate::shape::block(p.ctx(), &l, None, 15.5 * u, ir.width(), 1, false) } else { None };
        if let Some(k) = set { p.add(k.shape(pos2(ir.left(), (by + 34.0 * u + r.bottom() - 6.0 * u) / 2.0 - k.size.y / 2.0), |_| wh(0.95 * a))); } else if !l.is_empty() {
            let mut j = text::LayoutJob::simple(l, b(15.5 * u), wh(0.95 * a), ir.width());
            j.wrap.max_rows = 2;
            j.halign = Align::Center;
            let g = p.layout_job(j);
            p.galley(pos2(c.x, (by + 34.0 * u + r.bottom() - 6.0 * u) / 2.0 - g.size().y / 2.0), g, Color32::WHITE);
        }
    }

    /// Le righe di questo testo in lettere latine, se si vogliono vedere. Si preparano una volta sola.
    fn latin(&mut self, l: &Arc<Vec<Line>>) -> Option<Arc<Vec<String>>> {
        if self.cfg.tr == 0 { return None }
        if !self.low_of.0.upgrade().is_some_and(|x| Arc::ptr_eq(&x, l)) { self.low_of = (Arc::downgrade(l), Arc::new(crate::trans::song(l.iter().map(|l| l.x.as_str())))) }
        Some(self.low_of.1.clone())
    }
    /// Il testo del brano; in modalita' modifica, se manca, righe finte per vedere l'effetto.
    fn words(&self, ui: &Ui, pos: f64) -> (Option<Arc<Vec<Line>>>, String, f64) {
        let s = self.c.lock();
        if self.modify && (s.lyr.is_none() || !s.playing) {
            ui.ctx().request_repaint_after(Duration::from_millis(60));
            return (Some(Arc::new(crate::demo::lyrics(&s.tr))), String::new(), (ui.input(|i| i.time) * 1000.0) % 56_000.0);
        }
        (s.lyr.clone(), if s.tr.title.is_empty() { String::new() } else { s.lyr_msg.clone() }, pos)
    }

    /* ---------------- parola ---------------- */
    pub fn word_ui(&mut self, ui: &Ui, c: Rect, pos: f64, playing: bool, a: f32, size: f32) {
        let (l, msg, pos) = self.words(ui, pos);
        let p = ui.painter().clone();
        let Some(l) = l else {
            mid(&p, c.center(), lang::t(&msg), b(20.0), wh(0.85 * a), c.width());
            return;
        };
        // la parola parte un attimo prima: cosi' e' gia' li' quando la senti
        let now = pos + if l.iter().any(|l| l.sure) { 65.0 } else { 110.0 } + self.cfg.shift as f64;
        let Some(i) = l.iter().rposition(|x| x.t <= now) else { return };
        // frase e lettere latine restano fino alla riga dopo: c'e' il tempo di leggerle
        let stay = l[i].end + 3000.0;
        let gone = if let Some(n) = l.get(i + 1) { stay.min(n.t) } else { stay };
        let left = a * ((gone - now) / 260.0).clamp(0.0, 1.0) as f32;
        if self.cfg.phrase {
            if now < gone { self.phrase_ui(ui, c, &l, i, now, left, playing, size) }
            return;
        }
        let ppp = ui.ctx().pixels_per_point();
        let px = (c.width() * 0.23).min(c.height() * 0.62).max(30.0) * size * ppp;
        // sempre alla stessa altezza: seguendo la parola saltava su e giu'
        let under = c.center().y + px / ppp * 0.42;
        if now < gone { self.word_low(ui, c, &l, i, now, left, playing, size, under) }
        if now >= l[i].end { return }
        let Some(j) = l[i].w.iter().rposition(|w| w.0 <= now).or(if l[i].w.is_empty() { None } else { Some(0) }) else { return };
        // cori ed effetti tra parentesi: resta su la parola del cantante
        let lead = if self.cfg.skip { crate::core::lead(&l[i].w) } else { l[i].w.iter().map(|w| w.1.clone()).collect() };
        let Some(j) = (0..=j).rev().find(|j| !lead[*j].is_empty()) else { return };
        let fresh = (self.word_at.0, self.word_at.1) != (i, j);
        if fresh { self.word_at = (i, j, Instant::now()) }
        let t = self.cfg.word.clone();
        let w = if t.upper { lead[j].to_uppercase() } else { lead[j].clone() };
        self.word.set(ui.ctx(), t.font, &t.file, &w, px, c.width() * ppp, t.glow > 0.01, self.cjk);
        let e = self.word_at.2.elapsed().as_secs_f32();
        self.busy |= playing && e < 0.6;
        // ridisegna giusto in tempo per la prossima parola
        if playing {
            let nx = l[i].w.get(j + 1).map(|w| w.0).or(l.get(i + 1).map(|n| n.t)).unwrap_or(now + 500.0) - now;
            ui.ctx().request_repaint_after(Duration::from_millis(nx.clamp(5.0, 500.0) as u64));
        }
        let c1 = self.txt_col(&t);
        let gc = if t.col == 0 { self.hot() } else { c1 };
        let fx = if self.cfg.calm { 5 } else { t.fx };
        let (k, dy, al) = rise(fx, e);
        let tm = ui.input(|i| i.time) as f32;
        let half = self.word.size.x / ppp / 2.0;
        let wx = match t.al { 0 => c.left() + 12.0 + half, 2 => c.right() - 12.0 - half, _ => c.center().x };
        self.word.paint(&p, ppp, pos2(wx, c.center().y + dy), k, c1, al * a, (gc, t.glow * 1.5), |i, n| enter(fx, e, tm, i, n));
        if fx == 7 && playing { self.busy = true }
    }
    /// Una frase alla volta: la riga intera con l'aspetto della parola, che si accende lettera per lettera insieme alla voce.
    #[allow(clippy::too_many_arguments)]
    fn phrase_ui(&mut self, ui: &Ui, c: Rect, l: &Arc<Vec<Line>>, i: usize, now: f64, a: f32, playing: bool, size: f32) {
        let t = self.cfg.word.clone();
        let (s, when) = phrase(&l[i], self.cfg.skip);
        if s.is_empty() { return }
        if (self.word_at.0, self.word_at.1) != (i, usize::MAX) { self.word_at = (i, usize::MAX, Instant::now()) }
        let e = self.word_at.2.elapsed().as_secs_f32();
        self.busy |= playing && e < 0.7;
        let p = ui.painter().clone();
        let s = if t.upper { s.to_uppercase() } else { s };
        // grande quanto puo', ma sempre tutta dentro: se non ci sta si rimpicciolisce
        let w = c.width() * 0.9;
        let mut u = (c.width() * 0.074).min(c.height() * 0.17).max(20.0) * size;
        let g = loop {
            let f = FontId::new((u * 2.0).round() / 2.0, FontFamily::Name("p".into()));
            let g = self.row(&p, s.clone(), &f, Color32::PLACEHOLDER, w, t.al, Some(&t));
            if u < 16.0 || (g.size().y <= c.height() * 0.6 && g.wide() <= w + 1.0) { break g }
            u *= 0.88;
        };
        let (h, n) = (g.size().y, g.letters());
        let at = pos2(match t.al { 0 => c.left() + 12.0, 2 => c.right() - 12.0, _ => c.center().x }, c.center().y - h / 2.0);
        let c1 = self.txt_col(&t);
        let gc = if t.col == 0 { self.hot() } else { c1 };
        let fx = if self.cfg.calm { 5 } else { t.fx };
        let (k, dy, al) = rise(fx, e);
        let al = if fx == 5 { out(e / 0.24) } else { al } * a;
        let tm = ui.input(|i| i.time) as f32;
        let lit = |w: usize, q: f32| { let Some((t0, t1)) = when.get(w) else { return 1.0 }; (((now - t0 - (t1 - t0) * q as f64) / 170.0) as f32).clamp(0.0, 1.0) };
        let draw = |d: Vec2, col: &dyn Fn(f32) -> Color32| g.clone().shape_by(at + d, t.al, |w, q, i| { let (v, k, o) = enter(fx, e, tm, i, n); (col(lit(w, q)).gamma_multiply((o * al).clamp(0.0, 1.0)), v * u, k) });
        let mut v = vec![];
        if t.glow > 0.01 { for q in 0..10 { let an = q as f32 * 0.628; v.push(draw(vec2(an.cos(), an.sin()) * u * 0.06, &|on| gc.gamma_multiply(0.11 * t.glow * on))) } }
        v.push(draw(vec2(0.0, 1.5), &|on| bl(0.3 * mixf(0.5, 1.0, on))));
        v.push(draw(Vec2::ZERO, &|on| c1.gamma_multiply(mixf(0.4, 1.0, on))));
        let m = pos2(at.x, c.center().y);
        if k != 1.0 || dy != 0.0 { v = warp(ui.ctx(), v, |q| m + (q - m) * k + vec2(0.0, dy), 1.0, 1.0) }
        p.extend(v);
        if fx == 7 && playing { self.busy = true }
        if playing && now < l[i].end + 200.0 { ui.ctx().request_repaint_after(Duration::from_millis(16)) }
        self.word_low(ui, c, l, i, now, a, playing, size, at.y + h);
    }
    /// Sotto la parola o la frase: la riga in lettere latine, che si accende man mano che cantano. `under`: dove finisce quello che c'e' sopra.
    #[allow(clippy::too_many_arguments)]
    fn word_low(&mut self, ui: &Ui, c: Rect, l: &Arc<Vec<Line>>, i: usize, now: f64, a: f32, playing: bool, size: f32, under: f32) {
        let Some(s) = self.latin(l).and_then(|t| t.get(i).cloned()).filter(|s| !s.is_empty()) else { return };
        let p = ui.painter().clone();
        let t = self.cfg.word.clone();
        let c1 = self.txt_col(&t);
        let u = (c.width() * 0.026).min(c.height() * 0.06).clamp(15.0, 44.0) * (0.6 + 0.4 * size) * (self.cfg.trs / 0.62);
        let f = FontId::new((u * 2.0).round() / 2.0, FontFamily::Name("b".into()));
        let e = self.sp_from(("sottoparola", self.song.0, i), 0.0, 1.0, 12.0);
        let y = (under + u * if self.cfg.phrase { 0.5 } else { 1.1 }).min(c.bottom() - u * 2.6);
        let x = match t.al { 0 => c.left() + 12.0, 2 => c.right() - 12.0, _ => c.center().x };
        let q = sung(&l[i], now);
        let g = self.row(&p, s, &f, Color32::PLACEHOLDER, c.width() * 0.86, t.al, None);
        let n = g.words() as f32;
        let at = pos2(x, y + 8.0 * (1.0 - e));
        let v = vec![g.clone().shape(at + vec2(0.0, 1.0), t.al, bl(0.3 * e * a)), g.shape_by(at, t.al, |j, _, _| (c1.gamma_multiply(mixf(0.5, 0.96, (q * n - j as f32).clamp(0.0, 1.0)) * e * a), Vec2::ZERO, 1.0))];
        if going(e) { p.extend(loose(ui.ctx(), v, ui.ctx().pixels_per_point()).into_iter().map(Shape::mesh)) } else { p.extend(v) }
        if playing && q > 0.0 && q < 1.0 { ui.ctx().request_repaint_after(Duration::from_millis(16)) }
    }
    pub fn txt_col(&self, t: &Txt) -> Color32 {
        match t.col { 1 => self.hot(), 2 => rgb(t.rgb), _ => Color32::WHITE }
    }

    /// Una riga del testo nella sua scrittura. `t`: di chi e' il carattere, niente per quello dell'app.
    fn row(&self, p: &Painter, s: String, f: &FontId, c: Color32, w: f32, al: u8, t: Option<&Txt>) -> Row {
        if crate::shape::complex(&s) {
            let b = t.and_then(|t| word::bytes(t.font, &t.file));
            if let Some(b) = crate::shape::block(p.ctx(), &s, b, f.size, w, if al == 0 { 3 } else { al }, false) { return Row::B(b, w) }
        }
        let mut j = text::LayoutJob::simple(s, f.clone(), c, w);
        j.halign = side(al);
        Row::G(p.layout_job(j))
    }

    /* ---------------- testo a righe ---------------- */
    /// `cy`: dove sta il centro dello schermo. La riga cantata resta sempre li'. `span`: fin dove arrivano le righe prima di sparire.
    pub fn lines_ui(&mut self, ui: &mut Ui, c: Rect, cy: f32, pos: f64, a: f32, sz: f32, span: f32) {
        let p = ui.painter().clone();
        let (l, msg, pos) = self.words(ui, pos);
        let Some(l) = l.filter(|l| !l.is_empty()) else {
            let plain = self.c.lock().plain.clone();
            if !plain.is_empty() {
                // testo senza tempi: si legge e si scorre con la rotella
                let mut u = ui.new_child(UiBuilder::new().max_rect(c).id_salt("intero"));
                u.set_clip_rect(c);
                let t = self.cfg.text.clone();
                let f = FontId::new(sz * 0.8, if self.cfg.spot { FontFamily::Name("b".into()) } else { FontFamily::Name("t".into()) });
                ScrollArea::vertical().id_salt(("intero", self.song.0)).auto_shrink(false).show(&mut u, |ui| {
                    ui.add_space(c.height() * 0.12);
                    let mv = ui.input(|i| i.smooth_scroll_delta.y != 0.0);
                    for l in &plain {
                        let col = if self.cfg.spot { Color32::WHITE } else { self.txt_col(&t) }.gamma_multiply(0.9 * a);
                        let g = self.row(ui.painter(), if t.upper && !self.cfg.spot { l.to_uppercase() } else { l.clone() }, &f, Color32::PLACEHOLDER, c.width() - 10.0, t.al, if self.cfg.spot { None } else { Some(&t) });
                        let (q, _) = ui.allocate_exact_size(vec2(c.width() - 10.0, g.size().y + sz * 0.3), Sense::hover());
                        if !ui.is_rect_visible(q) { continue }
                        let s = g.shape(pos2(match t.al { 0 => q.left(), 2 => q.right(), _ => q.center().x }, q.top()), t.al, col);
                        ui.painter().extend(fade_y(ui.ctx(), vec![s], mv, |y| ((y - c.top()) / (c.height() * 0.2)).min((c.bottom() - y) / (c.height() * 0.24))));
                    }
                    ui.add_space(c.height() * 0.3);
                });
                return;
            }
            mid(&p, pos2(c.center().x, cy), lang::t(&msg), b(20.0), wh(0.85 * a), c.width());
            return;
        };
        let now = pos + 110.0 + self.cfg.shift as f64;
        let i = l.iter().rposition(|x| x.t <= now);
        // la riga cantata e quelle vicine piene; poi svaniscono, del tutto prima dei bordi
        let (up, down) = ((span * self.cfg.text.reach).min(cy - c.top()).max(40.0), (span * self.cfg.text.reach).min(c.bottom() - cy).max(40.0));
        let edge = move |y: f32| { let d = if y < cy { (cy - y) / up } else { (y - cy) / down }; let k = 1.0 - ((d - 0.42) / 0.58).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) };
        let (t, spot) = (self.cfg.text.clone(), self.cfg.spot);
        let sz = (sz * 2.0).round() / 2.0;
        let f = FontId::new(sz, if spot { FontFamily::Name("b".into()) } else { FontFamily::Name("t".into()) });
        let cc = if spot { Color32::WHITE } else { self.txt_col(&t) };
        // le righe non cantate restano chiare: un colore spento su uno sfondo simile non si legge
        let soft = move |on: f32| if t.col == 0 { cc } else { Color32::WHITE.lerp_to_gamma(cc, 0.25 + 0.75 * on) };
        let (mut y, mut ys) = (0.0, vec![]);
        let low = self.latin(&l);
        let own = if spot { None } else { Some(&t) };
        let f2 = FontId::new((sz * self.cfg.trs * 2.0).round() / 2.0, f.family.clone());
        for (k, x) in l.iter().enumerate() {
            let s = if x.x.is_empty() { "♪".to_owned() } else if t.upper && !spot { x.x.to_uppercase() } else { x.x.clone() };
            let g = self.row(&p, s, &f, Color32::PLACEHOLDER, c.width(), t.al, own);
            let h = g.size().y;
            // sotto: come si legge. Lo spazio si apre piano quando si accende
            let under = low.as_ref().and_then(|t| t.get(k)).filter(|s| !s.is_empty()).map(|s| self.row(&p, if t.upper && !spot { s.to_uppercase() } else { s.clone() }, &f2, Color32::PLACEHOLDER, c.width(), t.al, own));
            let hu = under.as_ref().map_or(0.0, |g| g.size().y + sz * 0.1);
            let o = self.sp_from(("sotto", self.song.0, k), 0.0, if under.is_none() { 0.0 } else { 1.0 }, 13.0);
            ys.push((y, h + hu * o, g, under, o, h));
            y += h + hu * o + sz * if spot { 0.5 } else { 0.58 } + sz * 0.12 * o;
        }
        let (ty, th) = (ys[i.unwrap_or(0)].0, ys[i.unwrap_or(0)].1);
        let target = ty + th / 2.0;
        // stessa riga ma misure nuove (si accendono le lettere latine, cambia la grandezza): niente salto, la riga cantata resta ferma
        if self.roll_at.0 == (self.song.0, i) && self.roll_at.1 != target { let d = target - self.roll_at.1; if let Some(s) = self.springs.get_mut(&Id::new("roll")) { s.0 += d } }
        self.roll_at = ((self.song.0, i), target);
        let o = self.sp("roll", target, 8.5);
        let cl = p.with_clip_rect(c.expand2(vec2(30.0, 0.0)));
        let roll = self.sp_live("roll") || self.sp_live("mix") || self.sp_live("ssize");
        for (k, (yy, h, g, under, uo, h0)) in ys.into_iter().enumerate() {
            let y = cy + yy - o;
            if y + h < cy - up || y > cy + down { continue }
            let r = Rect::from_min_size(pos2(c.left(), y), vec2(c.width(), h));
            let rs = ui.interact(r.intersect(c).expand2(vec2(0.0, sz * 0.2)), Id::new(("verso", k)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let cur = i == Some(k);
            let on = self.sp(("acceso", k), if cur { 1.0 } else { 0.0 }, 13.0);
            let hv = self.sp(("versoh", k), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
            let past = i.is_some_and(|i| k < i);
            let al = a;
            let x = match t.al { 0 => c.left() + if spot { 0.0 } else { 6.0 * hv }, 2 => c.right() - if spot { 0.0 } else { 6.0 * hv }, _ => c.center().x };
            let mut out: Vec<Shape> = vec![];
            let gal = |v: &mut Vec<Shape>, at: Pos2, g: Row, c: Color32| v.push(g.shape(at, t.al, c));
            if spot {
                let (q, v) = if past || cur { (Color32::WHITE, mixf(0.72, 1.0, on.max(hv))) } else { (Color32::BLACK, mixf(0.62, 0.45, hv)) };
                gal(&mut out, pos2(x, y), g, if on > 0.01 && !cur { wh(mixf(0.72, 1.0, on) * al) } else { q.gamma_multiply(v * al) });
            } else {
                let dist = i.map_or(k as f32, |i| (k as f32 - i as f32).abs());
                let base = match t.fx { 2 => (1.0 - t.dim) * (1.0 - dist * 0.16).max(0.12), _ => (1.0 - t.dim) * if past { 1.15 } else { 1.0 } };
                let v = mixf(base, 1.0, on).max(hv * 0.85);
                if let (1, true, Row::B(b, w)) = (t.fx, cur && l[k].w.len() > 1, &g) {
                    let e = |n: usize| l[k].w.get(n).map_or(1.0, |w| (((now - w.0) / 190.0) as f32).clamp(0.0, 1.0));
                    self.busy |= (0..l[k].w.len()).any(|n| e(n) > 0.0 && e(n) < 1.0);
                    out.push(b.shape(Row::corner(pos2(x, y), t.al, *w), |n| soft(e(n)).gamma_multiply(mixf(base, 1.0, e(n)) * al)));
                } else if t.fx == 1 && cur && l[k].w.len() > 1 {
                    // karaoke: ogni parola si accende mentre la cantano
                    // si colora la riga gia' impaginata: accendendosi non si sposta niente
                    let e = |n: usize| l[k].w.get(n).map_or(1.0, |w| (((now - w.0) / 190.0) as f32).clamp(0.0, 1.0));
                    self.busy |= (0..l[k].w.len()).any(|n| e(n) > 0.0 && e(n) < 1.0);
                    let of = owners(if let Row::G(g) = &g { g.text() } else { "" }, &l[k].w);
                    let e = |i: usize| e(of.get(i).copied().unwrap_or(0));
                    if t.glow > 0.01 {
                        let gc = if t.col == 0 { self.hot() } else { cc };
                        for q in 0..10 { let an = q as f32 * 0.628; out.push(g.clone().shape_by(pos2(x, y) + vec2(an.cos(), an.sin()) * sz * 0.07, t.al, |_, _, i| (gc.gamma_multiply(0.09 * t.glow * on * al * e(i)), Vec2::ZERO, 1.0))) }
                    }
                    gal(&mut out, pos2(x, y + 1.5), g.clone(), bl(0.28 * v * al));
                    out.push(g.shape_by(pos2(x, y), t.al, |_, _, i| (soft(e(i)).gamma_multiply(mixf(base, 1.0, e(i)) * al), Vec2::ZERO, 1.0)));
                } else {
                    if t.glow > 0.01 && on > 0.05 {
                        let gc = if t.col == 0 { self.hot() } else { cc };
                        for q in 0..10 { let an = q as f32 * 0.628; gal(&mut out, pos2(x, y) + vec2(an.cos(), an.sin()) * sz * 0.07, g.clone(), gc.gamma_multiply(0.09 * t.glow * on * al)); }
                    }
                    gal(&mut out, pos2(x, y + 1.5), g.clone(), bl(0.28 * v * al));
                    gal(&mut out, pos2(x, y), g, soft(on.max(hv)).gamma_multiply(v * al));
                }
            }
            // le lettere latine si accendono insieme alla loro riga e, parola per parola, avanzano con la voce
            if let Some(g) = under {
                let dist = i.map_or(k as f32, |i| (k as f32 - i as f32).abs());
                let low = if spot { if past { 0.6 } else { 0.42 } } else { (1.0 - t.dim) * if t.fx == 2 { (1.0 - dist * 0.16).max(0.12) } else { 0.8 } };
                let v = mixf(low, 0.92, on).max(hv * 0.8) * uo * uo * al;
                let c0 = if spot && !past && !cur { Color32::BLACK } else { soft(on.max(hv)) };
                let at = pos2(x, y + h0 + sz * 0.1 * uo);
                if !spot && t.fx == 1 && cur && l[k].w.len() > 1 {
                    let q = sung(&l[k], now);
                    self.busy |= q > 0.0 && q < 1.0;
                    let n = g.words() as f32;
                    out.push(g.shape_by(at, t.al, |j, _, _| (c0.gamma_multiply(mixf(low, 0.92, (q * n - j as f32).clamp(0.0, 1.0)) * uo * uo * al), Vec2::ZERO, 1.0)));
                } else {
                    if !spot { gal(&mut out, at + vec2(0.0, 1.0), g.clone(), bl(0.25 * v)); }
                    gal(&mut out, at, g, c0.gamma_multiply(v));
                }
            }
            cl.extend(fade_y(ui.ctx(), out, roll || going(hv) || going(uo), edge));
            if rs.clicked() { self.c.cmd(Cmd::Seek((l[k].t - self.cfg.shift as f64).max(0.0) as u64)) }
        }
    }

    /* ---------------- una cosa sola, a tutto schermo ---------------- */
    #[allow(clippy::too_many_arguments)]
    pub fn stage_ui(&mut self, ui: &mut Ui, w: Rect, tr: &Track, pos: f64, playing: bool, vol: f32, hide: bool) {
        let a = out(self.stage_at.elapsed().as_secs_f32() / 0.5);
        self.busy |= a < 1.0;
        let k = { let t = self.cfg.ssize; self.sp("ssize", t, 18.0) };
        let m = w.height().min(w.width());
        if !self.open && self.pop == Pop::No && !self.modify {
            let d = ui.input(|i| i.raw_scroll_delta.y);
            if d != 0.0 { self.cfg.ssize = (self.cfg.ssize + d.signum() * 0.07).clamp(0.3, 2.0) }
        }
        let c0 = w.center();
        let base = match self.stage { Stage::Text => vec2(w.width() * 0.78, w.height() * 0.74), Stage::Word => vec2(w.width() * 0.92, w.height() * 0.8), _ => Vec2::splat(m * 0.8) };
        let sr = self.place(E::Stage, Rect::from_center_size(c0, base), w);
        let c = sr.center();
        match self.stage {
            Stage::Text => { let r = Rect::from_center_size(c, vec2(w.width() * 0.78, w.height())); self.lines_ui(ui, r, c.y, pos, a, (w.width() * 0.029).clamp(20.0, 64.0) * k * self.cfg.text.size, w.height() * 0.34) }
            Stage::Word => self.word_ui(ui, Rect::from_center_size(c, vec2(w.width() * 0.92, w.height())), pos, playing, a, k * self.cfg.word.size.clamp(0.7, 1.5)),
            Stage::Cover => self.art(ui, c, m * 0.68 * k, 0, false, tr, pos, playing, a),
            Stage::Disc => self.art(ui, c, m * 0.8 * k, 1, false, tr, pos, playing, a),
            Stage::Cd => self.art(ui, c, m * 0.8 * k, 2, false, tr, pos, playing, a),
            Stage::Story => self.art(ui, c, m * 0.84 * k, 3, false, tr, pos, playing, a),
            Stage::Ring => self.art(ui, c, m * 0.86 * k, 4, false, tr, pos, playing, a),
            _ => {}
        }
        let v = self.sp("palco", if hide || self.modify { 0.0 } else { 1.0 }, 13.0);
        if v < 0.02 { return }
        ui.scope(|ui| {
            ui.set_opacity(v);
            let p = ui.painter().clone();
            let r = Rect::from_center_size(pos2(c0.x, w.bottom() - 54.0 + 20.0 * (1.0 - v)), vec2(508.0, 60.0));
            self.glass(&p, r, 30.0, v, 0.05);
            let (y, x) = (r.center().y, r.left());
            if self.btn(ui, "sprev", I::Prev, pos2(x + 36.0, y), 40.0, 20.0, "") { self.c.cmd(Cmd::Prev) }
            if self.play_btn(ui, pos2(x + 80.0, y), 44.0, 23.0, playing) { self.c.cmd(Cmd::Play(!playing)) }
            if self.btn(ui, "snext", I::Next, pos2(x + 124.0, y), 40.0, 20.0, "") { self.c.cmd(Cmd::Next) }
            icon(&p, I::Vol, pos2(x + 166.0, y), 17.0, Color32::WHITE);
            self.volume(ui, Rect::from_center_size(pos2(x + 218.0, y), vec2(76.0, 5.0)), vol);
            if self.btn(ui, "smeno", I::Minus, pos2(x + 286.0, y), 36.0, 19.0, "Più piccolo (rotella)") { self.cfg.ssize = (self.cfg.ssize - 0.12).max(0.3) }
            if self.btn(ui, "spiu", I::Plus, pos2(x + 322.0, y), 36.0, 19.0, "Più grande (rotella)") { self.cfg.ssize = (self.cfg.ssize + 0.12).min(2.0) }
            let bt = Rect::from_center_size(pos2(x + 364.0, y), Vec2::splat(40.0));
            if self.btn(ui, "scosa", I::Full, bt.center(), 40.0, 20.0, "Cosa mostrare") { self.pop_toggle(Pop::Stage, bt) }
            if self.btn(ui, "stune", I::Tune, pos2(x + 402.0, y), 38.0, 20.0, "Personalizza") { self.open ^= true; self.pop = Pop::No }
            let tip = self.tip("Modifica la schermata", "edit");
            if self.btn(ui, "spen", I::Pen, pos2(x + 439.0, y), 38.0, 17.0, &tip) { self.start_modify() }
            if self.btn(ui, "sesci", I::X, pos2(x + 476.0, y), 38.0, 20.0, "Esci (Esc)") { self.set_stage(&ui.ctx().clone(), Stage::Off) }
        });
        self.pop_ui(ui, w);
        self.drawer_ui(ui, w);
    }
}
/// Riga impaginata: dal testo normale o composta a parte.
#[derive(Clone)]
enum Row { G(Arc<Galley>), B(Arc<crate::shape::Block>, f32) }
impl Row {
    fn size(&self) -> Vec2 { match self { Row::G(g) => g.size(), Row::B(b, _) => b.size } }
    fn corner(at: Pos2, al: u8, w: f32) -> Pos2 { at - vec2(match al { 0 => 0.0, 2 => w, _ => w / 2.0 }, 0.0) }
    fn words(&self) -> usize { match self { Row::G(g) => g.text().split_whitespace().count().max(1), Row::B(b, _) => b.count() } }
    /// Quanto e' larga davvero: una parola che non va a capo puo' uscire dai bordi.
    fn wide(&self) -> f32 { match self { Row::G(g) => g.rows.iter().map(|r| r.size.x).fold(0.0, f32::max), Row::B(b, _) => b.size.x } }
    fn letters(&self) -> usize { match self { Row::G(g) => g.rows.iter().map(|r| r.glyphs.len()).sum(), Row::B(b, _) => b.count() } }
    /// Ogni lettera per conto suo: `c` riceve la parola, a che punto della parola sta (0..1) e il numero della lettera, e da' colore, spostamento e scala.
    /// Le scritture composte si muovono una parola alla volta.
    fn shape_by(self, at: Pos2, al: u8, c: impl Fn(usize, f32, usize) -> (Color32, Vec2, f32)) -> Shape {
        match self {
            Row::B(b, w) => b.shape_by(Row::corner(at, al, w), |n| c(n, 0.0, n)),
            Row::G(g) => {
                let mut g = (*g).clone();
                // lettere di ogni parola, per sapere a che punto si e'
                let (mut len, mut gap) = (vec![], true);
                for r in &g.rows { for q in &r.glyphs { let sp = q.chr.is_whitespace(); if !sp { if gap { len.push(0) } if let Some(l) = len.last_mut() { *l += 1 } } gap = sp } gap |= r.ends_with_newline }
                let (mut n, mut k, mut i, mut gap) = (0usize, 0usize, 0usize, true);
                for r in &mut g.rows {
                    let end = r.ends_with_newline;
                    let r = Arc::make_mut(&mut r.row);
                    for q in &r.glyphs {
                        let sp = q.chr.is_whitespace();
                        if !sp { if gap { n += 1; k = 0 } else { k += 1 } }
                        gap = sp;
                        let w = n.saturating_sub(1);
                        let (col, d, z) = c(w, k as f32 / len.get(w).copied().unwrap_or(1).max(1) as f32, i);
                        i += 1;
                        let v = q.first_vertex as usize;
                        let Some(v) = r.visuals.mesh.vertices.get_mut(v..v + 4).filter(|_| !sp) else { continue };
                        let m = v[0].pos.lerp(v[3].pos, 0.5);
                        for v in v { v.color = col; v.pos = m + (v.pos - m) * z + d }
                    }
                    gap |= end; // una parola lunga spezzata su due righe resta una parola
                }
                epaint::TextShape::new(at, Arc::new(g), Color32::WHITE).into()
            }
        }
    }
    fn shape(self, at: Pos2, al: u8, c: Color32) -> Shape {
        match self {
            Row::G(g) => epaint::TextShape::new(at, g, c).with_override_text_color(c).into(),
            Row::B(b, w) => b.shape(Row::corner(at, al, w), |_| c),
        }
    }
}
/// Quanto della riga e' gia' stato cantato, da 0 a 1: le parole contano per quante lettere hanno.
fn sung(l: &Line, now: f64) -> f32 {
    let all: usize = l.w.iter().map(|w| w.1.chars().count() + 1).sum();
    if all == 0 { return (((now - l.t) / (l.end - l.t).max(1.0)) as f32).clamp(0.0, 1.0) }
    let mut o = 0.0;
    for (i, w) in l.w.iter().enumerate() {
        let e = l.w.get(i + 1).map_or(l.end.min(w.0 + 1500.0), |n| n.0);
        o += (w.1.chars().count() + 1) as f64 * ((now - w.0) / (e - w.0).max(1.0)).clamp(0.0, 1.0);
    }
    (o / all as f64) as f32
}
/// Per ogni lettera della riga, a quale parola cantata appartiene. Conta le lettere e non gli spazi: nelle lingue asiatiche non ci sono.
fn owners(s: &str, w: &[(f64, String)]) -> Vec<usize> {
    let n = |s: &str| s.chars().filter(|c| !c.is_whitespace()).count();
    let ends: Vec<usize> = w.iter().scan(0, |a, w| { *a += n(&w.1); Some(*a) }).collect();
    let (all, tot) = (n(s).max(1), ends.last().copied().unwrap_or(0));
    let mut i = 0;
    s.chars().map(|c| {
        let k = ends.partition_point(|e| *e <= i * tot / all).min(w.len().saturating_sub(1));
        if !c.is_whitespace() { i += 1 }
        k
    }).collect()
}
/// La riga da mostrare intera e, per ogni parola, da quando a quando la cantano. `skip`: senza cori ed effetti tra parentesi.
fn phrase(l: &Line, skip: bool) -> (String, Vec<(f64, f64)>) {
    let lead = if skip { crate::core::lead(&l.w) } else { l.w.iter().map(|w| w.1.clone()).collect() };
    let (mut s, mut when) = (String::new(), vec![]);
    for (i, w) in lead.iter().enumerate() {
        let t0 = l.w[i].0;
        let t1 = l.w.get(i + 1).map_or(l.end.min(t0 + 1500.0), |n| n.0.min(t0 + 2500.0)).max(t0);
        for x in w.split_whitespace() { if !s.is_empty() { s.push(' ') } s += x; when.push((t0, t1)) }
    }
    (s, when)
}
/// Entrata di parola o frase, tutta insieme: scala, spostamento in giu' e opacita'.
fn rise(fx: u8, e: f32) -> (f32, f32, f32) {
    let o = out(e / 0.24);
    match fx {
        0 => (0.86 + 0.14 * o, 12.0 * (1.0 - o), o),
        1 => (1.0, 54.0 * (1.0 - o), o),
        2 => (1.0, 0.0, (e / 0.28).min(1.0).powf(1.4)),
        3 => { let z = (e / 0.34).min(1.0); (1.0 - (1.0 - z).powi(2) * (1.0 - 3.2 * z) * 0.5, 0.0, o) }
        4 => (1.45 - 0.45 * o, 0.0, o),
        _ => (1.0, 0.0, 1.0),
    }
}
/// Entrata lettera per lettera: spostamento (in altezze), scala e opacita'.
fn enter(fx: u8, e: f32, tm: f32, i: usize, n: usize) -> (Vec2, f32, f32) {
    let d = (i as f32 * 0.035).min(0.3);
    let z = ((e - d) / 0.26).clamp(0.0, 1.0);
    let q = 1.0 - (1.0 - z).powi(3);
    match fx {
        6 => (vec2(0.0, 0.32 * (1.0 - q)), 0.8 + 0.2 * q, q),
        7 => (vec2(0.0, (tm * 4.0 - i as f32 * 0.55).sin() * 0.045), 1.0, (e / 0.12).min(1.0)),
        8 => { let b = if z < 0.7 { (z / 0.7).powi(2) } else { 1.0 - ((z - 0.7) / 0.3 * std::f32::consts::PI).sin() * 0.06 }; (vec2(0.0, -0.9 * (1.0 - b)), 1.0, (z * 3.0).min(1.0)) }
        9 => (Vec2::ZERO, 1.0, if e > i as f32 / n.max(1) as f32 * 0.22 { 1.0 } else { 0.0 }),
        _ => (Vec2::ZERO, 1.0, 1.0),
    }
}
fn side(al: u8) -> Align { match al { 0 => Align::LEFT, 2 => Align::RIGHT, _ => Align::Center } }
fn glow(p: &Painter, r: Rect, s: f32, c: [f32; 3], a: f32) {
    p.add(epaint::Shadow { offset: [0, 10], blur: (s * 0.3).min(200.0) as u8, spread: 4, color: col(c).gamma_multiply(0.3 * a) }.as_shape(r, s * 0.06));
    shadow(p, r.shrink(4.0), s * 0.05, (s * 0.16).min(110.0) as u8, (s * 0.05).min(30.0) as i8, 0.5 * a);
}
pub fn cover(p: &Painter, r: Rect, t: Option<TextureId>, a: f32, rad: f32) {
    match t {
        Some(t) => { p.add(epaint::RectShape::filled(r, rad, wh(a)).with_texture(t, uv()).with_round_to_pixels(false)); }
        None => { p.rect_filled(r, rad, wh(0.08 * a)); }
    }
    p.add(epaint::RectShape::stroke(r, rad, Stroke::new(1.0_f32, wh(0.14 * a)), StrokeKind::Inside).with_round_to_pixels(false));
}
/// Immagine ritagliata a cerchio, girata di `rot`.
pub fn circle(p: &Painter, c: Pos2, r: f32, t: Option<TextureId>, rot: f32, a: f32) {
    let Some(t) = t else { p.circle_filled(c, r, wh(0.1 * a)); return };
    let (mut m, n) = (Mesh::with_texture(t), 96u32);
    let v = |rr: f32, an: f32, col: Color32| epaint::Vertex { pos: c + vec2(an.cos(), an.sin()) * rr, uv: pos2(0.5, 0.5) + vec2((an - rot).cos(), (an - rot).sin()) * 0.485 * (rr / r).min(1.0), color: col };
    m.vertices.push(v(0.0, 0.0, wh(a)));
    for i in 0..=n {
        let an = i as f32 / n as f32 * std::f32::consts::TAU;
        m.vertices.push(v(r - 0.6, an, wh(a)));
        m.vertices.push(v(r + 0.6, an, Color32::TRANSPARENT));
    }
    for i in 0..n {
        let k = 1 + i * 2;
        m.add_triangle(0, k, k + 2);
        m.add_triangle(k, k + 1, k + 2);
        m.add_triangle(k + 1, k + 3, k + 2);
    }
    p.add(Shape::mesh(m));
}
/// Ventaglio di luce che resta fermo mentre il disco gira.
fn sheen(p: &Painter, c: Pos2, r0: f32, r1: f32, f: impl Fn(f32) -> Color32) {
    let (mut m, n) = (Mesh::default(), 120u32);
    for i in 0..=n {
        let an = i as f32 / n as f32 * std::f32::consts::TAU;
        let d = vec2(an.cos(), an.sin());
        m.colored_vertex(c + d * r0, f(an));
        m.colored_vertex(c + d * r1, f(an));
    }
    for i in 0..n {
        let k = i * 2;
        m.add_triangle(k, k + 1, k + 2);
        m.add_triangle(k + 1, k + 3, k + 2);
    }
    p.add(Shape::mesh(m));
}
pub fn disc(p: &Painter, c: Pos2, r: f32, t: Option<TextureId>, spin: f32, a: f32) {
    let ink = Color32::from_rgb(13, 12, 16).gamma_multiply(a);
    p.circle_filled(c, r, ink);
    let step = (r * 0.022).max(1.6);
    let mut g = r * 0.42;
    let mut k = 0;
    while g < r * 0.975 {
        p.circle_stroke(c, g, Stroke::new(step * 0.42, wh(if k % 9 == 8 { 0.0 } else { 0.05 + 0.02 * ((k * 7 % 5) as f32 / 5.0) } * a)));
        g += step;
        k += 1;
    }
    sheen(p, c, r * 0.4, r * 0.985, |an| { let v = ((an * 2.0 + 1.3).sin().max(0.0)).powi(7) * 0.17 + ((an * 2.0 - 0.9).sin().max(0.0)).powi(22) * 0.09; wh(v * a) });
    circle(p, c, r * 0.38, t, spin, a);
    p.circle_stroke(c, r * 0.38, Stroke::new(1.0_f32, bl(0.5 * a)));
    p.circle_filled(c, r * 0.035, ink);
    p.circle_stroke(c, r * 0.035, Stroke::new(1.0_f32, wh(0.25 * a)));
    p.circle_stroke(c, r - 0.5, Stroke::new(1.0_f32, wh(0.13 * a)));
}
pub fn cd(p: &Painter, c: Pos2, r: f32, t: Option<TextureId>, spin: f32, a: f32) {
    circle(p, c, r, t, spin, a);
    sheen(p, c, r * 0.2, r, |an| {
        let k = ((an * 2.0 + 0.6).sin().max(0.0)).powi(4);
        let h = (an * 5.0).sin() * 0.5 + 0.5;
        Color32::from_rgba_unmultiplied((150.0 + 105.0 * h) as u8, (190.0 + 60.0 * (1.0 - h)) as u8, 255, (120.0 * k * a) as u8)
    });
    p.circle_filled(c, r * 0.2, Color32::from_rgb(205, 210, 222).gamma_multiply(0.5 * a));
    p.circle_stroke(c, r * 0.2, Stroke::new(1.0_f32, wh(0.6 * a)));
    p.circle_filled(c, r * 0.085, Color32::from_rgb(20, 21, 28).gamma_multiply(a));
    p.circle_stroke(c, r * 0.085, Stroke::new(1.2_f32, wh(0.5 * a)));
    p.circle_stroke(c, r - 0.5, Stroke::new(1.2_f32, wh(0.35 * a)));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lettere_e_parole() {
        let w = |v: &[&str]| v.iter().map(|s| (0.0, s.to_string())).collect::<Vec<_>>();
        assert_eq!(owners("ab cd", &w(&["ab", "cd"])), [0, 0, 1, 1, 1]);
        assert_eq!(owners("君の名は", &w(&["君", "の", "名は"])), [0, 1, 2, 2]);
        assert!(owners("", &w(&[])).is_empty());
    }
    #[test]
    fn frase_intera_coi_tempi() {
        let w = |t: f64, s: &str| (t, s.to_owned());
        let l = Line { t: 0.0, end: 3000.0, sure: true, x: "Resta qui (oh oh) con me".into(), w: vec![w(0.0, "Resta"), w(500.0, "qui"), w(900.0, "(oh"), w(1200.0, "oh)"), w(1500.0, "con"), w(2000.0, "me")] };
        let (s, t) = phrase(&l, true);
        assert_eq!((s.as_str(), t), ("Resta qui con me", vec![(0.0, 500.0), (500.0, 900.0), (1500.0, 2000.0), (2000.0, 3000.0)]));
        let (s, t) = phrase(&l, false);
        assert_eq!((s.as_str(), t.len()), ("Resta qui (oh oh) con me", 6));
        assert!(phrase(&Line { w: vec![], ..l }, true).0.is_empty());
    }
}
