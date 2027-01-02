//! Barra di ricerca, lettore in basso e menu a comparsa.
use super::*;

impl App {
    pub fn volume(&mut self, ui: &Ui, r: Rect, vol: f32) {
        let (m, _, over) = self.track(ui, "vol", r, vol / 100.0, Color32::WHITE);
        if let Some(m) = m {
            let v = (m * 100.0).round();
            if v != vol { self.c.cmd(Cmd::Vol(v as u8)) }
        } else if over {
            self.wheel_vol(ui.ctx(), vol);
        }
    }
    pub fn wheel_vol(&self, ctx: &Context, vol: f32) {
        let d = ctx.input(|i| i.raw_scroll_delta.y);
        if d != 0.0 { self.c.cmd(Cmd::Vol((vol + d.signum() * 4.0).clamp(0.0, 100.0) as u8)) }
    }
    pub fn seek(&mut self, ui: &Ui, r: Rect, pos: f64, dur: u64, c: Color32) {
        let v = if dur > 0 { (pos / dur as f64) as f32 } else { 0.0 };
        if let (Some(m), true, _) = self.track(ui, "seek", r, v, c) {
            if dur > 0 { self.c.cmd(Cmd::Seek((m as f64 * dur as f64) as u64)) }
        }
    }
    pub fn pop_toggle(&mut self, k: Pop, from: Rect) {
        self.pop = if self.pop == k { Pop::No } else { k };
        self.pop_from = from;
        self.open = false;
        if self.pop != Pop::No { self.springs.insert(Id::new("pop"), Sp(0.0, 0.0)); }
    }

