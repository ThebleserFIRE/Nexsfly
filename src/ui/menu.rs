//! Menu col tasto destro su un brano: coda, preferiti, playlist, artista, album, copia, timer.
use super::*;
#[derive(Clone)]
pub struct Menu {
    pub t: Track,
    /// posto nella coda, se il menu e' stato aperto da li'
    pub qi: usize,
    at: Pos2,
    sub: Sub,
    since: Instant,
    box_: Rect,
    name: String,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sub { No, Sleep, Lists, Artist, Copy }
const W: f32 = 322.0;
const RH: f32 = 36.0;

impl App {
    pub fn menu_open(&mut self, t: &Track, at: Pos2) {
        if t.title.is_empty() { return }
        self.springs.insert(Id::new("menu"), Sp(0.0, 0.0));
        self.menu = Some(Menu { t: t.clone(), qi: 0, at, sub: Sub::No, since: Instant::now(), box_: Rect::NOTHING, name: String::new() });
        self.c.check_saved(t);
    }
    pub fn menu_lists(&mut self, t: &Track, at: Pos2) {
        self.menu_open(t, at);
        if let Some(m) = &mut self.menu { m.sub = Sub::Lists }
    }
    pub fn menu_ui(&mut self, ui: &mut Ui, w: Rect) {
        let Some(mut m) = self.menu.clone() else { return };
        let k = self.sp("menu", 1.0, 42.0);
        let (saved, sleep, pls) = { let s = self.c.lock(); (s.saved.get(&m.t.id).copied(), s.sleep, s.pls.clone()) };
        let id = m.t.id.starts_with("spotify:track:") || self.c.is_demo();
        let arts: Vec<String> = m.t.artist.split(", ").filter(|a| !a.is_empty()).map(Into::into).collect();
        // stesso ordine del menu di Spotify. (azione, icona, testo, attivo, sottomenu, riga sopra)
        let like = saved == Some(true);
        let mut rows: Vec<(u8, I, &str, bool, Sub, bool)> = vec![
            (4, I::ListAdd, "Aggiungi a una playlist", id, Sub::Lists, false),
            (3, if like { I::HeartOn } else { I::Heart }, if like { "Togli dai Brani che ti piacciono" } else { "Salva nei Brani che ti piacciono" }, id, Sub::No, false),
            (1, I::Queue, "Aggiungi alla coda", id, Sub::No, false),
            (0, I::NextUp, "Riproduci come prossimo", id, Sub::No, false),
            (2, I::Clock, if sleep.is_some() { "Timer di spegnimento attivo" } else { "Timer di spegnimento" }, true, Sub::Sleep, false),
            (5, I::Radio, "Vai alla radio del brano", id, Sub::No, true),
            (6, I::User, "Vai all'artista", !arts.is_empty(), if arts.len() > 1 { Sub::Artist } else { Sub::No }, false),
            (7, I::Cd, "Vai all'album", !m.t.alid.is_empty(), Sub::No, false),
            (8, I::Copy, "Copia link", id, Sub::No, true),
            (9, I::Copy, "Copia dettagli", true, Sub::Copy, false),
            (10, I::Out, "Apri in Spotify", id, Sub::No, false),
        ];
        if m.qi > 0 { rows.insert(4, (11, I::X, "Togli dalla coda", true, Sub::No, false)) }
        let h = rows.len() as f32 * RH + 2.0 * 9.0 + 16.0;
        let x = m.at.x.min(w.right() - W - 10.0).max(w.left() + 10.0);
        let up = m.at.y + h > w.bottom() - 10.0;
        let y = if up { (m.at.y - h).max(w.top() + 10.0).min(w.bottom() - h - 10.0) } else { m.at.y };
        let full = Rect::from_min_size(pos2(x, y), vec2(W, h));
        let o = pos2(m.at.x.clamp(full.left(), full.right()), m.at.y.clamp(full.top(), full.bottom()));
        let z = 0.92 + 0.08 * k;
        let r = Rect::from_min_max(o + (full.min - o) * z, o + (full.max - o) * z);
        ui.interact(w, Id::new("menusotto"), Sense::click_and_drag());
        ui.interact(full, Id::new("menubg"), Sense::click());
        let p = ui.painter().clone();
        self.glass(&p, r, 20.0, k, 0.62);
        let under = p.add(Shape::Noop); // qui sotto alle scritte va l'evidenziazione
        let mut close = false;
        let mut hr = None;
        let mut yy = full.top() + 8.0;
        let mut subat = full.top();
        ui.scope(|ui| {
            ui.set_opacity(k * k);
            let p = ui.painter().clone();
            for (act, ic, t, on, sub, line) in &rows {
                if *line {
                    p.hline(full.x_range().shrink(16.0), yy + 4.0, Stroke::new(1.0_f32, wh(0.14)));
                    yy += 9.0;
                }
                let q = Rect::from_min_size(pos2(full.left() + 8.0, yy), vec2(W - 16.0, RH));
                let rs = ui.interact(q, Id::new(("menur", act)), if *on { Sense::click() } else { Sense::hover() });
                if rs.hovered() && *on {
                    hr = Some(q);
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    if m.since.elapsed().as_millis() > 40 && (*sub != Sub::No || m.sub != Sub::Lists) { m.sub = *sub }
                }
                if *sub != Sub::No && m.sub == *sub { hr = hr.or(Some(q)); subat = yy }
                let c = wh(if *on { 1.0 } else { 0.38 });
                icon(&p, *ic, pos2(q.left() + 20.0, q.center().y), 18.0, if *ic == I::HeartOn { self.hot() } else { c });
                put(&p, pos2(q.left() + 42.0, q.center().y - 9.5), lang::t(t), rg(14.5), c, W - 84.0);
                if *sub != Sub::No { let c0 = pos2(q.right() - 14.0, q.center().y); p.add(Shape::line(vec![c0 + vec2(-2.5, -4.5), c0 + vec2(2.0, 0.0), c0 + vec2(-2.5, 4.5)], Stroke::new(1.7_f32, wh(0.7)))); }
                if rs.clicked() && *on {
                    match act {
                        0 => self.c.play_next(&m.t),
                        1 => self.c.enqueue(m.t.clone(), None),
                        3 => self.c.save_track(&m.t, saved != Some(true)),
                        5 => self.c.radio(&m.t),
                        6 if arts.len() < 2 => self.artist(&m.t, &arts[0]),
                        7 => self.open_list(Pl { id: m.t.alid.clone(), uri: format!("spotify:album:{}", m.t.alid), name: m.t.album.clone(), sub: m.t.artist.clone(), img: m.t.img.clone(), th: m.t.th.clone(), ..Default::default() }),
                        8 => { ui.ctx().copy_text(format!("https://open.spotify.com/track/{}", m.t.id.rsplit(':').next().unwrap_or(""))); self.c.lock().say(lang::t("Link copiato")) }
                        10 => crate::api::open_url(&m.t.id),
                        11 => { let k = { let s = self.c.lock(); if s.queue.get(m.qi).is_some_and(|t| t.id == m.t.id) { Some(m.qi) } else { s.queue.iter().position(|t| t.id == m.t.id) } }; if let Some(k) = k { self.c.queue_move(k, None) } }
                        _ => {}
                    }
                    close |= *sub == Sub::No;
                }
                yy += RH;
            }
        });
        let a = k;
        if let Some(s) = self.glide_shape("gmenu", hr, 0.0, 12.0, a) { p.set(under, s) }
        // secondo livello, accanto alla riga
        let mut keep = full;
        if m.sub != Sub::No {
            let kind = m.sub;
            let sk = self.sp_from(("menusub", kind as u8), 0.0, 1.0, 42.0);
            let (sw, n) = match kind { Sub::Sleep => (214.0, 7.0 + sleep.is_some() as u8 as f32), Sub::Artist => (230.0, arts.len().min(9) as f32), Sub::Copy => (244.0, 3.0), _ => (290.0, 10.4) };
            let sh = n * RH + 16.0;
            let sx = if full.right() + sw + 6.0 < w.right() { full.right() + 5.0 } else { (full.left() - sw - 5.0).max(w.left() + 10.0) };
            let s = Rect::from_min_size(pos2(sx, (subat - 8.0).min(w.bottom() - sh - 10.0).max(w.top() + 10.0)), vec2(sw, sh));
            keep = keep.union(s);
            ui.interact(s, Id::new("menusubbg"), Sense::click());
            self.glass(&p, s, 20.0, sk * k, 0.62);
            let under = p.add(Shape::Noop);
            let mut u = ui.new_child(UiBuilder::new().max_rect(s.shrink(8.0)).id_salt(("menusub", kind as u8)));
            u.set_opacity(sk * sk * k);
            u.spacing_mut().item_spacing = Vec2::ZERO;
            let mut hs = None;
            let mut row = |ui: &mut Ui, me: &mut Self, t: &str, on: bool, img: Option<&str>| -> bool {
                let (q, rs) = ui.allocate_exact_size(vec2(sw - 16.0, RH), Sense::click());
                if !ui.is_rect_visible(q) { return false }
                if rs.hovered() { hs = Some((q, ui.clip_rect())); ui.ctx().set_cursor_icon(CursorIcon::PointingHand) }
                let p = ui.painter().clone();
                let mut x = q.left() + 13.0;
                if let Some(u) = img { let im = me.im.get(u, 64, me.frame); pic(&p, Rect::from_center_size(pos2(x + 13.0, q.center().y), Vec2::splat(27.0)), im, 1.0); x += 38.0 }
                put(&p, pos2(x, q.center().y - 9.5), t, if on { b(14.5) } else { rg(14.5) }, if on { me.hot() } else { Color32::WHITE }, q.right() - x - 8.0);
                rs.clicked()
            };
            match kind {
                Sub::Sleep => {
                    for (mi, t) in [(5, "5 minuti"), (15, "15 minuti"), (30, "30 minuti"), (45, "45 minuti"), (60, "1 ora"), (120, "2 ore"), (0, "A fine brano")] {
                        if row(&mut u, self, lang::t(t), false, None) { self.c.sleep(Some(mi)); close = true }
                    }
                    if let Some(s) = sleep {
                        let left = s.map_or(String::new(), |s| format!(" ({} min)", s.saturating_duration_since(Instant::now()).as_secs() / 60 + 1));
                        if row(&mut u, self, &format!("{}{left}", lang::t("Spegni il timer")), true, None) { self.c.sleep(None); close = true }
                    }
                }
                Sub::Artist => for a in arts.iter().take(9) { if row(&mut u, self, a, false, None) { self.artist(&m.t, a); close = true } },
                Sub::Copy => for (t, v) in [("Titolo del brano", m.t.title.clone()), ("Artista", m.t.artist.clone()), ("Artista e titolo", format!("{} - {}", m.t.artist, m.t.title))] {
                    if row(&mut u, self, lang::t(t), false, None) { u.ctx().copy_text(v); self.c.lock().say(lang::t("Copiato")); close = true }
                },
                _ => {
                    let te = u.add(TextEdit::singleline(&mut m.name).hint_text(lang::t("Cerca o crea una playlist")).desired_width(f32::INFINITY).margin(Margin::symmetric(13, 9)).char_limit(80));
                    if m.since.elapsed().as_millis() < 60 { te.request_focus() }
                    u.add_space(6.0);
                    let q = m.name.trim().to_lowercase();
                    ScrollArea::vertical().id_salt("menulists").auto_shrink(false).show(&mut u, |ui| {
                        if !q.is_empty() && row(ui, self, &lang::f("Crea \"{}\"", &[m.name.trim()]), true, None) { self.c.new_list(m.name.trim().to_owned(), m.t.clone()); close = true }
                        for l in pls.iter().filter(|l| l.own && l.name.to_lowercase().contains(&q)) {
                            if row(ui, self, &l.name, false, Some(&l.th)) { self.c.add_to(l.clone(), m.t.clone()); close = true }
                        }
                    });
                }
            }
            let mut c = p.clone();
            // dentro la sua zona: nell'elenco che scorre non esce sopra la casella
            if let Some(h) = hs { self.menu_clip = h.1 }
            c.set_clip_rect(s.shrink(4.0).intersect(self.menu_clip));
            if let Some(s) = self.glide_shape("gmenus", hs.map(|h| h.0), 0.0, 12.0, sk * k) { c.set(under, s) }
        }
        let out = ui.input(|i| i.pointer.any_pressed()) && m.since.elapsed().as_millis() > 120 && ui.input(|i| i.pointer.interact_pos()).is_some_and(|q| !keep.expand(4.0).contains(q));
        m.box_ = keep;
        if close || out || ui.input(|i| i.key_pressed(Key::Escape)) { self.menu = None; self.springs.retain(|_, _| true) } else { self.menu = Some(m) }
    }
    fn artist(&mut self, t: &Track, name: &str) {
        self.q.clear();
        self.pan_at = Instant::now();
        self.c.open_artist(name.to_owned(), if *name == *t.first { t.aid.clone() } else { String::new() });
    }
}
