//! Canzoni, copertine e parole inventate per l'anteprima.
use crate::core::*;
use image::{Rgba, RgbaImage};
const P: [[u32; 3]; 6] = [[0x1a1040, 0xff6a3d, 0xffd08a], [0x06283d, 0x1fa3b8, 0xf2e6b8], [0x3b0d1f, 0xe0325c, 0xffb3a0], [0x12301f, 0x58b368, 0xf4f1a6], [0x2b1a08, 0xd98324, 0xffe3ad], [0x15152e, 0x6b6bea, 0xe6c7ff]];
const T: [&str; 6] = ["Luci in piazza", "Neve sui motorini", "Ultimo autobus", "Campo di grano", "Strada bianca", "Viola elettrico"];
fn px(c: u32) -> Rgba<u8> {
    Rgba([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255])
}
pub fn art(i: usize) -> RgbaImage {
    let [a, b, c] = P[i % 6];
    RgbaImage::from_fn(300, 300, |x, y| {
        let (x, y) = (x as f32 / 300.0, y as f32 / 300.0);
        let d = |cx: f32, cy: f32| ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
        px(match i % 3 {
            0 => if y > 0.68 { if (y - 0.68) % 0.085 < 0.022 && (x - 0.5).abs() < 0.28 - (y - 0.68) * 0.7 { c } else { a } } else if d(0.5, 0.54) < 0.3 { b } else { a },
            1 => if y > 0.3 + (x - 0.38).abs() * 1.9 || y > 0.5 + (x - 0.74).abs() * 1.9 { b } else if d(0.75, 0.24) < 0.1 { c } else { a },
            _ => if (0.15..0.47).contains(&x) && (0.15..0.85).contains(&y) { b } else if (0.54..0.85).contains(&x) && (0.15..0.47).contains(&y) { c } else if d(0.695, 0.695) < 0.155 { b } else { a },
        })
    })
}
pub fn heart() -> RgbaImage {
    // bordo liscio: ogni punto e' la media di 16
    let inn = |x: f32, y: f32| { let (x, y) = ((x / 512.0 - 0.5) * 3.4, (0.52 - y / 512.0) * 3.4); let k = x * x + y * y - 1.0; k * k * k - x * x * y * y * y < 0.0 };
    RgbaImage::from_fn(512, 512, |x, y| {
        let n = (0..16).filter(|i| inn(x as f32 + (i % 4) as f32 * 0.25 + 0.125, y as f32 + (i / 4) as f32 * 0.25 + 0.125)).count() as f32 / 16.0;
        let m = |a: f32| (a + (255.0 - a) * n) as u8;
        image::Rgba([m(58.0), m(74.0), m(134.0), 255])
    })
}
pub fn tracks() -> Vec<Track> {
    (0..6).map(|i| Track { id: if std::env::var_os("SCENA_TEMPO").is_some() { format!("spotify:track:000000000000000000000{i}") } else { format!("demo{i}") }, title: T[i].into(), artist: "Brano di prova".into(), first: "Brano di prova".into(), album: "Anteprima".into(), img: format!("demo:{i}"), th: format!("demo:{i}"), dur: 62_000, ..Default::default() }).collect()
}
pub fn playlists() -> Vec<Pl> {
    ["Notte", "Allenamento", "In macchina", "Gaming", "Chill", "Estate", "Nuove"].iter().enumerate().map(|(i, n)| Pl { id: n.to_string(), uri: n.to_string(), name: n.to_string(), sub: "Playlist di prova".into(), own: true, img: format!("demo:{}", i + 1), th: format!("demo:{}", i + 1) }).collect()
}
pub fn lyrics(t: &Track) -> Vec<Line> {
    let v = [["Le luci della piazza si spengono piano", "Resto sveglio a contare le macchine", "Ogni finestra è una storia lontana", "E la notte non vuole finire"], ["Scende la neve sopra i motorini", "Il bar all'angolo ha chiuso presto", "Cammino piano per non fare rumore", "Domani è un anno tutto nuovo"]];
    let k = T.iter().position(|x| *x == t.title).unwrap_or(0) % 2;
    timed((0..15).map(|i| (1000.0 + i as f64 * 4000.0, v[k][i % 4].to_owned())).collect())
}
/// Statistiche inventate per l'anteprima.
pub fn stats(span: crate::stats::Span) -> crate::stats::Sum {
    use crate::stats::*;
    let k = match span { Span::Week => 1, Span::Month => 4, Span::Year => 46, Span::All => 130 };
    let n = ["Gli Aquiloni", "Marta Neve", "Porto Vecchio", "Lume", "Treno 9", "Kappa Due"];
    let top = |i: usize| Top { t: Track { first: n[i].into(), ..tracks()[i].clone() }, plays: (31 - i as u32 * 4) * k, ms: (31 - i as u64 * 4) * k as u64 * 190_000 };
    let b = match span { Span::Week => 7, Span::Month => 31, Span::Year => 12, Span::All => 4 };
    let bars: Vec<(i64, u64)> = (0..b).map(|i| (match span { Span::Month => i + 1, Span::All => 2024 + i, _ => i }, ((i * 37 + 11) % 23 + 6) as u64 * 220_000 * k as u64)).collect();
    let ms = bars.iter().map(|b| b.1).sum();
    Sum { ms, plays: 120 * k, before: ms * 10 / 12, artists: (0..6).map(top).collect(), songs: (0..6).map(top).collect(), n_art: 23 * k as usize, n_song: 64 * k as usize, bars, star: Some(Star::New(n[1].into(), 14)), star_img: "demo:1".into(), first: 19_900, theirs: false }
}
