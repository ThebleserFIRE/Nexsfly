//! Modalita' modifica: sposti, allarghi, nascondi, e ogni pezzo apre le sue opzioni. Con annulla e ripeti.
use super::*;
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum E { Top, Lists, Queue, Art, Word, Text, Seg, Mini, Dock, Home, Dj, Jam, Full, Pen, Song, Ctl, Vol, Stage, Quit }
use E::*;
const ALL: [(E, &str); 19] = [(Art, "Centro"), (Word, "Parola"), (Text, "Testo"), (Stage, "A schermo intero"), (Lists, "Playlist"), (Queue, "Coda"), (Top, "Ricerca"), (Home, "Home"), (Dj, "DJ"), (Jam, "Jam"), (Seg, "Scelta vista"), (Pen, "Modifica"), (Mini, "mini player"), (Full, "Schermo intero"), (Quit, "Chiudi tutto"), (Dock, "Barra di riproduzione"), (Song, "Brano"), (Ctl, "Comandi"), (Vol, "Volume")];

impl App {
    /// Dove sta un pezzo: posizione di base piu' gli spostamenti dell'utente.
    pub fn place(&mut self, e: E, r: Rect, w: Rect) -> Rect {
        let m = self.cfg.els.get(e as usize).copied().unwrap_or_default();
        let s = (r.size() + vec2(m.w * w.width(), m.h * w.height())).max(r.size().min(vec2(120.0, 40.0)));
        let c = r.center() + vec2(m.x * w.width(), m.y * w.height());
        let c = pos2(c.x.clamp(w.left() + 30.0, w.right() - 30.0), c.y.clamp(w.top() + 20.0, w.bottom() - 20.0));
        // segue il mouse mentre trascini, scivola quando annulli
        let o = if self.moving { Rect::from_center_size(c, s) } else {
            let (x, y) = (self.sp((e, 'x'), c.x - r.center().x, 22.0), self.sp((e, 'y'), c.y - r.center().y, 22.0));
            let (a, b) = (self.sp((e, 'w'), s.x - r.width(), 22.0), self.sp((e, 't'), s.y - r.height(), 22.0));
            Rect::from_center_size(r.center() + vec2(x, y), r.size() + vec2(a, b))
        };
        if self.moving { for (k, v) in [('x', c.x - r.center().x), ('y', c.y - r.center().y), ('w', s.x - r.width()), ('t', s.y - r.height())] { self.springs.insert(Id::new((e, k)), Sp(v, 0.0)); } }
        if self.modify { self.spots.insert(e, o); self.spots0.insert(e, r); }
        o
    }
    /// Spostato dall'utente?
    pub fn moved(&self, e: E) -> bool {
        self.cfg.els.get(e as usize).is_some_and(|m| m.x != 0.0 || m.y != 0.0)
    }
    pub fn gone(&self, e: E) -> bool {
        self.cfg.els.get(e as usize).is_some_and(|m| m.off)
    }
    pub fn start_modify(&mut self) {
        self.modify = true;
        self.open = false;
        self.pop = Pop::No;
        self.c.lock().panel = None;
        self.q.clear();
        self.was_home = self.home;
        self.home = false;
        self.sel = None;
        self.mod_opt = false;
        self.mod_at = None;
        self.spots.clear();
        self.view_at = Instant::now();
        self.springs.remove(&Id::new("modifica"));
    }
    pub fn end_modify(&mut self) {
        self.modify = false;
        self.moving = false;
        self.home = self.was_home && !self.started;
    }
    /// Fotografa lo stile a ogni cambiamento finito: serve ad annulla e ripeti.
    pub fn history(&mut self, ctx: &Context) {
        if !self.modify && !self.open && self.edit.is_none() {
            // cambiato altrove: annullare da qui cancellerebbe anche quello
            if self.cfg != self.snap { self.snap = self.cfg.clone(); self.undo.clear(); self.redo.clear() }
            return;
        }
        if self.cfg != self.snap && !ctx.input(|i| i.pointer.any_down()) {
            self.undo.push(std::mem::replace(&mut self.snap, self.cfg.clone()));
            if self.undo.len() > 80 { self.undo.remove(0); }
            self.redo.clear();
        }
        let (z, y) = ctx.input_mut(|i| (i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z), i.consume_key(Modifiers::COMMAND, Key::Y)));
        if z || y { self.step(false) } else if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z)) { self.step(true) }
    }
    pub fn step(&mut self, back: bool) {
        let (from, to) = if back { (&mut self.undo, &mut self.redo) } else { (&mut self.redo, &mut self.undo) };
        if let Some(mut c) = from.pop() {
            to.push(self.cfg.clone());
            // questi non sono aspetto: annulla non li tocca
            let k = self.cfg.clone();
            (c.fav, c.recent, c.pst, c.pon, c.base, c.lang, c.asked, c.toured) = (k.fav, k.recent, k.pst, k.pon, k.base, k.lang, k.asked, k.toured);
            if c.view != self.cfg.view { self.view_at = Instant::now() }
            self.snap = c.clone();
            self.cfg = c;
        }
    }
    pub fn modify_ui(&mut self, ui: &mut Ui, w: Rect) {
        let k = self.sp_from("modifica", 0.0, 1.0, 16.0);
        let ctx = ui.ctx().clone();
        let p = ui.painter().clone();
        let solo = !matches!(self.stage, super::Stage::Off | super::Stage::All);
        let vis = |e: E, v: u8| if solo { e == Stage } else { match e { Art => v == 0, Word => v == 1, Text => v == 2, Stage => false, _ => true } };
        // sfondo: un clic nel vuoto apre le opzioni dello sfondo
        let bg = ui.interact(w, Id::new("modbg"), Sense::click_and_drag());
        if bg.clicked() { self.sel = None }
        self.moving = false;
        let mut guide: Vec<(bool, f32)> = vec![];
        for (e, name) in ALL {
            if !vis(e, self.cfg.view) { continue }
            let Some(r) = self.spots.get(&e).copied() else { continue };
            let (off, on) = (self.gone(e), self.sel == Some(e));
            let rs = ui.interact(r, Id::new(("mod", e)), Sense::click_and_drag());
            let h = self.sp(("modh", e), if on { 1.0 } else if rs.hovered() { 0.55 } else { 0.0 }, SNAP);
            let rad = (r.height() / 2.0).min(26.0);
            p.rect_filled(r, rad, if off { bl(0.35 * k) } else { wh(0.05 * h * k) });
            let st = Stroke::new(1.0 + 1.2 * h, wh((0.3 + 0.7 * h) * k));
            if off {
                let (a, b) = (r.left_top(), r.right_top());
                for (a, b) in [(a, b), (b, r.right_bottom()), (r.right_bottom(), r.left_bottom()), (r.left_bottom(), a)] { p.extend(Shape::dashed_line(&[a, b], st, 7.0, 6.0)) }
                mid(&p, r.center(), &lang::f("{}: nascosta", &[lang::t(name)]), b_(13.5), wh(0.8 * k), r.width());
            } else { p.rect_stroke(r, rad, st, StrokeKind::Outside); }
            if h > 0.3 {
                let g = lay(&p, lang::t(name), b_(12.5), INK, 200.0);
                let y = if r.top() > w.top() + 30.0 { r.top() - 24.0 } else if matches!(e, Lists | Queue) { r.bottom() - 30.0 } else { r.top() + 8.0 };
                let q = Rect::from_min_size(pos2(r.left() + 16.0, y), g.size() + vec2(16.0, 5.0));
                p.rect_filled(q, q.height() / 2.0, wh(0.95 * k));
                p.galley(q.min + vec2(8.0, 2.5), g, INK);
            }
            if rs.hovered() { ctx.set_cursor_icon(if rs.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab }) }
            if rs.double_clicked() { self.mod_opt = true }
            if rs.clicked() || rs.drag_started() { self.sel = Some(e); self.cat_el(e) }
            if rs.dragged() {
                self.moving = true;
                let d = rs.drag_delta();
                self.pull += d;
                // si aggancia ai bordi e ai centri della finestra e degli altri pezzi
                let base = r.translate(-self.stuck);
                let want = base.translate(self.pull);
                let (vx, vy) = self.lines(e, w);
                let (dx, gx) = catch([want.left(), want.center().x, want.right()], &vx);
                let (dy, gy) = catch([want.top(), want.center().y, want.bottom()], &vy);
                guide.extend(gx.into_iter().map(|x| (true, x)).chain(gy.into_iter().map(|y| (false, y))));
                let (gx, gy) = (self.pull.x + dx, self.pull.y + dy);
                let nd = vec2(gx, gy);
                let m = &mut self.cfg.els[e as usize];
                m.x = (m.x + (nd.x - self.stuck.x) / w.width()).clamp(-1.0, 1.0);
                m.y = (m.y + (nd.y - self.stuck.y) / w.height()).clamp(-1.0, 1.0);
                self.stuck = nd;
            }
            if rs.drag_stopped() { if let (Some(a), Some(b)) = (self.spots.get(&e), self.spots0.get(&e)) {
                // tirato oltre il bordo: vale dove si vede, se no per riprenderlo bisogna tirarlo indietro di altrettanto
                let d = (a.center() - b.center()) / w.size();
                let m = &mut self.cfg.els[e as usize];
                if (m.x - d.x).abs() * w.width() > 0.5 { m.x = d.x }
                if (m.y - d.y).abs() * w.height() > 0.5 { m.y = d.y }
            } }
            if rs.drag_stopped() || rs.drag_started() { self.pull = Vec2::ZERO; self.stuck = Vec2::ZERO }
            if rs.hovered() && matches!(e, Art | Word | Text | Stage) {
                let d = ui.input(|i| i.raw_scroll_delta.y).signum() * if ui.input(|i| i.raw_scroll_delta.y) == 0.0 { 0.0 } else { 0.05 };
                match e { Art => self.cfg.csize = (self.cfg.csize + d).clamp(0.4, 1.35), Word => self.cfg.word.size = (self.cfg.word.size + d).clamp(0.4, 1.6), Stage => self.cfg.ssize = (self.cfg.ssize + d).clamp(0.3, 2.0), _ => self.cfg.text.size = (self.cfg.text.size + d).clamp(0.5, 1.8) }
            }
        }
        self.mod_bar(ui, w, k);
        self.mod_quick(ui, w, k);
        let pan = self.mod_panel(ui, w, k);
        self.mod_hands(ui, w, pan, &mut guide);
        // linee: leggere quelle del centro mentre sposti, accese quelle a cui ti sei agganciato
        if self.moving {
            let t = Stroke::new(1.0_f32, wh(0.22));
            p.extend(Shape::dashed_line(&[pos2(w.center().x, w.top()), pos2(w.center().x, w.bottom())], t, 6.0, 7.0));
            p.extend(Shape::dashed_line(&[pos2(w.left(), w.center().y), pos2(w.right(), w.center().y)], t, 6.0, 7.0));
        }
        for (v, x) in guide {
            let (a, b) = if v { (pos2(x, w.top()), pos2(x, w.bottom())) } else { (pos2(w.left(), x), pos2(w.right(), x)) };
            p.line_segment([a, b], Stroke::new(3.5_f32, bl(0.35)));
            p.line_segment([a, b], Stroke::new(1.6_f32, self.hot()));
        }
    }
    /// Dove ci si puo' allineare: margini e centro della finestra, bordi e centri degli altri pezzi.
    fn lines(&self, e: E, w: Rect) -> (Vec<f32>, Vec<f32>) {
        let inner = |e: E| matches!(e, Song | Ctl | Vol);
        let (mut x, mut y) = (vec![w.center().x, w.left() + 14.0, w.right() - 14.0], vec![w.center().y, w.top() + 14.0, w.bottom() - 18.0]);
        for (o, r) in &self.spots {
            if *o == e || inner(*o) != inner(e) || self.gone(*o) { continue }
            x.extend([r.left(), r.center().x, r.right()]);
            y.extend([r.top(), r.center().y, r.bottom()]);
        }
        (x, y)
    }
    /// Maniglie del pezzo scelto: stanno sopra alle barre, cosi' si prendono sempre. Quelle sotto al pannello aperto no.
    fn mod_hands(&mut self, ui: &mut Ui, w: Rect, pan: Option<Rect>, guide: &mut Vec<(bool, f32)>) {
        let Some(e) = self.sel.filter(|e| !self.gone(*e) && matches!(e, Top | Lists | Queue | Art | Word | Text | Dock)) else { return };
        let Some(r) = self.spots.get(&e).copied() else { return };
        let (p, ctx) = (ui.painter().clone(), ui.ctx().clone());
        for (i, (hx, hy)) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].into_iter().enumerate() {
            if e == Top && hy != 0.0 { continue }
            let c = r.center() + vec2(hx * r.width() / 2.0, hy * r.height() / 2.0);
            let c = pos2(c.x.clamp(w.left() + 7.0, w.right() - 7.0), c.y.clamp(w.top() + 7.0, w.bottom() - 7.0));
            if pan.is_some_and(|p| p.contains(c)) && !self.moving { continue }
            let q = ui.interact(Rect::from_center_size(c, Vec2::splat(26.0)), Id::new(("man", e, i)), Sense::drag());
            let hh = self.sp(("manh", i), if q.hovered() || q.dragged() { 1.0 } else { 0.0 }, SNAP);
            p.circle_filled(c, 6.5 + 2.0 * hh, Color32::WHITE);
            p.circle_stroke(c, 6.5 + 2.0 * hh, Stroke::new(1.0_f32, bl(0.4)));
            if q.hovered() || q.dragged() { ctx.set_cursor_icon(match (hx as i32, hy as i32) { (_, 0) => CursorIcon::ResizeHorizontal, (0, _) => CursorIcon::ResizeVertical, (a, b) if a == b => CursorIcon::ResizeNwSe, _ => CursorIcon::ResizeNeSw }) }
            if q.drag_started() { self.pull = Vec2::ZERO; self.stuck = Vec2::ZERO }
            if q.dragged() {
                self.moving = true;
                self.pull += q.drag_delta();
                // il bordo che tiri si aggancia alle stesse linee
                let (vx, vy) = self.lines(e, w);
                let edge = r.center() + vec2(hx * r.width() / 2.0, hy * r.height() / 2.0) - self.stuck + self.pull;
                let (dx, gx) = if hx != 0.0 { catch([edge.x; 3], &vx) } else { (0.0, None) };
                let (dy, gy) = if hy != 0.0 { catch([edge.y; 3], &vy) } else { (0.0, None) };
                guide.extend(gx.map(|x| (true, x)).into_iter().chain(gy.map(|y| (false, y))));
                let nd = self.pull + vec2(dx, dy);
                let d = nd - self.stuck;
                let m = &mut self.cfg.els[e as usize];
                let mut done = self.stuck;
                if r.width() + d.x * hx > 120.0 { m.w = (m.w + d.x * hx / w.width()).clamp(-0.9, 0.9); m.x += d.x * hx.abs() / 2.0 / w.width(); done.x = nd.x }
                if r.height() + d.y * hy > 40.0 { m.h = (m.h + d.y * hy / w.height()).clamp(-0.9, 0.9); m.y += d.y * hy.abs() / 2.0 / w.height(); done.y = nd.y }
                self.stuck = done;
            }
            if q.drag_stopped() { self.pull = Vec2::ZERO; self.stuck = Vec2::ZERO }
        }
    }
    /// Mette un pezzo esattamente in un riquadro.
    fn put_at(&mut self, e: E, t: Rect, w: Rect) {
        let Some(b) = self.spots0.get(&e).copied() else { return };
        let m = &mut self.cfg.els[e as usize];
        (m.x, m.y) = ((t.center().x - b.center().x) / w.width(), (t.center().y - b.center().y) / w.height());
        (m.w, m.h) = ((t.width() - b.width()) / w.width(), (t.height() - b.height()) / w.height());
        m.off = false;
    }
    /// Colonna a sinistra o a destra, intera o meta' sopra e sotto.
    fn column(&self, right: bool, half: u8, wd: f32, w: Rect) -> Rect {
        let (t, b) = (w.top() + 14.0, self.nav_y - 12.0);
        let m = (t + b) / 2.0;
        let (t, b) = match half { 1 => (t, m - 5.0), 2 => (m + 5.0, b), _ => (t, b) };
        let x = if right { w.right() - 14.0 - wd } else { w.left() + 14.0 };
        Rect::from_min_max(pos2(x, t), pos2(x + wd, b))
    }
    /// Sotto alla barra: posizioni gia' pronte per il pezzo scelto, oppure disposizioni intere.
    fn mod_quick(&mut self, ui: &mut Ui, w: Rect, k: f32) {
        let p = ui.painter().clone();
        let y0 = w.top() + 138.0;
        // ogni casella e' uno schermo in piccolo: pezzi chiari dove andranno a finire
        let cell = |p: &Painter, c: Rect, v: &[[f32; 4]], h: f32| {
            p.rect_filled(c, 7.0, bl(0.25));
            p.rect_stroke(c, 7.0, Stroke::new(1.0_f32, wh(0.28 + 0.5 * h)), StrokeKind::Inside);
            let i = c.shrink(4.0);
            for (n, b) in v.iter().enumerate() { p.rect_filled(Rect::from_min_max(i.min + vec2(b[0], b[1]) * i.size(), i.min + vec2(b[2], b[3]) * i.size()), 2.5, wh((if n == 0 { 0.92 } else { 0.5 }) * (0.8 + 0.2 * h))); }
        };
        let Some(e) = self.sel else {
            if self.stage != super::Stage::Off && self.stage != super::Stage::All { return self.mod_hint(ui, w, k) }
            const D: [f32; 4] = [0.2, 0.84, 0.8, 1.0];
            // centro, playlist, coda, barra
            let all: [&[[f32; 4]]; 6] = [
                &[[0.34, 0.2, 0.66, 0.7], [0.0, 0.0, 0.2, 0.76], [0.8, 0.0, 1.0, 0.76], D],
                &[[0.5, 0.2, 0.82, 0.7], [0.0, 0.0, 0.2, 0.36], [0.0, 0.42, 0.2, 0.78], D],
                &[[0.18, 0.2, 0.5, 0.7], [0.8, 0.0, 1.0, 0.36], [0.8, 0.42, 1.0, 0.78], D],
                &[[0.24, 0.2, 0.56, 0.7], [0.8, 0.0, 1.0, 0.78], D],
                &[[0.44, 0.2, 0.76, 0.7], [0.0, 0.0, 0.2, 0.78], D],
                &[[0.28, 0.1, 0.72, 0.74], D],
            ];
            let r = Rect::from_min_size(pos2(w.center().x - 250.0, y0), vec2(500.0, 108.0));
            ui.interact(r, Id::new("modquick"), Sense::click());
            self.glass(&p, r, 24.0, k, 0.4);
            put(&p, r.min + vec2(22.0, 11.0), lang::t("Disposizioni pronte"), b_(14.0), wh(k), 200.0);
            let g = lay(&p, lang::t("Trascina per spostare, clicca per le opzioni"), rg(12.5), wh(0.72 * k), 270.0);
            p.galley(pos2(r.right() - 22.0 - g.size().x, r.top() + 13.0), g, Color32::WHITE);
            for (i, v) in all.iter().enumerate() {
                let c = Rect::from_min_size(pos2(r.left() + 20.0 + i as f32 * 77.5, r.top() + 41.0), vec2(72.0, 50.0));
                let rs = ui.interact(c, Id::new(("modlay", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let h = self.sp(("modlayh", i), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
                cell(&p, c.scale_from_center(1.0 + 0.04 * h), v, h);
                if rs.clicked() { self.layout(i, w) }
            }
            return;
        };
        if e == Stage { return }
        let col = matches!(e, Lists | Queue);
        // quale riquadro corrisponde a ogni casella
        let v: [[f32; 4]; 6] = if col { [[0.0, 0.0, 0.26, 1.0], [0.0, 0.0, 0.26, 0.47], [0.0, 0.53, 0.26, 1.0], [0.74, 0.0, 1.0, 1.0], [0.74, 0.0, 1.0, 0.47], [0.74, 0.53, 1.0, 1.0]] } else { [[0.0, 0.3, 0.36, 0.7], [0.32, 0.3, 0.68, 0.7], [0.64, 0.3, 1.0, 0.7], [0.32, 0.0, 0.68, 0.4], [0.2, 0.1, 0.8, 0.9], [0.32, 0.6, 0.68, 1.0]] };
        let opt = lang::t("Opzioni");
        let ow = lay(&p, opt, b_(13.5), Color32::WHITE, 140.0).size().x + 54.0;
        let r = Rect::from_min_size(pos2(w.center().x - (6.0 * 52.0 + 30.0 + ow) / 2.0, y0), vec2(6.0 * 52.0 + 30.0 + ow, 50.0));
        ui.interact(r, Id::new("modquick"), Sense::click());
        self.glass(&p, r, 25.0, k, 0.4);
        for (i, b) in v.iter().enumerate() {
            let c = Rect::from_min_size(pos2(r.left() + 14.0 + i as f32 * 52.0, r.top() + 9.0), vec2(46.0, 32.0));
            let rs = ui.interact(c, Id::new(("modpos", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let h = self.sp(("modposh", i), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
            cell(&p, c.scale_from_center(1.0 + 0.05 * h), &[*b], h);
            if rs.clicked() { self.ready_pos(e, i, w) }
        }
        let q = Rect::from_min_size(pos2(r.right() - ow - 7.0, r.top() + 7.0), vec2(ow, 36.0));
        let rs = ui.interact(q, Id::new("modopz"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let h = self.sp("modopzh", if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
        let on = self.mod_opt;
        p.rect_filled(q, 18.0, if on { wh(0.95) } else { wh(0.12 + 0.12 * h) });
        let c = if on { INK } else { Color32::WHITE };
        icon(&p, I::Tune, pos2(q.left() + 21.0, q.center().y), 15.0, c);
        mid(&p, q.center() + vec2(12.0, 0.0), opt, b_(13.5), c, 140.0);
        if rs.clicked() { self.mod_opt ^= true }
    }
    /// Un pezzo in una delle sei posizioni pronte.
    fn ready_pos(&mut self, e: E, i: usize, w: Rect) {
        let Some(r) = self.spots.get(&e).copied() else { return };
        if matches!(e, Lists | Queue) {
            let wd = if r.width() < 130.0 { 280.0 } else { r.width() };
            let t = self.column(i > 2, [0, 1, 2][i % 3], wd, w);
            return self.put_at(e, t, w);
        }
        let big = matches!(e, Art | Word | Text);
        let a = if big { self.mid_at } else { Rect::from_min_max(w.min + vec2(14.0, 14.0), w.max - vec2(14.0, 18.0)) };
        let mut s = r.size().min(a.size());
        // un riquadro alto come tutto lo spazio non si puo' mettere in alto o in basso: si accorcia; al centro torna intero
        if big && e != Art {
            if i == 3 || i == 5 { s.y = a.height() * 0.52 } else if i == 4 { s = a.size() }
        }
        let cur = Rect::from_center_size(r.center(), s);
        let c = match i {
            0 => pos2(a.left() + s.x / 2.0, cur.center().y),
            1 => pos2(a.center().x, cur.center().y),
            2 => pos2(a.right() - s.x / 2.0, cur.center().y),
            3 => pos2(cur.center().x, a.top() + s.y / 2.0),
            4 => a.center(),
            _ => pos2(cur.center().x, a.bottom() - s.y / 2.0),
        };
        if i < 3 || i == 4 { let al = [0, 1, 2, 1, 1][i]; match e { Text => self.cfg.text.al = al, Word => self.cfg.word.al = al, _ => {} } }
        if i == 4 && big { self.cfg.els[e as usize] = El::default(); return }
        self.put_at(e, Rect::from_center_size(c, s), w);
    }
    /// Una disposizione intera.
    fn layout(&mut self, i: usize, w: Rect) {
        self.cfg.els = vec![El::default(); ELS];
        self.cfg.lw = [280.0; 2];
        self.cfg.swap = false;
        (self.cfg.lists, self.cfg.queue) = (!matches!(i, 3 | 5), !matches!(i, 4 | 5));
        if let 1 | 2 = i {
            let wd = 280.0f32.min(w.width() * 0.27);
            for (e, h) in [(Lists, 1), (Queue, 2)] {
                // le misure di partenza: colonna intera dal suo lato
                let b = self.column(e == Queue, 0, wd, w);
                self.spots0.insert(e, Rect::from_min_size(b.min, vec2(wd, w.height() - 14.0 - self.low_of(w, wd) )));
                let t = self.column(i == 2, h, wd, w);
                self.put_at(e, t, w);
            }
        }
    }
    fn cat_el(&mut self, e: E) {
        match e { Word => self.sub = 0, Text => self.sub = 1, _ => {} }
    }
    fn mod_bar(&mut self, ui: &mut Ui, w: Rect, k: f32) {
        let p = ui.painter().clone();
        let r = Rect::from_center_size(pos2(w.center().x, w.top() + 104.0 - 10.0 * (1.0 - k)), vec2(520.0, 52.0));
        ui.interact(r, Id::new("modbar"), Sense::click());
        self.glass(&p, r, 26.0, k, 0.4);
        let y = r.center().y;
        for (i, (ic, n, tip)) in [(I::Undo, self.undo.len(), "Annulla (Ctrl Z)"), (I::Redo, self.redo.len(), "Ripeti (Ctrl Y)")].into_iter().enumerate() {
            let c = pos2(r.left() + 30.0 + i as f32 * 40.0, y);
            ui.scope(|ui| { if n == 0 { ui.set_opacity(0.35) } if self.btn(ui, ("passo", i), ic, c, 38.0, 20.0, tip) { self.step(i == 0) } });
        }
        if matches!(self.stage, super::Stage::Off | super::Stage::All) {
            // quale vista stai sistemando
            let x0 = r.left() + 92.0;
            let v = self.cfg.view as usize % 3;
            let px = self.sp("modv", v as f32 * 70.0, 21.0);
            p.rect_filled(Rect::from_min_size(pos2(x0, y - 18.0), vec2(214.0, 36.0)), 18.0, wh(0.1));
            p.rect_filled(Rect::from_min_size(pos2(x0 + 2.0 + px, y - 16.0), vec2(70.0, 32.0)), 16.0, wh(0.95));
            for (i, t) in ["Centro", "Parola", "Testo"].iter().enumerate() {
                let q = Rect::from_min_size(pos2(x0 + 2.0 + i as f32 * 70.0, y - 16.0), vec2(70.0, 32.0));
                mid(&p, q.center(), lang::t(t), b_(13.5), if i == v { INK } else { Color32::WHITE }, 66.0);
                if ui.interact(q, Id::new(("modvista", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    self.cfg.view = i as u8;
                    self.view_at = Instant::now();
                    self.sel = Some([Art, Word, Text][i]);
                    self.cat_el([Art, Word, Text][i]);
                }
            }
        }
        for (i, (t, ww, main)) in [("Fatto", 82.0, true), ("Rimetti a posto", 112.0, false)].into_iter().enumerate() {
            let q = Rect::from_min_size(pos2(r.right() - 8.0 - 82.0 - i as f32 * 118.0, y - 18.0), vec2(ww, 36.0));
            let rs = ui.interact(q, Id::new(("modfine", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let h = self.sp(("modfineh", i), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
            p.rect_filled(q, 18.0, if main { self.hot() } else { wh(0.1 + 0.12 * h) });
            mid(&p, q.center(), lang::t(t), b_(13.5), if main { INK } else { Color32::WHITE }, ww - 8.0);
            if rs.clicked() { if main { self.end_modify() } else { self.cfg.els = vec![El::default(); ELS]; self.cfg.lw = [280.0; 2]; self.cfg.ls = [1.0; 2] } }
        }
    }
    /// Opzioni del pezzo scelto, dal lato dove non da' fastidio.
    fn mod_panel(&mut self, ui: &mut Ui, w: Rect, k: f32) -> Option<Rect> {
        let e = self.sel.filter(|e| self.mod_opt || *e == Stage)?;
        let at = self.spots.get(&e).map_or(w.center().x, |r| r.center().x);
        let right = at <= w.center().x + 1.0;
        let x = self.sp("modpx", if right { 1.0 } else { 0.0 }, 15.0);
        let pw = 404.0;
        let h = match e { Word | Text | Stage => (w.height() - 290.0).max(300.0), Art | Lists | Queue => 380.0, Dock => 430.0, _ => 226.0 }.min((w.height() - 160.0).max(226.0));
        let h = h.min(w.height() - 218.0);
        let r = Rect::from_min_size(pos2(mixf(w.left() + 16.0, w.right() - 16.0 - pw, x), w.top() + 198.0), vec2(pw, h));
        // si sposta prendendolo dal titolo, e resta dove lo metti
        let r = self.mod_at.map_or(r, |a| Rect::from_min_size(pos2(a.x.clamp(w.left() + 6.0, w.right() - pw - 6.0), a.y.clamp(w.top() + 6.0, (w.bottom() - h - 6.0).max(w.top() + 6.0))), r.size()));
        ui.interact(r, Id::new("modpan"), Sense::click());
        let hd = ui.interact(Rect::from_min_size(r.min, vec2(pw - 50.0, 50.0)), Id::new("modpand"), Sense::drag());
        if hd.hovered() { ui.ctx().set_cursor_icon(if hd.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab }) }
        if hd.dragged() { self.mod_at = Some(r.min + hd.drag_delta()) }
        // mentre sposti un pezzo si fa da parte
        let see = self.sp("modvede", if self.moving { 0.2 } else { 1.0 }, 18.0);
        let k = k * see;
        let p = ui.painter().clone();
        self.glass(&p, r, 28.0, k, 0.5);
        let hot = self.hot();
        let mut ui = ui.new_child(UiBuilder::new().max_rect(r.shrink2(vec2(20.0, 14.0))).id_salt("modpanel"));
        ui.set_opacity(k);
        ui.set_clip_rect(r.shrink(2.0));
        ui.visuals_mut().selection.bg_fill = hot;
        let name = ALL.iter().find(|a| a.0 == e).map_or("", |a| a.1);
        ui.label(RichText::new(lang::t(name)).font(b_(20.0)));
        if self.btn(&ui, "modx", I::X, pos2(r.right() - 30.0, r.top() + 28.0), 32.0, 16.0, "") { self.mod_opt = false }
        ScrollArea::vertical().id_salt(("modsc", e)).auto_shrink(false).show(&mut ui, |ui| {
            ui.set_width(358.0);
            if !matches!(e, Pen | Stage) {
                let mut on = !self.cfg.els[e as usize].off;
                if switch(ui, &mut on, "Visibile", hot) { self.cfg.els[e as usize].off = !on }
            }
            match e {
                Lists | Queue => {
                    let li = (e == Queue) as usize;
                    head(ui, "Aspetto");
                    chips(ui, &mut self.cfg.lstyle, &[(1, "Oblique"), (0, "Dritte"), (2, "Senza sfondo")]);
                    if self.cfg.lstyle == 1 { slide(ui, &mut self.cfg.tilt, 0.0, 38.0, 20.0, "Inclinazione"); }
                    slide(ui, &mut self.cfg.ls[li], 0.7, 1.8, 1.0, "Grandezza righe");
                    slide(ui, &mut self.cfg.lw[li], 80.0, 480.0, 280.0, "Larghezza");
                    switch(ui, &mut self.cfg.swap, "Scambia i lati", hot);
                }
                Art => {
                    head(ui, "Cosa mostrare");
                    let o: Vec<(u8, &str)> = center::WHAT.iter().enumerate().map(|(i, w)| (i as u8, w.0)).collect();
                    chips(ui, &mut self.cfg.what, &o);
                    slide(ui, &mut self.cfg.csize, 0.4, 1.35, 1.0, "Grandezza");
                    slide(ui, &mut self.cfg.round, 0.0, 60.0, 20.0, "Angoli");
                }
                Word => { self.sub = 0; self.txt_opts(ui, hot) }
                Text => { self.sub = 1; self.txt_opts(ui, hot) }
                Dock => {
                    head(ui, "Disposizione");
                    chips(ui, &mut self.cfg.dockl, &[(0, "Comandi al centro"), (1, "Comandi a sinistra")]);
                    switch(ui, &mut self.cfg.dmodes, "Casuale e ripeti", hot);
                    switch(ui, &mut self.cfg.dtime, "Minuti", hot);
                    head(ui, "Vetro");
                    switch(ui, &mut self.cfg.dglass, "Fondo di vetro", hot);
                    slide(ui, &mut self.cfg.clear, 0.0, 1.0, 0.7, "Trasparenza");
                    slide(ui, &mut self.cfg.blur, 0.0, 1.0, 0.6, "Sfocatura");
                }
                Stage => {
                    slide(ui, &mut self.cfg.ssize, 0.3, 2.0, 1.0, "Grandezza");
                    match self.stage { super::Stage::Text => { self.sub = 1; self.txt_opts(ui, hot) } super::Stage::Word => { self.sub = 0; self.txt_opts(ui, hot) } _ => {} }
                }
                _ => {
                    head(ui, "Vetro");
                    slide(ui, &mut self.cfg.clear, 0.0, 1.0, 0.7, "Trasparenza");
                    slide(ui, &mut self.cfg.blur, 0.0, 1.0, 0.6, "Sfocatura");
                }
            }
            ui.add_space(6.0);
            if plain_button(ui, "Rimetti a posto questo") {
                self.cfg.els[e as usize] = El::default();
                if matches!(e, Lists | Queue) { let i = (e == Queue) as usize; self.cfg.lw[i] = 280.0; self.cfg.ls[i] = 1.0 }
            }
            ui.add_space(14.0);
        });
        Some(r)
    }
    fn mod_hint(&mut self, ui: &mut Ui, w: Rect, k: f32) {
        let p = ui.painter().clone();
        let g = lay(&p, lang::t("Trascina per spostare, clicca per le opzioni"), b_(14.0), wh(k), 420.0);
        let r = Rect::from_center_size(pos2(w.center().x, w.top() + 158.0), g.size() + vec2(36.0, 20.0));
        self.glass(&p, r, r.height() / 2.0, k, 0.4);
        p.galley(r.center() - g.size() / 2.0, g, Color32::WHITE);
    }
}
fn b_(s: f32) -> FontId { kit::b(s) }
/// La linea piu' vicina a uno di questi punti, entro pochi punti: quanto spostarsi e dove sta.
fn catch(v: [f32; 3], lines: &[f32]) -> (f32, Option<f32>) {
    let mut o = (0.0, None, 7.5);
    for a in v { for l in lines { let d = l - a; if d.abs() < o.2 { o = (d, Some(*l), d.abs()) } } }
    (o.0, o.1)
}
#[cfg(test)]
mod tests {
    #[test]
    fn aggancio() {
        assert_eq!(super::catch([10.0, 50.0, 90.0], &[53.0, 200.0, 96.0]), (3.0, Some(53.0)));
        assert_eq!(super::catch([10.0, 50.0, 90.0], &[300.0]), (0.0, None));
    }
}
