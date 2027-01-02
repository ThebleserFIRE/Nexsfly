//! Statistiche di ascolto: contate qui, sul PC, senza chiedere niente a Spotify.
//! `brani.tsv`: una riga per canzone. `ascolti.bin`: 16 byte per ascolto (quando, quanto, quale).
use crate::core::Track;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rec { pub t: u32, pub ms: u32, pub k: u64 }
/// Meno di mezzo minuto non e' un ascolto, come per Spotify; i minuti pero' contano.
const PLAY: u32 = 30_000;
fn dir() -> PathBuf { let d = crate::cfg::dir().join("ascolti"); let _ = std::fs::create_dir_all(&d); d }
fn log() -> PathBuf { dir().join("ascolti.bin") }
fn names() -> PathBuf { dir().join("brani.tsv") }
static LOCK: Mutex<Option<HashSet<u64>>> = Mutex::new(None);

pub fn key(title: &str, artist: &str) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in title.trim().to_lowercase().bytes().chain([9]).chain(artist.split(", ").next().unwrap_or("").trim().to_lowercase().bytes()) { h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3); }
    h
}
fn clean(s: &str) -> String { s.replace(['\t', '\n', '\r'], " ") }
/// full: con copertina e codice; senza si riscrive appena si sa di piu'
fn row(k: u64, t: &Track) -> String {
    let first = if t.first.is_empty() { t.artist.split(", ").next().unwrap_or("") } else { &t.first };
    [format!("{k:016x}"), clean(&t.id), clean(&t.title), clean(&t.artist), clean(first), clean(&t.aid), clean(&t.album), clean(&t.alid), clean(&t.img), clean(&t.th), t.dur.to_string()].join("\t") + "\n"
}
fn read_names() -> HashMap<u64, Track> {
    let mut m: HashMap<u64, Track> = HashMap::new();
    for l in String::from_utf8_lossy(&std::fs::read(names()).unwrap_or_default()).lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() < 11 { continue }
        let Ok(k) = u64::from_str_radix(f[0], 16) else { continue };
        let t = Track { id: f[1].into(), title: f[2].into(), artist: f[3].into(), first: f[4].into(), aid: f[5].into(), album: f[6].into(), alid: f[7].into(), img: f[8].into(), th: f[9].into(), dur: f[10].parse().unwrap_or(0) };
        if !t.img.is_empty() || !m.contains_key(&k) { m.insert(k, t); }
    }
    m
}
fn read_log() -> Vec<Rec> {
    std::fs::read(log()).unwrap_or_default().chunks_exact(16).map(|b| Rec { t: u32::from_le_bytes([b[0], b[1], b[2], b[3]]), ms: u32::from_le_bytes([b[4], b[5], b[6], b[7]]), k: u64::from_le_bytes([b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]]) }).collect()
}
fn bytes(r: &Rec) -> Vec<u8> { [&r.t.to_le_bytes()[..], &r.ms.to_le_bytes(), &r.k.to_le_bytes()].concat() }
/// `size`: lunghezza di ogni pezzo (0 = righe). Se l'ultima volta la scrittura si e' interrotta, il pezzo a meta' non rovina quelli dopo.
fn append(p: PathBuf, b: &[u8], size: u64) -> bool {
    if b.is_empty() { return true }
    let n = std::fs::metadata(&p).map_or(0, |m| m.len());
    let cut = if size > 0 { n % size } else { 0 };
    let go = || -> std::io::Result<()> {
        use std::io::{Read, Seek, SeekFrom};
        if cut > 0 { std::fs::OpenOptions::new().write(true).open(&p)?.set_len(n - cut)? }
        let mut f = std::fs::OpenOptions::new().create(true).read(true).append(true).open(&p)?;
        if size == 0 && n > 0 {
            let mut l = [0u8];
            f.seek(SeekFrom::End(-1))?;
            f.read_exact(&mut l)?;
            if l[0] != b'\n' { f.write_all(b"\n")? }
        }
        f.write_all(b)
    };
    go().is_ok()
}
pub fn now() -> u32 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as u32) }

