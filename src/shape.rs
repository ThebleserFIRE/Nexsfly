//! Scritture che non si disegnano lettera per lettera: indiane, araba, ebraica, thai e simili.
//! Le lettere si uniscono, si spostano e a volte vanno da destra a sinistra: qui le compongo e ne faccio un'immagine nitida.
use crate::word;
use ab_glyph::{Font, FontArc, FontRef, GlyphId, OutlinedGlyph, PxScale};
use eframe::egui::*;
use rustybuzz::{Direction, Face, UnicodeBuffer};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// (da, a, caratteri da provare: il primo che c'e' e che ha quel segno)
const SETS: &[(u32, u32, &[&str])] = &[
    (0x0900, 0x0DFF, &["NirmalaB.ttf", "Nirmala.ttc", "Nirmala.ttf", "NotoSansGurmukhi-Bold.ttf", "NotoSansDevanagari-Bold.ttf", "NotoSansTamil-Bold.ttf", "NotoSansBengali-Bold.ttf"]),
    (0x0530, 0x08FF, &["segoeuib.ttf", "segoeui.ttf", "tahomabd.ttf", "NotoSansArabic-Bold.ttf", "NotoSansHebrew-Bold.ttf"]),
    (0xFB00, 0xFEFF, &["segoeuib.ttf", "segoeui.ttf", "NotoSansArabic-Bold.ttf"]),
    (0x0E00, 0x0EFF, &["LeelaUIb.ttf", "LeelawUI.ttf", "leelawdb.ttf", "tahomabd.ttf", "NotoSansThai-Bold.ttf"]),
    (0x1780, 0x17FF, &["LeelaUIb.ttf", "LeelawUI.ttf"]),
    (0x0F00, 0x0FFF, &["himalaya.ttf"]),
    (0x1000, 0x109F, &["mmrtextb.ttf", "mmrtext.ttf"]),
    (0x10A0, 0x10FF, &["segoeuib.ttf", "segoeui.ttf"]),
    (0x1200, 0x139F, &["ebrimabd.ttf", "ebrima.ttf"]),
    (0x13A0, 0x167F, &["gadugib.ttf", "gadugi.ttf"]),
    (0x0700, 0x07FF, &["seguihis.ttf", "ebrimabd.ttf"]),
    (0x1800, 0x18AF, &["monbaiti.ttf"]),
    (0x1950, 0x197F, &["taileb.ttf", "taile.ttf"]),
    (0x1980, 0x19DF, &["ntailub.ttf", "ntailu.ttf"]),
    (0x1A00, 0x1A1F, &["LeelaUIb.ttf", "LeelawUI.ttf"]),
    (0x1C50, 0x1C7F, &["NirmalaB.ttf", "Nirmala.ttc", "Nirmala.ttf"]),
    (0x2D30, 0x2D7F, &["ebrimabd.ttf", "ebrima.ttf"]),
    (0x2D80, 0x2DDF, &["ebrimabd.ttf", "ebrima.ttf"]),
    (0xA000, 0xA4CF, &["msyi.ttf"]),
    (0xA840, 0xA87F, &["phagspab.ttf", "phagspa.ttf"]),
    (0xA980, 0xA9DF, &["javatext.ttf"]),
    (0xAB00, 0xAB2F, &["ebrimabd.ttf", "ebrima.ttf"]),
    (0xABC0, 0xABFF, &["NirmalaB.ttf", "Nirmala.ttc", "Nirmala.ttf"]),
    (0x1E900, 0x1E95F, &["ebrimabd.ttf", "ebrima.ttf"]),
];
fn set(c: char) -> Option<&'static [&'static str]> {
    let c = c as u32;
    SETS.iter().find(|s| (s.0..=s.1).contains(&c)).map(|s| s.2)
}
/// Serve comporre le lettere?
pub fn complex(s: &str) -> bool {
    s.chars().any(|c| c as u32 >= 0x0530 && set(c).is_some())
}

