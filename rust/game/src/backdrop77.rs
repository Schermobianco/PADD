//! PADD 77: gli sfondi degli avversari come Neo Arcadia di notte, sotto la pioggia, una scena per
//! pilota (al posto dei temi spaziali di `backdrop.rs`):
//! - ARCADE (drone): sale giochi, insegne a lampadine che corrono, due droni nel cielo e il
//!   cartellone del gettone;
//! - TWIST (cyborg): tetti con antenne, serbatoi e parabole, luci rosse sulle antenne, un anello
//!   olografico che gira;
//! - HAMMER (umano): fonderia a sinistra con le ciminiere e il bagliore dei forni, cantiere a
//!   destra con le travi, la gru a torre e le scintille di una saldatura;
//! - TITAN (mecha): porto con due gru a portale, container, l'acqua scura e una nave sull'orizzonte;
//! - BLASTER (umano): quartiere a luci rosse, insegne fitte, mirini laser che cercano nel cielo;
//! - RUSH (cyborg): sopraelevata con le scie dei veicoli e una seconda strada lontana;
//! - GUARDIAN (mecha): il muro della città con le torri, i fari che spazzano il cielo e l'onda dello
//!   scudo da ogni colpo di racchetta;
//! - OMEGA (ibrido): la torre-macchina al centro della città, dati che salgono, l'occhio che pulsa e
//!   i guasti (più forti quando OMEGA cambia forma).
//!
//! Regola: nella fascia del campo (righe 34-224) tutto resta scuro e quieto (cielo, skyline,
//! pioggia fioca); insegne e luci vive stanno ai bordi, così palla, racchette e mezzeria restano le
//! cose più leggibili.
//!
//! Come è fatto (anche per il MiSTer, `bg_render.v` a 4 bit): due livelli a colori pieni, senza
//! trasparenze, con al più 16 colori per scena in tutto (`palette`): 11 comuni (cielo a tre bande,
//! tre piani di palazzi, finestre e pioggia, tre toni dell'accento: 4, 8 e 13 sedicesimi) e fino a 5
//! del pilota.
//! - Il livello fermo (`still`) è un'immagine di `wa` x 240 pixel arcade cotta una volta per
//!   larghezza del campo e colore dell'avversario: cielo a bande col retino 4x4, skyline in due piani
//!   (lontano chiaro di foschia, medio scuro) e la scena del pilota, tutto rettangoli e linee, con un
//!   generatore fisso per pilota (la città di un pilota è sempre la stessa).
//! - Il livello animato (`live`) è un elenco di rettangoli calcolato dal numero del frame (60 Hz)
//!   con soli interi: pioggia, luci che lampeggiano, insegne che si spengono un attimo e le
//!   animazioni del pilota. Lo stato è solo il frame, i colpi (GUARDIAN) e il cambio di forma
//!   (OMEGA). Il guasto di OMEGA sposta anche qualche striscia del livello fermo (`glitch_bands`).
//!
//! Solo grafica: la partita non cambia.

use macroquad::prelude::*;
use paddws_core::PaddleKind;

use crate::backdrop::Theme;

pub type Rgb8 = [u8; 3];

/// Righe del campo in pixel arcade, larghezza massima, riga dell'orizzonte (strada, acqua).
pub const H: i32 = 240;
pub const W_MAX: i32 = 540;
const GROUND: i32 = 212;
/// Vita dell'onda dello scudo del GUARDIAN e del guasto di OMEGA quando cambia forma (frame).
const RIPPLE_FRAMES: u32 = 156;
const MORPH_FRAMES: u32 = 27;

// Tavolozza 77 (Neon Noir, variante A): test/padd77/strumenti/palette_77.py
const NOTTE: Rgb8 = [4, 5, 14];
const GRAFITE: Rgb8 = [14, 18, 38];
const ACC_SCURO: Rgb8 = [29, 37, 66];
const CROMO_MEDIO: Rgb8 = [52, 65, 102];
const CROMO_CHIARO: Rgb8 = [144, 164, 200];
const BIANCO: Rgb8 = [248, 250, 255];
const CIELO_MEDIO: Rgb8 = [21, 20, 58];
const ORIZZONTE: Rgb8 = [36, 30, 84];
const PALAZZO: Rgb8 = [18, 25, 51];
const CIANO_PROF: Rgb8 = [8, 60, 84];
const MAG_PROF: Rgb8 = [74, 10, 46];
const MAG_SCURO: Rgb8 = [166, 20, 90];
const MAGENTA: Rgb8 = [255, 42, 133];
const GIALLO_CORE: Rgb8 = [255, 246, 154];
const ARANCIO: Rgb8 = [255, 90, 36];
const ROSSO_SCURO: Rgb8 = [138, 34, 24];

/// I tre toni dell'accento dell'avversario: fioco (bordi e riflessi), medio (cornici), vivo (luci).
#[derive(Clone, Copy)]
struct Acc {
    lo: Rgb8,
    mid: Rgb8,
    hi: Rgb8,
}

impl Acc {
    fn of(acc: Rgb8) -> Self {
        Self { lo: dim(acc, 4), mid: dim(acc, 8), hi: dim(acc, 13) }
    }
}

/// I colori di una scena: gli 11 comuni e quelli del pilota (al più 16). Per la tavolozza del
/// MiSTer e per le prove.
#[cfg_attr(not(test), allow(dead_code))]
pub fn palette(theme: Theme, acc: Rgb8) -> Vec<Rgb8> {
    let a = Acc::of(acc);
    let horizon = if theme == Theme::Omega { MAG_PROF } else { ORIZZONTE };
    let mut p = vec![NOTTE, CIELO_MEDIO, horizon, ACC_SCURO, PALAZZO, GRAFITE, CROMO_MEDIO, CIANO_PROF, a.lo, a.mid, a.hi];
    p.extend_from_slice(match theme {
        Theme::Kind(PaddleKind::Arcade) => &[MAG_SCURO, MAGENTA][..],
        Theme::Kind(PaddleKind::Twist) => &[ARANCIO, MAG_SCURO, MAGENTA],
        Theme::Kind(PaddleKind::Hammer) => &[ARANCIO, ROSSO_SCURO, BIANCO, GIALLO_CORE],
        Theme::Kind(PaddleKind::Titan) => &[ARANCIO, MAG_PROF, ROSSO_SCURO],
        Theme::Kind(PaddleKind::Blaster) => &[MAG_SCURO, MAGENTA, ROSSO_SCURO, ARANCIO],
        Theme::Kind(PaddleKind::Rush) => &[CROMO_CHIARO, ARANCIO, ROSSO_SCURO, MAG_SCURO, MAGENTA],
        Theme::Kind(PaddleKind::Guardian) => &[BIANCO],
        Theme::Omega => &[MAGENTA, BIANCO],
    });
    p
}

/// `c` per `k16` sedicesimi.
pub fn dim(c: Rgb8, k16: u32) -> Rgb8 {
    c.map(|v| ((u32::from(v) * k16) >> 4).min(255) as u8)
}

/// Numero a caso da un intero, senza stato.
pub fn hash(n: u32) -> u32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^ (x >> 16)
}

/// Soglia del retino ordinato 4x4 per il pixel (x, y), 0..16.
fn bayer(x: i32, y: i32) -> u32 {
    const M: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    u32::from(M[((y & 3) * 4 + (x & 3)) as usize])
}

/// Generatore fisso della scena (xorshift).
struct Gen(u32);

impl Gen {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x >> 4
    }

    /// Intero in [lo, hi).
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        lo + (self.next() % (hi - lo).max(1) as u32) as i32
    }

    /// Vero con probabilità `p` su 256.
    fn chance(&mut self, p: u32) -> bool {
        self.next() & 255 < p
    }

    fn pick(&mut self, c: &[Rgb8]) -> Rgb8 {
        c[(self.next() as usize) % c.len()]
    }
}

/// Immagine del livello fermo, `w` x 240.
pub struct Canvas {
    pub w: i32,
    pub px: Vec<Rgb8>,
}

impl Canvas {
    fn new(w: i32) -> Self {
        Self { w, px: vec![NOTTE; (w * H) as usize] }
    }

    fn set(&mut self, x: i32, y: i32, c: Rgb8) {
        if (0..self.w).contains(&x) && (0..H).contains(&y) {
            self.px[(y * self.w + x) as usize] = c;
        }
    }

    pub fn get(&self, x: i32, y: i32) -> Rgb8 {
        self.px[(y.clamp(0, H - 1) * self.w + x.clamp(0, self.w - 1)) as usize]
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb8) {
        for yy in y.max(0)..(y + h).min(H) {
            for xx in x.max(0)..(x + w).min(self.w) {
                self.px[(yy * self.w + xx) as usize] = c;
            }
        }
    }

    /// Rettangolo a retino: solo i pixel con soglia sotto `level` (0..16).
    fn dither(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb8, level: u32) {
        for yy in y..y + h {
            for xx in x..x + w {
                if bayer(xx, yy) < level {
                    self.set(xx, yy, c);
                }
            }
        }
    }

