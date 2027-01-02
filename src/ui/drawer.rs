//! Pannello Personalizza.
use super::*;

pub const TABS: [(usize, &str); 9] = [(0, "Temi"), (1, "Sfondo"), (7, "Effetti"), (2, "Scritte"), (3, "Schermo"), (4, "Mini"), (8, "Tasti"), (6, "Suono"), (5, "Altro")];

const TAB_IC: [I; 9] = [I::Star, I::Cover, I::Smart, I::Word, I::Full, I::Mini, I::Key, I::Vol, I::Dots];
/// I colori che fanno riconoscere i temi pronti, nell'ordine di `THEMES`.
const PALS: [[u32; 3]; 12] = [[0xffb36b, 0xd8607a, 0x5a4fcf], [0xff4d5e, 0xffb02e, 0x3a1030], [0xff3fb4, 0x35e0ff, 0x3b1a78], [0x9fb4cc, 0x4f6a8c, 0x1d2836], [0xb48cff, 0x5668ff, 0x12103a], [0xff8a3d, 0x3ec6ff, 0xffe14d], [0xf3c6d3, 0xb98ad6, 0x5d4a8a], [0xffd23f, 0xff5a1f, 0x7a1010], [0xffffff, 0xb0deff, 0x5c8fc4], [0x2fe07a, 0x128a45, 0x06180d], [0x5dffc0, 0x3f9bff, 0x7b4dff], [0xffd6e4, 0xff8fb0, 0xb0486e]];

