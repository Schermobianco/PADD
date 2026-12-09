//! Sfondi degli avversari dietro le partite della scalata di NEXT contro la CPU (menu BACKGROUND:
//! intensità in percento, 0 = nessuno sfondo), ognuno nel colore del suo avversario:
//! - ARCADE: stelle in tre strati che scorrono a velocità diverse, qualcuna gialla;
//! - TWIST: una galassia a spirale che gira piano, spostata in alto a destra;
//! - HAMMER: asteroidi alla deriva, illuminati di rosso da una stella fuori dallo schermo;
//! - TITAN: un pianeta enorme sul fondo, con le bande di nubi che scorrono e una luna;
//! - BLASTER: una flotta di incrociatori a cuneo, verdi, visti di tre quarti dall'alto;
//! - RUSH: scie di luce da un punto lontano, come in un salto nell'iperspazio;
//! - GUARDIAN: uno scudo di esagoni con un'onda lenta, e un'onda da ogni colpo di racchetta;
//! - OMEGA: un disturbo come la neve di un televisore, con guasti di un attimo a caso; quando OMEGA
//!   cambia forma il disturbo sfarfalla, il guasto è più forte e il colore diventa quello nuovo.
//!
//! Solo grafica: gli sfondi non toccano la partita né il suo generatore casuale (ne hanno uno loro),
//! quindi le versioni restano identiche tick per tick. Si disegnano in pixel arcade (240 righe del
//! campo), larghi quanto il campo, sotto tutto il resto; restano scuri e lenti perché palla e
//! racchette si leggano sempre.
//!
//! Con la feature `padd77` ogni avversario ha la stessa scena di PADD (stesso stato, stesse
//! animazioni e reazioni) ridisegnata in stile Neon Noir (modulo `n77` qui sotto): cielo indaco a
//! retino, stelle ciano e magenta, le nervature della cupola di vetro della Grid League ai lati.
//! Le funzioni di disegno di PADD lì non servono.

#![cfg_attr(feature = "padd77", allow(dead_code))]

use std::cell::RefCell;

use macroquad::prelude::*;
use paddws_core::PaddleKind;

use crate::platform::Instant;
use crate::render::Renderer;

/// Righe del campo in pixel arcade, e larghezza su cui nascono stelle e oggetti (oltre il campo più
/// largo, a 2,2:1).
const H: f32 = 240.0;
const W_MAX: f32 = 540.0;
/// Durata di un'onda dello scudo del GUARDIAN e del guasto di OMEGA quando cambia forma (s).
const RIPPLE_LIFE: f32 = 2.6;
const MORPH_GLITCH: f32 = 0.45;
/// Il disegno dello sfondo nel suo buffer: se costa più di `SLOW_COST` secondi (media mobile) lo si
/// rifà un frame sì e uno no (`SLOW_PERIOD`), come sul Pi 2 del Deck; sotto `FAST_COST` a ogni frame.
const SLOW_COST: f64 = 0.0012;
const FAST_COST: f64 = 0.0006;
const SLOW_PERIOD: f32 = 1.0 / 30.0 - 0.004;
/// Le bande del pianeta del TITAN si ridipingono al più 20 volte al secondo: scorrono di pochi pixel
/// al secondo.
const TITAN_PERIOD: f32 = 1.0 / 20.0;

/// Di chi è lo sfondo: un avversario della scalata o OMEGA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Kind(PaddleKind),
    Omega,
}

/// Generatore casuale degli sfondi (xorshift), separato da quello della partita.
struct Rng(u32);

impl Rng {
    fn new(seed: u32) -> Self {
        Self(seed | 1)
    }

    /// Numero in [0, 1).
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// Numero in [0, 1) da un intero, senza stato: il disturbo di OMEGA cambia a ogni frame.
fn hash01(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

/// Soglia del retino ordinato 4x4 per il pixel (x, y), in (0, 1).
fn bayer(x: i32, y: i32) -> f32 {
    const M: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (f32::from(M[((y & 3) * 4 + (x & 3)) as usize]) + 0.5) / 16.0
}

type Rgb = [f32; 3];

/// Colore da canali 0-255 con luminosità `k` e trasparenza `a`.
fn color(c: Rgb, k: f32, a: f32) -> Color {
    Color::new((c[0] * k / 255.0).min(1.0), (c[1] * k / 255.0).min(1.0), (c[2] * k / 255.0).min(1.0), a.clamp(0.0, 1.0))
}

fn mix(p: Rgb, q: Rgb, t: f32) -> Rgb {
    [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, p[2] + (q[2] - p[2]) * t]
}

const WHITE_RGB: Rgb = [255.0, 255.0, 255.0];

struct Star {
    x: f32,
    y: f32,
    b: f32,
    tw: f32,
    big: bool,
}

fn make_stars(rng: &mut Rng, n: usize) -> Vec<Star> {
    (0..n)
        .map(|_| Star {
            x: rng.next() * W_MAX,
            y: rng.next() * H,
            b: 0.15 + rng.next() * 0.6,
            tw: rng.next() * std::f32::consts::TAU,
            big: rng.next() < 0.06,
        })
        .collect()
}

/// Disegno in pixel arcade: `u` unità del campo per pixel arcade, `wa` larghezza del campo in pixel.
#[derive(Clone, Copy)]
struct Px {
    u: f32,
    wa: f32,
}

impl Px {
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        draw_rectangle(x * self.u, y * self.u, w * self.u, h * self.u, c);
    }

    fn line(&self, a: Vec2, b: Vec2, thickness: f32, c: Color) {
        draw_line(a.x * self.u, a.y * self.u, b.x * self.u, b.y * self.u, thickness * self.u, c);
    }

    fn tri(&self, a: Vec2, b: Vec2, c: Vec2, col: Color) {
        draw_triangle(a * self.u, b * self.u, c * self.u, col);
    }

    /// Poligono convesso, a ventaglio dal primo vertice.
    fn poly(&self, p: &[Vec2], c: Color) {
        for k in 1..p.len().saturating_sub(1) {
            self.tri(p[0], p[k], p[k + 1], c);
        }
    }

    fn stars(&self, stars: &[Star], t: f32, skip: impl Fn(f32, f32) -> bool) {
        for s in stars.iter().filter(|s| s.x < self.wa && !skip(s.x, s.y)) {
            let a = s.b * (0.75 + 0.25 * (t * 1.3 + s.tw).sin());
            let side = if s.big { 2.0 } else { 1.0 };
            self.rect(s.x.floor(), s.y.floor(), side, side, Color::new(225.0 / 255.0, 232.0 / 255.0, 1.0, a));
        }
    }

    /// Disco illuminato da `light` (x, y del verso della luce), a retino.
    fn disc(&self, cx: f32, cy: f32, r: i32, c: Rgb, light: (f32, f32)) {
        let rf = r as f32;
        for y in -r..=r {
            for x in -r..=r {
                if x * x + y * y > r * r {
                    continue;
                }
                let nz = (1.0 - (x * x + y * y) as f32 / (rf * rf)).max(0.0).sqrt();
                let l = ((x as f32 / rf) * light.0 + (y as f32 / rf) * light.1 + nz * 0.5).max(0.0) * 0.8 + 0.1;
                let q = (l * 4.0 + bayer(x + 64, y + 64)).floor() / 4.0;
                self.rect((cx + x as f32).round(), (cy + y as f32).round(), 1.0, 1.0, color(c, q, 1.0));
            }
        }
    }
}

/// Contorni degli esagoni del GUARDIAN, tutti con la stessa misura: gli stessi vertici di
/// `draw_poly_lines(x, y, 6, radius, 30.0, thickness, c)` di macroquad, ma con gli scostamenti dal
/// centro calcolati una volta (macroquad rifà 24 seni e coseni per esagono) e mandati a gruppi, un
/// disegno per gruppo dentro i limiti di macroquad (5000 indici).
struct HexLines {
    off: [Vec2; 24],
    vertices: Vec<macroquad::models::Vertex>,
    indices: Vec<u16>,
}

impl HexLines {
    const MAX_INDICES: usize = 4800;

    fn new(radius: f32, thickness: f32) -> Self {
        // come `draw_arc` con 6 lati, rotazione 30 gradi e arco di 360
        let (rot, span) = (30f32.to_radians(), 360f32.to_radians() / 6.0);
        let mut off = [Vec2::ZERO; 24];
        for i in 0..6 {
            let start = i as f32 * span + rot;
            let end = start + span;
            for (k, (angle, r)) in [(start, radius), (start, radius + thickness), (end, radius), (end, radius + thickness)].into_iter().enumerate() {
                off[i * 4 + k] = r * Vec2::from_angle(angle);
            }
        }
        Self { off, vertices: Vec::new(), indices: Vec::new() }
    }

