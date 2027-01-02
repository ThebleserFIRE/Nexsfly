//! Spiegazioni brevi e domande di conferma.
use super::*;
pub const HOME: &[(&str, &str)] = &[
    ("Playlist", "Rotella per girare le copertine, clic per aprire."),
    ("Esplora", "I tuoi artisti, le novità e i generi."),
    ("Cerca", "Scrivi in alto. Tasto destro su un brano per le opzioni."),
    ("Home", "La casa in alto apre e chiude questa schermata."),
];
pub const ROOM: &[(&str, &str)] = &[
    ("Crea una stanza", "Premi Crea una stanza: gli altri vedranno il tuo nome di Spotify."),
    ("Copia il codice", "Manda il codice agli amici: lo incollano qui e premono Entra."),
    ("Nella stanza", "Sentite la stessa canzone nello stesso istante, ognuno dal suo Spotify."),
    ("Comandi", "Tutti possono cambiare brano, riempire la coda e far partire le proprie playlist. Chi ha creato la stanza decide cosa permettere, in Impostazioni."),
    ("Esci dalla stanza", "Se esce chi l'ha creata, la stanza si chiude."),
];
impl App {
    /// Passi numerati, uno sotto l'altro.
    pub fn steps(&mut self, ui: &mut Ui, v: &[(&str, &str)]) {
        let hot = self.hot();
        for (i, (t, d)) in v.iter().enumerate() {
            let w = ui.available_width();
            let p = ui.painter().clone();
            let g = p.layout(lang::t(d).to_owned(), rg(13.5), wh(0.82), w - 44.0);
            let (q, _) = ui.allocate_exact_size(vec2(w, g.size().y + 27.0), Sense::hover());
            let c = q.min + vec2(14.0, 15.0);
            p.circle_filled(c, 13.0, hot.gamma_multiply(ui.opacity()));
            mid(&p, c, &(i + 1).to_string(), b(13.5), INK, 20.0);
            put(&p, q.min + vec2(40.0, 2.0), lang::t(t), b(15.0), Color32::WHITE, w - 44.0);
            p.galley(q.min + vec2(40.0, 22.0), g, Color32::WHITE);
        }
    }
    /// Domanda al centro: cosa succede, due pulsanti.
    pub fn ask_ui(&mut self, ui: &mut Ui, w: Rect) {
        let Some(a) = self.ask else { self.springs.remove(&Id::new("chiedi")); return };
        let k = self.sp_from("chiedi", 0.0, 1.0, 26.0);
        let (t, d, yes) = match a {
            Ask::Tab(i) => (lang::f("Ripristina {}", &[lang::t(drawer::TABS.iter().find(|t| t.0 == i).map_or("", |t| t.1))]), "Solo questa sezione torna come all'inizio.", "Ripristina"),
            Ask::All => (lang::t("Torna allo stile iniziale").to_owned(), "Tutto torna come all'inizio. Foto, video e stili salvati restano.", "Ripristina"),
            Ask::Quit => (lang::t("Chiudi tutto").to_owned(), "La musica si ferma e si chiudono Nexsfly e Spotifast.", "Chiudi tutto"),
            Ask::Logout => (lang::t("Esci da Spotify").to_owned(), "Poi dovrai rifare l'accesso.", "Esci da Spotify"),
        };
        let all = ui.interact(w, Id::new("chiedifondo"), Sense::click_and_drag());
        let p = ui.painter().clone();
        p.rect_filled(w, 0.0, bl(0.45 * k));
        let g = p.layout(lang::t(d).to_owned(), rg(14.5), wh(0.85 * k), 332.0);
        let r = Rect::from_center_size(w.center(), vec2(388.0, 136.0 + g.size().y)).scale_from_center(0.94 + 0.06 * k);
        ui.interact(r, Id::new("chiedibg"), Sense::click());
        self.glass(&p, r, 28.0, k, 0.5);
        put(&p, r.min + vec2(28.0, 22.0), &t, b(19.0), wh(k), r.width() - 56.0);
        p.galley(r.min + vec2(28.0, 54.0), g, Color32::WHITE);
        let bw = (r.width() - 66.0) / 2.0;
        let (mut go, mut no) = (false, all.clicked() && k > 0.8);
        for (i, t) in ["Annulla", yes].into_iter().enumerate() {
            let q = Rect::from_min_size(pos2(r.left() + 28.0 + i as f32 * (bw + 10.0), r.bottom() - 62.0), vec2(bw, 40.0));
            let rs = ui.interact(q, Id::new(("chiedib", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let h = self.sp(("chiedih", i), if rs.hovered() { 1.0 } else { 0.0 }, SNAP);
            let s = self.sp(("chiedis", i), if rs.is_pointer_button_down_on() { 0.95 } else { 1.0 }, 30.0);
            p.rect_filled(q.scale_from_center(s), 20.0, if i == 1 { self.hot().gamma_multiply(k) } else { wh((0.12 + 0.1 * h) * k) });
            mid(&p, q.center(), lang::t(t), b(14.5), if i == 1 { INK.gamma_multiply(k) } else { wh(k) }, bw - 10.0);
            if rs.clicked() { if i == 1 { go = true } else { no = true } }
        }
        if ui.input(|i| i.key_pressed(Key::Enter)) { go = true }
        if go {
            match a {
                Ask::Tab(6) => self.snd = Some(crate::sound::Sound::default()),
                Ask::Tab(i) => self.cfg.reset(i),
                Ask::All => self.cfg.reset(usize::MAX),
                Ask::Logout => self.logout(),
                Ask::Quit => self.c.quit(),
            }
        }
        if go || no { self.ask = None }
    }
}
