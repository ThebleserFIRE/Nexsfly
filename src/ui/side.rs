//! Colonne laterali: playlist e coda. La larghezza si cambia in modalita' modifica, la grandezza anche con Ctrl e rotella.
use super::*;
const SHUT: f32 = 84.0;
/// Una riga della colonna: chi e' (per riconoscerla quando cambia posto), titolo, sotto, copertina.
#[derive(Clone, Default)]
pub struct RowT { key: u64, a: String, b: String, th: String, /// playlist: 0 ferma, 1 sta partendo, 2 suona, 3 in pausa
    st: u8 }
/// Quello che la colonna mostrava un attimo fa, e le righe che stanno andando via.
#[derive(Default)]
pub struct Shelf2 { rows: Vec<RowT>, gone: Vec<(RowT, f32, Instant)> }
/// Una riga della coda presa col mouse: quale, da dove, dove andrebbe, e in che punto e' stata presa.
#[derive(Clone, Copy)]
pub struct Hold { key: u64, from: usize, to: usize, grab: f32 }
fn rows(li: usize, pls: &[Pl], q: &[Track]) -> Vec<RowT> {
    use std::hash::{Hash, Hasher};
    let mut seen: HashMap<u64, u32> = HashMap::new();
    let mut mk = |a: &str, b: &str, th: &str, id: &str| {
        let mut h = std::hash::DefaultHasher::new();
        (a, b, id).hash(&mut h);
        // lo stesso brano due volte in coda: due righe diverse
        let n = seen.entry(h.finish()).and_modify(|n| *n += 1).or_insert(0);
        n.hash(&mut h);
        RowT { key: h.finish(), a: a.into(), b: b.into(), th: th.into(), st: 0 }
    };
    if li == 0 { pls.iter().map(|p| mk(&p.name, &p.sub, &p.th, &p.uri)).collect() } else { q.iter().map(|t| mk(&t.title, &t.artist, if t.th.is_empty() { &t.img } else { &t.th }, "")).collect() }
}

