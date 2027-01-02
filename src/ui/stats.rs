//! Le tue statistiche: settimana, mese, anno, sempre. Minuti, artisti e canzoni piu' sentiti, un momento speciale, e l'immagine da mandare agli amici.
use super::*;
use crate::stats::{self, Span, Star, Sum, Top};
const SPANS: [(Span, &str); 4] = [(Span::Week, "Settimana"), (Span::Month, "Mese"), (Span::Year, "Anno"), (Span::All, "Totale")];

/// Stato della pagina.
pub struct Page { pub span: Span, pub back: i64, at: Instant, asked: bool, /// classifica intera aperta: artisti o canzoni
    pub list: Option<bool>, last: Option<Arc<(Span, i64, Sum)>>, /// condividi: fotogrammi da aspettare prima della foto
    shot: u8, busy: bool, area: Rect, /// quante volte e' stata aperta: lo scorrimento riparte da capo
    visit: u32 }
impl Default for Page {
    fn default() -> Self { Page { span: Span::Week, back: 0, at: Instant::now(), asked: false, list: None, last: None, shot: 0, busy: false, area: Rect::NOTHING, visit: 0 } }
}
fn month(m: i64, short: bool) -> String { crate::pc::name(if short { 0x44 } else { 0x38 } + m as u32 - 1) }
fn num(n: u64) -> String {
    let s = n.to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { o.push('\u{2009}') } o.push(c) }
    o
}