    fn line(&mut self, (x0, y0): (i32, i32), (x1, y1): (i32, i32), c: Rgb8) {
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
        let (mut x, mut y, mut err) = (x0, y0, dx + dy);
        loop {
            self.set(x, y, c);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }
}

/// Rettangolo a colore pieno del livello animato.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub c: Rgb8,
}

fn r(out: &mut Vec<Rect>, x: i32, y: i32, w: i32, h: i32, c: Rgb8) {
    out.push(Rect { x, y, w, h, c });
}

/// Una luce che lampeggia: accesa nei primi `on` frame di ogni `period`, sfasata di `phase`.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub c: Rgb8,
    pub period: u32,
    pub on: u32,
    pub phase: u32,
}

/// Un'insegna: la parte scritta, che ogni tanto si spegne per qualche frame (coperta di nero).
#[derive(Clone, Copy, Debug)]
pub struct Sign {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Il livello fermo di una scena, con le insegne e le luci che il livello animato fa vivere.
pub struct Still {
    pub canvas: Canvas,
    pub signs: Vec<Sign>,
    pub lights: Vec<Light>,
}

impl Still {
    fn light(&mut self, (x, y, w): (i32, i32, i32), c: Rgb8, period: u32, on: u32, phase: u32) {
        self.lights.push(Light { x, y, w, c, period, on, phase });
    }

    /// Insegna con la cornice `frame` e le lettere `glyph` (3x4 pixel, a caso dal seme), in verticale
    /// se più alta che larga. Lo sfondo è nero.
    fn sign(&mut self, (x, y, w, h): (i32, i32, i32, i32), frame: Rgb8, glyph: Rgb8, seed: u32) {
        let c = &mut self.canvas;
        c.rect(x, y, w, h, frame);
        c.rect(x + 1, y + 1, w - 2, h - 2, NOTTE);
        let vertical = h > w;
        let n = if vertical { (h - 3) / 5 } else { (w - 3) / 4 };
        for k in 0..n {
            let mut bits = hash(seed.wrapping_mul(31).wrapping_add(k as u32)) & 0xFFF;
            if bits.count_ones() < 5 {
                bits |= 0x0F0;
            }
            let (ox, oy) = if vertical { (x + (w - 3) / 2, y + 2 + k * 5) } else { (x + 2 + k * 4, y + (h - 4) / 2) };
            for b in 0..12 {
                if bits >> b & 1 == 1 {
                    c.set(ox + b % 3, oy + b / 3, glyph);
                }
            }
        }
        self.signs.push(Sign { x: x + 1, y: y + 1, w: w - 2, h: h - 2 });
    }
}

/// Cielo a tre bande col retino: nero in alto, `horizon` (il bagliore della città) in basso.
fn sky(c: &mut Canvas, horizon: Rgb8) {
    let stops: [(i32, Rgb8); 3] = [(16, NOTTE), (120, CIELO_MEDIO), (200, horizon)];
    for y in 0..H {
        let k = stops.iter().rposition(|s| s.0 <= y).unwrap_or(0);
        let (y0, c0) = stops[k];
        let (y1, c1) = stops.get(k + 1).copied().unwrap_or((y0 + 1, c0));
        let t = ((y - y0) * 16 / (y1 - y0).max(1)).clamp(0, 16) as u32;
        for x in 0..c.w {
            c.px[(y * c.w + x) as usize] = if bayer(x, y) < t { c1 } else { c0 };
        }
    }
}

/// Un piano di palazzi.
struct Row<'a> {
    /// da dove a dove, base
    span: (i32, i32),
    base: i32,
    /// larghezza e spazio fra i palazzi (min, max)
    width: (i32, i32),
    gap: (i32, i32),
    body: Rgb8,
    /// finestre (colori e probabilità su 256), striscia al neon sul fianco (colore, probabilità)
    win: &'a [Rgb8],
    p: u32,
    stripe: Option<(Rgb8, u32)>,
    /// luce rossa in cima ai palazzi più alti di questa riga (sopra la riga, colore)
    beacon: Option<(i32, Rgb8)>,
}

/// Skyline: palazzi con la cima scelta da `top(x)` (min, max), gradini, antenne e finestre.
fn skyline(s: &mut Still, g: &mut Gen, row: &Row, top: impl Fn(i32) -> (i32, i32)) {
    let mut x = row.span.0;
    while x < row.span.1 {
        let w = g.range(row.width.0, row.width.1);
        let (lo, hi) = top(x + w / 2);
        let t = g.range(lo, hi.max(lo + 1));
        let c = &mut s.canvas;
        c.rect(x, t, w, row.base - t, row.body);
        let mut roof = t;
        // gradino in cima, e a volte un'antenna
        if w > 9 && g.chance(90) {
            let (iw, ih) = (w / 2 - 1 + g.range(0, 3), g.range(3, 10));
            c.rect(x + (w - iw) / 2, t - ih, iw, ih, row.body);
            roof = t - ih;
        }
        if g.chance(80) {
            let ah = g.range(5, 16);
            c.rect(x + w / 2, roof - ah, 1, ah, row.body);
            roof -= ah;
        }
        if let Some((y_max, col)) = row.beacon
            && roof < y_max
            && g.chance(140)
        {
            let ph = g.next() % 97;
            s.light((x + w / 2, roof - 1, 1), col, 97, 10, ph);
        }
        let c = &mut s.canvas;
        if !row.win.is_empty() {
            let mut wy = t + 3;
            while wy < row.base - 2 {
                let mut wx = x + 2;
                while wx < x + w - 2 {
                    if g.chance(row.p) {
                        let col = g.pick(row.win);
                        c.set(wx, wy, col);
                    }
                    wx += 2;
                }
                wy += 3;
            }
        }
        if let Some((col, p)) = row.stripe
            && g.chance(p)
        {
            let sx = if x + w / 2 < c.w / 2 { x + w - 1 } else { x };
            c.rect(sx, t + 2, 1, row.base - t - 2, col);
        }
        x += w + g.range(row.gap.0, row.gap.1);
    }
}

/// Altezze delle cime: più alte ai lati che al centro (dove sta il gioco), su un campo largo `wa`.
fn edge_tall(wa: i32, center: (i32, i32), edge: (i32, i32)) -> impl Fn(i32) -> (i32, i32) {
    move |x| {
        let d = ((x - wa / 2).abs() * 16 / (wa / 2).max(1)).min(16);
        (center.0 + (edge.0 - center.0) * d / 16, center.1 + (edge.1 - center.1) * d / 16)
    }
}

/// Strada bagnata dall'orizzonte in giù: scura, con riflessi orizzontali fiochi nei colori `refl`.
fn wet_street(c: &mut Canvas, g: &mut Gen, refl: &[Rgb8]) {
    c.rect(0, GROUND, c.w, H - GROUND, GRAFITE);
    c.rect(0, GROUND, c.w, 1, ACC_SCURO);
    for _ in 0..c.w / 5 {
        let (x, y) = (g.range(0, c.w), g.range(GROUND + 2, H));
        let w = g.range(3, 14);
        let col = g.pick(refl);
        c.rect(x, y, w, 1, col);
    }
}

/// Seme fisso di ogni pilota: la sua città è sempre la stessa.
fn seed_of(theme: Theme) -> u32 {
    match theme {
        Theme::Kind(kind) => 0x77A0_0001 + kind as u32 * 0x1F3D,
        Theme::Omega => 0x77A0_0F0F,
    }
}