    pub fn top(&mut self, ui: &mut Ui, w: Rect, m: Rect, op: f32) {
        let p = ui.painter().clone();
        let (dj, jam) = { let s = self.c.lock(); (s.dj.is_some() || s.dj_busy || s.alex > 0, s.jam.is_some() || s.room.is_some()) };
        let room = m.width() - 40.0;
        let want = (room - 200.0).clamp(150.0, 380.0) + 184.0;
        let row = Rect::from_center_size(pos2(m.center().x, m.top() + 39.0), vec2(want, 46.0));
        let tight = want + self.cfg.els[E::Top as usize].w * w.width() < 480.0;
        // il campo si allunga quando ci scrivi
        let f = self.sp("cerca", if self.q_focus { 1.0 } else { 0.0 }, 17.0);
        let bw = mixf(row.width() - 184.0, (row.width() - 54.0).max((room - 54.0).clamp(150.0, 620.0)), f);
        let side = 1.0 - f;
        let tot = 46.0 + 8.0 + bw + (8.0 + 52.0 + 8.0 + 62.0) * side;
        let x = row.center().x - tot / 2.0;
        let y = row.center().y;
        let r = self.place(E::Home, Rect::from_center_size(pos2(x + 23.0, y), Vec2::splat(46.0)), w);
        if !self.gone(E::Home) {
            self.glass(&p, r, 23.0, op, 0.0);
            if self.btn(ui, "home", I::Home, r.center(), 46.0, 21.0, "Home") {
                let mut st = self.c.lock();
                if st.panel.take().is_none() { self.home ^= true }
                drop(st);
                self.q.clear();
            }
        }
        // DJ e Jam stanno dopo il campo; se li hai spostati restano dove li hai messi
        let mut bx = x + 54.0 + bw + 8.0;
        for (e, k, t, wd, on) in [(E::Dj, Pop::Dj, "DJ", 52.0, dj), (E::Jam, Pop::Jam, "Jam", 62.0, jam)] {
            let side = if self.moved(e) { 1.0 } else { side };
            let r = self.place(e, Rect::from_min_size(pos2(bx, y - 23.0), vec2(wd, 46.0)), w);
            bx += wd + 8.0;
            if side < 0.02 || self.gone(e) { continue }
            let rs = ui.interact(r, Id::new(t), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let h = self.sp((t, 'h'), if rs.hovered() || self.pop == k { 1.0 } else { 0.0 }, SNAP);
            let o = self.sp((t, 'o'), if on { 1.0 } else { 0.0 }, SNAP);
            let s = self.sp((t, 's'), if rs.is_pointer_button_down_on() { 0.94 } else { 1.0 }, 30.0);
            let q = r.scale_from_center(s);
            self.glass(&p, q, 23.0, op * side, 0.0);
            p.rect_filled(q, 23.0, wh(0.13 * h * side));
            p.rect_filled(q, 23.0, self.hot().gamma_multiply(o * side));
            mid(&p, q.center(), t, b(14.5), if on { INK } else { Color32::WHITE }.gamma_multiply(side), 60.0);
            if rs.clicked() && side > 0.5 { self.pop_toggle(k, r) }
        }
        let r = self.place(E::Top, Rect::from_min_size(pos2(x + 54.0, y - 23.0), vec2(bw, 46.0)), w);
        if self.gone(E::Top) { self.find = false; self.q_focus = false; return }
        let (x, y, bw) = (r.left(), r.center().y, r.width());
        self.glass(&p, r, 23.0, op, 0.05 + 0.1 * f);
        if f > 0.01 { p.rect_stroke(r, 23.0, Stroke::new(1.5_f32, wh(0.5 * f)), StrokeKind::Inside); }
        let bg = ui.interact(r, Id::new("campobg"), Sense::click()).on_hover_cursor(CursorIcon::Text);
        icon(&p, I::Search, pos2(x + 24.0, y), 19.0, wh(0.9));
        let has = !self.q.is_empty();
        let te = ui.put(Rect::from_min_max(pos2(x + 42.0, y - 11.0), pos2(x + bw - if has { 40.0 } else { 16.0 }, y + 13.0)), TextEdit::singleline(&mut self.q).id(Id::new("campo")).frame(false).hint_text(RichText::new(if tight { lang::t("Cerca") } else { lang::t("Cerca brani, album, playlist") }).color(wh(0.7))).font(rg(15.5)).margin(Margin::ZERO));
        if has && self.btn(ui, "svuota", I::X, pos2(x + bw - 23.0, y), 28.0, 15.0, "") { self.q.clear(); self.c.search(String::new()); te.request_focus() }
        let ask = std::mem::take(&mut self.find) || bg.clicked() || ui.input(|i| i.key_pressed(Key::F) && i.modifiers.command);
        if ask && !te.has_focus() && !self.open { te.request_focus() }
        // aspetta che tu finisca di scrivere (Invio cerca subito): ogni ricerca consuma una richiesta a Spotify
        if te.changed() { self.q_at = Some(Instant::now() + Duration::from_millis(if self.q.trim().is_empty() { 0 } else { 550 })) }
        if te.lost_focus() && self.q_at.is_some() && ui.input(|i| i.key_pressed(Key::Enter)) { self.q_at = Some(Instant::now()) }
        if te.gained_focus() {
            self.pop = Pop::No;
            if !self.q.trim().is_empty() && self.c.lock().panel.is_none() { self.q_at = Some(Instant::now()) }
        }
        if te.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)) { te.surrender_focus(); self.c.lock().panel = None; self.q.clear() }
        self.q_focus = te.has_focus();
        if let Some(t) = self.q_at {
            if t <= Instant::now() {
                self.q_at = None;
                let q = self.q.trim().to_owned();
                if self.c.lock().panel.as_ref().is_none_or(|p| p.head.is_some()) { self.pan_at = Instant::now() }
                self.c.search(q);
            } else { self.busy = true }
        }
    }

    /// Copertina, titolo e artista.
    #[allow(clippy::too_many_arguments)]
    fn dock_song(&mut self, ui: &Ui, tr: &Track, x: f32, y: f32, s: f32, w: f32, u: f32, rad: f32) {
        let p = &ui.painter().clone();
        let all = Rect::from_min_size(pos2(x, y - s / 2.0), vec2(w.max(s), s));
        let rs = ui.interact(all, Id::new("canzone"), Sense::click());
        if rs.secondary_clicked() { self.menu_open(tr, ui.input(|i| i.pointer.interact_pos()).unwrap_or(all.center())) }
        let none = tr.title.is_empty();
        let heart = w > s + 120.0 * u && !none;
        let e = out(self.song.1.elapsed().as_secs_f32() / 0.4);
        self.busy |= e < 1.0;
        let ir = Rect::from_min_size(pos2(x, y - s / 2.0), Vec2::splat(s));
        let im = self.im.raw(&tr.img, s * p.ctx().pixels_per_point(), self.frame);
        center::cover(p, ir.scale_from_center(0.84 + 0.16 * e), im, e, rad);
        let (tx, dy) = (ir.right() + 14.0 * u, 8.0 * (1.0 - e));
        let tw = w - s - 14.0 * u - if heart { 38.0 * u } else { 0.0 };
        drift(going(e));
        let a = put(p, pos2(tx, y - 20.0 * u + dy), if none { lang::t("Niente in riproduzione") } else { &tr.title }, b(14.5 * u), wh(e), tw);
        let z = put(p, pos2(tx, y + 1.5 * u + dy), if none { lang::t("Scegli una playlist") } else { &tr.artist }, rg(12.8 * u), wh(0.76 * e), tw);
        drift(false);
        // cuore accanto al titolo: salva tra i preferiti; da acceso apre le playlist
        if heart {
            let on = self.c.lock().saved.get(&tr.id) == Some(&true);
            let hx = self.sp("cuorex", a.width().max(z.width()), 16.0).min(tw);
            let c = pos2(tx + hx + 23.0 * u, y);
            if self.btn_heart(ui, c, 32.0 * u, 18.0 * u, on) { if on { self.menu_lists(tr, c) } else { self.c.save_track(tr, true) } }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn dock(&mut self, ui: &mut Ui, w: Rect, tr: &Track, playing: bool, pos: f64, vol: f32, op: f32) {
        let p = ui.painter().clone();
        let wide0 = self.cfg.dockl == 0;
        let (dw, dh) = ((w.width() - 36.0).min(if wide0 { 980.0 } else { 880.0 }), if wide0 { 78.0 } else { 70.0 });
        let r0 = Rect::from_min_size(pos2(w.center().x - dw / 2.0, w.bottom() - 18.0 - dh), vec2(dw, dh));
        let r = self.place(E::Dock, r0, w);
        let none = tr.title.is_empty();
        if !self.gone(E::Dock) {
            let u = (r.height() / dh).clamp(0.7, 1.9);
            let dw = r.width();
            ui.interact(r, Id::new("dockbg"), Sense::click());
            // copertina e barra hanno curve con lo stesso centro: il margine e' uguale su tutti i lati, angolo compreso
            let (round, edge) = (28.0 * u, 11.0 * u);
            if self.cfg.dglass { self.glass(&p, r, round, op, 0.0) }
            let (y, x) = (r.center().y, r.left());
            if wide0 {
                // come Spotify: canzone a sinistra, comandi al centro, volume a destra
                let cw = (dw * 0.44).clamp(216.0 * u, 520.0 * u);
                let cx = r.center().x;
                let big = dw > 620.0 * u;
                let rw = if big { 166.0 } else { 60.0 } * u;
                let q = self.place(E::Song, Rect::from_min_size(pos2(x + edge, y - 28.0 * u), vec2((cx - cw / 2.0 - x - edge - 10.0 * u).max(56.0 * u), 56.0 * u)), w);
                if !self.gone(E::Song) { self.dock_song(ui, tr, q.left(), q.center().y, 56.0 * u, q.width(), u, round - edge) }
                let vr = self.place(E::Vol, Rect::from_min_max(pos2(r.right() - rw, y - 15.0 * u), pos2(r.right() - 64.0 * u, y + 15.0 * u)), w);
                if big && !self.gone(E::Vol) {
                    icon(&p, I::Vol, pos2(vr.left() + 12.0 * u, vr.center().y), 16.0 * u, Color32::WHITE);
                    self.volume(ui, Rect::from_min_size(pos2(vr.left() + 26.0 * u, vr.center().y - 2.5), vec2(72.0 * u, 5.0)), vol);
                }
                if self.btn(ui, "tune", I::Tune, pos2(r.right() - r.height() / 2.0, y), 42.0 * u, 21.0 * u, "Personalizza") { self.open ^= true; self.pop = Pop::No }
                let q = self.place(E::Ctl, Rect::from_center_size(pos2(cx, y + 2.0 * u), vec2(cw, 70.0 * u)), w);
                let (cx, y) = (q.center().x, q.center().y - 2.0 * u);
                if !self.gone(E::Ctl) {
                let y1 = y - if self.cfg.dtime { 11.0 * u } else { 9.0 * u };
                if self.btn(ui, "prev", I::Prev, pos2(cx - 42.0 * u, y1), 36.0 * u, 18.0 * u, "") { self.c.cmd(Cmd::Prev) }
                if self.play_round(ui, pos2(cx, y1), 36.0 * u, playing) { self.c.cmd(Cmd::Play(!playing)) }
                if self.btn(ui, "next", I::Next, pos2(cx + 42.0 * u, y1), 36.0 * u, 18.0 * u, "") { self.c.cmd(Cmd::Next) }
                if self.cfg.dmodes { self.modes(ui, pos2(cx - 82.0 * u, y1), pos2(cx + 82.0 * u, y1), 17.0 * u) }
                let y2 = y + 23.0 * u;
                let tw = if self.cfg.dtime { 42.0 * u } else { 6.0 };
                if self.cfg.dtime {
                    let g = lay(&p, &time(if none { 0.0 } else { pos }), rg(12.0 * u), wh(0.78), 60.0);
                    p.galley(pos2(cx - cw / 2.0 + tw - 9.0 * u - g.size().x, y2 - g.size().y / 2.0), g, Color32::WHITE);
                    let g = lay(&p, &time(tr.dur as f64), rg(12.0 * u), wh(0.78), 60.0);
                    p.galley(pos2(cx + cw / 2.0 - tw + 9.0 * u, y2 - g.size().y / 2.0), g, Color32::WHITE);
                }
                self.seek(ui, Rect::from_center_size(pos2(cx, y2), vec2(cw - 2.0 * tw, 4.5 * u)), pos, tr.dur, Color32::WHITE);
                }
            } else {
                if self.btn(ui, "prev", I::Prev, pos2(x + 38.0 * u, y), 42.0 * u, 21.0 * u, "") { self.c.cmd(Cmd::Prev) }
                if self.play_btn(ui, pos2(x + 84.0 * u, y), 48.0 * u, 26.0 * u, playing) { self.c.cmd(Cmd::Play(!playing)) }
                if self.btn(ui, "next", I::Next, pos2(x + 130.0 * u, y), 42.0 * u, 21.0 * u, "") { self.c.cmd(Cmd::Next) }
                let volw = if dw > 640.0 * u { 84.0 } else { 54.0 } * u;
                let md = if self.cfg.dmodes && dw > 560.0 * u { 66.0 * u } else { 0.0 };
                let tx = x + 164.0 * u + 58.0 * u;
                let end = r.right() - 92.0 * u - volw - md;
                let showt = self.cfg.dtime && end - tx > 210.0 * u;
                self.dock_song(ui, tr, x + 164.0 * u, y - if showt || end - tx > 90.0 { 6.0 * u } else { 0.0 }, 46.0 * u, end - x - 164.0 * u - if showt { 92.0 * u } else { 8.0 }, u, 13.0 * u);
                self.seek(ui, Rect::from_min_size(pos2(tx, y + 18.5 * u), vec2(end - tx - 8.0, 4.5)), pos, tr.dur, Color32::WHITE);
                if !none && showt {
                    let g = lay(&p, &format!("{} / {}", time(pos), time(tr.dur as f64)), rg(12.5 * u), wh(0.8), 96.0 * u);
                    p.galley(pos2(end - 8.0 - g.size().x, y - 15.0 * u), g, Color32::WHITE);
                }
                if md > 0.0 { self.modes(ui, pos2(end + 18.0 * u, y), pos2(end + 50.0 * u, y), 17.0 * u) }
                let vx = end + md;
                icon(&p, I::Vol, pos2(vx + 17.0 * u, y), 18.0 * u, Color32::WHITE);
                self.volume(ui, Rect::from_min_size(pos2(vx + 33.0 * u, y - 2.5), vec2(volw, 5.0)), vol);
                if self.btn(ui, "tune", I::Tune, pos2(r.right() - r.height() / 2.0, y), 42.0 * u, 22.0 * u, "Personalizza") { self.open ^= true; self.pop = Pop::No }
            }
        }
        // cosa mostrare al centro; sparisce sotto la ricerca aperta
        let low = 1.0 - self.sp_now("pannello");
        if low < 0.1 { return }
        ui.set_opacity(op * low);
        let op = op * low;
        let p = ui.painter().clone();
        let yy = r0.top() - 30.0;
        self.nav_y = yy - 20.0;
        if self.home {
            let ts = [lang::t("Playlist"), lang::t("Esplora"), lang::t("Statistiche")];
            let ws = ts.map(|t| lay(&p, t, b(13.5), Color32::WHITE, 130.0).size().x + 34.0);
            let s0 = Rect::from_center_size(pos2(w.center().x, yy), vec2(ws.iter().sum::<f32>() + 8.0, 40.0));
            self.glass(&p, s0, 20.0, op, 0.0);
            let q = Rect::from_center_size(pos2(s0.left() - 28.0, yy), Vec2::splat(40.0));
            if self.page != 2 { self.glass(&p, q, 20.0, op, 0.0); }
            if self.page != 2 && self.btn(ui, "aiutocasa", I::Help, q.center(), 40.0, 19.0, "Come funziona") { self.pop_toggle(Pop::Home, q) }
            let v = self.page as usize % 3;
            let (px, pw) = (self.sp("pillhome", ws[..v].iter().sum::<f32>(), 21.0), self.sp("pillhomew", ws[v], 21.0));
            p.rect_filled(Rect::from_min_size(pos2(s0.left() + 4.0 + px, s0.top() + 4.0), vec2(pw, 32.0)), 16.0, wh(0.95));
            let mut xs = s0.left() + 4.0;
            for (i, t) in ts.iter().enumerate() {
                let q = Rect::from_min_size(pos2(xs, s0.top() + 4.0), vec2(ws[i], 32.0));
                xs += ws[i];
                mid(&p, q.center(), t, b(13.5), if i == v { INK } else { Color32::WHITE }, 130.0);
                if ui.interact(q, Id::new(("casa", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).clicked() && i != v {
                    self.page = i as u8;
                    self.exp_at = Instant::now();
                    match i { 1 => self.c.explore(), 2 => self.stats_open(), _ => {} }
                }
            }
        } else {
            let name = lang::t(center::WHAT[self.cfg.what as usize % 6].0);
            let nw = lay(&p, name, b(13.5), Color32::WHITE, 120.0).size().x + 44.0;
            let (w1, w2) = (lay(&p, lang::t("Parola"), b(13.5), Color32::WHITE, 120.0).size().x + 30.0, lay(&p, lang::t("Testo"), b(13.5), Color32::WHITE, 120.0).size().x + 32.0);
            let ws = [nw, w1, w2];
            let sw = ws.iter().sum::<f32>() + 8.0;
            let s0 = self.place(E::Seg, Rect::from_center_size(pos2(w.center().x, yy), vec2(sw, 40.0)), w);
            if !self.gone(E::Seg) {
                let s = Rect::from_center_size(s0.center(), vec2(sw, 40.0));
                self.glass(&p, s, 20.0, op, 0.0);
                let v = self.cfg.view as usize % 3;
                let (px, pw) = (self.sp("pillx", ws[..v].iter().sum::<f32>(), 21.0), self.sp("pillw", ws[v], 21.0));
                p.rect_filled(Rect::from_min_size(pos2(s.left() + 4.0 + px, s.top() + 4.0), vec2(pw, 32.0)), 16.0, wh(0.95));
                let mut xs = s.left() + 4.0;
                for (i, t) in [name, lang::t("Parola"), lang::t("Testo")].iter().enumerate() {
                    let q = Rect::from_min_size(pos2(xs, s.top() + 4.0), vec2(ws[i], 32.0));
                    let c = if i == v { INK } else { Color32::WHITE };
                    mid(&p, q.center() - vec2(if i == 0 { 8.0 } else { 0.0 }, 0.0), t, b(13.5), c, 120.0);
                    if i == 0 { let c0 = pos2(q.right() - 17.0, q.center().y); p.add(Shape::line(vec![c0 + vec2(-3.5, -1.5), c0 + vec2(0.0, 2.0), c0 + vec2(3.5, -1.5)], Stroke::new(1.7_f32, c))); }
                    if ui.interact(q, Id::new(("vista", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        if i != v { self.cfg.view = i as u8; self.view_at = Instant::now(); self.pop = Pop::No } else if i == 0 { self.pop_toggle(Pop::What, q) }
                    }
                    xs += ws[i];
                }
            }
        }
        // chiudi, modifica, mini player, schermo intero: fissi sopra la barra, in fila con l'icona delle impostazioni
        let (bx, by) = (r0.right() - r0.height() / 2.0, yy);
        // nelle statistiche si fanno da parte: li' serve solo cambiare pagina
        let ex = self.sp("altri", if self.home && self.page == 2 { 0.0 } else { 1.0 }, 15.0);
        if ex < 0.03 { return }
        ui.set_opacity(op * ex);
        let op = op * ex;
        for (i, (e, ic, t, act)) in [(E::Full, I::Full, "Schermo intero", "full"), (E::Mini, I::Mini, "mini player", "mini"), (E::Pen, I::Pen, "Modifica la schermata", "edit"), (E::Quit, I::Power, "Chiudi tutto", "quit")].into_iter().enumerate() {
            let q = self.place(e, Rect::from_center_size(pos2(bx - 46.0 * i as f32, by), Vec2::splat(40.0)), w);
            if self.gone(e) { continue }
            self.glass(&p, q, 20.0, op, 0.0);
            let tip = self.tip(t, act);
            if self.btn(ui, act, ic, q.center(), 40.0, if i == 2 { 17.0 } else { 19.5 }, &tip) {
                match i { 0 => self.pop_toggle(Pop::Stage, q), 1 => self.go_mini(ui.ctx(), true), 2 => self.start_modify(), _ => self.ask = Some(Ask::Quit) }
            }
        }
    }
    /// Casuale e ripeti.
    fn modes(&mut self, ui: &mut Ui, a: Pos2, z: Pos2, s: f32) {
        let (sh, rp) = { let s = self.c.lock(); (s.shuf, s.rep) };
        let tip = ["In ordine", "Casuale", "Casuale intelligente"][sh as usize % 3];
        if self.btn_tint(ui, "casuale", if sh == 2 { I::Smart } else { I::Shuf }, a, s * 1.9, s * if sh == 2 { 1.12 } else { 1.0 }, tip, sh > 0) { self.pop_toggle(Pop::Shuf, Rect::from_center_size(a, Vec2::splat(s * 1.9))) }
        if self.btn_tint(ui, "ripeti", if rp == 2 { I::Rep1 } else { I::Rep }, z, s * 1.9, s, ["Ripeti: no", "Ripeti tutto", "Ripeti questo brano"][rp as usize % 3], rp > 0) { self.c.cmd(Cmd::Rep((rp + 1) % 3)) }
    }

    /* ---------------- menu a comparsa: nascono dal pulsante ---------------- */
    pub fn pop_ui(&mut self, ui: &mut Ui, w: Rect) {
        let on = self.pop != Pop::No;
        let k = self.sp("pop", if on { 1.0 } else { 0.0 }, if on { 20.0 } else { 30.0 });
        if on { self.pop_last = self.pop } else if k < 0.03 { return }
        let what = self.pop_last;
        if !on { self.jam_kick = None }
        let dj = { let s = self.c.lock(); vec2(350.0, 268.0 + if s.alex > 0 { 44.0 } else { 0.0 } + if s.dj.is_some() { 78.0 } else { 0.0 }) };
        let size = match what { Pop::Dj => dj, Pop::Jam if self.jam_help => vec2(420.0, 430.0), Pop::Jam => { let h = self.sp("jamalta", self.jam_h, 24.0); vec2(384.0, h + 40.0) }, Pop::Home => vec2(410.0, 304.0), Pop::What => vec2(312.0, 198.0), Pop::Shuf => vec2(330.0, 216.0), Pop::Look => vec2(344.0, 430.0), Pop::Past => vec2(362.0, 176.0), _ => vec2(396.0, 292.0) };
        let size = vec2(size.x, size.y.min(w.height() - 130.0).max(0.0));
        let f = self.pop_from;
        let up = f.center().y > w.center().y;
        let x = (f.center().x - size.x / 2.0).min(w.right() - size.x - 14.0).max(w.left() + 14.0);
        let y = if up { f.top() - 12.0 - size.y } else { f.bottom() + 12.0 }.min(w.bottom() - size.y - 10.0).max(w.top() + 10.0);
        let full = Rect::from_min_size(pos2(x, y), size);
        // cresce dal pulsante che l'ha aperto
        let o = pos2(f.center().x.clamp(full.left(), full.right()), if up { full.bottom() } else { full.top() });
        let z = 0.9 + 0.1 * k;
        let r = Rect::from_min_max(o + (full.min - o) * z, o + (full.max - o) * z);
        ui.interact(full, Id::new("popbg"), Sense::click());
        let p = ui.painter().clone();
        self.glass(&p, r, 28.0, k, 0.22);
        ui.scope_builder(UiBuilder::new().max_rect(r.shrink(20.0)), |ui| {
            ui.set_opacity(k * k);
            if !on { ui.disable() }
            match what {
                Pop::Dj => self.pop_dj(ui),
                Pop::Jam => self.pop_jam(ui),
                Pop::Home => { ui.label(RichText::new(lang::t("Come funziona")).font(b(19.0))); ui.add_space(4.0); ScrollArea::vertical().show(ui, |ui| self.steps(ui, help::HOME)); }
                Pop::What => self.pop_what(ui, r),
                Pop::Shuf => self.pop_shuf(ui, r),
                Pop::Look => self.pop_look(ui),
                Pop::Past => self.pop_past(ui),
                _ => self.pop_stage(ui, r),
            }
        });
        if on && ui.input(|i| i.pointer.primary_pressed()) {
            if let Some(m) = ui.input(|i| i.pointer.interact_pos()) { if !full.contains(m) && !f.contains(m) { self.pop = Pop::No } }
        }
    }
    /// Griglia di scelte con icona grande.
    fn tiles(&mut self, ui: &mut Ui, r: Rect, top: f32, n: usize, items: &[(&str, I)], cur: Option<usize>, key: &'static str) -> Option<usize> {
        let p = ui.painter().clone();
        let cw = (r.width() - 32.0) / n as f32;
        let (mut hit, mut hr) = (None, None);
        let under = p.add(Shape::Noop); // l'evidenziazione sta sotto a icone e scritte
        for (i, (t, ic)) in items.iter().enumerate() {
            let q = Rect::from_min_size(pos2(r.left() + 16.0 + (i % n) as f32 * cw, r.top() + top + (i / n) as f32 * 78.0), vec2(cw, 76.0)).shrink(2.0);
            let rs = ui.interact(q, Id::new((key, i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            if rs.hovered() { hr = Some(q) }
            let on = cur == Some(i);
            let h = self.sp((key, i, 'h'), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
            let s = self.sp((key, i, 's'), if rs.is_pointer_button_down_on() { 0.92 } else { 1.0 }, 30.0);
            if on { p.rect_filled(q.scale_from_center(s), 16.0, wh(0.95 * ui.opacity())); }
            let c = if on { INK } else { Color32::WHITE };
            icon(&p, *ic, q.center() - vec2(0.0, 10.0), (26.0 + 2.5 * h) * s, c);
            mid(&p, q.center() + vec2(0.0, 22.0), lang::t(t), b(12.5), c, cw - 8.0);
            if rs.clicked() { hit = Some(i) }
        }
        let a = ui.opacity();
        if let Some(s) = self.glide_shape(key, hr, 0.0, 16.0, a) { p.set(under, s) }
        hit
    }
    fn pop_what(&mut self, ui: &mut Ui, r: Rect) {
        let c = self.cfg.what as usize;
        if let Some(i) = self.tiles(ui, r, 18.0, 3, center::WHAT, Some(c), "cosa") {
            self.cfg.what = i as u8;
            self.cfg.view = 0;
            self.view_at = Instant::now();
            self.pop = Pop::No;
        }
    }
    fn pop_stage(&mut self, ui: &mut Ui, r: Rect) {
        const S: [(Stage, &str, I); 9] = [(Stage::All, "Tutto", I::All), (Stage::Text, "Solo testo", I::Lines), (Stage::Word, "Solo parola", I::Word), (Stage::Cover, "Copertina", I::Cover), (Stage::Disc, "Vinile", I::Disc), (Stage::Cd, "CD", I::Cd), (Stage::Story, "Storia", I::Story), (Stage::Ring, "Anello", I::Ring), (Stage::Back, "Solo sfondo", I::None)];
        put(ui.painter(), r.min + vec2(22.0, 16.0), lang::t("A schermo intero"), b(17.0), Color32::WHITE, 260.0);
        let it: Vec<(&str, I)> = S.iter().map(|s| (s.1, s.2)).collect();
        let cur = S.iter().position(|s| s.0 == self.stage);
        if let Some(i) = self.tiles(ui, r, 46.0, 3, &it, cur, "palchi") { let c = ui.ctx().clone(); self.set_stage(&c, S[i].0) }
    }
    fn pop_shuf(&mut self, ui: &mut Ui, r: Rect) {
        let p = ui.painter().clone();
        let cur = self.c.lock().shuf;
        let mut hr = None;
        let under = p.add(Shape::Noop);
        for (i, (ic, t, d)) in [(I::Lines, "In ordine", "Come è fatta la playlist"), (I::Shuf, "Casuale", "Solo i brani della playlist, mescolati"), (I::Smart, "Intelligente", "Mescola e aggiunge brani nuovi simili")].into_iter().enumerate() {
            let q = Rect::from_min_size(pos2(r.left() + 12.0, r.top() + 12.0 + i as f32 * 64.0), vec2(r.width() - 24.0, 62.0));
            let rs = ui.interact(q, Id::new(("shuf", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            if rs.hovered() { hr = Some(q) }
            let on = cur as usize == i;
            if on { p.rect_filled(q, 18.0, wh(0.95)); }
            let c = if on { INK } else { Color32::WHITE };
            icon(&p, ic, pos2(q.left() + 28.0, q.center().y), 21.0, c);
            put(&p, pos2(q.left() + 56.0, q.center().y - 19.0), lang::t(t), b(15.0), c, 230.0);
            put(&p, pos2(q.left() + 56.0, q.center().y + 1.0), lang::t(d), rg(12.8), c.gamma_multiply(0.72), 240.0);
            if rs.clicked() { self.c.shuffle(i as u8); self.pop = Pop::No }
        }
        let a = ui.opacity();
        if let Some(s) = self.glide_shape("gshuf", hr, 0.0, 18.0, a) { p.set(under, s) }
    }
    /// Lo stile di una playlist: si mette da solo quando parte.
    fn pop_look(&mut self, ui: &mut Ui) {
        let (src, name) = self.look_of.clone();
        ui.label(RichText::new(lang::t("Stile di questa playlist")).font(b(18.0)));
        if !name.is_empty() { ui.label(RichText::new(name).color(wh(0.75))); }
        ui.add_space(2.0);
        ui.label(RichText::new(lang::t("Si mette da solo quando parte; finita lei torna il tuo.")).color(wh(0.75)));
        ui.add_space(8.0);
        let cur = self.cfg.pst.get(&src).cloned();
        let now = self.cfg.look();
        let mut all: Vec<(String, Option<String>)> = vec![(lang::t("Nessuno").into(), None), (lang::t("Quello che vedi adesso").into(), Some(now.clone()))];
        all.extend(self.cfg.mine.iter().map(|m| { let mut c = Cfg::default(); c.wear(&m.1); (m.0.clone(), Some(c.look())) }));
        all.extend(THEMES.iter().enumerate().map(|(i, t)| (lang::t(t).to_owned(), Some(theme(i).look()))));
        let here = self.cfg.pon == src;
        let is = if here { Some(now) } else { cur.clone() };
        let (mut set, mut hr, mut lit) = (None, None, false);
        ScrollArea::vertical().id_salt("stilepl").auto_shrink(false).show(ui, |ui| {
            let p = ui.painter().clone();
            let under = p.add(Shape::Noop);
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for (i, (n, j)) in all.iter().enumerate() {
                let (q, rs) = ui.allocate_exact_size(vec2(300.0, 40.0), Sense::click());
                if !ui.is_rect_visible(q) { continue }
                let on = !lit && if i == 0 { cur.is_none() } else { i > 1 && cur.is_some() && *j == is } ;
                lit |= on;
                if rs.hovered() { hr = Some(q) }
                if on { p.rect_filled(q, 13.0, wh(0.95)); }
                put(&p, pos2(q.left() + 14.0, q.center().y - 9.5), n, b(14.5), if on { INK } else { Color32::WHITE }, 270.0);
                if rs.on_hover_cursor(CursorIcon::PointingHand).clicked() { set = Some(j.clone()) }
            }
            if let Some(s) = self.glide_shape("glook", hr, 0.0, 13.0, 1.0) { p.set(under, s) }
        });
        if let Some(j) = set {
            match j {
                None => { self.cfg.pst.remove(&src); }
                Some(j) => { if here { self.cfg.wear(&j); } self.cfg.pst.insert(src, j); self.c.lock().say("Fatto: questa playlist ha il suo stile") }
            }
            self.pop = Pop::No;
        }
    }
    fn pop_dj(&mut self, ui: &mut Ui) {
        let (dj, busy, alex) = { let s = self.c.lock(); (s.dj.clone(), s.dj_busy, s.alex) };
        let hot = self.hot();
        ui.label(RichText::new(lang::t("DJ Alex")).font(b(22.0)));
        match alex {
            2 => {
                ui.label(lang::t("Sta suonando nell'app di Spotify. Play, avanti, volume e testo funzionano da qui."));
                ui.add_space(8.0);
                if big_button(ui, "Apri Spotify", hot) { self.c.alex_open() }
                if plain_button(ui, "Torna a Spotifast") { self.c.alex_stop() }
            }
            1 => {
                ui.label(lang::t("Ho aperto Spotify sul DJ. Se non parte da solo, premi play lì: appena suona lo vedi qui."));
                ui.add_space(8.0);
                if big_button(ui, "Riapri Spotify", hot) { self.c.alex() }
                if plain_button(ui, "Lascia stare") { self.c.lock().alex = 0; self.pop = Pop::No }
            }
            _ => {
                ui.label(lang::t("Il DJ di Spotify funziona solo nella sua app. Aprila: il DJ parte lì e tu lo comandi da qui."));
                ui.add_space(8.0);
                if big_button(ui, "Apri Spotify e avvia il DJ", hot) { self.c.alex() }
            }
        }
        ui.add_space(8.0);
        ui.label(RichText::new(lang::t("Oppure il DJ di Nexsfly")).font(b(14.5)));
        match dj {
            None => if plain_button(ui, if busy { lang::t("Preparo la scaletta…") } else { lang::t("Avvia qui, senza aprire Spotify") }) && !busy { self.c.dj_start() },
            Some(d) => {
                ui.label(lang::f("Adesso: {}", &[lang::t(&d.blocks[d.at].0)]));
                ui.horizontal(|ui| {
                    if ui.button(lang::t("Cambia aria")).clicked() { self.c.dj_next() }
                    if ui.button(lang::t("Rifai")).clicked() { self.c.dj_start() }
                    if ui.button(lang::t("Spegni")).clicked() { self.c.lock().dj = None; self.pop = Pop::No }
                });
                if switch(ui, &mut self.cfg.voice, "Parla tra un blocco e l'altro", hot) { VOICE.store(self.cfg.voice, Relaxed) }
            }
        }
    }
    /// La Jam: qui sullo stesso Wi-Fi o a distanza. La finestra prende l'altezza di quello che c'e' dentro.
    fn pop_jam(&mut self, ui: &mut Ui) {
        let (jam, room) = { let s = self.c.lock(); (s.jam.clone(), s.room.clone()) };
        if room.is_some() { self.jam_far = true }
        let top = ui.cursor().top();
        ui.label(RichText::new(lang::t("Jam")).font(b(22.0)));
        let q = pos2(ui.max_rect().right() - 15.0, ui.max_rect().top() + 14.0);
        if self.btn_on(ui, "aiutojam", I::Help, q, 34.0, 18.0, "Come funziona", self.jam_help) { self.jam_help ^= true }
        if self.jam_help {
            ui.label(RichText::new(lang::t("Come funziona")).font(b(15.0)));
            ScrollArea::vertical().show(ui, |ui| self.steps(ui, help::ROOM));
            return;
        }
        if room.is_none() { chips(ui, &mut self.jam_far, &[(false, "Qui con me"), (true, "A distanza")]); }
        ui.add_space(4.0);
        let head = ui.cursor().top() - top;
        let fits = ui.available_height() + 1.0 >= self.jam_h - head;
        let bar = if fits { scroll_area::ScrollBarVisibility::AlwaysHidden } else { scroll_area::ScrollBarVisibility::VisibleWhenNeeded };
        let o = ScrollArea::vertical().id_salt(("jam", self.jam_far, room.is_some(), self.jam_set)).auto_shrink(false).scroll_bar_visibility(bar).show(ui, |ui| match (self.jam_far, room) {
            (false, _) => self.jam_near(ui, jam),
            (true, None) => self.jam_door(ui),
            (true, Some(r)) => self.jam_room(ui, &r),
        });
        self.jam_h = head + o.content_size.y + 2.0;
    }
    fn jam_near(&mut self, ui: &mut Ui, jam: Option<crate::core::Jam>) {
        let hot = self.hot();
        let Some(j) = jam else {
            ui.label(lang::t("Gli amici sul tuo stesso Wi-Fi inquadrano un codice e aggiungono canzoni alla coda. La musica esce dal tuo PC, a loro non serve Spotify."));
            ui.add_space(8.0);
            if big_button(ui, "Apri la Jam", hot) { crate::jam::start(&self.c) }
            return;
        };
        if self.qr.as_ref().is_none_or(|q| q.0 != j.url) {
            if let Ok(q) = qrcode::QrCode::new(j.url.as_bytes()) {
                let n = q.width();
                let px: Vec<Color32> = (0..(n + 4) * (n + 4)).map(|i| { let (x, y) = (i % (n + 4), i / (n + 4)); if (2..n + 2).contains(&x) && (2..n + 2).contains(&y) && q[(x - 2, y - 2)] == qrcode::Color::Dark { INK } else { Color32::WHITE } }).collect();
                self.qr = Some((j.url.clone(), ui.ctx().load_texture("qr", ColorImage::new([n + 4, n + 4], px), TextureOptions::NEAREST)));
            }
        }
        ui.label(lang::t("Inquadrate il codice dal telefono, sullo stesso Wi-Fi."));
        if let Some((_, t)) = &self.qr { ui.vertical_centered(|ui| ui.add(Image::new((t.id(), Vec2::splat(178.0))).corner_radius(14.0))); }
        ui.horizontal(|ui| {
            if ui.button(lang::t("Copia link")).clicked() { ui.ctx().copy_text(j.url.clone()) }
            if ui.button(lang::t("Chiudi la Jam")).clicked() { j.stop.store(true, Relaxed); self.c.lock().jam = None }
        });
        for (who, t) in j.added.iter().take(3) { let p = ui.painter().clone(); let (q, _) = ui.allocate_exact_size(vec2(300.0, 18.0), Sense::hover()); put(&p, q.min, &format!("{who}: {t}"), rg(13.0), wh(0.85), 300.0); }
    }
    /// A distanza, prima di entrare: crea una stanza o incolla un codice.
    fn jam_door(&mut self, ui: &mut Ui) {
        let hot = self.hot();
        ui.label(lang::t("Ascoltate insieme, ognuno dal suo PC. Serve Premium e Nexsfly a tutti."));
        ui.add_space(4.0);
        let me = self.c.lock().me.clone();
        if me.is_empty() {
            ui.add(TextEdit::singleline(&mut self.cfg.name).hint_text(lang::t("Il tuo nome")).desired_width(f32::INFINITY).margin(Margin::symmetric(14, 10)).char_limit(20));
        } else {
            let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
            let p = ui.painter().clone();
            p.rect_filled(q, 13.0, wh(0.08));
            icon(&p, I::User, pos2(q.left() + 22.0, q.center().y), 17.0, hot);
            put(&p, pos2(q.left() + 42.0, q.center().y - 9.5), &lang::f("Gli altri ti vedono come {}", &[&me]), rg(14.0), Color32::WHITE, q.width() - 54.0);
        }
        let n = if self.cfg.name.trim().is_empty() { "Ospite".to_owned() } else { self.cfg.name.trim().to_owned() };
        ui.add_space(2.0);
        if big_button(ui, "Crea una stanza", hot) { self.jam_set = false; self.c.room_create(n.clone(), self.cfg.perm) }
        ui.add_space(8.0);
        ui.label(RichText::new(lang::t("Oppure entra con un codice")).font(b(14.5)));
        let te = ui.add(TextEdit::singleline(&mut self.room_code).hint_text(lang::t("FIX-…")).desired_width(f32::INFINITY).margin(Margin::symmetric(14, 10)).font(TextStyle::Monospace));
        let enter = te.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if plain_button(ui, "Entra") || enter { self.jam_set = false; self.c.room_join(self.room_code.clone(), n) }
    }
    /// Dentro la stanza: codice, persone, impostazioni.
    fn jam_room(&mut self, ui: &mut Ui, rm: &crate::room::Room) {
        let hot = self.hot();
        let host = rm.is_host();
        let w = ui.available_width();
        let st = match rm.status() { crate::room::Status::Online => "Collegata", crate::room::Status::Connecting => "Mi collego…", crate::room::Status::Offline => "Connessione persa, riprovo…" };
        ui.label(RichText::new(format!("{} · {}", lang::t(st), lang::t(if host { "la stanza segue quello che ascolti tu" } else { "segui la musica della stanza" }))).color(wh(0.8)));
        ui.add_space(4.0);
        // tutto il riquadro copia il codice
        let (q, rs) = ui.allocate_exact_size(vec2(w, 50.0), Sense::click());
        let rs = rs.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(lang::t("Copia il codice"));
        let h = self.sp("jamcod", if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
        let p = ui.painter().clone();
        p.rect_filled(q, 14.0, wh(0.11 + 0.06 * h));
        let c = Rect::from_center_size(pos2(q.right() - 26.0, q.center().y), Vec2::splat(36.0));
        p.rect_filled(c, 11.0, hot);
        icon(&p, I::Copy, c.center(), 16.0, INK);
        mid(&p, pos2((q.left() + c.left()) / 2.0, q.center().y), &rm.code(), b(15.0), Color32::WHITE, q.width() - 66.0);
        if rs.clicked() { ui.ctx().copy_text(rm.code()); self.c.lock().say("Codice copiato: mandalo agli amici") }
        ui.add_space(6.0);
        chips(ui, &mut self.jam_set, &[(false, "Persone"), (true, "Impostazioni")]);
        ui.add_space(2.0);
        if self.jam_set { self.jam_rules(ui, rm, host) } else { self.jam_people(ui, rm, host) }
        ui.add_space(8.0);
        if plain_button(ui, if host { "Chiudi la stanza" } else { "Esci dalla stanza" }) { self.c.room_leave() }
    }
    fn jam_people(&mut self, ui: &mut Ui, rm: &crate::room::Room, host: bool) {
        let (hot, me, all) = (self.hot(), rm.me(), rm.members());
        let p = ui.painter().clone();
        for (i, m) in all.iter().enumerate() {
            let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
            p.rect_filled(q, 14.0, wh(0.06));
            let c = pos2(q.left() + 24.0, q.center().y);
            let boss = i == 0 && (host || m.id != me);
            p.circle_filled(c, 15.0, if boss { hot } else { wh(0.16) });
            icon(&p, I::User, c, 15.0, if boss { INK } else { Color32::WHITE });
            let mine = host && i > 0 && m.id != me;
            let asks = mine && self.jam_kick == Some(m.id);
            let x = q.left() + 48.0;
            let room = q.right() - x - if asks { 150.0 } else if mine { 84.0 } else { 12.0 };
            let name = if m.id == me { lang::f("{} (tu)", &[&m.name]) } else { m.name.clone() };
            put(&p, pos2(x, q.top() + 5.0), &name, b(14.5), Color32::WHITE, room);
            let sub = if boss { "Ha creato la stanza" } else if m.mute { "Può solo ascoltare" } else { "Può usare i comandi" };
            put(&p, pos2(x, q.top() + 24.0), lang::t(sub), rg(12.5), wh(0.66), room);
            if asks {
                let r = Rect::from_center_size(pos2(q.right() - 94.0, q.center().y), vec2(100.0, 32.0));
                let rs = ui.interact(r, Id::new(("espelli", m.id)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                p.rect_filled(r, 12.0, Color32::from_rgb(214, 62, 62).gamma_multiply(if rs.hovered() { 1.0 } else { 0.88 }));
                mid(&p, r.center(), lang::t("Espelli"), b(13.5), Color32::WHITE, 92.0);
                if rs.clicked() { rm.kick(m.id); self.jam_kick = None }
                if self.btn(ui, ("nonespelli", m.id), I::Undo, pos2(q.right() - 22.0, q.center().y), 34.0, 15.0, "Annulla") { self.jam_kick = None }
            } else if mine {
                let t = if m.mute { "Può usare i comandi" } else { "Può solo ascoltare" };
                if self.btn_on(ui, ("muto", m.id), I::Pad, pos2(q.right() - 60.0, q.center().y), 34.0, 17.0, t, !m.mute) { rm.set_mute(m.id, !m.mute) }
                if self.btn(ui, ("via", m.id), I::X, pos2(q.right() - 22.0, q.center().y), 34.0, 15.0, "Espelli") { self.jam_kick = Some(m.id) }
            }
        }
        if all.len() < 2 && host { ui.add_space(2.0); ui.label(RichText::new(lang::t("Manda il codice agli amici: appena entrano li vedi qui.")).color(wh(0.75))); }
    }
    /// Cosa possono fare gli altri: lo decide chi ha creato la stanza, gli altri lo leggono.
    fn jam_rules(&mut self, ui: &mut Ui, rm: &crate::room::Room, host: bool) {
        let hot = self.hot();
        ui.label(RichText::new(lang::t(if host { "Cosa possono fare gli altri" } else { "Cosa puoi fare in questa stanza" })).color(wh(0.75)));
        let mut v = if host { rm.perm() } else { rm.can() };
        let old = v;
        for (on, t) in [(&mut v.start, "Far partire le proprie playlist"), (&mut v.add, "Aggiungere brani alla coda"), (&mut v.jump, "Premere i brani della coda"), (&mut v.skip, "Cambiare brano"), (&mut v.seek, "Spostarsi dentro il brano"), (&mut v.pause, "Mettere in pausa e far ripartire")] {
            if host { switch(ui, on, t, hot); continue }
            let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
            let (p, c) = (ui.painter().clone(), pos2(q.left() + 12.0, q.center().y));
            if *on { p.add(Shape::line([vec2(-5.5, 0.5), vec2(-1.5, 4.5), vec2(6.0, -4.5)].map(|d| c + d).to_vec(), Stroke::new(2.2_f32, hot))); } else { icon(&p, I::X, c, 12.0, wh(0.5)) }
            put(&p, pos2(q.left() + 32.0, q.center().y - 9.0), lang::t(t), rg(14.0), wh(if *on { 1.0 } else { 0.55 }), q.width() - 40.0);
        }
        if host && v != old { self.cfg.perm = v; rm.set_perm(v) }
    }
}
