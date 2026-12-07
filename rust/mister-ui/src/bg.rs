//! Sfondi degli avversari del core MiSTer (opzione dell'OSD "Background", come
//! `rust/game/src/backdrop.rs`): nella scalata di NEXT contro la CPU (anche OMEGA e l'allenamento, e
//! nella sfida tra due quello del tema che suona) il firmware disegna a ogni frame il cielo
//! dell'avversario a piena risoluzione, 320x240 pixel a 16 colori, che `mister/rtl/bg_render.v` mostra
//! sui pixel neri del campo. Ognuno nel colore del suo avversario, scuro e lento, con le misure del PC
//! (il campo largo 320 pixel arcade):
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
//! L'immagine non sta nella RAM del firmware: il firmware manda al motore di bg_render i comandi (pixel,
//! righe orizzontali anche a retino, linee, pulizia del banco), che li esegue nel banco nascosto; alla fine
//! del frame chiede lo scambio, che avviene insieme a quello dello schermo a oggetti. Le parti che sul PC
//! sono in virgola mobile (pianeta del TITAN, bagliore dell'HAMMER, raggi della galassia, onde dello scudo)
//! sono tabelle di `assets::bg`.
//!
//! Solo grafica, con un generatore casuale suo. L'intensità dell'OSD scala la tavolozza (in quarti,
//! 0 = nessuno sfondo); con l'easter egg tutto rosso. Aritmetica intera: il firmware non ha la virgola
//! mobile.

use crate::assets::bg as tab;
use crate::assets::unplug as art;
use crate::omega::{RACK_AT, UNPLUG};
use crate::regs::{self, Regs, field};
use crate::{Port, map};

const W: i32 = 320;
const H: i32 = 240;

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

/// 0,9 rad per il seno, in 256esimi di giro (SIN * 37 / 128): il termine interno delle bande del TITAN.
static SIN37: [i8; 256] = {
    let mut t = [0i8; 256];
    let mut i = 0;
    while i < 256 {
        t[i] = ((SIN[i] as i32 * 37) >> 7) as i8;
        i += 1;
    }
    t
};

/// Velocità delle particelle della galassia del TWIST per raggio r: 0,35 rad/s / (1 + r / 20), in
/// 256esimi di giro per frame per 256 (1217 / (20 + r)), senza divisioni a ogni frame.
static TWIST_SPEED: [u8; 128] = {
    let mut t = [0u8; 128];
    let mut r = 0;
    while r < 128 {
        t[r] = (1217 / (20 + r)) as u8;
        r += 1;
    }
    t
};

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

/// Un oggetto che si muove: roccia, nave. Posizioni e velocità in 256esimi di pixel; per le rocce
/// l'angolo in 16384esimi di giro.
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
const PARTS: i32 = 900;
const STREAKS: usize = 120;
const RIPPLES: usize = 8;
/// Vita di un'onda dello scudo del GUARDIAN (2,6 s).
const RIPPLE_LIFE: i32 = 156;

// ---------------------------------------------------------------- disegno

/// Comandi al motore di bg_render (map::BG_*): tutto quello che si disegna passa da qui.
struct Pen<'a> {
    p: &'a mut dyn Port,
    /// retino dei segmenti (16 = pieno, quello che il motore ha a inizio frame)
    dens: u32,
}