/// Il livello fermo della scena di `theme`, largo `wa` pixel arcade, col colore dell'avversario `acc`.
pub fn still(theme: Theme, wa: i32, acc: Rgb8) -> Still {
    let wa = wa.clamp(16, W_MAX);
    let mut s = Still { canvas: Canvas::new(wa), signs: Vec::new(), lights: Vec::new() };
    let mut g = Gen(seed_of(theme) | 1);
    let a = Acc::of(acc);
    let horizon = if theme == Theme::Omega { MAG_PROF } else { ORIZZONTE };
    sky(&mut s.canvas, horizon);
    // città in due piani: lontano chiaro di foschia, con poche finestre; medio scuro, più basso al
    // centro, con finestre, qualche striscia al neon sul fianco e le luci rosse in cima
    let (far, mid) = match theme {
        Theme::Kind(PaddleKind::Titan) => (((150, 186), (132, 176)), ((186, 204), (176, 198))),
        Theme::Kind(PaddleKind::Guardian) => (((112, 160), (84, 140)), ((196, 210), (196, 210))),
        Theme::Kind(PaddleKind::Twist) => (((110, 170), (70, 130)), ((150, 186), (120, 160))),
        Theme::Omega => (((150, 190), (110, 160)), ((176, 200), (150, 186))),
        _ => (((110, 170), (60, 120)), ((160, 196), (110, 160))),
    };
    let cx = wa / 2;
    let span = (cx - W_MAX / 2 - 20, cx + W_MAX / 2 + 20);
    let beacon_col = match theme {
        Theme::Kind(PaddleKind::Twist | PaddleKind::Hammer | PaddleKind::Titan | PaddleKind::Blaster | PaddleKind::Rush) => ARANCIO,
        _ => a.hi,
    };
    let far_row = Row {
        span,
        base: GROUND,
        width: (6, 16),
        gap: (1, 9),
        body: ACC_SCURO,
        win: &[CROMO_MEDIO, CIANO_PROF],
        p: 10,
        stripe: None,
        beacon: None,
    };
    skyline(&mut s, &mut g, &far_row, edge_tall(wa, far.0, far.1));
    let mid_win = [CROMO_MEDIO, CIANO_PROF, a.lo, CIANO_PROF];
    let mid_row = Row {
        span,
        base: GROUND,
        width: (10, 26),
        gap: (0, 5),
        body: PALAZZO,
        win: &mid_win,
        p: 22,
        stripe: Some((a.lo, 50)),
        beacon: Some((150, beacon_col)),
    };
    skyline(&mut s, &mut g, &mid_row, edge_tall(wa, mid.0, mid.1));
    match theme {
        Theme::Kind(PaddleKind::Arcade) => still_arcade(&mut s, &mut g, wa, a),
        Theme::Kind(PaddleKind::Twist) => still_twist(&mut s, &mut g, wa, a),
        Theme::Kind(PaddleKind::Hammer) => still_hammer(&mut s, &mut g, wa, a),
        Theme::Kind(PaddleKind::Titan) => still_titan(&mut s, &mut g, wa, a),
        Theme::Kind(PaddleKind::Blaster) => still_blaster(&mut s, &mut g, wa, a),
        Theme::Kind(PaddleKind::Rush) => still_rush(&mut s, &mut g, wa, a),
        Theme::Kind(PaddleKind::Guardian) => still_guardian(&mut s, &mut g, wa, a),
        Theme::Omega => still_omega(&mut s, &mut g, wa, a),
    }
    s
}

/// Palazzi vicini ai due lati (fino a `reach` dal bordo), i più scuri, col fianco verso il centro
/// acceso nel tono fioco dell'accento e poche finestre.
fn near_sides(s: &mut Still, g: &mut Gen, wa: i32, reach: i32, top: (i32, i32), a: Acc) {
    let wins = [a.lo, a.mid, PALAZZO, PALAZZO];
    for span in [(-8, reach), (wa - reach, wa + 8)] {
        let row = Row {
            span,
            base: GROUND,
            width: (12, 24),
            gap: (0, 2),
            body: GRAFITE,
            win: &wins,
            p: 16,
            stripe: Some((a.lo, 140)),
            beacon: None,
        };
        skyline(s, g, &row, |_| top);
    }
}

fn still_arcade(s: &mut Still, g: &mut Gen, wa: i32, a: Acc) {
    near_sides(s, g, wa, 56, (80, 130), a);
    wet_street(&mut s.canvas, g, &[a.lo, MAG_SCURO, ACC_SCURO, CIANO_PROF]);
    // insegne verticali ai bordi: a sinistra nel colore del pilota, a destra magenta; insegne
    // orizzontali basse sopra la strada
    s.sign((3, 44, 9, 64), a.mid, a.hi, 11);
    s.sign((wa - 12, 52, 9, 54), MAG_SCURO, MAGENTA, 12);
    s.sign((16, 160, 26, 8), MAG_SCURO, MAGENTA, 13);
    s.sign((wa - 46, 168, 30, 8), a.mid, a.hi, 14);
    // cartellone del gettone in alto a destra, lontano e fioco, sul suo palo
    let (bx, by) = (wa * 3 / 4 - 12, 62);
    let c = &mut s.canvas;
    c.rect(bx + 11, by + 16, 2, GROUND - by - 16, PALAZZO);
    c.rect(bx, by, 24, 16, a.lo);
    c.rect(bx + 1, by + 1, 22, 14, GRAFITE);
    c.rect(bx + 8, by + 3, 8, 10, a.lo);
    c.rect(bx + 9, by + 4, 6, 8, a.mid);
    c.rect(bx + 11, by + 5, 2, 6, a.lo);
}

fn still_twist(s: &mut Still, g: &mut Gen, wa: i32, a: Acc) {
    wet_street(&mut s.canvas, g, &[a.lo, ACC_SCURO]);
    // tetti in primo piano, bassi al centro, col bordo in alto
    let mut x = -8;
    let top = edge_tall(wa, (198, 206), (168, 184));
    while x < wa + 8 {
        let w = g.range(18, 42);
        let (lo, hi) = top(x + w / 2);
        let t = g.range(lo, hi);
        s.canvas.rect(x, t, w, H - t, GRAFITE);
        s.canvas.rect(x, t, w, 1, ACC_SCURO);
        x += w;
    }
    // sui tetti: antenne a traliccio con le traverse e la luce rossa, serbatoi, parabole
    let roof_at = |c: &Canvas, x: i32| (100..H).find(|&y| c.get(x, y) == ACC_SCURO && c.get(x, y + 1) == GRAFITE).unwrap_or(GROUND);
    for (k, x) in [10, 44, wa - 30, wa - 62, wa / 2 - 80, wa / 2 + 70].into_iter().enumerate() {
        let roof = roof_at(&s.canvas, x);
        match k % 3 {
            0 => {
                let top = roof - if k < 3 { g.range(90, 130) } else { g.range(30, 45) };
                s.canvas.rect(x, top, 1, roof - top, GRAFITE);
                let mut y = top + 6;
                while y < roof - 4 {
                    s.canvas.rect(x - 2, y, 5, 1, GRAFITE);
                    s.canvas.set(x - 2, y, ACC_SCURO);
                    y += 9;
                }
                s.light((x, top - 1, 1), ARANCIO, 90, 12, k as u32 * 23);
            }
            1 => {
                let c = &mut s.canvas;
                c.rect(x - 5, roof - 16, 11, 10, GRAFITE);
                c.rect(x - 5, roof - 17, 11, 1, ACC_SCURO);
                c.rect(x - 6, roof - 16, 1, 10, ACC_SCURO);
                c.rect(x - 4, roof - 6, 1, 6, GRAFITE);
                c.rect(x + 4, roof - 6, 1, 6, GRAFITE);
                s.light((x + 6, roof - 18, 1), ARANCIO, 120, 10, k as u32 * 41);
            }
            _ => {
                let c = &mut s.canvas;
                c.line((x - 6, roof - 13), (x + 1, roof - 4), ACC_SCURO);
                c.line((x - 5, roof - 13), (x + 2, roof - 5), GRAFITE);
                c.line((x - 4, roof - 13), (x + 2, roof - 6), GRAFITE);
                c.rect(x, roof - 6, 1, 6, GRAFITE);
                c.set(x - 2, roof - 10, a.mid);
            }
        }
    }
    // insegne olografiche
    s.sign((wa - 13, 60, 9, 59), a.mid, a.hi, 21);
    s.sign((6, 112, 9, 44), MAG_SCURO, MAGENTA, 22);
}

/// Posto della saldatura nel cantiere dell'HAMMER.
fn hammer_weld(wa: i32) -> (i32, i32) {
    (wa - 44, 92)
}

fn still_hammer(s: &mut Still, g: &mut Gen, wa: i32, a: Acc) {
    wet_street(&mut s.canvas, g, &[a.lo, ROSSO_SCURO, ACC_SCURO]);
    // fonderia a sinistra: capannone a shed, tre ciminiere con l'orlo acceso, il bagliore dei forni
    let c = &mut s.canvas;
    c.rect(-2, 160, 60, GROUND - 160, GRAFITE);
    c.rect(-2, 160, 60, 1, ACC_SCURO);
    let mut x = 2;
    while x < 56 {
        c.line((x, 160), (x + 6, 154), GRAFITE);
        c.line((x + 6, 154), (x + 6, 160), GRAFITE);
        x += 8;
    }
    for k in 0..4 {
        c.rect(5 + k * 13, 176, 8, 36, NOTTE);
        c.dither(5 + k * 13, 186, 8, 26, ROSSO_SCURO, 8);
        c.dither(5 + k * 13, 198, 8, 14, a.mid, 6);
    }
    for (k, (x, top)) in [(6, 70), (20, 92), (36, 110)].into_iter().enumerate() {
        let c = &mut s.canvas;
        c.rect(x, top, 6, 160 - top, GRAFITE);
        c.rect(x - 1, top, 8, 2, ACC_SCURO);
        c.rect(x + 5, top + 2, 1, 160 - top - 2, a.lo);
        s.light((x + 1, top - 2, 4), ROSSO_SCURO, 70, 30, k as u32 * 25);
        s.light((x + 2, top - 1, 2), ARANCIO, 70, 9, k as u32 * 25 + 3);
    }
    // cantiere a destra: scheletro di travi e gru a torre col braccio verso il centro
    let (x0, x1, top) = (wa - 72, wa - 4, 64);
    let c = &mut s.canvas;
    let mut y = top;
    while y < GROUND {
        c.rect(x0, y, x1 - x0 + 2, 2, GRAFITE);
        c.rect(x0, y, x1 - x0 + 2, 1, if y == top { a.lo } else { ACC_SCURO });
        y += 16;
    }
    let mut x = x0;
    while x <= x1 {
        c.rect(x, top, 2, GROUND - top, GRAFITE);
        c.rect(x, top, 1, GROUND - top, ACC_SCURO);
        x += 17;
    }
    for k in 0..4 {
        let (xa, ya) = (x0 + k * 17, top + 16 * (1 + k * 3 % 8));
        c.line((xa + 1, ya), (xa + 17, ya + 16), GRAFITE);
    }
    let mast = wa - 26;
    c.rect(mast, 20, 3, top - 20, GRAFITE);
    c.rect(mast, 20, 1, top - 20, ACC_SCURO);
    c.rect(wa - 156, 20, 156, 3, GRAFITE);
    c.rect(wa - 156, 20, 156, 1, a.lo);
    c.rect(wa - 22, 23, 14, 7, GRAFITE);
    let mut k = wa - 154;
    while k < wa - 4 {
        c.line((k, 22), (k + 3, 20), ACC_SCURO);
        k += 4;
    }
    s.light((wa - 156, 19, 1), ARANCIO, 80, 10, 0);
    s.light((mast + 1, 17, 1), ARANCIO, 80, 10, 40);
    let (wx, wy) = hammer_weld(wa);
    s.canvas.rect(wx - 8, wy, 18, 2, ACC_SCURO);
    s.sign((wa - 64, 148, 9, 40), a.mid, a.hi, 31);
}