/// Una canzone e' finita: `ms` e' quanto si e' sentita davvero, `end` l'ultimo momento in cui suonava.
/// Si tiene fine meno ascolto, come nei dati di Spotify: cosi' una pausa lunga non lo fa sembrare un altro ascolto.
pub fn add(t: &Track, end: u32, ms: u32) {
    if t.title.is_empty() || ms < 5000 { return }
    let mut g = LOCK.lock().unwrap();
    let seen = g.get_or_insert_with(|| read_names().into_iter().filter(|x| !x.1.img.is_empty()).map(|x| x.0).collect());
    let k = key(&t.title, &t.artist);
    if !seen.contains(&k) { append(names(), row(k, t).as_bytes(), 0); if !t.img.is_empty() { seen.insert(k); } }
    append(log(), &bytes(&Rec { t: end.saturating_sub(ms / 1000), ms, k }), 16);
}
/// Ascolti presi da fuori (telefono, file di Spotify): entrano solo quelli che non ci sono gia'. Restituisce quanti.
fn merge(new: Vec<(Track, Rec)>) -> usize {
    let mut g = LOCK.lock().unwrap();
    let have = read_log();
    let mut at: HashMap<u64, Vec<u32>> = HashMap::new();
    let end = |r: &Rec| r.t.saturating_add(r.ms / 1000);
    for r in &have { at.entry(r.k).or_default().push(end(r)) }
    for v in at.values_mut() { v.sort_unstable() }
    let known = read_names();
    let (mut out, mut txt, mut n) = (vec![], String::new(), 0);
    let mut seen = HashSet::new();
    // stesso codice, stessa canzone: nei file di Spotify l'artista a volte e' quello dell'album
    let ids: HashMap<&str, u64> = known.iter().filter(|x| !x.1.id.is_empty()).map(|x| (x.1.id.as_str(), *x.0)).collect();
    for (t, mut r) in new {
        if let Some(k) = ids.get(t.id.as_str()) { r.k = *k }
        let e = end(&r);
        // stessa canzone a pochi minuti di distanza: e' lo stesso ascolto, contato qui
        let v = at.entry(r.k).or_default();
        let i = v.partition_point(|x| *x < e);
        let dur = if t.dur > 0 { t.dur } else { known.get(&r.k).map_or(0, |k| k.dur) };
        let near = (dur / 1000 * 4 / 5).clamp(60, 600) as u32;
        if [i.checked_sub(1), Some(i)].into_iter().flatten().filter_map(|i| v.get(i)).any(|x| x.abs_diff(e) < near) { continue }
        v.insert(i, e);
        if known.get(&r.k).is_none_or(|k| k.img.is_empty() && !t.img.is_empty()) && seen.insert(r.k) { txt += &row(r.k, &t) }
        out.extend(bytes(&r));
        n += 1;
    }
    let ok = append(names(), txt.as_bytes(), 0) && append(log(), &out, 16);
    *g = None;
    if ok { n } else { 0 }
}
/// Gli ultimi 50 brani che Spotify ricorda: cosi' conta anche quello che senti dal telefono.
pub fn recent(j: &Value) -> usize {
    merge(j["items"].as_array().into_iter().flatten().filter_map(|x| {
        let t = crate::core::track(&x["track"])?;
        let end = stamp(x["played_at"].as_str()?)?;
        let r = Rec { t: end.saturating_sub((t.dur / 1000) as u32), ms: t.dur as u32, k: key(&t.title, &t.artist) };
        Some((t, r))
    }).collect())
}