impl Pen<'_> {
    fn px(&mut self, x: i32, y: i32, c: u8) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            self.p.write(map::BG_PX, x as u32 | (y as u32) << 9 | u32::from(c) << 17);
        }
    }

    fn hline(&mut self, x0: i32, x1: i32, y: i32, c: u8) {
        let (a, b) = (x0.max(0), x1.min(W));
        if a < b && (0..H).contains(&y) {
            self.p.write(map::BG_SPAN, a as u32 | (b as u32) << 9 | (y as u32) << 18 | u32::from(c) << 26);
        }
    }

    /// Posizione delle immagini (x multiplo di 8), per `px8`.
    fn cur(&mut self, x: i32, y: i32) {
        self.p.write(map::BG_CUR, x as u32 | (y as u32) << 9);
    }

    /// Otto pixel a 4 bit alla posizione (il primo nei bit bassi); la posizione va avanti di 8.
    fn px8(&mut self, w: u32) {
        self.p.write(map::BG_PX8, w);
    }

    /// Retino dei segmenti che seguono: densità 0-16 su 16 (16 = pieno).
    fn dither(&mut self, d: u32) {
        if d != self.dens {
            self.p.write(map::BG_DENS, d);
            self.dens = d;
        }
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for yy in y.max(0)..(y + h).min(H) {
            self.hline(x, x + w, yy, c);
        }
    }

    /// Linea da `a` a `b` compresi (Bresenham del motore).
    fn line(&mut self, a: (i32, i32), b: (i32, i32), c: u8) {
        let k = |v: i32| (v.clamp(-512, 511) as u32) & 0x3FF;
        self.p.write(map::BG_LINE0, k(a.0) | k(a.1) << 10);
        self.p.write(map::BG_LINE1, k(b.0) | k(b.1) << 10 | u32::from(c) << 20);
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

    /// `n` stelle fisse che scintillano (dal numero e da `salt`, senza stato; 6 su 100 da 2x2), tranne
    /// dentro il cerchio `hole` (centro e raggio, il pianeta del TITAN): come `make_stars` e `Px::stars`
    /// del PC, luminosità 0,15-0,75 per 0,75-1 con lo scintillio.
    #[inline(never)]
    fn stars(&mut self, t: i32, n: u32, salt: u32, hole: Option<(i32, i32, i32)>) {
        for i in 0..n {
            let h = hash(i * 3 + 1 + salt * 7919);
            let h2 = hash(h);
            let (x, y) = ((h % W as u32) as i32, ((h >> 9) % H as u32) as i32);
            if hole.is_some_and(|(cx, cy, r)| (x - cx) * (x - cx) + (y - cy) * (y - cy) < r * r) {
                continue;
            }
            let b = 38 + (h2 % 155) as i32;
            let a = (b * (192 + (sin((h2 >> 8) as i32 + ((t * 226) >> 8)) >> 1))) >> 8;
            let c = STAR[if a < 77 {
                0
            } else if a < 128 {
                1
            } else {
                2
            }];
            if (h2 >> 16) % 100 < 6 {
                self.hline(x, x + 2, y, c);
                self.hline(x, x + 2, y + 1, c);
            } else {
                self.px(x, y, c);
            }
        }
    }
}

/// Lo sfondo: tema, tempo e stato degli oggetti (l'immagine sta in bg_render).
pub struct Bg {
    theme: u8,
    on: bool,
    t: i32,
    rng: Rng,
    objs: [Obj; 12],
    /// colpi di racchetta visti (GUARDIAN) e onde: x, y, frame di partenza
    hits: u32,
    ripples: [[i32; 3]; RIPPLES],
    /// OMEGA: frame di inizio e durata del prossimo guasto a caso
    glitch: [i32; 2],
    /// illustrazione della storia (story.rs) in scrittura o a schermo
    pic: crate::story::Unpack,
}

impl Default for Bg {
    fn default() -> Self {
        Self::new()
    }
}

impl Bg {
    pub const fn new() -> Self {
        Self {
            theme: 255,
            on: false,
            t: 0,
            rng: Rng(0x2545_F491),
            objs: [OBJ0; 12],
            hits: 0,
            ripples: [[0, 0, -1000]; RIPPLES],
            glitch: [120, 10],
            pic: crate::story::Unpack::new(),
        }
    }

