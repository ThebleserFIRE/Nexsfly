//! Pezzi comuni: molle, testo, icone, vetro, comandi in stile iOS.
use super::App;
use crate::fx;
use eframe::egui::*;
use std::sync::Arc;

#[derive(Default, Clone, Copy, Debug)]
pub struct Sp(pub f32, pub f32);
impl Sp {
    /// Molla senza rimbalzo: se cambi idea a meta' riparte da dove si trova, senza scatti.
    pub fn to(&mut self, t: f32, w: f32, dt: f32) -> bool {
        let (d, e) = (self.0 - t, (-w * dt).exp());
        let k = (self.1 + w * d) * dt;
        self.0 = t + (d + k) * e;
        self.1 = (self.1 - w * k) * e;
        // il margine non cresce con la distanza: una lista lunga deve fermarsi dolce come una corta
        let s = t.abs().clamp(1.0, 50.0);
        if (self.0 - t).abs() < 0.0008 * s && self.1.abs() < 0.01 * s {
            *self = Sp(t, 0.0);
            return false;
        }
        true
    }
}
// ritmi: rapido per pulsanti, morbido per pannelli, calmo per i cambi di scena
pub const SNAP: f32 = 24.0;
pub const SOFT: f32 = 15.0;
pub const HERO: f32 = 10.0;
pub fn out(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(4)
}
pub fn col(c: [f32; 3]) -> Color32 {
    let f = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
    Color32::from_rgb(f(c[0]), f(c[1]), f(c[2]))
}
pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}
pub fn wh(a: f32) -> Color32 {
    Color32::from_white_alpha((a.clamp(0.0, 1.0) * 255.0) as u8)
}
pub fn bl(a: f32) -> Color32 {
    Color32::from_black_alpha((a.clamp(0.0, 1.0) * 255.0) as u8)
}
pub const INK: Color32 = Color32::from_rgb(18, 20, 30);
pub fn b(s: f32) -> FontId {
    FontId::new(s, FontFamily::Name("b".into()))
}
pub fn rg(s: f32) -> FontId {
    FontId::proportional(s)
}
pub fn lay(p: &Painter, t: &str, f: FontId, c: Color32, w: f32) -> Arc<Galley> {
    let mut j = text::LayoutJob::simple_singleline(t.to_owned(), f, c);
    j.wrap = text::TextWrapping { max_width: w.max(8.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    p.layout_job(j)
}
thread_local! { static DRIFT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// Mentre qualcosa si muove le scritte seguono il movimento senza scatti di un pixel; da ferme tornano allineate e nitide.
pub fn drift(on: bool) { DRIFT.with(|d| d.set(on)) }
/// Una molla ancora in viaggio tra 0 e 1.
pub fn going(v: f32) -> bool { v > 0.002 && v < 0.998 }
fn show(p: &Painter, s: Shape) {
    if DRIFT.with(|d| d.get()) { p.extend(loose(p.ctx(), vec![s], p.ctx().pixels_per_point()).into_iter().map(Shape::mesh)); } else { p.add(s); }
}
/// Triangoli di una forma nella posizione esatta, senza arrotondarla ai pixel.
pub fn loose(ctx: &Context, shapes: Vec<Shape>, ppp: f32) -> Vec<Mesh> {
    if shapes.is_empty() { return vec![] }
    let old = ctx.tessellation_options_mut(|o| { let k = *o; o.round_text_to_pixels = false; o.round_rects_to_pixels = false; o.round_line_segments_to_pixels = false; k });
    let v = shapes.into_iter().map(|shape| epaint::ClippedShape { clip_rect: Rect::EVERYTHING, shape }).collect();
    let o = ctx.tessellate(v, ppp).into_iter().filter_map(|p| match p.primitive { epaint::Primitive::Mesh(m) => Some(m), _ => None }).collect();
    ctx.tessellation_options_mut(|o| *o = old);
    o
}
/// Scritte pronte per il disegno rifinito: ogni lettera ha un po' di margine, cosi' il bordo sfuma bene.
pub fn letters(ctx: &Context, shapes: Vec<Shape>, grow: f32, f: impl Fn(Pos2) -> Pos2, a: impl Fn(Pos2) -> f32, out: &mut Vec<fx::Lot>) {
    for m in loose(ctx, shapes, ctx.pixels_per_point()) {
        let (mut v, mut n) = (Vec::with_capacity(m.vertices.len()), Vec::with_capacity(m.vertices.len() * 3 / 2));
        for q in m.vertices.chunks_exact(4) {
            let (p0, p1, u0, u1) = (q[0].pos, q[3].pos, q[0].uv, q[3].uv);
            let (w, h) = (p1.x - p0.x, p1.y - p0.y);
            if w < 0.01 || h < 0.01 { continue }
            let g = vec2((u1.x - u0.x) / w, (u1.y - u0.y) / h) * grow;
            let r = [u0.x.min(u1.x), u0.y.min(u1.y), u0.x.max(u1.x), u0.y.max(u1.y)];
            let c = q[0].color.gamma_multiply(a(p0.lerp(p1, 0.5)).clamp(0.0, 1.0)).to_array();
            let k = v.len() as u32;
            for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let p = f(pos2(if x == 0 { p0.x - grow } else { p1.x + grow }, if y == 0 { p0.y - grow } else { p1.y + grow }));
                v.push(fx::Vx { p: p.into(), uv: [if x == 0 { u0.x - g.x } else { u1.x + g.x }, if y == 0 { u0.y - g.y } else { u1.y + g.y }], r, c });
            }
            n.extend([k, k + 1, k + 2, k + 2, k + 1, k + 3]);
        }
        out.push((m.texture_id, v, n));
    }
}
/// Una copertina per il disegno rifinito, su una griglia: in prospettiva non si piega.
pub fn tile(t: TextureId, r: Rect, uvr: Rect, f: impl Fn(Pos2) -> Pos2, c: impl Fn(Pos2) -> Color32) -> fx::Lot {
    let (mut v, mut n, k) = (vec![], vec![], 10u32);
    for y in 0..=k { for x in 0..=k {
        let u = pos2(x as f32 / k as f32, y as f32 / k as f32);
        v.push(fx::Vx { p: f(r.min + u.to_vec2() * r.size()).into(), uv: (uvr.min + u.to_vec2() * uvr.size()).into(), r: [0.0, 0.0, 1.0, 1.0], c: c(u).to_array() });
    } }
    for y in 0..k { for x in 0..k { let i = y * (k + 1) + x; n.extend([i, i + 1, i + k + 1, i + 1, i + k + 2, i + k + 1]); } }
    (t, v, n)
}
/// Porta una misura sul pixel piu' vicino.
pub fn snap(ctx: &Context, v: f32) -> f32 { let k = ctx.pixels_per_point(); (v * k).round() / k }
/// Riga di testo come forma, in qualunque scrittura. `al`: 0 parte da `pos`, 1 centrata su `pos`.
pub fn line(p: &Painter, pos: Pos2, t: &str, f: FontId, c: Color32, w: f32, al: u8) -> (Shape, Vec2) {
    if crate::shape::complex(t) {
        if let Some(b) = crate::shape::block(p.ctx(), t, None, f.size, w, 0, true) {
            let at = if al == 1 { pos - b.size / 2.0 } else { pos - vec2(0.0, f.size * 0.12) };
            return (b.shape(at, |_| c), b.size);
        }
    }
    let g = lay(p, t, f, c, w);
    let s = g.size();
    (Shape::galley(if al == 1 { pos - s / 2.0 } else { pos }, g, c), s)
}
pub fn put(p: &Painter, pos: Pos2, t: &str, f: FontId, c: Color32, w: f32) -> Rect {
    let (s, z) = line(p, pos, t, f, c, w, 0);
    show(p, s);
    Rect::from_min_size(pos, z)
}
pub fn mid(p: &Painter, pos: Pos2, t: &str, f: FontId, c: Color32, w: f32) -> Rect {
    let (s, z) = line(p, pos, t, f, c, w, 1);
    show(p, s);
    Rect::from_center_size(pos, z)
}
/// Testo che va a capo, anche nelle scritture complesse: la forma (da mettere con `show_at`) e quanto e' grande.
pub fn para(p: &Painter, t: &str, f: FontId, c: Color32, w: f32) -> (Shape, Vec2) {
    if crate::shape::complex(t) {
        if let Some(b) = crate::shape::block(p.ctx(), t, None, f.size, w, 0, false) { return (b.shape(Pos2::ZERO, |_| c), b.size) }
    }
    let g = p.layout(t.to_owned(), f, c, w);
    let s = g.size();
    (Shape::galley(Pos2::ZERO, g, c), s)
}
pub fn show_at(p: &Painter, mut s: Shape, at: Pos2) {
    s.translate(at.to_vec2());
    show(p, s);
}
/// Da un colore all'altro.
pub fn mix_col(a: Color32, b: Color32, k: f32) -> Color32 { a.lerp_to_gamma(b, k.clamp(0.0, 1.0)) }
pub fn uv() -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
}
pub fn pic(p: &Painter, r: Rect, t: Option<TextureId>, a: f32) {
    match t {
        Some(t) => { p.image(t, r, uv(), wh(a)); }
        None => { p.rect_filled(r, r.width() * if r.width() < 80.0 { 0.17 } else { 0.09 }, wh(0.09 * a)); }
    }
}
pub fn time(ms: f64) -> String {
    let s = (ms / 1000.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}
pub fn mixf(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum I { Play, Pause, Next, Prev, Home, Search, Mini, Full, Tune, Vol, X, Plus, Minus, Dots, Grow, Side, Cover, Disc, Cd, Story, Ring, None, Word, Lines, All, Star, Back, Shuf, Smart, Rep, Rep1, Undo, Redo, Pen, Queue, Help, Key, Pad, Power, Clock, Heart, HeartOn, ListAdd, Radio, User, Copy, Out, NextUp, Globe }
pub fn icon(p: &Painter, i: I, c: Pos2, s: f32, k: Color32) {
    let q = |x: f32, y: f32| c + vec2(x, y) * s;
    let tri = |a: Pos2, b: Pos2, d: Pos2| { p.add(Shape::convex_polygon(vec![a, b, d], k, Stroke::new(s * 0.1, k))); };
    let r = |x0: f32, y0: f32, x1: f32, y1: f32| { p.rect_filled(Rect::from_min_max(q(x0, y0), q(x1, y1)), s * 0.07, k); };
    let st = Stroke::new((s * 0.105).max(1.3), k);
    let l = |v: &[(f32, f32)]| { p.add(Shape::line(v.iter().map(|a| q(a.0, a.1)).collect(), st)); };
    let bx = |x: f32, y: f32, rr: f32| { p.rect_stroke(Rect::from_center_size(c, vec2(x, y) * s), rr * s, st, StrokeKind::Middle); };
    let ink = k;
    match i {
        I::Play => tri(q(-0.27, -0.38), q(0.4, 0.0), q(-0.27, 0.38)),
        I::Pause => { r(-0.35, -0.43, -0.1, 0.43); r(0.1, -0.43, 0.35, 0.43) }
        I::Next => { tri(q(-0.42, -0.3), q(-0.02, 0.0), q(-0.42, 0.3)); tri(q(0.04, -0.3), q(0.44, 0.0), q(0.04, 0.3)) }
        I::Prev => { tri(q(0.42, -0.3), q(0.02, 0.0), q(0.42, 0.3)); tri(q(-0.04, -0.3), q(-0.44, 0.0), q(-0.04, 0.3)) }
        I::Home => { l(&[(-0.44, 0.0), (0.0, -0.4), (0.44, 0.0)]); l(&[(-0.3, -0.06), (-0.3, 0.4), (0.3, 0.4), (0.3, -0.06)]); }
        I::Search => { p.circle_stroke(q(-0.08, -0.08), s * 0.3, st); l(&[(0.15, 0.15), (0.4, 0.4)]) }
        I::Mini => { bx(0.9, 0.7, 0.14); r(0.02, 0.0, 0.34, 0.24) }
        I::Full => for (a, d) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { l(&[(0.1 * a, 0.37 * d), (0.37 * a, 0.37 * d), (0.37 * a, 0.1 * d)]) },
        I::Grow => { l(&[(0.06, -0.36), (0.36, -0.36), (0.36, -0.06)]); l(&[(-0.06, 0.36), (-0.36, 0.36), (-0.36, 0.06)]); l(&[(0.34, -0.34), (-0.34, 0.34)]) }
        I::Tune => for (y, x) in [(-0.27, 0.16), (0.27, -0.16)] { l(&[(-0.42, y), (0.42, y)]); p.circle_filled(q(x, y), s * 0.15, k); },
        I::Vol => { r(-0.44, -0.13, -0.22, 0.13); tri(q(-0.32, 0.0), q(-0.03, -0.29), q(-0.03, 0.29)); for a in [0.17, 0.35] { let v: Vec<Pos2> = (-6..=6).map(|i| { let t = i as f32 * 0.13; q(-0.02 + a * t.cos(), a * t.sin()) }).collect(); p.add(Shape::line(v, Stroke::new(s * 0.085, k))); } }
        I::X => { l(&[(-0.27, -0.27), (0.27, 0.27)]); l(&[(0.27, -0.27), (-0.27, 0.27)]) }
        I::Plus => { l(&[(-0.3, 0.0), (0.3, 0.0)]); l(&[(0.0, -0.3), (0.0, 0.3)]) }
        I::Minus => l(&[(-0.3, 0.0), (0.3, 0.0)]),
        I::Dots => for x in [-0.3, 0.0, 0.3] { p.circle_filled(q(x, 0.0), s * 0.085, k); },
        I::Side => { bx(0.84, 0.68, 0.14); l(&[(-0.14, -0.34), (-0.14, 0.34)]) }
        I::Back => l(&[(0.14, -0.3), (-0.16, 0.0), (0.14, 0.3)]),
        I::Cover => { bx(0.78, 0.78, 0.14); tri(q(-0.24, 0.24), q(-0.02, -0.06), q(0.22, 0.24)) }
        I::Disc => { p.circle_stroke(c, s * 0.42, st); p.circle_stroke(c, s * 0.17, st); }
        I::Cd => { p.circle_stroke(c, s * 0.42, st); p.circle_filled(c, s * 0.09, k); l(&[(0.13, -0.17), (0.26, -0.32)]); l(&[(-0.13, 0.17), (-0.26, 0.32)]) }
        I::Story => { bx(0.56, 0.88, 0.14); r(-0.15, -0.28, 0.15, 0.02); l(&[(-0.14, 0.2), (0.14, 0.2)]) }
        I::Ring => for a in 0..8 { let (x, y) = { let t = a as f32 * 0.785; (t.cos(), t.sin()) }; let e = if a % 2 == 0 { 0.45 } else { 0.36 }; l(&[(x * 0.22, y * 0.22), (x * e, y * e)]) },
        I::None => { p.circle_stroke(c, s * 0.36, st); l(&[(-0.25, 0.25), (0.25, -0.25)]) }
        I::Word => { l(&[(-0.34, -0.3), (0.34, -0.3)]); l(&[(0.0, -0.3), (0.0, 0.34)]) }
        I::Lines => for (y, x) in [(-0.28, 0.38), (0.0, 0.2), (0.28, 0.32)] { l(&[(-0.38, y), (x, y)]) },
        I::All => { bx(0.9, 0.68, 0.14); l(&[(-0.2, -0.34), (-0.2, 0.34)]); l(&[(0.2, -0.34), (0.2, 0.34)]) }
        I::Shuf | I::Smart => {
            let k = if let I::Smart = i { 0.8 } else { 1.0 };
            let o = if let I::Smart = i { (-0.06, 0.1) } else { (0.0, 0.0) };
            let w = |v: &[(f32, f32)]| l(&v.iter().map(|a| (a.0 * k + o.0, a.1 * k + o.1)).collect::<Vec<_>>());
            w(&[(-0.44, 0.26), (-0.26, 0.26), (0.14, -0.26), (0.4, -0.26)]);
            w(&[(-0.44, -0.26), (-0.26, -0.26), (-0.14, -0.1)]);
            w(&[(0.02, 0.1), (0.14, 0.26), (0.4, 0.26)]);
            w(&[(0.27, -0.41), (0.42, -0.26), (0.27, -0.11)]);
            w(&[(0.27, 0.11), (0.42, 0.26), (0.27, 0.41)]);
            if let I::Smart = i {
                let (c, e) = (q(0.36, -0.36), s * 0.2);
                let v: Vec<Pos2> = (0..8).map(|i| { let a = i as f32 * 0.7854; c + vec2(a.cos(), a.sin()) * if i % 2 == 0 { e } else { e * 0.34 } }).collect();
                for n in 0..4 { p.add(Shape::convex_polygon(vec![v[(n * 2 + 7) % 8], v[n * 2], v[n * 2 + 1], c], ink, Stroke::NONE)); }
            }
        }
        I::Rep | I::Rep1 => {
            l(&[(-0.42, 0.04), (-0.42, -0.08), (-0.24, -0.26), (0.3, -0.26)]);
            l(&[(0.42, -0.04), (0.42, 0.08), (0.24, 0.26), (-0.3, 0.26)]);
            l(&[(0.17, -0.41), (0.32, -0.26), (0.17, -0.11)]);
            l(&[(-0.17, 0.11), (-0.32, 0.26), (-0.17, 0.41)]);
            if let I::Rep1 = i { l(&[(-0.07, -0.06), (0.02, -0.12), (0.02, 0.13)]) }
        }
        I::Undo | I::Redo => {
            let m = if let I::Undo = i { 1.0 } else { -1.0 };
            l(&[(-0.14 * m, -0.38), (-0.36 * m, -0.16), (-0.14 * m, 0.06)]);
            l(&[(-0.34 * m, -0.16), (0.12 * m, -0.16), (0.3 * m, -0.08), (0.38 * m, 0.1), (0.3 * m, 0.27), (0.12 * m, 0.35), (-0.1 * m, 0.35)]);
        }
        I::Queue => { for (y, x) in [(-0.3, 0.38), (-0.06, 0.1), (0.18, 0.1)] { l(&[(-0.4, y), (x, y)]) } l(&[(0.36, -0.1), (0.36, 0.26)]); p.circle_filled(q(0.26, 0.28), s * 0.11, k); }
        I::ListAdd => { for (y, x) in [(-0.3, 0.3), (-0.02, 0.3), (0.26, 0.0)] { l(&[(-0.42, y), (x, y)]) } l(&[(0.28, 0.08), (0.28, 0.44)]); l(&[(0.1, 0.26), (0.46, 0.26)]); }
        I::NextUp => { l(&[(-0.3, -0.34), (0.18, 0.0), (-0.3, 0.34), (-0.3, -0.34)]); l(&[(0.34, -0.36), (0.34, 0.36)]) }
        I::Globe => { p.circle_stroke(c, s * 0.42, st); l(&[(-0.42, 0.0), (0.42, 0.0)]); for m in [-1.0f32, 1.0] { let v: Vec<Pos2> = (-8..=8).map(|i| { let t = i as f32 / 8.0 * 1.5708; q(m * 0.19 * t.cos(), 0.42 * t.sin()) }).collect(); p.add(Shape::line(v, st)); } }
        I::Clock => { p.circle_stroke(c, s * 0.41, st); l(&[(0.0, -0.22), (0.0, 0.02), (0.15, 0.12)]) }
        I::Heart | I::HeartOn => {
            let v: Vec<Pos2> = (0..=32).map(|i| { let t = i as f32 / 32.0 * std::f32::consts::TAU; q(0.026 * 16.0 * t.sin().powi(3), -0.026 * (13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos())) }).collect();
            if let I::HeartOn = i { let mut g = Mesh::default(); g.colored_vertex(q(0.0, 0.02), k); for a in &v { g.colored_vertex(*a, k) } for n in 1..v.len() as u32 { g.add_triangle(0, n, n + 1) } p.add(Shape::mesh(g)); }
            // un tratto solo e chiuso, con incavo e punta appena arrotondati: niente puntini dove le linee si toccano
            let mut o: Vec<Pos2> = vec![];
            for i in 0..32 {
                if i != 0 && i != 16 { o.push(v[i]); continue }
                let (a, b, c) = (v[(i + 31) % 32], v[i], v[i + 1]);
                for t in [0.2f32, 0.4, 0.6, 0.8] { let (m, n) = (a.lerp(b, 0.5 + t * 0.5), b.lerp(c, t * 0.5)); o.push(m.lerp(n, t)); }
            }
            p.add(Shape::closed_line(o, st));
        }
        I::Radio => { p.circle_filled(c, s * 0.09, k); for (r, a) in [(0.24, 0.8), (0.42, 0.9)] { for m in [0.0f32, std::f32::consts::PI] { let v: Vec<Pos2> = (-6..=6).map(|i| { let t = m + i as f32 / 6.0 * a; q(t.cos() * r, t.sin() * r) }).collect(); p.add(Shape::line(v, st)); } } }
        I::User => { p.circle_stroke(q(0.0, -0.2), s * 0.19, st); let v: Vec<Pos2> = (0..=12).map(|i| { let t = std::f32::consts::PI * (1.0 + i as f32 / 12.0); q(t.cos() * 0.34, 0.42 + t.sin() * 0.3) }).collect(); p.add(Shape::line(v, st)); l(&[(-0.34, 0.42), (0.34, 0.42)]) }
        I::Copy => { p.rect_stroke(Rect::from_min_max(q(-0.14, -0.14), q(0.4, 0.4)), s * 0.08, st, StrokeKind::Middle); l(&[(-0.28, 0.14), (-0.4, 0.14), (-0.4, -0.4), (0.14, -0.4), (0.14, -0.28)]) }
        I::Out => { l(&[(0.0, -0.36), (-0.36, -0.36), (-0.36, 0.36), (0.36, 0.36), (0.36, 0.0)]); l(&[(0.12, -0.4), (0.4, -0.4), (0.4, -0.12)]); l(&[(0.38, -0.38), (-0.04, 0.04)]) }
        I::Pen => { l(&[(-0.36, 0.36), (-0.3, 0.1), (0.2, -0.4), (0.4, -0.2), (-0.1, 0.3), (-0.36, 0.36)]); l(&[(0.08, -0.28), (0.28, -0.08)]) }
        I::Help => { l(&[(-0.19, -0.2), (-0.13, -0.33), (0.02, -0.38), (0.17, -0.31), (0.2, -0.16), (0.12, -0.03), (0.0, 0.06), (0.0, 0.17)]); p.circle_filled(q(0.0, 0.36), s * 0.075, k); }
        I::Key => { bx(0.92, 0.62, 0.12); for x in [-0.25, 0.0, 0.25] { p.circle_filled(q(x, -0.1), s * 0.05, k); } l(&[(-0.2, 0.12), (0.2, 0.12)]) }
        I::Pad => { bx(0.94, 0.56, 0.26); l(&[(-0.34, 0.0), (-0.12, 0.0)]); l(&[(-0.23, -0.11), (-0.23, 0.11)]); p.circle_filled(q(0.16, 0.06), s * 0.06, k); p.circle_filled(q(0.3, -0.06), s * 0.06, k); }
        I::Power => { let v: Vec<Pos2> = (-11..=11).map(|i| { let t = i as f32 / 11.0 * 2.5 + 1.5708; q(t.cos() * 0.37, t.sin() * 0.37 + 0.04) }).collect(); p.add(Shape::line(v, st)); l(&[(0.0, -0.42), (0.0, -0.02)]) }
        I::Star => { let v: Vec<Pos2> = (0..11).map(|i| { let a = -1.5708 + i as f32 * 0.6283; let e = if i % 2 == 0 { 0.42 } else { 0.19 }; q(a.cos() * e, a.sin() * e) }).collect(); p.add(Shape::line(v, st)); }
    }
}
/// Una forma che sfuma secondo l'altezza: ogni punto prende la sua opacita'. `mv`: si sta muovendo, niente arrotondamenti.
pub fn fade_y(ctx: &Context, shapes: Vec<Shape>, mv: bool, a: impl Fn(f32) -> f32) -> Vec<Shape> { masked(ctx, shapes, mv, |p| a(p.y)) }
pub fn masked(ctx: &Context, shapes: Vec<Shape>, mv: bool, a: impl Fn(Pos2) -> f32) -> Vec<Shape> {
    let ppp = ctx.pixels_per_point();
    let ms = if mv { loose(ctx, shapes, ppp) } else {
        let v = shapes.into_iter().map(|shape| epaint::ClippedShape { clip_rect: Rect::EVERYTHING, shape }).collect();
        ctx.tessellate(v, ppp).into_iter().filter_map(|p| match p.primitive { epaint::Primitive::Mesh(m) => Some(m), _ => None }).collect()
    };
    ms.into_iter().map(|mut m| {
        for v in &mut m.vertices { v.color = v.color.gamma_multiply(a(v.pos).clamp(0.0, 1.0)) }
        Shape::mesh(m)
    }).collect()
}
/// Ridisegna delle forme attraverso una trasformazione (prospettiva, scala). `sc`: quanto sono piu' grandi del vero, per bordi larghi un pixel giusto.
pub fn warp(ctx: &Context, shapes: Vec<Shape>, f: impl Fn(Pos2) -> Pos2, a: f32, sc: f32) -> Vec<Shape> {
    loose(ctx, shapes, ctx.pixels_per_point() / sc).into_iter().map(|mut m| {
        for v in &mut m.vertices {
            v.pos = f(v.pos);
            v.color = v.color.gamma_multiply(a);
        }
        Shape::mesh(m)
    }).collect()
}
pub fn rot_y(c: Pos2, p: f32, a: f32) -> (impl Fn(Pos2) -> Pos2, impl Fn(Pos2) -> Pos2) {
    let (s, k) = a.sin_cos();
    (move |v: Pos2| { let d = v - c; let z = p / (p + d.x * s); c + vec2(d.x * k * z, d.y * z) }, move |v: Pos2| { let d = v - c; let x = d.x * p / (k * p - d.x * s); c + vec2(x, d.y * (p + x * s) / p) })
}
pub fn shadow(p: &Painter, r: Rect, rad: f32, blur: u8, y: i8, a: f32) {
    // piu' larga del pezzo lascerebbe righe sottili al centro e in diagonale
    let blur = blur.min((r.size().min_elem() * 0.72).clamp(0.0, 255.0) as u8);
    p.add(epaint::Shadow { offset: [0, y], blur, spread: 0, color: bl(a) }.as_shape(r, rad));
}

/// Piatto arrotondato che puo' sfumare in altezza (`mask`) e inclinarsi (`f`). `px`: quanto e' largo un pixel vero nelle sue misure.
pub fn plate(r: Rect, rad: f32, fill: f32, edge: f32, px: f32, f: impl Fn(Pos2) -> Pos2, mask: impl Fn(Pos2) -> f32) -> Shape {
    let rad = rad.min(r.height() / 2.0).min(r.width() / 2.0);
    let mut o: Vec<(Pos2, Vec2)> = vec![]; // contorno: punto e direzione verso fuori
    for (c, a0) in [(pos2(r.right() - rad, r.bottom() - rad), 0.0f32), (pos2(r.left() + rad, r.bottom() - rad), 1.0), (pos2(r.left() + rad, r.top() + rad), 2.0), (pos2(r.right() - rad, r.top() + rad), 3.0)] {
        for i in 0..=8 { let a = (a0 + i as f32 / 8.0) * std::f32::consts::FRAC_PI_2; let n = vec2(a.cos(), a.sin()); o.push((c + n * rad, n)); }
        // i lati dritti verticali hanno punti in mezzo, cosi' la sfumatura e' graduale
        let (n, from, to) = if a0 == 1.0 { (vec2(-1.0, 0.0), r.bottom() - rad, r.top() + rad) } else if a0 == 3.0 { (vec2(1.0, 0.0), r.top() + rad, r.bottom() - rad) } else { continue };
        let x = if a0 == 1.0 { r.left() } else { r.right() };
        for i in 1..8 { o.push((pos2(x, mixf(from, to, i as f32 / 8.0)), n)) }
    }
    let mut m = Mesh::default();
    let mut ring = |v: &[(f32, f32)]| {
        let (b, n, k) = (m.vertices.len() as u32, o.len() as u32, v.len() as u32);
        for (p, d) in &o { for (off, a) in v { let q = *p + *d * *off; m.colored_vertex(f(q), wh(a * mask(q))); } }
        for i in 0..n { for j in 0..k - 1 { let (p, q) = (b + i * k + j, b + (i + 1) % n * k + j); m.add_triangle(p, p + 1, q); m.add_triangle(q, p + 1, q + 1); } }
    };
    ring(&[(px * 0.5, 0.0), (-px * 0.5, fill)]);
    if edge > 0.0 { ring(&[(px * 0.5, 0.0), (-px * 0.5, edge), (-px * 1.0, edge), (-px * 2.0, 0.0)]) }
    // riempimento a strisce orizzontali
    let mut lv: Vec<(f32, f32)> = (0..=8).map(|i| { let a = i as f32 / 8.0 * std::f32::consts::FRAC_PI_2; (r.top() + rad - rad * a.cos(), rad - rad * a.sin()) }).collect();
    for i in 1..8 { lv.push((mixf(r.top() + rad, r.bottom() - rad, i as f32 / 8.0), 0.0)) }
    lv.extend((0..=8).map(|i| { let a = i as f32 / 8.0 * std::f32::consts::FRAC_PI_2; (r.bottom() - rad + rad * a.sin(), rad - rad * a.cos()) }));
    let b = m.vertices.len() as u32;
    let inn = r.shrink(px * 0.5);
    for (y, x) in &lv { let y = y.clamp(inn.top(), inn.bottom()); for q in [pos2((r.left() + x).max(inn.left()), y), pos2((r.right() - x).min(inn.right()), y)] { m.colored_vertex(f(q), wh(fill * mask(q))); } }
    for i in 0..lv.len() as u32 - 1 { let k = b + i * 2; m.add_triangle(k, k + 1, k + 2); m.add_triangle(k + 1, k + 3, k + 2); }
    Shape::mesh(m)
}
/// Il tondo bianco di play. `st`: 1 sta partendo (anello che gira), 2 suona (barrette), 3 in pausa, 0 play normale. Col mouse sopra: pausa.
pub fn badge(c: Pos2, k: f32, a: f32, st: u8, over: f32, tm: f64) -> Vec<Shape> {
    let ink = |a: f32| Color32::from_rgba_unmultiplied(18, 20, 30, (255.0 * a.clamp(0.0, 1.0)) as u8);
    let mut v = vec![Shape::circle_filled(c, k, wh(0.94 * a))];
    let q = |x: f32, y: f32| c + vec2(x, y) * k;
    let bar = |x: f32, w: f32, t: f32, b: f32, a: f32| -> Shape { epaint::RectShape::filled(Rect::from_min_max(q(x - w / 2.0, t), q(x + w / 2.0, b)), w * k * 0.4, ink(a)).with_round_to_pixels(false).into() };
    if st == 2 {
        for j in 0..3 {
            let h = 0.16 + 0.34 * ((tm * (5.0 + j as f64 * 1.7) + j as f64 * 1.3).sin() * 0.5 + 0.5) as f32;
            v.push(bar(-0.34 + 0.34 * j as f32, 0.17, 0.36 - 2.0 * h * 0.72, 0.36, a * (1.0 - over)));
        }
        if over > 0.01 { for x in [-0.2, 0.2] { v.push(bar(x, 0.22, -0.38, 0.38, a * over)) } }
    } else { v.push(Shape::convex_polygon(vec![q(-0.24, -0.38), q(0.42, 0.0), q(-0.24, 0.38)], ink(a), Stroke::NONE)); }
    if st == 1 {
        let t0 = (tm * 5.2) as f32;
        let n = 22;
        for i in 0..n {
            let (x, y) = (t0 + i as f32 * 0.19, t0 + (i + 1) as f32 * 0.19);
            v.push(Shape::line_segment([c + vec2(x.cos(), x.sin()) * k * 1.3, c + vec2(y.cos(), y.sin()) * k * 1.3], Stroke::new(k * 0.17, wh(a * (i + 1) as f32 / n as f32))));
        }
    }
    v
}

impl App {
    /// Molla con un nome: ogni elemento si ricorda la sua.
    pub fn sp(&mut self, id: impl std::hash::Hash, t: f32, w: f32) -> f32 {
        let (dt, calm) = (self.dt, self.cfg.calm);
        let s = self.springs.entry(Id::new(id)).or_insert(Sp(t, 0.0));
        if calm {
            *s = Sp(t, 0.0);
        } else {
            self.busy |= s.to(t, w, dt);
        }
        s.0
    }
    /// La molla e' ancora in viaggio?
    pub fn sp_live(&self, id: impl std::hash::Hash) -> bool { self.springs.get(&Id::new(id)).is_some_and(|s| s.1 != 0.0) }
    /// Valore attuale di una molla, senza muoverla.
    pub fn sp_now(&self, id: impl std::hash::Hash) -> f32 {
        self.springs.get(&Id::new(id)).map_or(0.0, |s| s.0)
    }
    pub fn sp_from(&mut self, id: impl std::hash::Hash, from: f32, t: f32, w: f32) -> f32 {
        let i = Id::new(&id);
        self.springs.entry(i).or_insert(Sp(from, 0.0));
        let (dt, calm) = (self.dt, self.cfg.calm);
        let s = self.springs.get_mut(&i).unwrap();
        if calm {
            *s = Sp(t, 0.0);
        } else {
            self.busy |= s.to(t, w, dt);
        }
        s.0
    }
    /// Lastra di vetro con ombra. `extra`: quanto scurire in piu' (pannelli con tanto testo).
    pub fn glass(&self, p: &Painter, r: Rect, rad: f32, op: f32, extra: f32) {
        if op <= 0.01 {
            return;
        }
        shadow(p, r, rad, 42, 12, 0.3 * op);
        let a = ((1.0 - self.cfg.clear) * 0.8 + 0.1 + extra).min(0.96);
        let k = self.cols[0];
        p.add(fx::glass(&self.fx, r, fx::Glass { radius: rad, tint: [0.045 + k[0] * 0.04, 0.05 + k[1] * 0.04, 0.075 + k[2] * 0.04, a], op, veil: None }));
    }
    /// Dopo il contenuto di una lastra: il bordo alto e basso della zona che scorre sfuma nel vetro. `m`: inizio e fine in alto, inizio e fine in basso.
    #[allow(clippy::too_many_arguments)]
    pub fn glass_veil(&self, p: &Painter, r: Rect, clip: Rect, rad: f32, op: f32, extra: f32, m: [f32; 4]) {
        if op < 0.98 { return }
        let a = ((1.0 - self.cfg.clear) * 0.8 + 0.1 + extra).min(0.96);
        let k = self.cols[0];
        p.with_clip_rect(clip.intersect(p.clip_rect())).add(fx::glass(&self.fx, r, fx::Glass { radius: rad, tint: [0.045 + k[0] * 0.04, 0.05 + k[1] * 0.04, 0.075 + k[2] * 0.04, a], op: 1.0, veil: Some(m) }));
    }
    /// Zona che scorre dentro una lastra, coi bordi sfumati (in alto solo se c'e' altro sopra).
    #[allow(clippy::too_many_arguments)]
    pub fn soft_edges(&self, p: &Painter, glass: Rect, area: Rect, over: f32, more: bool, rad: f32, op: f32, extra: f32) {
        let t = (over / 26.0).clamp(0.0, 1.0) * 26.0;
        let b = if more { 30.0 } else { 0.0 };
        self.glass_veil(p, glass, Rect::from_x_y_ranges(glass.x_range(), area.top() - 5.0..=area.bottom() + 5.0), rad, op, extra, [area.top() - 0.01, area.top() + t.max(0.01), area.bottom() - 1.0 - b - 0.01, area.bottom() - 1.0]);
    }
    pub fn hot(&self) -> Color32 {
        col(self.cols[2].map(|v| v * 0.75 + 0.25))
    }
    /// Pulsante con icona: alone al passaggio, si schiaccia quando premi.
    pub fn btn(&mut self, ui: &Ui, id: impl std::hash::Hash + Copy, i: I, c: Pos2, hit: f32, s: f32, tip: &str) -> bool {
        self.btn_on(ui, id, i, c, hit, s, tip, false)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn btn_on(&mut self, ui: &Ui, id: impl std::hash::Hash + Copy, i: I, c: Pos2, hit: f32, s: f32, tip: &str, on: bool) -> bool {
        let r = ui.interact(Rect::from_center_size(c, Vec2::splat(hit)), Id::new(id), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let h = self.sp((id, 'h'), if r.hovered() || on { 1.0 } else { 0.0 }, SNAP);
        let k = self.sp((id, 'p'), if r.is_pointer_button_down_on() { 0.86 } else { 1.0 + 0.05 * h }, 30.0);
        if h > 0.01 {
            ui.painter().circle_filled(c, hit * 0.5 * (0.8 + 0.2 * h), if on { Color32::WHITE } else { wh(0.15 * h) });
        }
        icon(ui.painter(), i, c, s * k, if on { INK } else { Color32::WHITE });
        let cl = r.clicked();
        if !tip.is_empty() {
            r.on_hover_text(crate::lang::t(tip));
        }
        cl
    }
    /// Pulsante acceso o spento, col puntino sotto quando e' acceso.
    pub fn btn_tint(&mut self, ui: &Ui, id: &'static str, i: I, c: Pos2, hit: f32, s: f32, tip: &str, on: bool) -> bool {
        let r = ui.interact(Rect::from_center_size(c, Vec2::splat(hit)), Id::new(id), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let h = self.sp((id, 'h'), if r.hovered() { 1.0 } else { 0.0 }, SNAP);
        let k = self.sp((id, 'p'), if r.is_pointer_button_down_on() { 0.84 } else { 1.0 + 0.06 * h }, 30.0);
        let o = self.sp((id, 'o'), if on { 1.0 } else { 0.0 }, 18.0);
        let col = if on { self.hot() } else { wh(0.68 + 0.32 * h) };
        icon(ui.painter(), i, c, s * k, col);
        if o > 0.02 { ui.painter().circle_filled(c + vec2(0.0, s * 0.78), s * 0.11 * o, self.hot()); }
        let cl = r.clicked();
        if self.pop == super::Pop::No { r.on_hover_text(crate::lang::t(tip)); } // col menu aperto il suggerimento lo coprirebbe
        cl
    }
    pub fn btn_heart(&mut self, ui: &Ui, c: Pos2, hit: f32, s: f32, on: bool) -> bool {
        let r = ui.interact(Rect::from_center_size(c, Vec2::splat(hit)), Id::new("cuore"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let h = self.sp("cuoreh", if r.hovered() { 1.0 } else { 0.0 }, SNAP);
        let o = self.sp("cuoreo", if on { 1.0 } else { 0.0 }, 15.0);
        // un piccolo balzo quando si accende
        let k = (1.0 + 0.1 * h + 0.35 * (o * (1.0 - o) * 4.0)) * if r.is_pointer_button_down_on() { 0.86 } else { 1.0 };
        icon(ui.painter(), if on { I::HeartOn } else { I::Heart }, c, s * k, if on { self.hot() } else { wh(0.7 + 0.3 * h) });
        let cl = r.clicked();
        r.on_hover_text(crate::lang::t(if on { "Aggiungi a una playlist" } else { "Salva nei Brani che ti piacciono" }));
        cl
    }
    /// Play dentro un cerchio bianco, come nell'app di Spotify.
    pub fn play_round(&mut self, ui: &Ui, c: Pos2, d: f32, playing: bool) -> bool {
        let r = ui.interact(Rect::from_center_size(c, Vec2::splat(d + 6.0)), Id::new("play"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let h = self.sp("playh", if r.hovered() { 1.0 } else { 0.0 }, SNAP);
        let k = self.sp("playp", if r.is_pointer_button_down_on() { 0.9 } else { 1.0 + 0.06 * h }, 30.0);
        let m = self.sp("playm", if playing { 1.0 } else { 0.0 }, 22.0);
        ui.painter().circle_filled(c, d * 0.5 * k, Color32::WHITE);
        for (i, a) in [(I::Pause, m), (I::Play, 1.0 - m)] {
            if a > 0.02 { icon(ui.painter(), i, c, d * 0.44 * k * (0.55 + 0.45 * a), INK.gamma_multiply(a * a)) }
        }
        r.clicked()
    }
    /// Play e pausa si trasformano uno nell'altro.
    pub fn play_btn(&mut self, ui: &Ui, c: Pos2, hit: f32, s: f32, playing: bool) -> bool {
        let r = ui.interact(Rect::from_center_size(c, Vec2::splat(hit)), Id::new("play"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let h = self.sp("playh", if r.hovered() { 1.0 } else { 0.0 }, SNAP);
        let k = self.sp("playp", if r.is_pointer_button_down_on() { 0.86 } else { 1.0 + 0.05 * h }, 30.0);
        let m = self.sp("playm", if playing { 1.0 } else { 0.0 }, 22.0);
        if h > 0.01 {
            ui.painter().circle_filled(c, hit * 0.5 * (0.8 + 0.2 * h), wh(0.15 * h));
        }
        for (i, a) in [(I::Pause, m), (I::Play, 1.0 - m)] {
            if a > 0.02 {
                icon(ui.painter(), i, c, s * k * (0.55 + 0.45 * a), wh(a * a));
            }
        }
        r.clicked()
    }
    /// Evidenziatore unico che scivola da una riga all'altra seguendo il mouse.
    pub fn glide(&mut self, p: &Painter, key: &'static str, target: Option<Rect>, rad: f32, a: f32) {
        if let Some(s) = self.glide_shape(key, target, 0.0, rad, a) { p.add(s); }
    }
    /// Lo stesso come forma, da mettere sotto al contenuto. `off`: quanto e' scorsa la lista, cosi' resta incollato alla sua riga.
    pub fn glide_shape(&mut self, key: &'static str, target: Option<Rect>, off: f32, rad: f32, a: f32) -> Option<Shape> {
        let (r, al) = self.glide_at(key, target, off)?;
        let mv = ["gx", "gy", "gw", "gh"].iter().any(|n| self.springs.get(&Id::new((key, n))).is_some_and(|s| s.1 != 0.0));
        let mut s = epaint::RectShape::new(r, rad, wh(0.13 * al * a), Stroke::new(1.0_f32, wh(0.09 * al * a)), StrokeKind::Inside);
        if mv { s = s.with_round_to_pixels(false) }
        Some(s.into())
    }
    pub fn glide_at(&mut self, key: &'static str, target: Option<Rect>, off: f32) -> Option<(Rect, f32)> {
        let target = target.map(|t| t.translate(vec2(0.0, off)));
        let al = self.sp((key, "ga"), target.is_some() as u8 as f32, SNAP);
        if let Some(t) = target {
            if al < 0.06 {
                for (n, v) in [("gx", t.left()), ("gy", t.top()), ("gw", t.width()), ("gh", t.height())] {
                    self.springs.insert(Id::new((key, n)), Sp(v, 0.0));
                }
            }
            self.last_glide.insert(key, t);
        }
        if al < 0.01 { return None }
        let t = self.last_glide.get(key).copied()?;
        let (x, y, w, h) = (self.sp((key, "gx"), t.left(), 30.0), self.sp((key, "gy"), t.top(), 30.0), self.sp((key, "gw"), t.width(), 30.0), self.sp((key, "gh"), t.height(), 30.0));
        Some((Rect::from_min_size(pos2(x, y - off), vec2(w, h)), al))
    }
    pub fn eq(&self, p: &Painter, r: Rect, t: f64, on: bool, a: f32) {
        for i in 0..3 {
            let v = if on { 0.3 + 0.7 * ((t * (5.0 + i as f64 * 1.7) + i as f64 * 1.3).sin() * 0.5 + 0.5) as f32 } else { 0.28 };
            let x = r.left() + i as f32 * (r.width() * 0.37);
            p.rect_filled(Rect::from_min_max(pos2(x, r.bottom() - r.height() * v), pos2(x + r.width() * 0.24, r.bottom())), 1.2, wh(a));
        }
    }
    /// Barra che si ingrossa quando ci passi sopra, come nel lettore di iOS.
    pub fn track(&mut self, ui: &Ui, id: &'static str, r: Rect, v: f32, c: Color32) -> (Option<f32>, bool, bool) {
        let rs = ui.interact(r.expand2(vec2(3.0, 9.0)), Id::new(id), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
        let act = rs.hovered() || rs.dragged();
        let h = self.sp((id, 'h'), if rs.dragged() { 1.0 } else if act { 0.7 } else { 0.0 }, SNAP);
        let hh = r.height() * (1.0 + 0.9 * h);
        let t = Rect::from_center_size(r.center(), vec2(r.width() + 3.0 * h, hh));
        let p = ui.painter();
        p.rect_filled(t, hh / 2.0, wh(0.24));
        let m = rs.interact_pointer_pos().filter(|_| rs.dragged() || rs.clicked() || rs.drag_stopped()).map(|m| ((m.x - r.left()) / r.width()).clamp(0.0, 1.0));
        let f = m.unwrap_or(v).clamp(0.0, 1.0);
        let w = (t.width() * f).max(if f > 0.0 { hh } else { 0.0 });
        p.rect_filled(Rect::from_min_size(t.min, vec2(w.min(t.width()), hh)), hh / 2.0, c);
        (m, rs.clicked() || rs.drag_stopped(), rs.hovered())
    }
}

/* ---- comandi delle impostazioni ---- */
pub fn head(ui: &mut Ui, t: &str) {
    let t = crate::lang::t(t);
    ui.add_space(12.0);
    ui.label(RichText::new(t).font(b(16.0)));
    ui.add_space(1.0);
}
pub fn chip(ui: &mut Ui, on: bool, t: &str) -> bool {
    let t = crate::lang::t(t);
    let c = if on { INK } else { Color32::WHITE };
    ui.add(Button::new(RichText::new(t).color(c).size(13.5)).fill(if on { Color32::WHITE } else { wh(0.11) }).corner_radius(16.0).min_size(vec2(0.0, 32.0))).on_hover_cursor(CursorIcon::PointingHand).clicked()
}
pub fn chips<T: PartialEq + Copy>(ui: &mut Ui, v: &mut T, o: &[(T, &str)]) -> bool {
    let mut ch = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
        for (k, n) in o {
            if chip(ui, *v == *k, n) && *v != *k {
                *v = *k;
                ch = true;
            }
        }
    });
    ch
}
/// Interruttore in stile iOS.
pub fn switch(ui: &mut Ui, v: &mut bool, t: &str, hot: Color32) -> bool {
    let t = crate::lang::t(t);
    let w = ui.available_width().min(360.0);
    let (r, rs) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click());
    let rs = rs.on_hover_cursor(CursorIcon::PointingHand);
    if rs.clicked() {
        *v ^= true;
    }
    let p = ui.painter().clone();
    put(&p, pos2(r.left(), r.center().y - 9.0), t, rg(14.0), Color32::WHITE, w - 60.0);
    let k = ui.ctx().animate_bool_with_time(rs.id, *v, 0.16);
    let s = Rect::from_center_size(pos2(r.right() - 24.0, r.center().y), vec2(44.0, 26.0));
    p.rect_filled(s, 13.0, wh(0.2));
    p.rect_filled(s, 13.0, hot.gamma_multiply(k));
    p.circle_filled(pos2(mixf(s.left() + 13.0, s.right() - 13.0, k), s.center().y), 10.5, Color32::WHITE);
    rs.clicked()
}
/// Cursore in stile iOS con etichetta. Doppio clic: valore di partenza.
pub fn slide(ui: &mut Ui, v: &mut f32, lo: f32, hi: f32, def: f32, t: &str) -> bool {
    let t = crate::lang::t(t);
    let w = ui.available_width().min(360.0);
    let (r, _) = ui.allocate_exact_size(vec2(w, 34.0), Sense::hover());
    let p = ui.painter().clone();
    put(&p, pos2(r.left(), r.center().y - 9.0), t, rg(14.0), Color32::WHITE, 140.0);
    let s = Rect::from_min_max(pos2(r.left() + 148.0, r.center().y - 3.0), pos2(r.right() - 8.0, r.center().y + 3.0));
    let rs = ui.interact(s.expand2(vec2(8.0, 12.0)), ui.id().with(t), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
    let old = *v;
    if let (true, Some(m)) = (rs.dragged() || rs.clicked(), rs.interact_pointer_pos()) {
        *v = lo + (hi - lo) * ((m.x - s.left()) / s.width()).clamp(0.0, 1.0);
    }
    if rs.double_clicked() {
        *v = def;
    }
    let h = ui.ctx().animate_bool_with_time(rs.id.with('h'), rs.hovered() || rs.dragged(), 0.13);
    let x = s.left() + s.width() * ((*v - lo) / (hi - lo)).clamp(0.0, 1.0);
    p.rect_filled(s, 3.0, wh(0.22));
    p.rect_filled(Rect::from_min_max(s.min, pos2(x, s.bottom())), 3.0, Color32::WHITE);
    p.circle_filled(pos2(x, s.center().y), 8.0 + 2.0 * h, Color32::WHITE);
    *v != old
}
/// Una riga con il nome a sinistra e quello che serve a destra, allineata ai cursori.
pub fn field(ui: &mut Ui, t: &str, add: impl FnOnce(&mut Ui)) {
    let w = ui.available_width().min(360.0);
    let (r, _) = ui.allocate_exact_size(vec2(w, 36.0), Sense::hover());
    put(ui.painter(), pos2(r.left(), r.center().y - 9.0), crate::lang::t(t), rg(14.0), Color32::WHITE, 136.0);
    let mut u = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(pos2(r.left() + 140.0, r.top()), r.max)).id_salt(t).layout(Layout::left_to_right(Align::Center)));
    u.spacing_mut().item_spacing.x = 8.0;
    add(&mut u);
}
/// Un colore da scegliere: un cerchio, con un anello se e' quello in uso.
pub fn swatch(ui: &mut Ui, on: bool, c: Color32, tip: &str) -> bool {
    let (r, rs) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
    let rs = rs.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(crate::lang::t(tip));
    let h = ui.ctx().animate_bool_with_time(rs.id.with('h'), rs.hovered(), 0.13);
    let k = ui.ctx().animate_bool_with_time(rs.id, on, 0.16);
    ui.painter().circle_filled(r.center(), 11.0 + h - k, c);
    ui.painter().circle_stroke(r.center(), 11.0 + h - k, Stroke::new(1.0_f32, bl(0.25)));
    if k > 0.01 { ui.painter().circle_stroke(r.center(), 14.5, Stroke::new(2.0_f32, wh(k))); }
    rs.clicked()
}
/// Tre righe a sinistra, al centro o a destra: si capisce senza parole.
pub fn aligned(ui: &mut Ui, on: bool, al: u8, tip: &str) -> bool {
    let (r, rs) = ui.allocate_exact_size(vec2(44.0, 32.0), Sense::click());
    let rs = rs.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(crate::lang::t(tip));
    let p = ui.painter();
    p.rect_filled(r, 16.0, if on { Color32::WHITE } else { wh(if rs.hovered() { 0.18 } else { 0.11 }) });
    for (i, w) in [16.0, 9.0, 13.0].into_iter().enumerate() {
        let x = match al { 0 => r.center().x - 8.0, 2 => r.center().x + 8.0 - w, _ => r.center().x - w / 2.0 };
        p.rect_filled(Rect::from_min_size(pos2(x, r.center().y - 6.0 + i as f32 * 5.0), vec2(w, 2.0)), 1.0, if on { INK } else { Color32::WHITE });
    }
    rs.clicked()
}
pub fn big_button(ui: &mut Ui, t: &str, hot: Color32) -> bool {
    let t = crate::lang::t(t);
    let w = ui.available_width().min(360.0);
    let (r, rs) = ui.allocate_exact_size(vec2(w, 44.0), Sense::click());
    let rs = rs.on_hover_cursor(CursorIcon::PointingHand);
    let k = ui.ctx().animate_value_with_time(rs.id, if rs.is_pointer_button_down_on() { 0.97 } else { 1.0 }, 0.1);
    let h = ui.ctx().animate_bool_with_time(rs.id.with('h'), rs.hovered(), 0.13);
    let q = r.scale_from_center(k);
    ui.painter().rect_filled(q, 15.0, hot);
    ui.painter().rect_filled(q, 15.0, wh(0.22 * h));
    mid(ui.painter(), q.center(), t, b(15.0), INK, w);
    rs.clicked()
}
pub fn plain_button(ui: &mut Ui, t: &str) -> bool {
    let t = crate::lang::t(t);
    let w = ui.available_width().min(360.0);
    ui.add_sized([w, 38.0], Button::new(t).fill(wh(0.11)).corner_radius(13.0)).on_hover_cursor(CursorIcon::PointingHand).clicked()
}