impl App {
    pub fn drawer_ui(&mut self, ui: &mut Ui, w: Rect) {
        let k = self.sp("cassetto", if self.open { 1.0 } else { 0.0 }, if self.open { 16.0 } else { 26.0 });
        // le anteprime stanno in memoria solo mentre si guardano
        let need = self.open && matches!(self.tab, 1 | 7);
        if need != self.sheet.0 {
            self.sheet = (need, None);
            let tx = self.bg.0.clone();
            if need { self.c.job(move |_| if let Ok(i) = image::load_from_memory(fx::SHEET) { let i = i.to_rgba8(); let _ = tx.send(Bg::Sheet((i.width() as usize, i.height() as usize, i.into_raw()))); }) }
        }
        if !self.looks.is_empty() && !self.modify && !(self.open && self.tab == 2) { self.looks.clear() }
        self.hub.watch(self.open && self.tab == 8);
        if !self.open && self.learn.take().is_some() { self.hub.learn(false) }
        if k < 0.01 { return }
        let r = Rect::from_min_size(pos2(w.right() - 424.0 + 90.0 * (1.0 - k), w.top() + 14.0), vec2(410.0, w.height() - 28.0));
        ui.interact(r, Id::new("cassettobg"), Sense::click());
        let p = ui.painter().clone();
        self.glass(&p, r, 30.0, k, 0.34);
        let hot = self.hot();
        let mut ui = ui.new_child(UiBuilder::new().max_rect(r.shrink2(vec2(20.0, 16.0))).id_salt("cassetto"));
        ui.set_opacity(k);
        ui.set_clip_rect(r.shrink(2.0));
        if !self.open { ui.disable() }
        if self.open && k > 0.9 && self.out_click(&ui, r) { self.open = false }
        ui.visuals_mut().selection.bg_fill = hot;
        ui.add_space(2.0);
        ui.label(RichText::new(lang::t("Personalizza")).font(b(23.0)));
        if self.btn(&ui, "xcassetto", I::X, pos2(r.right() - 34.0, r.top() + 34.0), 34.0, 17.0, "") { self.open = false }
        // sempre in vista: da qui si sposta ogni pezzo
        if self.stage != Stage::Back {
            let t = lang::t("Modifica la schermata");
            let g = lay(&p, t, b(13.0), INK.gamma_multiply(k), 190.0);
            let q = Rect::from_min_max(pos2(r.right() - 62.0 - g.size().x - 38.0, r.top() + 18.0), pos2(r.right() - 62.0, r.top() + 50.0));
            let rs = ui.interact(q, Id::new("vaimodifica"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let h = self.sp("vaimodificah", if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
            p.rect_filled(q.scale_from_center(1.0 + 0.02 * h), 16.0, hot.gamma_multiply(k));
            icon(&p, I::Pen, pos2(q.left() + 18.0, q.center().y), 14.0, INK.gamma_multiply(k));
            p.galley(pos2(q.left() + 30.0, q.center().y - g.size().y / 2.0), g, INK);
            if rs.clicked() { self.start_modify(); return }
        }
        ui.add_space(4.0);
        let mut t = self.tab;
        self.tabs(&mut ui, &mut t, hot);
        if t == 6 && self.tab != 6 { self.snd = None; self.c.sound_load() }
        if t == 5 && self.tab != 5 { self.auto = crate::pc::auto() }
        self.tab = t;
        ui.add_space(4.0);
        let o = ScrollArea::vertical().id_salt(("tab", self.tab, self.sub)).auto_shrink(false).show(&mut ui, |ui| {
            ui.set_width(362.0);
            self.update_ui(ui, hot);
            match self.tab { 0 => self.t_themes(ui, hot), 1 => self.t_back(ui, hot), 7 => self.t_effects(ui, hot), 2 => self.t_text(ui, hot), 3 => self.t_screen(ui, hot), 4 => self.t_mini(ui, hot), 8 => self.t_keys(ui, hot), 6 => self.t_sound(ui, hot), _ => self.t_more(ui, hot) }
            // ogni sezione si puo' azzerare da sola
            if self.tab != 6 || self.c.lock().sound.is_some() {
                ui.add_space(18.0);
                let n = lang::t(TABS.iter().find(|t| t.0 == self.tab).map_or("", |t| t.1));
                if plain_button(ui, &lang::f("Ripristina {}", &[n])) { self.ask = Some(Ask::Tab(self.tab)) }
            }
            ui.add_space(20.0);
        });
        let (off, all, area) = (o.state.offset.y, o.content_size.y, o.inner_rect);
        self.soft_edges(&p, r, area, off, all - off > area.height() + 2.0, 30.0, k, 0.34);
    }
    /// Le sezioni: tre per riga, tutte della stessa misura, con il loro disegno.
    fn tabs(&mut self, ui: &mut Ui, cur: &mut usize, hot: Color32) {
        let (all, _) = ui.allocate_exact_size(vec2(ui.available_width(), 3.0 * 38.0 + 2.0 * 6.0), Sense::hover());
        let p = ui.painter().clone();
        let cw = (all.width() - 12.0) / 3.0;
        for (i, (v, t)) in TABS.iter().enumerate() {
            let q = Rect::from_min_size(all.min + vec2((i % 3) as f32 * (cw + 6.0), (i / 3) as f32 * 44.0), vec2(cw, 38.0));
            let rs = ui.interact(q, Id::new(("sezione", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let h = self.sp(("sezioneh", i), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
            let o = self.sp(("sezioneo", i), if *cur == *v { 1.0 } else { 0.0 }, SNAP);
            p.rect_filled(q, 13.0, wh(0.09 + 0.08 * h));
            p.rect_filled(q, 13.0, hot.gamma_multiply(o));
            let c = if *cur == *v { INK } else { Color32::WHITE };
            icon(&p, TAB_IC[i], pos2(q.left() + 19.0, q.center().y), 15.0, c);
            put(&p, pos2(q.left() + 35.0, q.center().y - 9.0), lang::t(t), b(13.5), c, cw - 41.0);
            if rs.clicked() { *cur = *v }
        }
    }
    /// Versione nuova: un pulsante solo, in cima a ogni scheda.
    fn update_ui(&mut self, ui: &mut Ui, hot: Color32) {
        let Some(n) = self.c.lock().upd.clone() else { return };
        ui.add_space(6.0);
        match n.got {
            Some(g) => {
                let (q, _) = ui.allocate_exact_size(vec2(360.0, 42.0), Sense::hover());
                let p = ui.painter().clone();
                p.rect_filled(q, 21.0, wh(0.12));
                let k = self.sp("scarica", g, 9.0);
                p.with_clip_rect(Rect::from_min_size(q.min, vec2(q.width() * k, q.height())).intersect(p.clip_rect())).rect_filled(q, 21.0, hot.gamma_multiply(0.55));
                mid(&p, q.center(), &lang::f("Scarico… {}%", &[&((g * 100.0) as u32).to_string()]), b(14.5), Color32::WHITE, 300.0);
                self.busy = true;
            }
            None => {
                if big_button(ui, &lang::f("Aggiorna alla {}", &[&n.ver]), hot) { self.cfg.save(); crate::upd::install(&self.c) }
                ui.label(RichText::new(lang::t(if n.err { "Non sono riuscito a scaricarla: riprova tra poco" } else { "Si chiude, si aggiorna e si riapre da sola." })).color(wh(0.75)));
            }
        }
    }
    fn t_themes(&mut self, ui: &mut Ui, hot: Color32) {
        ui.add_space(6.0);
        if big_button(ui, "Sorprendimi", hot) { self.surprise() }
        head(ui, "Pronti");
        let (all, _) = ui.allocate_exact_size(vec2(360.0, THEMES.len().div_ceil(2) as f32 * 54.0 - 6.0), Sense::hover());
        let p = ui.painter().clone();
        for (i, t) in THEMES.iter().enumerate() {
            let q = Rect::from_min_size(all.min + vec2((i % 2) as f32 * 183.0, (i / 2) as f32 * 54.0), vec2(177.0, 48.0));
            let rs = ui.interact(q, Id::new(("tema", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let h = self.sp(("temah", i), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
            p.rect_filled(q, 14.0, wh(0.09 + 0.09 * h));
            for (j, c) in PALS[i % PALS.len()].iter().enumerate().rev() {
                let c = Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, *c as u8);
                p.circle(pos2(q.left() + 21.0 + j as f32 * (10.0 + 1.5 * h), q.center().y), 10.0, c, Stroke::new(1.0_f32, bl(0.3)));
            }
            put(&p, pos2(q.left() + 60.0, q.center().y - 9.5), lang::t(t), b(14.0), Color32::WHITE, 110.0);
            if rs.clicked() { self.cfg.theme(theme(i)) }
        }
        head(ui, "I tuoi");
        let mut del = None;
        for i in 0..self.cfg.mine.len() {
            ui.horizontal(|ui| {
                if self.ren.as_ref().is_some_and(|r| r.0 == i) {
                    // nome in modifica: Invio o un clic fuori lo salva, Esc lascia quello di prima
                    let Some((_, t, fresh)) = &mut self.ren else { return };
                    let id = Id::new("nomestile");
                    let te = ui.add_sized([318.0, 38.0], TextEdit::singleline(t).id(id).horizontal_align(Align::Center).vertical_align(Align::Center).char_limit(40).margin(Margin::symmetric(12, 9)));
                    if std::mem::take(fresh) {
                        te.request_focus();
                        let mut st = text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
                        st.cursor.set_char_range(Some(text::CCursorRange::two(text::CCursor::new(0), text::CCursor::new(t.chars().count()))));
                        st.store(ui.ctx(), id);
                    } else if te.lost_focus() {
                        let n = t.trim().to_owned();
                        if !n.is_empty() && !ui.input(|i| i.key_pressed(Key::Escape)) { self.cfg.mine[i].0 = n }
                        self.ren = None;
                    }
                } else {
                    let (n, j) = self.cfg.mine[i].clone();
                    if ui.add_sized([230.0, 38.0], Button::new(&n).truncate()).on_hover_cursor(CursorIcon::PointingHand).clicked() { self.cfg.wear(&j); }
                    let r = ui.add_sized([38.0, 38.0], Button::new("")).on_hover_cursor(CursorIcon::PointingHand);
                    icon(ui.painter(), I::Out, r.rect.center(), 15.0, Color32::WHITE);
                    if r.on_hover_text(lang::t("Copia il codice da mandare")).clicked() {
                        ui.ctx().copy_text(Cfg::code(&n, &j));
                        self.c.lock().say("Codice dello stile copiato: incollalo in un messaggio");
                    }
                    let r = ui.add_sized([38.0, 38.0], Button::new("")).on_hover_cursor(CursorIcon::PointingHand);
                    icon(ui.painter(), I::Pen, r.rect.center(), 15.0, Color32::WHITE);
                    if r.on_hover_text(lang::t("Rinomina")).clicked() { self.ren = Some((i, n, true)) }
                }
                let r = ui.add_sized([38.0, 38.0], Button::new("")).on_hover_cursor(CursorIcon::PointingHand);
                icon(ui.painter(), I::X, r.rect.center(), 15.0, Color32::WHITE);
                if r.on_hover_text(lang::t("Elimina")).clicked() { del = Some(i) }
            });
        }
        if let Some(i) = del { self.cfg.mine.remove(i); self.ren = None; }
        if plain_button(ui, "Salva lo stile di adesso") {
            let n = (1..).find(|n| !self.cfg.mine.iter().any(|m| m.0 == lang::f("Mio {}", &[&n.to_string()]))).unwrap_or(1);
            let n = lang::f("Mio {}", &[&n.to_string()]);
            self.cfg.mine.push((n.clone(), self.cfg.look()));
            // appena salvato puoi gia' scrivergli il nome
            self.ren = Some((self.cfg.mine.len() - 1, n, true));
        }
        if plain_button(ui, "Incolla il codice di un amico") { self.paste = Some(Instant::now()); ui.ctx().send_viewport_cmd(ViewportCommand::RequestPaste) }
        head(ui, "Colori");
        switch(ui, &mut self.cfg.auto, "Prendi i colori dalla copertina", hot);
        ui.horizontal(|ui| { ui.label(lang::t("Colore scelto da te")); if ui.color_edit_button_srgb(&mut self.cfg.accent).changed() { self.cfg.auto = false } });
        head(ui, "Vetro");
        slide(ui, &mut self.cfg.clear, 0.0, 1.0, 0.7, "Trasparenza");
        slide(ui, &mut self.cfg.blur, 0.0, 1.0, 0.6, "Sfocatura");
    }
    fn t_back(&mut self, ui: &mut Ui, _hot: Color32) {
        head(ui, "Immagine");
        let mut v = if self.cfg.scene.is_empty() { self.cfg.bg as i32 } else { -1 };
        if chips(ui, &mut v, &[(0, "Copertina"), (1, "Foto artista"), (2, "Foto o video mio")]) {
            if v == 2 && self.cfg.media.is_empty() { self.pick() } else {
                self.cfg.bg = v as u8;
                self.cfg.scene.clear();
                if v == 1 { self.c.job(|c| c.artist()) }
            }
        }
        if !self.cfg.media.is_empty() {
            ui.add_space(4.0);
            let (mut del, mut ed) = (None, None);
            let list: Vec<String> = self.cfg.media.iter().map(|m| m.path.clone()).collect();
            for row in list.iter().enumerate().collect::<Vec<_>>().chunks(3) {
                let (q, _) = ui.allocate_exact_size(vec2(360.0, 76.0), Sense::hover());
                for (k, (i, path)) in row.iter().enumerate() {
                    let c = Rect::from_min_size(q.min + vec2(k as f32 * 120.0, 0.0), vec2(114.0, 70.0));
                    let rs = ui.interact(c, Id::new(("mio", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                    let on = self.cfg.bg == 2 && self.cfg.scene.is_empty() && self.cfg.cur == *i;
                    let t = self.poster(path);
                    let p = ui.painter().clone();
                    match t { Some(t) => { p.add(epaint::RectShape::filled(c, 12.0, Color32::WHITE).with_texture(t, uv())); } None => { p.rect_filled(c, 12.0, wh(0.1)); } }
                    if video::is_video(std::path::Path::new(path)) { icon(&p, I::Play, c.left_bottom() + vec2(15.0, -15.0), 12.0, Color32::WHITE) }
                    if on { p.rect_stroke(c, 12.0, Stroke::new(3.0_f32, Color32::WHITE), StrokeKind::Outside); }
                    let h = self.sp(("mioh", *i), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
                    if h > 0.02 {
                        p.rect_filled(c, 12.0, bl(0.45 * h));
                        mid(&p, c.center(), if on { lang::t("Modifica") } else { lang::t("Usa") }, b(13.0), wh(h), 100.0);
                    }
                    let x = Rect::from_center_size(c.right_top() + vec2(-13.0, 13.0), Vec2::splat(22.0));
                    let xr = ui.interact(x, Id::new(("miox", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                    if h > 0.02 || xr.hovered() { p.circle_filled(x.center(), 11.0, bl(0.7)); icon(&p, I::X, x.center(), 13.0, Color32::WHITE) }
                    if xr.on_hover_text(lang::t("Togli")).clicked() { del = Some(*i) } else if rs.clicked() {
                        if on { ed = Some(*i) } else { self.cfg.bg = 2; self.cfg.cur = *i; self.cfg.scene.clear() }
                    }
                }
            }
            if let Some(i) = del { self.cfg.media.remove(i); let c = &mut self.cfg.cur; if i < *c { *c -= 1 } else if i == *c { *c = 0 } if self.cfg.media.is_empty() && self.cfg.bg == 2 { self.cfg.bg = 0 } }
            if let Some(i) = ed { self.edit = self.cfg.media.get(i).cloned(); self.open = false }
        }
        if plain_button(ui, "Carica foto, GIF o video") { self.pick() }
        slide(ui, &mut self.cfg.dark, 0.0, 1.0, 0.3, "Scurisci");
        head(ui, "Animazioni");
        slide(ui, &mut self.cfg.speed, 0.1, 3.0, 1.0, "Velocità");
        slide(ui, &mut self.cfg.dens, 0.1, 1.0, 0.6, "Quantità");
        self.fx_tiles(ui, false);
    }
    /// Gli effetti cadono sopra a qualunque sfondo.
    fn t_effects(&mut self, ui: &mut Ui, hot: Color32) {
        ui.add_space(4.0);
        ui.label(RichText::new(lang::t("Si aggiungono sopra allo sfondo scelto.")).color(wh(0.75)));
        slide(ui, &mut self.cfg.ospeed, 0.1, 3.0, 1.0, "Velocità");
        slide(ui, &mut self.cfg.odens, 0.1, 1.0, 0.6, "Quantità");
        switch(ui, &mut self.cfg.ohome, "Animazioni ed effetti anche nella home", hot);
        self.fx_tiles(ui, true);
    }
    fn fx_tiles(&mut self, ui: &mut Ui, over: bool) {
        let mut cats: Vec<&str> = vec!["Tutte", "Preferite"];
        if !over { for f in FXS { if !f.over && !cats.contains(&f.cat) { cats.push(f.cat) } } }
        ui.add_space(4.0);
        let mut c = self.cat.min(cats.len() - 1);
        let o: Vec<(usize, &str)> = cats.iter().copied().enumerate().collect();
        chips(ui, &mut c, &o);
        self.cat = c;
        ui.add_space(6.0);
        let (cw, ch) = (118.0, 92.0);
        // la prima casella toglie quello che c'e'
        let none = usize::MAX;
        let v: Vec<usize> = (if c == 0 { Some(none) } else { None }).into_iter().chain((0..FXS.len()).filter(|i| FXS[*i].over == over && match c { 0 => true, 1 => self.cfg.fav.iter().any(|f| f == FXS[*i].id), _ => FXS[*i].cat == cats[c] })).collect();
        if c == 1 && v.is_empty() { ui.label(lang::t("Premi la stella su un'animazione per ritrovarla qui.")); }
        let sheet = self.sheet.1.as_ref().map(|t| t.id());
        let rows = FXS.len().div_ceil(fx::COLS) as f32;
        for row in v.chunks(3) {
            let (q, _) = ui.allocate_exact_size(vec2(360.0, ch), Sense::hover());
            if !ui.is_rect_visible(q) { continue }
            for (i, k) in row.iter().enumerate() {
                let (id, name) = if *k == none { ("", "Nessuna") } else { (FXS[*k].id, FXS[*k].name) };
                let c = Rect::from_min_size(q.min + vec2(i as f32 * (cw + 3.0), 0.0), vec2(cw, ch));
                let on = if over { self.cfg.over == id } else { self.cfg.scene == id };
                let rs = ui.interact(c, Id::new(("fx", over, id)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let st = Rect::from_center_size(c.right_top() + vec2(-16.0, 16.0), Vec2::splat(24.0));
                let sr = ui.interact(st, Id::new(("fxs", id)), if *k == none { Sense::hover() } else { Sense::click() });
                let hv = rs.hovered() || sr.hovered();
                let h = self.sp(("fxh", over, id), if hv { 1.0 } else { 0.0 }, SNAP);
                let p = ui.painter().clone();
                if on || h > 0.01 { p.rect_filled(c, 14.0, if on { Color32::WHITE } else { wh(0.14 * h) }); }
                let t = Rect::from_min_size(c.min + vec2(4.0, 4.0), vec2(cw - 8.0, ch - 28.0));
                if *k == none {
                    p.rect_filled(t, 5.0, if on { bl(0.08) } else { wh(0.06) });
                    icon(&p, I::None, t.center(), 24.0, if on { INK } else { wh(0.7) });
                } else {
                    // ferma: un'immagine gia' pronta. Si muove davvero solo quella sotto il mouse, cosi' l'elenco scorre liscio
                    if let Some(s) = sheet {
                        let (x, y) = ((*k % fx::COLS) as f32, (*k / fx::COLS) as f32);
                        let e = vec2(0.5 / 1440.0, 0.5 / 840.0);
                        p.add(epaint::RectShape::filled(t, 5.0, Color32::WHITE).with_texture(s, Rect::from_min_max(pos2(x / fx::COLS as f32, y / rows) + e, pos2((x + 1.0) / fx::COLS as f32, (y + 1.0) / rows) - e)));
                    } else { p.rect_filled(t, 5.0, Color32::from_rgb(20, 24, 38)); }
                    let (tm, rolling) = ui.input(|i| (i.time, i.smooth_scroll_delta.y != 0.0 || i.raw_scroll_delta.y != 0.0));
                    let since = ui.ctx().data_mut(|d| { let v = d.get_temp_mut_or(Id::new("fxsopra"), (String::new(), 0.0f64)); if hv && (v.0 != id || rolling) { *v = (id.to_owned(), tm) } if v.0 == id { v.1 } else { f64::MAX } });
                    if hv && tm - since > 0.35 { p.add(fx::thumb(&self.fx, t, *k)); self.busy = true } else if hv { ui.ctx().request_repaint_after(Duration::from_millis(60)) }
                }
                mid(&p, pos2(c.center().x, c.bottom() - 13.0), lang::t(name), rg(12.5), if on { INK } else { Color32::WHITE }, cw - 8.0);
                let fav = *k != none && self.cfg.fav.iter().any(|x| x == id);
                if *k != none && (fav || h > 0.02) { p.circle_filled(st.center(), 11.0, bl(0.55 * h.max(fav as u8 as f32))); icon(&p, I::Star, st.center(), 15.0, if fav { Color32::from_rgb(255, 214, 90) } else { wh(h) }) }
                if sr.clicked() {
                    if fav { self.cfg.fav.retain(|x| x != id) } else { self.cfg.fav.push(id.into()) }
                } else if rs.clicked() {
                    let cur = if over { &mut self.cfg.over } else { &mut self.cfg.scene };
                    *cur = if on { String::new() } else { id.into() };
                }
            }
        }
    }
    fn t_text(&mut self, ui: &mut Ui, hot: Color32) {
        ui.add_space(4.0);
        let mut s = if self.cfg.view > 0 { self.cfg.view as usize - 1 } else { self.sub.min(1) };
        if self.word_or_text(ui, &mut s, hot) { self.cfg.view = s as u8 + 1; self.view_at = Instant::now(); self.home = self.home && !self.started }
        self.sub = s;
        self.txt_opts(ui, hot);
    }
    /// La scelta piu' importante: due riquadri grandi, ognuno fa vedere com'e'.
    fn word_or_text(&mut self, ui: &mut Ui, v: &mut usize, hot: Color32) -> bool {
        head(ui, "Come vuoi vedere il testo?");
        ui.add_space(3.0);
        let (all, _) = ui.allocate_exact_size(vec2(360.0, 176.0), Sense::hover());
        let p = ui.painter().clone();
        let old = *v;
        for (i, (t, d)) in [("Parola", "Una parola alla volta, enorme"), ("Testo", "Tutte le righe, che scorrono")].into_iter().enumerate() {
            let q = Rect::from_min_size(all.min + vec2(i as f32 * 184.0, 0.0), vec2(176.0, 176.0));
            let rs = ui.interact(q, Id::new(("modotesto", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let h = self.sp(("modotestoh", i), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
            let o = self.sp(("modotestoo", i), if old == i { 1.0 } else { 0.0 }, SNAP);
            p.rect_filled(q, 20.0, wh(0.08 + 0.05 * h));
            p.rect_filled(q, 20.0, hot.gamma_multiply(0.2 * o));
            // anteprima
            let s = Rect::from_min_size(q.min + vec2(10.0, 10.0), vec2(156.0, 88.0));
            p.rect_filled(s, 13.0, bl(0.34));
            if i == 0 { mid(&p, s.center(), lang::t("Parola"), b(32.0), Color32::WHITE, 144.0); } else {
                for (j, l) in [0.62, 0.86, 0.74, 0.5].into_iter().enumerate() {
                    let y = s.top() + 17.0 + j as f32 * 18.0;
                    let on = j == 1;
                    p.rect_filled(Rect::from_min_size(pos2(s.left() + 14.0, y - if on { 4.5 } else { 3.5 }), vec2(128.0 * l, if on { 9.0 } else { 7.0 })), 4.0, if on { Color32::WHITE } else { wh(0.34) });
                }
            }
            put(&p, pos2(q.left() + 14.0, q.top() + 106.0), lang::t(t), b(18.0), Color32::WHITE, 118.0);
            let g = p.layout(lang::t(d).to_owned(), rg(12.5), wh(0.78), 150.0);
            p.galley(pos2(q.left() + 14.0, q.top() + 131.0), g, Color32::WHITE);
            if o > 0.01 {
                p.rect_stroke(q, 20.0, Stroke::new(2.5_f32, hot.gamma_multiply(o)), StrokeKind::Inside);
                let c = pos2(q.right() - 24.0, q.top() + 118.0);
                p.circle_filled(c, 11.0 * o, hot);
                p.add(Shape::line([vec2(-4.5, 0.3), vec2(-1.2, 3.6), vec2(4.8, -3.6)].map(|d| c + d * o).to_vec(), Stroke::new(2.0_f32, INK)));
            }
            if rs.clicked() { *v = i }
        }
        ui.add_space(4.0);
        *v != old
    }
    /// Le scritte, dall'alto: stili pronti, aspetto, animazione, lettere latine, tempo.
    pub fn txt_opts(&mut self, ui: &mut Ui, hot: Color32) {
        let word = self.sub == 0;
        if !word {
            head(ui, "Stile");
            chips(ui, &mut self.cfg.spot, &[(false, "Mio"), (true, "Come Spotify")]);
            if self.cfg.spot { ui.label(RichText::new(lang::t("Sfondo pieno col colore del brano e righe grandi, come nell'app di Spotify.")).color(wh(0.75))); }
        }
        let spot = !word && self.cfg.spot;
        if !spot { self.ready_looks(ui, word) }
        let t = if word { &mut self.cfg.word } else { &mut self.cfg.text };
        head(ui, "Aspetto");
        if !spot {
            field(ui, "Carattere", |ui| {
                let name = if t.file.is_empty() { lang::t(word::FONTS[t.font as usize % word::FONTS.len()].0).to_owned() } else { lang::f("Mio: {}", &[&std::path::Path::new(&t.file).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()]) };
                // dentro una riga centrata la tendina scende di qualche punto: le si da' un posto suo
                ui.allocate_ui_with_layout(vec2(212.0, 32.0), Layout::top_down(Align::Min), |ui| ComboBox::from_id_salt("carattere").width(212.0).height(340.0).truncate().selected_text(name).show_ui(ui, |ui| {
                    for (i, f) in word::FONTS.iter().enumerate() {
                        if ui.selectable_label(t.file.is_empty() && t.font as usize == i, lang::t(f.0)).clicked() { t.font = i as u8; t.file.clear() }
                    }
                    ui.separator();
                    if ui.selectable_label(!t.file.is_empty(), lang::t("Usa un carattere mio (.ttf, .otf)")).clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter(lang::t("Caratteri"), &["ttf", "otf", "ttc"]).pick_file() { t.file = p.to_string_lossy().into_owned() }
                    }
                }));
            });
        }
        if spot { slide(ui, &mut t.size, 0.5, 1.8, 1.0, "Grandezza"); } else { slide(ui, &mut t.size, 0.4, if word { 1.6 } else { 1.8 }, 1.0, "Grandezza"); }
        if !spot {
            field(ui, "Colori", |ui| {
                for (k, c, n) in [(0, Color32::WHITE, "Bianco"), (1, hot, "Dalla copertina")] { if swatch(ui, t.col == k, c, n) { t.col = k } }
                if swatch(ui, t.col == 2, rgb(t.rgb), "Mio") { t.col = 2 }
                ui.spacing_mut().interact_size = vec2(38.0, 26.0);
                if ui.color_edit_button_srgb(&mut t.rgb).on_hover_text(lang::t("Scegli il colore")).changed() { t.col = 2 }
            });
        }
        field(ui, "Posizione", |ui| for (k, n) in [(0, "Sinistra"), (1, "Al centro"), (2, "Destra")] { if aligned(ui, t.al == k, k, n) { t.al = k } });
        if !spot { slide(ui, &mut t.glow, 0.0, 1.0, if word { 0.35 } else { 0.0 }, "Bagliore"); }
        if !word {
            slide(ui, &mut t.reach, 0.5, 2.0, 1.0, "Righe che si vedono");
            if !spot { slide(ui, &mut t.dim, 0.1, 0.9, 0.5, "Righe spente"); }
        }
        if !spot {
            switch(ui, &mut t.upper, "Tutto maiuscolo", hot);
            head(ui, "Animazione");
            if word {
                if chips(ui, &mut self.cfg.phrase, &[(false, "Una parola alla volta"), (true, "Una frase alla volta")]) { self.word_at.0 = usize::MAX }
                ui.add_space(6.0);
                ui.label(RichText::new(lang::t("Entrata")).font(rg(14.0)));
                if chips(ui, &mut t.fx, &[(0, "Pop"), (1, "Sali"), (2, "Sfuma"), (3, "Rimbalza"), (4, "Zoom"), (6, "Lettere"), (7, "Onda"), (8, "Cadono"), (9, "Scrivi"), (5, "Nessuna")]) { self.word_at.0 = usize::MAX }
                switch(ui, &mut self.cfg.skip, "Salta cori e suoni tra parentesi", hot);
            } else {
                chips(ui, &mut t.fx, &[(0, "Riga intera"), (1, "Parola per parola"), (2, "Sfuma lontano")]);
            }
        }
        // in altri alfabeti: come si legge. Si fa sul PC
        head(ui, "Sotto al testo");
        chips(ui, &mut self.cfg.tr, &[(0, "Niente"), (2, "Lettere latine")]);
        if self.cfg.tr != 0 {
            ui.push_id("sotto", |ui| slide(ui, &mut self.cfg.trs, 0.4, 1.0, 0.62, "Grandezza"));
            ui.label(RichText::new(lang::t("Per le canzoni in altri alfabeti. Non c'è per arabo, ebraico, thai e ideogrammi giapponesi.")).color(wh(0.75)));
        }
        self.sync_ui(ui);
    }
    /// Stili pronti: ogni casella e' gia' scritta con il suo carattere e il suo colore.
    fn ready_looks(&mut self, ui: &mut Ui, word: bool) {
        head(ui, "Pronti");
        self.looks.resize_with(LOOKS.len(), Default::default);
        let ppp = ui.ctx().pixels_per_point();
        let hot = self.hot();
        for (ri, row) in LOOKS.chunks(3).enumerate() {
            let (q, _) = ui.allocate_exact_size(vec2(360.0, 58.0), Sense::hover());
            if !ui.is_rect_visible(q) { continue }
            for (i, l) in row.iter().enumerate() {
                let n = ri * 3 + i;
                let c = Rect::from_min_size(q.min + vec2(i as f32 * 121.0, 0.0), vec2(116.0, 54.0));
                let rs = ui.interact(c, Id::new(("pronto", n)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let on = if word { &self.cfg.word } else { &self.cfg.text }.is(l, word) && (word || !self.cfg.spot);
                let h = self.sp(("prontoh", n), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
                let k = self.sp(("prontok", n), if rs.is_pointer_button_down_on() { 0.95 } else { 1.0 }, 30.0);
                let p = ui.painter().clone();
                let r = c.scale_from_center(k);
                p.rect_filled(r, 14.0, bl(0.28));
                p.rect_filled(r, 14.0, wh(0.06 + 0.08 * h));
                if on { p.rect_stroke(r, 14.0, Stroke::new(2.0_f32, Color32::WHITE), StrokeKind::Inside); }
                let t = lang::t(l.0);
                let t = if l.4 { t.to_uppercase() } else { t.to_owned() };
                let col = match l.2 { 1 => hot, 2 => rgb(l.3), _ => Color32::WHITE };
                let w = &mut self.looks[n];
                w.set(ui.ctx(), l.1, "", &t, 27.0 * ppp, 98.0 * ppp, l.5 > 0.01, "");
                w.paint(&p, ppp, r.center(), k, col, ui.opacity(), (if l.2 == 0 { hot } else { col }, l.5 * 1.5), |_, _| (Vec2::ZERO, 1.0, 1.0));
                if rs.clicked() {
                    if word { self.cfg.word.look(l, true) } else { self.cfg.text.look(l, false); self.cfg.spot = false }
                    self.word_at.0 = usize::MAX; // l'entrata nuova si vede subito
                }
            }
        }
    }
    fn sync_ui(&mut self, ui: &mut Ui) {
        head(ui, "Tempo");
        let sure = self.c.lock().lyr.as_ref().map(|l| l.iter().any(|l| l.sure));
        if let Some(sure) = sure { ui.label(RichText::new(lang::t(if sure { "Tempi veri, parola per parola" } else { "Tempi stimati: ci sono solo le righe" })).color(if sure { self.hot() } else { wh(0.9) })); }
        ui.label(RichText::new(lang::t("Si sincronizza da solo. Se una canzone è sfasata, correggila qui.")).color(wh(0.75)));
        ui.horizontal(|ui| {
            if ui.button(lang::t("Prima")).clicked() { self.cfg.shift += 50 }
            if ui.button(lang::t("Dopo")).clicked() { self.cfg.shift -= 50 }
            ui.label(format!("{:+.2} s", self.cfg.shift as f32 / 1000.0));
            if self.cfg.shift != 0 && ui.button(lang::t("Azzera")).clicked() { self.cfg.shift = 0 }
        });
    }
    fn t_screen(&mut self, ui: &mut Ui, hot: Color32) {
        ui.add_space(4.0);
        ui.label(RichText::new(lang::t("Sposta, allarga o nascondi ogni pezzo. Ctrl Z annulla.")).color(wh(0.75)));
        head(ui, "Barra di riproduzione");
        chips(ui, &mut self.cfg.dockl, &[(0, "Comandi al centro"), (1, "Comandi a sinistra")]);
        switch(ui, &mut self.cfg.dmodes, "Casuale e ripeti", hot);
        switch(ui, &mut self.cfg.dglass, "Fondo di vetro", hot);
        head(ui, "Al centro");
        let o: Vec<(u8, &str)> = center::WHAT.iter().enumerate().map(|(i, w)| (i as u8, w.0)).collect();
        if chips(ui, &mut self.cfg.what, &o) { self.cfg.view = 0; self.view_at = Instant::now() }
        slide(ui, &mut self.cfg.csize, 0.4, 1.35, 1.0, "Grandezza");
        head(ui, "Colonne");
        switch(ui, &mut self.cfg.lists, "Playlist", hot);
        switch(ui, &mut self.cfg.queue, "Coda", hot);
        switch(ui, &mut self.cfg.swap, "Scambia i lati", hot);
        chips(ui, &mut self.cfg.lstyle, &[(1, "Oblique"), (0, "Dritte"), (2, "Senza sfondo")]);
        if self.cfg.lstyle == 1 { slide(ui, &mut self.cfg.tilt, 0.0, 38.0, 20.0, "Inclinazione"); }
        ui.label(RichText::new(lang::t("La larghezza si cambia in Modifica la schermata. Ctrl e rotella per ingrandire le righe.")).color(wh(0.75)));
        head(ui, "Scaffale delle playlist");
        slide(ui, &mut self.cfg.ctilt, 0.0, 60.0, 34.0, "Angolo");
        head(ui, "Comportamento");
        switch(ui, &mut self.cfg.hide, "Nascondi tutto se non muovo il mouse", hot);
        switch(ui, &mut self.cfg.calm, "Riduci i movimenti", hot);
    }
    fn t_mini(&mut self, ui: &mut Ui, hot: Color32) {
        ui.add_space(6.0);
        if big_button(ui, "Apri il mini player", hot) { self.go_mini(&ui.ctx().clone(), true) }
        head(ui, "Forma");
        chips(ui, &mut self.cfg.mshape, &[(0, "Barra"), (5, "Pillola"), (1, "Scheda"), (2, "Quadrato"), (3, "Vinile"), (4, "Solo disco")]);
        head(ui, "Grandezza");
        chips(ui, &mut self.cfg.msize, &[(0, "Piccolo"), (1, "Medio"), (2, "Grande")]);
        head(ui, "Sfondo");
        chips(ui, &mut self.cfg.mbg, &[(0, "Copertina"), (1, "Colori"), (2, "Scuro"), (4, "Trasparente"), (3, "Mio")]);
        field(ui, "Colore mio", |ui| { ui.spacing_mut().interact_size = vec2(38.0, 26.0); if ui.color_edit_button_srgb(&mut self.cfg.mcol).changed() { self.cfg.mbg = 3 } });
        slide(ui, &mut self.cfg.mround, 0.0, 1.0, 0.45, "Rotondità");
        switch(ui, &mut self.cfg.martist, "Artista", hot);
        switch(ui, &mut self.cfg.mprog, "Avanzamento", hot);
        switch(ui, &mut self.cfg.meq, "Barrette animate", hot);
    }
    /// Audio: le voci sono quelle del programma da cui esce la musica.
    fn t_sound(&mut self, ui: &mut Ui, hot: Color32) {
        use crate::sound::*;
        let (cur, busy, dev, vol, sh, rp) = { let s = self.c.lock(); (s.sound.clone(), s.sound_busy, s.devices.clone(), s.vol, s.shuf, s.rep) };
        head(ui, "Dove suona");
        for (id, n, on) in &dev {
            if chip(ui, *on, n) && !on { self.c.transfer(id.clone()) }
        }
        if plain_button(ui, "Aggiorna l'elenco") { self.c.sound_load() }
        if cfg!(windows) && plain_button(ui, "Uscita audio di Windows") { crate::api::open_url("ms-settings:apps-volume") }
        head(ui, "Sul tuo account");
        let mut v = vol / 100.0;
        if slide(ui, &mut v, 0.0, 1.0, 0.6, "Volume") { self.c.cmd(Cmd::Vol((v * 100.0) as u8)) }
        let mut m = sh;
        if chips(ui, &mut m, &[(0, "In ordine"), (1, "Casuale"), (2, "Intelligente")]) { self.c.shuffle(m) }
        let mut m = rp;
        if chips(ui, &mut m, &[(0, "Non ripetere"), (1, "Ripeti tutto"), (2, "Ripeti il brano")]) { self.c.cmd(Cmd::Rep(m)) }
        let Some(cur) = cur else { ui.label(lang::t("Apri Spotifast almeno una volta per cambiare qualità ed equalizzatore.")); return };
        let mut s = self.snd.clone().unwrap_or_else(|| cur.clone());
        head(ui, "Qualità");
        chips(ui, &mut s.rate, &[(96, "Bassa"), (160, "Normale"), (320, "Molto alta")]);
        switch(ui, &mut s.norm, "Stesso volume per tutti i brani", hot);
        switch(ui, &mut s.gap, "Brani attaccati, senza pause", hot);
        switch(ui, &mut s.auto, "Continua con brani simili alla fine", hot);
        switch(ui, &mut s.mono, "Audio mono", hot);
        slide(ui, &mut s.bal, -1.0, 1.0, 0.0, "Bilanciamento");
        head(ui, "Equalizzatore");
        switch(ui, &mut s.eq, "Acceso", hot);
        let (q, _) = ui.allocate_exact_size(vec2(356.0, 168.0), Sense::hover());
        let p = ui.painter().clone();
        let al = if s.eq { 1.0 } else { 0.5 };
        p.rect_filled(q, 16.0, wh(0.07));
        p.hline(q.x_range().shrink(12.0), q.top() + 74.0, Stroke::new(1.0_f32, wh(0.14)));
        let pt = |i: usize, v: f32| pos2(q.left() + 26.0 + i as f32 * 33.8, q.top() + 74.0 - v / 12.0 * 58.0);
        let mut line = vec![];
        for i in 0..10 {
            let k = self.sp(("eqb", i), s.bands[i], 24.0);
            line.push(pt(i, k));
        }
        for w in line.windows(2) {
            // curva morbida tra un punto e l'altro
            let d = vec2((w[1].x - w[0].x) * 0.5, 0.0);
            p.add(epaint::CubicBezierShape::from_points_stroke([w[0], w[0] + d, w[1] - d, w[1]], false, Color32::TRANSPARENT, Stroke::new(2.5_f32, hot.gamma_multiply(al))));
        }
        for i in 0..10 {
            let c = Rect::from_center_size(pos2(line[i].x, q.top() + 74.0), vec2(33.0, 140.0));
            let rs = ui.interact(c, Id::new(("eq", i)), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeVertical);
            if let (true, Some(m)) = (rs.dragged() || rs.clicked(), rs.interact_pointer_pos()) { s.bands[i] = ((q.top() + 74.0 - m.y) / 58.0 * 12.0).clamp(-12.0, 12.0); s.eq = true }
            if rs.double_clicked() { s.bands[i] = 0.0 }
            p.circle_filled(line[i], if rs.hovered() || rs.dragged() { 8.0 } else { 6.0 }, wh(al));
            mid(&p, pos2(line[i].x, q.bottom() - 13.0), HZ[i], rg(11.5), wh(0.7), 40.0);
        }
        ui.add_space(4.0);
        let mut pr = PRESETS.iter().position(|p| p.1 == s.bands).unwrap_or(99);
        let o: Vec<(usize, &str)> = PRESETS.iter().enumerate().map(|(i, p)| (i, p.0)).collect();
        if chips(ui, &mut pr, &o) { s.bands = PRESETS[pr].1; s.eq = pr > 0 }
        slide(ui, &mut s.pre, -12.0, 12.0, 0.0, "Guadagno");
        ui.add_space(6.0);
        if busy { ui.label(lang::t("Riavvio Spotifast…")); } else if s != cur {
            if big_button(ui, "Applica", hot) { self.c.sound_apply(s.clone()) }
            ui.label(RichText::new(lang::t("La musica si ferma qualche secondo: Spotifast si riavvia da solo.")).color(wh(0.75)));
        }
        self.snd = if s == cur { None } else { Some(s) };
    }
    fn t_more(&mut self, ui: &mut Ui, hot: Color32) {
        if let Some(mut on) = self.auto {
            ui.add_space(4.0);
            if switch(ui, &mut on, "Avvia insieme al PC", hot) { crate::pc::set_auto(on); self.auto = crate::pc::auto() }
        }
        head(ui, "Versione");
        ui.label(concat!("Nexsfly ", env!("CARGO_PKG_VERSION")));
        if crate::upd::on() && self.c.lock().upd.is_none() && plain_button(ui, "Cerca aggiornamenti") { self.c.update_check(true) }
        head(ui, "Lingua");
        let cur = lang::LANGS.iter().find(|l| l.0 == self.cfg.lang).map_or(if self.cfg.lang == "it" { lang::t("Italiano") } else { lang::t("Come Windows") }, |l| l.1);
        ComboBox::from_id_salt("lingua").width(340.0).height(340.0).selected_text(lang::t(cur)).show_ui(ui, |ui| {
            ui.selectable_value(&mut self.cfg.lang, String::new(), lang::t("Come Windows"));
            ui.selectable_value(&mut self.cfg.lang, "it".to_owned(), "Italiano");
            for l in lang::LANGS { ui.selectable_value(&mut self.cfg.lang, l.0.to_owned(), l.1); }
        });
        head(ui, "Prestazioni");
        switch(ui, &mut self.cfg.fps60, "Massima fluidità", hot);
        switch(ui, &mut self.cfg.save_bg, "Rallenta quando uso un altro programma", hot);
        switch(ui, &mut self.cfg.stop_pause, "Ferma quando la musica è in pausa", hot);
        switch(ui, &mut self.cfg.batt, "Risparmia quando va a batteria", hot);
        chips(ui, &mut self.cfg.quality, &[(0.4, "Leggera"), (0.7, "Media"), (1.0, "Nitida")]);
        head(ui, "Generale");
        if plain_button(ui, "Riapri la guida") { self.guide_open() }
        let on = self.c.lock().online;
        ui.label(if self.c.is_demo() { lang::t("Anteprima con canzoni inventate") } else if on { lang::t("Spotifast collegato: comandi diretti dal PC") } else { lang::t("Spotifast non risponde: uso i server di Spotify, più lenti") });
        if plain_button(ui, "Chiudi tutto") { self.ask = Some(Ask::Quit) }
        if plain_button(ui, "Torna allo stile iniziale") { self.ask = Some(Ask::All) }
        if plain_button(ui, if self.c.is_demo() { lang::t("Collega Spotify") } else { lang::t("Esci da Spotify") }) { if self.c.is_demo() { self.logout() } else { self.ask = Some(Ask::Logout) } }
    }
    pub fn logout(&mut self) {
        self.open = false;
        self.home = true;
        self.c.room_leave();
        let demo = self.c.demo.swap(false, Relaxed);
        if !demo { self.c.api.logout() }
        let mut st = self.c.lock();
        st.logged = demo && self.c.api.logged();
        st.playing = false;
        st.started = false;
        st.tr = Track::default();
        st.pls.clear();
        st.queue.clear();
        if st.logged { self.c.job(|c| c.playlists()) }
    }
    /// Tasti: per ogni azione una casella per la tastiera e una per controller, pulsantiere e MIDI.
    fn t_keys(&mut self, ui: &mut Ui, hot: Color32) {
        use crate::keys;
        ui.add_space(4.0);
        ui.label(RichText::new(lang::t("Clicca una casella e premi un tasto. Esc annulla.")).color(wh(0.75)));
        let (w1, w2) = (84.0, 58.0);
        let (q, _) = ui.allocate_exact_size(vec2(360.0, 26.0), Sense::hover());
        let p = ui.painter().clone();
        icon(&p, I::Key, pos2(q.right() - w2 - 6.0 - w1 / 2.0, q.center().y), 19.0, wh(0.7));
        icon(&p, I::Pad, pos2(q.right() - w2 / 2.0, q.center().y), 19.0, wh(0.7));
        for (act, name, _) in keys::ACTS {
            let (q, _) = ui.allocate_exact_size(vec2(360.0, 34.0), Sense::hover());
            if !ui.is_rect_visible(q) { continue }
            let p = ui.painter().clone();
            let t = lang::t(name);
            let t = t.chars().next().map_or(String::new(), |c| c.to_uppercase().collect::<String>() + &t[c.len_utf8()..]);
            put(&p, pos2(q.left(), q.center().y - 9.0), &t, rg(13.5), Color32::WHITE, 360.0 - w1 - w2 - 16.0);
            for dev in 0..2 {
                let c = if dev == 0 { Rect::from_min_size(pos2(q.right() - w2 - 6.0 - w1, q.top() + 1.0), vec2(w1, 32.0)) } else { Rect::from_min_size(pos2(q.right() - w2, q.top() + 1.0), vec2(w2, 32.0)) };
                let rs = ui.interact(c, Id::new(("tasto", act, dev)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                let k = keys::of(&self.cfg.keys, act, dev).to_owned();
                let on = self.learn == Some((act, dev));
                let xr = Rect::from_center_size(pos2(c.right() - 13.0, c.center().y), Vec2::splat(22.0));
                let xs = (!k.is_empty() && !on && ui.rect_contains_pointer(c)).then(|| ui.interact(xr, Id::new(("tastox", act, dev)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand));
                let h = self.sp(("tastoh", act, dev), if rs.hovered() || xs.is_some() { 1.0 } else { 0.0 }, SNAP);
                p.rect_filled(c, 10.0, if k.is_empty() { wh(0.05 + 0.08 * h) } else { wh(0.13 + 0.08 * h) });
                if on {
                    let a = 0.6 + 0.4 * (ui.input(|i| i.time) as f32 * 5.0).sin();
                    p.rect_stroke(c, 10.0, Stroke::new(2.0_f32, hot.gamma_multiply(a)), StrokeKind::Inside);
                    self.busy = true;
                    mid(&p, c.center(), lang::t("Premi…"), b(13.0), hot, c.width() - 8.0);
                } else if k.is_empty() { icon(&p, I::Plus, c.center(), 13.0, wh(0.3 + 0.5 * h)); } else {
                    mid(&p, c.center() - vec2(if xs.is_some() { 8.0 } else { 0.0 }, 0.0), &keys::show(&k), b(13.0), Color32::WHITE, c.width() - if xs.is_some() { 34.0 } else { 10.0 });
                }
                if let Some(x) = xs {
                    icon(&p, I::X, xr.center(), 12.0, wh(if x.hovered() { 1.0 } else { 0.6 }));
                    if x.clicked() { keys::set(&mut self.cfg.keys, act, dev, ""); continue }
                }
                if rs.clicked() { self.learn = if on { None } else { Some((act, dev)) }; self.hub.learn(!on) }
            }
        }
        head(ui, "Dispositivi");
        let devs = self.hub.devs.lock().unwrap().clone();
        for d in &devs {
            let (q, _) = ui.allocate_exact_size(vec2(360.0, 28.0), Sense::hover());
            icon(ui.painter(), I::Pad, pos2(q.left() + 12.0, q.center().y), 19.0, hot);
            put(ui.painter(), pos2(q.left() + 32.0, q.center().y - 9.0), d, rg(14.0), Color32::WHITE, 320.0);
        }
        if devs.is_empty() { ui.label(RichText::new(lang::t("Collega un controller o una tastiera MIDI: appare qui da solo.")).color(wh(0.75))); }
        ui.add_space(4.0);
        switch(ui, &mut self.cfg.kglob, "Anche quando uso un altro programma", hot);
        ui.label(RichText::new(lang::t("In sottofondo servono combinazioni con Ctrl o Alt, tasti F o multimediali.")).color(wh(0.75)));
    }
    fn pick(&mut self) {
        if let Some(f) = rfd::FileDialog::new().add_filter("Foto, GIF e video", &["jpg", "jpeg", "png", "webp", "gif", "mp4", "mov", "m4v", "webm", "mkv", "avi", "wmv"]).pick_file() { self.add_media(f.to_string_lossy().into_owned()) }
    }
    pub fn add_media(&mut self, path: String) {
        let ext = std::path::Path::new(&path).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if !["jpg", "jpeg", "png", "webp"].contains(&ext.as_str()) && !video::is_video(std::path::Path::new(&path)) {
            self.c.lock().say("Questo file non va bene: usa JPG, PNG, GIF o MP4");
            return;
        }
        let i = self.cfg.media.iter().position(|m| m.path == path).unwrap_or_else(|| { self.cfg.media.push(Media { path, ..Default::default() }); self.cfg.media.len() - 1 });
        self.cfg.cur = i;
        self.cfg.bg = 2;
        self.cfg.scene.clear();
        self.edit = self.cfg.media.get(i).cloned();
        self.open = false;
        self.pop = Pop::No;
    }
}
