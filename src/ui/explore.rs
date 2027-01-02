//! Esplora: novita', artisti, generi e album, a file che scorrono di lato.
use super::*;
const TINT: [[u8; 3]; 9] = [[226, 74, 92], [58, 110, 226], [22, 148, 116], [205, 104, 40], [138, 78, 214], [196, 58, 148], [30, 134, 176], [124, 132, 42], [96, 92, 120]];

impl App {
    pub fn explore_ui(&mut self, ui: &mut Ui, w: Rect, fade: f32, block: bool) {
        let (sh, busy) = { let s = self.c.lock(); (s.explore.clone(), s.explore_busy) };
        // scorre su tutta la finestra, sotto la ricerca e sotto la barra
        let a = w;
        let t0 = self.exp_at.elapsed().as_secs_f32();
        self.busy |= t0 < 1.0;
        let mut u = ui.new_child(UiBuilder::new().max_rect(a).id_salt("esplora"));
        u.set_opacity(fade);
        u.set_clip_rect(a.intersect(ui.clip_rect()));
        if block { u.disable() }
        u.spacing_mut().item_spacing = Vec2::ZERO;
        let ctx = ui.ctx().clone();
        let pad = (w.width() * 0.04).max(28.0);
        let pxs = ((164.0 * ctx.pixels_per_point() / 32.0).ceil() as u32 * 32).min(320); // misura giusta per lo schermo, non di piu'
        let mut open: Option<Pl> = None;
        ScrollArea::vertical().id_salt("esplorav").auto_shrink(false).show(&mut u, |ui| {
            let p = ui.painter().clone();
            ui.add_space(78.0);
            for (si, s) in sh.iter().enumerate() {
                let tiles = s.cards.first().is_some_and(|c| c.uri.starts_with("genere:"));
                let cw = if tiles { 168.0 } else if s.round { 138.0 } else { 158.0 };
                let ch = if tiles { 92.0 } else { cw + 44.0 };
                let (q, _) = ui.allocate_exact_size(vec2(w.width(), ch + 54.0), Sense::hover());
                if !ui.is_rect_visible(q) { continue }
                let q = q.translate(vec2(0.0, snap(&ctx, q.top()) - q.top()));
                let e0 = out((t0 - si as f32 * 0.07) / 0.45);
                drift(going(fade));
                put(&p, pos2(q.left() + pad, q.top() + 6.0), lang::t(&s.title), b(20.0), wh(e0), 400.0);
                drift(false);
                let row = Rect::from_min_max(pos2(q.left(), q.top() + 42.0), pos2(q.right(), q.top() + 48.0 + ch));
                let full = s.cards.len() as f32 * (cw + 14.0) - 14.0;
                let max = (full - (w.width() - 2.0 * pad)).max(0.0);
                let inside = !block && ui.rect_contains_pointer(row);
                // frecce ai lati, oppure rotella con Maiusc, oppure trascina
                let tgt = Id::new(("fila", si));
                let mut to: f32 = ctx.data(|d| d.get_temp(tgt)).unwrap_or(0.0);
                if inside { to -= ctx.input(|i| i.raw_scroll_delta.x + if i.modifiers.shift { i.raw_scroll_delta.y } else { 0.0 }) * 2.0 }
                let so = self.sp(("filax", si), to.clamp(0.0, max), 14.0);
                let slide = self.sp_live(("filax", si));
                let so = if slide { so } else { snap(&ctx, so) };
                let mut hit = None;
                for (i, c) in s.cards.iter().enumerate() {
                    let x = q.left() + pad + i as f32 * (cw + 14.0) - so;
                    if x + cw < w.left() || x > w.right() { continue }
                    let e = out((t0 - si as f32 * 0.07 - (i.min(9) as f32) * 0.035) / 0.42);
                    let r = Rect::from_min_size(pos2(x, row.top() + 4.0 + 16.0 * (1.0 - e)), vec2(cw, ch));
                    let rs = ui.interact(r, Id::new(("esp", si, i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                    let h = self.sp(("esph", si, i), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
                    let k = self.sp(("espk", si, i), if rs.is_pointer_button_down_on() { 0.95 } else { 1.0 + 0.03 * h }, 28.0);
                    drift(slide || going(e));
                    if tiles {
                        let t = TINT[i % TINT.len()];
                        let q = r.scale_from_center(k);
                        let mix = |v: f32| { let a = self.cols[0]; Color32::from_rgb((t[0] as f32 * v * 0.8 + a[0] * 255.0 * 0.15) as u8, (t[1] as f32 * v * 0.8 + a[1] * 255.0 * 0.15) as u8, (t[2] as f32 * v * 0.8 + a[2] * 255.0 * 0.15) as u8).gamma_multiply(e) };
                        p.rect_filled(q, 16.0, mix(0.95 + 0.1 * h));
                        let cl = p.with_clip_rect(q.shrink(1.0).intersect(p.clip_rect()));
                        cl.circle_filled(q.right_bottom() + vec2(-44.0, 2.0) - vec2(3.0, 5.0) * h, 30.0, mix(1.25));
                        cl.circle_filled(q.right_bottom() + vec2(-24.0, -32.0) - vec2(2.0, 4.0) * h, 12.0, mix(0.7));
                        put(&p, q.min + vec2(14.0, 12.0), lang::t(&c.name), b(16.0), wh(e), cw - 26.0);
                    } else {
                        let im = Rect::from_min_size(r.min, Vec2::splat(cw)).scale_from_center(k);
                        shadow(&p, im.shrink(3.0), if s.round { cw / 2.0 } else { 14.0 }, 26, 9, (0.28 + 0.14 * h) * e);
                        let t = self.im.get(&c.img, pxs, self.frame);
                        if s.round { center::circle(&p, im.center(), im.width() / 2.0, t, 0.0, e) } else { pic(&p, im, t, e) }
                        let st = self.c.lock().src_state(c.src());
                        let on = self.sp(("espf", si, i), if st > 0 { 1.0 } else { 0.0 }, 15.0);
                        let h = h.max(on);
                        if h > 0.02 {
                            let c = im.right_bottom() - vec2(28.0, 28.0 - 8.0 * (1.0 - h));
                            if st > 0 {
                                self.busy |= st == 1;
                                let run = st == 1 || self.c.lock().playing;
                                p.extend(loose(&ctx, badge(c, 20.0 * (0.7 + 0.3 * h), h * e, st, if rs.hovered() { 1.0 } else { 0.0 }, if run { ctx.input(|i| i.time) } else { 0.0 }), ctx.pixels_per_point()).into_iter().map(Shape::mesh));
                            } else {
                                p.circle_filled(c, 20.0 * (0.7 + 0.3 * h), self.hot().gamma_multiply(h));
                                icon(&p, I::Play, c, 16.0, INK.gamma_multiply(h));
                            }
                        }
                        if s.round { mid(&p, pos2(r.center().x, r.top() + cw + 19.0), &c.name, b(14.0), wh(e), cw); } else {
                            put(&p, r.min + vec2(2.0, cw + 9.0), &c.name, b(14.0), wh(e), cw - 4.0);
                            put(&p, r.min + vec2(2.0, cw + 28.0), lang::t(&c.sub), rg(12.5), wh(0.72 * e), cw - 4.0);
                        }
                    }
                    drift(false);
                    if rs.clicked() { hit = Some((c.clone(), ui.input(|i| i.pointer.interact_pos()).is_some_and(|m| !tiles && (m - (Rect::from_min_size(r.min, Vec2::splat(cw)).right_bottom() - vec2(28.0, 28.0))).length() < 22.0))) }
                }
                for (i, (on, x, d)) in [(so > 4.0, w.left() + 26.0, -1.0), (so < max - 4.0, w.right() - 26.0, 1.0)].into_iter().enumerate() {
                    let v = self.sp(("freccia", si, i), if on && inside { 1.0 } else { 0.0 }, SNAP);
                    if v < 0.03 { continue }
                    let c = pos2(x, row.top() + if tiles { ch } else { cw } / 2.0 + 4.0);
                    ui.scope(|ui| {
                        ui.set_opacity(v * fade);
                        ui.painter().circle_filled(c, 19.0, Color32::from_rgba_unmultiplied(20, 22, 32, 225));
                        let rs = ui.interact(Rect::from_center_size(c, Vec2::splat(42.0)), Id::new(("frecciab", si, i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                        let o = [vec2(-0.13 * d, -0.28), vec2(0.15 * d, 0.0), vec2(-0.13 * d, 0.28)].map(|v| c + v * 20.0);
                        ui.painter().add(Shape::line(o.to_vec(), Stroke::new(2.2_f32, Color32::WHITE)));
                        if rs.clicked() { to = (to.clamp(0.0, max) + d * (w.width() * 0.7)).clamp(0.0, max); hit = None }
                    });
                }
                ctx.data_mut(|d| d.insert_temp(tgt, to.clamp(0.0, max)));
                if let Some((c, play)) = hit { if play { let st = self.c.lock().src_state(c.src()); match st { 0 => self.c.play_ctx(&c.uri), 1 => {} s => self.c.cmd(Cmd::Play(s == 3)) } } else { open = Some(c) } }
            }
            if sh.is_empty() || busy {
                let (q, _) = ui.allocate_exact_size(vec2(w.width(), 220.0), Sense::hover());
                if busy || !self.c.lock().logged {
                    self.busy = true;
                    let t = ui.input(|i| i.time) as f32;
                    for i in 0..8 {
                        let a = 0.07 + 0.05 * ((t * 3.2 - i as f32 * 0.5).sin() * 0.5 + 0.5);
                        p.rect_filled(Rect::from_min_size(pos2(q.left() + pad + i as f32 * 172.0, q.top() + 42.0), Vec2::splat(158.0)), 12.0, wh(a));
                    }
                } else {
                    mid(&p, q.center(), lang::t("Spotify non risponde adesso"), b(17.0), wh(0.85), 400.0);
                    if ui.put(Rect::from_center_size(q.center() + vec2(0.0, 44.0), vec2(110.0, 38.0)), Button::new(lang::t("Riprova"))).clicked() { self.c.explore() }
                }
            }
            ui.add_space(168.0);
        });
        // in alto e in basso le file svaniscono piano nello sfondo
        let h = w.height();
        ui.painter().with_clip_rect(w).add(fx::veil(&self.fx, w, { let n = if self.nav_y > w.top() + 300.0 { self.nav_y - w.top() } else { h - 150.0 }; [6.0, 92.0, n - 54.0, n - 2.0] }, fade));
        if let Some(c) = open {
            if let Some(g) = c.uri.strip_prefix("genere:") {
                self.q = lang::t(g).to_owned();
                self.filter = 3;
                self.q_at = None;
                self.pan_at = Instant::now();
                self.c.genre(g, self.q.clone());
            } else { self.open_list(c) }
        }
    }
}
