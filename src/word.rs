//! La parola grande: disegnata alla misura esatta dello schermo, lettera per lettera, cosi' resta nitida.
use ab_glyph::{Font, FontArc, GlyphId, PxScale, ScaleFont};
use eframe::egui::*;

pub const FONTS: &[(&str, &[&str])] = &[
    ("Pieno", &["seguibl.ttf", "segoeuib.ttf"]),
    ("Leggero", &["segoeuil.ttf", "segoeui.ttf"]),
    ("Stretto", &["bahnschrift.ttf"]),
    ("Massiccio", &["impact.ttf"]),
    ("Elegante", &["georgiab.ttf"]),
    ("Codice", &["consolab.ttf"]),
    ("Morbido", &["trebucbd.ttf"]),
    ("Classico", &["timesbd.ttf"]),
    ("Pulito", &["verdanab.ttf"]),
    ("Nero", &["ariblk.ttf"]),
    ("Fumetto", &["comicbd.ttf"]),
    ("A mano", &["segoeprb.ttf"]),
    ("Corsivo", &["segoescb.ttf"]),
    ("Penna", &["Inkfree.ttf"]),
    ("Libro", &["constanb.ttf"]),
    ("Giornale", &["framd.ttf"]),
];
pub fn dirs() -> Vec<String> {
    let mut v = vec![std::env::var("WINDIR").unwrap_or("C:\\Windows".into()) + "/Fonts/"];
    if let Ok(l) = std::env::var("LOCALAPPDATA") {
        v.push(l + "/Microsoft/Windows/Fonts/");
    }
    if cfg!(not(windows)) {
        v.push("/usr/share/fonts/truetype/scena/".into());
    }
    v
}
/// Il file del carattere resta su disco e si legge a pezzi: cosi' non occupa memoria del programma.
pub fn map(path: &str) -> Option<&'static [u8]> {
    static OPEN: std::sync::Mutex<Vec<(String, &'static [u8])>> = std::sync::Mutex::new(vec![]);
    let mut o = OPEN.lock().unwrap();
    if let Some(x) = o.iter().find(|x| x.0 == path) {
        return Some(x.1);
    }
    let f = std::fs::File::open(path).ok()?;
    let m: &'static memmap2::Mmap = Box::leak(Box::new(unsafe { memmap2::Mmap::map(&f) }.ok()?));
    o.push((path.into(), m));
    Some(m)
}
pub fn bytes(font: u8, file: &str) -> Option<&'static [u8]> {
    if !file.is_empty() {
        if let Some(b) = map(file) {
            if b.len() < 30_000_000 && FontArc::try_from_slice(b).is_ok() {
                return Some(b);
            }
        }
    }
    let names = FONTS[font as usize % FONTS.len()].1;
    names.iter().chain(&["segoeuib.ttf", "seguibl.ttf"]).find_map(|n| dirs().iter().find_map(|d| map(&format!("{d}{n}"))))
}
/// Giapponese, coreano e cinese, i piu' neri che ci sono. Nessuno li ha tutti: prima quello di `l`, poi gli altri.
fn asian(l: &str) -> Vec<FontArc> {
    let mut v = [("ja", &["YuGothB.ttc", "YuGothM.ttc", "meiryob.ttc", "msgothic.ttc"][..]), ("ko", &["malgunbd.ttf", "malgun.ttf", "gulim.ttc"][..]), ("zh-CN", &["msyhbd.ttc", "msyh.ttc", "simsun.ttc"][..]), ("zh-TW", &["msjhbd.ttc", "msjh.ttc", "mingliub.ttc"][..])];
    v.sort_by_key(|x| x.0 != l);
    v.iter().filter_map(|x| x.1.iter().find_map(|n| dirs().iter().find_map(|d| map(&format!("{d}{n}"))))).filter_map(|b| FontArc::try_from_slice(b).ok()).collect()
}
struct Gl {
    r: Rect,  // posizione in pixel dentro la parola
    uv: Rect, // dove sta nella trama
}
#[derive(Default)]
pub struct Word {
    key: (u8, String),
    font: Option<FontArc>,
    /// Caratteri asiatici di riserva, prima quello della lingua `asia`.
    back: Vec<FontArc>,
    asia: &'static str,
    text: String,
    px: f32,
    gl: Vec<Gl>,
    pub size: Vec2,
    tex: Option<TextureHandle>,
    glow: Option<(TextureHandle, Rect)>,
    idle: u16,
}
impl Word {
    /// Da chiamare a ogni giro: se la parola non si vede da un po' la sua immagine si butta.
    pub fn rest(&mut self) {
        if self.tex.is_none() { return }
        self.idle += 1;
        if self.idle > 240 { self.tex = None; self.glow = None; self.gl.clear(); self.text.clear(); self.idle = 0 }
    }
    fn face<'a>(&'a self, c: char) -> Option<(&'a FontArc, GlyphId)> {
        let f = self.font.as_ref()?;
        let g = f.glyph_id(c);
        if g.0 == 0 {
            if let Some(x) = self.back.iter().map(|b| (b, b.glyph_id(c))).find(|x| x.1.0 != 0) { return Some(x) }
        }
        Some((f, g))
    }
    /// `px`: altezza in pixel veri. Se la parola e' piu' larga di `max` la rimpicciolisce.
    /// `song`: lingua asiatica della canzone: una parola di soli ideogrammi non dice se e' cinese o giapponese.
    #[allow(clippy::too_many_arguments)]
    pub fn set(&mut self, ctx: &Context, font: u8, file: &str, text: &str, px: f32, max: f32, glow: bool, song: &'static str) {
        self.idle = 0;
        if self.font.is_none() || self.key != (font, file.to_owned()) {
            self.key = (font, file.to_owned());
            self.font = bytes(font, file).and_then(|b| FontArc::try_from_slice(b).ok());
            self.text.clear();
        }
        if text.is_empty() || (self.text == text && (self.px - px).abs() < 0.5) {
            return;
        }
        if let Some(l) = crate::ui::asian(text).map(|l| if song.is_empty() || matches!(l, "ja" | "ko") { l } else { song }).filter(|l| *l != self.asia) {
            self.asia = l;
            self.back = asian(l);
        }
        self.text = text.to_owned();
        self.px = px;
        self.gl.clear();
        let width = |s: &Self, px: f32| -> f32 {
            let (mut x, mut last) = (0.0, None);
            for c in text.chars() {
                let Some((f, g)) = s.face(c) else { continue };
                let sf = f.as_scaled(PxScale::from(px));
                x += last.map_or(0.0, |l| sf.kern(l, g)) + sf.h_advance(g) - px * 0.018;
                last = Some(g);
            }
            x
        };
        let px0 = px;
        let w = width(self, px);
        let px = if w > max { px * max / w } else { px }.clamp(8.0, 700.0);
        // prima le forme, poi la trama grande quanto basta
        let (mut x, mut last, mut out, mut asc) = (0.0, None, vec![], 0.0f32);
        let whole = if crate::shape::complex(text) { crate::shape::word(text, bytes(font, file), px0, max) } else { None };
        let done = whole.is_some();
        if let Some(v) = whole { out = v }
        for c in text.chars().filter(|_| !done) {
            let Some((f, g)) = self.face(c) else { continue };
            let sf = f.as_scaled(PxScale::from(px));
            asc = asc.max(sf.ascent());
            x += last.map_or(0.0, |l| sf.kern(l, g));
            if let Some(o) = f.outline_glyph(g.with_scale_and_position(PxScale::from(px), ab_glyph::point(x, 0.0))) {
                out.push(o);
            }
            x += sf.h_advance(g) - px * 0.018;
            last = Some(g);
        }
        let (mut top, mut bot) = (0.0f32, 0.0f32);
        for o in &out {
            top = top.min(o.px_bounds().min.y);
            bot = bot.max(o.px_bounds().max.y);
        }
        let h = (bot - top).ceil().max(1.0) as usize + 2;
        let tw: usize = out.iter().map(|o| o.px_bounds().width() as usize + 3).sum::<usize>().max(1);
        let mut a = vec![0u8; tw * h];
        let (mut cx, mut lo, mut hi) = (1usize, f32::MAX, f32::MIN);
        for o in &out {
            let b = o.px_bounds();
            let (gw, gh) = (b.width() as usize, b.height() as usize);
            let y0 = (b.min.y - top) as usize + 1;
            o.draw(|x, y, v| {
                let i = (y0 + y as usize) * tw + cx + x as usize;
                if let Some(p) = a.get_mut(i) {
                    *p = (v.clamp(0.0, 1.0) * 255.0) as u8;
                }
            });
            self.gl.push(Gl { r: Rect::from_min_size(pos2(b.min.x, b.min.y - top), vec2(gw as f32, gh as f32)).expand(1.0), uv: Rect::from_min_max(pos2((cx - 1) as f32 / tw as f32, (y0 - 1) as f32 / h as f32), pos2((cx + gw + 1) as f32 / tw as f32, (y0 + gh + 1) as f32 / h as f32)) });
            lo = lo.min(b.min.x);
            hi = hi.max(b.max.x);
            cx += gw + 3;
        }
        for g in &mut self.gl {
            g.r = g.r.translate(vec2(-lo, 0.0));
        }
        self.size = vec2((hi - lo).max(1.0), bot - top);
        let img = ColorImage::new([tw, h], a.iter().map(|v| Color32::from_white_alpha(*v)).collect());
        match &mut self.tex {
            Some(t) => t.set(img, TextureOptions::LINEAR),
            None => self.tex = Some(ctx.load_texture("parola", img, TextureOptions::LINEAR)),
        }
        // alone: copia piccola e sfocata, morbida davvero
        self.glow = if glow {
            let k = (px / 14.0).max(2.0);
            let pad = 9usize;
            let (w2, h2) = ((self.size.x / k).ceil() as usize + pad * 2, (self.size.y / k).ceil() as usize + pad * 2);
            let mut b = vec![0f32; w2 * h2];
            for g in &self.gl {
                let (ux, uy) = (g.uv.min.x * tw as f32, g.uv.min.y * h as f32);
                for y in 0..g.r.height() as usize {
                    for x in 0..g.r.width() as usize {
                        let v = a.get((uy as usize + y) * tw + ux as usize + x).copied().unwrap_or(0);
                        if v > 0 {
                            let (px, py) = (((g.r.min.x + x as f32) / k).max(0.0) as usize + pad, ((g.r.min.y + y as f32) / k).max(0.0) as usize + pad);
                            if let Some(p) = b.get_mut(py.min(h2 - 1) * w2 + px.min(w2 - 1)) {
                                *p += v as f32 / 255.0 / (k * k);
                            }
                        }
                    }
                }
            }
            for _ in 0..3 {
                b = blur(&b, w2, h2, 2);
            }
            let img = ColorImage::new([w2, h2], b.iter().map(|v| Color32::from_white_alpha((v.min(1.0) * 255.0) as u8)).collect());
            let t = match self.glow.take() {
                Some((mut t, _)) => { t.set(img, TextureOptions::LINEAR); t }
                None => ctx.load_texture("alone", img, TextureOptions::LINEAR),
            };
            Some((t, Rect::from_min_size(Pos2::ZERO - Vec2::splat(pad as f32 * k), vec2(w2 as f32 * k, h2 as f32 * k))))
        } else {
            None
        };
    }
    /// `each(i, n)`: spostamento (in frazioni dell'altezza), scala e opacita' di ogni lettera.
    #[allow(clippy::too_many_arguments)]
    pub fn paint(&self, p: &Painter, ppp: f32, c: Pos2, scale: f32, color: Color32, alpha: f32, glow: (Color32, f32), each: impl Fn(usize, usize) -> (Vec2, f32, f32)) {
        let Some(t) = &self.tex else { return };
        let k = scale / ppp;
        let at = |q: Pos2| c + (q.to_vec2() - self.size / 2.0) * k;
        if let (Some((g, r)), true) = (&self.glow, glow.1 > 0.01) {
            p.image(g.id(), Rect::from_min_max(at(r.min), at(r.max)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), glow.0.gamma_multiply((glow.1 * alpha).min(1.0)));
        }
        let mut m = Mesh::with_texture(t.id());
        let n = self.gl.len();
        for (i, g) in self.gl.iter().enumerate() {
            let (d, s, a) = each(i, n);
            if a <= 0.0 {
                continue;
            }
            let r = Rect::from_min_max(at(g.r.min), at(g.r.max));
            let r = Rect::from_center_size(r.center() + d * self.size.y * k, r.size() * s);
            m.add_rect_with_uv(r, g.uv, color.gamma_multiply((a * alpha).clamp(0.0, 1.0)));
        }
        p.add(Shape::mesh(m));
    }
}
fn blur(a: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let pass = |a: &[f32], w: usize, h: usize| {
        let mut o = vec![0f32; w * h]; // riga per riga, gia' girata
        for y in 0..h {
            for x in 0..w {
                let (lo, hi) = (x.saturating_sub(r), (x + r).min(w - 1));
                o[x * h + y] = (lo..=hi).map(|i| a[y * w + i]).sum::<f32>() / (2 * r + 1) as f32;
            }
        }
        o
    };
    pass(&pass(a, w, h), h, w)
}

#[cfg(test)]
mod tests {
    /// Il carattere giapponese non ha le lettere coreane: la parola grande mostrava quadratini.
    #[test]
    #[cfg(windows)]
    fn parole_asiatiche_complete() {
        use ab_glyph::Font;
        for (l, t) in [("ja", "夜の街"), ("ko", "꾸미기사랑"), ("zh-CN", "个性化这"), ("zh-TW", "個人化體")] {
            let v = super::asian(l);
            for c in t.chars() { assert!(v.iter().any(|f| f.glyph_id(c).0 != 0), "{l} {c}") }
        }
    }
}