/// Gru a portale del TITAN: la gamba vicina al bordo in `x`, il braccio verso il centro (`dir`).
fn crane(c: &mut Canvas, x: i32, dir: i32, a: Acc) {
    let (top, legs) = (96, 34);
    let x2 = x + dir * legs;
    for lx in [x, x2] {
        c.rect(lx - 1, top, 3, GROUND - 6 - top, GRAFITE);
        c.rect(lx - dir, top, 1, GROUND - 6 - top, ACC_SCURO);
    }
    // traverse e diagonali tra le gambe
    for y in [top + 30, top + 66] {
        c.rect(x.min(x2), y, legs + 1, 2, GRAFITE);
    }
    c.line((x, top + 32), (x2, top + 66), GRAFITE);
    c.line((x2, top + 32), (x, top + 66), GRAFITE);
    // trave in alto e braccio sull'acqua, coi tiranti dalla torretta
    let boom_end = x + dir * 100;
    c.rect(x.min(boom_end), top - 4, (boom_end - x).abs() + 1, 4, GRAFITE);
    c.rect(x.min(boom_end), top - 4, (boom_end - x).abs() + 1, 1, a.lo);
    let mut k = 0;
    while k < 100 {
        c.set(x + dir * k, top - 2, ACC_SCURO);
        k += 3;
    }
    let apex = x - dir * 4;
    c.rect(apex - 1, top - 26, 3, 22, GRAFITE);
    c.line((apex, top - 26), (boom_end, top - 4), ACC_SCURO);
    c.line((apex, top - 26), (x2, top - 4), ACC_SCURO);
    // cabina
    c.rect(x2 + dir * 6 - 4, top, 9, 6, GRAFITE);
    c.rect(x2 + dir * 6 - 3, top + 2, 7, 1, a.mid);
}

/// Dove pende il carico di una gru: x del carrello sul braccio.
fn crane_trolley(x: i32, dir: i32) -> i32 {
    x + dir * 72
}

fn still_titan(s: &mut Still, g: &mut Gen, wa: i32, a: Acc) {
    // acqua del porto: scura, con le righe delle onde
    let c = &mut s.canvas;
    c.rect(0, GROUND, wa, H - GROUND, NOTTE);
    c.rect(0, GROUND, wa, 1, ACC_SCURO);
    for _ in 0..wa / 3 {
        let (x, y) = (g.range(0, wa), g.range(GROUND + 2, H));
        let w = g.range(2, 9 + (y - GROUND) / 2);
        c.rect(x, y, w, 1, if g.chance(80) { CIANO_PROF } else { GRAFITE });
    }
    // banchine con i container ai lati
    for (x0, x1) in [(0, 74), (wa - 74, wa)] {
        c.rect(x0, GROUND - 6, x1 - x0, 6, GRAFITE);
        c.rect(x0, GROUND - 6, x1 - x0, 1, ACC_SCURO);
        let cols = [MAG_PROF, CIANO_PROF, ROSSO_SCURO, a.lo, ACC_SCURO, MAG_PROF];
        let mut x = x0 + 2;
        while x < x1 - 12 {
            let stack = g.range(1, 5);
            for k in 0..stack {
                let col = g.pick(&cols);
                let y = GROUND - 6 - (k + 1) * 6;
                c.rect(x, y, 13, 5, col);
                let mut rx = x + 2;
                while rx < x + 12 {
                    c.rect(rx, y + 1, 1, 3, GRAFITE);
                    rx += 3;
                }
            }
            x += 14;
        }
    }
    crane(&mut s.canvas, 10, 1, a);
    crane(&mut s.canvas, wa - 11, -1, a);
    for (x, dir, k) in [(10, 1, 0u32), (wa - 11, -1, 1)] {
        s.light((x + dir * 100, 91, 1), ARANCIO, 64, 8, k * 32);
        s.light((x - dir * 4, 69, 1), ARANCIO, 64, 8, k * 32 + 16);
    }
}

fn still_blaster(s: &mut Still, g: &mut Gen, wa: i32, a: Acc) {
    near_sides(s, g, wa, 76, (60, 110), a);
    wet_street(&mut s.canvas, g, &[MAG_SCURO, a.lo, ROSSO_SCURO, CIANO_PROF]);
    // insegne fitte del quartiere: rosse e magenta, qualcuna nel colore del pilota
    let signs = [
        ((2, 40, 9, 48), MAG_SCURO, MAGENTA),
        ((14, 96, 9, 34), ROSSO_SCURO, ARANCIO),
        ((30, 60, 24, 8), a.mid, a.hi),
        ((4, 142, 30, 8), MAG_SCURO, MAGENTA),
        ((40, 118, 9, 29), MAG_SCURO, MAGENTA),
        ((wa - 11, 46, 9, 56), ROSSO_SCURO, ARANCIO),
        ((wa - 24, 110, 9, 40), MAG_SCURO, MAGENTA),
        ((wa - 58, 72, 26, 8), a.mid, a.hi),
        ((wa - 40, 160, 28, 8), MAG_SCURO, MAGENTA),
    ];
    for (k, (rect, f, gl)) in signs.into_iter().enumerate() {
        s.sign(rect, f, gl, 40 + k as u32);
    }
    // bersaglio del poligono, lontano in alto, sul suo traliccio
    let (tx, ty) = (wa / 4, 58);
    let c = &mut s.canvas;
    c.rect(tx, ty + 8, 1, GROUND - ty - 8, PALAZZO);
    for (rr, col) in [(8, ROSSO_SCURO), (7, GRAFITE), (5, ROSSO_SCURO), (4, GRAFITE), (2, ROSSO_SCURO)] {
        c.rect(tx - rr, ty - rr, 2 * rr + 1, 2 * rr + 1, col);
    }
}

/// Righe della sopraelevata del RUSH: piano stradale (due corsie) e strada lontana.
const DECK_Y: i32 = 192;
const FAR_ROAD_Y: i32 = 150;

fn still_rush(s: &mut Still, g: &mut Gen, wa: i32, a: Acc) {
    wet_street(&mut s.canvas, g, &[a.lo, ACC_SCURO, ROSSO_SCURO]);
    let c = &mut s.canvas;
    // strada lontana, sottile, sui piloni
    c.rect(0, FAR_ROAD_Y, wa, 2, ACC_SCURO);
    let mut x = 20;
    while x < wa {
        c.rect(x, FAR_ROAD_Y + 2, 2, 46, ACC_SCURO);
        x += 70;
    }
    // sopraelevata vicina: guardrail, piano, fascia di luci e piloni fino a terra
    c.rect(0, DECK_Y - 1, wa, 1, CROMO_MEDIO);
    c.rect(0, DECK_Y + 6, wa, 7, GRAFITE);
    c.rect(0, DECK_Y + 6, wa, 1, ACC_SCURO);
    let mut x = 2;
    while x < wa {
        c.set(x, DECK_Y + 9, a.lo);
        x += 8;
    }
    let mut x = 30;
    while x < wa {
        c.rect(x, DECK_Y + 13, 8, GROUND - DECK_Y - 13, GRAFITE);
        c.rect(x, DECK_Y + 13, 1, GROUND - DECK_Y - 13, ACC_SCURO);
        x += 90;
    }
    // lampioni sul guardrail
    let mut x = 12;
    while x < wa {
        c.rect(x, DECK_Y - 13, 1, 12, ACC_SCURO);
        c.rect(x, DECK_Y - 13, 4, 1, ACC_SCURO);
        c.set(x + 3, DECK_Y - 12, CROMO_MEDIO);
        x += 48;
    }
    s.sign((3, 60, 9, 54), a.mid, a.hi, 51);
    s.sign((wa - 12, 70, 9, 49), MAG_SCURO, MAGENTA, 52);
}

