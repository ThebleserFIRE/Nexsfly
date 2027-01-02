//! Sfondi: shader sulla scheda grafica, disegnati a risoluzione ridotta e poi ingranditi.
use crate::shaders::*;
use eframe::{egui::{self, vec2}, egui_glow, glow::{self, HasContext}};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
type Pix = crate::core::Pix;
#[derive(Clone, Copy, PartialEq)]
pub enum Back {
    Cover,
    Photo,
    Video,
    Scene(usize),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look { pub zoom: f32, pub x: f32, pub y: f32, pub flip: bool, pub bright: f32, pub contrast: f32, pub sat: f32, pub blur: f32, pub tint: f32, pub vign: f32 }
impl Default for Look {
    fn default() -> Self { Look { zoom: 1.0, x: 0.0, y: 0.0, flip: false, bright: 1.0, contrast: 1.0, sat: 1.0, blur: 0.0, tint: 0.0, vign: 0.0 } }
}
pub struct Fx {
    pub back: Back,
    pub over: Option<usize>,
    pub t: f32,
    pub dens: f32,
    /// tempo e quantita' degli effetti, che hanno le loro regolazioni
    pub ot: f32,
    pub odens: f32,
    /// home: 1 = solo lo sfondo, senza animazione ne' effetti
    pub calm: f32,
    /// veli scuri: tutto lo schermo, in alto, in basso
    pub dark: [f32; 3],
    /// uno shader si sta ancora preparando: serve un altro fotogramma
    pub wait: bool,
    shown: Back,
    prev: Back,
    swap: f32,
    pub cols: [[f32; 3]; 3],
    pub quality: f32,
    pub fade: f32,
    pub new_pix: Option<Pix>,
    /// fotogrammi di un video: sostituiscono l'immagine senza dissolvenza
    pub stream: Option<Pix>,
    pub spare: Option<Vec<u8>>,
    pub look: Look,
    /// tinta unita (stile testo di Spotify), 0..1
    pub flat: f32,
    pub blur: f32,
    /// quanto ridurre da soli la finezza dello sfondo quando la scheda video non ci sta dietro: 0 = per niente
    pub step_down: usize,
    /// millisecondi che lo sfondo costa alla scheda video, misurati (0 = non si sa)
    pub cost: f32,
    gpu: Option<Gpu>,
}
pub const STEPS: [f32; 4] = [1.0, 0.86, 0.73, 0.62];
struct Prog {
    p: glow::Program,
    u: HashMap<&'static str, Option<glow::UniformLocation>>,
    used: u64,
}
enum Slot { Wait(glow::Program), Ok(Prog), Bad }
struct Gpu {
    vao: glow::VertexArray,
    head: String,
    progs: HashMap<usize, Slot>,
    tick: u64,
    /// l'unica anteprima viva
    look: Option<usize>,
    /// il driver prepara gli shader per conto suo, senza fermare lo schermo
    side: bool,
    tex: [Option<(glow::Texture, f32)>; 2],
    fbo: Option<(glow::Framebuffer, glow::Texture, i32, i32)>,
    dims: (i32, i32),
    chain: Vec<(glow::Framebuffer, glow::Texture, i32, i32)>,
    /// cronometri della scheda video: si leggono qualche fotogramma dopo, senza aspettare
    clock: Option<([glow::Query; 4], [bool; 4], usize)>,
    /// disegno rifinito: programma e memorie dei punti
    fine: Option<(glow::Program, glow::VertexArray, glow::Buffer, glow::Buffer)>,
}
const BACK: usize = 1000;
const COPY: usize = 1001;
const DOWN: usize = 1002;
const UP: usize = 1003;
const GLASS: usize = 1004;
const BACK_SRC: &str = "uniform sampler2D X,Y;uniform float F,K;uniform vec2 W;uniform vec4 M,N,Q;
vec3 cov(sampler2D s,vec2 u){vec2 q=u-.5;float r=R.x/R.y;q*=.66;q.x*=r/1.78;float w=.14*sin(T*.07);q=mat2(cos(w),-sin(w),sin(w),cos(w))*q;q+=.05*vec2(sin(T*.11),cos(T*.083));return texture(s,clamp(vec2(.5)+vec2(q.x,-q.y),.002,.998)).rgb;}
vec3 pho(sampler2D s,vec2 u,float a){vec2 q=u-.5;float r=R.x/R.y;q*=K>1.5?1.:(.97-.03*sin(T*.045));if(r>a)q.y*=a/r;else q.x*=r/a;if(M.w>.5)q.x=-q.x;q=q/M.x+vec2(M.y,-M.z);vec2 v=clamp(vec2(.5)+vec2(q.x,-q.y),.002,.998);
if(Q.y<.5)return texture(s,v).rgb;vec3 c=vec3(0);float t=0.;for(int i=0;i<16;i++){float j=float(i)+.5;float g=sqrt(j/16.);float n=j*2.39996;vec2 e=vec2(cos(n),sin(n))*g*Q.y*.0028*vec2(1.,a);float k=1.3-g;c+=textureLod(s,clamp(v+e,.002,.998),log2(1.+Q.y*.5)).rgb*k;t+=k;}return c/t;}
void main(){vec2 u=(gl_FragCoord.xy-O)/R;vec3 c;
if(K<.5){c=mix(cov(X,u),cov(Y,u),F);float l=dot(c,vec3(.3,.6,.1));c=mix(vec3(l),c,1.25);}
else{c=mix(pho(X,u,W.x),pho(Y,u,W.y),F);float l=dot(c,vec3(.3,.6,.1));c=mix(vec3(l),c,N.z);c=(c-.5)*N.y+.5;c*=N.x;l=dot(max(c,0.),vec3(.3,.6,.1));c=mix(c,mix(B*.25,mix(A,C,l),smoothstep(0.,.9,l)),N.w);float d=length((u-.5)*vec2(1.1,1.));c*=1.-Q.x*smoothstep(.3,.85,d);}
c+=(fract(sin(dot(gl_FragCoord.xy,vec2(12.9,78.2)))*43758.5)-.5)/200.;gl_FragColor=vec4(max(c,0.),1);}";
// sfondo finito, coi veli scuri. Con K=1 disegna solo una fascia sfumata in alto e in basso: copre quello che ci scorre sotto
const COPY_SRC: &str = "uniform sampler2D X;uniform float F,K;uniform vec4 M,N;void main(){vec2 u=(gl_FragCoord.xy-O)/R;vec3 c=texture(X,u).rgb;vec3 k=A*.62+.02;k=mix(k*.86,k*1.08,u.y);c=mix(c,k,F);
float H=R.y/N.w,y=(1.-u.y)*H;c*=(1.-N.x)*(1.-N.y*max(0.,1.-y/120.))*(1.-N.z*max(0.,1.-(H-y)/190.));
float a=1.;if(K>.5)a=max(1.-smoothstep(M.x,M.y,y),smoothstep(M.z,M.w,y))*D;gl_FragColor=vec4(c*a,a);}";
// sfocatura a piramide (dual kawase): pochi campioni, morbida e leggera
const DOWN_SRC: &str = "uniform sampler2D X;uniform vec4 M;uniform vec2 W;void main(){vec2 u=gl_FragCoord.xy/R;vec2 e=W*(1.+D);
#define S(a) texture(X,clamp(u+(a)*e,M.xy,M.zw)).rgb
gl_FragColor=vec4((S(vec2(0))*4.+S(vec2(-.5,-.5))+S(vec2(.5,-.5))+S(vec2(-.5,.5))+S(vec2(.5,.5)))/8.,1);}";
const UP_SRC: &str = "uniform sampler2D X;uniform vec4 M;uniform vec2 W;void main(){vec2 u=gl_FragCoord.xy/R;vec2 e=W*(1.+D)*.5;
#define S(a) texture(X,clamp(u+(a)*e,M.xy,M.zw)).rgb
gl_FragColor=vec4((S(vec2(-2,0))+S(vec2(2,0))+S(vec2(0,2))+S(vec2(0,-2))+2.*(S(vec2(-1,1))+S(vec2(1,1))+S(vec2(1,-1))+S(vec2(-1,-1))))/12.,1);}";
// vetro: bordo che piega la luce, leggera separazione dei colori, riflesso in alto a sinistra
const GLASS_SRC: &str = "uniform sampler2D X;uniform float F,K;uniform vec2 W;uniform vec4 M,N,Q,G;
void main(){vec2 q=gl_FragCoord.xy-N.xy;float r=F,px=K;vec2 b=N.zw-r,k=abs(q)-b;float d=length(max(k,0.))+min(max(k.x,k.y),0.)-r;float a=smoothstep(.65,-.65,d);if(a<=0.)discard;
vec2 s=vec2(q.x<0.?-1.:1.,q.y<0.?-1.:1.);vec2 n=(k.x>0.&&k.y>0.)?normalize(k)*s:(k.x>k.y?vec2(s.x,0.):vec2(0.,s.y));
float E=min(20.*px,max(r,10.*px));float e=clamp(1.+d/E,0.,1.);float l=e*e*e;vec2 off=n*l*E*1.15;vec2 base=gl_FragCoord.xy-off;vec2 ca=n*l*1.6*px;
#define S(v) texture(X,clamp((v)/R,M.xy,M.zw)).rgb
vec3 c=vec3(S(base-ca).r,S(base).g,S(base+ca).b);float g=dot(c,vec3(.3,.59,.11));c=mix(vec3(g),c,1.4);c=mix(c,Q.rgb,Q.a);
float top=clamp(q.y/N.w*.5+.5,0.,1.);c+=.035*top+l*.05;
float rim=smoothstep(-1.7*px,-.5*px,d);float li=pow(max(dot(n,normalize(vec2(-.55,.83))),0.),2.)*.62+pow(max(dot(n,normalize(vec2(.55,-.83))),0.),3.)*.34+.13;c+=rim*li;
c+=(fract(sin(dot(gl_FragCoord.xy,vec2(12.9,78.2)))*43758.5)-.5)/220.;
float y=(R.y-gl_FragCoord.y)/K;if(W.x>.5)a*=max(1.-smoothstep(G.x,G.y,y),smoothstep(G.z,G.w,y));
gl_FragColor=vec4(max(c,0.)*a,a)*D;}";