    /// Il frame dello sfondo, subito dopo la fotografia dello stato: tema, comandi di disegno nel banco
    /// nascosto di bg_render, tavolozza, acceso o spento e scambio (con quello dello schermo a oggetti).
    #[inline(never)]
    pub fn frame(&mut self, r: &Regs, p: &mut dyn Port) {
        // fine di OMEGA battuto: le sue due illustrazioni
        let om = regs::Omega::new(r);
        if r.mode == regs::M_ENDING && om.won && om.shatter < UNPLUG {
            unplug(om.shatter, p);
            self.theme = 255;
            self.on = true;
            self.pic.drop();
            return;
        }
        // la storia: le illustrazioni dell'introduzione e del finale del personaggio (story.rs)
        if let Some((img, f, k)) = crate::story::picture(r) {
            self.on = self.pic.show(img, f, k, p);
            self.theme = 255;
            return;
        }
        #[cfg(not(feature = "padd77"))]
        self.pic.drop();
        // nel JUKEBOX lo sfondo del brano c'è sempre, a tre quarti (come sul PC)
        let jukebox = field(r.w[45], 8, 1) != 0;
        let level = if jukebox { 3 } else { field(r.w[46], 13, 3).min(4) };
        // con GAME OVER (non YOU WIN, CPU WINS o PERFECT, uis[28] bit 15 e 16) si spegne insieme alla
        // mezzeria, nei primi OVER_NET frame, come sul PC: scritte e racchette si tolgono con
        // riquadri neri, che sullo sfondo si vedrebbero
        let closes = r.mode == regs::M_GAME_OVER && field(r.w[28], 15, 2) == 0;
        let left = if closes { (OVER_NET - r.frame).max(0) as u32 } else { OVER_NET as u32 };
        let Some(th) = theme_of(r).filter(|_| level > 0 && left > 0) else {
            #[cfg(feature = "padd77")]
            self.pic.drop();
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
        #[cfg(feature = "padd77")]
        {
            // PADD 77: la città dell'avversario (il livello fermo di rust/game/src/backdrop77.rs, senza il
            // livello animato), con i tre toni dell'accento nei colori 8-10 e la luce dell'OSD
            let img = crate::assets::story::CITY + th as usize;
            let mut pal = crate::assets::story::IMAGES[img].1;
            for (j, k16) in [(8, 4), (9, 8), (10, 13)] {
                pal[j] = scale(acc, k16, 16);
            }
            for c in pal.iter_mut() {
                *c = scale(*c, level * left, 4 * OVER_NET as u32);
            }
            self.on = self.pic.show_city(img, &pal, p);
            return;
        }
        #[cfg_attr(feature = "padd77", allow(unreachable_code))]
        p.write(map::BG_CLEAR, 0);
        let mut d = Pen { p, dens: 16 };
        match th {
            0 => self.arcade(&mut d),
            1 => self.titan(&mut d),
            2 => self.hammer(&mut d),
            3 => self.twist(&mut d),
            4 => self.blaster(&mut d),
            5 => self.rush(&mut d),
            6 => self.guardian(r, &mut d),
            _ => self.omega(r, &mut d),
        }
        d.dither(16);
        p.write_block(map::BG_PAL, &palette(th, acc, level * left, 4 * OVER_NET as u32));
        p.write(map::BG_CTRL, 3);
        self.on = true;
    }

    /// Un tema nuovo: oggetti e particelle da capo.
    #[inline(never)]
    fn start(&mut self, th: u8) {
        self.theme = th;
        self.t = 0;
        self.rng = Rng(seed(th));
        self.ripples = [[0, 0, -1000]; RIPPLES];
        match th {
            2 => {
                for i in 0..ROCKS {
                    let x = self.rng.below((W + 220) as u32);
                    self.objs[i] = self.rock(x, i as u32);
                }
            }
            4 => {
                for i in 0..SHIPS {
                    self.objs[i] = self.ship(i < 3, i as u32);
                    self.objs[i].x = (self.rng.below((W + 200) as u32) - 100) * 256;
                }
            }
            _ => {}
        }
    }

    // ---------------------------------------------------------------- temi

    /// ARCADE: tre strati di stelle (sottili, medie, grosse) che scorrono verso sinistra a 4, 11 e 24
    /// pixel al secondo, quasi una su cinque nel colore dell'avversario.
    fn arcade(&mut self, d: &mut Pen) {
        // stelle, velocità in 256esimi di pixel per frame, colore e colore tinto, lato
        const LAYERS: [(u32, i32, u8, u8, i32); 3] =
            [(54, 17, STAR[0], ACC + 2, 1), (31, 47, STAR[1], ACC + 3, 1), (15, 102, STAR[2], ACC + 5, 2)];
        for (l, &(n, speed, c, tint, side)) in LAYERS.iter().enumerate() {
            for i in 0..n {
                let h = hash(i * 7 + 11 + l as u32 * 1000);
                let x = (((h % W as u32) as i32) * 256 - self.t * speed).rem_euclid(W * 256) >> 8;
                let y = ((h >> 9) % H as u32) as i32;
                let c = if (h >> 24) < 46 { tint } else { c };
                if side == 1 {
                    d.px(x, y, c);
                } else {
                    d.rect(x, y, 2, 2, c);
                }
            }
        }
    }

    /// TWIST: una galassia a due bracci di 900 particelle che gira piano (più in fretta al centro),
    /// schiacciata e inclinata, con il nucleo chiaro, in alto a destra.
    fn twist(&mut self, d: &mut Pen) {
        d.stars(self.t, 53, 3, None);
        let (cx, cy) = (224, 82);
        for (r, c) in [(26, ACC), (21, ACC + 1), (16, ACC + 2), (11, ACC + 3), (6, ACC + 5), (3, ACC_LIGHT)] {
            d.disc(cx, cy, r, c);
        }
        // le particelle (raggio, angolo, luce) rifatte a ogni frame dallo stesso seme: niente stato
        let mut g = Rng(seed(3));
        for i in 0..PARTS {
            let r = 4 + i32::from(tab::POW75[g.below(256) as usize]);
            let arm = if i % 2 == 0 { 0 } else { 128 };
            let span = 5 + ((r * 26) >> 8);
            let th0 = arm + ((r * 573) >> 8) + (((g.next() & 255) as i32 * (2 * span + 1)) >> 8) - span;
            let b = 102 + (((g.next() & 255) as i32 * 154) >> 8);
            let a = th0 + ((self.t * i32::from(TWIST_SPEED[(r & 127) as usize])) >> 8);
            let (x0, y0) = ((cos(a) * r) >> 7, ((sin(a) * r) >> 7) * 45 / 100);
            // inclinazione di -0,35 radianti: coseno 240, seno -88 in 256esimi
            let (x, y) = (cx + ((x0 * 240 + y0 * 88) >> 8), cy + ((y0 * 240 - x0 * 88) >> 8));
            let c = if r < 10 {
                ACC_LIGHT
            } else {
                let alpha = ((125 - r).max(0) * 205 / 125) * b / 256 + 20;
                ACC + (alpha * 7 / 256).min(6) as u8
            };
            d.px(x, y, c);
        }
    }

    fn rock(&mut self, x: i32, id: u32) -> Obj {
        let r = 3 + ((self.rng.below(256) * self.rng.below(256) * 16) >> 16);
        Obj {
            x: x * 256,
            y: (self.rng.below((H + 24) as u32) - 24) * 256,
            vx: -(3 + self.rng.below(7)) * 51 / (r + 6),
            vy: 4 + self.rng.below(13),
            a: self.rng.below(16384),
            va: self.rng.below(27) - 13,
            r,
            h: 7 + self.rng.below(4),
            id,
            // l'ombra: grigio 28 + 0..14 sul PC, qui i due grigi del tema (`far` = il più scuro)
            far: self.rng.below(15) < 7,
        }
    }

    /// HAMMER: il bagliore rosso di una stella fuori dallo schermo a destra (due gradini di luce a
    /// retino, come il PC), le stelle, e asteroidi alla deriva che ruotano: tutta la roccia nel rosso,
    /// poi l'ombra più piccola spostata a sinistra lascia il bordo illuminato.
    fn hammer(&mut self, d: &mut Pen) {
        for (k, row) in tab::GLOW.iter().enumerate() {
            d.dither(2 * (k as u32 % 8 + 1));
            let c = if k < 8 { ACC + 1 } else { ACC + 2 };
            for (y, &x0) in row.iter().enumerate() {
                if (x0 as i32) < W {
                    d.hline(x0 as i32, W, y as i32, c);
                }
            }
        }
        d.dither(16);
        d.stars(self.t, 41, 2, None);
        for i in 0..ROCKS {
            let mut o = self.objs[i];
            o.x += o.vx;
            o.y += o.vy;
            o.a += o.va;
            if o.x < -(o.r + 4) * 256 || o.y > (H + o.r + 4) * 256 {
                let x = W + o.r + 4 + self.rng.below(30);
                o = self.rock(x, o.id);
            }
            self.objs[i] = o;
            let (x, y, a) = (o.x >> 8, o.y >> 8, o.a >> 6);
            let mut pts = [(0i32, 0i32); 10];
            let mut shade = [(0i32, 0i32); 10];
            let n = o.h as usize;
            for (k, (p, s)) in pts.iter_mut().zip(shade.iter_mut()).take(n).enumerate() {
                let ang = a + (k as i32 * 256) / o.h;
                let rad = o.r * (70 + (hash(o.id * 31 + k as u32) % 35) as i32);
                *p = (x + ((cos(ang) * rad) >> 7) / 100, y + ((sin(ang) * rad) >> 7) / 100);
                let rs = rad * 82 / 100;
                *s = (x - o.r / 5 + ((cos(ang) * rs) >> 7) / 100, y + o.r / 12 + ((sin(ang) * rs) >> 7) / 100);
            }
            d.poly(&pts[..n], ACC + 4);
            d.poly(&shade[..n], if o.far { T0 + 1 } else { T0 });
        }
    }

    /// TITAN: un pianeta enorme sul fondo (centro sotto lo schermo) con le bande di nubi che scorrono,
    /// illuminato da in alto a sinistra a retino (tabelle di `assets::bg`), e una luna che gli gira
    /// intorno: davanti quando scende, dietro quando sale.
    fn titan(&mut self, d: &mut Pen) {
        let (cx, cy, r) = (W * 42 / 100, H + 215, 270);
        let inside = |x: i32, y: i32| (x - cx) * (x - cx) + (y - cy) * (y - cy) < r * r;
        // bande: sin(lat * 60 + 0,9 sin(lon * 5 + 0,25 t + lat * 8)), t in secondi. Il termine interno
        // 0,9 sin(...) vale -37..37 (256esimi di giro): per ogni riga la fascia di ognuno dei 75 valori,
        // poi per pixel solo due tabelle. Il retino della luce spezzerebbe le righe in migliaia di SPAN:
        // i pixel vanno al motore 8 alla volta (PX8), dalla parola allineata a 8 che contiene il primo;
        // fuori dal pianeta 0, e le stelle vengono dopo
        let drift = (self.t * 43) >> 8;
        let mut colors = [0u8; 32];
        for (base, row) in tab::TITAN_IDX.iter().enumerate() {
            colors[base * 8..base * 8 + 7].copy_from_slice(row);
        }
        for (k, &(x0, n, at)) in tab::TITAN_ROWS.iter().enumerate() {
            let y = tab::TITAN_TOP + k as i32;
            let (lat60, lat8) = tab::TITAN_LAT[k];
            let (lat60, inner0) = (i32::from(lat60), (i32::from(lat8) + drift) as u8);
            let mut band_of = [0u8; 128];
            for (s, b) in band_of.iter_mut().take(75).enumerate() {
                let band = sin(lat60 + s as i32 - 37);
                *b = if band > 32 {
                    0
                } else if band > -44 {
                    8
                } else {
                    16
                };
            }
            if n == 0 {
                continue;
            }
            let px = &tab::TITAN_PX[at as usize..(at + n) as usize];
            let first = (x0 & !7) as usize;
            d.cur(first as i32, y);
            // posto del primo pixel nella sua parola, poi a 4 bit per pixel
            let (mut word, mut sh) = (0u32, 4 * (x0 as usize - first) as u32);
            for &v in px {
                let inner = (v as u8).wrapping_add(inner0);
                let base = band_of[((i32::from(SIN37[inner as usize]) + 37) & 127) as usize];
                let c = colors[((base as u16 | (v >> 8)) & 31) as usize];
                word |= u32::from(c) << sh;
                sh += 4;
                if sh == 32 {
                    d.px8(word);
                    (word, sh) = (0, 0);
                }
            }
            if sh != 0 {
                d.px8(word);
            }
        }
        d.stars(self.t, 65, 1, Some((cx, cy, r)));
        // la luna: 0,18 rad/s attorno al centro del pianeta, raggio 300 per 22
        let a = (self.t * 31) >> 8;
        let (mx, my) = (cx + ((cos(a) * 300) >> 7), 150 + ((sin(a) * 22) >> 7));
        if sin(a) > 0 || !inside(mx, my) {
            for (k, &c) in tab::MOON.iter().enumerate() {
                if c != 255 {
                    d.px(mx - 5 + k as i32 % 11, my - 5 + k as i32 / 11, c);
                }
            }
        }
    }

    fn ship(&mut self, far: bool, id: u32) -> Obj {
        let len = if far { 30 + self.rng.below(41) } else { 60 + self.rng.below(71) };
        Obj {
            x: (W + 10 + self.rng.below(120)) * 256,
            y: (30 + self.rng.below((H - 50) as u32)) * 256,
            vx: -(if far { 13 + self.rng.below(9) } else { 26 + self.rng.below(18) }),
            vy: 0,
            a: 0,
            va: 0,
            r: len,
            h: if far { 4 + self.rng.below(4) } else { 7 + self.rng.below(7) },
            id,
            far,
        }
    }

    /// BLASTER: incrociatori a cuneo visti di tre quarti dall'alto, punta a sinistra: prima le navi
    /// lontane, poi le vicine.
    fn blaster(&mut self, d: &mut Pen) {
        d.stars(self.t, 65, 4, None);
        for far in [true, false] {
            for i in 0..SHIPS {
                if self.objs[i].far != far {
                    continue;
                }
                let mut o = self.objs[i];
                o.x += o.vx;
                if o.x + o.r * 256 < -30 * 256 {
                    o.x = (W + 10 + self.rng.below(120)) * 256;
                    o.y = (30 + self.rng.below((H - 50) as u32)) * 256;
                }
                self.objs[i] = o;
                self.draw_ship(&o, d);
            }
        }
    }

    /// Una nave come `draw_ship` del PC: di fianco un triangolo lungo il 90% della nave che si estende in
    /// profondità, ponte, fianco, poppa con il motore largo quanto lei e la sua scia, spigoli e finestre
    /// verdi (le lontane più scure).
    fn draw_ship(&mut self, o: &Obj, d: &mut Pen) {
        let (x, y, len, h) = (o.x >> 8, o.y >> 8, o.r, o.h);
        let depth = h * if o.far { 9 } else { 11 };
        let dd = ((depth * 7 + 50) / 100, -((depth * 55 + 500) / 1000));
        let bl = (len * 9 + 5) / 10;
        let tip = (x, y + (h * 55 + 50) / 100);
        let (a, b, c, e) = ((x + bl, y), (x + len, y), (x + len, y + h), (x + bl, y + h));
        let dp = |p: (i32, i32)| (p.0 + dd.0, p.1 + dd.1);
        d.poly(&[tip, a, dp(a), dp(tip)], T0 + 2);
        d.poly(&[a, b, dp(b), dp(a)], T0);
        d.poly(&[tip, a, b, c, e], T0 + 1);
        d.poly(&[b, dp(b), dp(c), c], T0 + 3);
        // spigolo verde vicino, dalla punta alla poppa; quello lontano più tenue
        let (near, back) = if o.far { (ACC + 1, ACC) } else { (ACC + 3, ACC + 1) };
        d.line(tip, a, near);
        d.line(a, b, near);
        d.line(dp(tip), dp(a), back);
        d.line(dp(a), dp(b), back);
        // finestre sul fianco (anche nel triangolo di prua) e sopra, sulle facce alte
        let win = if o.far { ACC + 3 } else { ACC + 5 };
        for j in 0..(len / 4) as u32 {
            let hj = hash(o.id * 97 + j + 1);
            let wx = (hj % len as u32) as i32;
            let fy = ((hj >> 8) & 255) as i32;
            let top = if wx < bl { tip.1 + (y - tip.1) * wx / bl } else { y };
            let bot = if wx < bl { tip.1 + (y + h - tip.1) * wx / bl } else { y + h };
            if hj & 0x10000 != 0 && bot - top >= 3 {
                d.px(x + wx, top + ((bot - top) * (77 + fy * 102 / 256) + 128) / 256, win);
            } else if hj & 0x10000 == 0 && dd.0 >= 2 && wx > 2 {
                let u = 64 + (((fy * 1869) >> 8) & 255) / 2;
                d.px(x + wx + (dd.0 * u + 128) / 256, top + (dd.1 * u - 128) / 256, win);
            }
        }
        // motore largo quanto la poppa e la scia che si spegne
        let stern = |off: i32| [(b.0 + off, b.1 + 1), (b.0 + dd.0 + off, b.1 + dd.1 + 1), (c.0 + dd.0 + off, c.1 + dd.1 - 1), (c.0 + off, c.1 - 1)];
        const TRAIL: [[u8; 8]; 2] = [[ACC + 2, ACC + 2, ACC + 1, ACC + 1, ACC + 1, ACC, ACC, 0], [ACC + 1, ACC, ACC, ACC, ACC, 0, 0, 0]];
        for j in (1..=8).rev() {
            let col = TRAIL[o.far as usize][j as usize - 1];
            if col != 0 {
                d.poly(&stern(j), col);
            }
        }
        d.poly(&stern(0), if o.far { ACC + 3 } else { ACC_LIGHT });
    }

    /// RUSH: 120 scie di luce che escono dal centro verso i bordi, sempre più lunghe e chiare, larghe
    /// due pixel nell'ultimo quarto; quasi spente vicino al centro.
    fn rush(&mut self, d: &mut Pen) {
        let (cx, cy) = (W / 2, H / 2);
        // le scie (angolo, fase, velocità, bianco) rifatte a ogni frame dallo stesso seme: niente stato
        let mut g = Rng(seed(5));
        for _ in 0..STREAKS {
            let (a, ph, sp, w) = (g.below(256), g.below(65536), g.below(256), g.below(256));
            let u = (ph + self.t * (98 + sp * 118 / 255)) & 0xFFFF;
            // in u32: u * u non sta in un i32
            let uu = ((u as u32 * u as u32) >> 16) as i32;
            let (dist, len) = (10 + ((uu * 300) >> 16), 2 + ((uu * 70) >> 16));
            let (ca, sa) = (cos(a), sin(a) * 62 / 100);
            let p0 = (cx + ((ca * dist) >> 7), cy + ((sa * dist) >> 7));
            let back = (dist - len).max(0);
            let p1 = (cx + ((ca * back) >> 7), cy + ((sa * back) >> 7));
            // luce u / 2: niente sotto 0,06, poi la rampa; nella parte chiara verso il bianco
            let alpha = u >> 9;
            let c = if alpha < 15 {
                continue;
            } else if alpha > 100 && w > 128 {
                ACC_LIGHT
            } else {
                ACC + ((alpha - 15) * 7 / 113).min(6) as u8
            };
            d.line(p0, p1, c);
            if u > 0xC000 {
                d.line((p0.0, p0.1 + 1), (p1.0, p1.1 + 1), c);
            }
        }
    }

    /// GUARDIAN: uno scudo di esagoni (lato 11, come il PC), con un'onda lenta che lo attraversa e
    /// un'onda dal punto di ogni colpo di racchetta (contatore dei colpi di pong_top, registro 46).
    fn guardian(&mut self, r: &Regs, d: &mut Pen) {
        let w46 = r.w[46];
        let hits = field(w46, 17, 4);
        if hits != self.hits {
            self.hits = hits;
            let x = if field(w46, 28, 1) != 0 { 24 } else { W - 24 };
            self.ripples.rotate_right(1);
            self.ripples[0] = [x, 2 * field(w46, 21, 7) as i32 + 1, self.t];
        }
        // l'onda lenta: 70 pixel al secondo, da -200 a W + 200
        let r0 = (self.t * 7 / 6) % (W + 400) - 200;
        for row in -1..16 {
            let y = row * 33 / 2;
            for col in -1..18 {
                let x = (col * 1905 + if row & 1 != 0 { 952 } else { 0 }) / 100;
                let dx = (x - r0).unsigned_abs().min(127) as usize;
                let mut b = 38 + ((115 * i32::from(tab::GAUSS[dx])) >> 8);
                for &[ex, ey, et] in &self.ripples {
                    let age = self.t - et;
                    if !(0..RIPPLE_LIFE).contains(&age) {
                        continue;
                    }
                    // anello che si allarga a 190 pixel al secondo, largo 13: solo gli esagoni vicini
                    let rr = age * 19 / 6;
                    let d2 = (x - ex) * (x - ex) + (y - ey) * (y - ey);
                    let (lo, hi) = ((rr - 40).max(0), rr + 40);
                    if d2 < lo * lo || d2 > hi * hi {
                        continue;
                    }
                    let off = (isqrt(d2) - rr).unsigned_abs().min(63) as usize;
                    b += 217 * i32::from(tab::GAUSS[2 * off]) / 256 * (RIPPLE_LIFE - age) / RIPPLE_LIFE;
                }
                let level = ((b * 5) >> 8).min(4) as usize;
                if level >= 2 {
                    // esagono pieno con la punta in alto: mezza larghezza 9 fra -5 e 5, poi a punta
                    let fill = [ACC, ACC, ACC + 1][level - 2];
                    for yy in -10i32..=10 {
                        let hw = if yy.abs() <= 5 { 9 } else { 9 * (10 - yy.abs()) / 5 };
                        d.hline(x - hw, x + hw + 1, y + yy, fill);
                    }
                }
                const V: [(i32, i32); 6] = [(9, 5), (0, 10), (-9, 5), (-9, -5), (0, -10), (9, -5)];
                let c = [ACC + 1, ACC + 2, ACC + 4, ACC + 5, ACC + 6][level];
                for k in 0..6 {
                    let (p, q) = (V[k], V[(k + 1) % 6]);
                    d.line((x + p.0, y + p.1), (x + q.0, y + q.1), c);
                }
            }
        }
    }

    /// OMEGA: un disturbo come la neve di un televisore nel colore della forma, guasti di un attimo a
    /// caso (strisce e pixel sporchi) e uno più forte, con il disturbo che sfarfalla, quando cambia forma.
    fn omega(&mut self, r: &Regs, d: &mut Pen) {
        d.stars(self.t, 36, 7, None);
        let morph_age = field(r.w[45], 15, 8) as i32;
        let morph = morph_age < 27;
        let t = self.t;
        // nel cambio di forma il disturbo sfarfalla (forte e debole ogni 3 frame) e a metà si spegne
        let on = if !morph {
            4
        } else if (11..17).contains(&morph_age) {
            0
        } else if (t / 3) & 1 == 1 {
            1
        } else {
            3
        };
        let frame = t as u32;
        if on > 0 {
            for k in 0..826u32 {
                let h = hash(frame.wrapping_mul(9_973).wrapping_add(k));
                let (x, y) = ((h % W as u32) as i32, ((h >> 9) % H as u32) as i32);
                // luce (0,06 + 0,05 per 4 di on) per u: niente se è troppo poca
                let l = (((h >> 16) & 255) as i32 * (15 + 13 * on)) >> 8;
                if l < 15 {
                    continue;
                }
                let c = if (h >> 24) < 179 {
                    if l < 36 { ACC } else if l < 56 { ACC + 1 } else { ACC + 2 }
                } else {
                    STAR[0]
                };
                d.px(x, y, c);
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
                let (y, hh, dx) = ((h % H as u32) as i32, 2 + ((h >> 8) % 10) as i32, ((h >> 12) % 31) as i32 - 15);
                d.rect(dx, y, W, hh, ACC);
                d.hline(dx, W, y, ACC + 3);
            }
            for k in 0..if morph { 10 } else { 5 } {
                let h = hash(seed.wrapping_add(1000 + k * 5));
                let (x, y) = ((h % W as u32) as i32, ((h >> 9) % H as u32) as i32);
                let (w, hh) = (4 + ((h >> 18) % 24) as i32, 1 + ((h >> 23) % 2) as i32);
                d.rect(x, y, w, hh, if h & 1 != 0 { ACC + 4 } else { T0 });
            }
        }
    }
}

// ---------------------------------------------------------------- fine di OMEGA

const WHITE_RGB: u32 = 0xFFFFFF;

/// `a` verso `b` per `k / 256` (anche all'indietro), arrotondato.
fn mix256(a: u32, b: u32, k: i32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 255) as i32, ((b >> s) & 255) as i32);
        (x + ((y - x) * k + 128).div_euclid(256)).clamp(0, 255) as u32
    };
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// Luminosità 0-255 (0,3 R + 0,59 G + 0,11 B).
fn lum(c: u32) -> u32 {
    (77 * ((c >> 16) & 255) + 151 * ((c >> 8) & 255) + 28 * (c & 255)) >> 8
}