/// Righe del muro del GUARDIAN: la cima con i merli.
const WALL_TOP: i32 = 172;

fn still_guardian(s: &mut Still, g: &mut Gen, wa: i32, a: Acc) {
    wet_street(&mut s.canvas, g, &[a.lo, ACC_SCURO]);
    let c = &mut s.canvas;
    // il muro: blocchi, merli e la fascia dello scudo
    c.rect(0, WALL_TOP, wa, GROUND - WALL_TOP, GRAFITE);
    let mut y = WALL_TOP + 6;
    let mut row = 0;
    while y < GROUND {
        c.rect(0, y, wa, 1, NOTTE);
        let mut x = if row % 2 == 0 { 0 } else { 9 };
        while x < wa {
            c.rect(x, y - 5, 1, 5, NOTTE);
            x += 18;
        }
        y += 6;
        row += 1;
    }
    let mut x = 0;
    while x < wa {
        c.rect(x, WALL_TOP - 4, 6, 4, GRAFITE);
        c.rect(x, WALL_TOP - 4, 6, 1, ACC_SCURO);
        x += 10;
    }
    c.rect(0, WALL_TOP + 1, wa, 1, a.lo);
    // torri ai lati con le feritoie accese e il proiettore in cima
    for x0 in [0, wa - 26] {
        c.rect(x0, 92, 26, GROUND - 92, GRAFITE);
        c.rect(x0 - 2, 88, 30, 4, GRAFITE);
        let mut x = x0 - 2;
        while x < x0 + 28 {
            c.rect(x, 84, 3, 4, GRAFITE);
            c.rect(x, 84, 3, 1, ACC_SCURO);
            x += 6;
        }
        let inner = if x0 == 0 { x0 + 25 } else { x0 };
        c.rect(inner, 92, 1, GROUND - 92, a.lo);
        let mut y = 100;
        while y < WALL_TOP {
            c.rect(x0 + 6, y, 1, 4, a.mid);
            c.rect(x0 + 19, y + 7, 1, 4, a.mid);
            y += 16;
        }
        c.rect(x0 + 10, 77, 6, 7, ACC_SCURO);
        c.rect(x0 + 11, 78, 4, 2, a.hi);
    }
    // l'emblema dello scudo sul muro, al centro, fioco: contorno e una fascia in mezzo
    let cx = wa / 2;
    for k in 0..22 {
        let hw = if k < 12 { 11 } else { 11 - (k - 11) };
        let y = WALL_TOP + 7 + k;
        c.set(cx - hw, y, a.lo);
        c.set(cx + hw, y, a.lo);
        if k == 0 || (9..=10).contains(&k) {
            c.rect(cx - hw, y, 2 * hw + 1, 1, a.lo);
        }
    }
    s.light((13, 74, 1), BIANCO, 100, 14, 0);
    s.light((wa - 13, 74, 1), BIANCO, 100, 14, 50);
}

/// La torre di OMEGA: mezza larghezza alla riga `y`, a gradoni.
fn omega_half(y: i32) -> i32 {
    match y {
        ..=17 => 0,
        18..=29 => 6,
        30..=69 => 10,
        70..=119 => 16,
        120..=169 => 24,
        _ => 34,
    }
}

/// Canali di luce della torre: scostamenti dal centro.
const OMEGA_CHANNELS: [i32; 4] = [-20, -8, 8, 20];

fn still_omega(s: &mut Still, g: &mut Gen, wa: i32, a: Acc) {
    wet_street(&mut s.canvas, g, &[a.lo, MAG_PROF, ACC_SCURO]);
    near_sides(s, g, wa, 54, (140, 186), a);
    let c = &mut s.canvas;
    let cx = wa / 2;
    // cavi dalla torre alla città
    for (k, x) in [10, 44, wa - 44, wa - 10].into_iter().enumerate() {
        let y = 110 + k as i32 % 2 * 24;
        c.line((cx + if x < cx { -16 } else { 16 }, 72), (x, y), GRAFITE);
    }
    // guglia, corona e corpo a gradoni, più scuro del cielo, con le finestre a feritoia
    c.rect(cx, 0, 1, 18, GRAFITE);
    for y in 18..GROUND {
        let hw = omega_half(y);
        c.rect(cx - hw, y, 2 * hw + 1, 1, GRAFITE);
        if omega_half(y - 1) != hw {
            c.rect(cx - hw, y, 2 * hw + 1, 1, a.lo);
        }
        c.set(cx - hw, y, ACC_SCURO);
        c.set(cx + hw, y, ACC_SCURO);
        if y % 6 == 3 && hw >= 16 {
            for dx in [-hw + 4, hw - 5] {
                c.rect(cx + dx, y, 2, 1, PALAZZO);
            }
        }
    }
    for dx in OMEGA_CHANNELS {
        let top = (18..GROUND).find(|&y| omega_half(y) > dx.abs()).unwrap_or(GROUND);
        c.rect(cx + dx, top + 2, 1, GROUND - top - 2, a.lo);
    }
    c.rect(cx - 6, 18, 13, 12, NOTTE);
    c.rect(cx - 6, 18, 13, 1, a.lo);
}

/// Lo stato che il livello animato non ricava dal frame: onde dello scudo, cambio di forma.
#[derive(Default)]
pub struct Events {
    /// colpi di racchetta (x, y in pixel arcade, frame)
    pub ripples: Vec<(i32, i32, u32)>,
    /// frame dell'ultimo cambio di forma di OMEGA
    pub morph: Option<u32>,
}

/// Il guasto di OMEGA al frame `f`: forte (cambio di forma) o di un attimo a caso; None se non c'è.
fn omega_glitch(f: u32, ev: &Events) -> Option<bool> {
    let morph = ev.morph.is_some_and(|m| f.wrapping_sub(m) < MORPH_FRAMES);
    let random = hash((f / 6) ^ 0x0E6A).is_multiple_of(29);
    (morph || random).then_some(morph)
}

/// Strisce del livello fermo spostate dal guasto di OMEGA: (riga, altezza, spostamento).
pub fn glitch_bands(theme: Theme, f: u32, ev: &Events) -> Vec<(i32, i32, i32)> {
    if theme != Theme::Omega {
        return Vec::new();
    }
    let Some(strong) = omega_glitch(f, ev) else { return Vec::new() };
    let seed = (f / 2).wrapping_mul(7919) ^ 0xA5A5;
    (0..if strong { 6 } else { 2 })
        .map(|k| {
            let h = hash(seed.wrapping_add(k * 5));
            ((h % H as u32) as i32, 2 + (h >> 8) as i32 % 9, ((h >> 16) % 31) as i32 - 15)
        })
        .collect()
}

/// La pioggia: gocce oblique di 4 pixel che cadono a 3-5 pixel per frame, fioche.
fn rain(out: &mut Vec<Rect>, wa: i32, f: u32) {
    let n = wa as u32 / 4;
    for i in 0..n {
        let h = hash(i.wrapping_mul(7) + 1);
        let speed = 3 + (h >> 4) % 3;
        let x0 = ((h >> 8) % (wa as u32 + 80)) as i32;
        let y = (((h >> 16) % 260 + f * speed) % 260) as i32 - 10;
        let x = x0 - y / 2;
        let c = if h & 3 == 0 { CROMO_MEDIO } else { CIANO_PROF };
        r(out, x, y, 1, 2, c);
        r(out, x - 1, y + 2, 1, 2, c);
        // spruzzo sulla strada
        if (GROUND + 2..GROUND + 6).contains(&y) && h & 8 != 0 {
            r(out, x - 2, y + 3, 1, 1, c);
            r(out, x + 1, y + 3, 1, 1, c);
        }
    }
}

/// Il livello animato della scena al frame `f` (60 Hz): rettangoli a colore pieno, nell'ordine in
/// cui si disegnano, sopra il livello fermo `still`.
pub fn live(theme: Theme, still: &Still, wa: i32, acc: Rgb8, f: u32, ev: &Events, out: &mut Vec<Rect>) {
    out.clear();
    let wa = wa.clamp(16, W_MAX);
    let a = Acc::of(acc);
    // insegne che si spengono per qualche frame
    for (k, s) in still.signs.iter().enumerate() {
        let h = hash((f / 5).wrapping_mul(131) ^ (k as u32 * 977));
        if h.is_multiple_of(61) || (h % 97 == 1 && f % 4 < 2) {
            r(out, s.x, s.y, s.w, s.h, NOTTE);
        }
    }
    for l in &still.lights {
        if (f + l.phase) % l.period < l.on {
            r(out, l.x, l.y, l.w, 1, l.c);
        }
    }
    match theme {
        Theme::Kind(PaddleKind::Arcade) => live_arcade(out, wa, a, f),
        Theme::Kind(PaddleKind::Twist) => live_twist(out, wa, a, f),
        Theme::Kind(PaddleKind::Hammer) => live_hammer(out, wa, a, f),
        Theme::Kind(PaddleKind::Titan) => live_titan(out, wa, a, f),
        Theme::Kind(PaddleKind::Blaster) => live_blaster(out, wa, a, f),
        Theme::Kind(PaddleKind::Rush) => live_rush(out, wa, a, f),
        Theme::Kind(PaddleKind::Guardian) => live_guardian(out, wa, a, f, ev),
        Theme::Omega => live_omega(out, wa, a, f, ev),
    }
    rain(out, wa, f);
}

