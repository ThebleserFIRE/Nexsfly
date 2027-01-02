//! Come un ospite insegue chi guida la stanza: a ogni giro guarda i due lettori e decide una cosa sola.
//! Niente rete e niente Spotify qui dentro, cosi' si puo' provare con un orologio finto.

use std::time::Instant;

/// Cosa si vede in questo momento.
#[derive(Clone, Copy)]
pub struct See<'a> {
    pub uri: &'a str,
    pub playing: bool,
    pub pos: f64,
    /// la posizione di chi guida e' misurata, non supposta
    pub sure: bool,
    /// sul mio schermo c'e' lo stesso brano
    pub same: bool,
    pub my_playing: bool,
    pub my_pos: f64,
    /// quanto manca alla fine del mio brano
    pub my_left: f64,
    /// il mio lettore ha confermato il brano
    pub loaded: bool,
    /// anche la mia posizione e' misurata; `steady`: piu' volte
    pub firm: bool,
    pub steady: bool,
}

#[derive(Debug, PartialEq)]
pub enum Do { Nothing, /** il mio lettore e' gia' passato da solo a questo brano */ Adopt, Track, Play(bool), Seek(f64) }

#[derive(Clone, Copy, PartialEq)]
enum Learn { No, Seek, Start }

pub struct Chase {
    uri: String,
    /// ultima volta che ho toccato il lettore
    at: Instant,
    /// chi guida, al giro prima: serve a riconoscere un salto voluto
    line: Option<(Instant, f64, bool)>,
    /// un salto voluto ancora da fare
    jump: bool,
    /// ultima pausa/ripresa chiesta, e da quando non torna
    told: Option<bool>,
    off: Instant,
    wrong: Option<Instant>,
    tries: u32,
    seeks: u32,
    learn: Learn,
    /// un comando dato da me: finche' non fa il giro non lo si corregge
    mine: Option<Instant>,
    /// di quanto il mio lettore arriva tardi dopo un salto, e dopo un cambio di brano
    bias: f64,
    pub lead: f64,
}

/// Oltre questo scarto chi guida si e' spostato apposta.
const JUMP: f64 = 1000.0;
fn since(t: Instant, a: Instant) -> f64 { t.saturating_duration_since(a).as_secs_f64() * 1000.0 }

impl Chase {
    pub fn new(t: Instant) -> Chase {
        Chase { uri: String::new(), at: t, line: None, jump: false, told: None, off: t, wrong: None, tries: 0, seeks: 0, learn: Learn::No, mine: None, bias: 120.0, lead: 250.0 }
    }
    pub fn touched(&mut self, t: Instant) { self.mine = Some(t) }
    /// Il cambio di brano e' partito adesso; `web`: con la posizione gia' dentro al comando.
    pub fn started(&mut self, t: Instant, web: bool) {
        self.at = t;
        self.learn = if web { Learn::Start } else { Learn::No };
    }
    pub fn step(&mut self, s: &See, t: Instant) -> Do {
        // un salto voluto si vede dalla posizione che non continua quella di prima
        let moved = self.line.is_some_and(|(at, pos, on)| (s.pos - pos - if on { since(t, at) } else { 0.0 }).abs() > JUMP);
        self.line = Some((t, s.pos, s.playing));

        if self.uri != s.uri {
            let fresh = self.uri.is_empty();
            if !fresh && s.same {
                // il brano dopo era gia' partito da solo
                self.change(s, t);
                return Do::Adopt;
            }
            // sta per cambiare da solo: meglio nessun comando che saltarne due
            if !fresh && !s.same && s.playing && s.my_playing && s.my_left < 1500.0 && s.pos < 3000.0 {
                let w = *self.wrong.get_or_insert(t);
                if since(t, w) < 2200.0 { return Do::Nothing }
            }
            self.change(s, t);
            return Do::Track;
        }
        if s.same { self.wrong = None } else {
            self.jump |= moved;
            let w = *self.wrong.get_or_insert(t);
            let wait = (3000.0 + self.tries as f64 * 3000.0).min(20_000.0);
            if since(t, w) > 1500.0 && since(t, self.at) > wait {
                self.tries += 1;
                let n = self.tries;
                self.change(s, t);
                self.tries = n;
                return Do::Track;
            }
            return Do::Nothing;
        }

        if moved { self.jump = true; self.seeks = 0 }
        let d = s.my_pos - s.pos;
        if self.jump && s.loaded && since(t, self.at) > 200.0 {
            self.jump = false;
            // se l'ho chiesto io ci sono gia'
            if d.abs() > 700.0 { return self.seek(s, t) }
        }

        if s.playing != s.my_playing {
            // appena cambia si esegue subito; se invece sono io a essere diverso, si aspetta un attimo
            if self.told != Some(s.playing) || since(t, self.off) > 1500.0 {
                self.told = Some(s.playing);
                self.off = t;
                self.learn = Learn::No;
                return if s.loaded { Do::Play(s.playing) } else { self.told = None; Do::Nothing };
            }
            return Do::Nothing;
        }
        self.told = Some(s.playing);
        self.off = t;

        // correzioni fini: solo fra due posizioni misurate davvero
        if !s.firm || !s.sure || self.mine.is_some_and(|m| since(t, m) < 2000.0) { return Do::Nothing }
        if self.learn == Learn::Start && d.abs() < 2500.0 { self.lead = (self.lead - d * 0.6).clamp(0.0, 2000.0) }
        if self.learn == Learn::Seek && d.abs() < 1500.0 && s.playing { self.bias = (self.bias - d * 0.8).clamp(-300.0, 1500.0) }
        self.learn = Learn::No;
        let wait = match self.seeks { 0 => 500.0, 1..=3 => 1200.0, n => (1200.0 + (n - 3) as f64 * 2500.0).min(12_000.0) };
        let top = if !s.playing { 900.0 } else if s.steady { 280.0 } else { 450.0 };
        if d.abs() <= top { if s.steady { self.seeks = self.seeks.min(1) } return Do::Nothing }
        if since(t, self.at) < wait { return Do::Nothing }
        self.seeks += 1;
        self.seek(s, t)
    }
    fn change(&mut self, s: &See, t: Instant) {
        self.uri = s.uri.into();
        self.at = t;
        (self.jump, self.told, self.wrong, self.mine) = (false, None, None, None);
        (self.tries, self.seeks, self.learn) = (0, 0, Learn::No);
    }
    fn seek(&mut self, s: &See, t: Instant) -> Do {
        self.at = t;
        self.learn = Learn::Seek;
        Do::Seek((s.pos + if s.playing { self.bias } else { 0.0 }).max(0.0))
    }
}

