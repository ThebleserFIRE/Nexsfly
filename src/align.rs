//! Tempi veri parola per parola. LRCLIB li tiene nel "lyricsfile": qui li leggo e li allineo alla versione che suona.
use crate::core::{timed, Line};

/// Una stringa YAML: semplice, tra apici o tra virgolette.
fn text(s: &str) -> String {
    let s = s.trim();
    if let Some(q) = s.strip_prefix('\'') {
        return q.strip_suffix('\'').unwrap_or(q).replace("''", "'");
    }
    let Some(q) = s.strip_prefix('"') else { return s.to_owned() };
    serde_json::from_str(s).unwrap_or_else(|_| q.strip_suffix('"').unwrap_or(q).to_owned())
}
/// `k`: quanto stirare i tempi (versioni accelerate o rallentate).
pub fn parse(t: &str, k: f64) -> Option<Vec<Line>> {
    struct R { x: String, t: f64, end: f64, w: Vec<(f64, String)> }
    let mut v: Vec<R> = vec![];
    let (mut on, mut part) = (false, String::new());
    for r in t.lines() {
        let deep = r.len() - r.trim_start().len();
        let b = r.trim_start();
        if deep == 0 && !b.starts_with('-') {
            on = b.starts_with("lines:");
            continue;
        }
        if !on { continue }
        let (b, new) = b.strip_prefix("- ").map_or((b, false), |b| (b, true));
        let Some((key, val)) = b.split_once(':') else { continue };
        let num = || val.trim().parse::<f64>().ok().map(|n| n * k);
        match (key, deep) {
            ("text", 0) if new => v.push(R { x: text(val), t: -1.0, end: -1.0, w: vec![] }),
            ("start_ms", 2) => if let (Some(l), Some(n)) = (v.last_mut(), num()) { l.t = n },
            ("end_ms", 2) => if let (Some(l), Some(n)) = (v.last_mut(), num()) { l.end = n },
            ("text", _) => part = text(val),
            ("start_ms", _) => if let (Some(l), Some(n)) = (v.last_mut(), num()) {
                // "five-" + "star ": pezzi della stessa parola restano insieme
                match l.w.last_mut().filter(|w| !w.1.ends_with(char::is_whitespace)) { Some(w) => w.1 += &part, None => l.w.push((n, part.clone())) }
            },
            _ => {}
        }
    }
    v.retain(|l| l.t >= 0.0);
    v.sort_by(|a, b| a.t.total_cmp(&b.t));
    if v.iter().filter(|l| !l.w.is_empty()).count() * 2 < v.len().max(1) { return None }
    let mut o = timed(v.iter().map(|l| (l.t, l.x.clone())).collect());
    for i in 0..v.len() {
        let next = v.get(i + 1).map_or(f64::MAX, |n| n.t);
        let (l, r) = (&mut o[i], &mut v[i]);
        if r.w.is_empty() { continue }
        l.w = std::mem::take(&mut r.w).into_iter().map(|w| (w.0, w.1.trim().to_owned())).filter(|w| !w.1.is_empty()).collect();
        l.end = (r.end.max(l.w.last().map_or(0.0, |w| w.0 + 250.0)) + 350.0).min(next);
        l.sure = true;
    }
    (!o.is_empty()).then_some(o)
}
fn key(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}
/// Confronta con le righe di Spotify: scarta un testo che non c'entra e sposta quello di una versione con un'intro diversa.
pub fn fit(sp: &[(f64, String)], ex: &[Line]) -> Option<Vec<Line>> {
    let a: Vec<String> = sp.iter().map(|l| key(&l.1)).collect();
    let b: Vec<String> = ex.iter().map(|l| key(&l.x)).collect();
    let (mut d, mut tot, mut j) = (vec![], 0, 0);
    for (i, k) in a.iter().enumerate().filter(|k| k.1.chars().count() > 3) {
        tot += 1;
        // la stessa riga torna nei ritornelli: vale la piu' vicina andando avanti
        if let Some(n) = (j..b.len().min(j + 12)).find(|n| b[*n] == *k || (k.chars().count() > 9 && (b[*n].starts_with(k.as_str()) || (b[*n].chars().count() > 9 && k.starts_with(b[*n].as_str()))))) {
            d.push(sp[i].0 - ex[n].t);
            j = n + 1;
        }
    }
    if tot < 3 { return Some(ex.to_vec()) }
    if d.len() * 3 < tot { return None }
    d.sort_by(f64::total_cmp);
    let m = d[d.len() / 2];
    let near = d.iter().filter(|x| (*x - m).abs() < 450.0).count();
    // poche righe d'accordo sullo spostamento: e' un'altra registrazione
    if near * 2 < d.len() { return None }
    // sotto i 350 ms e' solo l'imprecisione delle righe, i tempi delle parole sono migliori
    let m = if m.abs() < 350.0 { 0.0 } else { m };
    Some(ex.iter().map(|l| Line { t: l.t + m, end: l.end + m, w: l.w.iter().map(|w| (w.0 + m, w.1.clone())).collect(), ..l.clone() }).collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    const Y: &str = "version: '1.0'\nmetadata:\n  title: x\nlines:\n- text: Uno due-tre, quattro\n  start_ms: 1000\n  end_ms: 2500\n  words:\n  - text: 'Uno '\n    start_ms: 1005\n  - text: due-\n    start_ms: 1400\n  - text: 'tre, '\n    start_ms: 1600\n  - text: quattro\n    start_ms: 2100\n- text: 'l''altra: riga'\n  start_ms: 4000\n  end_ms: 5000\n  words:\n  - text: \"l'altra: \"\n    start_ms: 4010\n  - text: riga\n    start_ms: 4500\nplain: |\n  Uno due\n  text: no\n";
    #[test]
    fn legge_e_allinea() {
        let l = parse(Y, 1.0).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].w, [(1005.0, "Uno".into()), (1400.0, "due-tre,".into()), (2100.0, "quattro".into())]);
        assert_eq!(l[1].x, "l'altra: riga");
        assert_eq!(l[1].w[0], (4010.0, "l'altra:".into()));
        assert!(l[0].sure && l[0].end < 3000.0);
        assert_eq!(parse(Y, 0.5).unwrap()[0].w[2].0, 1050.0);
        assert!(parse("lines:\n- text: solo riga\n  start_ms: 10\n", 1.0).is_none());
        let ex: Vec<Line> = timed((0..8).map(|i| (i as f64 * 3000.0, format!("questa riga numero {i}"))).collect());
        let sp = |d: f64, t: &str| (0..8).map(|i| (i as f64 * 3000.0 + d + (i % 3) as f64 * 60.0, format!("{t} riga, numero {i}"))).collect::<Vec<_>>();
        assert_eq!(fit(&sp(120.0, "Questa"), &ex).unwrap()[1].t, 3000.0);
        assert_eq!(fit(&sp(2000.0, "Questa"), &ex).unwrap()[1].t, 5060.0);
        assert!(fit(&sp(0.0, "tutt'altra canzone"), &ex).is_none());
    }
}