struct Ft { face: Face<'static>, font: FontArc }
type Key = (&'static [u8], u32);
/// I caratteri restano aperti: sono file letti a pezzi dal disco, non occupano memoria.
fn open(b: &'static [u8], i: u32) -> Option<&'static Ft> {
    static OPEN: Mutex<Vec<((usize, u32), Option<&'static Ft>)>> = Mutex::new(vec![]);
    let k = (b.as_ptr() as usize, i);
    let mut o = OPEN.lock().unwrap();
    if let Some(x) = o.iter().find(|x| x.0 == k) { return x.1 }
    let f = Face::from_slice(b, i).zip(FontRef::try_from_slice_and_index(b, i).ok()).map(|(face, font)| &*Box::leak(Box::new(Ft { face, font: FontArc::new(font) })));
    o.push((k, f));
    f
}
/// Il file e, nelle raccolte, il carattere piu' nero.
fn file(n: &str) -> Option<Key> {
    static SEEN: OnceLock<Mutex<HashMap<String, Option<Key>>>> = OnceLock::new();
    let mut m = SEEN.get_or_init(Default::default).lock().unwrap();
    *m.entry(n.to_owned()).or_insert_with(|| {
        let b = word::dirs().iter().find_map(|d| word::map(&format!("{d}{n}")))?;
        let n = rustybuzz::ttf_parser::fonts_in_collection(b).unwrap_or(1);
        let i = (0..n).filter_map(|i| Some((Face::from_slice(b, i)?.weight().to_number(), i))).max().map_or(0, |x| x.1);
        Some((b, i))
    })
}
struct G { f: &'static Ft, id: u16, x: f32, y: f32 }
/// Una parola composta. Le misure sono in parti dell'altezza (1 = grandezza del carattere).
struct Run { g: Vec<G>, w: f32 }

fn run(t: &str, base: &'static Ft, rtl: bool) -> Run {
    // pezzi con lo stesso carattere; i segni che si appoggiano restano con la lettera prima
    let has = |f: &Ft, c: char| f.face.glyph_index(c).is_some();
    let mut parts: Vec<(&'static Ft, String)> = vec![];
    for c in t.chars() {
        let joins = matches!(c as u32, 0x200B..=0x200F | 0x2060 | 0xFE00..=0xFE0F);
        let now = parts.last().map(|p| p.0);
        let f = match (set(c), now) {
            (_, Some(f)) if joins || (set(c).is_some() && !std::ptr::eq(f, base) && has(f, c)) => f,
            (Some(s), _) => s.iter().filter_map(|n| file(n)).filter_map(|k| open(k.0, k.1)).find(|f| has(f, c)).unwrap_or(base),
            (None, Some(f)) if !c.is_alphanumeric() && has(f, c) => f,
            _ => base,
        };
        match parts.last_mut().filter(|p| std::ptr::eq(p.0, f)) { Some(p) => p.1.push(c), None => parts.push((f, c.to_string())) }
    }
    if rtl { parts.reverse() }
    let mut o = Run { g: vec![], w: 0.0 };
    for (f, s) in parts {
        let mut b = UnicodeBuffer::new();
        b.push_str(&s);
        b.guess_segment_properties();
        // i numeri dentro l'arabo restano da sinistra
        if rtl && !s.chars().any(|c| c.is_ascii_alphanumeric()) { b.set_direction(Direction::RightToLeft) }
        let u = 1.0 / f.face.units_per_em() as f32;
        let r = rustybuzz::shape(&f.face, &[], b);
        for (i, p) in r.glyph_infos().iter().zip(r.glyph_positions()) {
            o.g.push(G { f, id: i.glyph_id as u16, x: o.w + p.x_offset as f32 * u, y: -(p.y_offset as f32) * u });
            o.w += p.x_advance as f32 * u;
        }
    }
    o
}
fn outline(g: &G, em: f32, x: f32, y: f32) -> Option<OutlinedGlyph> {
    // ab_glyph misura dall'alto al basso del carattere, non sulla sua grandezza nominale
    let k = em * g.f.font.height_unscaled() / g.f.font.units_per_em()?;
    g.f.font.outline_glyph(GlyphId(g.id).with_scale_and_position(PxScale::from(k), ab_glyph::point(x + g.x * em, y + g.y * em)))
}
fn base(b: Option<&'static [u8]>) -> Option<&'static Ft> {
    b.and_then(|b| open(b, 0)).or_else(|| ["seguisb.ttf", "segoeuib.ttf", "segoeui.ttf"].iter().filter_map(|n| file(n)).find_map(|k| open(k.0, k.1)))
}
/// La parola grande: contorni pronti da disegnare, larga al massimo `max`.
pub fn word(t: &str, font: Option<&'static [u8]>, px: f32, max: f32) -> Option<Vec<OutlinedGlyph>> {
    let b = base(font)?;
    let r = run(t, b, unicode_bidi::BidiInfo::new(t, None).has_rtl());
    let em = (px * 0.72).min(max / r.w.max(0.01));
    Some(r.g.iter().filter_map(|g| outline(g, em, 0.0, 0.0)).collect())
}

/// Un testo gia' impaginato, parola per parola.
pub struct Block {
    pub size: Vec2,
    /// dove sta, dove sta nell'immagine, quale parola e'
    words: Vec<(Rect, Rect, usize)>,
    tex: TextureHandle,
    bytes: usize,
}
impl Block {
    pub fn count(&self) -> usize { self.words.iter().map(|w| w.2 + 1).max().unwrap_or(1) }
    /// `at`: in alto a sinistra. Ogni parola puo' avere il suo colore.
    pub fn shape(&self, at: Pos2, c: impl Fn(usize) -> Color32) -> Shape {
        let mut m = Mesh::with_texture(self.tex.id());
        for (r, uv, i) in &self.words { m.add_rect_with_uv(r.translate(at.to_vec2()), *uv, c(*i)) }
        Shape::mesh(m)
    }
    /// Come `shape`, ma ogni parola puo' anche spostarsi e cambiare grandezza.
    pub fn shape_by(&self, at: Pos2, c: impl Fn(usize) -> (Color32, Vec2, f32)) -> Shape {
        let mut m = Mesh::with_texture(self.tex.id());
        for (r, uv, i) in &self.words {
            let (col, d, k) = c(*i);
            m.add_rect_with_uv(Rect::from_center_size(at + r.center().to_vec2() + d, r.size() * k), *uv, col)
        }
        Shape::mesh(m)
    }
}
/// Impagina e disegna. `al`: 0 sinistra, 1 centro, 2 destra, 3 dal lato naturale della lingua. `one`: una riga sola, tagliata.
#[allow(clippy::too_many_arguments)]
pub fn block(ctx: &Context, t: &str, font: Option<&'static [u8]>, size: f32, width: f32, al: u8, one: bool) -> Option<Arc<Block>> {
    type Kept = HashMap<(String, usize, u32, u32, u8, bool), (Arc<Block>, u64)>;
    static KEPT: OnceLock<Mutex<Kept>> = OnceLock::new();
    let ppp = ctx.pixels_per_point();
    let (em, wide) = ((size * ppp * 2.0).round() / 2.0, (width * ppp).max(8.0));
    let key = (t.to_owned(), font.map_or(0, |f| f.as_ptr() as usize), (em * 2.0) as u32, wide as u32, al, one);
    let mut k = KEPT.get_or_init(Default::default).lock().unwrap();
    let now = ctx.cumulative_pass_nr();
    if let Some(b) = k.get_mut(&key) { b.1 = now; return Some(b.0.clone()) }
    let b = Arc::new(make(ctx, t, base(font)?, em, wide, al, one, ppp)?);
    // ne restano in memoria poche: se ne vanno quelle che non si vedono piu'. Quelle in uso mai, se no si rifanno a ogni giro
    if k.len() > 90 || k.values().map(|b| b.0.bytes).sum::<usize>() > 24 << 20 { k.retain(|_, b| b.1 + 3 >= now) }
    k.insert(key, (b.clone(), now));
    Some(b)
}
#[allow(clippy::too_many_arguments)]
fn make(ctx: &Context, t: &str, base: &'static Ft, em: f32, wide: f32, al: u8, one: bool, ppp: f32) -> Option<Block> {
    let bi = unicode_bidi::BidiInfo::new(t, None);
    let right = bi.paragraphs.first().is_some_and(|p| p.level.is_rtl());
    let mut words: Vec<(Run, unicode_bidi::Level)> = vec![];
    let mut at = 0;
    for w in t.split_whitespace() {
        at += t[at..].find(w).unwrap_or(0);
        let lv = w.char_indices().find(|c| c.1.is_alphanumeric()).map_or(bi.levels.get(at), |c| bi.levels.get(at + c.0)).copied().unwrap_or(unicode_bidi::Level::ltr());
        words.push((run(w, base, lv.is_rtl()), lv));
        at += w.len();
    }
    if words.is_empty() { return None }
    // in thai la frase e' una parola sola: se non ci sta si rimpicciolisce, non si puo' spezzare
    let most = words.iter().map(|w| w.0.w).fold(0.0, f32::max) * em;
    let em = if !one && most > wide { em * wide / most } else { em };
    let (gap, step) = (em * 0.27, (em * 1.42).round());
    // a capo
    let mut rows: Vec<Vec<usize>> = vec![vec![]];
    let mut x = 0.0;
    for (i, w) in words.iter().enumerate() {
        let l = w.0.w * em;
        if !one && x > 0.0 && x + l > wide { rows.push(vec![]); x = 0.0 }
        rows.last_mut()?.push(i);
        x += l + gap;
    }
    let lens: Vec<f32> = rows.iter().map(|r| r.iter().map(|i| words[*i].0.w * em).sum::<f32>() + gap * (r.len().max(1) - 1) as f32).collect();
    let most = lens.iter().copied().fold(0.0, f32::max);
    let full = if al == 0 || one { most.min(wide) } else { wide };
    let pad = (em * 0.3).ceil();
    // l'immagine e' larga solo quanto serve: la colonna vuota si salta
    let shift = |l: f32| match al { _ if one => 0.0, 1 => (full - l) / 2.0, 2 => full - l, 3 if right => full - l, _ => 0.0 };
    let left = lens.iter().map(|l| shift(*l)).fold(f32::MAX, f32::min);
    let (tw, th) = ((most.min(if one { wide } else { f32::MAX }) + pad * 2.0).ceil().clamp(1.0, 4096.0) as usize, (step * rows.len() as f32 + pad * 2.0) as usize);
    let mut a = vec![0u8; tw * th];
    let mut out = vec![];
    for (ri, (row, l)) in rows.iter().zip(&lens).enumerate() {
        // ordine visivo: i tratti da destra a sinistra si girano
        let mut v = row.clone();
        let hi = row.iter().map(|i| words[*i].1.number()).max().unwrap_or(0);
        for lv in (1..=hi).rev() {
            let mut i = 0;
            while i < v.len() {
                let j = (i..v.len()).find(|j| words[v[*j]].1.number() < lv).unwrap_or(v.len());
                if j > i { v[i..j].reverse() }
                i = j.max(i + 1);
            }
        }
        let (mut x, y) = (shift(*l), (step * ri as f32 + em * 1.06).round());
        for (n, i) in v.iter().enumerate() {
            let w = &words[*i].0;
            for g in &w.g {
                let Some(o) = outline(g, em, x - left + pad, y + pad) else { continue };
                let b = o.px_bounds();
                o.draw(|gx, gy, c| {
                    let (px, py) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
                    if px >= 0 && py >= 0 && (px as usize) < tw && (py as usize) < th {
                        let p = &mut a[py as usize * tw + px as usize];
                        *p = (*p).max((c.clamp(0.0, 1.0) * 255.0) as u8);
                    }
                });
            }
            let (x0, x1) = (x - if n == 0 { pad } else { gap / 2.0 }, x + w.w * em + if n + 1 == v.len() { pad } else { gap / 2.0 });
            let x1 = x1.min(left + tw as f32 - pad);
            let (y0, y1) = (step * ri as f32 - if ri == 0 { pad } else { 0.0 }, step * (ri + 1) as f32 + if ri + 1 == rows.len() { pad } else { 0.0 });
            if x1 > x0 {
                let uv = |x: f32, y: f32| pos2((x - left + pad) / tw as f32, (y + pad) / th as f32);
                out.push((Rect::from_min_max(pos2(x0, y0) / ppp, pos2(x1, y1) / ppp), Rect::from_min_max(uv(x0, y0), uv(x1, y1)), *i));
            }
            x += w.w * em + gap;
        }
    }
    let img = ColorImage::new([tw, th], a.iter().map(|v| Color32::from_white_alpha(*v)).collect());
    Some(Block { size: vec2(full, step * rows.len() as f32) / ppp, words: out, bytes: tw * th * 4, tex: ctx.load_texture("composto", img, TextureOptions::LINEAR) })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn riconosce_le_scritture() {
        for s in ["ਪੰਜਾਬੀ", "हिन्दी", "العربية", "עברית", "ไทย", "ok ਗੱਭਰੂ"] { assert!(complex(s), "{s}") }
        for s in ["ciao è ñ", "привет", "日本語", "한국어", "Ελλάδα", "♪ “ok” …"] { assert!(!complex(s), "{s}") }
    }
}