#[cfg(all(test, feature = "test"))]
mod tests {
    use super::*;
    use std::time::Duration;

    /// Lettore finto: esegue i comandi con un po' di ritardo e la posizione si misura solo dopo un po'.
    struct Player { song: u32, pos: f64, play: bool, todo: Vec<(f64, Act)>, seen: f64, ready: f64 }
    #[derive(Clone, Copy)]
    enum Act { Song(u32, f64), Seek(f64), Play(bool) }

    struct Sim { now: f64, host: Player, me: Player, c: Chase, base: Instant, cmds: u32, late: f64 }

    impl Player {
        fn new() -> Player { Player { song: 1, pos: 0.0, play: true, todo: vec![], seen: 0.0, ready: 0.0 } }
        fn run(&mut self, now: f64, dt: f64) {
            if self.play { self.pos += dt }
            let go: Vec<Act> = self.todo.iter().filter(|a| a.0 <= now).map(|a| a.1).collect();
            self.todo.retain(|a| a.0 > now);
            for a in go {
                match a {
                    Act::Song(n, p) => { self.song = n; self.pos = p; self.ready = now + 250.0; self.seen = now + 700.0 }
                    Act::Seek(p) => { self.pos = p; self.seen = now + 950.0 }
                    Act::Play(p) => { self.play = p; self.seen = now + 800.0 }
                }
            }
        }
    }

    impl Sim {
        fn new() -> Sim { let base = Instant::now(); let mut s = Sim { now: 0.0, host: Player::new(), me: Player::new(), c: Chase::new(base), base, cmds: 0, late: 0.0 }; s.go(6000.0); s }
        /// Manda avanti il tempo e dice dopo quanto i due si sono trovati insieme senza piu' perdersi.
        fn go(&mut self, ms: f64) -> f64 {
            let (start, mut last) = (self.now, self.now);
            while self.now < start + ms {
                self.now += 50.0;
                self.host.run(self.now, 50.0);
                self.me.run(self.now, 50.0);
                let (h, m, now) = (&self.host, &self.me, self.now);
                let (uri, busy) = (format!("b{}", h.song), m.todo.iter().any(|a| matches!(a.1, Act::Song(..))));
                let firm = now > m.seen && !busy;
                let s = See { uri: &uri, playing: h.play, pos: h.pos, sure: now > h.seen, same: busy || h.song == m.song, my_playing: m.todo.iter().rev().find_map(|a| if let Act::Play(p) = a.1 { Some(p) } else { None }).unwrap_or(m.play),
                    my_pos: m.pos, my_left: 200_000.0 - m.pos, loaded: !busy && now > m.ready, firm, steady: firm && now > m.seen + 700.0 };
                let t = self.base + Duration::from_millis(now as u64);
                let song = h.song;
                match self.c.step(&s, t) {
                    Do::Nothing | Do::Adopt => {}
                    Do::Track => { let p = h.pos + self.c.lead; self.c.started(t, true); self.me.todo.push((now + 450.0, Act::Song(song, p))); self.cmds += 1 }
                    Do::Play(p) => { self.me.todo.push((now + 80.0, Act::Play(p))); self.cmds += 1 }
                    Do::Seek(p) => { self.me.seen = now + 950.0; self.me.todo.push((now + 80.0 + self.late, Act::Seek(p))); self.cmds += 1 }
                }
                let h = &self.host;
                if h.song != self.me.song || h.play != self.me.play || (h.pos - self.me.pos).abs() > 400.0 { last = self.now }
            }
            last - start
        }
        fn host(&mut self, a: Act) { self.host.todo.push((self.now, a)); }
    }