/* ---- file scaricati da Spotify ---- */
/// "2026-12-31T12:34:56Z" o "2026-12-31 12:34"
fn stamp(s: &str) -> Option<u32> {
    let n: Vec<i64> = s.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).map(|x| x.parse().unwrap_or(0)).collect();
    if n.len() < 5 { return None }
    let v = days(n[0], n[1], n[2]) * 86400 + n[3] * 3600 + n[4] * 60 + n.get(5).copied().unwrap_or(0);
    u32::try_from(v).ok().filter(|v| *v > 1_100_000_000)
}
fn history(j: &Value) -> Vec<(Track, Rec)> {
    let g = |x: &Value, k: &str| x[k].as_str().unwrap_or("").to_owned();
    j.as_array().into_iter().flatten().filter_map(|x| {
        // lungo: tutta la vita dell'account. Corto: l'ultimo anno
        let long = x["ts"].is_string();
        let (title, artist) = if long { (g(x, "master_metadata_track_name"), g(x, "master_metadata_album_artist_name")) } else { (g(x, "trackName"), g(x, "artistName")) };
        let ms = x[if long { "ms_played" } else { "msPlayed" }].as_u64()? as u32;
        if title.is_empty() || ms < 5000 { return None }
        let end = stamp(x[if long { "ts" } else { "endTime" }].as_str()?)?;
        let r = Rec { t: end.saturating_sub(ms / 1000), ms, k: key(&title, &artist) };
        Some((Track { id: g(x, "spotify_track_uri"), title, first: artist.clone(), artist, album: g(x, "master_metadata_album_album_name"), ..Default::default() }, r))
    }).collect()
}
/// I file JSON dentro uno zip, senza scompattarlo su disco.
fn zip(b: &[u8]) -> Option<Vec<Vec<u8>>> {
    use std::io::Read;
    let u16_ = |i: usize| Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?) as usize);
    let u32_ = |i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize);
    let e = (b.len().saturating_sub(65_557)..b.len().saturating_sub(21)).rev().find(|i| b[*i..].starts_with(b"PK\x05\x06"))?;
    let (n, mut at) = (u16_(e + 10)?, u32_(e + 16)?);
    let mut o = vec![];
    for _ in 0..n {
        if !b.get(at..)?.starts_with(b"PK\x01\x02") { break }
        let (how, size, nl, xl, cl, lo) = (u16_(at + 10)?, u32_(at + 20)?, u16_(at + 28)?, u16_(at + 30)?, u16_(at + 32)?, u32_(at + 42)?);
        let name = String::from_utf8_lossy(b.get(at + 46..at + 46 + nl)?).to_lowercase();
        at += 46 + nl + xl + cl;
        if !name.ends_with(".json") || !(name.contains("streaming") || name.contains("endsong")) { continue }
        let st = lo + 30 + u16_(lo + 26)? + u16_(lo + 28)?;
        let d = b.get(st..st + size)?;
        if how == 0 { o.push(d.to_vec()) } else { let mut v = vec![]; if flate2::read::DeflateDecoder::new(d).take(200_000_000).read_to_end(&mut v).is_ok() { o.push(v) } }
    }
    Some(o)
}
pub fn import(files: &[PathBuf]) -> Option<usize> {
    let mut v = vec![];
    for f in files {
        let Ok(b) = std::fs::read(f) else { continue };
        let parts = if b.starts_with(b"PK") { zip(&b).unwrap_or_default() } else { vec![b] };
        for p in parts { if let Ok(j) = serde_json::from_slice::<Value>(&p) { v.extend(history(&j)) } }
    }
    if v.is_empty() { return None }
    v.sort_by_key(|x| x.1.t);
    Some(merge(v))
}