/// Cornice di lampadine intorno a un'insegna: una su tre accesa, che corre.
fn marquee(out: &mut Vec<Rect>, (x, y, w, h): (i32, i32, i32, i32), c: Rgb8, f: u32) {
    let per = 2 * (w + h) + 4;
    let shift = (f / 4) as i32;
    let mut k = 0;
    while k < per {
        if (k / 2 + shift).rem_euclid(3) == 0 {
            let (px, py) = if k <= w + 1 {
                (x - 1 + k, y - 2)
            } else if k <= w + h + 2 {
                (x + w + 1, y - 2 + k - w - 1)
            } else if k <= 2 * w + h + 3 {
                (x + w + 1 - (k - w - h - 2), y + h + 1)
            } else {
                (x - 2, y + h + 1 - (k - 2 * w - h - 3))
            };
            r(out, px, py, 1, 1, c);
        }
        k += 2;
    }
}

fn live_arcade(out: &mut Vec<Rect>, wa: i32, a: Acc, f: u32) {
    marquee(out, (3, 44, 9, 64), a.hi, f);
    marquee(out, (wa - 12, 52, 9, 54), MAGENTA, f + 6);
    // due droni lontani che attraversano il cielo, con la luce che lampeggia
    for (k, (y, speed)) in [(40, 5u32), (54, 7)].into_iter().enumerate() {
        let span = (wa + 40) as u32;
        let x = ((f / speed + k as u32 * 211) % span) as i32 - 20;
        let x = if k == 1 { wa - x } else { x };
        r(out, x - 1, y, 3, 1, CROMO_MEDIO);
        r(out, x - 3, y - 1, 2, 1, ACC_SCURO);
        r(out, x + 2, y - 1, 2, 1, ACC_SCURO);
        if (f + k as u32 * 17) % 40 < 6 {
            r(out, x, y + 1, 1, 1, a.hi);
        }
    }
    // il gettone del cartellone che si accende a ritmo
    if (f / 30).is_multiple_of(4) {
        let bx = wa * 3 / 4 - 12;
        r(out, bx + 9, 66, 6, 8, a.hi);
        r(out, bx + 11, 67, 2, 6, a.mid);
    }
}

fn live_twist(out: &mut Vec<Rect>, wa: i32, a: Acc, f: u32) {
    // anello olografico sopra i tetti di destra: gira (la larghezza segue il coseno)
    let (cx, cy, rr) = (wa - 44, 140, 13);
    let cosw = cos_q(f as i32 * 3);
    for k in 0..28 {
        let ang = k * 360 / 28;
        let (x, y) = (cx + cos_q(ang) * rr * cosw / (1024 * 1024), cy + sin_q(ang) * 5 / 1024);
        r(out, x, y, 1, 1, if sin_q(ang) > 0 { a.hi } else { a.lo });
    }
    r(out, cx, cy + 6, 1, 10, a.lo);
    // impulsi che salgono lungo le antenne alte
    for (k, x) in [10, wa - 30].into_iter().enumerate() {
        let y = 196 - ((f * 2 + k as u32 * 90) % 110) as i32;
        r(out, x, y, 1, 2, a.mid);
    }
}

/// Coseno e seno in milleventiquattresimi (gradi interi).
fn cos_q(deg: i32) -> i32 {
    sin_q(deg + 90)
}

fn sin_q(deg: i32) -> i32 {
    // primo quadrante a passi di 15 gradi, con l'interpolazione lineare in mezzo
    const T: [i32; 7] = [0, 265, 512, 724, 887, 989, 1024];
    let quarter = |q: i32| {
        let i = (q / 15).min(5) as usize;
        T[i] + (T[i + 1] - T[i]) * (q - i as i32 * 15) / 15
    };
    let d = deg.rem_euclid(360);
    match d / 90 {
        0 => quarter(d),
        1 => quarter(180 - d),
        2 => -quarter(d - 180),
        _ => -quarter(360 - d),
    }
}

fn live_hammer(out: &mut Vec<Rect>, wa: i32, a: Acc, f: u32) {
    // le bocche dei forni respirano
    for k in 0..4u32 {
        let h = hash(f / 8 + k * 13);
        if h.is_multiple_of(3) {
            r(out, 7 + k as i32 * 13, 202 - (h >> 4) as i32 % 6, 4, 2, a.hi);
        } else if h % 3 == 1 {
            r(out, 6 + k as i32 * 13, 206, 6, 2, ARANCIO);
        }
    }
    // saldatura: lampo e scintille che cadono
    let (wx, wy) = hammer_weld(wa);
    let burst = (f / 50) % 3 != 2;
    if burst && !f.is_multiple_of(3) {
        r(out, wx, wy - 2, 2, 2, if f % 6 < 3 { BIANCO } else { GIALLO_CORE });
    }
    if burst {
        for i in 0..12u32 {
            let life = 24 + hash(i * 3) % 16;
            let age = (f + i * 7) % 40;
            if age >= life {
                continue;
            }
            let h = hash(i * 31 + (f + i * 7) / 40);
            let vx = (h % 9) as i32 - 4;
            let (x, y) = (wx + vx * age as i32 / 6, wy + (age * age / 18) as i32);
            let c = match age * 4 / life {
                0 => GIALLO_CORE,
                1 => ARANCIO,
                2 => a.hi,
                _ => ROSSO_SCURO,
            };
            r(out, x, y, 1, 1, c);
        }
    }
    // il gancio della gru a torre che sale e scende
    let hook_x = wa - 120;
    let depth = 40 + sin_q(f as i32 / 2) * 24 / 1024;
    r(out, hook_x, 23, 1, depth, ACC_SCURO);
    r(out, hook_x - 5, 23 + depth, 11, 4, GRAFITE);
    r(out, hook_x - 5, 23 + depth, 11, 1, a.lo);
}

fn live_titan(out: &mut Vec<Rect>, wa: i32, a: Acc, f: u32) {
    // i carichi delle gru salgono e scendono piano
    for (k, (x, dir)) in [(10, 1), (wa - 11, -1)].into_iter().enumerate() {
        let tx = crane_trolley(x, dir);
        let depth = 54 + sin_q(f as i32 / 3 + k as i32 * 120) * 30 / 1024;
        r(out, tx - 3, 92, 7, 2, ACC_SCURO);
        r(out, tx, 94, 1, depth, ACC_SCURO);
        r(out, tx - 7, 94 + depth, 15, 6, if k == 0 { a.lo } else { MAG_PROF });
        r(out, tx - 7, 94 + depth, 15, 1, ACC_SCURO);
    }
    // nave sull'orizzonte, da destra a sinistra, con le luci
    let span = (wa + 120) as u32;
    let x = wa + 60 - ((f / 6) % span) as i32;
    r(out, x, GROUND - 5, 46, 4, GRAFITE);
    r(out, x + 30, GROUND - 10, 10, 5, GRAFITE);
    for k in 0..6 {
        r(out, x + 4 + k * 7, GROUND - 4, 1, 1, ROSSO_SCURO);
    }
    r(out, x + 34, GROUND - 13, 1, 3, GRAFITE);
    if f % 50 < 8 {
        r(out, x + 34, GROUND - 14, 1, 1, ARANCIO);
    }
    // riflessi delle luci delle gru che tremano sull'acqua
    for (k, x0) in [110, wa - 111].into_iter().enumerate() {
        for j in 0..4u32 {
            let h = hash(f / 6 + j * 7 + k as u32 * 101);
            let w = 2 + (h % 5) as i32;
            let c = if j < 2 { ROSSO_SCURO } else { MAG_PROF };
            r(out, x0 - w / 2 + (h >> 4) as i32 % 3 - 1, GROUND + 4 + j as i32 * 5, w, 1, c);
        }
    }
}

fn live_blaster(out: &mut Vec<Rect>, wa: i32, a: Acc, f: u32) {
    // mirini laser: tre raggi dai lati che cercano nel cielo, a puntini, fiochi
    for (k, (x0, base, swing)) in [(4, 60, 18), (wa - 5, 120, 20), (wa / 2 + 90, 100, 14)].into_iter().enumerate() {
        let ang = base + sin_q(f as i32 / 2 + k as i32 * 140) * swing / 1024;
        let (dx, dy) = (cos_q(ang), -sin_q(ang));
        let y0 = GROUND - 2;
        let mut i = 6;
        while i < 150 {
            let (x, y) = (x0 + dx * i / 1024, y0 + dy * i / 1024);
            if y < 0 {
                break;
            }
            r(out, x, y, 1, 1, if i < 40 { a.mid } else { a.lo });
            i += 3;
        }
    }
    // il bersaglio colpito ogni tanto
    if (f / 20).is_multiple_of(5) {
        r(out, wa / 4 - 1, 57, 3, 3, a.hi);
    }
}