impl App {
    /// Rettangoli delle due colonne (sinistra, destra), gia' con l'entrata animata.
    pub fn side_rects(&mut self, w: Rect, k: f32) -> (Option<Rect>, Option<Rect>) {
        let mut o = [None, None];
        for s in 0..2 {
            // s: 0 sinistra, 1 destra; li: 0 playlist, 1 coda
            let li = if self.cfg.swap { 1 - s } else { s };
            let gone = self.gone(if li == 0 { E::Lists } else { E::Queue });
            let on = if li == 0 { self.cfg.lists } else { self.cfg.queue } && (!gone || self.modify);
            let kk = self.sp(("lato", s), if on { 1.0 } else { 0.0 }, SOFT) * k;
            let lim = (w.width() * 0.27).max(SHUT);
            let want = if self.cfg.lw[li] < 130.0 { SHUT } else { self.cfg.lw[li].min(lim) };
            let wd = self.sp(("largo", li), want, 26.0);
            if kk < 0.01 { continue }
            let off = (1.0 - kk) * (wd + 30.0);
            let x = if s == 0 { w.left() + 14.0 - off } else { w.right() - 14.0 - wd + off };
            let e = if li == 0 { E::Lists } else { E::Queue };
            // finestra stretta: le colonne si fermano sopra ai pulsanti della barra
            let low = self.low_of(w, wd);
            let r = self.place(e, Rect::from_min_size(pos2(x, w.top() + 14.0), vec2(wd, w.height() - 14.0 - low)), w);
            o[s] = Some(r);
        }
        (o[0], o[1])
    }
    /// Quanto spazio lasciare sotto a una colonna larga `wd`.
    pub fn low_of(&self, w: Rect, wd: f32) -> f32 { if w.center().x + (w.width() - 36.0).min(980.0) / 2.0 - 12.0 > w.right() - 14.0 - wd { 156.0 } else { 108.0 } }
    pub fn sides_ui(&mut self, ui: &mut Ui, w: Rect, r: (Option<Rect>, Option<Rect>), mix: f32, block: bool, playing: bool) {
        let (pls, q) = { let s = self.c.lock(); (s.pls.clone(), s.queue.clone()) };
        for (s, r) in [r.0, r.1].into_iter().enumerate() {
            if let Some(r) = r {
                if self.gone(if self.cfg.swap != (s == 1) { E::Queue } else { E::Lists }) { continue }
                let li = if self.cfg.swap { 1 - s } else { s };
                self.side(ui, r, r.center().x > w.center().x, li, &pls, &q, mix, block, playing);
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn side(&mut self, ui: &mut Ui, r: Rect, right: bool, li: usize, pls: &[Pl], q: &[Track], mix: f32, block: bool, playing: bool) {
        let ctx = ui.ctx().clone();
        let p0 = ui.painter().clone();
        let (style, z) = (self.cfg.lstyle, self.cfg.ls[li]);
        let shut = r.width() < 130.0;
        let al = ((mix - 0.2) / 0.8).clamp(0.0, 1.0);
        if style == 0 { self.glass(&p0, r, 26.0, al, 0.06) }
        // larghezza e grandezza si cambiano in modalita' modifica
        // geometria: in prospettiva disegno al doppio e poi riduco, cosi' le scritte restano nitide
        let (sc, an) = if style == 1 { (2.0, self.cfg.tilt.to_radians() * if right { -1.0 } else { 1.0 }) } else { (1.0, 0.0) };
        let piv = pos2(if right { r.right() } else { r.left() }, r.center().y);
        let (rf, ri) = rot_y(piv, 1000.0, an);
        let f = move |v: Pos2| rf(piv + (v - piv) / sc);
        let inv = move |v: Pos2| piv + (ri(v) - piv) * sc;
        let big = Rect::from_min_max(piv + (r.min - piv) * sc, piv + (r.max - piv) * sc);
        let u = sc; // unita'
        let inside = ctx.input(|i| i.pointer.hover_pos()).filter(|m| !block && r.contains(*m));
        let over = self.sp(("sopra", li), inside.is_some() as u8 as f32, SNAP);
        let mut list = rows(li, pls, q);
        if li == 0 { let s = self.c.lock(); for (r, p) in list.iter_mut().zip(pls) { r.st = s.src_state(p.src()) } }
        // la riga che si trascina sta gia' nel posto nuovo, le altre le fanno spazio
        let mut held = self.hold.filter(|_| li == 1);
        if let Some(h) = held {
            if list.get(h.from).is_some_and(|r| r.key == h.key) { let r = list.remove(h.from); list.insert(h.to.min(list.len()), r) } else { self.hold = None; held = None }
        }
        let list = list;
        let n = list.len();
        self.follow(li, &list);
        let (head, rh) = (if shut { 62.0 } else { 66.0 } * u, if shut { (r.width() - 14.0) * u } else { 60.0 * z * u });
        let body = Rect::from_min_max(pos2(big.left(), big.top() + head), pos2(big.right(), big.bottom() - 8.0 * u));
        let max = (n as f32 * rh + 10.0 * u - body.height()).max(0.0);
        if inside.is_some() {
            let (d, ctrl, zd) = ctx.input(|i| (i.smooth_scroll_delta.y, i.modifiers.ctrl, i.zoom_delta()));
            if ctrl || zd != 1.0 {
                self.cfg.ls[li] = (z * zd).clamp(0.7, 1.8);
            } else {
                self.scroll[li] -= d * 1.25 * u;
            }
        }
        self.scroll[li] = self.scroll[li].clamp(0.0, max);
        let so = { let t = self.scroll[li]; self.sp(("scorri", li), t, 26.0) };
        let p = p0.with_clip_rect(if style == 1 { Rect::EVERYTHING } else { r.shrink2(vec2(0.0, 2.0)) });
        let (mut v, mut tx): (Vec<Shape>, Vec<Shape>) = (vec![], vec![]);
        let mut pics: Vec<(TextureId, Rect, f32)> = vec![];
        // la colonna di destra e' lo specchio di quella di sinistra: copertine sul bordo esterno, scritte allineate a destra
        let fx = move |x: f32| if right { big.left() + big.right() - x } else { x };
        let fr = move |r: Rect| if right { Rect::from_min_max(pos2(fx(r.right()), r.top()), pos2(fx(r.left()), r.bottom())) } else { r };
        let txt = |v: &mut Vec<Shape>, x: f32, y: f32, t: &str, f: FontId, a: f32, w: f32| {
            if a < 0.004 { return }
            let (mut s, z) = line(&p, pos2(x, y), t, f, wh(a), w, 0);
            if right { s.translate(vec2(fx(x) - z.x - x, 0.0)) }
            v.push(s)
        };
        if !shut {
            let (h1, h2) = if li == 0 { (lang::t("Playlist"), if n > 0 { lang::f("{} nella libreria", &[&n.to_string()]) } else { "Carico…".into() }) } else { (lang::t("In coda"), if n > 1 { lang::f("Poi {}", &[&q[1].title]) } else { "Nient'altro in coda".into() }) };
            let w1 = big.width() - (32.0 + 100.0 * over) * u;
            txt(&mut tx, big.left() + 18.0 * u, big.top() + 15.0 * u, h1, b(21.0 * u), 1.0, w1);
            txt(&mut tx, big.left() + 18.0 * u, big.top() + 41.0 * u, &h2, rg(12.5 * u), 0.72, big.width() - 36.0 * u);
        }
        let mp = inside.map(&inv).filter(|m| body.contains(*m));
        if let (Some(h), Some(m)) = (held, ctx.input(|i| i.pointer.hover_pos()).map(&inv)) {
            let y = (m.y - h.grab - body.top() + so) / rh;
            self.springs.insert(Id::new(("posto", li, h.key)), Sp(y.clamp(1.0, n as f32 - 1.0), 0.0));
            self.hold = Some(Hold { to: (y.round().max(1.0) as usize).min(n - 1), ..h });
            self.busy = true;
            // vicino ai bordi la lista scorre da sola
            let d = ((m.y - body.bottom() + 46.0 * u).max(0.0) - (body.top() + 30.0 * u - m.y).max(0.0)).clamp(-60.0 * u, 60.0 * u);
            self.scroll[li] += d * self.dt * 9.0;
        }
        let tm = ctx.input(|i| i.time);
        let (mut hit, mut hr) = (None, None);
        let pad = 8.0 * u;
        // le righe spariscono prima di arrivare sotto al titolo, e piano in fondo: ogni punto ha la sua opacita'
        let (t0, t1) = ((so / (18.0 * u)).clamp(0.0, 1.0), ((max - so) / (18.0 * u)).clamp(0.0, 1.0));
        let rim = move |q: Pos2| {
            let (a, b) = (((q.y - body.top()) / (26.0 * u)).clamp(0.0, 1.0), ((body.bottom() - q.y) / (64.0 * u)).clamp(0.0, 1.0));
            (1.0 - t0 * (1.0 - a * a * (3.0 - 2.0 * a))) * (1.0 - t1 * (1.0 - b))
        };
        let px = sc / ctx.pixels_per_point();
        let mut plates: Vec<(Rect, f32, f32)> = vec![];
        // piana e ferma: tutto sui pixel, nitido. In movimento segue il movimento
        let rolling = self.sp_live(("scorri", li)) || self.sp_live(("lato", right as usize)) || self.sp_live(("largo", li)) || going(al);
        let (mut still, mut go): (Vec<Shape>, Vec<Shape>) = (vec![], vec![]);
        let mut top: Vec<Shape> = vec![]; // sopra a copertine e scritte
        let mut holes: Vec<(Pos2, f32)> = vec![]; // dove c'e' un tondo le scritte lunghe sfumano
        // il piatto del brano che suona resta al suo posto: sono le righe che ci arrivano sopra
        if li == 1 && n > 0 {
            let y = body.top() - so;
            let en = self.sp_from(("entra", li, 0usize), 0.0, if mix > 0.15 { 1.0 } else { 0.0 }, 14.0);
            let rr = Rect::from_min_size(pos2(big.left() + pad - (1.0 - en) * 24.0 * u, y), vec2(big.width() - 2.0 * pad, rh - 4.0 * u));
            plates.push((fr(rr), 0.2 * en, 0.16 * en));
        }
        let hk = held.map_or(0, |h| h.key);
        // quella presa si disegna per ultima, sopra alle altre
        let order: Vec<usize> = (0..n).filter(|i| list[*i].key != hk).chain((0..n).filter(|i| list[*i].key == hk && held.is_some())).collect();
        for i in order {
            let row = &list[i];
            let mine = held.is_some() && row.key == hk;
            let at = if mine { self.sp_now(("posto", li, row.key)) } else { self.sp(("posto", li, row.key), i as f32, 13.0) };
            let y = body.top() + at * rh - so;
            if y < body.top() - rh || y > body.bottom() { continue }
            let life = self.sp(("vita", li, row.key), 1.0, (15.0 - i.min(12) as f32 * 0.7).max(6.0)).max(0.0);
            let y = y + (1.0 - life) * 14.0 * u;
            // sotto alla riga presa le altre si spengono, cosi' le scritte non si accavallano
            let life = if held.is_some() && !mine && i > 0 { let d = (at - self.sp_now(("posto", li, hk))).abs(); life * ((d - 0.25) / 0.65).clamp(0.12, 1.0) } else { life };
            let rr = Rect::from_min_size(pos2(big.left() + pad, y), vec2(big.width() - 2.0 * pad, rh - 4.0 * u));
            let hv = if held.is_some() { mine } else { mp.is_some_and(|m| m.y >= y && m.y < y + rh) };
            let lift = self.sp(("presa", li, row.key), if mine { 1.0 } else { 0.0 }, 20.0);
            if lift > 0.01 { plates.push((fr(rr.expand(3.0 * u * lift)), 0.16 * lift, 0.3 * lift)) }
            if hv && held.is_none() { hit = Some(i); hr = Some(rr) }
            let e = self.sp(("riga", li, row.key), if hv { 1.0 } else { 0.0 }, SNAP);
            // cascata quando la colonna entra
            let en = self.sp_from(("entra", li, i.min(14)), 0.0, if mix > 0.15 + 0.03 * i.min(14) as f32 { 1.0 } else { 0.0 }, 14.0);
            let on = li == 1 && i == 0;
            let onk = self.sp(("suona", li, row.key), if on { 1.0 } else { 0.0 }, 13.0);
            // la playlist che suona resta accesa
            let act = self.sp(("fonte", li, row.key), if row.st > 0 { 1.0 } else { 0.0 }, 15.0);
            if act > 0.01 {
                let a = en * life * act;
                plates.push((fr(rr), 0.15 * a, 0.13 * a));
            }
            let mv = rolling || going(e) || going(en) || going(life) || going(onk) || self.sp_live(("posto", li, row.key));
            let rr = if mv || style == 1 { rr } else { rr.translate(vec2(0.0, snap(&ctx, rr.top()) - rr.top())) };
            self.side_row(row, rr, (1.0 - en) * -24.0 * u, en * life, e, onk, (shut, z, u), &txt, &fr, &rim, if mv { &mut go } else { &mut still }, &mut v, &mut pics);
            let a = en * life * rim(rr.center());
            if !shut {
                let c = pos2(fx(rr.right() - 20.0 * u), rr.center().y);
                if onk > 0.02 {
                    for j in 0..3 {
                        let e = if playing { 0.3 + 0.7 * ((tm * (5.0 + j as f64 * 1.7) + j as f64 * 1.3).sin() * 0.5 + 0.5) as f32 } else { 0.28 };
                        let x = c.x + (j as f32 * 5.5 - 7.1) * u;
                        v.push(epaint::RectShape::filled(Rect::from_min_max(pos2(x, c.y + (7.0 - 14.0 * e) * u), pos2(x + 3.2 * u, c.y + 7.0 * u)), 1.2 * u, wh(a * onk)).with_round_to_pixels(false).into());
                    }
                }
                let k = if li == 0 { e.max(act) } else { e };
                if k > 0.02 && !on {
                    holes.push((c, k));
                    if row.st == 1 { self.busy = true }
                    let free = 1.0 - lift;
                    top.extend(badge(c, 13.0 * u * (0.7 + 0.3 * k), k * a * free, row.st, if act > 0.5 { e } else { 0.0 }, if playing || row.st == 1 { tm } else { 0.0 }));
                    if li == 1 {
                        // togli dalla coda
                        let c = c + vec2(31.0 * u * if right { 1.0 } else { -1.0 }, 0.0);
                        holes.push((c, k));
                        let on = mp.is_some_and(|m| (m - c).length() < 15.0 * u);
                        let o = self.sp(("togli", row.key), if on { 1.0 } else { 0.0 }, SNAP);
                        let (r, al) = (13.0 * u * (0.7 + 0.3 * k), k * a * free);
                        top.push(Shape::circle_filled(c, r, wh((0.2 + 0.74 * o) * al)));
                        let ink = if o > 0.5 { INK.gamma_multiply(al) } else { wh(al) };
                        for m in [1.0, -1.0] { top.push(Shape::line_segment([c + vec2(-0.3, -0.3 * m) * r, c + vec2(0.3, 0.3 * m) * r], Stroke::new(1.9 * u, ink))) }
                    }
                }
            } else if act > 0.02 {
                let s = (rr.width() - 12.0 * u) / 2.0;
                let c = pos2(fx(rr.left() + 6.0 * u + s), rr.center().y) + vec2(s * 0.62 * if right { -1.0 } else { 1.0 }, s * 0.62);
                top.extend(badge(c, 9.5 * u * (0.7 + 0.3 * act), act * a, row.st, 0.0, if playing || row.st == 1 { tm } else { 0.0 }));
            }
        }
        // le righe uscite dalla lista svaniscono salendo
        let gone = std::mem::take(&mut self.shelf[li].gone);
        for (row, at, t) in &gone {
            let k = (t.elapsed().as_secs_f32() / 0.3).min(1.0);
            self.busy = true;
            let y = body.top() + (at - 0.12 * out(k)) * rh - so;
            if y < body.top() - rh || y > body.bottom() { continue }
            let rr = Rect::from_min_size(pos2(big.left() + pad, y), vec2(big.width() - 2.0 * pad, rh - 4.0 * u));
            self.side_row(row, rr, 0.0, (1.0 - k).powi(2), 0.0, 0.0, (shut, z, u), &txt, &fr, &rim, &mut go, &mut v, &mut pics);
        }
        self.shelf[li].gone = gone.into_iter().filter(|g| g.2.elapsed().as_secs_f32() < 0.3).collect();
        if let Some((h, a)) = self.glide_at(if li == 0 { "gpl" } else { "gcoda" }, hr.map(&fr), so) { plates.insert(0, (h, 0.13 * a, 0.08 * a)) }
        let dim = |q: Pos2| holes.iter().filter(|h| (h.0.y - q.y).abs() < 28.0 * u).fold(rim(q), |a: f32, h| { let t = (((h.0.x - q.x).abs() - 16.0 * u) / (20.0 * u)).clamp(0.0, 1.0); a * (1.0 - h.1 * (1.0 - t)) });
        for (q, a, l) in plates { p.add(plate(q, 14.0 * u, a * al, l * al, px, &f, rim)); }
        p.extend(warp(&ctx, v, &f, al, sc));
        let mut lots: Vec<fx::Lot> = pics.into_iter().map(|(t, ir, a)| tile(t, ir, uv(), &f, |k| wh(a * al * rim(ir.min + k.to_vec2() * ir.size())))).collect();
        if style == 1 {
            let grow = 2.0 / ctx.pixels_per_point();
            letters(&ctx, tx, grow, &f, |_| al, &mut lots);
            still.append(&mut go);
            letters(&ctx, still, grow, &f, |q| al * dim(q), &mut lots);
            p.add(fx::fine(&self.fx, p.clip_rect().intersect(p0.clip_rect()), lots));
        } else {
            p.add(fx::fine(&self.fx, p.clip_rect().intersect(p0.clip_rect()), lots));
            if al < 0.998 { go.append(&mut still) }
            p.extend(masked(&ctx, still, false, dim));
            p.extend(masked(&ctx, go, true, |q| al * dim(q)));
            p.extend(masked(&ctx, tx, al < 0.998, |_| al));
        }
        p.extend(warp(&ctx, top, &f, al, sc));
        // comandi rapidi in alto, solo quando ci sei sopra
        let hy = r.top() + if shut { 31.0 } else { 27.0 };
        if over > 0.02 && !block {
            ui.scope(|ui| {
                ui.set_opacity(over * al);
                if shut {
                    if self.btn(ui, ("apri", li), I::Side, pos2(r.center().x, hy), 36.0, 19.0, "Allarga") { self.cfg.lw[li] = 280.0 }
                } else {
                    let (x, d) = if right { (r.left() + 24.0, -31.0) } else { (r.right() - 24.0, 31.0) };
                    if self.btn(ui, ("chiudi", li), I::Side, pos2(x, hy), 30.0, 17.0, "Stringi") { self.cfg.lw[li] = 80.0 }
                    if self.btn(ui, ("piu", li), I::Plus, pos2(x - d, hy), 30.0, 17.0, "Più grande (Ctrl e rotella)") { self.cfg.ls[li] = (z + 0.15).min(1.8) }
                    if self.btn(ui, ("meno", li), I::Minus, pos2(x - 2.0 * d, hy), 30.0, 17.0, "Più piccolo") { self.cfg.ls[li] = (z - 0.15).max(0.7) }
                }
            });
        }
        let zone = Rect::from_min_max(pos2(r.left(), r.top() + head / u), r.max).shrink2(vec2(8.0, 0.0));
        if let Some(h) = self.hold.filter(|_| li == 1) {
            let rs = ui.interact(zone, Id::new(("lista", li)), Sense::click_and_drag());
            ctx.set_cursor_icon(CursorIcon::Grabbing);
            if rs.drag_stopped() || !ctx.input(|i| i.pointer.any_down()) {
                self.hold = None;
                if h.from != h.to { self.c.queue_move(h.from, Some(h.to)) }
            }
            return;
        }
        if let Some(i) = hit {
            let rs = ui.interact(zone, Id::new(("lista", li)), if li == 1 { Sense::click_and_drag() } else { Sense::click() });
            if li == 1 && i > 0 && n > 2 && rs.drag_started() {
                // da dove l'ha presa, non da dove e' arrivato il mouse
                if let Some(m) = ctx.input(|i| i.pointer.press_origin()).map(&inv) {
                    let k = ((m.y - body.top() + so) / rh).floor();
                    if k >= 1.0 && (k as usize) < n { let k = k as usize; self.hold = Some(Hold { key: list[k].key, from: k, to: k, grab: m.y - (body.top() + k as f32 * rh - so) }) }
                }
                return;
            }
            ctx.set_cursor_icon(CursorIcon::PointingHand);
            if shut { rs.clone().on_hover_text_at_pointer(if li == 0 { pls[i].name.clone() } else { format!("{} · {}", q[i].title, q[i].artist) }); }
            if rs.secondary_clicked() && li == 1 { let at = ctx.input(|i| i.pointer.interact_pos()).unwrap_or(r.center()); self.menu_open(&q[i], at); if let Some(m) = &mut self.menu { m.qi = i } }
            if rs.clicked() {
                let direct = mp.is_some_and(|m| fx(m.x) > body.right() - 46.0 * u) && !shut;
                let cut = mp.is_some_and(|m| (fx(m.x) - (body.right() - pad - 51.0 * u)).abs() < 15.0 * u && (m.y - (body.top() + i as f32 * rh - so + (rh - 4.0 * u) / 2.0)).abs() < 15.0 * u) && !shut;
                if li == 1 { if i > 0 { if cut { self.c.queue_move(i, None) } else { self.c.cmd(Cmd::Jump(i)) } } } else if direct { match list[i].st { 0 => self.c.play_list(&pls[i]), 1 => {} s => self.c.cmd(Cmd::Play(s == 3)) } } else { self.open_list(pls[i].clone()) }
            }
        }
    }
    /// Copertina e scritte di una riga. `onk`: quanto e' il brano che suona.
    #[allow(clippy::too_many_arguments)]
    fn side_row(&mut self, row: &RowT, rr: Rect, dx: f32, a: f32, e: f32, onk: f32, (shut, z, u): (bool, f32, f32), txt: &dyn Fn(&mut Vec<Shape>, f32, f32, &str, FontId, f32, f32), fr: &dyn Fn(Rect) -> Rect, rim: &dyn Fn(Pos2) -> f32, tx: &mut Vec<Shape>, v: &mut Vec<Shape>, pics: &mut Vec<(TextureId, Rect, f32)>) {
        let s = if shut { rr.width() - 12.0 * u } else { 44.0 * z * u };
        let ir = fr(Rect::from_min_size(rr.min + vec2(6.0 * u + dx, (rr.height() - s) / 2.0), Vec2::splat(s)).scale_from_center(1.0 + 0.05 * e));
        // la copertina appena arrivata compare piano
        let t = self.im.get(&row.th, if z > 1.25 || shut { 160 } else { 128 }, self.frame);
        let k = self.sp(("arriva", &row.th), t.is_some() as u8 as f32, 14.0);
        if k < 0.998 { v.push(epaint::RectShape::filled(ir, s * 0.17, wh(0.09 * a * (1.0 - k) * rim(ir.center()))).into()) }
        if let Some(t) = t { pics.push((t, ir, a * k)) }
        if shut { return }
        let x0 = rr.left() + (18.0 + 44.0 * z) * u;
        // chi suona lascia il posto ai comandi; le altre righe usano tutto lo spazio
        let tw = rr.right() - x0 - if row.st > 0 || onk > 0.5 { 38.0 } else { 12.0 } * u;
        let x = x0 + 4.0 * e * u + dx;
        let (f1, f2) = (14.5 * z.sqrt() * u, 12.5 * z.sqrt() * u);
        let y0 = rr.center().y - (f1 + f2) * 0.68;
        txt(tx, x, y0, &row.a, b(f1), a, tw);
        txt(tx, x, y0 + f1 * 1.34, &row.b, rg(f2), (0.7 + 0.12 * onk) * a, tw);
    }
    /// La lista e' cambiata: le righe rimaste scivolano al posto nuovo, le nuove entrano, quelle tolte svaniscono.
    fn follow(&mut self, li: usize, new: &[RowT]) {
        if self.shelf[li].rows.len() == new.len() && self.shelf[li].rows.iter().zip(new).all(|(a, b)| a.key == b.key) { return }
        let old = std::mem::replace(&mut self.shelf[li].rows, new.to_vec());
        for (i, r) in old.iter().enumerate() {
            if new.iter().any(|n| n.key == r.key) { continue }
            let at = self.springs.get(&Id::new(("posto", li, r.key))).map_or(i as f32, |s| s.0);
            for n in ["posto", "vita", "riga", "suona", "fonte", "presa"] { self.springs.remove(&Id::new((n, li, r.key))); }
            if at < 16.0 && !self.cfg.calm { self.shelf[li].gone.push((r.clone(), at, Instant::now())) }
        }
        for (i, r) in new.iter().enumerate() {
            if old.iter().any(|o| o.key == r.key) { continue }
            self.springs.insert(Id::new(("posto", li, r.key)), Sp(i as f32, 0.0));
            // se c'e' qualcosa che sta andando via, prima si libera il posto
            self.springs.insert(Id::new(("vita", li, r.key)), Sp(if self.shelf[li].gone.is_empty() { 0.0 } else { -0.9 }, 0.0));
        }
    }
    pub fn open_list(&mut self, p: Pl) {
        self.q.clear();
        self.pan_at = Instant::now();
        self.c.open(p);
    }
}