    /// Il contorno dell'esagono con centro (x, y) nel colore `c`.
    fn push(&mut self, x: f32, y: f32, c: Color) {
        if self.indices.len() + 36 > Self::MAX_INDICES {
            self.flush();
        }
        let centre = Vec2::new(x, y);
        for i in 0..6 {
            let base = self.vertices.len() as u16;
            self.indices.extend([0, 1, 2, 2, 1, 3].map(|k| k + base));
            for o in &self.off[i * 4..i * 4 + 4] {
                let p = centre + *o;
                self.vertices.push(macroquad::models::Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c));
            }
        }
    }

    /// Disegna i contorni raccolti.
    fn flush(&mut self) {
        if self.indices.is_empty() {
            return;
        }
        let mesh = macroquad::models::Mesh {
            vertices: std::mem::take(&mut self.vertices),
            indices: std::mem::take(&mut self.indices),
            texture: None,
        };
        macroquad::models::draw_mesh(&mesh);
        (self.vertices, self.indices) = (mesh.vertices, mesh.indices);
        self.vertices.clear();
        self.indices.clear();
    }
}

struct Rock {
    x: f32,
    y: f32,
    r: f32,
    vx: f32,
    vy: f32,
    a: f32,
    va: f32,
    shade: f32,
    pts: Vec<(f32, f32)>,
}

impl Rock {
    fn new(rng: &mut Rng, x: f32) -> Self {
        let r = 3.0 + rng.next() * rng.next() * 16.0;
        let n = 7 + (rng.next() * 4.0) as usize;
        Self {
            x,
            y: rng.next() * H * 1.1 - H * 0.1,
            r,
            vx: -(3.0 + rng.next() * 7.0) * (12.0 / (r + 6.0)),
            vy: 1.0 + rng.next() * 3.0,
            a: rng.next() * std::f32::consts::TAU,
            va: (rng.next() - 0.5) * 0.6,
            shade: rng.next() * 14.0,
            pts: (0..n).map(|i| (i as f32 / n as f32 * std::f32::consts::TAU, r * (0.7 + rng.next() * 0.35))).collect(),
        }
    }

    fn points(&self, scale: f32, dx: f32, dy: f32) -> Vec<Vec2> {
        self.pts
            .iter()
            .map(|&(ang, rad)| {
                let a = ang + self.a;
                vec2(self.x + dx + a.cos() * rad * scale, self.y + dy + a.sin() * rad * scale)
            })
            .collect()
    }
}

struct Ship {
    far: bool,
    len: f32,
    h: f32,
    ph: f32,
    /// finestre: (x lungo la nave, frazione in altezza, sul fianco o sopra)
    win: Vec<(f32, f32, bool)>,
    x: f32,
    y: f32,
    v: f32,
}

impl Ship {
    fn new(rng: &mut Rng, far: bool) -> Self {
        let len = if far { 30.0 + rng.next() * 40.0 } else { 60.0 + rng.next() * 70.0 };
        let h = if far { 4.0 + rng.next() * 3.0 } else { 7.0 + rng.next() * 6.0 };
        let win = (0..(len / 4.0) as usize).map(|_| (rng.next() * len, rng.next(), rng.next() < 0.5)).collect();
        Self {
            far,
            len,
            h,
            ph: rng.next() * std::f32::consts::TAU,
            win,
            x: rng.next() * (W_MAX + 200.0) - 100.0,
            y: 30.0 + rng.next() * (H - 50.0),
            v: if far { 3.0 + rng.next() * 2.0 } else { 6.0 + rng.next() * 4.0 },
        }
    }
}

/// Un pixel del pianeta del TITAN: posto nell'immagine, latitudine, longitudine, luce, luce a retino
/// (`q`, sesti) e seno e coseno della fase delle nubi a t = 0 (calcolati una volta per larghezza del
/// campo: a ogni frame restano solo moltiplicazioni, vedi `Cell::band`).
struct Cell {
    i: usize,
    lat: f32,
    // longitudine e luce servono solo alle luci delle città di PADD 77 (e alla prova delle bande)
    #[cfg_attr(not(any(feature = "padd77", test)), allow(dead_code))]
    lon: f32,
    #[cfg_attr(not(feature = "padd77"), allow(dead_code))]
    light: f32,
    q: f32,
    sin0: f32,
    cos0: f32,
}

impl Cell {
    /// Banda di nubi del pixel al tempo con `wave` = (seno, coseno) di 0,25 t: 2 chiara, 1 media,
    /// 0 scura. È `sin(lat * 60 + 0,9 sin(lon * 5 + lat * 8 + 0,25 t))` confrontato con 0,25 e
    /// -0,35, senza seni: quello dentro si ricava dalla somma degli angoli, quello fuori dalla
    /// posizione dell'angolo nel giro (sin x > s quando x è fra asin s e pi - asin s).
    fn band(&self, wave: (f32, f32)) -> u8 {
        use std::f32::consts::{PI, TAU};
        const HI: f32 = 0.252_680_26; // asin(0,25)
        const LO: f32 = 0.357_571_1; // asin(0,35)
        let inner = self.sin0 * wave.1 + self.cos0 * wave.0;
        let x = self.lat * 60.0 + 0.9 * inner;
        let r = x - (x / TAU).floor() * TAU;
        if r > HI && r < PI - HI {
            2
        } else if r > PI + LO && r < TAU - LO {
            0
        } else {
            1
        }
    }
}

/// (seno, coseno) di 0,25 t, la parte della fase delle nubi che cambia col tempo (`Cell::band`).
fn titan_wave(t: f32) -> (f32, f32) {
    (t * 0.25).sin_cos()
}

/// Pianeta del TITAN: centro e raggio in pixel arcade, con il campo largo `wa`.
fn titan_planet(wa: f32) -> (f32, f32, f32) {
    (wa * 0.42, H + 215.0, 270.0)
}
/// Prima riga del pianeta.
const TITAN_TOP: usize = (H + 215.0 - 270.0) as usize;

/// Uno strato di stelle dell'ARCADE: velocità, luminosità, lato, stelle (x, y, gialla).
type Layer = (f32, f32, f32, Vec<(f32, f32, bool)>);

enum Scene {
    Arcade {
        layers: Vec<Layer>,
    },
    Twist {
        stars: Vec<Star>,
        parts: Vec<(f32, f32, f32)>,
    },
    Hammer {
        stars: Vec<Star>,
        glow: Texture2D,
        rocks: Vec<Rock>,
    },
    Titan {
        stars: Vec<Star>,
        image: Image,
        texture: Texture2D,
        cells: Vec<Cell>,
        cells_w: f32,
    },
    Blaster {
        stars: Vec<Star>,
        ships: Vec<Ship>,
    },
    Rush {
        streaks: Vec<(f32, f32, f32, f32)>,
    },
    Guardian {
        ripples: Vec<(f32, f32, f32)>,
    },
    Omega {
        stars: Vec<Star>,
        glitch_at: f32,
        glitch_len: f32,
        morph_at: f32,
    },
}

/// Sfondo di una partita: il tempo che scorre, il suo generatore casuale e lo stato del tema.
pub struct Backdrop {
    theme: Theme,
    t: f32,
    rng: Rng,
    scene: Scene,
    /// PADD 77: il cielo indaco a retino sotto la scena (fatto una volta sola)
    #[cfg(feature = "padd77")]
    sky77: Texture2D,
    /// l'ultima volta che si sono dipinte le bande del TITAN
    titan_at: f32,
    /// lo sfondo già disegnato (`draw`)
    cache: RefCell<Option<Cache>>,
}

/// Lo sfondo già disegnato a pixel arcade: il buffer e la sua misura, il tempo e il colore con cui è
/// stato fatto, il costo medio del disegno e se lo si rifà solo a frame alterni.
struct Cache {
    rt: RenderTarget,
    size: (u32, u32),
    t: f32,
    accent: [u8; 3],
    cost: f64,
    slow: bool,
}

impl Backdrop {
    /// Sfondo di `theme`, con il seme `seed` (non quello della partita).
    pub fn new(theme: Theme, seed: u32) -> Self {
        let mut rng = Rng::new(seed ^ 0x5F0D_0B0E);
        let scene = new_scene(theme, &mut rng);
        Self {
            theme,
            t: 0.0,
            rng,
            scene,
            #[cfg(feature = "padd77")]
            sky77: n77::sky(),
            titan_at: f32::NEG_INFINITY,
            cache: RefCell::new(None),
        }
    }
}