fn rgb(r: u32, g: u32, b: u32) -> u32 {
    (r.min(255) << 16) | (g.min(255) << 8) | b.min(255)
}

/// Tavolozza della presa al frame `f`: un lampo bianco di 2 frame, poi la scintilla e la spia (colori
/// 11-15) che sfarfallano e in due secondi e mezzo calano senza spegnersi (`plug_palette` di ending_ui.rs).
fn plug_palette(f: i32) -> [u32; 16] {
    let mut pal = art::PLUG_PAL;
    let k = ((f - 20) * 256 / 150).clamp(0, 115);
    let flick = (f >> 1) % 3;
    for (i, c) in pal.iter_mut().enumerate().skip(11) {
        let mut v = art::PLUG_PAL[i];
        if flick == 1 {
            v = mix256(v, WHITE_RGB, 128);
        } else if flick == 2 {
            v = mix256(v, 0x3C1446, 102);
        }
        *c = mix256(v, 0, k);
    }
    pal
}

/// Tavolozza del rack a `t` frame dallo stacco: i LED tremolano, i circuiti (10-12) si spengono in tre
/// scatti (frame 48, 63, 78), l'occhio (13-15) dal frame 102 al 186, con due sussulti
/// (`rack_palette` di ending_ui.rs).
fn rack_palette(t: i32) -> [u32; 16] {
    let mut pal = art::RACK_PAL;
    let step = match t {
        ..48 => 0,
        48..63 => 1,
        63..78 => 2,
        _ => 3,
    };
    for j in 0..3 {
        let mut c = art::RACK_PAL[10 + j];
        if step == 0 && ((t + j as i32 * 3) >> 2) % 5 == 0 {
            c = mix256(c, WHITE_RGB, 77);
        }
        let l = lum(c) * 35 / 100;
        pal[10 + j] = mix256(c, rgb(l + 22, l + 8, l + 34), step * 256 / 3);
    }
    let (e0, e1) = (102, 186);
    let mut k = ((t - e0) * 256 / (e1 - e0)).clamp(0, 256);
    if (e0 + 21..e0 + 24).contains(&t) || (e0 + 51..e0 + 53).contains(&t) {
        k = (k - 115).max(0);
    }
    for (i, c) in pal.iter_mut().enumerate().skip(13) {
        let o = art::RACK_PAL[i];
        let l = lum(o) * 45 / 100;
        *c = mix256(o, rgb(l + 14, l + 10, l + 22), k);
    }
    pal
}