fn chevron(p: &Painter, c: Pos2, s: f32, k: Color32) { p.add(Shape::line([vec2(-0.14, -0.3), vec2(0.16, 0.0), vec2(-0.14, 0.3)].map(|v| c + v * s).to_vec(), Stroke::new(1.8_f32, k))); }
impl Page { pub fn photo(&self) -> bool { self.shot > 1 } }
impl App {
    /// Come la prima volta: settimana di adesso, in cima, niente elenchi aperti.
    pub fn stats_fresh(&mut self) {
        let n = self.sta.visit + 1;
        self.sta = Page { visit: n, ..Default::default() };
        for a in [true, false] { self.springs.remove(&Id::new(("stattutti", a))); }
    }
    pub fn stats_open(&mut self) { self.sta.at = Instant::now(); self.sta.asked = false; self.sta.shot = 0 }
    /// Titolo del periodo e date.
    fn stats_when(&self, first: i64) -> (String, String) {
        let today = (stats::now() as i64 + crate::pc::zone() as i64).div_euclid(86400);
        let (a, b) = stats::range(self.sta.span, self.sta.back, today);
        let ((y, m, d), (y2, m2, d2)) = (stats::date(a), stats::date(b - 1));
        let _ = y2;
        let (t, b0) = (self.sta.back, |x: i64, m: i64| format!("{x} {}", month(m, true)));
        match self.sta.span {
            Span::Week => (lang::t(match t { 0 => "Questa settimana", 1 => "Settimana scorsa", _ => "Settimana" }).into(), if m == m2 { format!("{d} – {}", b0(d2, m2)) } else { format!("{} – {}", b0(d, m), b0(d2, m2)) }),
            Span::Month => { let n = month(m, false); let n = n.chars().next().map_or(String::new(), |c| c.to_uppercase().collect::<String>() + &n[c.len_utf8()..]); (n, y.to_string()) }
            Span::Year => (y.to_string(), lang::t(if t == 0 { "Quest'anno" } else { "Anno" }).into()),
            Span::All => { let (y, m, d) = stats::date(first); (lang::t("Da sempre").into(), lang::f("Dal {}", &[&format!("{} {y}", b0(d, m))])) }
        }
    }
    /// Tutto in una schermata: la pagina finisce sopra ai pulsanti in basso e scorre solo se la finestra e' piccola.
    pub fn stats_ui(&mut self, ui: &mut Ui, w: Rect, fade: f32, block: bool) {
        let ctx = ui.ctx().clone();
        if !self.sta.asked { self.sta.asked = true; self.c.stats(self.sta.span, self.sta.back) }
        let got = self.c.lock().stats.clone().filter(|s| s.0 == self.sta.span && s.1 == self.sta.back);
        if let Some(g) = got { if self.sta.last.as_ref().is_none_or(|l| !Arc::ptr_eq(l, &g)) { self.sta.last = Some(g) } }
        let cur = self.sta.last.clone().filter(|s| s.0 == self.sta.span && s.1 == self.sta.back);
        let t0 = self.sta.at.elapsed().as_secs_f32();
        self.busy |= t0 < 1.3;
        self.stats_shot(&ctx);
        let photo = self.sta.shot > 0;
        let cw = (w.width() - 72.0).min(1080.0);
        let low = if self.nav_y > w.top() + 300.0 { self.nav_y } else { w.bottom() - 150.0 } - 14.0;
        let all = Rect::from_min_max(pos2(w.center().x - cw / 2.0, w.top() + 84.0), pos2(w.center().x + cw / 2.0, low));
        let mut u = ui.new_child(UiBuilder::new().max_rect(w).id_salt("statistiche"));
        u.set_opacity(fade);
        if block { u.disable() }
        let none = Sum::default();
        let s = cur.as_ref().map_or(&none, |c| &c.2);
        self.stats_head(&mut u, Rect::from_min_size(all.min, vec2(cw, 56.0)), s, t0, fade, photo);
        if cur.is_none() { self.busy = true; return }
        let body = Rect::from_min_max(all.min + vec2(0.0, 66.0), all.max);
        self.sta.area = Rect::from_min_max(all.min - vec2(26.0, 20.0), pos2(all.right() + 26.0, body.bottom()));
        if let (Some(art), false) = (self.sta.list, photo) { return self.stats_all(&mut u, body, s, art, fade) }
        // misure: le colonne dei minuti prendono quello che avanza dalle cinque righe delle classifiche
        let two = cw > 720.0;
        let gap = 12.0;
        let (h1, hs, rh, n);
        if two {
            h1 = (body.height() * 0.42).clamp(190.0, 236.0);
            let h2 = (body.height() - h1 - gap).max(52.0 + 3.0 * 42.0);
            n = (((h2 - 58.0) / 42.0) as usize).clamp(3, 5);
            rh = ((h2 - 58.0) / n as f32).min(58.0);
            hs = 0.0;
        } else { (h1, hs, n, rh) = (200.0, 150.0, 5, 50.0) }
        let hl = 58.0 + n as f32 * rh;
        let need = if two { h1 + gap + hl } else { h1 + hs + 2.0 * hl + 3.0 * gap };
        u.set_clip_rect(Rect::from_min_max(pos2(w.left(), all.top() + 58.0), pos2(w.right(), low + 12.0)).intersect(ui.clip_rect()));
        let mut v = u.new_child(UiBuilder::new().max_rect(body.expand2(vec2(30.0, 0.0))).id_salt("statcorpo"));
        v.set_clip_rect(u.clip_rect());
        v.spacing_mut().item_spacing = Vec2::ZERO;
        let roll = need > body.height() + 1.0;
        let o = ScrollArea::vertical().id_salt(("statv", self.sta.visit)).auto_shrink(false).scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden).show(&mut v, |ui| {
            let (q, _) = ui.allocate_exact_size(vec2(body.width() + 60.0, need), Sense::hover());
            let q = Rect::from_min_size(pos2(body.left(), snap(&ctx, q.top())), vec2(cw, need));
            let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(q.min + vec2(x, y), vec2(w, h));
            let hw = (cw - gap) / 2.0;
            let x = (cw * 0.6).round();
            let (a, b, c, d) = if two { (at(0.0, 0.0, x, h1), at(x + gap, 0.0, cw - x - gap, h1), at(0.0, h1 + gap, hw, hl), at(hw + gap, h1 + gap, hw, hl)) } else { (at(0.0, 0.0, cw, h1), at(0.0, h1 + gap, cw, hs), at(0.0, h1 + hs + 2.0 * gap, cw, hl), at(0.0, h1 + hs + hl + 3.0 * gap, cw, hl)) };
            self.stats_time(ui, a, s, t0, fade);
            self.stats_star(ui, b, s, t0, fade);
            self.stats_list(ui, c, s, true, n, rh, t0, fade);
            self.stats_list(ui, d, s, false, n, rh, t0, fade);
        });
        if roll && !photo {
            let (h, off) = (w.height(), o.state.offset.y);
            let (y0, y1) = (all.top() + 58.0 - w.top(), low - w.top());
            u.set_clip_rect(w);
            u.painter().with_clip_rect(Rect::from_min_max(pos2(w.left(), w.top() + y0), w.max)).add(fx::veil(&self.fx, w, [y0 - 0.01, y0 + (off / 20.0).clamp(0.01, 1.0) * 18.0, y1 - 24.0, y1 + 10.0f32.min(h)], fade));
        }
    }
    /// Titolo, date e comandi della pagina.
    fn stats_head(&mut self, ui: &mut Ui, q: Rect, s: &Sum, t0: f32, fade: f32, photo: bool) {
        let p = ui.painter().clone();
        let (h1, h2) = self.stats_when(s.first);
        let e = out(t0 / 0.5);
        drift(going(e));
        put(&p, q.min + vec2(2.0, 8.0 * (1.0 - e)), &h1, b(28.0), wh(e), q.width() * 0.45);
        let r = put(&p, q.min + vec2(3.0, 36.0 + 8.0 * (1.0 - e)), &h2, rg(14.5), wh(0.75 * e), q.width() * 0.45);
        drift(false);
        if photo { mid(&p, pos2(q.right() - 46.0, q.top() + 18.0), "Nexsfly", b(20.0), wh(0.85), 120.0); return }
        if self.sta.span != Span::All {
            let y = r.center().y;
            // indietro solo fin dove ci sono ascolti
            let today = (stats::now() as i64 + crate::pc::zone() as i64).div_euclid(86400);
            if s.ms > 0 && stats::range(self.sta.span, self.sta.back, today).0 > s.first && self.btn(ui, "statprima", I::Back, pos2(r.right() + 20.0, y), 28.0, 16.0, "") { self.sta.back += 1; self.stats_open() }
            if self.sta.back > 0 {
                let c = pos2(r.right() + 48.0, y);
                let rs = ui.interact(Rect::from_center_size(c, Vec2::splat(28.0)), Id::new("statdopo"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                if rs.hovered() { p.circle_filled(c, 14.0, wh(0.15)); }
                chevron(&p, c, 16.0, Color32::WHITE);
                if rs.clicked() { self.sta.back -= 1; self.stats_open() }
            }
        }
        let ws: Vec<f32> = SPANS.iter().map(|x| lay(&p, lang::t(x.1), b(13.5), Color32::WHITE, 140.0).size().x + 28.0).collect();
        let sw = ws.iter().sum::<f32>() + 8.0;
        let sr = Rect::from_min_size(pos2(q.right() - sw - 96.0, q.top() + 4.0), vec2(sw, 40.0));
        self.glass(&p, sr, 20.0, e * fade, 0.05);
        let v = SPANS.iter().position(|x| x.0 == self.sta.span).unwrap_or(0);
        let (x, pw) = (self.sp("statx", ws[..v].iter().sum::<f32>(), 21.0), self.sp("statw", ws[v], 21.0));
        p.rect_filled(Rect::from_min_size(pos2(sr.left() + 4.0 + x, sr.top() + 4.0), vec2(pw, 32.0)), 16.0, wh(0.95 * e));
        let mut xs = sr.left() + 4.0;
        for (i, (sp, t)) in SPANS.iter().enumerate() {
            let r = Rect::from_min_size(pos2(xs, sr.top() + 4.0), vec2(ws[i], 32.0));
            mid(&p, r.center(), lang::t(t), b(13.5), if i == v { INK } else { wh(e) }, 140.0);
            if ui.interact(r, Id::new(("statp", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).clicked() && i != v { self.sta.span = *sp; self.sta.back = 0; self.stats_open() }
            xs += ws[i];
        }
        for (i, (id, ic, t)) in [("statpassato", I::Plus, "Aggiungi tutto il tuo passato"), ("statcond", I::Out, "Copia come immagine")].into_iter().enumerate() {
            let c = Rect::from_center_size(pos2(q.right() - 66.0 + 46.0 * i as f32, sr.center().y), Vec2::splat(40.0));
            self.glass(&p, c, 20.0, e * fade, 0.05);
            if self.btn(ui, id, ic, c.center(), 40.0, if i == 0 { 19.0 } else { 16.5 }, t) {
                if i == 0 { self.pop_toggle(Pop::Past, c) } else if s.plays + s.artists.len() as u32 > 0 { self.sta.shot = 1 }
            }
        }
    }
    /// Il passato, dai file di Spotify.
    pub fn pop_past(&mut self, ui: &mut Ui) {
        ui.label(RichText::new(lang::t("Aggiungi tutto il tuo passato")).font(b(18.0)));
        ui.label(RichText::new(lang::t("Nexsfly conta da quando la usi. Chiedi a Spotify la cronologia completa (arriva via email in qualche giorno) e carica qui il file zip.")).color(wh(0.8)));
        ui.add_space(6.0);
        let hot = self.hot();
        ui.horizontal(|ui| {
            if ui.add_sized([158.0, 40.0], Button::new(lang::t("Chiedi a Spotify"))).on_hover_cursor(CursorIcon::PointingHand).clicked() { crate::api::open_url("https://www.spotify.com/account/privacy/") }
            if ui.add_sized([158.0, 40.0], Button::new(RichText::new(lang::t("Carica il file")).font(b(14.0)).color(INK)).fill(hot)).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.pop = Pop::No;
                if let Some(f) = rfd::FileDialog::new().add_filter("Spotify", &["zip", "json"]).pick_files() {
                    let (sp, bk) = (self.sta.span, self.sta.back);
                    self.c.job(move |c| {
                        let n = stats::import(&f);
                        c.lock().say(match n { Some(n) => lang::f("Ascolti aggiunti: {}", &[&n.to_string()]), None => lang::t("In questo file non trovo la cronologia di Spotify").into() });
                        if n.is_some() { c.stats(sp, bk) }
                    });
                }
            }
        });
    }
    /// Da dove viene la classifica.
    fn stats_tag(&self, s: &Sum) -> String {
        if !s.theirs { return String::new() }
        format!("Spotify · {}", lang::t(if self.sta.span == Span::Month { "ultime 4 settimane" } else { "ultimo anno" }))
    }
    /// Classifica intera: una lastra sola, che scorre dentro.
    fn stats_all(&mut self, ui: &mut Ui, r: Rect, s: &Sum, art: bool, fade: f32) {
        let p = ui.painter().clone();
        let k = self.sp_from(("stattutti", art), 0.0, 1.0, 16.0);
        let r = r.translate(vec2(0.0, 12.0 * (1.0 - k)));
        self.glass(&p, r, 26.0, k * fade, 0.05);
        if self.btn(ui, "statindietro", I::Back, r.min + vec2(32.0, 30.0), 36.0, 19.0, "Indietro") { self.sta.list = None; self.springs.remove(&Id::new(("stattutti", art))); return }
        let t = put(&p, r.min + vec2(56.0, 17.0), lang::t(if art { "I tuoi artisti" } else { "Le tue canzoni" }), b(19.0), wh(k), r.width() * 0.5);
        put(&p, pos2(t.right() + 12.0, r.top() + 22.5), &self.stats_tag(s), rg(13.0), wh(0.66 * k), r.width() - t.width() - 90.0);
        let v = if art { &s.artists } else { &s.songs };
        let area = Rect::from_min_max(r.min + vec2(12.0, 56.0), r.max - vec2(12.0, 8.0));
        let mut u = ui.new_child(UiBuilder::new().max_rect(area).id_salt(("statt", art)));
        u.set_clip_rect(area.intersect(ui.clip_rect()));
        u.spacing_mut().item_spacing = Vec2::ZERO;
        let cols = if r.width() > 760.0 { 2 } else { 1 };
        let o = ScrollArea::vertical().id_salt(("stattv", art, self.sta.span as u8, self.sta.visit)).auto_shrink(false).show(&mut u, |ui| {
            let gp = ui.painter().clone();
            let under = gp.add(Shape::Noop);
            let mut hr = None;
            let cw = area.width() / cols as f32;
            for (ri, row) in v.chunks(cols).enumerate() {
                let (q, _) = ui.allocate_exact_size(vec2(area.width(), 58.0), Sense::hover());
                if !ui.is_rect_visible(q) { continue }
                let y = snap(ui.ctx(), q.top());
                for c in 0..row.len() {
                    let b = Rect::from_min_size(pos2(q.left() + c as f32 * cw, y), vec2(cw - 8.0, 57.0));
                    if self.stats_row(ui, b, v, ri * cols + c, art, s.theirs, 9.0) { hr = Some(b) }
                }
            }
            if let Some(g) = self.glide_shape("gstatt", hr, 0.0, 16.0, 1.0) { gp.set(under, g) }
            ui.add_space(10.0);
        });
        let (off, all) = (o.state.offset.y, o.content_size.y);
        self.soft_edges(&p, r, o.inner_rect, off, all - off > o.inner_rect.height() + 2.0, 26.0, k * fade, 0.05);
    }
    /// Minuti del periodo, confronto con quello prima e colonne.
    fn stats_time(&mut self, ui: &mut Ui, r: Rect, s: &Sum, t0: f32, fade: f32) {
        let p = ui.painter().clone();
        let e = out((t0 - 0.05) / 0.5);
        let r = r.translate(vec2(0.0, 14.0 * (1.0 - e)));
        self.glass(&p, r, 26.0, e * fade, 0.05);
        drift(going(e));
        put(&p, r.min + vec2(24.0, 18.0), lang::t("Minuti ascoltati"), rg(14.0), wh(0.78 * e), 220.0);
        let n = s.ms / 60_000;
        let k = out((t0 - 0.1) / 1.0);
        let big = put(&p, r.min + vec2(23.0, 34.0), &num((n as f32 * k).round() as u64), b(44.0), wh(e), 300.0);
        if s.before > 600_000 && self.sta.span != Span::All && !s.theirs {
            let d = ((s.ms as f64 / s.before as f64 - 1.0) * 100.0).round() as i64;
            let t = format!("{}{}%", if d >= 0 { "+" } else { "−" }, num(d.unsigned_abs().min(999)));
            let g = lay(&p, &t, b(13.5), if d >= 0 { INK } else { Color32::WHITE }, 90.0);
            let q = Rect::from_min_size(pos2(big.right() + 14.0, big.center().y - 11.0), g.size() + vec2(18.0, 8.0));
            p.rect_filled(q, q.height() / 2.0, if d >= 0 { self.hot().gamma_multiply(e) } else { wh(0.16 * e) });
            p.galley(q.center() - g.size() / 2.0, g, Color32::WHITE);
            put(&p, pos2(q.right() + 9.0, q.center().y - 8.5), lang::t("rispetto a prima"), rg(12.5), wh(0.66 * e), r.right() - q.right() - 150.0);
        }
        // il periodo era gia' cominciato quando ho iniziato a contare: lo dico
        let today = (stats::now() as i64 + crate::pc::zone() as i64).div_euclid(86400);
        if self.sta.span != Span::Week && self.sta.span != Span::All && s.ms > 0 && s.first > stats::range(self.sta.span, self.sta.back, today).0 {
            let (y, m, d) = stats::date(s.first);
            put(&p, pos2(big.right() + 12.0, big.center().y - 2.0), &lang::f("Dal {}", &[&format!("{d} {} {y}", month(m, true))]), rg(12.5), wh(0.66 * e), 160.0);
        }
        for (i, (v, t)) in [(s.n_song, "canzoni"), (s.n_art, "artisti")].into_iter().enumerate() {
            let x = r.right() - 24.0 - 84.0 * (1 - i) as f32;
            for (y, t, f, a) in [(18.0, num(v as u64), b(20.0), 1.0), (42.0, lang::t(t).to_owned(), rg(12.5), 0.7)] { let g = lay(&p, &t, f, wh(a * e), 84.0); p.galley(pos2(x - g.size().x, r.top() + y), g, Color32::WHITE); }
        }
        drift(false);
        let a = Rect::from_min_max(r.min + vec2(24.0, 104.0), r.max - vec2(24.0, 32.0));
        let max = s.bars.iter().map(|b| b.1).max().unwrap_or(0).max(1) as f32;
        let n = s.bars.len().max(1);
        let step = a.width() / n as f32;
        let bw = (step * 0.62).min(46.0);
        let hot = self.hot();
        for (i, (l, v)) in s.bars.iter().enumerate() {
            let x = a.left() + step * (i as f32 + 0.5);
            let g = out((t0 - 0.18 - i as f32 * (0.25 / n as f32)) / 0.6);
            let h = (a.height() * *v as f32 / max).max(if *v > 0 { 5.0 } else { 3.0 }) * g;
            let b0 = Rect::from_min_max(pos2(x - bw / 2.0, a.bottom() - h), pos2(x + bw / 2.0, a.bottom()));
            let rs = ui.interact(Rect::from_x_y_ranges(x - step / 2.0..=x + step / 2.0, a.top() - 8.0..=r.bottom() - 6.0), Id::new(("colonna", i)), Sense::hover());
            let hv = self.sp(("colonnah", i), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
            let c = if *v == 0 { wh(0.14 * e) } else { hot.lerp_to_gamma(Color32::WHITE, hv).gamma_multiply((0.82 + 0.18 * hv) * e) };
            p.add(epaint::RectShape::filled(b0, (bw / 2.0).min(9.0).min(h / 2.0), c).with_round_to_pixels(false));
            if hv > 0.02 && *v > 0 { mid(&p, pos2(x, b0.top() - 12.0), &lang::f("{} min", &[&num(v / 60_000)]), b(12.5), wh(hv), 90.0); }
            let t = match self.sta.span { Span::Week => crate::pc::name(0x31 + *l as u32), Span::Year => month(l + 1, true), _ => l.to_string() };
            if n <= 16 || l % 5 == 0 || *l == 1 { mid(&p, pos2(x, r.bottom() - 18.0), &t, rg(12.0), wh(0.66 * e), step.max(28.0) + 6.0); }
        }
    }
    fn stats_star(&mut self, ui: &mut Ui, r: Rect, s: &Sum, t0: f32, fade: f32) {
        let p = ui.painter().clone();
        let e = out((t0 - 0.13) / 0.5);
        let r = r.translate(vec2(0.0, 14.0 * (1.0 - e)));
        self.glass(&p, r, 26.0, e * fade, 0.05);
        let (t, d): (String, String) = match &s.star {
            Some(Star::New(n, k)) => (n.clone(), lang::f("Nuova scoperta: già {} ascolti", &[&k.to_string()])),
            Some(Star::Loop(n, k)) => (n.clone(), lang::f("In loop: {} volte in un solo giorno", &[&k.to_string()])),
            Some(Star::Fan(n, k)) => (n.clone(), lang::f("Vero fan: {}% del tuo tempo è suo", &[&k.to_string()])),
            Some(Star::Row(k)) => (lang::f("{} giorni di fila", &[&k.to_string()]), lang::t("Non hai saltato un giorno di musica").into()),
            Some(Star::Genre(n)) => (n.clone(), lang::t("Il genere che ascolti di più").into()),
            None if s.theirs => (lang::t("Classifica di Spotify").into(), lang::t("Artisti e canzoni li ordina Spotify; i minuti li conto io da quando usi Nexsfly.").into()),
            None => (lang::t("Si comincia").into(), lang::t("Ascolta qualche canzone: qui compaiono scoperte e record.").into()),
        };
        drift(going(e));
        put(&p, r.min + vec2(24.0, 18.0), lang::t("In evidenza"), rg(14.0), wh(0.78 * e), r.width() - 48.0);
        let flat = r.height() < 232.0;
        let d0 = if flat { 84.0 } else { 84.0 };
        let c = if flat { pos2(r.left() + 24.0 + d0 / 2.0, r.top() + 44.0 + (r.height() - 62.0) / 2.0) } else { r.min + vec2(24.0 + d0 / 2.0, 48.0 + d0 / 2.0) };
        let k = { let g = out((t0 - 0.25) / 0.55); d0 * (0.7 + 0.3 * g) };
        if s.star_img.is_empty() {
            p.circle_filled(c, k / 2.0, self.hot().gamma_multiply(0.9 * e));
            icon(&p, I::Star, c, k * 0.5, INK.gamma_multiply(e));
        } else {
            let im = self.im.raw(&s.star_img, k * p.ctx().pixels_per_point(), self.frame);
            center::circle(&p, c, k / 2.0, im, 0.0, e);
        }
        let (x, y, wd) = if flat { (c.x + d0 / 2.0 + 18.0, c.y - 40.0, r.width() - d0 - 66.0) } else { (r.left() + 24.0, r.top() + 144.0, r.width() - 48.0) };
        put(&p, pos2(x, y), &t, b(22.0), wh(e), wd);
        let mut j = text::LayoutJob::simple(d, rg(14.0), wh(0.8 * e), wd);
        j.wrap.max_rows = 3;
        p.galley(pos2(x, y + 30.0), p.layout_job(j), Color32::WHITE);
        drift(false);
    }
    /// Le prime posizioni; un clic sul titolo apre la classifica intera.
    #[allow(clippy::too_many_arguments)]
    fn stats_list(&mut self, ui: &mut Ui, r: Rect, s: &Sum, art: bool, n: usize, rh: f32, t0: f32, fade: f32) {
        let p = ui.painter().clone();
        let v = if art { &s.artists } else { &s.songs };
        let e = out((t0 - if art { 0.2 } else { 0.27 }) / 0.5);
        let r = r.translate(vec2(0.0, 14.0 * (1.0 - e)));
        self.glass(&p, r, 26.0, e * fade, 0.05);
        let t = put(&p, r.min + vec2(24.0, 16.0), lang::t(if art { "I tuoi artisti" } else { "Le tue canzoni" }), b(17.5), wh(e), r.width() - 150.0);
        if v.is_empty() { mid(&p, r.center() + vec2(0.0, 18.0), lang::t("Ancora niente qui"), rg(14.0), wh(0.7 * e), r.width() - 40.0); return }
        let mut end = r.right() - 20.0;
        if v.len() > n && self.sta.shot == 0 {
            let g = lay(&p, lang::t("Mostra di più"), b(13.0), Color32::WHITE, 150.0);
            let q = Rect::from_min_size(pos2(r.right() - 16.0 - g.size().x - 38.0, r.top() + 11.0), vec2(g.size().x + 38.0, 32.0));
            let rs = ui.interact(q, Id::new(("stataltro", art)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let h = self.sp(("stataltroh", art), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
            p.rect_filled(q, 16.0, wh((0.07 + 0.12 * h) * e));
            p.galley(pos2(q.left() + 14.0, q.center().y - g.size().y / 2.0), g, Color32::WHITE);
            chevron(&p, pos2(q.right() - 14.0 + 1.5 * h, q.center().y), 12.5, wh(0.8 * e));
            if rs.clicked() { self.sta.list = Some(art); self.springs.remove(&Id::new(("stattutti", art))); }
            end = q.left();
        }
        put(&p, pos2(t.right() + 10.0, r.top() + 21.0), &self.stats_tag(s), rg(12.5), wh(0.62 * e), end - t.right() - 18.0);
        let under = p.add(Shape::Noop);
        let mut hr = None;
        for i in 0..v.len().min(n) {
            let q = Rect::from_min_size(pos2(r.left() + 10.0, r.top() + 50.0 + i as f32 * rh), vec2(r.width() - 20.0, rh - 1.0));
            if self.stats_row(ui, q, v, i, art, s.theirs, t0 - 0.28 - i as f32 * 0.05) { hr = Some(q) }
        }
        if let Some(s) = self.glide_shape(if art { "gstata" } else { "gstatc" }, hr, 0.0, 15.0, 1.0) { p.set(under, s) }
    }
    /// Una posizione in classifica. Vero se ci sta sopra il mouse.
    #[allow(clippy::too_many_arguments)]
    fn stats_row(&mut self, ui: &mut Ui, q: Rect, v: &[Top], i: usize, art: bool, theirs: bool, t: f32) -> bool {
        let p = ui.painter().clone();
        let o = &v[i];
        let rs = ui.interact(q, Id::new(("stat", art, i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let h = self.sp(("stath", art, i), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
        let g = out(t / 0.45);
        let s = (q.height() - 11.0).min(46.0);
        drift(going(g) || going(h));
        let x = q.left() + 14.0 * (1.0 - g);
        mid(&p, pos2(x + 22.0, q.center().y), &(i + 1).to_string(), b(if i == 0 { 20.0 } else { 15.0 }), if i == 0 { self.hot().gamma_multiply(g) } else { wh(0.72 * g) }, 40.0);
        let ir = Rect::from_center_size(pos2(x + 44.0 + s / 2.0, q.center().y), Vec2::splat(s * (1.0 + 0.05 * h)));
        let im = self.im.get(&o.t.img, 128, self.frame);
        if art { center::circle(&p, ir.center(), ir.width() / 2.0, im, 0.0, g) } else {
            pic(&p, ir, im, g);
            if h > 0.02 { p.rect_filled(ir, ir.width() * 0.17, bl(0.45 * h)); icon(&p, I::Play, ir.center(), 16.0, wh(h)) }
        }
        let n = if theirs { String::new() } else if art { lang::f("{} min", &[&num(o.ms / 60_000)]) } else { format!("{}×", num(o.plays as u64)) };
        let gw = lay(&p, &n, rg(13.0), wh(0.75 * g), 110.0);
        let x1 = x + 44.0 + s + 13.0;
        let wd = q.right() - 14.0 - gw.size().x - 12.0 - x1;
        if art { put(&p, pos2(x1, q.center().y - 10.0), &o.t.first, b(15.0), wh(g), wd); } else {
            put(&p, pos2(x1, q.center().y - 18.5), &o.t.title, b(14.5), wh(g), wd);
            put(&p, pos2(x1, q.center().y + 1.0), &o.t.artist, rg(12.8), wh(0.72 * g), wd);
        }
        p.galley(pos2(q.right() - 14.0 - gw.size().x, q.center().y - gw.size().y / 2.0), gw, Color32::WHITE);
        drift(false);
        if rs.clicked() {
            if art { self.q.clear(); self.pan_at = Instant::now(); self.c.open_artist(o.t.first.clone(), o.t.aid.clone()) } else { self.c.play_songs(v[i..].iter().map(|t| t.t.clone()).collect()) }
        }
        if rs.secondary_clicked() && !art { let at = ui.input(|i| i.pointer.interact_pos()).unwrap_or(q.center()); self.menu_open(&o.t, at) }
        rs.hovered()
    }
    /// Condividi: un fotogramma senza pulsanti, ritagliato, copiato e salvato tra le immagini.
    fn stats_shot(&mut self, ctx: &Context) {
        if self.sta.shot == 0 { return }
        self.busy = true;
        self.sta.shot += 1;
        if self.sta.shot == 5 { ctx.send_viewport_cmd(ViewportCommand::Screenshot(UserData::default())) }
        let img = ctx.input(|i| i.events.iter().find_map(|e| if let Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None }));
        if let Some(i) = img {
            self.sta.shot = 0;
            let k = ctx.pixels_per_point();
            let a = self.sta.area.intersect(ctx.content_rect());
            let i = i.region(&a, Some(k));
            ctx.copy_image(i.clone());
            self.c.job(move |c| {
                let d = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(std::path::PathBuf::from).unwrap_or_default();
                let d = [d.join("OneDrive/Pictures"), d.join("Pictures")].into_iter().find(|d| d.exists()).unwrap_or(d).join("Nexsfly");
                let _ = std::fs::create_dir_all(&d);
                let b: Vec<u8> = i.pixels.iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
                let ok = image::RgbImage::from_raw(i.size[0] as u32, i.size[1] as u32, b).is_some_and(|m| m.save(d.join(format!("Statistiche {}.png", stats::now()))).is_ok());
                c.lock().say(if ok { "Immagine copiata e salvata in Immagini: incollala dove vuoi" } else { "Immagine copiata: incollala dove vuoi" });
            });
        } else if self.sta.shot > 60 { self.sta.shot = 0 }
    }
}