    #[test]
    fn salti_e_cambi_subito() {
        let mut s = Sim::new();
        s.go(20_000.0);
        let mut worst: Vec<(&str, f64)> = vec![];
        s.host(Act::Seek(90_000.0));
        worst.push(("salto", s.go(1500.0)));
        s.host(Act::Seek(20_000.0));
        worst.push(("secondo salto", s.go(1000.0)));
        s.host(Act::Seek(60_000.0));
        worst.push(("terzo salto", s.go(15_000.0)));
        s.host(Act::Song(2, 0.0));
        worst.push(("brano", s.go(900.0)));
        s.host(Act::Song(3, 0.0));
        worst.push(("altro brano", s.go(700.0)));
        s.host(Act::Seek(70_000.0));
        worst.push(("salto nel brano appena messo", s.go(15_000.0)));
        s.host(Act::Play(false));
        worst.push(("pausa", s.go(1000.0)));
        s.host(Act::Play(true));
        worst.push(("ripresa", s.go(15_000.0)));
        for w in &worst { println!("{}: {} ms", w.0, w.1) }
        assert!(worst.iter().all(|w| w.1 <= 1000.0), "{worst:?}");
    }

    /// Fermi e insieme non si tocca niente: ogni comando si sente.
    #[test]
    fn a_regime_non_disturba() {
        let mut s = Sim::new();
        s.go(10_000.0);
        let n = s.cmds;
        assert_eq!(s.go(60_000.0), 0.0);
        assert_eq!(s.cmds, n);
    }

    /// Un lettore lento: dopo qualche salto si impara il ritardo e si arriva giusti al primo colpo.
    #[test]
    fn impara_il_ritardo() {
        let mut s = Sim::new();
        s.late = 700.0;
        for p in [90_000.0, 20_000.0, 70_000.0] { s.host(Act::Seek(p)); s.go(15_000.0); }
        let n = s.cmds;
        s.host(Act::Seek(40_000.0));
        assert!(s.go(15_000.0) <= 1000.0);
        assert_eq!(s.cmds, n + 1);
    }

    #[test]
    fn comando_mio_e_cambio_naturale() {
        let t = Instant::now();
        let ms = |n: u64| t + Duration::from_millis(n);
        let see = See { uri: "a", playing: true, pos: 50_000.0, sure: true, same: true, my_playing: true, my_pos: 50_000.0, my_left: 100_000.0, loaded: true, firm: true, steady: true };
        let mut c = Chase::new(t);
        assert_eq!(c.step(&See { same: false, ..see }, t), Do::Track);
        // salto chiesto da me: il mio schermo e' gia' la', chi guida ci arriva dopo; nessun secondo salto
        c.touched(ms(5000));
        c.line = Some((ms(4950), 54_950.0, true));
        assert_eq!(c.step(&See { pos: 55_000.0, my_pos: 90_000.0, firm: false, ..see }, ms(5000)), Do::Nothing);
        assert_eq!(c.step(&See { pos: 90_100.0, my_pos: 90_300.0, firm: false, ..see }, ms(5300)), Do::Nothing);
        // chi guida e' gia' al brano dopo e al mio manca un secondo: cambia da solo
        assert_eq!(c.step(&See { uri: "b", pos: 0.0, same: false, my_left: 900.0, ..see }, ms(9000)), Do::Nothing);
        assert_eq!(c.step(&See { uri: "b", pos: 1000.0, my_pos: 50.0, my_left: 1e5, ..see }, ms(10_000)), Do::Adopt);
        // se invece non cambia, si cambia noi
        assert_eq!(c.step(&See { uri: "c", pos: 0.0, same: false, my_left: 100.0, ..see }, ms(20_000)), Do::Nothing);
        assert_eq!(c.step(&See { uri: "c", pos: 2500.0, same: false, my_left: 0.0, ..see }, ms(22_500)), Do::Track);
    }
}