/// La scena per `theme`, con i suoi oggetti tirati a sorte da `rng` (la stessa in PADD e PADD 77).
fn new_scene(theme: Theme, rng: &mut Rng) -> Scene {
    match theme {
        Theme::Kind(PaddleKind::Arcade) => Scene::Arcade {
            layers: [(91, 4.0, 0.3, 1.0), (52, 11.0, 0.55, 1.0), (26, 24.0, 0.9, 2.0)]
                .into_iter()
                .map(|(n, speed, b, size)| {
                    let stars = (0..n).map(|_| (rng.next() * W_MAX, rng.next() * H, rng.next() < 0.18)).collect();
                    (speed, b, size, stars)
                })
                .collect(),
        },
        Theme::Kind(PaddleKind::Twist) => Scene::Twist {
            stars: make_stars(rng, 90),
            parts: (0..900)
                .map(|i| {
                    let r = 4.0 + rng.next().powf(0.75) * 105.0;
                    let arm = if i % 2 == 0 { 0.0 } else { std::f32::consts::PI };
                    (r, arm + r * 0.055 + (rng.next() - 0.5) * (0.25 + r / 200.0), 0.4 + rng.next() * 0.6)
                })
                .collect(),
        },
        Theme::Kind(PaddleKind::Hammer) => {
            let stars = make_stars(rng, 70);
            let rocks = (0..15)
                .map(|_| {
                    let x = rng_x(rng);
                    Rock::new(rng, x)
                })
                .collect();
            Scene::Hammer { stars, glow: hammer_glow(), rocks }
        }
        Theme::Kind(PaddleKind::Titan) => {
            let image = Image::gen_image_color(W_MAX as u16, (H as usize - TITAN_TOP) as u16, BLANK);
            let texture = Texture2D::from_image(&image);
            texture.set_filter(FilterMode::Nearest);
            Scene::Titan { stars: make_stars(rng, 110), image, texture, cells: Vec::new(), cells_w: 0.0 }
        }
        Theme::Kind(PaddleKind::Blaster) => {
            let stars = make_stars(rng, 110);
            let ships = [true, true, true, false, false].into_iter().map(|far| Ship::new(rng, far)).collect();
            Scene::Blaster { stars, ships }
        }
        Theme::Kind(PaddleKind::Rush) => Scene::Rush {
            streaks: (0..120)
                .map(|_| (rng.next() * std::f32::consts::TAU, rng.next(), 0.5 + rng.next() * 0.6, rng.next()))
                .collect(),
        },
        Theme::Kind(PaddleKind::Guardian) => Scene::Guardian { ripples: Vec::new() },
        Theme::Omega => Scene::Omega {
            stars: make_stars(rng, 60),
            glitch_at: 2.0,
            glitch_len: 0.2,
            morph_at: -9.0,
        },
    }
}

impl Backdrop {
    pub fn theme(&self) -> Theme {
        self.theme
    }

    /// Avanza di `dt` secondi con il campo largo `wa` pixel arcade; `accent` è il colore con cui si
    /// disegnerà (il pianeta del TITAN si dipinge qui).
    pub fn update(&mut self, dt: f32, wa: f32, accent: [u8; 3]) {
        self.t += dt;
        let t = self.t;
        let rng = &mut self.rng;
        match &mut self.scene {
            Scene::Hammer { rocks, .. } => {
                for r in rocks.iter_mut() {
                    (r.x, r.y, r.a) = (r.x + r.vx * dt, r.y + r.vy * dt, r.a + r.va * dt);
                    if r.x < -r.r - 4.0 || r.y > H + r.r + 4.0 {
                        let x = wa + r.r + 4.0 + rng.next() * 30.0;
                        *r = Rock::new(rng, x);
                    }
                }
            }
            Scene::Titan { image, texture, cells, cells_w, .. } => {
                let resized = (wa - *cells_w).abs() > 0.5;
                if resized {
                    *cells = titan_cells(wa);
                    *cells_w = wa;
                    image.bytes.fill(0);
                } else if t - self.titan_at < TITAN_PERIOD {
                    return;
                }
                self.titan_at = t;
                #[cfg(not(feature = "padd77"))]
                titan_paint(image, cells, t, accent.map(f32::from));
                #[cfg(feature = "padd77")]
                n77::titan_paint(image, cells, t, accent.map(f32::from));
                texture.update(image);
            }
            Scene::Blaster { ships, .. } => {
                for s in ships.iter_mut() {
                    s.x -= s.v * dt;
                    if s.x + s.len < -30.0 {
                        s.x = wa + 10.0 + rng.next() * 120.0;
                        s.y = 30.0 + rng.next() * (H - 50.0);
                    }
                }
            }
            Scene::Guardian { ripples } => ripples.retain(|r| t - r.2 < RIPPLE_LIFE),
            Scene::Omega { glitch_at, glitch_len, .. } if t > *glitch_at + *glitch_len => {
                *glitch_at = t + 1.5 + rng.next() * 4.0;
                *glitch_len = 0.08 + rng.next() * 0.25;
            }
            _ => {}
        }
    }

    /// Colpo di racchetta in (x, y), pixel arcade dall'alto a sinistra: l'onda dello scudo del GUARDIAN.
    pub fn hit(&mut self, x: f32, y: f32) {
        if let Scene::Guardian { ripples } = &mut self.scene {
            ripples.push((x, y, self.t));
            if ripples.len() > 8 {
                ripples.remove(0);
            }
        }
    }

    /// OMEGA ha cambiato forma: il guasto forte.
    pub fn morph(&mut self) {
        if let Scene::Omega { morph_at, .. } = &mut self.scene {
            *morph_at = self.t;
        }
    }

    /// Disegna lo sfondo sul campo di `w` x `h` unità nel colore `accent` (per OMEGA quello della
    /// forma che ha), con l'intensità `k` (0-1): il resto lo scurisce un velo nero.
    ///
    /// Lo sfondo si disegna in un buffer a pixel arcade (240 righe, largo quanto il campo) e il
    /// buffer si posa sul campo: un pixel per pixel arcade invece di quattro o più. Se il disegno
    /// costa troppo (il Pi 2 del Deck) il buffer si rifà un frame sì e uno no; si rifà sempre quando
    /// cambiano misura o colore.
    pub fn draw(&self, r: &Renderer, w: f32, h: f32, accent: [u8; 3], k: f32) {
        if k <= 0.0 {
            return;
        }
        self.prepare(r, w, h, accent);
        let cache = self.cache.borrow();
        let Some(c) = cache.as_ref() else { return };
        let size = c.size;
        // il buffer sul campo, scurito dall'intensità (sotto c'è il nero del campo)
        let u = h / H;
        draw_texture_ex(
            &c.rt.texture,
            0.0,
            0.0,
            Color::new(k, k, k, 1.0),
            DrawTextureParams {
                dest_size: Some(vec2(size.0 as f32 * u, h)),
                flip_y: true,
                ..Default::default()
            },
        );
    }

    /// Rifà il buffer dello sfondo se serve (una volta per tempo dello sfondo). Chiamato prima di
    /// cominciare il frame (`Play::prepare`), il buffer si disegna senza interrompere il disegno
    /// dello schermo: sui driver a tile come vc4 (Pi 2 e 3) passare a un altro bersaglio a metà
    /// frame costringe a salvare e ricaricare tutto lo schermo. `draw` lo chiama comunque.
    pub fn prepare(&self, r: &Renderer, w: f32, h: f32, accent: [u8; 3]) {
        let wa = w / (h / H);
        let size = (wa.ceil().max(1.0) as u32, H as u32);
        let mut cache = self.cache.borrow_mut();
        if cache.as_ref().is_none_or(|c| c.size != size) {
            let rt = render_target(size.0, size.1);
            rt.texture.set_filter(FilterMode::Nearest);
            *cache = Some(Cache { rt, size, t: f32::NEG_INFINITY, accent, cost: 0.0, slow: false });
        }
        let c = cache.as_mut().expect("buffer dello sfondo");
        let period = if c.slow { SLOW_PERIOD } else { 0.0 };
        // allo stesso tempo il buffer è già quello giusto
        if c.accent != accent || self.t < c.t || (self.t > c.t && self.t - c.t >= period) {
            let start = Instant::now();
            let dims = vec2(size.0 as f32, size.1 as f32);
            r.draw_offscreen(&c.rt, dims, || self.draw_scene(&Px { u: 1.0, wa }, accent.map(f32::from)));
            let cost = start.elapsed().as_secs_f64();
            c.cost = if c.t.is_finite() { c.cost * 0.9 + cost * 0.1 } else { cost };
            c.slow = if c.slow { c.cost > FAST_COST } else { c.cost > SLOW_COST };
            (c.t, c.accent) = (self.t, accent);
        }
    }

    /// La scena nel buffer a pixel arcade (`px.u` = 1), sopra il nero.
    fn draw_scene(&self, px: &Px, acc: Rgb) {
        let px = *px;
        let t = self.t;
        #[cfg(feature = "padd77")]
        n77::draw(&px, &self.scene, &self.sky77, t, acc);
        #[cfg(not(feature = "padd77"))]
        match &self.scene {
            Scene::Arcade { layers } => draw_arcade(&px, layers, t, acc),
            Scene::Twist { stars, parts } => draw_twist(&px, stars, parts, t, acc),
            Scene::Hammer { stars, glow, rocks } => draw_hammer(&px, stars, glow, rocks, t, acc),
            Scene::Titan { stars, texture, .. } => draw_titan(&px, stars, texture, t),
            Scene::Blaster { stars, ships } => draw_blaster(&px, stars, ships, t, acc),
            Scene::Rush { streaks } => draw_rush(&px, streaks, t, acc),
            Scene::Guardian { ripples } => draw_guardian(&px, ripples, t, acc),
            Scene::Omega { stars, glitch_at, glitch_len, morph_at } => {
                let random = t >= *glitch_at && t < *glitch_at + *glitch_len;
                draw_omega(&px, stars, t, acc, t - *morph_at, random);
            }
        }
    }
}

