//! Modifica di foto, GIF e video da tenere come sfondo.
use super::*;
const LOOKS: &[(&str, [f32; 6])] = &[
    // luce, contrasto, saturazione, sfocatura, tinta, bordi scuri
    ("Originale", [1.0, 1.0, 1.0, 0.0, 0.0, 0.0]),
    ("Cinema", [0.92, 1.14, 0.9, 0.0, 0.12, 0.45]),
    ("Notte", [0.6, 1.1, 0.7, 0.0, 0.25, 0.5]),
    ("Bianco e nero", [1.0, 1.15, 0.0, 0.0, 0.0, 0.3]),
    ("Vivo", [1.05, 1.1, 1.5, 0.0, 0.0, 0.1]),
    ("Sbiadito", [1.1, 0.78, 0.7, 0.0, 0.05, 0.1]),
    ("Sogno", [1.08, 0.92, 1.15, 5.0, 0.1, 0.2]),
    ("Colori del brano", [1.0, 1.1, 1.0, 0.0, 0.85, 0.2]),
];
impl App {
    pub fn editor_ui(&mut self, ui: &mut Ui, w: Rect) {
        let Some(mut m) = self.edit.clone() else { return };
        let k = self.sp_from("editor", 0.0, 1.0, SOFT);
        let info = self.vid.as_ref().map(|(_, p)| (p.info().dur, p.pos()));
        let h = if info.is_some() { 300.0 } else { 232.0 };
        let r = Rect::from_center_size(pos2(w.center().x, w.bottom() - h / 2.0 - 20.0 + 30.0 * (1.0 - k)), vec2((w.width() - 40.0).min(940.0), h));
        // trascina l'immagine per spostarla, rotella per ingrandirla
        let bg = ui.interact(w, Id::new("edbg"), Sense::click_and_drag());
        if bg.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            let d = bg.drag_delta();
            m.x -= d.x / w.width() / m.zoom * if m.flip { -1.0 } else { 1.0 };
            m.y -= d.y / w.height() / m.zoom;
        } else if bg.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
            let d = ui.input(|i| i.raw_scroll_delta.y);
            if d != 0.0 { m.zoom = (m.zoom * (1.0 + d.signum() * 0.07)).clamp(1.0, 5.0) }
        }
        let lim = (0.5 - 0.5 / m.zoom).max(0.0) + 0.25;
        m.x = m.x.clamp(-lim, lim);
        m.y = m.y.clamp(-lim, lim);
        let p = ui.painter().clone();
        let hint = Rect::from_center_size(pos2(w.center().x, w.top() + 42.0), vec2(430.0, 40.0));
        self.glass(&p, hint, 20.0, k, 0.1);
        mid(&p, hint.center(), lang::t("Trascina per spostare, rotella per ingrandire"), rg(14.0), wh(k), 410.0);
        ui.interact(r, Id::new("edpan"), Sense::click());
        self.glass(&p, r, 30.0, k, 0.24);
        let hot = self.hot();
        let (mut done, mut stop) = (false, false);
        let mut u = ui.new_child(UiBuilder::new().max_rect(r.shrink2(vec2(24.0, 18.0))).id_salt("editor"));
        u.set_opacity(k);
        put(&p, r.min + vec2(24.0, 18.0), &m.name(), b(17.0), wh(k), r.width() - 300.0);
        {
            let bw = 92.0;
            let y = r.top() + 30.0;
            for (i, (t, main)) in [("Fatto", true), ("Annulla", false)].iter().enumerate() {
                let q = Rect::from_center_size(pos2(r.right() - 24.0 - bw / 2.0 - i as f32 * (bw + 8.0), y), vec2(bw, 36.0));
                let rs = u.interact(q, Id::new(("edb", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let s = self.sp(("edbs", i), if rs.is_pointer_button_down_on() { 0.95 } else { 1.0 }, 30.0);
                p.rect_filled(q.scale_from_center(s), 18.0, if *main { hot } else { wh(if rs.hovered() { 0.22 } else { 0.13 }) });
                mid(&p, q.center(), lang::t(t), b(14.0), if *main { INK } else { Color32::WHITE }, bw);
                if rs.clicked() { if *main { done = true } else { stop = true } }
            }
        }
        u.add_space(38.0);
        if let Some((dur, pos)) = info {
            // linea del tempo con inizio e fine trascinabili
            let (q, _) = u.allocate_exact_size(vec2(r.width() - 48.0, 46.0), Sense::hover());
            let t = Rect::from_min_size(q.min + vec2(10.0, 4.0), vec2(q.width() - 20.0, 34.0));
            let d = dur.max(0.1);
            let end = if m.end <= 0.0 { d } else { m.end.min(d) };
            let xs = |s: f32| t.left() + t.width() * (s / d).clamp(0.0, 1.0);
            let rs = u.interact(t, Id::new("edt"), Sense::click_and_drag());
            p.rect_filled(t, 10.0, wh(0.12));
            p.rect_filled(Rect::from_min_max(pos2(xs(m.start), t.top()), pos2(xs(end), t.bottom())), 10.0, hot.gamma_multiply(0.35));
            if let (true, Some(mp)) = (rs.dragged() || rs.clicked(), rs.interact_pointer_pos()) { if let Some((_, pl)) = &self.vid { pl.seek(((mp.x - t.left()) / t.width() * d).clamp(0.0, d)) } }
            for (i, v) in [m.start, end].into_iter().enumerate() {
                let c = Rect::from_center_size(pos2(xs(v), t.center().y), vec2(12.0, 42.0));
                let hr = u.interact(c.expand(5.0), Id::new(("edh", i)), Sense::drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
                if let (true, Some(mp)) = (hr.dragged(), hr.interact_pointer_pos()) {
                    let s = ((mp.x - t.left()) / t.width() * d).clamp(0.0, d);
                    if i == 0 { m.start = s.min(end - 0.3).max(0.0) } else { m.end = if s > d - 0.05 { 0.0 } else { s.max(m.start + 0.3) } }
                }
                p.rect_filled(c, 5.0, Color32::WHITE);
                p.rect_filled(Rect::from_center_size(c.center(), vec2(2.0, 14.0)), 1.0, bl(0.5));
            }
            p.rect_filled(Rect::from_center_size(pos2(xs(pos), t.center().y), vec2(2.5, 34.0)), 1.0, Color32::WHITE);
            u.horizontal(|ui| {
                ui.label(format!("{:.1} / {:.1} s", end - m.start, d));
                ui.add_space(10.0);
                let mut s = (m.speed * 4.0).round() as i32;
                if chips(ui, &mut s, &[(1, "¼×"), (2, "½×"), (4, "1×"), (6, "1,5×"), (8, "2×")]) { m.speed = s as f32 / 4.0 }
            });
            u.add_space(2.0);
        }
        u.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            for (n, v) in LOOKS {
                let on = [m.bright, m.contrast, m.sat, m.blur, m.tint, m.vign] == *v;
                if chip(ui, on, n) { [m.bright, m.contrast, m.sat, m.blur, m.tint, m.vign] = *v }
            }
        });
        u.add_space(4.0);
        u.columns(3, |c| {
            slide_s(&mut c[0], &mut m.bright, 0.2, 1.8, 1.0, "Luce");
            slide_s(&mut c[0], &mut m.contrast, 0.4, 1.8, 1.0, "Contrasto");
            slide_s(&mut c[1], &mut m.sat, 0.0, 2.0, 1.0, "Colore");
            slide_s(&mut c[1], &mut m.tint, 0.0, 1.0, 0.0, "Tinta brano");
            slide_s(&mut c[2], &mut m.blur, 0.0, 20.0, 0.0, "Sfoca");
            slide_s(&mut c[2], &mut m.vign, 0.0, 1.0, 0.0, "Bordi scuri");
        });
        u.horizontal(|ui| {
            if ui.button(lang::t("Specchia")).clicked() { m.flip ^= true }
            if ui.button(lang::t("Ricomincia")).clicked() { m = Media { path: m.path.clone(), vign: 0.0, ..Default::default() } }
        });
        if done {
            if let Some(x) = self.cfg.media.iter_mut().find(|x| x.path == m.path) { *x = m.clone() }
            self.c.lock().say("Sfondo salvato");
        }
        if done || stop { self.edit = None; self.springs.remove(&Id::new("editor")); } else { self.edit = Some(m) }
        self.toast(&p, Rect::from_min_max(w.min, pos2(w.right(), r.top() + 100.0)));
    }
}
fn slide_s(ui: &mut Ui, v: &mut f32, lo: f32, hi: f32, def: f32, t: &str) {
    let w = ui.available_width() - 10.0;
    let (r, _) = ui.allocate_exact_size(vec2(w, 27.0), Sense::hover());
    let p = ui.painter().clone();
    put(&p, pos2(r.left(), r.center().y - 9.0), crate::lang::t(t), rg(13.5), Color32::WHITE, 92.0);
    let s = Rect::from_min_max(pos2(r.left() + 96.0, r.center().y - 2.5), pos2(r.right() - 8.0, r.center().y + 2.5));
    let rs = ui.interact(s.expand2(vec2(8.0, 10.0)), ui.id().with(t), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
    if let (true, Some(m)) = (rs.dragged() || rs.clicked(), rs.interact_pointer_pos()) { *v = lo + (hi - lo) * ((m.x - s.left()) / s.width()).clamp(0.0, 1.0) }
    if rs.double_clicked() { *v = def }
    let x = s.left() + s.width() * ((*v - lo) / (hi - lo)).clamp(0.0, 1.0);
    p.rect_filled(s, 2.5, wh(0.22));
    p.rect_filled(Rect::from_min_max(s.min, pos2(x, s.bottom())), 2.5, Color32::WHITE);
    p.circle_filled(pos2(x, s.center().y), if rs.hovered() || rs.dragged() { 8.5 } else { 7.0 }, Color32::WHITE);
}