impl Gpu {
    unsafe fn new(gl: &glow::Context) -> Self {
        let es = egui_glow::ShaderVersion::get(gl).is_embedded();
        let clock = if es { None } else {
            let q: Vec<_> = (0..4).filter_map(|_| gl.create_query().ok()).collect();
            q.try_into().ok().map(|q| (q, [false; 4], 0))
        };
        let head = format!("{}\nprecision highp float;\nprecision highp int;\nout vec4 fc_;\n#define gl_FragColor fc_\n", if es { "#version 300 es" } else { "#version 330" });
        Gpu { vao: gl.create_vertex_array().expect("vao"), head, progs: HashMap::new(), tick: 0, look: None, side: ["GL_KHR_parallel_shader_compile", "GL_ARB_parallel_shader_compile"].iter().any(|e| gl.supported_extensions().contains(*e)), tex: [None, None], fbo: None, dims: (0, 0), chain: vec![], clock, fine: None }
    }
    /// Prepara uno shader se manca. Falso finche' non e' pronto.
    unsafe fn ready(&mut self, gl: &glow::Context, k: usize) -> bool {
        if !self.progs.contains_key(&k) {
            let common = "uniform vec2 R,O;uniform float T,D;uniform vec3 A,B,C;\n";
            let src = match k {
                BACK => format!("{common}{BACK_SRC}"),
                COPY => format!("{common}{COPY_SRC}"),
                DOWN => format!("{common}{DOWN_SRC}"),
                UP => format!("{common}{UP_SRC}"),
                GLASS => format!("{common}{GLASS_SRC}"),
                _ => format!("{}{}{}gl_FragColor=o;}}", HEAD, FXS[k].src, if FXS[k].over { "" } else { "o=vec4(max(c,0.),1.);" }),
            };
            let ver = self.head.lines().next().unwrap_or("");
            let p = build(gl, &format!("{ver}\nvoid main(){{vec2 p=vec2(gl_VertexID==1?3.:-1.,gl_VertexID==2?3.:-1.);gl_Position=vec4(p,0,1);}}"), &format!("{}{src}", self.head));
            self.progs.insert(k, match p { Ok(p) => Slot::Wait(p), Err(e) => { eprintln!("shader {k}: {e}"); Slot::Bad } });
        }
        if let Some(Slot::Wait(p)) = self.progs.get(&k) {
            let p = *p;
            if self.side && k < BACK && !gl.get_program_completion_status(p) { return false }
            let s = if gl.get_program_link_status(p) {
                Slot::Ok(Prog { p, used: self.tick, u: ["R", "O", "T", "D", "A", "B", "C", "F", "K", "W", "X", "Y", "M", "N", "Q", "G"].into_iter().map(|n| (n, gl.get_uniform_location(p, n))).collect() })
            } else {
                eprintln!("shader {k}: {}", gl.get_program_info_log(p));
                gl.delete_program(p);
                Slot::Bad
            };
            self.progs.insert(k, s);
        }
        let t = self.tick;
        match self.progs.get_mut(&k) { Some(Slot::Ok(p)) => { p.used = t; true } Some(Slot::Wait(_)) => false, _ => true }
    }
    unsafe fn prog(&mut self, gl: &glow::Context, k: usize) -> Option<&Prog> {
        self.ready(gl, k);
        let t = self.tick;
        match self.progs.get_mut(&k) { Some(Slot::Ok(p)) => { p.used = t; Some(p) } _ => None }
    }
    /// Gli shader che non si vedono piu' liberano la memoria del driver: sono la voce piu' pesante.
    unsafe fn sweep(&mut self, gl: &glow::Context) {
        self.tick += 1;
        if self.tick % 60 != 0 { return }
        let t = self.tick;
        self.progs.retain(|k, s| match s {
            Slot::Ok(p) if *k < BACK && p.used + 180 < t => { gl.delete_program(p.p); false }
            _ => true,
        });
    }
    /// Piramide di superfici per il vetro: meta', un quarto, un ottavo dello schermo.
    unsafe fn chain(&mut self, gl: &glow::Context, w: i32, h: i32) {
        if self.chain.first().is_some_and(|c| c.2 == w / 2 && c.3 == h / 2) {
            return;
        }
        for c in self.chain.drain(..) {
            gl.delete_framebuffer(c.0);
            gl.delete_texture(c.1);
        }
        for k in [2, 4, 8] {
            let (a, b) = ((w / k).max(1), (h / k).max(1));
            if let (Ok(f), Some(t)) = (gl.create_framebuffer(), texture(gl, a, b, None)) {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f));
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(t), 0);
                self.chain.push((f, t, a, b));
            }
        }
    }
    unsafe fn pass(&mut self, gl: &glow::Context, k: usize, from: usize, to: usize, reg: [f32; 4], spread: f32) {
        let (s, d) = (self.chain[from], self.chain[to]);
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(d.0));
        let (x, y) = ((reg[0] * d.2 as f32).floor() as i32, (reg[1] * d.3 as f32).floor() as i32);
        let (w, h) = (((reg[2] * d.2 as f32).ceil() as i32 - x).max(1), ((reg[3] * d.3 as f32).ceil() as i32 - y).max(1));
        gl.viewport(x, y, w, h);
        gl.disable(glow::BLEND);
        let vao = self.vao;
        let Some(p) = self.prog(gl, k) else { return };
        gl.use_program(Some(p.p));
        let e = vec2(1.0 / s.2 as f32, 1.0 / s.3 as f32);
        gl.uniform_2_f32(p.u["R"].as_ref(), d.2 as f32, d.3 as f32);
        gl.uniform_1_f32(p.u["D"].as_ref(), spread);
        gl.uniform_2_f32(p.u["W"].as_ref(), e.x, e.y);
        gl.uniform_4_f32(p.u["M"].as_ref(), reg[0] + e.x, reg[1] + e.y, reg[2] - e.x, reg[3] - e.y);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(s.1));
        gl.uniform_1_i32(p.u["X"].as_ref(), 0);
        gl.bind_vertex_array(Some(vao));
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
    }
    unsafe fn draw(&mut self, gl: &glow::Context, k: usize, v: [i32; 4], t: f32, d: f32, c: &[[f32; 3]; 3], extra: Option<(f32, f32)>, look: &Look, mix: f32) {
        let (vao, tx) = (self.vao, self.tex.clone());
        let Some(p) = self.prog(gl, k) else { return };
        gl.use_program(Some(p.p));
        gl.viewport(v[0], v[1], v[2], v[3]);
        let u = |n: &str| p.u[n].as_ref();
        gl.uniform_2_f32(u("R"), v[2] as f32, v[3] as f32);
        gl.uniform_2_f32(u("O"), v[0] as f32, v[1] as f32);
        gl.uniform_1_f32(u("T"), t);
        gl.uniform_1_f32(u("D"), d);
        for (n, c) in ["A", "B", "C"].iter().zip(c) {
            gl.uniform_3_f32(u(n), c[0], c[1], c[2]);
        }
        if let Some((f, kind)) = extra {
            gl.uniform_1_f32(u("F"), f);
            gl.uniform_1_f32(u("K"), kind);
            gl.uniform_4_f32(u("M"), look.zoom, look.x, look.y, look.flip as u8 as f32);
            gl.uniform_4_f32(u("N"), look.bright, look.contrast, look.sat, look.tint);
            gl.uniform_4_f32(u("Q"), look.vign, look.blur, 0.0, 0.0);
            gl.uniform_2_f32(u("W"), tx[0].map_or(1.0, |x| x.1), tx[1].map_or(1.0, |x| x.1));
            for (i, n) in ["X", "Y"].iter().enumerate() {
                gl.active_texture(glow::TEXTURE0 + i as u32);
                gl.bind_texture(glow::TEXTURE_2D, tx[i].map(|x| x.0));
                gl.uniform_1_i32(u(n), i as i32);
            }
            gl.active_texture(glow::TEXTURE0);
        }
        if k < BACK && FXS[k].over {
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        } else if mix < 0.999 {
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_color(mix, mix, mix, mix);
            gl.blend_func(glow::CONSTANT_ALPHA, glow::ONE_MINUS_CONSTANT_ALPHA);
        } else {
            gl.disable(glow::BLEND);
        }
        gl.bind_vertex_array(Some(vao));
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
    }
}
unsafe fn build(gl: &glow::Context, v: &str, f: &str) -> Result<glow::Program, String> {
    let p = gl.create_program()?;
    for (k, s) in [(glow::VERTEX_SHADER, v), (glow::FRAGMENT_SHADER, f)] {
        let sh = gl.create_shader(k)?;
        gl.shader_source(sh, s);
        gl.compile_shader(sh);
        gl.attach_shader(p, sh);
        gl.delete_shader(sh);
    }
    gl.link_program(p);
    Ok(p)
}
unsafe fn texture(gl: &glow::Context, w: i32, h: i32, d: Option<&[u8]>) -> Option<glow::Texture> {
    let t = gl.create_texture().ok()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(t));
    gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
    for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] {
        gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
    }
    gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(d));
    Some(t)
}
pub type Shared = Arc<Mutex<Fx>>;
impl Fx {
    /// Dissolvenza tra due animazioni.
    pub fn step(&mut self, dt: f32) { self.swap = (self.swap + dt * 1.8).min(1.0) }
    /// C'e' un'animazione da calcolare (le foto e i video restano sempre alla massima finezza).
    pub fn live(&self) -> bool { !matches!(self.back, Back::Photo | Back::Video) && (matches!(self.back, Back::Scene(_)) || self.over.is_some()) }
    pub fn moving(&self) -> bool { self.swap < 1.0 }
    pub fn new() -> Shared {
        Arc::new(Mutex::new(Fx { back: Back::Cover, over: None, t: 40.0, dens: 0.6, ot: 40.0, odens: 0.6, calm: 1.0, dark: [0.0; 3], wait: false, shown: Back::Cover, prev: Back::Cover, swap: 1.0, cols: [[0.0; 3]; 3], quality: 0.7, fade: 1.0, new_pix: None, stream: None, spare: None, look: Look::default(), flat: 0.0, blur: 1.0, step_down: 0, cost: 0.0, gpu: None }))
    }
    /// Porta lo sfondo sullo schermo. `veil`: solo le fasce sfumate (inizio e fine in alto, inizio e fine in basso, opacita').
    unsafe fn copy(&self, gl: &glow::Context, g: &mut Gpu, v: [i32; 4], ppp: f32, veil: Option<([f32; 4], f32)>) {
        let (vao, Some(f)) = (g.vao, g.fbo) else { return };
        let Some(p) = g.prog(gl, COPY) else { return };
        gl.use_program(Some(p.p));
        gl.viewport(v[0], v[1], v[2], v[3]);
        let u = |n: &str| p.u[n].as_ref();
        gl.uniform_2_f32(u("R"), v[2] as f32, v[3] as f32);
        gl.uniform_2_f32(u("O"), v[0] as f32, v[1] as f32);
        gl.uniform_3_f32(u("A"), self.cols[0][0], self.cols[0][1], self.cols[0][2]);
        gl.uniform_1_f32(u("F"), self.flat);
        gl.uniform_4_f32(u("N"), self.dark[0], self.dark[1], self.dark[2], ppp);
        let (m, op) = veil.unwrap_or_default();
        gl.uniform_4_f32(u("M"), m[0], m[1], m[2], m[3]);
        gl.uniform_1_f32(u("D"), op);
        gl.uniform_1_f32(u("K"), veil.is_some() as u8 as f32);
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(f.1));
        gl.uniform_1_i32(u("X"), 0);
        if veil.is_some() {
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        } else { gl.disable(glow::BLEND) }
        gl.bind_vertex_array(Some(vao));
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
    }
    unsafe fn paint(&mut self, gl: &glow::Context, info: &egui::PaintCallbackInfo, out: Option<glow::Framebuffer>) {
        let mut g = self.gpu.take().unwrap_or_else(|| Gpu::new(gl));
        g.sweep(gl);
        #[cfg(feature = "test")]
        if g.tick == 30 { if let Ok(d) = std::env::var("SCENA_BAKE") { bake(gl, &mut g, &d) } }
        if let Some((w, h, d)) = self.new_pix.take() {
            if let Some(t) = g.tex[0].take() {
                gl.delete_texture(t.0);
            }
            g.tex[0] = g.tex[1].take();
            g.dims = (0, 0);
            g.tex[1] = texture(gl, w as i32, h as i32, Some(&d)).map(|t| (t, w as f32 / h as f32));
            if g.tex[0].is_none() {
                self.fade = 1.0;
            }
        }
        if let Some((w, h, d)) = self.stream.take() {
            let dims = (w as i32, h as i32);
            match g.tex[1] {
                Some((t, _)) if g.dims == dims => {
                    gl.bind_texture(glow::TEXTURE_2D, Some(t));
                    gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
                    gl.tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, dims.0, dims.1, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&d)));
                }
                _ => {
                    for t in g.tex.iter_mut().filter_map(|t| t.take()) {
                        gl.delete_texture(t.0);
                    }
                    g.tex[1] = texture(gl, dims.0, dims.1, Some(&d)).map(|t| (t, w as f32 / h as f32));
                    g.dims = dims;
                }
            }
            self.fade = 1.0;
            self.spare = Some(d);
        }
        if self.look.blur > 0.5 && self.back != Back::Cover {
            for t in g.tex.iter().flatten() {
                gl.bind_texture(glow::TEXTURE_2D, Some(t.0));
                gl.generate_mipmap(glow::TEXTURE_2D);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR as i32);
            }
        }
        let v = info.viewport_in_pixels();
        let full = [v.left_px, v.from_bottom_px, v.width_px, v.height_px];
        // le foto e i video restano nitidi: si alleggeriscono solo le animazioni
        let q = self.quality * if self.live() { STEPS[self.step_down.min(STEPS.len() - 1)] } else { 1.0 };
        // la copertina sfocata non ha dettagli: a meta' e' identica e costa un quarto
        let q = if matches!(self.back, Back::Cover) && self.over.is_none() && self.swap > 0.999 { q.min(0.5) } else { q };
        let (w, h) = (((v.width_px as f32 * q) as i32).max(2), ((v.height_px as f32 * q) as i32).max(2));
        if g.fbo.is_none_or(|f| f.2 != w || f.3 != h) {
            if let Some(f) = g.fbo.take() {
                gl.delete_framebuffer(f.0);
                gl.delete_texture(f.1);
            }
            if let (Ok(f), Some(t)) = (gl.create_framebuffer(), texture(gl, w, h, None)) {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f));
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(t), 0);
                g.fbo = Some((f, t, w, h));
            }
        }
        let Some(f) = g.fbo else { self.gpu = Some(g); return };
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f.0));
        gl.disable(glow::SCISSOR_TEST);
        let s = [0, 0, w, h];
        // un'animazione nuova entra in dissolvenza, e solo quando il suo shader e' pronto
        if self.back != self.shown {
            let ok = match self.back { Back::Scene(k) => g.ready(gl, k), _ => true };
            if ok {
                let scenes = matches!(self.back, Back::Scene(_)) || matches!(self.shown, Back::Scene(_));
                self.prev = self.shown;
                self.shown = self.back;
                self.swap = if scenes { 0.0 } else { 1.0 };
            } else { self.wait = true }
        }
        if let Back::Scene(k) = self.shown { if !g.ready(gl, k) { self.shown = Back::Cover; self.wait = true } }
        let over = self.over.filter(|k| { let r = g.ready(gl, *k); self.wait |= !r; r });
        let calm = self.calm.clamp(0.0, 1.0);
        let mut timed = false;
        if let Some((q, run, n)) = &mut g.clock {
            let i = *n % 4;
            if run[i] && gl.get_query_parameter_u32(q[i], glow::QUERY_RESULT_AVAILABLE) != 0 {
                let ms = gl.get_query_parameter_u32(q[i], glow::QUERY_RESULT) as f32 / 1e6;
                self.cost = if self.cost == 0.0 { ms } else { self.cost + (ms - self.cost) * 0.1 };
                run[i] = false;
            }
            if !run[i] { gl.begin_query(glow::TIME_ELAPSED, q[i]); timed = true }
        }
        let base = |g: &mut Gpu, b: Back, mix: f32| match b {
            Back::Scene(k) => g.draw(gl, k, s, self.t, self.dens, &self.cols, None, &self.look, mix),
            b => {
                if g.tex[1].is_some() {
                    g.draw(gl, BACK, s, self.t, 0.0, &self.cols, Some((self.fade, match b { Back::Photo => 1.0, Back::Video => 2.0, _ => 0.0 })), &self.look, mix);
                } else if mix > 0.5 {
                    gl.viewport(0, 0, w, h);
                    gl.clear_color(self.cols[0][0] * 0.16, self.cols[0][1] * 0.16, self.cols[0][2] * 0.16 + 0.02, 1.0);
                    gl.clear(glow::COLOR_BUFFER_BIT);
                }
            }
        };
        if calm < 0.999 {
            if self.swap < 0.999 { base(&mut g, self.prev, 1.0) }
            base(&mut g, self.shown, self.swap);
            if let Some(k) = over { g.draw(gl, k, s, self.ot, self.odens, &self.cols, None, &self.look, 1.0) }
        }
        if calm > 0.001 { base(&mut g, match self.shown { Back::Scene(_) => Back::Cover, b => b }, calm) }
        if let (true, Some((_, run, n))) = (timed, &mut g.clock) {
            gl.end_query(glow::TIME_ELAPSED);
            run[*n % 4] = true;
            *n += 1;
        }
        gl.bind_framebuffer(glow::FRAMEBUFFER, out);
        gl.enable(glow::SCISSOR_TEST);
        self.copy(gl, &mut g, full, info.pixels_per_point, None);
        gl.bind_vertex_array(None);
        self.gpu = Some(g);
    }
}
pub fn full(fx: &Shared, rect: egui::Rect) -> egui::Shape {
    let fx = fx.clone();
    egui::PaintCallback { rect, callback: Arc::new(egui_glow::CallbackFn::new(move |i, p| unsafe { fx.lock().unwrap().paint(p.gl(), &i, p.intermediate_fbo()) })) }.into()
}
/// Ridisegna lo sfondo sopra al contenuto, ma solo in alto e in basso e sfumato: niente righe nette dove finisce la lista.
pub fn veil(fx: &Shared, rect: egui::Rect, m: [f32; 4], op: f32) -> egui::Shape {
    let fx = fx.clone();
    egui::PaintCallback { rect, callback: Arc::new(egui_glow::CallbackFn::new(move |i, p| unsafe {
        let mut f = fx.lock().unwrap();
        let Some(mut g) = f.gpu.take() else { return };
        let v = i.viewport_in_pixels();
        f.copy(p.gl(), &mut g, [v.left_px, v.from_bottom_px, v.width_px, v.height_px], i.pixels_per_point, Some((m, op)));
        p.gl().bind_vertex_array(None);
        f.gpu = Some(g);
    })) }.into()
}
/// Un punto del disegno rifinito: dove sta, che pezzo dell'immagine mostra, entro quali limiti, con che colore.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vx { pub p: [f32; 2], pub uv: [f32; 2], pub r: [f32; 4], pub c: [u8; 4] }
pub type Lot = (egui::TextureId, Vec<Vx>, Vec<u32>);
// ogni punto dello schermo fa la media di 16 letture sull'area che copre davvero: scritte e copertine inclinate restano lisce
const FINE_V: &str = "layout(location=0) in vec2 p;layout(location=1) in vec2 t;layout(location=2) in vec4 r;layout(location=3) in vec4 c;uniform vec2 S;out vec2 u;flat out vec4 b;out vec4 k;void main(){u=t;b=r;k=c;gl_Position=vec4(p.x/S.x*2.-1.,1.-p.y/S.y*2.,0,1);}";
const FINE_F: &str = "uniform sampler2D X;in vec2 u;flat in vec4 b;in vec4 k;void main(){vec2 h=.5/vec2(textureSize(X,0));vec2 a=dFdx(u),d=dFdy(u);vec4 s=vec4(0);
for(int i=0;i<4;i++)for(int j=0;j<4;j++){vec2 q=u+a*((float(i)+.5)*.25-.5)+d*((float(j)+.5)*.25-.5);vec2 n=step(b.xy-h,q)*step(q,b.zw+h);s+=textureLod(X,q,0.)*n.x*n.y;}
gl_FragColor=s/16.*k;}";
/// Forme gia' in posizione (punti dello schermo), disegnate con la massima cura.
pub fn fine(fx: &Shared, rect: egui::Rect, lots: Vec<Lot>) -> egui::Shape {
    let fx = fx.clone();
    egui::PaintCallback { rect, callback: Arc::new(egui_glow::CallbackFn::new(move |i, p| unsafe {
        let mut f = fx.lock().unwrap();
        let gl: &glow::Context = p.gl();
        let mut g = f.gpu.take().unwrap_or_else(|| Gpu::new(gl));
        if g.fine.is_none() {
            let (v, t) = (format!("{}\n{FINE_V}", g.head.replace("out vec4 fc_;\n", "")), format!("{}{FINE_F}", g.head));
            match (build(gl, &v, &t), gl.create_vertex_array(), gl.create_buffer(), gl.create_buffer()) {
                (Ok(pr), Ok(vao), Ok(vb), Ok(ib)) => {
                    if !gl.get_program_link_status(pr) { eprintln!("rifinitura: {}", gl.get_program_info_log(pr)) }
                    gl.bind_vertex_array(Some(vao));
                    gl.bind_buffer(glow::ARRAY_BUFFER, Some(vb));
                    let st = std::mem::size_of::<Vx>() as i32;
                    for (n, c, o) in [(0, 2, 0), (1, 2, 8), (2, 4, 16)] { gl.enable_vertex_attrib_array(n); gl.vertex_attrib_pointer_f32(n, c, glow::FLOAT, false, st, o); }
                    gl.enable_vertex_attrib_array(3);
                    gl.vertex_attrib_pointer_f32(3, 4, glow::UNSIGNED_BYTE, true, st, 32);
                    gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ib));
                    g.fine = Some((pr, vao, vb, ib));
                }
                (Err(e), ..) => eprintln!("rifinitura: {e}"),
                _ => {}
            }
        }
        if let Some((pr, vao, vb, ib)) = g.fine {
            let [sw, sh] = i.screen_size_px.map(|v| v as i32);
            gl.viewport(0, 0, sw, sh);
            gl.use_program(Some(pr));
            gl.uniform_2_f32(gl.get_uniform_location(pr, "S").as_ref(), sw as f32 / i.pixels_per_point, sh as f32 / i.pixels_per_point);
            gl.uniform_1_i32(gl.get_uniform_location(pr, "X").as_ref(), 0);
            gl.enable(glow::BLEND);
            gl.blend_equation(glow::FUNC_ADD);
            gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_ALPHA, glow::ONE_MINUS_DST_ALPHA, glow::ONE);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vb));
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ib));
            for (t, v, n) in &lots {
                let Some(t) = p.texture(*t) else { continue };
                if n.is_empty() { continue }
                gl.bind_texture(glow::TEXTURE_2D, Some(t));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(&v[..])), glow::STREAM_DRAW);
                gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, std::slice::from_raw_parts(n.as_ptr() as *const u8, std::mem::size_of_val(&n[..])), glow::STREAM_DRAW);
                gl.draw_elements(glow::TRIANGLES, n.len() as i32, glow::UNSIGNED_INT, 0);
            }
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }
        f.gpu = Some(g);
    })) }.into()
}
#[derive(Clone, Copy)]
pub struct Glass { pub radius: f32, pub tint: [f32; 4], pub op: f32, /// solo le fasce sfumate in alto e in basso, riusando la sfocatura gia' fatta
    pub veil: Option<[f32; 4]> }