fn rng_x(rng: &mut Rng) -> f32 {
    rng.next() * W_MAX
}

fn draw_arcade(px: &Px, layers: &[Layer], t: f32, acc: Rgb) {
    for (speed, b, size, stars) in layers {
        for &(x, y, tint) in stars {
            let x = (x - t * speed).rem_euclid(W_MAX);
            if x >= px.wa {
                continue;
            }
            let c = if tint { color(acc, 1.0, b * 0.8) } else { Color::new(225.0 / 255.0, 232.0 / 255.0, 1.0, *b) };
            px.rect(x.floor(), y.floor(), *size, *size, c);
        }
    }
}

fn draw_twist(px: &Px, stars: &[Star], parts: &[(f32, f32, f32)], t: f32, acc: Rgb) {
    px.stars(stars, t, |_, _| false);
    let (cx, cy) = (px.wa * 0.7, H * 0.34);
    // nucleo: cerchi sempre più piccoli e più chiari
    let core = mix(acc, [255.0, 235.0, 255.0], 0.6);
    for i in 0..6 {
        let r = 26.0 * (1.0 - i as f32 / 6.0);
        draw_circle(cx * px.u, cy * px.u, r * px.u, color(core, 1.0, 0.08));
    }
    let (ct, st) = ((-0.35f32).cos(), (-0.35f32).sin());
    for &(r, th0, b) in parts {
        let th = th0 + t * 0.35 / (1.0 + r / 20.0);
        let (x0, y0) = (th.cos() * r, th.sin() * r * 0.45);
        let c = mix(acc, [255.0, 240.0, 255.0], (1.0 - r / 28.0).max(0.0));
        let a = (1.0 - r / 125.0) * 0.8 * b + 0.08;
        px.rect((cx + x0 * ct - y0 * st).floor(), (cy + x0 * st + y0 * ct).floor(), 1.0, 1.0, color(c, 1.0, a));
    }
}

/// Bagliore della stella dell'HAMMER, a retino, largo `W_MAX` con il bordo destro sul bordo destro
/// del campo: in bianco, prende il colore quando si disegna.
fn hammer_glow() -> Texture2D {
    let mut image = Image::gen_image_color(W_MAX as u16, H as u16, BLANK);
    for y in 0..H as i32 {
        for x in 0..W_MAX as i32 {
            let (xf, yf) = (x as f32, y as f32);
            let mut v = (1.0 - ((W_MAX + 30.0 - xf) / 170.0).hypot((yf - H * 0.3) / 220.0)).max(0.0);
            v = v * v * 0.42;
            v += 0.05 * ((xf * 0.045 + (yf * 0.06).sin() * 2.0).sin() * (yf * 0.03 + xf * 0.01).sin()).max(0.0);
            let q = (v * 6.0 + bayer(x, y)).floor() / 6.0;
            if q > 0.0 {
                image.set_pixel(x as u32, y as u32, color(WHITE_RGB, q, 1.0));
            }
        }
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Nearest);
    texture
}

fn draw_hammer(px: &Px, stars: &[Star], glow: &Texture2D, rocks: &[Rock], t: f32, acc: Rgb) {
    draw_texture_ex(
        glow,
        (px.wa - W_MAX) * px.u,
        0.0,
        color(acc, 1.0, 1.0),
        DrawTextureParams { dest_size: Some(vec2(W_MAX * px.u, H * px.u)), ..Default::default() },
    );
    px.stars(stars, t, |_, _| false);
    // tutta la roccia nel rosso della stella, poi la parte in ombra più piccola e spostata a
    // sinistra: resta il bordo illuminato a destra
    for r in rocks {
        px.poly(&r.points(1.0, 0.0, 0.0), color(acc, 0.55, 1.0));
        let v = 28.0 + r.shade;
        px.poly(&r.points(0.82, -r.r * 0.2, r.r * 0.08), color([v, v - 4.0, v - 4.0], 1.0, 1.0));
    }
}

fn titan_cells(wa: f32) -> Vec<Cell> {
    let (cx, cy, r) = titan_planet(wa);
    let light = {
        let v = [-0.45f32, -0.75, 0.5];
        let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        v.map(|c| c / n)
    };
    let mut cells = Vec::new();
    for y in TITAN_TOP..H as usize {
        for x in 0..(wa.ceil() as usize).min(W_MAX as usize) {
            let (nx, ny) = ((x as f32 - cx) / r, (y as f32 - cy) / r);
            let q2 = 1.0 - nx * nx - ny * ny;
            if q2 <= 0.0 {
                continue;
            }
            let nz = q2.sqrt();
            let l = ((nx * light[0] + ny * light[1] + nz * light[2]).max(0.0) * 0.55 + 0.07) * nz.powf(0.35);
            let (lat, lon) = ((-ny).asin(), nx.atan2(nz));
            let (sin0, cos0) = (lon * 5.0 + lat * 8.0).sin_cos();
            cells.push(Cell {
                i: ((y - TITAN_TOP) * W_MAX as usize + x) * 4,
                lat,
                lon,
                light: l,
                q: (l * 6.0 + bayer(x as i32, y as i32)).floor() / 6.0,
                sin0,
                cos0,
            });
        }
    }
    cells
}

/// Bande di nubi del TITAN al tempo `t` nel colore `acc`, nell'immagine della parte bassa del campo.
fn titan_paint(image: &mut Image, cells: &[Cell], t: f32, acc: Rgb) {
    let dark = mix(acc, [60.0, 20.0, 10.0], 0.55);
    let mid = mix(acc, dark, 0.5);
    let wave = titan_wave(t);
    for c in cells {
        let base = [dark, mid, acc][usize::from(c.band(wave))];
        let q = c.q;
        image.bytes[c.i..c.i + 4].copy_from_slice(&[(base[0] * q) as u8, (base[1] * q) as u8, (base[2] * q) as u8, 255]);
    }
}

fn draw_titan(px: &Px, stars: &[Star], texture: &Texture2D, t: f32) {
    let (cx, cy, r) = titan_planet(px.wa);
    let inside = |x: f32, y: f32| ((x - cx) / r).powi(2) + ((y - cy) / r).powi(2) < 1.0;
    draw_texture_ex(
        texture,
        0.0,
        TITAN_TOP as f32 * px.u,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(W_MAX * px.u, (H - TITAN_TOP as f32) * px.u)),
            ..Default::default()
        },
    );
    px.stars(stars, t, inside);
    // la luna gira intorno al pianeta: davanti quando scende, dietro quando sale
    let a = t * 0.18;
    let (mx, my) = (cx + a.cos() * 300.0, 150.0 + a.sin() * 22.0);
    if a.sin() > 0.0 || !inside(mx, my) {
        px.disc(mx, my, 5, [170.0, 165.0, 160.0], (-0.6, -0.6));
    }
}

fn draw_blaster(px: &Px, stars: &[Star], ships: &[Ship], t: f32, acc: Rgb) {
    px.stars(stars, t, |_, _| false);
    // prima le navi lontane, poi le vicine
    for s in ships.iter().filter(|s| s.far).chain(ships.iter().filter(|s| !s.far)) {
        draw_ship(px, s, t, acc);
    }
}