fn live_rush(out: &mut Vec<Rect>, wa: i32, a: Acc, f: u32) {
    // due corsie della sopraelevata: verso destra fari chiari e scia nel colore del pilota, verso
    // sinistra luci posteriori rosse; sulla strada lontana puntini lenti
    let lanes = [(DECK_Y + 1, 1, 5u32, 8u32), (DECK_Y + 4, -1, 4, 7)];
    for (lane, &(y, dir, speed, n)) in lanes.iter().enumerate() {
        for i in 0..n {
            let h = hash(i * 17 + lane as u32 * 1000);
            let span = (wa + 80) as u32;
            let p = ((h % span) + f * (speed + h % 3)) % span;
            let x = if dir > 0 { p as i32 - 40 } else { wa + 40 - p as i32 };
            let len = 10 + (h >> 8) as i32 % 18;
            let (head, tail): (Rgb8, [Rgb8; 3]) = if dir > 0 {
                (CROMO_CHIARO, [a.mid, a.lo, a.lo])
            } else {
                (ARANCIO, [ROSSO_SCURO, ROSSO_SCURO, MAG_SCURO])
            };
            r(out, x, y, 2, 1, head);
            for (s, c) in tail.into_iter().enumerate() {
                let (p0, p1) = (2 + len * s as i32 / 3, 2 + len * (s as i32 + 1) / 3);
                let xs = if dir > 0 { x - p1 + 2 } else { x + p0 };
                r(out, xs, y, p1 - p0, 1, c);
            }
        }
    }
    for i in 0..6u32 {
        let span = (wa + 20) as u32;
        let x = ((hash(i + 77) % span + f / 2) % span) as i32 - 10;
        r(out, x, FAR_ROAD_Y - 1, 1, 1, if i % 2 == 0 { CROMO_MEDIO } else { ROSSO_SCURO });
    }
}

fn live_guardian(out: &mut Vec<Rect>, wa: i32, a: Acc, f: u32, ev: &Events) {
    // fari dalle torri che spazzano il cielo, a puntini che si allargano
    for (k, x0) in [13, wa - 13].into_iter().enumerate() {
        let ang = 90 + sin_q(f as i32 / 3 + k as i32 * 180) * 50 / 1024;
        let (dx, dy) = (cos_q(ang), -sin_q(ang));
        let mut i = 4;
        while i < 160 {
            let (x, y) = (x0 + dx * i / 1024, 78 + dy * i / 1024);
            if y < 0 {
                break;
            }
            let spread = i / 40;
            r(out, x - spread, y, 1 + 2 * spread, 1, if i < 50 { a.mid } else { a.lo });
            i += 4;
        }
    }
    // l'energia dello scudo che corre sulla cima del muro
    let x = ((f * 2) % (wa as u32 + 60)) as i32 - 30;
    r(out, x, WALL_TOP + 1, 24, 1, a.mid);
    r(out, x + 8, WALL_TOP + 1, 8, 1, a.hi);
    // onde dello scudo dai colpi: un cerchio a puntini che si allarga e si spegne
    for &(ex, ey, f0) in &ev.ripples {
        let age = f.wrapping_sub(f0);
        if age >= RIPPLE_FRAMES {
            continue;
        }
        let rad = 4 + age as i32 * 3;
        let c = match age * 3 / RIPPLE_FRAMES {
            0 => a.hi,
            1 => a.mid,
            _ => a.lo,
        };
        let n = (rad / 3).clamp(8, 64);
        for k in 0..n {
            let ang = k * 360 / n;
            r(out, ex + cos_q(ang) * rad / 1024, ey + sin_q(ang) * rad / 1024, 1, 1, c);
        }
        if age < 20 {
            r(out, (ex - 12).max(0), WALL_TOP + 1, 24, 1, a.hi);
        }
    }
}

fn live_omega(out: &mut Vec<Rect>, wa: i32, a: Acc, f: u32, ev: &Events) {
    let cx = wa / 2;
    // dati che salgono nei canali della torre
    for (k, dx) in OMEGA_CHANNELS.into_iter().enumerate() {
        for j in 0..2u32 {
            let p = (f * 2 + k as u32 * 53 + j * 97) % 200;
            let y = GROUND - 4 - p as i32;
            if omega_half(y) > dx.abs() {
                r(out, cx + dx, y, 1, 2, a.hi);
                r(out, cx + dx, y + 2, 1, 3, a.mid);
            }
        }
    }
    // l'occhio nella corona che si apre e si chiude
    let open = (f / 20) % 6;
    let eye = match open {
        0 | 5 => a.lo,
        1 | 4 => a.mid,
        _ => a.hi,
    };
    r(out, cx - 4, 23, 9, 2, eye);
    r(out, cx - 1, 22, 3, 4, if open == 3 { MAGENTA } else { eye });
    if f % 60 < 6 {
        r(out, cx, 0, 1, 1, MAGENTA);
    }
    // guasto: strisce di colore e pixel sporchi (il livello fermo spostato lo fa `glitch_bands`)
    if let Some(strong) = omega_glitch(f, ev) {
        let seed = (f / 2).wrapping_mul(7919) ^ 0x5A5A;
        for k in 0..if strong { 12 } else { 5 } {
            let h = hash(seed.wrapping_add(k * 11));
            let c = match h & 3 {
                0 => BIANCO,
                1 => a.hi,
                _ => a.mid,
            };
            let (x, y) = ((h >> 2) as i32 % wa, (h >> 12) as i32 % H);
            r(out, x, y, 4 + (h >> 20) as i32 % 24, 1 + (h >> 26) as i32 % 2, c);
        }
    }
}

/// Lo sfondo di PADD 77 di una partita: il tempo, gli eventi e l'immagine del livello fermo, rifatta
/// quando cambiano la larghezza del campo o il colore.
pub struct City {
    theme: Theme,
    t: f32,
    events: Events,
    baked: Option<Baked>,
    rects: std::cell::RefCell<Vec<Rect>>,
}

struct Baked {
    wa: i32,
    acc: Rgb8,
    still: Still,
    texture: Texture2D,
}

impl City {
    pub fn new(theme: Theme) -> Self {
        Self { theme, t: 0.0, events: Events::default(), baked: None, rects: Default::default() }
    }

    fn frame(&self) -> u32 {
        (self.t * 60.0) as u32
    }

    pub fn update(&mut self, dt: f32, wa: f32, accent: [u8; 3]) {
        self.t += dt;
        let wa = (wa.ceil() as i32).clamp(16, W_MAX);
        if self.baked.as_ref().is_none_or(|b| b.wa != wa || b.acc != accent) {
            let still = still(self.theme, wa, accent);
            let bytes: Vec<u8> = still.canvas.px.iter().flat_map(|c| [c[0], c[1], c[2], 255]).collect();
            let texture = Texture2D::from_rgba8(wa as u16, H as u16, &bytes);
            texture.set_filter(FilterMode::Nearest);
            self.baked = Some(Baked { wa, acc: accent, still, texture });
        }
        let f = self.frame();
        self.events.ripples.retain(|r| f.wrapping_sub(r.2) < RIPPLE_FRAMES);
    }

    /// Colpo di racchetta in (x, y), pixel arcade dall'alto: l'onda dello scudo del GUARDIAN.
    pub fn hit(&mut self, x: f32, y: f32) {
        if self.theme == Theme::Kind(PaddleKind::Guardian) {
            let f = self.frame();
            self.events.ripples.push((x as i32, y as i32, f));
            if self.events.ripples.len() > 8 {
                self.events.ripples.remove(0);
            }
        }
    }

    pub fn morph(&mut self) {
        self.events.morph = Some(self.frame());
    }

    /// Disegna sul campo con `u` unità per pixel arcade (prima della prima `update` niente).
    pub fn draw(&self, u: f32) {
        let Some(b) = &self.baked else { return };
        let f = self.frame();
        let (wa, hf) = (b.wa as f32, H as f32);
        draw_texture_ex(
            &b.texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(wa * u, hf * u)), ..Default::default() },
        );
        for (y, h, dx) in glitch_bands(self.theme, f, &self.events) {
            draw_texture_ex(
                &b.texture,
                dx as f32 * u,
                y as f32 * u,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(wa * u, h as f32 * u)),
                    source: Some(macroquad::math::Rect::new(0.0, y as f32, wa, h as f32)),
                    ..Default::default()
                },
            );
        }
        let mut rects = self.rects.borrow_mut();
        live(self.theme, &b.still, b.wa, b.acc, f, &self.events, &mut rects);
        for q in rects.iter() {
            draw_rectangle(q.x as f32 * u, q.y as f32 * u, q.w as f32 * u, q.h as f32 * u, Color::from_rgba(q.c[0], q.c[1], q.c[2], 255));
        }
    }
}