/// Lastra di vetro: sfoca davvero quello che e' gia' stato disegnato sotto.
pub fn glass(fx: &Shared, rect: egui::Rect, o: Glass) -> egui::Shape {
    let fx = fx.clone();
    egui::PaintCallback {
        rect: rect.expand(2.0),
        callback: Arc::new(egui_glow::CallbackFn::new(move |i, p| unsafe {
            let mut f = fx.lock().unwrap();
            let gl: &glow::Context = p.gl();
            let out = p.intermediate_fbo();
            let mut g = f.gpu.take().unwrap_or_else(|| Gpu::new(gl));
            let [sw, sh] = i.screen_size_px.map(|v| v as i32);
            g.chain(gl, sw, sh);
            if g.chain.len() == 3 {
                let mut sc = [0i32; 4];
                gl.get_parameter_i32_slice(glow::SCISSOR_BOX, &mut sc);
                gl.disable(glow::SCISSOR_TEST);
                let px = i.pixels_per_point;
                let (x0, y1) = (rect.left() * px, sh as f32 - rect.top() * px);
                let (x1, y0) = (rect.right() * px, sh as f32 - rect.bottom() * px);
                let m = 44.0 * px;
                let reg = [((x0 - m) / sw as f32).max(0.0), ((y0 - m) / sh as f32).max(0.0), ((x1 + m) / sw as f32).min(1.0), ((y1 + m) / sh as f32).min(1.0)];
                let c0 = g.chain[0];
                let b = |v: f32, n: i32| (v * n as f32).round() as i32;
                if o.veil.is_none() {
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, out);
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(c0.0));
                gl.blit_framebuffer(b(reg[0], sw), b(reg[1], sh), b(reg[2], sw), b(reg[3], sh), b(reg[0], c0.2), b(reg[1], c0.3), b(reg[2], c0.2), b(reg[3], c0.3), glow::COLOR_BUFFER_BIT, glow::LINEAR);
                let s = f.blur;
                g.pass(gl, DOWN, 0, 1, reg, s);
                g.pass(gl, DOWN, 1, 2, reg, s);
                g.pass(gl, UP, 2, 1, reg, s);
                g.pass(gl, UP, 1, 0, reg, s);
                }
                gl.bind_framebuffer(glow::FRAMEBUFFER, out);
                gl.enable(glow::SCISSOR_TEST);
                gl.scissor(sc[0], sc[1], sc[2], sc[3]);
                let v = i.viewport_in_pixels();
                gl.viewport(v.left_px, v.from_bottom_px, v.width_px, v.height_px);
                let (vao, tex) = (g.vao, c0.1);
                if let Some(p) = g.prog(gl, GLASS) {
                    gl.use_program(Some(p.p));
                    let u = |n: &str| p.u[n].as_ref();
                    gl.uniform_2_f32(u("R"), sw as f32, sh as f32);
                    gl.uniform_1_f32(u("D"), o.op);
                    gl.uniform_1_f32(u("F"), (o.radius * px).min((x1 - x0) / 2.0).min((y1 - y0) / 2.0));
                    gl.uniform_1_f32(u("K"), px);
                    let e = (1.0 / c0.2 as f32, 1.0 / c0.3 as f32);
                    gl.uniform_4_f32(u("M"), reg[0] + e.0, reg[1] + e.1, reg[2] - e.0, reg[3] - e.1);
                    gl.uniform_4_f32(u("N"), (x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0, (y1 - y0) / 2.0);
                    gl.uniform_4_f32(u("Q"), o.tint[0], o.tint[1], o.tint[2], o.tint[3]);
                    let m = o.veil.unwrap_or_default();
                    gl.uniform_4_f32(u("G"), m[0], m[1], m[2], m[3]);
                    gl.uniform_2_f32(u("W"), o.veil.is_some() as u8 as f32, 0.0);
                    gl.active_texture(glow::TEXTURE0);
                    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                    gl.uniform_1_i32(u("X"), 0);
                    gl.enable(glow::BLEND);
                    gl.blend_equation(glow::FUNC_ADD);
                    gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
                    gl.bind_vertex_array(Some(vao));
                    gl.draw_arrays(glow::TRIANGLES, 0, 3);
                }
                gl.bind_vertex_array(None);
            }
            f.gpu = Some(g);
        })),
    }
    .into()
}
/// Anteprima dal vivo di un'animazione nel pannello.
pub fn thumb(fx: &Shared, rect: egui::Rect, k: usize) -> egui::Shape {
    let fx = fx.clone();
    egui::PaintCallback {
        rect,
        callback: Arc::new(egui_glow::CallbackFn::new(move |i, p| unsafe {
            let mut f = fx.lock().unwrap();
            let gl: &glow::Context = p.gl();
            let mut g = f.gpu.take().unwrap_or_else(|| Gpu::new(gl));
            let v = i.viewport_in_pixels();
            // una sola anteprima viva: quella di prima libera subito la sua memoria
            if let Some(o) = g.look.replace(k).filter(|o| *o != k && f.shown != Back::Scene(*o) && f.prev != Back::Scene(*o) && f.over != Some(*o)) {
                if let Some(Slot::Ok(Prog { p, .. }) | Slot::Wait(p)) = g.progs.remove(&o) { gl.delete_program(p) }
            }
            if g.ready(gl, k) { g.draw(gl, k, [v.left_px, v.from_bottom_px, v.width_px, v.height_px], f.t, 0.7, &f.cols, None, &f.look, 1.0) } else { f.wait = true }
            gl.bind_vertex_array(None);
            f.gpu = Some(g);
        })),
    }
    .into()
}
/// Le anteprime gia' disegnate: una sola immagine, 10 per riga.
pub const SHEET: &[u8] = include_bytes!("../assets/effetti.jpg");
pub const COLS: usize = 10;
#[cfg(feature = "test")]
unsafe fn bake(gl: &glow::Context, g: &mut Gpu, out: &str) {
    let (w, h) = (288i32, 168i32);
    let (Ok(f), Some(t)) = (gl.create_framebuffer(), texture(gl, w, h, None)) else { return };
    gl.disable(glow::SCISSOR_TEST);
    let mut o = image::RgbImage::new(144 * COLS as u32, 84 * FXS.len().div_ceil(COLS) as u32);
    let cols = [[0.33, 0.6, 0.95], [0.66, 0.27, 0.56], [1.0, 0.84, 0.68]];
    for k in 0..FXS.len() {
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(t), 0);
        gl.viewport(0, 0, w, h);
        gl.clear_color(0.08, 0.095, 0.15, 1.0);
        gl.clear(glow::COLOR_BUFFER_BIT);
        g.draw(gl, k, [0, 0, w, h], 47.0, 0.7, &cols, None, &Look::default(), 1.0);
        let mut b = vec![0u8; (w * h * 4) as usize];
        gl.read_pixels(0, 0, w, h, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut b)));
        let i = image::DynamicImage::ImageRgba8(image::RgbaImage::from_raw(w as u32, h as u32, b).unwrap()).flipv().resize_exact(144, 84, image::imageops::FilterType::Triangle).to_rgb8();
        image::imageops::replace(&mut o, &i, (k % COLS) as i64 * 144, (k / COLS) as i64 * 84);
        g.progs.retain(|n, s| match s { Slot::Ok(p) if *n == k => { gl.delete_program(p.p); false } _ => true });
    }
    let _ = o.save(out);
    std::process::exit(0);
}
/// Dalla copertina: sfondo sfocato e tre colori.
pub fn digest(im: &image::RgbaImage) -> (Pix, [[f32; 3]; 3]) {
    let s = image::imageops::resize(im, 40, 24, image::imageops::FilterType::Triangle);
    let mut b = vec![([0f32; 3], 0f32); 12];
    for p in s.pixels() {
        let c = [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0];
        let (mx, mn) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
        let d = mx - mn;
        if d < 0.1 {
            continue;
        }
        let h = if mx == c[0] { ((c[1] - c[2]) / d + 6.0) % 6.0 } else if mx == c[1] { (c[2] - c[0]) / d + 2.0 } else { (c[0] - c[1]) / d + 4.0 };
        let (e, w) = (&mut b[(h * 2.0) as usize % 12], d * mx);
        e.1 += w;
        for i in 0..3 {
            e.0[i] += c[i] * w;
        }
    }
    b.retain(|x| x.1 > 2.0);
    b.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut t: Vec<[f32; 3]> = b.iter().take(3).map(|x| x.0.map(|v| v / x.1)).collect();
    if t.is_empty() {
        t.push([0.58, 0.62, 0.72]);
    }
    while t.len() < 3 {
        let a = t[0];
        t.push([a[1] * 0.45 + a[0] * 0.55, a[2] * 0.45 + a[1] * 0.55, a[0] * 0.45 + a[2] * 0.55]);
    }
    let lv = |c: [f32; 3], l: f32| { let m = c[0].max(c[1]).max(c[2]).max(0.01); c.map(|v| v / m * l) };
    let (w, h) = im.dimensions();
    let hh = (w as f32 * 0.5625).min(h as f32) as u32;
    let crop = image::imageops::crop_imm(im, 0, (h - hh) / 2, w, hh.max(1)).to_image();
    let small = image::imageops::resize(&crop, 96, 54, image::imageops::FilterType::Triangle);
    let blur = image::imageops::blur(&small, 5.0);
    ((96, 54, blur.into_raw()), [lv(t[0], 0.9), lv(t[1], 0.62), lv(t[2], 1.0).map(|v| v * 0.7 + 0.3)])
}