/// Incrociatore a cuneo visto di tre quarti dall'alto, con la punta a sinistra: di fianco è un
/// triangolo lungo il 90% della nave che si estende in profondità (punta vicina e punta lontana
/// distinte), poi il ponte, il fianco, la poppa con il motore largo quanto lei, finestre verdi ai
/// lati e sopra, una luce rossa sulla punta.
fn draw_ship(px: &Px, s: &Ship, t: f32, acc: Rgb) {
    let (x, y, len, h) = (s.x.round(), s.y.round(), s.len.floor(), s.h.floor());
    let k = if s.far { 0.55 } else { 1.0 };
    let depth = h * if s.far { 0.9 } else { 1.1 };
    let d = vec2((depth * 0.7).round(), -(depth * 0.55).round());
    let bl = (len * 0.9).round();
    let tone = |c: Rgb| color(c, k, 1.0);
    let tip = vec2(x, y + (h * 0.55).round());
    let (a, b, c, e) = (vec2(x + bl, y), vec2(x + len, y), vec2(x + len, y + h), vec2(x + bl, y + h));
    px.poly(&[tip, a, a + d, tip + d], tone([32.0, 47.0, 35.0]));
    px.poly(&[a, b, b + d, a + d], tone([38.0, 56.0, 41.0]));
    px.poly(&[tip, a, b, c, e], tone([22.0, 32.0, 24.0]));
    px.poly(&[b, b + d, c + d, c], tone([14.0, 20.0, 15.0]));
    // spigolo verde vicino, dalla punta alla poppa; quello lontano più tenue
    for (off, alpha) in [(Vec2::ZERO, 0.45), (d, 0.18)] {
        let col = color(acc, 1.0, alpha * k);
        px.line(tip + off, a + off, 1.0, col);
        px.line(a + off, b + off, 1.0, col);
    }
    // finestre verdi sul fianco (anche nel triangolo di prua) e sopra, sulle facce alte
    let win = color(mix(acc, WHITE_RGB, 0.3), 1.0, 0.75 * k);
    let side_top = |wx: f32| if wx < bl { tip.y + (y - tip.y) * wx / bl } else { y };
    let side_bot = |wx: f32| if wx < bl { tip.y + (y + h - tip.y) * wx / bl } else { y + h };
    for &(wx, fy, side) in &s.win {
        let wx = wx.floor();
        let (top, bot) = (side_top(wx), side_bot(wx));
        if side && bot - top >= 3.0 {
            px.rect(x + wx, (top + (bot - top) * (0.3 + 0.4 * fy)).round(), 1.0, 1.0, win);
        } else if !side && d.x >= 2.0 && wx > 2.0 {
            let u = 0.25 + 0.5 * (fy * 7.3).fract();
            px.rect((x + wx + d.x * u).round(), (top + d.y * u).round(), 1.0, 1.0, win);
        }
    }
    // motore largo quanto la poppa, sempre acceso con una pulsazione leggera, e la scia
    let pulse = 0.9 + 0.1 * (t * 2.5 + s.ph).sin();
    let stern = |o: f32| [b + vec2(o, 1.0), b + d + vec2(o, 1.0), c + d + vec2(o, -1.0), c + vec2(o, -1.0)];
    for j in (1..=8).rev() {
        px.poly(&stern(j as f32), color(acc, 1.0, 0.32 * k * pulse * (1.0 - j as f32 / 9.0)));
    }
    px.poly(&stern(0.0), color(mix(acc, WHITE_RGB, 0.5), 1.0, 0.85 * k * pulse));
    if (t + s.ph) % 1.6 < 0.15 {
        px.rect(tip.x, tip.y - 1.0, 1.0, 1.0, Color::new(1.0, 80.0 / 255.0, 70.0 / 255.0, 0.9));
    }
}

fn draw_rush(px: &Px, streaks: &[(f32, f32, f32, f32)], t: f32, acc: Rgb) {
    let c0 = vec2(px.wa / 2.0, H / 2.0);
    for &(a, p, speed, w) in streaks {
        let u = (p + t * speed * 0.18) % 1.0;
        let (dist, len) = (10.0 + u * u * 300.0, 2.0 + u * u * 70.0);
        let dir = vec2(a.cos(), a.sin() * 0.62);
        let c = color(mix(acc, WHITE_RGB, w * 0.5 * u), 1.0, u * 0.5);
        px.line(c0 + dir * dist, c0 + dir * (dist - len).max(0.0), if u > 0.75 { 2.0 } else { 1.0 }, c);
    }
}

fn draw_guardian(px: &Px, ripples: &[(f32, f32, f32)], t: f32, acc: Rgb) {
    const SIZE: f32 = 11.0;
    let hw = 3f32.sqrt() * SIZE;
    let r0 = (t * 70.0) % (px.wa + 400.0) - 200.0;
    let mut lines = HexLines::new((SIZE - 0.5) * px.u, px.u);
    let mut row = -1;
    while row as f32 * 1.5 * SIZE < H + SIZE {
        let mut col = -1;
        while col as f32 * hw < px.wa + hw {
            let x = col as f32 * hw + if row & 1 == 1 { hw / 2.0 } else { 0.0 };
            let y = row as f32 * 1.5 * SIZE;
            let mut b = 0.15 + 0.45 * (-((x - r0) / 26.0).powi(2)).exp();
            for &(ex, ey, et) in ripples {
                let (rr, d) = ((t - et) * 190.0, (x - ex).hypot(y - ey));
                b += 0.85 * (-((d - rr) / 13.0).powi(2)).exp() * (1.0 - (t - et) / RIPPLE_LIFE);
            }
            let level = (b * 5.0).floor().min(4.0);
            let (cx, cy, r) = (x * px.u, y * px.u, (SIZE - 0.5) * px.u);
            if level >= 2.0 {
                draw_poly(cx, cy, 6, r, 30.0, color(acc, 1.0, (level - 1.0) * 0.07));
            }
            lines.push(cx, cy, color(acc, 1.0, 0.16 + level * 0.2));
            col += 1;
        }
        row += 1;
    }
    lines.flush();
}

fn draw_omega(px: &Px, stars: &[Star], t: f32, acc: Rgb, since_morph: f32, random: bool) {
    px.stars(stars, t, |_, _| false);
    let morph = (0.0..MORPH_GLITCH).contains(&since_morph);
    // nel cambio di forma il disturbo sfarfalla e a metà si spegne
    let on = if !morph {
        1.0
    } else if (since_morph - MORPH_GLITCH / 2.0).abs() < 0.05 {
        0.0
    } else if (t * 20.0) as i32 % 2 == 1 {
        0.25
    } else {
        0.8
    };
    let frame = (t * 60.0) as u32;
    let n = (1100.0 * px.wa / 426.0) as u32;
    let snow = [235.0, 230.0, 245.0];
    for k in 0..n {
        let seed = frame.wrapping_mul(9_973).wrapping_add(k * 4);
        let (x, y) = ((hash01(seed) * px.wa).floor(), (hash01(seed + 1) * H).floor());
        let c = if hash01(seed + 2) < 0.7 { acc } else { snow };
        px.rect(x, y, 1.0, 1.0, color(c, 1.0, (0.06 + 0.2 * on) * hash01(seed + 3)));
    }
    // guasto: strisce spostate e pixel sporchi, più forte nel cambio di forma
    if morph || random {
        let seed = frame.wrapping_mul(7_919) ^ 0xA5A5;
        for k in 0..if morph { 7 } else { 3 } {
            let s = seed.wrapping_add(k * 5);
            let (y, h, dx) = ((hash01(s) * H).floor(), 2.0 + (hash01(s + 1) * 10.0).floor(), ((hash01(s + 2) - 0.5) * 30.0).floor());
            px.rect(dx, y, px.wa, h, color(acc, 1.0, 0.1));
            px.rect(dx, y, px.wa, 1.0, color(mix(acc, WHITE_RGB, 0.5), 1.0, 0.35));
        }
        for k in 0..if morph { 10 } else { 5 } {
            let s = seed.wrapping_add(1000 + k * 5);
            let c = if hash01(s) < 0.5 { acc } else { WHITE_RGB };
            let (x, y) = ((hash01(s + 1) * px.wa).floor(), (hash01(s + 2) * H).floor());
            let (w, h) = (4.0 + (hash01(s + 3) * 24.0).floor(), 1.0 + (hash01(s + 4) * 2.0).floor());
            px.rect(x, y, w, h, color(c, 1.0, 0.25 + hash01(s + 5) * 0.35));
        }
    }
}

/// PADD 77: le scene spaziali di PADD ridisegnate in stile Neon Noir. Stesso stato, stesse
/// animazioni e reazioni delle funzioni di PADD qui sopra; cambiano i colori (tavolozza 77) e
/// qualche dettaglio: il cielo indaco, le stelle ciano e magenta, la cupola di vetro della colonia.
/// Tutto a rettangoli, linee e poligoni, come in PADD, per il porting sul MiSTer. Gli oggetti nel
/// colore del pilota restano più scuri delle cifre dei punteggi, che hanno lo stesso colore.
#[cfg(feature = "padd77")]
mod n77 {
    use super::*;

    // tavolozza 77 (local/padd77-work/strumenti/palette_77.py)
    const NOTTE: Rgb = [4.0, 5.0, 14.0];
    const ZENIT: Rgb = [10.0, 11.0, 32.0];
    const CIELO_MEDIO: Rgb = [21.0, 20.0, 58.0];
    const GRAFITE: Rgb = [14.0, 18.0, 38.0];
    const ACCIAIO_SCURO: Rgb = [29.0, 37.0, 66.0];
    const CROMO_MEDIO: Rgb = [52.0, 65.0, 102.0];
    const CROMO_CHIARO: Rgb = [144.0, 164.0, 200.0];
    const BIANCO_NEON: Rgb = [248.0, 250.0, 255.0];
    const GIALLO_CORE: Rgb = [255.0, 246.0, 154.0];
    const CIANO_NEON: Rgb = [24.0, 240.0, 255.0];
    const CIANO_CORE: Rgb = [182.0, 255.0, 255.0];
    const MAGENTA_NEON: Rgb = [255.0, 42.0, 133.0];
    const MAGENTA_CORE: Rgb = [255.0, 176.0, 220.0];
    const MAGENTA_SCURO: Rgb = [166.0, 20.0, 90.0];
    const MAGENTA_PROF: Rgb = [74.0, 10.0, 46.0];
    const ARANCIO: Rgb = [255.0, 90.0, 36.0];