/// La fine di OMEGA battuto al frame `f` (Part::Unplug di ending_ui.rs): la presa fino a RACK_AT, poi il
/// rack alla deriva (un pixel su e giù), tutte e due animate solo con la tavolozza; nei primi 2 frame
/// lo schermo bianco. L'immagine si riscrive a ogni frame nel banco nascosto, 8 pixel per comando.
#[inline(never)]
fn unplug(f: i32, p: &mut dyn Port) {
    if f < 2 {
        p.write(map::BG_CLEAR, 1);
        p.write_block(map::BG_PAL, &[WHITE_RGB; 16]);
        p.write(map::BG_CTRL, 3);
        return;
    }
    let (img, pal, dy) = if f < RACK_AT {
        (&art::PLUG, plug_palette(f), 0)
    } else {
        let t = f - RACK_AT;
        (&art::RACK, rack_palette(t), ((t / 45) % 2) as usize)
    };
    p.write(map::BG_CUR, 0);
    for y in 0..H as usize {
        let sy = y.saturating_sub(dy);
        for &w in &img[sy * 40..sy * 40 + 40] {
            p.write(map::BG_PX8, w);
        }
    }
    p.write_block(map::BG_PAL, &pal);
    p.write(map::BG_CTRL, 3);
}

/// Il tema dello sfondo: l'avversario della scalata contro la CPU (0-6 come `PaddleKind`, 7 OMEGA), nella
/// sfida tra due e nelle partite NEXT fuori dalla scalata quello del tema che suona (`theme_any` di
/// pong_top, uis[46] bit 29-31), in partita e a fine partita; None altrove.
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
    // demo di NEXT e della scalata (uis[28] bit 8-9 >= 2): lo sfondo della racchetta di destra, che
    // pong_top mette in theme_any all'inizio della demo
    if r.mode == regs::M_DEMO {
        let th = field(r.w[46], 29, 3) as u8;
        return (field(r.w[28], 8, 2) >= 2 && th < 7).then_some(th);
    }
    // la scheda dell'avversario prima dello schermo VS (story.rs): il suo cielo
    if r.mode == regs::M_INTRO && field(ch, 31, 1) != 0 {
        return Some(if field(r.w[45], 9, 1) != 0 { OMEGA } else { field(ch, 3, 3) as u8 });
    }
    let (active, duel) = (field(ch, 16, 1) != 0, field(ch, 17, 1) != 0);
    let nxt = field(r.w[28], 11, 1) != 0;
    if !nxt || !matches!(r.mode, regs::M_GAME | regs::M_GAME_OVER) {
        return None;
    }
    Some(if !active || duel {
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
