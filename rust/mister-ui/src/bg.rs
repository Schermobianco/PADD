//! Sfondi degli avversari del core MiSTer (opzione dell'OSD "Background", come
//! `rust/game/src/backdrop.rs`): nella scalata di NEXT contro la CPU (anche OMEGA e l'allenamento, non
//! nella sfida tra due) il firmware disegna a ogni frame il cielo dell'avversario in un'immagine di
//! 160x120 pixel a 16 colori, che `mister/rtl/bg_render.v` mostra a pixel doppi sui pixel neri del
//! campo. Ognuno nel colore del suo avversario, scuro e lento:
//! - ARCADE: stelle in tre strati che scorrono a velocità diverse, qualcuna gialla;
//! - TWIST: una galassia a spirale che gira piano, in alto a destra;
//! - HAMMER: asteroidi alla deriva, illuminati di rosso da una stella fuori dallo schermo;
//! - TITAN: un pianeta enorme sul fondo, con le bande di nubi che scorrono e una luna;
//! - BLASTER: una flotta di incrociatori a cuneo, visti di tre quarti dall'alto;
//! - RUSH: scie di luce da un punto lontano;
//! - GUARDIAN: uno scudo di esagoni con un'onda lenta e un'onda da ogni colpo di racchetta;
//! - OMEGA: un disturbo come la neve di un televisore, con guasti di un attimo a caso e uno più forte
//!   quando cambia forma; il colore è quello della forma che ha.
//!
//! Solo grafica, con un generatore casuale suo. L'intensità dell'OSD scala la tavolozza (in quarti,
//! 0 = nessuno sfondo); con l'easter egg tutto rosso. Aritmetica intera: il firmware non ha la virgola
//! mobile.

use crate::regs::{self, Regs, field};
use crate::{Port, map};

const W: i32 = 160;
const H: i32 = 120;
const WORDS: usize = 2400;

/// Tavolozza: 1-3 stelle dalla più scura, 4-10 l'accento dal più scuro al pieno, 11 l'accento chiaro,
/// 12-15 colori del tema.
const STAR: [u8; 3] = [1, 2, 3];
const ACC: u8 = 4;
const ACC_LIGHT: u8 = 11;
const T0: u8 = 12;
/// Colori dei personaggi nell'ordine di `PaddleKind`, poi OMEGA (come `accent` di portraits.json).
const ACCENTS: [u32; 8] = [0xFFD21E, 0xE67828, 0xE62828, 0x9646C8, 0x46BE46, 0x3CC8DC, 0x5A96FF, 0xE040FF];
/// Con l'easter egg: un rosso appena diverso da quello dello scambio di pong_top, che non lo tocca.
const EGG_RED: u32 = 0xE62829;
const OMEGA: u8 = 7;
/// GAME OVER: frame in cui la mezzeria si spegne (rust/game/src/attract.rs, NET_OFF; over_off di pong_top)
const OVER_NET: i32 = 48;

include!("sin.rs");

fn sin(a: i32) -> i32 {
    i32::from(SIN[(a & 255) as usize])
}

fn cos(a: i32) -> i32 {
    sin(a + 64)
}

/// Numero a caso da un intero, senza stato.
fn hash(n: u32) -> u32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x.wrapping_mul(0x846C_A68B) ^ (x >> 16)
}

/// Radice quadrata intera (per difetto).
fn isqrt(n: i32) -> i32 {
    if n <= 0 {
        return 0;
    }
    let (mut x, mut bit) = (0i32, 1i32 << 30);
    let mut n = n;
    while bit > n {
        bit >>= 2;
    }
    while bit != 0 {
        if n >= x + bit {
            n -= x + bit;
            x = (x >> 1) + bit;
        } else {
            x >>= 1;
        }
        bit >>= 2;
    }
    x
}