/// L'immagine intera di un frame (livello fermo, guasti, livello animato), `wa` x 240: per le prove
/// e come riferimento per il MiSTer.
#[cfg(test)]
pub fn compose(theme: Theme, wa: i32, acc: Rgb8, f: u32, ev: &Events) -> Canvas {
    let st = still(theme, wa, acc);
    let mut c = Canvas { w: st.canvas.w, px: st.canvas.px.clone() };
    for (y, h, dx) in glitch_bands(theme, f, ev) {
        for yy in y..(y + h).min(H) {
            for x in 0..c.w {
                let src = x - dx;
                if (0..c.w).contains(&src) {
                    c.px[(yy * c.w + x) as usize] = st.canvas.px[(yy * c.w + src) as usize];
                }
            }
        }
    }
    let mut out = Vec::new();
    live(theme, &st, wa, acc, f, ev, &mut out);
    for q in out {
        c.rect(q.x, q.y, q.w, q.h, q.c);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fascia del campo: qui dentro niente di vivo.
    const FIELD_TOP: i32 = 34;

    const THEMES: [Theme; 8] = [
        Theme::Kind(PaddleKind::Arcade),
        Theme::Kind(PaddleKind::Twist),
        Theme::Kind(PaddleKind::Hammer),
        Theme::Kind(PaddleKind::Titan),
        Theme::Kind(PaddleKind::Blaster),
        Theme::Kind(PaddleKind::Rush),
        Theme::Kind(PaddleKind::Guardian),
        Theme::Omega,
    ];

    const ACCENTS: [Rgb8; 8] = [
        [255, 210, 30],
        [150, 70, 200],
        [230, 40, 40],
        [230, 120, 40],
        [70, 190, 70],
        [60, 200, 220],
        [90, 150, 255],
        [224, 64, 255],
    ];

    fn luma(c: Rgb8) -> u32 {
        (u32::from(c[0]) * 3 + u32::from(c[1]) * 6 + u32::from(c[2])) / 10
    }

    /// Ogni scena, livello fermo e animato insieme, usa solo i colori della sua tavolozza, al più 16
    /// (lo sfondo del MiSTer è a 4 bit), con i guasti di OMEGA e le onde del GUARDIAN.
    #[test]
    fn every_scene_fits_its_16_colour_palette() {
        for (theme, acc) in THEMES.into_iter().zip(ACCENTS) {
            let pal = palette(theme, acc);
            assert!(pal.len() <= 16, "{theme:?}: {} colori", pal.len());
            for wa in [320, 427, 540] {
                let st = still(theme, wa, acc);
                let mut out = Vec::new();
                for f in (0..3000).step_by(7) {
                    let ev = Events { ripples: vec![(200, 100, f - f % 150)], morph: Some(f - f % 200) };
                    live(theme, &st, wa, acc, f, &ev, &mut out);
                    for q in &out {
                        assert!(pal.contains(&q.c), "{theme:?} frame {f}: {:?} fuori tavolozza", q.c);
                    }
                }
                for c in &st.canvas.px {
                    assert!(pal.contains(c), "{theme:?} {wa}: {c:?} fuori tavolozza");
                }
            }
        }
    }

    /// Nel mezzo del campo lo sfondo resta scuro: la luminosità media della fascia del campo, lontano
    /// dai bordi, è bassa in ogni scena e in ogni momento, con pochi pixel chiari.
    #[test]
    fn the_middle_of_the_field_stays_dark() {
        for (theme, acc) in THEMES.into_iter().zip(ACCENTS) {
            for f in [0, 137, 1000, 4321] {
                let c = compose(theme, 427, acc, f, &Events::default());
                let (mut sum, mut n, mut bright) = (0, 0, 0);
                for y in FIELD_TOP..GROUND {
                    for x in 60..c.w - 60 {
                        let l = luma(c.get(x, y));
                        sum += l;
                        n += 1;
                        if l > 120 {
                            bright += 1;
                        }
                    }
                }
                assert!(sum / n < 32, "{theme:?} frame {f}: media {}", sum / n);
                assert!(bright < 40, "{theme:?} frame {f}: {bright} pixel chiari");
            }
        }
    }

    #[test]
    fn the_quarter_sine_table_is_consistent() {
        for d in (-720..720).step_by(5) {
            let (s, c) = (sin_q(d), cos_q(d));
            let n = s * s + c * c;
            assert!((n - 1024 * 1024).abs() < 1024 * 40, "{d}: {s} {c}");
        }
        assert_eq!(sin_q(90), 1024);
        assert_eq!(sin_q(270), -1024);
        assert_eq!(sin_q(0), 0);
    }

    /// Il livello fermo per il core MiSTer PADD77 (tools/gen_mister_ui.py --theme padd77): per ogni
    /// avversario nell'ordine di PaddleKind, poi OMEGA, un PNG a 16 colori 320x240 con la tavolozza
    /// della scena (`palette`) e le luci accese. Sul MiSTer lo sfondo è solo questo (niente livello
    /// animato): `PADDWS_STILLS77=assets/padd77/backdrops cargo test -p paddws --features padd77
    /// mister_stills_77 -- --ignored`.
    #[test]
    #[ignore]
    fn mister_stills_77() {
        let dir = std::path::PathBuf::from(std::env::var("PADDWS_STILLS77").expect("PADDWS_STILLS77"));
        std::fs::create_dir_all(&dir).unwrap();
        // da PaddleKind (arcade, titan, hammer, twist, blaster, rush, guardian) e OMEGA all'ordine di THEMES
        let order = [0usize, 3, 2, 1, 4, 5, 6, 7];
        let names = ["arcade", "titan", "hammer", "twist", "blaster", "rush", "guardian", "omega"];
        for (k, &i) in order.iter().enumerate() {
            let (theme, acc) = (THEMES[i], ACCENTS[i]);
            let mut st = still(theme, 320, acc);
            for l in st.lights.clone() {
                st.canvas.rect(l.x, l.y, l.w, 1, l.c);
            }
            let pal = palette(theme, acc);
            assert!(pal.len() <= 16);
            let mut px = Vec::with_capacity((320 * H) as usize);
            for y in 0..H {
                for x in 0..320 {
                    let c = st.canvas.get(x, y);
                    px.push(pal.iter().position(|&q| q == c).expect("colore fuori dalla tavolozza") as u8);
                }
            }
            let mut plte = Vec::new();
            for j in 0..16 {
                plte.extend(pal.get(j).copied().unwrap_or([0, 0, 0]));
            }
            let file = std::fs::File::create(dir.join(format!("{}.png", names[k]))).unwrap();
            let mut enc = png::Encoder::new(std::io::BufWriter::new(file), 320, H as u32);
            enc.set_color(png::ColorType::Indexed);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_palette(plte);
            enc.write_header().unwrap().write_image_data(&px).unwrap();
        }
    }

    /// Anteprime delle otto scene (con tribune, oggetti finti e il velo di BACKGROUND al 75%):
    /// `PADDWS_BACKDROP77_PNG=CARTELLA cargo test -p paddws --features padd77 backdrop77 -- --ignored`.
    #[test]
    #[ignore]
    fn backdrop77_previews() {
        let dir = std::path::PathBuf::from(std::env::var("PADDWS_BACKDROP77_PNG").expect("PADDWS_BACKDROP77_PNG"));
        std::fs::create_dir_all(&dir).unwrap();
        let names = ["arcade", "twist", "hammer", "titan", "blaster", "rush", "guardian", "omega"];
        for (i, theme) in THEMES.into_iter().enumerate() {
            for (wa, f) in [(320, 200u32), (427, 437), (427, 1400)] {
                let ev = Events { ripples: vec![(200, 120, f.saturating_sub(20))], morph: None };
                let c = compose(theme, wa, ACCENTS[i], f, &ev);
                let stands = crate::stands77::Now77::new(wa, f, None, Default::default(), ACCENTS[i], 16);
                let mut img = Vec::with_capacity((wa * H * 3) as usize);
                for y in 0..H {
                    for x in 0..wa {
                        let mut p = dim(c.get(x, y), 12);
                        if let Some(s) = stands.pixel(x, y) {
                            p = s;
                        }
                        // oggetti finti: mezzeria, racchette, palla
                        let net = x == wa / 2 && y % 8 < 4;
                        let pad = (x == 14 || x == wa - 15) && (100..140).contains(&y);
                        let ball = (wa / 3..wa / 3 + 3).contains(&x) && (90..93).contains(&y);
                        if net || pad || ball {
                            p = [255, 255, 255];
                        }
                        img.extend(p);
                    }
                }
                let path = dir.join(format!("{}_{}_{wa}_{f}.png", i + 1, names[i]));
                let file = std::fs::File::create(&path).unwrap();
                let mut enc = png::Encoder::new(std::io::BufWriter::new(file), wa as u32, H as u32);
                enc.set_color(png::ColorType::Rgb);
                enc.write_header().unwrap().write_image_data(&img).unwrap();
            }
        }
    }
}
