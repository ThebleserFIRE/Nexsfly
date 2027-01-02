//! Ricerca e contenuto delle playlist, su una lastra di vetro.
use super::*;

impl App {
    pub fn panel_ui(&mut self, ui: &mut Ui, m: Rect) {
        let cur = self.c.lock().panel.clone();
        let recent = cur.is_none() && self.q_focus && self.q.trim().is_empty() && !self.cfg.recent.is_empty();
        let on = cur.is_some() || recent;
        let k = self.sp("pannello", if on { 1.0 } else { 0.0 }, if on { 18.0 } else { 30.0 });
        if let Some(c) = cur { self.last_pan = Some(c) } else if recent { self.last_pan = None }
        if k < 0.01 { self.last_pan = None; return }
        let w = (m.width() - 36.0).min(860.0);
        let h = if self.last_pan.is_none() { 74.0 + self.cfg.recent.len().min(8) as f32 * 44.0 } else { m.height() - 84.0 - 104.0 };
        let r0 = Rect::from_min_size(pos2(m.center().x - w / 2.0, m.top() + 78.0), vec2(w, h.min(m.height() - 188.0)));
        let z = 0.96 + 0.04 * k;
        let o = pos2(r0.center().x, r0.top());
        let r = Rect::from_min_max(o + (r0.min - o) * z, o + (r0.max - o) * z);
        let p = ui.painter().clone();
        ui.interact(r, Id::new("pannellobg"), Sense::click());
        self.glass(&p, r, 30.0, k, 0.16);
        self.pan_rect = r;
        let mut ch = ui.new_child(UiBuilder::new().max_rect(r.shrink2(vec2(14.0, 12.0))).id_salt("pannello"));
        ch.set_opacity(k * k);
        ch.set_clip_rect(r.shrink(3.0).intersect(ui.clip_rect()));
        if !on { ch.disable() }
        ch.spacing_mut().item_spacing = vec2(8.0, 0.0);
        match self.last_pan.take() {
            Some(pn) => { self.results(&mut ch, &pn, k); self.last_pan = Some(pn) }
            None => self.recents(&mut ch),
        }
    }
    fn recents(&mut self, ui: &mut Ui) {
        ui.add_space(6.0);
        ui.label(RichText::new(lang::t("Cercati di recente")).font(b(16.0)));
        ui.add_space(8.0);
        let (mut go, mut hr, mut del) = (None, None, None);
        let p = ui.painter().clone();
        let under = p.add(Shape::Noop);
        for (i, t) in self.cfg.recent.clone().iter().take(8).enumerate() {
            let (q, rs) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
            let q = q.translate(vec2(0.0, snap(ui.ctx(), q.top()) - q.top()));
            let xc = pos2(q.right() - 26.0, q.center().y);
            let xr = ui.interact(Rect::from_center_size(xc, Vec2::splat(36.0)), rs.id.with('x'), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            if rs.hovered() || xr.hovered() { hr = Some(q) }
            let h = self.sp(("rec", i), if rs.hovered() || xr.hovered() { 1.0 } else { 0.0 }, SNAP);
            icon(&p, I::Search, pos2(q.left() + 24.0, q.center().y), 15.0, wh(0.6));
            drift(going(h));
            put(&p, pos2(q.left() + 46.0 + 4.0 * h, q.center().y - 10.0), t, rg(15.0), Color32::WHITE, q.width() - 90.0);
            drift(false);
            let xh = self.sp(("recx", i), if xr.hovered() { 1.0 } else { 0.0 }, SNAP);
            if xh > 0.01 { p.circle_filled(xc, 15.0 * (0.8 + 0.2 * xh), wh(0.16 * xh)); }
            icon(&p, I::X, xc, 14.0, wh(0.5 + 0.3 * h + 0.2 * xh));
            // al primo tocco: un attimo dopo il campo perde il fuoco e l'elenco si chiude
            let hit = ui.input(|i| if i.pointer.primary_pressed() { i.pointer.interact_pos() } else { None });
            let _ = rs.on_hover_cursor(CursorIcon::PointingHand);
            if hit.is_some_and(|m| xr.rect.contains(m)) { del = Some(i) } else if hit.is_some_and(|m| q.contains(m)) { go = Some(t.clone()) }
        }
        if let Some(s) = self.glide_shape("grec", hr, 0.0, 14.0, 1.0) { p.set(under, s) }
        // togli una ricerca: il campo resta aperto
        if let Some(i) = del { self.cfg.recent.remove(i); self.find = true }
        if let Some(t) = go { self.q = t; self.q_at = Some(Instant::now()); self.pan_at = Instant::now() }
    }
    fn remember(&mut self) {
        let q = self.q.trim().to_owned();
        if q.len() > 1 {
            self.cfg.recent.retain(|r| *r != q);
            self.cfg.recent.insert(0, q);
            self.cfg.recent.truncate(8);
        }
    }
    fn results(&mut self, ui: &mut Ui, pn: &Panel, op: f32) {
        let hot = self.hot();
        let now = self.c.lock().tr.title.clone();
        let t0 = self.pan_at.elapsed().as_secs_f32();
        self.busy |= t0 < 0.9;
        let wd = ui.available_width() - 8.0;
        if pn.head.is_none() {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                let mut f = self.filter;
                chips(ui, &mut f, &[(0, "Tutto"), (1, "Brani"), (2, "Album"), (3, "Playlist")]);
                self.filter = f;
            });
            ui.add_space(8.0);
        }
        let mut gl: Option<Rect> = None;
        let mut off0 = 0.0;
        let gp = ui.painter().clone();
        let o = ScrollArea::vertical().id_salt((&pn.query, pn.head.as_ref().map(|h| &h.name), self.filter)).auto_shrink(false).show(ui, |ui| {
            let p = ui.painter().clone();
            // l'evidenziatore sta qui: sotto alle copertine e dentro la zona che scorre
            let under = p.add(Shape::Noop);
            off0 = ui.clip_rect().top() - ui.max_rect().top();
            let px = ui.ctx().clone();
            let on_px = |r: Rect| r.translate(vec2(0.0, snap(&px, r.top()) - r.top()));
            if let Some(h) = &pn.head {
                let (q, _) = ui.allocate_exact_size(vec2(wd, 168.0), Sense::hover());
                let e = out(t0 / 0.45);
                let im = self.im.get(&h.img, 320, self.frame);
                let ir = Rect::from_min_size(q.min + vec2(8.0, 6.0), Vec2::splat(144.0)).scale_from_center(0.9 + 0.1 * e);
                shadow(&p, ir, 12.0, 34, 10, 0.4 * op);
                pic(&p, ir, im, e);
                let x = q.left() + 172.0;
                let dx = 16.0 * (1.0 - e);
                put(&p, pos2(x + dx, q.top() + 22.0), &h.name, b(34.0), wh(e), wd - 184.0);
                put(&p, pos2(x + dx, q.top() + 66.0), &if pn.total > 0 { lang::f("{} · {} brani", &[lang::t(&h.sub), &pn.total.to_string()]) } else { lang::t(&h.sub).to_owned() }, rg(14.0), wh(0.76 * e), wd - 184.0);
                let br = Rect::from_min_size(pos2(x + dx, q.top() + 98.0), vec2(128.0, 42.0));
                let rs = ui.interact(br, Id::new("riproduci"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let s = self.sp("ripk", if rs.is_pointer_button_down_on() { 0.95 } else if rs.hovered() { 1.03 } else { 1.0 }, 28.0);
                p.rect_filled(br.scale_from_center(s), 21.0, hot);
                let st = self.c.lock().src_state(h.src());
                icon(&p, if st == 2 || st == 1 { I::Pause } else { I::Play }, pos2(br.left() + 26.0, br.center().y), 15.0, INK);
                mid(&p, br.center() + vec2(10.0, 0.0), lang::t(if st == 2 || st == 1 { "Pausa" } else { "Riproduci" }), b(15.0), INK, 96.0);
                if rs.clicked() { match st { 0 => self.c.play_panel(0), 1 => {} s => self.c.cmd(Cmd::Play(s == 3)) } }
                if h.uri.is_empty() || h.uri.contains(":playlist:") {
                    let on = self.cfg.pst.contains_key(h.src());
                    let t = lang::t("Stile");
                    let tw = lay(&p, t, b(14.5), Color32::WHITE, 120.0).size().x;
                    // dove non c'e' posto resta solo l'icona
                    let tight = br.right() + 10.0 + tw + 62.0 > q.right();
                    let q = Rect::from_min_size(pos2(br.right() + 10.0, br.top()), vec2(if tight { 42.0 } else { tw + 62.0 }, 42.0));
                    let rs = ui.interact(q, Id::new("stilepl"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                    let k = self.sp("stileplh", if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
                    p.rect_filled(q, 21.0, wh((0.13 + 0.08 * k) * e));
                    icon(&p, I::Tune, pos2(q.left() + if tight { 21.0 } else { 25.0 }, q.center().y), 16.0, if on { hot } else { wh(e) });
                    if !tight { mid(&p, q.center() + vec2(13.0, 0.0), t, b(14.5), if on { hot } else { wh(e) }, 120.0); }
                    if rs.on_hover_text(lang::t("Scegli come si vede l'app con questa playlist")).clicked() { self.look_of = (h.src().to_owned(), h.name.clone()); self.pop_toggle(Pop::Look, q) }
                }
            }
            if self.filter <= 1 || pn.head.is_some() {
                for (i, t) in pn.tracks.iter().enumerate() {
                    if self.filter == 0 && pn.head.is_none() && !pn.cards.is_empty() && i >= 6 { break }
                    let (q, rs) = ui.allocate_exact_size(vec2(wd, 60.0), Sense::click());
                    if !ui.is_rect_visible(q) { continue }
                    let q = on_px(q);
                    // le prime righe arrivano una dopo l'altra
                    let e = out((t0 - (i.min(9) as f32) * 0.035) / 0.34);
                    let plus = Rect::from_center_size(pos2(q.right() - 28.0, q.center().y), Vec2::splat(38.0));
                    let pl = ui.interact(plus, rs.id.with('+'), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                    let hv = rs.hovered() || pl.hovered();
                    if hv { gl = Some(q.shrink2(vec2(0.0, 1.0))) }
                    let h = self.sp(("ris", i), if hv { 1.0 } else { 0.0 }, SNAP);
                    let ps = self.sp(("risp", i), if rs.is_pointer_button_down_on() { 1.0 } else { 0.0 }, 30.0);
                    let on = t.title == now;
                    let c = if on { hot } else { Color32::WHITE };
                    let y = q.center().y + 14.0 * (1.0 - e);
                    let x = q.left() + 10.0 + 4.0 * h;
                    drift(going(h) || going(e));
                    let ir = Rect::from_center_size(pos2(x + 24.0, y), Vec2::splat(46.0 * (1.0 + 0.05 * h - 0.05 * ps)));
                    let im = self.im.get(if t.th.is_empty() { &t.img } else { &t.th }, 96, self.frame);
                    pic(&p, ir, im, e);
                    if h > 0.02 || on {
                        p.rect_filled(ir, ir.width() * 0.17, bl(0.45 * h.max(on as u8 as f32) * e));
                        if on && h < 0.5 { let tm = ui.input(|i| i.time); self.eq(&p, Rect::from_center_size(ir.center(), vec2(15.0, 14.0)), tm, self.c.lock().playing, e) } else { icon(&p, I::Play, ir.center(), 16.0, wh(h * e)) }
                    }
                    let c2 = x + 60.0;
                    let alb = if wd > 560.0 { (wd - 210.0) * 0.38 } else { 0.0 };
                    let w1 = wd - 176.0 - alb;
                    put(&p, pos2(c2, y - 20.0), &t.title, b(15.0), c.gamma_multiply(e), w1);
                    put(&p, pos2(c2, y + 2.0), &t.artist, rg(13.0), wh(0.72 * e), w1);
                    if alb > 0.0 { put(&p, pos2(c2 + w1 + 12.0, y - 9.0), &t.album, rg(13.0), wh(0.62 * e), alb - 14.0); }
                    let g = lay(&p, &time(t.dur as f64), rg(13.0), wh(0.68 * e), 50.0);
                    p.galley(pos2(q.right() - 58.0 - g.size().x, y - 9.0), g, Color32::WHITE);
                    drift(false);
                    let ph = self.sp(("risq", i), if pl.hovered() { 1.0 } else { 0.0 }, SNAP);
                    if ph > 0.01 { p.circle_filled(plus.center(), 17.0 * (0.8 + 0.2 * ph), wh(0.95 * ph)); }
                    icon(&p, I::Plus, pos2(plus.center().x, y), 17.0 + 2.0 * ph, if ph > 0.5 { INK } else { wh((0.55 + 0.45 * h) * e) });
                    if rs.secondary_clicked() || pl.secondary_clicked() { let at = ui.input(|i| i.pointer.interact_pos()).unwrap_or(q.center()); self.menu_open(t, at) }
                    if pl.on_hover_text(lang::t("Aggiungi alla coda")).clicked() { self.c.enqueue(t.clone(), None) } else if rs.on_hover_cursor(CursorIcon::PointingHand).clicked() { if pn.head.is_none() { self.remember(); } self.c.play_from(i); self.q.clear() }
                }
            }
            if (pn.head.is_some() && !pn.cards.is_empty()) || (pn.head.is_none() && self.filter != 1) {
                let hd = pn.head.is_some();
                let cs: Vec<&Pl> = pn.cards.iter().filter(|c| match if hd { 0 } else { self.filter } { 2 => c.uri.contains(":album:"), 3 => c.uri.contains(":playlist:"), _ => true }).collect();
                if !cs.is_empty() {
                    if self.filter == 0 || hd { ui.add_space(16.0); ui.label(RichText::new(if hd { "Album e singoli" } else { "Album e playlist" }).font(b(18.0))); ui.add_space(8.0); }
                    let n = ((wd / 158.0) as usize).max(2);
                    let cw = wd / n as f32;
                    for (ri, row) in cs.chunks(n).enumerate() {
                        let (q, _) = ui.allocate_exact_size(vec2(wd, cw + 44.0), Sense::hover());
                        if !ui.is_rect_visible(q) { continue }
                        let q = on_px(q);
                        for (i, c) in row.iter().enumerate() {
                            let e = out((t0 - 0.08 - ((ri * n + i).min(10) as f32) * 0.035) / 0.36);
                            let r = Rect::from_min_size(q.min + vec2(i as f32 * cw, 12.0 * (1.0 - e)), vec2(cw - 6.0, cw + 38.0));
                            let rs = ui.interact(r, Id::new(("scheda", &c.uri)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                            if rs.hovered() { gl = Some(r) }
                            let h = self.sp(("sch", ri, i), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
                            let im = self.im.get(&c.img, 240, self.frame);
                            pic(&p, Rect::from_min_size(r.min + vec2(8.0, 8.0), Vec2::splat(cw - 22.0)).scale_from_center(1.0 + 0.025 * h), im, e);
                            drift(going(e));
                            put(&p, r.min + vec2(9.0, cw - 8.0), &c.name, b(13.5), wh(e), cw - 24.0);
                            put(&p, r.min + vec2(9.0, cw + 11.0), &c.sub, rg(12.5), wh(0.7 * e), cw - 24.0);
                            drift(false);
                            if rs.clicked() {
                                self.remember();
                                self.open_list((*c).clone())
                            }
                        }
                    }
                }
            }
            // se qualcosa da mostrare c'e' gia', l'attesa non interrompe
            let full = pn.head.is_none() && pn.cards.iter().any(|c| match self.filter { 0 => true, 2 => c.uri.contains(":album:"), 3 => c.uri.contains(":playlist:"), _ => false });
            let soon = pn.again.is_some_and(|t| t.saturating_duration_since(Instant::now()).as_secs() <= 12 && pn.msg == "Carico…");
            if pn.again.is_some() { ui.ctx().request_repaint_after(Duration::from_millis(500)) }
            if (pn.busy || !pn.msg.is_empty()) && !full {
                ui.add_space(30.0);
                if (pn.busy || soon) && pn.tracks.is_empty() {
                    // sagoma delle righe mentre carica
                    let t = ui.input(|i| i.time) as f32;
                    self.busy = true;
                    for i in 0..7 {
                        let (q, _) = ui.allocate_exact_size(vec2(wd, 60.0), Sense::hover());
                        let a = 0.06 + 0.05 * ((t * 3.2 - i as f32 * 0.45).sin() * 0.5 + 0.5);
                        p.rect_filled(Rect::from_min_size(q.min + vec2(11.0, 7.0), Vec2::splat(46.0)), 5.0, wh(a));
                        p.rect_filled(Rect::from_min_size(q.min + vec2(70.0, 13.0), vec2(wd * (0.3 + 0.07 * ((i * 5 % 4) as f32)), 13.0)), 6.0, wh(a));
                        p.rect_filled(Rect::from_min_size(q.min + vec2(70.0, 34.0), vec2(wd * 0.2, 10.0)), 5.0, wh(a * 0.8));
                    }
                } else { ui.vertical_centered(|ui| ui.label(if pn.busy { lang::t("Carico…").to_owned() } else if let Some(t) = pn.again { lang::f(&pn.msg, &[&left(t)]) } else { lang::t(&pn.msg).to_owned() })); }
                ui.add_space(20.0);
            } else if pn.off < pn.total && (pn.head.is_some() || self.filter == 1) {
                let (q, _) = ui.allocate_exact_size(vec2(wd, 30.0), Sense::hover());
                if ui.is_rect_visible(q) { self.c.more() }
            }
            ui.add_space(8.0);
            if let Some(s) = self.glide_shape("gris", gl, off0, 15.0, 1.0) { p.set(under, s) }
        });
        let (off, all, area) = (o.state.offset.y, o.content_size.y, o.inner_rect);
        self.soft_edges(&gp, self.pan_rect, area, off, all - off > area.height() + 2.0, 30.0, op, 0.16);
    }
}
/// Quanto manca, in breve.
fn left(t: Instant) -> String {
    let s = t.saturating_duration_since(Instant::now()).as_secs() + 1;
    if s < 60 { format!("{s} s") } else if s < 5400 { format!("{} min", s.div_ceil(60)) } else { format!("{} h", s.div_ceil(3600)) }
}