/// Canali di `c` per `n / d`.
fn scale(c: u32, n: u32, d: u32) -> u32 {
    let ch = |s: u32| ((c >> s) & 255) * n / d;
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// `a` verso `b` per `n / d`.
fn mix(a: u32, b: u32, n: u32, d: u32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = ((a >> s) & 255, (b >> s) & 255);
        (x * (d - n) + y * n) / d
    };
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// Generatore casuale degli sfondi (xorshift), separato da quello della partita.
struct Rng(u32);

/// Seme del generatore per il tema `th`.
const fn seed(th: u8) -> u32 {
    0x2545_F491 ^ (th as u32).wrapping_mul(0x9E37_79B9)
}

impl Rng {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    fn below(&mut self, n: u32) -> i32 {
        (self.next() % n) as i32
    }
}

/// Un oggetto che si muove: roccia, nave. Posizioni e velocità in 256esimi di pixel.
#[derive(Clone, Copy)]
struct Obj {
    x: i32,
    y: i32,
    vx: i32,
    vy: i32,
    a: i32,
    va: i32,
    r: i32,
    h: i32,
    id: u32,
    far: bool,
}

const OBJ0: Obj = Obj { x: 0, y: 0, vx: 0, vy: 0, a: 0, va: 0, r: 0, h: 0, id: 0, far: false };
const ROCKS: usize = 10;
const SHIPS: usize = 5;
const PARTS: i32 = 300;
const STREAKS: usize = 70;

/// Lo sfondo: l'immagine del frame, il tema, il tempo e lo stato degli oggetti.
pub struct Bg {
    fb: [u32; WORDS],
    theme: u8,
    on: bool,
    t: i32,
    rng: Rng,
    objs: [Obj; 12],
    /// colpi di racchetta visti (GUARDIAN) e onde: x, y, frame di partenza
    hits: u32,
    ripples: [[i32; 3]; 4],
    /// OMEGA: frame di inizio e durata del prossimo guasto a caso
    glitch: [i32; 2],
}

impl Default for Bg {
    fn default() -> Self {
        Self::new()
    }
}

impl Bg {
    pub const fn new() -> Self {
        Self {
            fb: [0; WORDS],
            theme: 255,
            on: false,
            t: 0,
            rng: Rng(0x2545_F491),
            objs: [OBJ0; 12],
            hits: 0,
            ripples: [[0, 0, -1000]; 4],
            glitch: [120, 10],
        }
    }

    /// Il frame dello sfondo, subito dopo la fotografia dello stato: tema, immagine (disegnata qui e
    /// copiata tutta insieme nell'unico banco di bg_render), tavolozza, acceso o spento.
    #[inline(never)]
    pub fn frame(&mut self, r: &Regs, p: &mut dyn Port) {
        // nel JUKEBOX lo sfondo del brano c'è sempre, a tre quarti (come sul PC)
        let jukebox = field(r.w[45], 8, 1) != 0;
        let level = if jukebox { 3 } else { field(r.w[46], 13, 3).min(4) };
        // con GAME OVER (non YOU WIN, CPU WINS o PERFECT, uis[28] bit 15 e 16) si spegne insieme alla
        // mezzeria, nei primi OVER_NET frame, come sul PC: scritte e racchette si tolgono con
        // riquadri neri, che sullo sfondo si vedrebbero
        let closes = r.mode == regs::M_GAME_OVER && field(r.w[28], 15, 2) == 0;
        let left = if closes { (OVER_NET - r.frame).max(0) as u32 } else { OVER_NET as u32 };
        let Some(th) = theme_of(r).filter(|_| level > 0 && left > 0) else {
            if self.on {
                p.write(map::BG_CTRL, 0);
                self.on = false;
            }
            self.theme = 255;
            return;
        };
        if th != self.theme {
            self.start(th);
        }
        self.t += 1;
        let acc = if r.egg {
            EGG_RED
        } else if th == OMEGA {
            // la forma: in partita quella che ha, nel JUKEBOX quella della sezione che suona
            let form = if jukebox {
                crate::jukebox::LADDER[field(r.w[45], 27, 3).min(6) as usize]
            } else {
                field(r.w[45], 12, 3) as usize
            };
            ACCENTS[if form < 7 { form } else { 7 }]
        } else {
            ACCENTS[th as usize]
        };
        self.fb.fill(0);
        match th {
            0 => self.arcade(),
            1 => self.titan(),
            2 => self.hammer(),
            3 => self.twist(),
            4 => self.blaster(),
            5 => self.rush(),
            6 => self.guardian(r),
            _ => self.omega(r),
        }
        p.write_block(map::BG_PAL, &palette(th, acc, level * left, 4 * OVER_NET as u32));
        p.write_block(map::BG_IMG, &self.fb);
        p.write(map::BG_CTRL, 1);
        self.on = true;
    }

    /// Un tema nuovo: oggetti e particelle da capo.
    #[inline(never)]
    fn start(&mut self, th: u8) {
        self.theme = th;
        self.t = 0;
        self.rng = Rng(seed(th));
        self.ripples = [[0, 0, -1000]; 4];
        match th {
            2 => {
                for i in 0..ROCKS {
                    let x = self.rng.below(W as u32);
                    self.objs[i] = self.rock(x, i as u32);
                }
            }
            4 => {
                for i in 0..SHIPS {
                    self.objs[i] = self.ship(i < 3, i as u32);
                    self.objs[i].x = self.rng.below((W + 60) as u32) * 256 - 30 * 256;
                }
            }
            _ => {}
        }
    }

    // ---------------------------------------------------------------- disegno

    #[inline(never)]
    fn px(&mut self, x: i32, y: i32, c: u8) {
        if x < 0 || y < 0 || x >= W || y >= H {
            return;
        }
        let i = (y * 20 + (x >> 3)) as usize;
        let s = ((x & 7) * 4) as u32;
        self.fb[i] = (self.fb[i] & !(15 << s)) | (u32::from(c) << s);
    }

    #[inline(never)]
    fn hline(&mut self, x0: i32, x1: i32, y: i32, c: u8) {
        if !(0..H).contains(&y) {
            return;
        }
        for x in x0.max(0)..x1.min(W) {
            self.px(x, y, c);
        }
    }

    #[inline(never)]
    fn line(&mut self, (mut x0, mut y0): (i32, i32), (x1, y1): (i32, i32), c: u8) {
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
        let mut err = dx + dy;
        for _ in 0..512 {
            self.px(x0, y0, c);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    /// Triangolo pieno, riga per riga (vertici ordinati dall'alto).
    #[inline(never)]
    fn tri(&mut self, a: (i32, i32), b: (i32, i32), c: (i32, i32), col: u8) {
        let (mut p0, mut p1, mut p2) = (a, b, c);
        if p0.1 > p1.1 {
            core::mem::swap(&mut p0, &mut p1);
        }
        if p1.1 > p2.1 {
            core::mem::swap(&mut p1, &mut p2);
        }
        if p0.1 > p1.1 {
            core::mem::swap(&mut p0, &mut p1);
        }
        let at = |p: (i32, i32), q: (i32, i32), y: i32| {
            if q.1 == p.1 { p.0 } else { p.0 + (q.0 - p.0) * (y - p.1) / (q.1 - p.1) }
        };
        for y in p0.1.max(0)..=p2.1.min(H - 1) {
            let xa = at(p0, p2, y);
            let xb = if y < p1.1 { at(p0, p1, y) } else { at(p1, p2, y) };
            self.hline(xa.min(xb), xa.max(xb) + 1, y, col);
        }
    }

    /// Poligono convesso, a ventaglio dal primo vertice.
    #[inline(never)]
    fn poly(&mut self, p: &[(i32, i32)], c: u8) {
        for k in 1..p.len().saturating_sub(1) {
            self.tri(p[0], p[k], p[k + 1], c);
        }
    }

    #[inline(never)]
    fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u8) {
        for dy in -r..=r {
            let w = isqrt(r * r - dy * dy);
            self.hline(cx - w, cx + w + 1, cy + dy, c);
        }
    }

    /// Stelle fisse che scintillano (dal numero, senza stato), tranne dentro il cerchio `hole` (centro e
    /// raggio, il pianeta del TITAN).
    #[inline(never)]
    fn stars(&mut self, n: u32, hole: Option<(i32, i32, i32)>) {
        for i in 0..n {
            let h = hash(i * 3 + 1);
            let (x, y) = ((h % W as u32) as i32, ((h >> 8) % H as u32) as i32);
            if hole.is_some_and(|(cx, cy, r)| (x - cx) * (x - cx) + (y - cy) * (y - cy) < r * r) {
                continue;
            }
            let tier = ((h >> 16) % 3) as usize;
            let twinkle = ((self.t + (h >> 20) as i32) >> 5) % 6 == 0;
            self.px(x, y, STAR[if twinkle { tier.saturating_sub(1) } else { tier }]);
        }
    }

    // ---------------------------------------------------------------- temi

    /// ARCADE: tre strati di stelle che scorrono verso sinistra a velocità diverse, qualcuna gialla.
    fn arcade(&mut self) {
        for i in 0..84u32 {
            let h = hash(i * 7 + 11);
            let layer = (i % 3) as usize;
            let speed = [9, 23, 51][layer];
            let x0 = ((h % W as u32) as i32) * 256;
            let x = (x0 - self.t * speed).rem_euclid(W * 256) >> 8;
            let y = ((h >> 8) % H as u32) as i32;
            let c = if (h >> 24) < 46 { ACC + 2 + layer as u8 } else { STAR[layer] };
            self.px(x, y, c);
        }
    }

    /// TWIST: una galassia a due bracci che gira piano (più in fretta al centro), inclinata, con il
    /// nucleo chiaro.
    fn twist(&mut self) {
        self.stars(45, None);
        let (cx, cy) = (112, 41);
        self.disc(cx, cy, 7, ACC);
        self.disc(cx, cy, 5, ACC + 2);
        self.disc(cx, cy, 2, ACC_LIGHT);
        // le particelle (raggio, angolo, luce) rifatte a ogni frame dallo stesso seme: niente stato
        let mut g = Rng(seed(3));
        for i in 0..PARTS {
            let r = 2 + 52 * isqrt(g.below(10_000)) / 100;
            let arm = if i % 2 == 0 { 0 } else { 128 };
            let th0 = (arm + r * 4 + g.below(8 + r as u32 / 2) - (4 + r / 4)) & 255;
            let b = 100 + g.below(156);
            let a = th0 + ((self.t * (608 / (10 + r))) >> 8);
            let (x0, y0) = ((cos(a) * r) >> 7, ((sin(a) * r) >> 7) * 45 / 100);
            // inclinazione di -0,35 radianti: coseno 240, seno -88 in 256esimi
            let (x, y) = (cx + ((x0 * 240 + y0 * 88) >> 8), cy + ((y0 * 240 - x0 * 88) >> 8));
            let c = if r < 7 { ACC_LIGHT } else { ACC + ((6 - r * 6 / 56) * b / 255).clamp(0, 6) as u8 };
            self.px(x, y, c);
        }
    }

    fn rock(&mut self, x: i32, id: u32) -> Obj {
        let r = 2 + (self.rng.below(8) * self.rng.below(8)) / 7;
        Obj {
            x: x * 256,
            y: (self.rng.below((H * 11 / 10) as u32) - H / 10) * 256,
            vx: -(3 + self.rng.below(7)) * 26 / (2 * r + 6),
            vy: 1 + self.rng.below(3),
            a: self.rng.below(256),
            va: self.rng.below(5) - 2,
            r,
            h: 7 + self.rng.below(4),
            id,
            far: false,
        }
    }

    /// HAMMER: il bagliore rosso di una stella fuori dallo schermo a destra (due fasce), le stelle, e
    /// asteroidi alla deriva che ruotano: tutto nel rosso, poi l'ombra più piccola spostata a sinistra
    /// lascia il bordo illuminato.
    fn hammer(&mut self) {
        for y in 0..H {
            let dy = (y - 36) * 85 / 110;
            for (pct, col) in [(37, ACC), (11, ACC + 1)] {
                // luce >= 1 - pct/100: dentro l'ellisse di raggio (pct/100) * 85 attorno a (175, 36)
                let rr = 85 * pct / 100;
                if dy.abs() < rr {
                    let w = isqrt(rr * rr - dy * dy);
                    let x0 = 175 - w;
                    self.hline(x0, W, y, col);
                    // bordo a scacchi
                    if (x0 + y) & 1 == 0 {
                        self.px(x0 - 1, y, col);
                    }
                }
            }
        }
        self.stars(40, None);
        for i in 0..ROCKS {
            let mut o = self.objs[i];
            o.x += o.vx;
            o.y += o.vy;
            o.a += o.va;
            if o.x < -(o.r + 2) * 256 || o.y > (H + o.r + 2) * 256 {
                let x = W + o.r + 2 + self.rng.below(15);
                o = self.rock(x, o.id);
            }
            self.objs[i] = o;
            let (x, y, a) = (o.x >> 8, o.y >> 8, o.a >> 2);
            let mut pts = [(0i32, 0i32); 10];
            let mut shade = [(0i32, 0i32); 10];
            let n = o.h as usize;
            for (k, (p, s)) in pts.iter_mut().zip(shade.iter_mut()).take(n).enumerate() {
                let ang = a + (k as i32 * 256) / o.h;
                let rad = o.r * (70 + (hash(o.id * 31 + k as u32) % 35) as i32) / 100;
                *p = (x + ((cos(ang) * rad) >> 7), y + ((sin(ang) * rad) >> 7));
                let rs = rad * 82 / 100;
                *s = (x - o.r / 5 + ((cos(ang) * rs) >> 7), y + o.r / 12 + ((sin(ang) * rs) >> 7));
            }
            self.poly(&pts[..n], ACC + 3);
            self.poly(&shade[..n], T0);
        }
    }

    /// TITAN: un pianeta enorme sul fondo (centro sotto lo schermo) con le bande di nubi che scorrono,
    /// più scuro verso il bordo e a destra, e una luna che gli gira intorno.
    fn titan(&mut self) {
        let (cx, cy, r) = (67, 227, 135);
        let inside = |x: i32, y: i32| (x - cx) * (x - cx) + (y - cy) * (y - cy) < r * r;
        self.stars(55, Some((cx, cy, r)));
        for y in (cy - r)..H {
            let lat = cy - y;
            for x in 0..W {
                let dx = x - cx;
                let d2 = dx * dx + lat * lat;
                if d2 >= r * r {
                    continue;
                }
                let flow = sin(dx * 3 + (self.t >> 1) + lat * 4) >> 3;
                let b = sin(lat * 16 + flow);
                let base: i32 = if b > 32 {
                    6
                } else if b > -44 {
                    4
                } else {
                    2
                };
                let edge = (r * r - d2) * 8 / (r * r);
                let drop = if edge < 1 {
                    3
                } else if edge < 3 {
                    2
                } else {
                    i32::from(edge < 5)
                } + i32::from(dx > 40);
                self.px(x, y, ACC + (base - drop).max(0) as u8);
            }
        }
        let a = (self.t * 31) >> 8;
        let (mx, my) = (cx + ((cos(a) * 150) >> 7), 75 + ((sin(a) * 11) >> 7));
        if sin(a) > 0 || !inside(mx, my) {
            self.disc(mx, my, 3, T0);
            self.px(mx - 1, my - 1, STAR[2]);
        }
    }

    fn ship(&mut self, far: bool, id: u32) -> Obj {
        let len = if far { 15 + self.rng.below(20) } else { 30 + self.rng.below(35) };
        Obj {
            x: (W + 5 + self.rng.below(60)) * 256,
            y: (15 + self.rng.below((H - 25) as u32)) * 256,
            vx: -(if far { 6 + self.rng.below(5) } else { 13 + self.rng.below(9) }),
            vy: 0,
            a: 0,
            va: 0,
            r: len,
            h: if far { 2 + self.rng.below(2) } else { 3 + self.rng.below(4) },
            id,
            far,
        }
    }

    /// BLASTER: incrociatori a cuneo visti di tre quarti dall'alto, punta a sinistra: di fianco un
    /// triangolo lungo il 90% della nave che si estende in profondità, ponte, fianco, poppa con il
    /// motore largo quanto lei e la sua scia, finestre verdi. Prima le navi lontane.
    fn blaster(&mut self) {
        self.stars(55, None);
        for far in [true, false] {
            for i in 0..SHIPS {
                if self.objs[i].far != far {
                    continue;
                }
                let mut o = self.objs[i];
                o.x += o.vx;
                if o.x + o.r * 256 < -15 * 256 {
                    o = self.ship(far, o.id);
                }
                self.objs[i] = o;
                self.draw_ship(&o);
            }
        }
    }

    fn draw_ship(&mut self, o: &Obj) {
        let (x, y, len, h) = (o.x >> 8, o.y >> 8, o.r, o.h);
        let depth = if o.far { h } else { h + h / 4 };
        let (ddx, ddy) = ((depth * 7 + 5) / 10, -((depth * 55 + 50) / 100));
        let bl = len * 9 / 10;
        let tip = (x, y + (h * 55 + 50) / 100);
        let (a, b, c, e) = ((x + bl, y), (x + len, y), (x + len, y + h), (x + bl, y + h));
        let d = |p: (i32, i32)| (p.0 + ddx, p.1 + ddy);
        self.poly(&[tip, a, d(a), d(tip)], T0 + 2);
        self.poly(&[a, b, d(b), d(a)], T0);
        self.poly(&[tip, a, b, c, e], T0 + 1);
        // scia e motore sulla poppa
        let stern = |o: i32| [(b.0 + o, b.1), (b.0 + ddx + o, b.1 + ddy), (c.0 + ddx + o, c.1 + ddy), (c.0 + o, c.1)];
        for (j, col) in [(4, ACC), (3, ACC + 1), (2, ACC + 2), (1, ACC + 3)] {
            self.poly(&stern(j), col);
        }
        self.poly(&stern(0), ACC_LIGHT);
        // spigolo verde vicino e lontano
        let (near, far) = if o.far { (ACC + 2, ACC) } else { (ACC + 4, ACC + 1) };
        self.line(tip, a, near);
        self.line(a, b, near);
        self.line(d(tip), d(a), far);
        self.line(d(a), d(b), far);
        // finestre sul fianco e sopra
        let win = if o.far { ACC + 3 } else { ACC + 5 };
        for j in 0..(len / 4) as u32 {
            let hj = hash(o.id * 97 + j);
            let wx = (hj % len as u32) as i32;
            let top = if wx < bl { tip.1 + (y - tip.1) * wx / bl } else { y };
            let bot = if wx < bl { tip.1 + (y + h - tip.1) * wx / bl } else { y + h };
            if hj & 0x100 != 0 && bot - top >= 2 {
                self.px(x + wx, (top + bot) / 2, win);
            } else if ddx >= 2 {
                self.px(x + wx + ddx / 2, top + ddy / 2, win);
            }
        }
    }

    /// RUSH: scie di luce che escono dal centro verso i bordi, sempre più lunghe e chiare; quasi
    /// spente vicino al centro.
    fn rush(&mut self) {
        let (cx, cy) = (W / 2, H / 2);
        // le scie (angolo, fase, velocità) rifatte a ogni frame dallo stesso seme: niente stato
        let mut g = Rng(seed(5));
        for _ in 0..STREAKS {
            let (a, ph, sp) = (g.below(256), g.below(256), g.below(256));
            let u = (ph * 256 + self.t * (98 + sp * 118 / 255)) & 0xFFFF;
            let uu = (u * u) >> 16;
            let (dist, len) = (5 + ((uu * 150) >> 16), 1 + ((uu * 35) >> 16));
            let (ca, sa) = (cos(a), sin(a) * 62 / 100);
            let p0 = (cx + ((ca * dist) >> 7), cy + ((sa * dist) >> 7));
            let back = (dist - len).max(0);
            let p1 = (cx + ((ca * back) >> 7), cy + ((sa * back) >> 7));
            let c = ((u * 7) >> 16).min(6) as u8;
            if c > 0 {
                self.line(p0, p1, ACC + c - 1);
            }
        }
    }

    /// GUARDIAN: uno scudo di esagoni, con un'onda lenta che lo attraversa e un'onda dal punto di ogni
    /// colpo di racchetta (contatore dei colpi di pong_top, registro 46).
    fn guardian(&mut self, r: &Regs) {
        let w46 = r.w[46];
        let hits = field(w46, 17, 4);
        if hits != self.hits {
            self.hits = hits;
            let x = if field(w46, 28, 1) != 0 { 12 } else { W - 12 };
            self.ripples.rotate_right(1);
            self.ripples[0] = [x, field(w46, 21, 7) as i32, self.t];
        }
        const V: [(i32, i32); 6] = [(5, 3), (0, 6), (-5, 3), (-5, -3), (0, -6), (5, -3)];
        let r0 = (self.t * 35 / 60) % (W + 200) - 100;
        for row in -1..15 {
            for col in -1..17 {
                let x = col * 104 / 10 + if row & 1 != 0 { 5 } else { 0 };
                let y = row * 9;
                let dx = (x - r0).abs();
                let mut b = 38 + if dx < 13 { 115 * (169 - dx * dx) / 169 } else { 0 };
                for &[ex, ey, et] in &self.ripples {
                    let age = self.t - et;
                    if !(0..156).contains(&age) {
                        continue;
                    }
                    let d = isqrt((x - ex) * (x - ex) + (y - ey) * (y - ey));
                    let off = (d - age * 95 / 60).abs();
                    if off < 7 {
                        b += 217 * (49 - off * off) / 49 * (156 - age) / 156;
                    }
                }
                let level = (b * 5 / 256).min(4);
                let pts = V.map(|(vx, vy)| (x + vx, y + vy));
                if level >= 2 {
                    self.poly(&pts, ACC + (level - 2) as u8);
                }
                let c = ACC + 1 + level as u8;
                for k in 0..6 {
                    self.line(pts[k], pts[(k + 1) % 6], c);
                }
            }
        }
    }

    /// OMEGA: un disturbo come la neve di un televisore nel colore della forma, guasti di un attimo a
    /// caso (strisce e pixel sporchi) e uno più forte, con il disturbo che sfarfalla, quando cambia forma.
    fn omega(&mut self, r: &Regs) {
        self.stars(30, None);
        let morph_age = field(r.w[45], 15, 8) as i32;
        let morph = morph_age < 27;
        let t = self.t;
        // nel cambio di forma il disturbo sfarfalla e a metà si spegne
        let off = morph && ((12..15).contains(&morph_age) || (t >> 1) & 1 == 1);
        let frame = t as u32;
        if !off {
            for k in 0..300u32 {
                let h = hash(frame.wrapping_mul(9_973).wrapping_add(k));
                let (x, y) = ((h % W as u32) as i32, ((h >> 8) % H as u32) as i32);
                let c = if (h >> 24) < 180 { ACC + ((h >> 16) % 3) as u8 } else { T0 };
                self.px(x, y, c);
            }
        }
        if t > self.glitch[0] + self.glitch[1] {
            self.glitch = [t + 90 + self.rng.below(240), 5 + self.rng.below(15)];
        }
        let random = t >= self.glitch[0] && t < self.glitch[0] + self.glitch[1];
        if morph || random {
            let seed = frame.wrapping_mul(7_919) ^ 0xA5A5;
            for k in 0..if morph { 7 } else { 3 } {
                let h = hash(seed.wrapping_add(k * 5));
                let (y, hh, dx) = ((h % H as u32) as i32, 1 + ((h >> 8) % 5) as i32, ((h >> 12) % 15) as i32 - 7);
                for yy in y..y + hh {
                    self.hline(dx, W, yy, ACC);
                }
                self.hline(dx, W, y, ACC + 3);
            }
            for k in 0..if morph { 10 } else { 5 } {
                let h = hash(seed.wrapping_add(1000 + k * 5));
                let (x, y, w) = ((h % W as u32) as i32, ((h >> 8) % H as u32) as i32, 2 + ((h >> 16) % 12) as i32);
                self.hline(x, x + w, y, if h & 1 != 0 { ACC_LIGHT } else { T0 });
            }
        }
    }
}

/// Il tema dello sfondo: l'avversario della scalata contro la CPU (0-6 come `PaddleKind`, 7 OMEGA), nella
/// sfida tra due quello del tema che suona (`theme_any` di pong_top, uis[46] bit 29-31), in partita e a
/// fine partita; None altrove.
fn theme_of(r: &Regs) -> Option<u8> {
    // JUKEBOX: l'avversario del brano (i temi nell'ordine della scala), OMEGA; niente per il finale
    if field(r.w[45], 8, 1) != 0 {
        return match field(r.w[45], 23, 4) {
            t @ 0..=6 => Some(crate::jukebox::LADDER[t as usize] as u8),
            8 => Some(OMEGA),
            _ => None,
        };
    }
    let ch = r.w[2];
    let (active, duel) = (field(ch, 16, 1) != 0, field(ch, 17, 1) != 0);
    let nxt = field(r.w[28], 11, 1) != 0;
    if !active || !nxt || !matches!(r.mode, regs::M_GAME | regs::M_GAME_OVER) {
        return None;
    }
    Some(if duel {
        field(r.w[46], 29, 3) as u8
    } else if field(r.w[45], 9, 1) != 0 {
        OMEGA
    } else {
        field(ch, 3, 3) as u8
    })
}

/// Tavolozza del tema con l'accento `acc`, scalata dall'intensità `n / d`.
fn palette(th: u8, acc: u32, n: u32, d: u32) -> [u32; 16] {
    let mut p = [0u32; 16];
    p[1] = 0x50555F;
    p[2] = 0x8C92A0;
    p[3] = 0xE1E8FF;
    for (i, n) in [3, 5, 8, 11, 15, 20, 26].into_iter().enumerate() {
        p[4 + i] = scale(acc, n, 26);
    }
    p[11] = mix(acc, 0xFFFFFF, 1, 2);
    let extra: [u32; 4] = match th {
        2 => [0x2A2626, 0x1C1A1A, 0, 0],
        1 => [0xAAA5A0, 0, 0, 0],
        4 => [0x263829, 0x162018, 0x202F23, 0x0E140F],
        OMEGA => [0x6E6A75, 0, 0, 0],
        _ => [0; 4],
    };
    p[12..16].copy_from_slice(&extra);
    for c in p.iter_mut().skip(1) {
        *c = scale(*c, n, d);
    }
    p
}
