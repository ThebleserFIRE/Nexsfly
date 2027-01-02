//! Mini player: una finestra senza bordi, con la forma scelta e niente attorno.
use super::*;
/// barra, scheda, quadrato, vinile con testo, solo disco, pillola
const SIZE: [[(f32, f32); 3]; 6] = [
    [(290.0, 62.0), (360.0, 76.0), (440.0, 92.0)],
    [(170.0, 268.0), (212.0, 324.0), (264.0, 392.0)],
    [(140.0, 140.0), (190.0, 190.0), (250.0, 250.0)],
    [(166.0, 250.0), (212.0, 312.0), (264.0, 380.0)],
    [(130.0, 130.0), (180.0, 180.0), (240.0, 240.0)],
    [(230.0, 48.0), (284.0, 58.0), (344.0, 70.0)],
];
pub const SHAPES: [(u8, &str); 6] = [(0, "Barra"), (5, "Pillola"), (1, "Scheda"), (2, "Quadrato"), (3, "Vinile"), (4, "Solo disco")];

impl App {
    /// Lo spazio libero dello schermo piu' vicino a questo punto.
    fn work(ctx: &Context, at: Pos2) -> Rect {
        let k = ctx.pixels_per_point();
        crate::pc::work((at.x * k) as i32, (at.y * k) as i32).map(|m| m.map(|v| v as f32 / k)).map_or_else(
            || Rect::from_min_size(Pos2::ZERO, ctx.input(|i| i.viewport().monitor_size).unwrap_or(vec2(1536.0, 864.0))),
            |m| Rect::from_min_max(pos2(m[0], m[1]), pos2(m[2], m[3])))
    }
    /// A ogni giro, finche' la finestra e' normale: dov'e' e quanto e' grande, per rimetterla uguale uscendo dal mini player.
    /// Si tengono l'angolo di fuori e la misura di dentro; confondendoli la finestra scendeva un po' ogni volta.
    pub fn keep_place(&mut self, ctx: &Context) {
        if self.mini || self.stage != Stage::Off { return }
        let (o, i, max, other) = ctx.input(|i| { let v = i.viewport(); (v.outer_rect, v.inner_rect, v.maximized == Some(true), v.fullscreen == Some(true) || v.minimized == Some(true)) });
        let (Some(o), Some(i)) = (o, i) else { return };
        // appena usciti le misure sono ancora quelle del mini player o dello schermo intero
        if other || i.width() < 600.0 || i.height() < 400.0 { return }
        self.full_max = max;
        if !max { self.full_rect = Some(Rect::from_min_size(o.min, i.size())) }
    }
    pub fn go_mini(&mut self, ctx: &Context, on: bool) {
        use ViewportCommand as V;
        if on == self.mini { return }
        let o = ctx.input(|i| i.viewport().outer_rect);
        if on {
            let full = self.stage != Stage::Off;
            if full { self.set_stage(ctx, Stage::Off) }
            ctx.send_viewport_cmd(V::Maximized(false));
            ctx.send_viewport_cmd(V::Decorations(false));
            ctx.send_viewport_cmd(V::WindowLevel(WindowLevel::AlwaysOnTop));
            let s = self.mini_size();
            let m = Self::work(ctx, self.mini_pos.map(|q| q + s / 2.0).or(o.map(|o| o.center())).unwrap_or_default());
            let at = self.mini_pos.unwrap_or(m.max - s - Vec2::splat(24.0));
            let at = at.min(m.max - s).max(m.min);
            self.mini = true;
            self.im.tex.clear(); // copertine delle liste: nel mini non servono
            self.posters.clear();
            self.mini_ready = false;
            self.fit_mini(ctx);
            self.mini_ready = true;
            ctx.send_viewport_cmd(V::OuterPosition(at));
            if let Some(h) = self.hwnd { self.glassw.enter(h) }
        } else {
            self.mini_pos = o.map(|r| r.min);
            self.mini = false;
            self.mini_opt = false;
            let r = self.full_rect.unwrap_or(Rect::from_min_size(pos2(120.0, 90.0), vec2(1180.0, 720.0)));
            ctx.send_viewport_cmd(V::WindowLevel(WindowLevel::Normal));
            ctx.send_viewport_cmd(V::Decorations(true));
            ctx.send_viewport_cmd(V::InnerSize(r.size().max(vec2(900.0, 580.0))));
            ctx.send_viewport_cmd(V::MinInnerSize(vec2(820.0, 540.0)));
            ctx.send_viewport_cmd(V::OuterPosition(r.min.max(Self::work(ctx, r.center()).min)));
            if self.full_max { ctx.send_viewport_cmd(V::Maximized(true)) }
            self.glassw.leave();
            self.canvas.cancel();
        }
        self.open = false;
        self.pop = Pop::No;
        self.springs.insert(Id::new("pop"), Sp(0.0, 0.0)); // un riquadro rimasto a meta' non riappare nella finestra di un'altra misura
    }
    pub fn mini_size(&self) -> Vec2 {
        SIZE[self.cfg.mshape as usize % 6][self.cfg.msize as usize % 3].into()
    }
    pub fn fit_mini(&self, ctx: &Context) {
        if !self.mini { return }
        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(vec2(60.0, 40.0)));
        let s = self.mini_size();
        // cresce verso il centro dello schermo, cosi' non esce mai dai bordi
        if let (Some(o), true) = (ctx.input(|i| i.viewport().outer_rect), self.mini_ready) {
            let m = Self::work(ctx, o.center()).center();
            let x = if o.center().x > m.x { o.right() - s.x } else { o.left() };
            let y = if o.center().y > m.y { o.bottom() - s.y } else { o.top() };
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos2(x, y)));
        }
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(s));
    }
    fn mini_ctl(&mut self, ui: &Ui, c: Pos2, k: f32, playing: bool) {
        if self.btn(ui, "mprev", I::Prev, c - vec2(31.0 * k, 0.0), 28.0 * k, 15.0 * k, "") { self.c.cmd(Cmd::Prev) }
        if self.btn(ui, "mplay", if playing { I::Pause } else { I::Play }, c, 31.0 * k, 18.0 * k, "") { self.c.cmd(Cmd::Play(!playing)) }
        if self.btn(ui, "mnext", I::Next, c + vec2(31.0 * k, 0.0), 28.0 * k, 15.0 * k, "") { self.c.cmd(Cmd::Next) }
    }
    pub fn mini_ui(&mut self, ui: &mut Ui, tr: &Track, playing: bool, pos: f64, vol: f32) {
        let whole = ui.max_rect();
        // mezzo punto di margine: il bordo sfumato resta tutto dentro la finestra
        let w = whole.shrink(0.75);
        let ctx = ui.ctx().clone();
        let p = ui.painter().clone();
        let sh = self.cfg.mshape % 6;
        let (bar, round) = (matches!(sh, 0 | 5), matches!(sh, 4 | 5));
        let half = w.width().min(w.height()) / 2.0;
        let rad = if round { half } else if bar { half * self.cfg.mround } else { (half * 0.6).min(56.0) * self.cfg.mround };
        let bg = ui.interact(whole, Id::new("minibg"), Sense::click_and_drag());
        if bg.drag_started() { ctx.send_viewport_cmd(ViewportCommand::StartDrag) }
        if bg.double_clicked() { return self.go_mini(&ctx, false) }
        if ctx.input(|i| i.pointer.secondary_clicked()) { self.mini_opt ^= true }
        let clear = self.cfg.mbg == 4;
        if sh != 4 && sh != 2 {
            match (self.cfg.mbg, &self.blur_tex) {
                (0, Some(t)) => { p.add(epaint::RectShape::filled(w, rad, Color32::from_gray(135)).with_texture(t.id(), uv())); }
                (1, _) => { let m = (self.spin * 0.4).sin() * 0.5 + 0.5; let c = [0, 1, 2].map(|i| (self.cols[0][i] * m + self.cols[1][i] * (1.0 - m)) * 0.55); p.rect_filled(w, rad, col(c)); }
                (3, _) => { p.rect_filled(w, rad, rgb(self.cfg.mcol)); }
                (4, _) => { p.rect_filled(w, rad, bl(0.42)); }
                _ => { p.rect_filled(w, rad, Color32::from_rgb(16, 19, 29)); }
            }
            p.rect_stroke(w, rad, Stroke::new(1.0_f32, wh(if clear { 0.22 } else { 0.14 })), StrokeKind::Inside);
        }
        let inside = ctx.input(|i| i.pointer.hover_pos()).is_some_and(|m| w.contains(m));
        let hv = self.sp("minihv", if inside || self.mini_opt { 1.0 } else { 0.0 }, 20.0);
        if inside && !self.mini_opt { self.wheel_vol(&ctx, vol) }
        let k = [1.0, 1.22, 1.46][self.cfg.msize as usize % 3];
        let f = f32::sqrt(k);
        let none = tr.title.is_empty();
        let title = if none { lang::t("Niente in riproduzione") } else { &tr.title };
        let tm = ctx.input(|i| i.time);
        let side = match sh { 0 => w.height() - 16.0, 5 => w.height() - 10.0, 2 | 4 => w.width().max(w.height()), _ => w.width() };
        let big = self.im.raw(&tr.img, side * ctx.pixels_per_point(), self.frame);
        let hot = self.hot();
        let e = out(self.song.1.elapsed().as_secs_f32() / 0.4);
        self.busy |= e < 1.0;
        match sh {
            0 | 5 => {
                let pad = if sh == 5 { 5.0 } else { 8.0 };
                let ir = Rect::from_min_size(w.min + Vec2::splat(pad), Vec2::splat(w.height() - 2.0 * pad));
                let ar = (rad - pad).clamp(3.0, ir.width() / 2.0);
                if sh == 5 { center::circle(&p, ir.center(), ir.width() / 2.0, big, self.spin, 1.0) } else { center::cover(&p, ir, big, 1.0, ar) }
                if self.cfg.meq && !none && hv < 0.95 && sh == 0 { self.eq(&p, Rect::from_min_size(ir.left_bottom() + vec2(ar * 0.3 + 4.0, -ar * 0.3 - 15.0), vec2(13.0, 11.0)), tm, playing, 1.0 - hv) }
                let cx = w.right() - if sh == 5 { 56.0 } else { 58.0 } * k - rad * 0.12;
                let tx = ir.right() + 10.0;
                let tw = cx - 48.0 * k - tx - 4.0;
                let two = self.cfg.martist && !none;
                let dy = 5.0 * (1.0 - e);
                put(&p, pos2(tx, w.center().y - if two { 17.0 * f } else { 9.0 * f } + dy), title, b(13.0 * f), wh(e), tw);
                if two { put(&p, pos2(tx, w.center().y + 0.5 + dy), &tr.artist, rg(11.5 * f), wh(0.8 * e), tw); }
                if sh == 5 {
                    self.mini_ctl(ui, pos2(cx, w.center().y), k * 0.95, playing);
                } else {
                    self.mini_ctl(ui, pos2(cx, w.top() + w.height() * 0.37), k * 0.92, playing);
                    let vy = w.top() + w.height() * 0.76;
                    icon(&p, I::Vol, pos2(cx - 40.0 * k, vy), 12.0 * k, wh(0.9));
                    self.volume(ui, Rect::from_min_max(pos2(cx - 27.0 * k, vy - 2.0), pos2(cx + 38.0 * k, vy + 2.0)), vol);
                    if self.cfg.mprog { self.seek(ui, Rect::from_min_max(pos2(tx, w.bottom() - 10.0), pos2(cx - 54.0 * k, w.bottom() - 7.5)), pos, tr.dur, hot) }
                }
            }
            2 | 4 => {
                if sh == 2 { center::cover(&p, w, big, 1.0, rad) } else { center::disc(&p, w.center(), half, big, self.spin, 1.0) }
                if sh == 2 { p.rect_filled(w, rad, bl(0.58 * hv)) ; } else { p.circle_filled(w.center(), half, bl(0.6 * hv)); }
                if self.cfg.meq && !none && hv < 0.9 && sh == 2 { self.eq(&p, Rect::from_min_size(w.left_bottom() + vec2(10.0 + rad * 0.3, -24.0 - rad * 0.3), vec2(16.0, 14.0)), tm, playing, 1.0 - hv) }
                if hv > 0.05 && !self.mini_opt {
                    ui.scope(|ui| {
                        ui.set_opacity(hv);
                        let p = ui.painter().clone();
                        let inw = if sh == 4 { w.width() * 0.62 } else { w.width() - 24.0 };
                        mid(&p, pos2(w.center().x, w.top() + w.height() * 0.3), title, b(13.0 * f), Color32::WHITE, inw);
                        self.mini_ctl(ui, pos2(w.center().x, w.center().y + 3.0), k, playing);
                        let vy = w.bottom() - w.height() * 0.22;
                        let vw = inw * if sh == 4 { 0.8 } else { 0.9 };
                        icon(&p, I::Vol, pos2(w.center().x - vw / 2.0 + 6.0, vy), 13.0 * f, wh(0.9));
                        self.volume(ui, Rect::from_min_max(pos2(w.center().x - vw / 2.0 + 20.0, vy - 2.0), pos2(w.center().x + vw / 2.0, vy + 2.0)), vol);
                        if self.cfg.mprog && sh == 2 { self.seek(ui, Rect::from_min_max(pos2(w.left() + 16.0 + rad * 0.3, w.bottom() - 13.0), pos2(w.right() - 16.0 - rad * 0.3, w.bottom() - 10.5)), pos, tr.dur, hot) }
                    });
                }
            }
            _ => {
                let m = 11.0 * f;
                let s = w.width() - 2.0 * m;
                let ir = Rect::from_min_size(w.min + Vec2::splat(m), Vec2::splat(s));
                if sh == 1 { center::cover(&p, ir, big, 1.0, (rad - m).max(6.0)) } else { center::disc(&p, ir.center(), s / 2.0, big, self.spin, 1.0) }
                if self.cfg.meq && !none && sh == 1 { self.eq(&p, Rect::from_min_size(ir.left_bottom() + vec2(10.0, -24.0), vec2(15.0, 13.0)), tm, playing, 1.0) }
                let mut y = ir.bottom() + 7.0 * f;
                put(&p, pos2(ir.left() + 2.0, y), title, b(13.5 * f), wh(e), s);
                y += 18.0 * f;
                if self.cfg.martist { put(&p, pos2(ir.left() + 2.0, y), &tr.artist, rg(12.0 * f), wh(0.8 * e), s); }
                let bot = w.bottom() - 15.0 * f;
                icon(&p, I::Vol, pos2(ir.left() + 10.0, bot - 2.0), 13.0 * f, wh(0.9));
                self.volume(ui, Rect::from_min_max(pos2(ir.left() + 25.0, bot - 4.0), pos2(ir.right() - 8.0, bot)), vol);
                self.mini_ctl(ui, pos2(w.center().x, bot - 24.0 * f), f * 1.05, playing);
                if self.cfg.mprog { self.seek(ui, Rect::from_min_size(pos2(ir.left() + 2.0, y + 19.0 * f), vec2(s - 4.0, 2.5)), pos, tr.dur, hot) }
            }
        }
        if self.mini_opt { return self.mini_opts(ui, w, rad) }
        if hv > 0.05 {
            ui.scope(|ui| {
                ui.set_opacity(hv);
                let p = ui.painter().clone();
                let hit = 22.0 * k.min(1.15);
                let (a, z) = if bar {
                    let pad = if sh == 5 { 5.0 } else { 8.0 };
                    let ir = Rect::from_min_size(w.min + Vec2::splat(pad), Vec2::splat(w.height() - 2.0 * pad));
                    p.rect_filled(ir, if sh == 5 { ir.width() / 2.0 } else { (rad - pad).clamp(3.0, ir.width() / 2.0) }, bl(0.6));
                    let d = if sh == 5 { vec2(8.5 * k, 0.0) } else { vec2(0.0, 11.5 * k) };
                    (ir.center() - d, ir.center() + d)
                } else if sh == 4 {
                    let c = pos2(w.center().x, w.top() + w.height() * 0.13);
                    (c - vec2(14.0, 0.0), c + vec2(14.0, 0.0))
                } else {
                    let c = pos2(w.right() - 20.0 - rad * 0.2, w.top() + 20.0 + rad * 0.2);
                    for q in [c - vec2(28.0, 0.0), c] { p.circle_filled(q, 12.5, bl(0.55)); }
                    (c - vec2(28.0, 0.0), c)
                };
                let s = if sh == 5 { 0.8 } else { 1.0 };
                if self.btn(ui, "opz", I::Dots, a, hit * s, 17.0 * s, "Forma e grandezza") { self.mini_opt = true }
                if self.btn(ui, "ingr", I::Grow, z, hit * s, 14.0 * s, "Torna grande") { self.go_mini(&ctx, false) }
            });
        }
    }
    /// Forma e grandezza, scelte dentro il mini player.
    fn mini_opts(&mut self, ui: &mut Ui, w: Rect, rad: f32) {
        let k = self.sp_from("miniopt", 0.0, 1.0, 22.0);
        let p = ui.painter().clone();
        p.rect_filled(w, rad, Color32::from_rgba_unmultiplied(14, 16, 25, (244.0 * k) as u8));
        let ctx = ui.ctx().clone();
        let wide = w.width() > w.height() * 2.0;
        let c = w.center();
        let mut ch = false;
        let mut spots: Vec<(Pos2, usize)> = vec![];
        let sz;
        if wide {
            sz = (w.width() / 11.6).min(w.height() * 0.62).min(32.0);
            let x0 = c.x - 4.5 * sz - 7.0;
            for i in 0..10 { spots.push((pos2(x0 + i as f32 * sz + if i > 5 { 7.0 } else { 0.0 } + if i > 8 { 7.0 } else { 0.0 }, c.y), i)) }
        } else {
            sz = (w.width() * if self.cfg.mshape == 4 { 0.2 } else { 0.25 }).min(40.0);
            for i in 0..10 {
                let (r, n) = if i < 3 { (0, 3) } else if i < 6 { (1, 3) } else if i < 9 { (2, 3) } else { (3, 1) };
                let j = match r { 0 => i, 1 => i - 3, 2 => i - 6, _ => 0 };
                spots.push((pos2(c.x + (j as f32 - (n - 1) as f32 / 2.0) * (sz + 2.0), c.y + (r as f32 - 1.5) * sz * 0.98), i));
            }
        }
        for (q, i) in spots {
            let q = Rect::from_center_size(q, Vec2::splat(sz * 0.94));
            if i == 9 {
                if self.btn(ui, "fine", I::X, q.center(), sz, 15.0, "") { self.mini_opt = false; self.springs.remove(&Id::new("miniopt")); }
                continue;
            }
            let rs = ui.interact(q, Id::new(("mop", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let on = if i < 6 { self.cfg.mshape == SHAPES[i].0 } else { self.cfg.msize as usize == i - 6 };
            let o = self.sp(("mopo", i), if on { 1.0 } else if rs.hovered() { 0.2 } else { 0.0 }, SNAP);
            p.rect_filled(q, sz * 0.27, wh(o));
            let cc = if on { INK } else { Color32::WHITE };
            let st = Stroke::new(1.7_f32, cc);
            let m = q.center();
            if i < 6 {
                let u = sz / 32.0;
                match SHAPES[i].0 {
                    0 => { p.rect_stroke(Rect::from_center_size(m, vec2(19.0, 8.0) * u), 2.0, st, StrokeKind::Middle); }
                    5 => { p.rect_stroke(Rect::from_center_size(m, vec2(19.0, 9.0) * u), 4.5 * u, st, StrokeKind::Middle); }
                    1 => { p.rect_stroke(Rect::from_center_size(m, vec2(12.0, 18.0) * u), 2.5, st, StrokeKind::Middle); }
                    2 => { p.rect_stroke(Rect::from_center_size(m, vec2(15.0, 15.0) * u), 3.0, st, StrokeKind::Middle); }
                    3 => { p.rect_stroke(Rect::from_center_size(m, vec2(13.0, 19.0) * u), 2.5, st, StrokeKind::Middle); p.circle_stroke(m - vec2(0.0, 2.5 * u), 4.0 * u, st); }
                    _ => { p.circle_stroke(m, 8.5 * u, st); p.circle_filled(m, 2.3 * u, cc); }
                }
                if rs.on_hover_text(SHAPES[i].1).clicked() { self.cfg.mshape = SHAPES[i].0; ch = true }
            } else {
                mid(&p, m, ["S", "M", "L"][i - 6], b(14.0), cc, 30.0);
                if rs.clicked() { self.cfg.msize = (i - 6) as u8; ch = true }
            }
        }
        if ch { self.fit_mini(&ctx) }
    }
}