    /// Cielo, scena e cupola.
    pub(super) fn draw(px: &Px, scene: &Scene, sky: &Texture2D, t: f32, acc: Rgb) {
        draw_texture_ex(
            sky,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(W_MAX * px.u, H * px.u)), ..Default::default() },
        );
        match scene {
            Scene::Arcade { layers } => draw_arcade(px, layers, t, acc),
            Scene::Twist { stars, parts } => draw_twist(px, stars, parts, t, acc),
            Scene::Hammer { stars, glow, rocks } => draw_hammer(px, stars, glow, rocks, t, acc),
            Scene::Titan { stars: st, texture, .. } => draw_titan(px, st, texture, t),
            Scene::Blaster { stars: st, ships } => {
                stars(px, st, t, |_, _| false);
                for s in ships.iter().filter(|s| s.far).chain(ships.iter().filter(|s| !s.far)) {
                    draw_ship(px, s, t, acc);
                }
            }
            Scene::Rush { streaks } => draw_rush(px, streaks, t, acc),
            Scene::Guardian { ripples } => draw_guardian(px, ripples, t, acc),
            Scene::Omega { stars, glitch_at, glitch_len, morph_at } => {
                let random = t >= *glitch_at && t < *glitch_at + *glitch_len;
                draw_omega(px, stars, t, acc, t - *morph_at, random);
            }
        }
        draw_dome(px, t);
    }

    /// Cielo: indaco in alto che sfuma a retino nel nero della notte, con un velo magenta appena
    /// sopra le tribune (le luci della colonia sotto la cupola). Largo `W_MAX`, fatto una volta.
    pub(super) fn sky() -> Texture2D {
        let mut image = Image::gen_image_color(W_MAX as u16, H as u16, BLANK);
        for y in 0..H as i32 {
            for x in 0..W_MAX as i32 {
                let yf = y as f32;
                let up = (1.0 - yf / 150.0).clamp(0.0, 1.0);
                let low = ((yf - 190.0) / 50.0).clamp(0.0, 1.0);
                let d = bayer(x, y);
                let c = if up * 3.0 + d > 2.0 {
                    ZENIT
                } else if up * 3.0 + d > 1.0 {
                    mix(NOTTE, ZENIT, 0.5)
                } else if low * 2.0 + d > 1.75 {
                    MAGENTA_PROF
                } else {
                    NOTTE
                };
                image.set_pixel(x as u32, y as u32, color(c, 1.0, 1.0));
            }
        }
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest);
        texture
    }

    /// Colore di una stella della notte 77 per il suo numero: quasi tutte bianco neon, una su cinque
    /// ciano e una magenta.
    fn star_color(i: usize) -> Rgb {
        match i % 5 {
            0 => CIANO_CORE,
            1 => MAGENTA_CORE,
            _ => BIANCO_NEON,
        }
    }

    /// Stelle della notte 77, tolte quelle dove `skip` dice di sì; le grandi con una piccola croce.
    fn stars(px: &Px, stars: &[Star], t: f32, skip: impl Fn(f32, f32) -> bool) {
        for (i, s) in stars.iter().enumerate().filter(|(_, s)| s.x < px.wa && !skip(s.x, s.y)) {
            let a = s.b * (0.75 + 0.25 * (t * 1.3 + s.tw).sin());
            let c = star_color(i);
            let (x, y) = (s.x.floor(), s.y.floor());
            px.rect(x, y, 1.0, 1.0, color(c, 1.0, a));
            if s.big {
                for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    px.rect(x + dx, y + dy, 1.0, 1.0, color(c, 1.0, a * 0.45));
                }
            }
        }
    }

    /// Un punto della nervatura `k` della cupola (0-3: due a sinistra, due a destra) a `u` (0 in basso,
    /// 1 in alto): archi che salgono dai lati verso la cima della cupola, fuori dallo schermo.
    fn rib(px: &Px, k: usize, u: f32) -> Vec2 {
        let (x0, x1, bend) = match k {
            0 => (-6.0, 40.0, -14.0),
            1 => (-30.0, 92.0, -30.0),
            2 => (px.wa + 6.0, px.wa - 40.0, 14.0),
            _ => (px.wa + 30.0, px.wa - 92.0, 30.0),
        };
        let x = x0 + (x1 - x0) * u * u + bend * u * (1.0 - u) * 2.0;
        vec2(x, H + 6.0 - u * (H + 26.0))
    }

    /// La cupola di vetro della colonia: quattro nervature scure ai lati, con luci ciano che salgono
    /// e un attimo di riflesso magenta che corre lungo il vetro.
    fn draw_dome(px: &Px, t: f32) {
        const N: usize = 14;
        for k in 0..4 {
            let pts: Vec<Vec2> = (0..=N).map(|i| rib(px, k, i as f32 / N as f32)).collect();
            for w in pts.windows(2) {
                px.line(w[0], w[1], 2.0, color(GRAFITE, 1.0, 0.95));
                px.line(w[0], w[1], 1.0, color(CROMO_MEDIO, 1.0, 0.7));
            }
            // luci di posizione che salgono lungo la nervatura
            for j in 0..3 {
                let u = (t * 0.07 + j as f32 / 3.0 + k as f32 * 0.17).fract();
                let p = rib(px, k, u);
                let blink = if ((t * 2.0 + k as f32) as i32 + j) % 4 == 0 { 1.0 } else { 0.55 };
                px.rect(p.x.round(), p.y.round(), 2.0, 1.0, color(CIANO_NEON, 1.0, 0.9 * blink));
            }
            // riflesso: un tratto magenta che percorre la nervatura ogni tanto
            let sweep = (t * 0.25 + k as f32 * 0.31).fract() * 3.0;
            if sweep < 1.0 {
                let (a, b) = (rib(px, k, sweep), rib(px, k, (sweep + 0.06).min(1.0)));
                px.line(a, b, 1.0, color(MAGENTA_NEON, 1.0, 0.8));
            }
        }
    }

    /// ARCADE: gli stessi tre strati di stelle di PADD, bianche, ciano e magenta, quelle colorate nel
    /// colore del pilota; lo strato vicino lascia una scia orizzontale, come le luci di una pista,
    /// e una stella su sette una scia lunga.
    fn draw_arcade(px: &Px, layers: &[Layer], t: f32, acc: Rgb) {
        for (li, (speed, b, size, stars)) in layers.iter().enumerate() {
            for (i, &(x, y, tint)) in stars.iter().enumerate() {
                let x = (x - t * speed).rem_euclid(W_MAX);
                if x >= px.wa {
                    continue;
                }
                let (x, y) = (x.floor(), y.floor());
                let (c, a) = if tint { (acc, b * 0.8) } else { (star_color(i + li), *b) };
                // scia verso destra (le stelle corrono a sinistra), a pezzi di tre pixel che si spengono
                let tail = match li {
                    2 if i % 7 == 0 => 8,
                    2 => 3,
                    1 => 1,
                    _ => 0,
                };
                let tc = if i % 2 == 0 { CIANO_NEON } else { MAGENTA_NEON };
                for j in 0..tail {
                    let f = 1.0 - j as f32 / tail as f32;
                    px.rect(x + size + j as f32 * 3.0, y, 3.0, 1.0, color(tc, 1.0, a * 0.45 * f));
                }
                px.rect(x, y, *size, *size, color(c, 1.0, a));
            }
        }
    }

    /// TWIST: la stessa galassia a spirale di PADD, come un ologramma: nucleo magenta, bracci nel
    /// colore del pilota che sfumano in ciano verso fuori, una riga su quattro spenta e una riga di
    /// scansione chiara che scende piano; ogni tanto una riga scivola di due pixel.
    fn draw_twist(px: &Px, st: &[Star], parts: &[(f32, f32, f32)], t: f32, acc: Rgb) {
        stars(px, st, t, |_, _| false);
        let (cx, cy) = (px.wa * 0.7, H * 0.34);
        let core = mix(MAGENTA_NEON, MAGENTA_CORE, 0.5);
        for i in 0..6 {
            let r = 26.0 * (1.0 - i as f32 / 6.0);
            draw_circle(cx * px.u, cy * px.u, r * px.u, color(core, 1.0, 0.1));
        }
        let scan = (t * 18.0) % (H + 60.0) - 30.0;
        let frame = (t * 60.0) as u32;
        let (ct, st_) = ((-0.35f32).cos(), (-0.35f32).sin());
        for &(r, th0, b) in parts {
            let th = th0 + t * 0.35 / (1.0 + r / 20.0);
            let (x0, y0) = (th.cos() * r, th.sin() * r * 0.45);
            let y = (cy + x0 * st_ + y0 * ct).floor();
            if (y as i32).rem_euclid(4) == 0 {
                continue;
            }
            let mut x = (cx + x0 * ct - y0 * st_).floor();
            if hash01((frame / 6).wrapping_mul(131) ^ y as u32) < 0.02 {
                x += 2.0;
            }
            let c = if r < 26.0 {
                mix(MAGENTA_CORE, acc, r / 26.0)
            } else {
                mix(acc, CIANO_NEON, ((r - 60.0) / 50.0).clamp(0.0, 1.0))
            };
            let mut a = ((1.0 - r / 125.0) * 1.05 * b + 0.16).min(1.0);
            let c = if (y - scan).abs() < 2.0 {
                a = (a * 2.2).min(1.0);
                mix(c, CIANO_CORE, 0.6)
            } else {
                c
            };
            px.rect(x, y, 1.0, 1.0, color(c, 1.0, a));
            // ammassi di stelle nuove lungo i bracci: due pixel accesi
            if b > 0.975 && r > 20.0 {
                let k = if r < 60.0 { MAGENTA_CORE } else { CIANO_CORE };
                px.rect(x, y, 2.0, 1.0, color(k, 1.0, 0.9));
            }
        }
    }

    /// HAMMER: gli stessi asteroidi alla deriva di PADD nel bagliore della stella, che qui vira al
    /// magenta; le rocce hanno l'ombra in cromo scuro e il bordo nel colore del pilota (scuro come in
    /// PADD, sotto le cifre dei punteggi), e le più grandi un faro di miniera che lampeggia (ciano o
    /// arancio).
    fn draw_hammer(px: &Px, st: &[Star], glow: &Texture2D, rocks: &[Rock], t: f32, acc: Rgb) {
        draw_texture_ex(
            glow,
            (px.wa - W_MAX) * px.u,
            0.0,
            color(mix(acc, MAGENTA_SCURO, 0.4), 1.0, 1.0),
            DrawTextureParams { dest_size: Some(vec2(W_MAX * px.u, H * px.u)), ..Default::default() },
        );
        stars(px, st, t, |_, _| false);
        for r in rocks {
            px.poly(&r.points(1.0, 0.0, 0.0), color(mix(acc, MAGENTA_NEON, 0.3), 0.6, 1.0));
            let s = r.shade / 14.0;
            px.poly(&r.points(0.82, -r.r * 0.2, r.r * 0.08), color(mix(GRAFITE, ACCIAIO_SCURO, s), 1.0, 1.0));
            if r.r > 6.0 && (t * 1.4 + r.shade).rem_euclid(1.2) < 0.3 {
                let c = if r.shade > 7.0 { ARANCIO } else { CIANO_NEON };
                px.rect((r.x - r.r * 0.35).round(), (r.y - r.r * 0.1).round(), 1.0, 1.0, color(c, 1.0, 0.95));
            }
        }
    }

    /// Bande del pianeta del TITAN come in PADD, nel colore del pilota con le bande scure verso il
    /// magenta; l'ombra non è nera ma indaco, e sul lato in ombra si accendono le luci delle città.
    pub(super) fn titan_paint(image: &mut Image, cells: &[Cell], t: f32, acc: Rgb) {
        let dark = mix(acc, MAGENTA_PROF, 0.6);
        let mid = mix(acc, MAGENTA_SCURO, 0.45);
        let wave = titan_wave(t);
        for c in cells {
            let lon = c.lon + t * 0.02;
            let base = [dark, mid, acc][usize::from(c.band(wave))];
            let q = (c.q * 1.4).min(1.0);
            let mut p = mix(CIELO_MEDIO, base, q);
            // luci delle città nella notte: girano con il pianeta
            if c.light < 0.12 {
                let cell = ((c.lat * 90.0) as i32 as u32).wrapping_mul(7_919) ^ ((lon * 90.0) as i32 as u32).wrapping_mul(131);
                let h = hash01(cell);
                if h < 0.02 {
                    p = if h < 0.008 { GIALLO_CORE } else { CIANO_NEON };
                }
            }
            image.bytes[c.i..c.i + 4].copy_from_slice(&[p[0] as u8, p[1] as u8, p[2] as u8, 255]);
        }
    }

    /// TITAN: lo stesso pianeta di PADD con un orizzonte al neon (una riga ciano sul bordo e una
    /// magenta appena sopra) e la luna in cromo.
    fn draw_titan(px: &Px, st: &[Star], texture: &Texture2D, t: f32) {
        let (cx, cy, r) = titan_planet(px.wa);
        let inside = |x: f32, y: f32| ((x - cx) / r).powi(2) + ((y - cy) / r).powi(2) < 1.0;
        draw_texture_ex(
            texture,
            0.0,
            TITAN_TOP as f32 * px.u,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(W_MAX * px.u, (H - TITAN_TOP as f32) * px.u)),
                ..Default::default()
            },
        );
        stars(px, st, t, inside);
        for x in 0..px.wa.ceil() as i32 {
            let dx = x as f32 + 0.5 - cx;
            if dx.abs() < r {
                let y = (cy - (r * r - dx * dx).sqrt()).floor();
                px.rect(x as f32, y, 1.0, 1.0, color(CIANO_NEON, 1.0, 0.55));
                px.rect(x as f32, y - 1.0, 1.0, 1.0, color(MAGENTA_NEON, 1.0, 0.3));
            }
        }
        let a = t * 0.18;
        let (mx, my) = (cx + a.cos() * 300.0, 150.0 + a.sin() * 22.0);
        if a.sin() > 0.0 || !inside(mx, my) {
            px.disc(mx, my, 5, CROMO_CHIARO, (-0.6, -0.6));
        }
    }

    /// BLASTER: lo stesso incrociatore di PADD in cromo scuro, con lo spigolo, le finestre e il motore
    /// al neon nel colore del pilota, una fascia magenta lungo il fianco e la luce di prua magenta.
    fn draw_ship(px: &Px, s: &Ship, t: f32, acc: Rgb) {
        let (x, y, len, h) = (s.x.round(), s.y.round(), s.len.floor(), s.h.floor());
        let k = if s.far { 0.55 } else { 1.0 };
        let depth = h * if s.far { 0.9 } else { 1.1 };
        let d = vec2((depth * 0.7).round(), -(depth * 0.55).round());
        let bl = (len * 0.9).round();
        let tone = |c: Rgb| color(c, k, 1.0);
        let tip = vec2(x, y + (h * 0.55).round());
        let (a, b, c, e) = (vec2(x + bl, y), vec2(x + len, y), vec2(x + len, y + h), vec2(x + bl, y + h));
        px.poly(&[tip, a, a + d, tip + d], tone(ACCIAIO_SCURO));
        px.poly(&[a, b, b + d, a + d], tone(CROMO_MEDIO));
        px.poly(&[tip, a, b, c, e], tone(GRAFITE));
        px.poly(&[b, b + d, c + d, c], tone(NOTTE));
        for (off, alpha) in [(Vec2::ZERO, 0.55), (d, 0.22)] {
            let col = color(acc, 1.0, alpha * k);
            px.line(tip + off, a + off, 1.0, col);
            px.line(a + off, b + off, 1.0, col);
        }
        // fascia della livrea lungo il fianco, all'altezza della punta
        px.rect((x + bl * 0.4).round(), tip.y, (len - bl * 0.4 - 1.0).round(), 1.0, color(MAGENTA_NEON, 1.0, 0.45 * k));
        let win = color(mix(acc, WHITE_RGB, 0.3), 1.0, 0.85 * k);
        let side_top = |wx: f32| if wx < bl { tip.y + (y - tip.y) * wx / bl } else { y };
        let side_bot = |wx: f32| if wx < bl { tip.y + (y + h - tip.y) * wx / bl } else { y + h };
        for &(wx, fy, side) in &s.win {
            let wx = wx.floor();
            let (top, bot) = (side_top(wx), side_bot(wx));
            if side && bot - top >= 3.0 {
                px.rect(x + wx, (top + (bot - top) * (0.3 + 0.4 * fy)).round(), 1.0, 1.0, win);
            } else if !side && d.x >= 2.0 && wx > 2.0 {
                let u = 0.25 + 0.5 * (fy * 7.3).fract();
                px.rect((x + wx + d.x * u).round(), (top + d.y * u).round(), 1.0, 1.0, win);
            }
        }
        let pulse = 0.9 + 0.1 * (t * 2.5 + s.ph).sin();
        let stern = |o: f32| [b + vec2(o, 1.0), b + d + vec2(o, 1.0), c + d + vec2(o, -1.0), c + vec2(o, -1.0)];
        for j in (1..=8).rev() {
            px.poly(&stern(j as f32), color(acc, 1.0, 0.32 * k * pulse * (1.0 - j as f32 / 9.0)));
        }
        px.poly(&stern(0.0), color(mix(acc, WHITE_RGB, 0.5), 1.0, 0.85 * k * pulse));
        if (t + s.ph) % 1.6 < 0.15 {
            px.rect(tip.x, tip.y - 1.0, 1.0, 1.0, color(MAGENTA_NEON, 1.0, 0.95));
        }
    }

    /// RUSH: le stesse scie dell'iperspazio di PADD, a turno ciano, magenta e nel colore del pilota,
    /// le vicine con l'anima chiara; al centro il punto di fuga che pulsa.
    fn draw_rush(px: &Px, streaks: &[(f32, f32, f32, f32)], t: f32, acc: Rgb) {
        let c0 = vec2(px.wa / 2.0, H / 2.0);
        for (i, &(a, p, speed, w)) in streaks.iter().enumerate() {
            let u = (p + t * speed * 0.18) % 1.0;
            let (dist, len) = (10.0 + u * u * 300.0, 2.0 + u * u * 70.0);
            let dir = vec2(a.cos(), a.sin() * 0.62);
            let (hue, core) = match i % 3 {
                0 => (CIANO_NEON, CIANO_CORE),
                1 => (MAGENTA_NEON, MAGENTA_CORE),
                _ => (acc, mix(acc, WHITE_RGB, 0.6)),
            };
            let (p0, p1) = (c0 + dir * dist, c0 + dir * (dist - len).max(0.0));
            px.line(p0, p1, if u > 0.75 { 2.0 } else { 1.0 }, color(mix(hue, WHITE_RGB, w * 0.3 * u), 1.0, u * 0.55));
            if u > 0.75 {
                px.line(p0, p1, 1.0, color(core, 1.0, u * 0.5));
            }
        }
        let a = 0.45 + 0.3 * (t * 3.0).sin();
        px.rect(c0.x.floor() - 1.0, c0.y.floor(), 3.0, 1.0, color(CIANO_CORE, 1.0, a));
        px.rect(c0.x.floor(), c0.y.floor() - 1.0, 1.0, 3.0, color(CIANO_CORE, 1.0, a));
    }

    /// GUARDIAN: lo stesso scudo di esagoni di PADD con l'onda lenta e le onde dei colpi; i bordi
    /// nel colore del pilota, le celle accese con un velo ciano, il colmo dell'onda in ciano chiaro
    /// e qualche cella che mostra per un attimo tre punti di dati.
    fn draw_guardian(px: &Px, ripples: &[(f32, f32, f32)], t: f32, acc: Rgb) {
        const SIZE: f32 = 11.0;
        let hw = 3f32.sqrt() * SIZE;
        let r0 = (t * 70.0) % (px.wa + 400.0) - 200.0;
        let tick = (t * 3.0) as u32;
        let mut lines = HexLines::new((SIZE - 0.5) * px.u, px.u);
        // i tre punti di dati vanno sopra i contorni, che si disegnano tutti alla fine
        let mut dots = Vec::new();
        let mut row = -1;
        while row as f32 * 1.5 * SIZE < H + SIZE {
            let mut col = -1;
            while col as f32 * hw < px.wa + hw {
                let x = col as f32 * hw + if row & 1 == 1 { hw / 2.0 } else { 0.0 };
                let y = row as f32 * 1.5 * SIZE;
                let mut b = 0.15 + 0.45 * (-((x - r0) / 26.0).powi(2)).exp();
                for &(ex, ey, et) in ripples {
                    let (rr, d) = ((t - et) * 190.0, (x - ex).hypot(y - ey));
                    b += 0.85 * (-((d - rr) / 13.0).powi(2)).exp() * (1.0 - (t - et) / RIPPLE_LIFE);
                }
                let level = (b * 5.0).floor().min(4.0);
                let (cx, cy, r) = (x * px.u, y * px.u, (SIZE - 0.5) * px.u);
                if level >= 2.0 {
                    draw_poly(cx, cy, 6, r, 30.0, color(mix(acc, CIANO_NEON, 0.35), 1.0, (level - 1.0) * 0.07));
                }
                let edge = if level >= 4.0 { CIANO_CORE } else { acc };
                lines.push(cx, cy, color(edge, 1.0, 0.2 + level * 0.2));
                let cell = ((row + 2) as u32).wrapping_mul(977) ^ ((col + 2) as u32).wrapping_mul(131);
                if hash01(cell ^ tick.wrapping_mul(7_919)) < 0.06 {
                    dots.push((x, y));
                }
                col += 1;
            }
            row += 1;
        }
        lines.flush();
        for (x, y) in dots {
            for k in 0..3 {
                let c = if k == 1 { CIANO_CORE } else { CIANO_NEON };
                px.rect((x - 3.0 + k as f32 * 3.0).round(), y.round(), 1.0, 1.0, color(c, 1.0, 0.8));
            }
        }
    }

    /// OMEGA: la stessa neve di PADD, nel colore della forma con granelli ciano e magenta, e una
    /// banda chiara che scorre piano come in un televisore fuori sintonia; nei guasti le strisce
    /// spostate hanno i bordi sdoppiati in ciano e magenta.
    fn draw_omega(px: &Px, st: &[Star], t: f32, acc: Rgb, since_morph: f32, random: bool) {
        stars(px, st, t, |_, _| false);
        let morph = (0.0..MORPH_GLITCH).contains(&since_morph);
        let on = if !morph {
            1.0
        } else if (since_morph - MORPH_GLITCH / 2.0).abs() < 0.05 {
            0.0
        } else if (t * 20.0) as i32 % 2 == 1 {
            0.25
        } else {
            0.8
        };
        let roll = (t * 14.0) % (H + 20.0) - 10.0;
        px.rect(0.0, roll.floor(), px.wa, 8.0, color(MAGENTA_NEON, 1.0, 0.05 * on));
        let frame = (t * 60.0) as u32;
        let n = (1100.0 * px.wa / 426.0) as u32;
        for k in 0..n {
            let seed = frame.wrapping_mul(9_973).wrapping_add(k * 4);
            let (x, y) = ((hash01(seed) * px.wa).floor(), (hash01(seed + 1) * H).floor());
            let h = hash01(seed + 2);
            let c = if h < 0.5 {
                acc
            } else if h < 0.7 {
                CIANO_NEON
            } else if h < 0.85 {
                MAGENTA_NEON
            } else {
                BIANCO_NEON
            };
            px.rect(x, y, 1.0, 1.0, color(c, 1.0, (0.06 + 0.2 * on) * hash01(seed + 3)));
        }
        if morph || random {
            let seed = frame.wrapping_mul(7_919) ^ 0xA5A5;
            for k in 0..if morph { 7 } else { 3 } {
                let s = seed.wrapping_add(k * 5);
                let (y, h, dx) = ((hash01(s) * H).floor(), 2.0 + (hash01(s + 1) * 10.0).floor(), ((hash01(s + 2) - 0.5) * 30.0).floor());
                px.rect(dx, y, px.wa, h, color(acc, 1.0, 0.1));
                px.rect(dx - 2.0, y, px.wa, 1.0, color(CIANO_NEON, 1.0, 0.4));
                px.rect(dx + 2.0, y + h - 1.0, px.wa, 1.0, color(MAGENTA_NEON, 1.0, 0.4));
            }
            for k in 0..if morph { 10 } else { 5 } {
                let s = seed.wrapping_add(1000 + k * 5);
                let h = hash01(s);
                let c = if h < 0.4 {
                    acc
                } else if h < 0.6 {
                    CIANO_NEON
                } else if h < 0.8 {
                    MAGENTA_NEON
                } else {
                    BIANCO_NEON
                };
                let (x, y) = ((hash01(s + 1) * px.wa).floor(), (hash01(s + 2) * H).floor());
                let (w, h) = (4.0 + (hash01(s + 3) * 24.0).floor(), 1.0 + (hash01(s + 4) * 2.0).floor());
                px.rect(x, y, w, h, color(c, 1.0, 0.25 + hash01(s + 5) * 0.35));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Il generatore degli sfondi resta in [0, 1) e non si ferma su un valore.
    #[test]
    fn the_backdrop_rng_stays_in_range() {
        let mut rng = Rng::new(42);
        let values: Vec<f32> = (0..1000).map(|_| rng.next()).collect();
        assert!(values.iter().all(|v| (0.0..1.0).contains(v)));
        assert!(values.windows(2).any(|w| w[0] != w[1]));
        assert!((0..1000).map(hash01).all(|v| (0.0..1.0).contains(&v)));
    }

    /// Le bande del TITAN senza seni (`Cell::band`) sono quelle calcolate con i seni, a parte i
    /// pixel proprio sul confine fra due bande.
    #[test]
    fn titan_bands_without_sines_match_the_formula() {
        let cells = titan_cells(426.0);
        assert!(cells.len() > 5000);
        for t in [0.0f32, 3.7, 41.0, 300.5] {
            let wave = titan_wave(t);
            let wrong = cells
                .iter()
                .filter(|c| {
                    let lon = c.lon + t * 0.02;
                    let band = (c.lat * 60.0 + 0.9 * (lon * 5.0 + t * 0.15 + c.lat * 8.0).sin()).sin();
                    let want = if band > 0.25 {
                        2
                    } else if band > -0.35 {
                        1
                    } else {
                        0
                    };
                    c.band(wave) != want
                })
                .count();
            assert!(wrong * 1000 < cells.len(), "t={t}: {wrong} pixel diversi su {}", cells.len());
        }
    }

    /// Il retino ordinato copre le sue 16 soglie, tutte dentro (0, 1).
    #[test]
    fn the_bayer_thresholds_are_all_different() {
        let mut t: Vec<f32> = (0..16).map(|i| bayer(i % 4, i / 4)).collect();
        t.sort_by(f32::total_cmp);
        t.dedup();
        assert_eq!(t.len(), 16);
        assert!(t.iter().all(|v| *v > 0.0 && *v < 1.0));
    }
}