/* ---- calendario ---- */
/// Giorni dal 1970 (Hinnant).
pub fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let e = y.div_euclid(400);
    let yo = y - e * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    e * 146_097 + yo * 365 + yo / 4 - yo / 100 + doy - 719_468
}
pub fn date(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let e = z.div_euclid(146_097);
    let d = z - e * 146_097;
    let y = (d - d / 1460 + d / 36_524 - d / 146_096) / 365;
    let doy = d - (365 * y + y / 4 - y / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (y + e * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1)
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Span { Week, Month, Year, All }
/// Primo giorno e giorno dopo l'ultimo. `back`: quante settimane, mesi o anni fa.
pub fn range(s: Span, back: i64, today: i64) -> (i64, i64) {
    let (y, m, _) = date(today);
    let mo = |k: i64| { let n = y * 12 + m - 1 - k; days(n.div_euclid(12), n.rem_euclid(12) + 1, 1) };
    match s {
        Span::Week => { let a = today - (today + 3).rem_euclid(7) - 7 * back; (a, a + 7) }
        Span::Month => (mo(back), mo(back - 1)),
        Span::Year => (days(y - back, 1, 1), days(y - back + 1, 1, 1)),
        Span::All => (0, today + 1),
    }
}

/* ---- conti ---- */
#[derive(Clone, Debug, Default)]
pub struct Top { pub t: Track, pub plays: u32, pub ms: u64 }
#[derive(Clone, Debug, PartialEq)]
pub enum Star {
    /// artista nuovo: nome e ascolti
    New(String, u32),
    /// la stessa canzone tante volte in un giorno
    Loop(String, u32),
    /// gran parte del tempo con un artista
    Fan(String, u32),
    /// giorni di fila
    Row(u32),
    /// genere piu' sentito, secondo gli artisti di Spotify
    Genre(String),
}
#[derive(Clone, Debug, Default)]
pub struct Sum {
    pub ms: u64,
    pub plays: u32,
    /// nel periodo prima, fino allo stesso punto
    pub before: u64,
    pub artists: Vec<Top>,
    pub songs: Vec<Top>,
    pub n_art: usize,
    pub n_song: usize,
    /// minuti per giorno, mese o anno: numero da scrivere sotto e millisecondi
    pub bars: Vec<(i64, u64)>,
    pub star: Option<Star>,
    pub star_img: String,
    /// primo giorno con un ascolto
    pub first: i64,
    /// la classifica viene da Spotify: qui gli ascolti sono ancora pochi
    pub theirs: bool,
}
pub fn sum(span: Span, back: i64) -> Sum {
    let off = crate::pc::zone() as i64;
    let (mut log, names) = { let _g = LOCK.lock().unwrap(); (read_log(), read_names()) };
    // ora legale e solare: ogni ascolto con l'orario che c'era quel giorno
    let mut zone: HashMap<u32, i64> = HashMap::new();
    for r in &mut log { let d = *zone.entry(r.t / 21_600).or_insert_with(|| crate::pc::zone_at(r.t).map_or(off, i64::from)) - off; r.t = (r.t as i64 + d).max(0) as u32 }
    count(&log, &names, span, back, now() as i64 + off, off)
}
fn count(log: &[Rec], names: &HashMap<u64, Track>, span: Span, back: i64, here: i64, off: i64) -> Sum {
    let today = here.div_euclid(86400);
    let (a, b) = range(span, back, today);
    let (pa, pb) = range(span, back + 1, today);
    // il periodo in corso si confronta con la stessa parte di quello prima
    let lim = if back == 0 { ((here - a * 86400) + pa * 86400).min(pb * 86400) } else { pb * 86400 };
    let mut o = Sum { first: log.iter().map(|r| (r.t as i64 + off).div_euclid(86400)).min().unwrap_or(today), ..Default::default() };
    let (mut songs, mut arts): (HashMap<u64, (u32, u64)>, HashMap<String, (u32, u64, u64, u32)>) = Default::default();
    let mut old: HashSet<String> = HashSet::new();
    let (mut day, mut loops): (HashMap<i64, u64>, HashMap<(i64, u64), u32>) = Default::default();
    let none = Track::default();
    for r in log {
        let t = r.t as i64 + off;
        let d = t.div_euclid(86400);
        let n = names.get(&r.k).unwrap_or(&none);
        if d < a { old.insert(n.first.to_lowercase()); }
        if span != Span::All && t >= pa * 86400 && t < lim { o.before += r.ms as u64 }
        if d < a || d >= b { continue }
        o.ms += r.ms as u64;
        *day.entry(d).or_default() += r.ms as u64;
        let p = (r.ms >= PLAY) as u32;
        o.plays += p;
        let s = songs.entry(r.k).or_default();
        s.0 += p;
        s.1 += r.ms as u64;
        *loops.entry((d, r.k)).or_default() += p;
        if !n.first.is_empty() {
            let e = arts.entry(n.first.to_lowercase()).or_insert((0, 0, r.k, 0));
            e.0 += p;
            e.1 += r.ms as u64;
            // la copertina e' quella della canzone piu' sentita
            let c = songs[&r.k].0;
            if c > e.3 { e.2 = r.k; e.3 = c }
        }
    }
    let mut v: Vec<Top> = songs.iter().filter_map(|(k, s)| Some(Top { t: names.get(k)?.clone(), plays: s.0, ms: s.1 })).filter(|t| t.plays > 0).collect();
    v.sort_by(|a, b| (b.plays, b.ms, &a.t.title).cmp(&(a.plays, a.ms, &b.t.title)));
    o.n_song = v.len();
    v.truncate(50);
    o.songs = v;
    let mut v: Vec<Top> = arts.values().filter_map(|s| Some(Top { t: names.get(&s.2)?.clone(), plays: s.0, ms: s.1 })).filter(|t| t.plays > 0).collect();
    v.sort_by(|a, b| (b.ms, &a.t.first).cmp(&(a.ms, &b.t.first)));
    o.n_art = v.len();
    v.truncate(50);
    o.artists = v;
    o.bars = match span {
        Span::Week | Span::Month => (a..b).map(|d| (if span == Span::Week { d - a } else { d - a + 1 }, day.get(&d).copied().unwrap_or(0))).collect(),
        Span::Year => { let mut m = [0u64; 12]; for (d, v) in &day { m[date(*d).1 as usize - 1] += v } m.iter().enumerate().map(|(i, v)| (i as i64, *v)).collect() }
        Span::All => {
            let (y0, y1) = (date(o.first).0, date(today).0);
            let mut m: HashMap<i64, u64> = HashMap::new();
            for (d, v) in &day { *m.entry(date(*d).0).or_default() += v }
            (y0..=y1).map(|y| (y, m.get(&y).copied().unwrap_or(0))).collect()
        }
    };
    // il momento speciale: il piu' particolare tra quelli veri
    let img = |k: &str| o.artists.iter().find(|a| a.t.first == k).map(|a| a.t.img.clone()).unwrap_or_default();
    let grow = o.first < a; // senza un "prima" tutto sembrerebbe nuovo
    let new = if grow { o.artists.iter().find(|x| x.plays >= 5 && !old.contains(&x.t.first.to_lowercase())) } else { None };
    let lp = loops.iter().max_by_key(|x| (*x.1, x.0 .0)).filter(|x| *x.1 >= 5);
    let fan = o.artists.iter().max_by_key(|x| x.ms).filter(|x| o.ms > 1_800_000 && x.ms * 100 / o.ms.max(1) >= 30);
    let (mut row, mut best) = (0, 0);
    for d in a.max(o.first)..b.min(today + 1) { if day.get(&d).is_some_and(|m| *m > 60_000) { row += 1; best = best.max(row) } else { row = 0 } }
    (o.star, o.star_img) = if let Some(n) = new { (Some(Star::New(n.t.first.clone(), n.plays)), img(&n.t.first)) } else if let Some((k, n)) = lp.and_then(|x| Some((names.get(&x.0 .1)?, *x.1))) { (Some(Star::Loop(k.title.clone(), n)), k.img.clone()) } else if let Some(f) = fan { (Some(Star::Fan(f.t.first.clone(), (f.ms * 100 / o.ms) as u32)), img(&f.t.first)) } else if best >= 3 { (Some(Star::Row(best)), String::new()) } else { (None, String::new()) };
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn date_e_periodi() {
        for (y, m, d) in [(1970, 1, 1), (2000, 2, 29), (2026, 12, 31), (2027, 1, 1)] { assert_eq!(date(days(y, m, d)), (y, m, d)) }
        let t = days(2027, 1, 1); // venerdi'
        assert_eq!(range(Span::Week, 0, t), (days(2026, 12, 28), days(2027, 1, 4)));
        assert_eq!(range(Span::Month, 1, t), (days(2026, 12, 1), days(2027, 1, 1)));
        assert_eq!(range(Span::Month, 0, days(2026, 12, 5)), (days(2026, 12, 1), days(2027, 1, 1)));
        assert_eq!(range(Span::Year, 1, t), (days(2026, 1, 1), days(2027, 1, 1)));
        assert_eq!(stamp("1970-01-02 00:00"), None);
        assert_eq!(stamp("2027-01-01T00:00:10Z"), Some((t * 86400 + 10) as u32));
    }
    #[test]
    fn conti() {
        let mk = |t: &str, a: &str| (key(t, a), Track { title: t.into(), artist: a.into(), first: a.into(), img: format!("img {t}"), ..Default::default() });
        let n: HashMap<u64, Track> = [mk("A", "X"), mk("B", "X"), mk("C", "Y")].into_iter().collect();
        let (x, y) = (days(2026, 12, 30) * 86400, days(2026, 12, 20) * 86400);
        let r = |t: i64, ms: u32, s: &str, a: &str| Rec { t: t as u32, ms, k: key(s, a) };
        let mut l = vec![r(y, 100_000, "A", "X"), r(x, 10_000, "A", "X"), r(x + 60, 180_000, "B", "X")];
        for i in 0..6 { l.push(r(x + 1000 + i * 300, 200_000, "C", "Y")) }
        let s = count(&l, &n, Span::Week, 0, days(2027, 1, 1) * 86400 + 5000, 0);
        assert_eq!((s.plays, s.songs[0].t.title.as_str(), s.songs[0].plays, s.songs.len(), s.ms), (7, "C", 6, 2, 1_390_000));
        assert_eq!(s.star, Some(Star::New("Y".into(), 6)));
        assert_eq!((s.bars.len(), s.bars[2].1), (7, 1_390_000));
        assert_eq!(count(&l, &n, Span::All, 0, days(2027, 1, 1) * 86400, 0).plays, 8);
        assert_eq!(key("Ciao ", "Uno, Due"), key("ciao", "uno"));
    }
    #[test]
    fn file_di_spotify() {
        let j = serde_json::json!([{"ts": "2025-03-01T10:00:00Z", "ms_played": 200000, "master_metadata_track_name": "A", "master_metadata_album_artist_name": "X", "spotify_track_uri": "spotify:track:1"}, {"endTime": "2026-03-01 10:00", "artistName": "Y", "trackName": "B", "msPlayed": 100000}, {"ts": "2025-03-01T10:00:00Z", "ms_played": 9, "master_metadata_track_name": null}]);
        let v = history(&j);
        assert_eq!((v.len(), v[0].0.title.as_str(), v[1].0.artist.as_str()), (2, "A", "Y"));
    }
}
