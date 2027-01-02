//! La guida: si apre da sola al primo avvio, poi si riapre da Personalizza > Altro.
use super::*;
/// L'indirizzo che chiede Spotifast: sta nella stessa app della dashboard, accanto al nostro.
const SPOTIFAST: &str = "http://127.0.0.1:8989/login";
const PAGES: usize = 6;
/// La pagina col Client ID: chi l'ha gia' scritto riparte da qui.
pub const LINK: usize = 3;
#[derive(Clone, Copy)]
enum Mark { Ic(I), Num(usize), Ok(bool) }
fn good(cid: &str) -> bool { cid.len() == 32 && cid.bytes().all(|c| c.is_ascii_hexdigit()) }

impl App {
    pub fn guide_open(&mut self) {
        self.open = false;
        self.guide = true;
        self.springs.remove(&Id::new("guida"));
        self.guide_go(0);
    }
    fn guide_go(&mut self, to: usize) {
        let to = to.min(PAGES - 1);
        self.guide_dir = if to < self.step_at { -1.0 } else { 1.0 };
        self.step_at = to;
        for i in 0..12usize { self.springs.remove(&Id::new(("griga", i))); }
    }
    #[cfg(feature = "test")]
    pub fn guide_page(&mut self, i: usize) { self.guide_go(i) }
    fn guide_end(&mut self) {
        self.guide = false;
        self.cfg.toured = true;
        self.guide_logo = None;
        // se torna (accesso tolto o scaduto) riparte da dove serve
        self.step_at = if self.c.api.cid().is_empty() { 0 } else { LINK };
    }
    /// Le righe entrano una dopo l'altra, dal lato verso cui si va.
    fn g_in(&mut self, i: usize) -> f32 {
        let go = i == 0 || self.springs.get(&Id::new(("griga", i - 1))).is_some_and(|s| s.0 > 0.16) || self.cfg.calm;
        self.sp_from(("griga", i), 0.0, if go { 1.0 } else { 0.0 }, SOFT)
    }
    /// Una riga: segno, titolo e spiegazione. Dice dov'e' finita, per metterci accanto altro.
    fn g_row(&mut self, ui: &mut Ui, i: usize, m: Mark, t: &str, d: &str) { self.g_line(ui, i, m, t, d, None); }
    /// La stessa riga con un pulsante in fondo a destra: nome interno, scritta, pieno.
    fn g_line(&mut self, ui: &mut Ui, i: usize, m: Mark, t: &str, d: &str, go: Option<(&'static str, &str, bool)>) -> bool {
        let e = self.g_in(i);
        let hot = self.hot().gamma_multiply(e);
        let p = ui.painter().clone();
        let bw = go.map_or(0.0, |g| lay(&p, lang::t(g.1), b(14.5), wh(1.0), 240.0).size().x + 40.0);
        let all = ui.available_width();
        let w = all - if bw > 0.0 { bw + 14.0 } else { 0.0 };
        let x = if t.is_empty() { None } else { Some(para(&p, lang::t(t), b(15.5), wh(e), w - 50.0)) };
        let y = if d.is_empty() { None } else { Some(para(&p, lang::t(d), rg(14.0), wh(0.8 * e), w - 50.0)) };
        let (hx, hy) = (x.as_ref().map_or(0.0, |x| x.1.y), y.as_ref().map_or(0.0, |y| y.1.y));
        let h = (hx + hy + if hx > 0.0 && hy > 0.0 { 2.0 } else { 0.0 }).max(if bw > 0.0 { 38.0 } else { 32.0 });
        let (q, _) = ui.allocate_exact_size(vec2(all, h), Sense::hover());
        let q = q.translate(vec2(26.0 * (1.0 - e) * self.guide_dir, 0.0));
        drift(going(e));
        let top = if bw > 0.0 && hx == 0.0 { ((h - hy.max(32.0)) / 2.0).max(0.0) } else { 0.0 };
        let c = pos2(q.left() + 17.0, q.top() + top + 16.0);
        match m {
            Mark::Ic(k) => { p.circle_filled(c, 16.0, wh(0.1 * e)); icon(&p, k, c, 18.0, hot) }
            Mark::Num(n) => { p.circle_filled(c, 14.0, hot); mid(&p, c, &n.to_string(), b(14.0), INK.gamma_multiply(e), 24.0); }
            Mark::Ok(on) => {
                // il segno di fatto si disegna da solo quando arriva
                let o = self.sp(("gok", i), if on { 1.0 } else { 0.0 }, 12.0).clamp(0.0, 1.0);
                p.circle_filled(c, 14.0, wh(0.1 * e));
                if o < 0.5 { for k in 0..3 { let a = (ui.input(|i| i.time) as f32 * 2.6 - k as f32 * 0.7).sin() * 0.5 + 0.5; p.circle_filled(c + vec2(k as f32 * 7.0 - 7.0, 0.0), 2.2, wh((0.3 + 0.5 * a) * e)); } }
                if !on { ui.ctx().request_repaint_after(Duration::from_millis(40)) }
                if o > 0.01 {
                    p.circle_filled(c, 14.0 * o, hot);
                    let v = [vec2(-5.5, 0.3), vec2(-1.7, 4.3), vec2(6.0, -4.3)].map(|v| c + v);
                    let (a, z) = ((o * 2.5).min(1.0), ((o - 0.4) / 0.6).clamp(0.0, 1.0));
                    let st = Stroke::new(2.5_f32, INK.gamma_multiply(e));
                    p.line_segment([v[0], v[0] + (v[1] - v[0]) * a], st);
                    if z > 0.0 { p.line_segment([v[1], v[1] + (v[2] - v[1]) * z], st); }
                }
            }
        }
        let mut y0 = q.top() + top + if hy == 0.0 || hx == 0.0 { (32.0 - hx.max(hy)).max(0.0) / 2.0 } else { 0.0 };
        for (s, z) in [x, y].into_iter().flatten() { show_at(&p, s, pos2(q.left() + 50.0, y0)); y0 += z.y + 2.0 }
        drift(false);
        go.is_some_and(|g| self.g_btn(ui, g.0, Rect::from_min_size(pos2(q.right() - bw, q.top() + (h - 38.0) / 2.0), vec2(bw, 38.0)), g.1, g.2, e))
    }
    /// Pulsante pieno o leggero, in un posto preciso.
    fn g_btn(&mut self, ui: &Ui, id: &'static str, r: Rect, t: &str, full: bool, a: f32) -> bool {
        let rs = ui.interact(r, Id::new(id), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let h = self.sp((id, 'h'), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
        let s = self.sp((id, 's'), if rs.is_pointer_button_down_on() { 0.95 } else { 1.0 }, 30.0);
        let p = ui.painter();
        let q = r.scale_from_center(s);
        p.rect_filled(q, q.height() / 2.0, if full { self.hot().gamma_multiply(a) } else { wh((0.1 + 0.1 * h) * a) });
        if full { p.rect_filled(q, q.height() / 2.0, wh(0.22 * h * a)) ; }
        mid(p, q.center(), lang::t(t), b(14.5), if full { INK.gamma_multiply(a) } else { wh(a) }, r.width() - 20.0);
        rs.clicked()
    }
    /// Un pulsante sotto a una riga, allineato al suo testo.
    fn g_under(&mut self, ui: &mut Ui, i: usize, id: &'static str, t: &str, full: bool) -> bool {
        let e = self.g_in(i);
        let w = lay(ui.painter(), lang::t(t), b(14.5), wh(1.0), 320.0).size().x + 44.0;
        let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
        self.g_btn(ui, id, Rect::from_min_size(q.min + vec2(50.0 + 26.0 * (1.0 - e) * self.guide_dir, 0.0), vec2(w, 38.0)), t, full, e)
    }
    /// Un indirizzo da copiare: premi ovunque sulla riga.
    fn g_copy(&mut self, ui: &mut Ui, i: usize, id: &'static str, who: &str, t: &str) {
        let e = self.g_in(i);
        let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
        let q = Rect::from_min_max(q.min + vec2(50.0, 0.0), q.max).translate(vec2(26.0 * (1.0 - e) * self.guide_dir, 0.0));
        let rs = ui.interact(q, Id::new(id), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if rs.clicked() { ui.ctx().copy_text(t.into()); self.springs.insert(Id::new((id, "fatto")), Sp(3.0, 0.0)); }
        let done = self.sp((id, "fatto"), 0.0, 1.4).clamp(0.0, 1.0);
        let h = self.sp((id, 'h'), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
        let p = ui.painter();
        p.rect_filled(q, 14.0, wh((0.07 + 0.07 * h) * e));
        put(p, pos2(q.left() + 14.0, q.center().y - 9.0), who, b(13.5), wh(0.7 * e), 84.0);
        put(p, pos2(q.left() + 100.0, q.center().y - 8.5), t, FontId::monospace(13.0), wh(e), q.width() - 240.0);
        let c = pos2(q.right() - 24.0, q.center().y);
        icon(p, I::Copy, c, 17.0, if done > 0.02 { self.hot().gamma_multiply(e) } else { wh((0.6 + 0.4 * h) * e) });
        let g = lay(p, lang::t("Copiato"), b(13.0), self.hot().gamma_multiply(done * e), 100.0);
        p.galley(pos2(c.x - 18.0 - g.size().x, q.center().y - g.size().y / 2.0), g, Color32::WHITE);
    }
    /// I tasti dell'utente, in due colonne. Premendone uno si accende.
    fn g_keys(&mut self, ui: &mut Ui, i: usize) {
        use crate::keys;
        let e = self.g_in(i);
        let held: Vec<String> = ui.input(|i| i.keys_down.iter().map(|k| keys::name(*k, i.modifiers)).collect());
        let names: Vec<(&str, &str)> = ["play", "next", "prev", "like", "v1", "v2", "v3", "find", "edit", "mini", "full", "hide"].iter().filter_map(|a| keys::ACTS.iter().find(|x| x.0 == *a).map(|x| (x.0, x.1))).collect();
        let rows = names.len().div_ceil(2);
        let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), rows as f32 * 34.0), Sense::hover());
        let cw = q.width() / 2.0;
        drift(going(e));
        for (n, (act, t)) in names.iter().enumerate() {
            let k = keys::of(&self.cfg.keys, act, 0).to_owned();
            let on = self.sp(("gtasto", n), if !k.is_empty() && held.contains(&k) { 1.0 } else { 0.0 }, SNAP);
            let at = q.min + vec2((n / rows) as f32 * cw + 26.0 * (1.0 - e) * self.guide_dir, (n % rows) as f32 * 34.0);
            let cap = Rect::from_min_size(at + vec2(0.0, 2.0 + 1.5 * on), vec2(66.0, 27.0));
            let p = ui.painter();
            p.rect_filled(cap.translate(vec2(0.0, 2.5 - 1.5 * on)), 9.0, bl(0.35 * e));
            p.rect_filled(cap, 9.0, mix_col(wh(0.15 * e), self.hot().gamma_multiply(e), on));
            mid(p, cap.center(), &if k.is_empty() { "—".into() } else { keys::show(&k) }, b(13.0), mix_col(wh(e), INK.gamma_multiply(e), on), 60.0);
            let t = lang::t(t);
            let t = t.chars().next().map_or(String::new(), |c| c.to_uppercase().collect::<String>() + &t[c.len_utf8()..]);
            put(p, pos2(at.x + 78.0, cap.center().y - 9.0), &t, rg(14.0), wh(0.9 * e), cw - 90.0);
        }
        drift(false);
    }

    pub fn guide_ui(&mut self, ui: &mut Ui, w: Rect, ready: bool) {
        let k = self.sp_from("guida", 0.0, 1.0, SOFT);
        // guardato adesso: premendo Invio la casella smette di scrivere, e sembrerebbe un "avanti"
        let typing = ui.ctx().wants_keyboard_input();
        let (busy, msg, online, logged) = { let s = self.c.lock(); (s.logging, s.log_msg.clone(), s.online, s.logged) };
        let (online, demo) = (online && !self.c.is_demo(), self.c.is_demo());
        // la lastra si allunga e si accorcia con quello che c'e' dentro
        let full = (self.guide_h + 196.0).min(w.height() - 32.0);
        let h = self.sp("guidah", full, SOFT);
        let r = Rect::from_center_size(w.center() + vec2(0.0, 16.0 * (1.0 - k)), vec2(640.0_f32.min(w.width() - 32.0), h));
        let p = ui.painter().clone();
        self.glass(&p, r, 32.0, k, 0.36);
        ui.interact(r, Id::new("guidabg"), Sense::click());
        ui.scope(|ui| {
            ui.set_opacity(k);
            let p = ui.painter().clone();
            let (at, hot) = (self.step_at, self.hot());
            // puntini in alto: quello di adesso si allarga; si possono premere
            let n = PAGES as f32;
            let long = r.width() - 68.0 - 96.0;
            let (mut x, mut to) = (r.left() + 34.0, None);
            let small = ((long - 6.0 * (n - 1.0)) * 0.7) / n;
            for i in 0..PAGES {
                let o = self.sp(("gp", i), if i == at { 1.0 } else { 0.0 }, SOFT);
                let f = self.sp(("gf", i), if i <= at { 1.0 } else { 0.0 }, SOFT);
                let q = Rect::from_min_size(pos2(x, r.top() + 34.0), vec2(small + (long - 6.0 * (n - 1.0)) * 0.3 * o, 5.0));
                x = q.right() + 6.0;
                let rs = ui.interact(q.expand2(vec2(3.0, 12.0)), Id::new(("gp", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                p.rect_filled(q, 2.5, wh(0.16 + if rs.hovered() { 0.2 } else { 0.0 }));
                if f > 0.01 { p.rect_filled(Rect::from_min_size(q.min, vec2(q.width() * f.min(1.0), 5.0)), 2.5, hot); }
                if rs.clicked() && i != at { to = Some(i) }
            }
            if self.btn(ui, "cambialingua", I::Globe, pos2(r.right() - if ready { 84.0 } else { 44.0 }, r.top() + 36.0), 38.0, 20.0, "Lingua") { self.cfg.asked = false; self.springs.remove(&Id::new("linguaui")); }
            let mut end = ready && self.btn(ui, "chiudiguida", I::X, pos2(r.right() - 44.0, r.top() + 36.0), 38.0, 17.0, "Fatto");
            // titolo
            let e = self.g_in(0);
            let mut left = r.left() + 34.0 + 26.0 * (1.0 - e) * self.guide_dir;
            drift(going(e));
            if at == 0 {
                let t = self.guide_logo.get_or_insert_with(|| {
                    let i = image::load_from_memory(include_bytes!("../../logo/icona.png")).map(|i| i.thumbnail(128, 128).to_rgba8()).unwrap_or_default();
                    ui.ctx().load_texture("logo", ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i), TextureOptions::LINEAR)
                }).id();
                let s = self.sp_from(("glogo", self.guide_dir > 0.0), 0.5, 1.0, HERO);
                p.image(t, Rect::from_center_size(pos2(left + 20.0, r.top() + 77.0), Vec2::splat(40.0 * s)), uv(), wh(e));
                left += 54.0;
            }
            let title = ["Benvenuto in Nexsfly", "Crea la tua app Spotify", "Installa Spotifast", "Collega Nexsfly", "I comandi", "I tuoi dati"][at];
            put(&p, pos2(left, r.top() + 61.0), lang::t(title), b(26.0), wh(e), r.right() - 34.0 - left);
            drift(false);
            // contenuto: se la finestra e' bassa scorre
            let area = Rect::from_min_max(pos2(r.left() + 34.0, r.top() + 112.0), pos2(r.right() - 24.0, r.bottom() - 76.0));
            let mut u = ui.new_child(UiBuilder::new().max_rect(area).id_salt(("guidasc", at)));
            u.set_clip_rect(area.expand2(vec2(30.0, 2.0)).intersect(ui.clip_rect()));
            let o = ScrollArea::vertical().id_salt(("gsc", at)).auto_shrink([false, true]).show(&mut u, |ui| {
                ui.set_max_width(area.width() - 10.0);
                ui.spacing_mut().item_spacing = vec2(8.0, 13.0);
                match at {
                    0 => {
                        self.g_row(ui, 1, Mark::Ic(I::Cover), "Il tuo Spotify, come piace a te", "Comandi la musica, segui il testo e cambi ogni pezzo della schermata.");
                        self.g_row(ui, 2, Mark::Ic(I::Star), "Serve Spotify Premium", "Spotify permette alle altre app di comandare la musica solo a chi ha Premium.");
                        self.g_row(ui, 3, Mark::Ic(I::User), "Un progetto indipendente", "Nexsfly è gratuito e non è affiliato a Spotify né approvato da Spotify.");
                        self.g_row(ui, 4, Mark::Ic(I::Clock), "Si collega una volta sola", "Crei la tua app Spotify, installi Spotifast e incolli un codice.");
                    }
                    1 => {
                        if self.g_line(ui, 1, Mark::Num(1), "", "Entra col tuo account e premi Create app.", Some(("gdash", "Apri la dashboard", true))) { crate::api::open_url("https://developer.spotify.com/dashboard") }
                        self.g_row(ui, 2, Mark::Num(2), "", "Scrivi un nome e una descrizione a piacere.");
                        self.g_row(ui, 3, Mark::Num(3), "", "In Redirect URI aggiungi tutti e due questi indirizzi:");
                        ui.spacing_mut().item_spacing.y = 6.0;
                        self.g_copy(ui, 3, "guri1", "Nexsfly", crate::api::REDIRECT);
                        self.g_copy(ui, 3, "guri2", "Spotifast", SPOTIFAST);
                        ui.spacing_mut().item_spacing.y = 13.0;
                        self.g_row(ui, 4, Mark::Num(4), "", "Spunta Web API, accetta le condizioni e premi Save.");
                        self.g_row(ui, 5, Mark::Num(5), "", "Copia il Client ID. Il Client secret non serve: non darlo a nessuno.");
                    }
                    2 => {
                        self.g_row(ui, 1, Mark::Ic(I::Vol), "La musica esce da qui", "Spotifast è un altro programma, gratuito e aperto (licenza MIT). Nemmeno lui è di Spotify.");
                        if self.g_line(ui, 2, Mark::Num(1), "", "Scaricalo e installalo.", Some(("gfast", "Scarica Spotifast", !online))) { crate::api::open_url("https://spotifast.rocks/") }
                        self.g_row(ui, 3, Mark::Num(2), "", "Incolla lo stesso Client ID e premi Sign in with Spotify.");
                        self.g_row(ui, 4, Mark::Num(3), "", "Nel menu dei dispositivi, in basso, premi Set up playback here.");
                        self.g_row(ui, 5, Mark::Ok(online), if online { "Spotifast è pronto" } else { "Aspetto Spotifast…" }, if online { "" } else { "Va bene anche l'app di Spotify, ma i comandi sono più lenti." });
                    }
                    3 => {
                        self.g_row(ui, 1, Mark::Ic(I::Key), "Incolla il Client ID", "Sono 32 lettere e numeri: li trovi sulla dashboard, nella tua app.");
                        let e = self.g_in(2);
                        let send = ui.scope(|ui| {
                            ui.multiply_opacity(e);
                            let (q, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
                            let q = Rect::from_min_max(q.min + vec2(50.0, 0.0), q.max);
                            let rs = ui.put(q, TextEdit::singleline(&mut self.cid).desired_width(q.width()).margin(Margin::symmetric(14, 11)).font(TextStyle::Monospace).hint_text("Client ID"));
                            if rs.changed() { self.cid.retain(|c| !c.is_whitespace()); }
                            rs.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
                        }).inner && good(&self.cid);
                        let now = logged && !busy && self.cid == self.c.api.cid();
                        let n = self.cid.chars().count();
                        if busy {
                            if self.g_under(ui, 2, "gstop", "Annulla", false) { self.c.stop_login.store(true, Relaxed) }
                        } else if !now && (self.g_under(ui, 2, "gcoll", "Collega", good(&self.cid)) || send) {
                            if demo { self.logout() }
                            if !self.cfg.toured { self.guide = true }
                            self.c.login(self.cid.clone())
                        }
                        let (t, d) = if now { ("Collegato a Spotify", String::new()) } else if busy { ("Conferma l'accesso nel browser…", String::new()) } else if !msg.is_empty() { ("Non ancora collegato", lang::t(&msg).to_owned()) } else if n > 0 && !good(&self.cid) { ("Non ancora collegato", lang::f("Hai scritto {} caratteri su 32.", &[&n.to_string()])) } else { ("Non ancora collegato", String::new()) };
                        self.g_row(ui, 3, Mark::Ok(now), t, &d);
                        self.g_row(ui, 4, Mark::Ok(online), if online { "Spotifast è pronto" } else { "Aspetto Spotifast…" }, "");
                    }
                    4 => {
                        self.g_keys(ui, 1);
                        self.g_row(ui, 2, Mark::Ic(I::Dots), "Tasto destro su un brano", "Coda, playlist, radio e tutte le altre opzioni.");
                        self.g_row(ui, 3, Mark::Ic(I::Tune), "Personalizza", "Sfondi, scritte, colori e tasti. In Altro riapri questa guida.");
                    }
                    _ => {
                        self.g_row(ui, 1, Mark::Ic(I::Home), "Restano sul tuo PC", "Impostazioni, ascolti e accesso a Spotify, che è salvato cifrato.");
                        self.g_row(ui, 2, Mark::Ic(I::Out), "Escono solo per funzionare", "Spotify riceve i comandi. LRCLIB riceve titolo, artista, album e durata per trovare il testo.");
                        self.g_row(ui, 3, Mark::Ic(I::Radio), "Stanze e Jam", "Partono solo se le apri tu. I messaggi delle stanze sono cifrati.");
                        self.g_row(ui, 4, Mark::Ic(I::Heart), "Niente pubblicità", "Nessun account Nexsfly e nessun dato raccolto da noi.");
                    }
                }
            });
            self.soft_edges(&p, r, Rect::from_min_max(pos2(r.left(), area.top()), pos2(r.right(), area.bottom())), o.state.offset.y, o.state.offset.y + o.inner_rect.height() < o.content_size.y - 1.0, 32.0, k, 0.36);
            if (o.content_size.y - self.guide_h).abs() > 0.5 { self.guide_h = o.content_size.y; self.busy = true }
            // in fondo: indietro, anteprima, avanti
            let y = r.bottom() - 41.0;
            let last = at == PAGES - 1;
            let btn = |x: f32, w: f32| Rect::from_center_size(pos2(x, y), vec2(w, 42.0));
            if at > 0 && self.g_btn(ui, "gind", btn(r.left() + 34.0 + 66.0, 132.0), "Indietro", false, 1.0) { to = Some(at - 1) }
            if !ready && !busy && self.g_btn(ui, "gante", btn(r.center().x, 200.0), "Guarda l'anteprima", false, 0.9) { self.guide_end(); self.cfg.toured = false; self.start_demo() }
            let enter = !typing && ui.input(|i| i.key_pressed(Key::Enter));
            let t = if !last { "Avanti" } else if ready { "Inizia" } else { "Collega Spotify" };
            if self.g_btn(ui, "gava", btn(r.right() - 34.0 - 72.0, 144.0), t, at != LINK || logged, 1.0) || enter {
                if !last { to = Some(at + 1) } else if ready { end = true } else { to = Some(LINK) }
            }
            if ready && ui.input(|i| i.key_pressed(Key::Escape)) { end = true }
            if let Some(i) = to { self.guide_go(i) }
            if end { self.guide_end() }
        });
    }
}
