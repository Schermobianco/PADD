//! PADD 77: gli sfondi degli avversari di bg.rs ridisegnati in stile Neon Noir, come il modulo `n77`
//! di rust/game/src/backdrop.rs: stessa scena, stessi oggetti e stesse animazioni di PADD (lo stato
//! è quello di `Bg`), con la tavolozza 77 e i dettagli del PC: il cielo indaco a retino con il velo
//! magenta sopra le tribune, le stelle bianche, ciano e magenta, le nervature della cupola di vetro
//! della Grid League ai lati. Il cielo copre tutto lo schermo, anche la fascia dell'HUD in alto.
//!
//! Tavolozza (`palette`): 0 niente (il nero del campo), 1 indaco del cielo, 2 magenta profondo, 3
//! acciaio, 4-8 l'accento dal più scuro al pieno, 9 l'accento chiaro, 10 ciano neon, 11 magenta neon,
//! 12 bianco-ciano, 13 ciano scuro, 14 ciano profondo, 15 il colore del tema.

use super::*;

const SKY: u8 = 1;
const SKY_LOW: u8 = 2;
const STEEL: u8 = 3;
const A: u8 = 4;
const A_LIGHT: u8 = 9;
const CYAN: u8 = 10;
const MAGENTA: u8 = 11;
const CORE: u8 = 12;
const CYAN_DIM: u8 = 13;
const CYAN_DEEP: u8 = 14;
const X: u8 = 15;

/// Tavolozza 77 del tema `th` con l'accento `acc`, scalata dall'intensità `n / d`.
pub(super) fn palette(th: u8, acc: u32, n: u32, d: u32) -> [u32; 16] {
    let mut p = [0u32; 16];
    p[1] = 0x0A0B20;
    p[2] = 0x4A0A2E;
    p[3] = 0x283354;
    for (i, k) in [4, 7, 11, 17, 26].into_iter().enumerate() {
        p[4 + i] = scale(acc, k, 26);
    }
    p[9] = mix(acc, 0xFFFFFF, 1, 2);
    p[10] = 0x18F0FF;
    p[11] = 0xFF2A85;
    p[12] = 0xD7FCFF;
    p[13] = 0x0D8CA8;
    p[14] = 0x083C54;
    // magenta scuro, o il colore del tema
    p[15] = match th {
        1 => mix(acc, 0xA6145A, 45, 100),
        2 => 0xFF5A24,
        4 => 0x344166,
        6 => scale(mix(acc, 0x18F0FF, 35, 100), 1, 6),
        _ => 0xA6145A,
    };
    for c in p.iter_mut().skip(1) {
        *c = scale(*c, n, d);
    }
    p
}

impl Bg {
    /// Il frame dello sfondo 77 del tema `th`: cielo, scena e cupola.
    pub(super) fn draw77(&mut self, th: u8, r: &Regs, d: &mut Pen) {
        sky(d);
        match th {
            0 => self.arcade77(d),
            1 => self.titan77(d),
            2 => self.hammer77(d),
            3 => self.twist77(d),
            4 => self.blaster77(d),
            5 => self.rush77(d),
            6 => self.guardian77(r, d),
            _ => self.omega77(r, d),
        }
        dome(self.t, d);
    }

    /// ARCADE: gli stessi tre strati di stelle di PADD, bianche, ciano e magenta, quasi una su cinque
    /// nel colore del pilota; quelle vicine e medie lasciano una scia orizzontale a retino, a pezzi di
    /// tre pixel che si spengono (una su sette delle vicine una scia lunga).
    fn arcade77(&mut self, d: &mut Pen) {
        // stelle, velocità (256esimi di pixel per frame), colori (a turno), colore tinto, lato, scia
        const LAYERS: [(u32, i32, [u8; 5], u8, i32); 3] = [
            (54, 17, [STEEL; 5], A + 1, 1),
            (31, 47, [CYAN_DIM, MAGENTA, STEEL, STEEL, STEEL], A + 2, 1),
            (15, 102, [CYAN, MAGENTA, CORE, CORE, CORE], A + 4, 2),
        ];
        let at = |l: usize, i: u32, t: i32| {
            let h = hash(i * 7 + 11 + l as u32 * 1000);
            let x = (((h % W as u32) as i32) * 256 - t * LAYERS[l].1).rem_euclid(W * 256) >> 8;
            (x, ((h >> 9) % H as u32) as i32, h)
        };
        // le scie prima, per densità (un comando di retino per pezzo)
        for j in 0..8 {
            d.dither([7, 6, 5, 4, 3, 2, 2, 1][j as usize]);
            for (l, layer) in LAYERS.iter().enumerate().skip(1) {
                for i in 0..layer.0 {
                    let tail = match l {
                        2 if i % 7 == 0 => 8,
                        2 => 3,
                        _ => 1,
                    };
                    if j < tail {
                        let (x, y, _) = at(l, i, self.t);
                        let x0 = x + layer.4 + j * 3;
                        d.hline(x0, x0 + 3, y, if i % 2 == 0 { CYAN } else { MAGENTA });
                    }
                }
            }
        }
        d.dither(16);
        for (l, &(n, _, cols, tint, side)) in LAYERS.iter().enumerate() {
            for i in 0..n {
                let (x, y, h) = at(l, i, self.t);
                let c = if (h >> 24) < 46 { tint } else { cols[((i + l as u32) % 5) as usize] };
                if side == 1 {
                    d.px(x, y, c);
                } else {
                    d.rect(x, y, 2, 2, c);
                }
            }
        }
    }

    /// TWIST: la stessa galassia di PADD come un ologramma: nucleo magenta a retino, bracci nel colore
    /// del pilota che sfumano in ciano verso fuori, una riga su quattro spenta, una riga di scansione
    /// chiara che scende piano e ogni tanto una riga che scivola di due pixel.
    fn twist77(&mut self, d: &mut Pen) {
        stars(d, self.t, 53, 3, None);
        let (cx, cy) = (224, 82);
        for (r, c, dens) in [(26, SKY_LOW, 6), (20, SKY_LOW, 12), (14, MAGENTA, 3), (9, MAGENTA, 7), (5, MAGENTA, 12), (2, CORE, 16)] {
            d.dither(dens);
            d.disc(cx, cy, r, c);
        }
        d.dither(16);
        let t = self.t;
        let scan = ((t * 77) >> 8) % (H + 60) - 30;
        let slip = ((t / 6) as u32).wrapping_mul(131);
        let mut g = Rng(seed(3));
        for i in 0..PARTS {
            let r = 4 + i32::from(tab::POW75[g.below(256) as usize]);
            let arm = if i % 2 == 0 { 0 } else { 128 };
            let span = 5 + ((r * 26) >> 8);
            let th0 = arm + ((r * 573) >> 8) + (((g.next() & 255) as i32 * (2 * span + 1)) >> 8) - span;
            let b = 102 + (((g.next() & 255) as i32 * 154) >> 8);
            let a = th0 + ((t * i32::from(TWIST_SPEED[(r & 127) as usize])) >> 8);
            let (x0, y0) = ((cos(a) * r) >> 7, ((sin(a) * r) >> 7) * 45 / 100);
            let (mut x, y) = (cx + ((x0 * 240 + y0 * 88) >> 8), cy + ((y0 * 240 - x0 * 88) >> 8));
            if y & 3 == 0 {
                continue;
            }
            if hash(slip ^ y as u32).is_multiple_of(50) {
                x += 2;
            }
            let alpha = ((125 - r).max(0) * 205 / 125) * b / 256 + 40;
            let c = if (y - scan).abs() < 2 {
                CORE
            } else if r < 12 {
                MAGENTA
            } else if r > 85 {
                if alpha > 90 { CYAN } else { CYAN_DIM }
            } else {
                A + (alpha * 5 / 200).min(4) as u8
            };
            if b > 249 && r > 20 {
                d.hline(x, x + 2, y, if r < 60 { MAGENTA } else { CYAN });
            } else {
                d.px(x, y, c);
            }
        }
    }

    /// HAMMER: lo stesso bagliore di PADD, che vira al magenta, e gli stessi asteroidi: il bordo nel
    /// colore del pilota (scuro come in PADD, sotto le cifre dei punteggi), l'ombra in acciaio e un faro
    /// di miniera che lampeggia sulle rocce grandi (ciano o arancio).
    fn hammer77(&mut self, d: &mut Pen) {
        for (k, row) in tab::GLOW.iter().enumerate() {
            d.dither(2 * (k as u32 % 8 + 1));
            let c = if k < 8 { SKY_LOW } else { A + 1 };
            for (y, &x0) in row.iter().enumerate() {
                if (x0 as i32) < W {
                    d.hline(x0 as i32, W, y as i32, c);
                }
            }
        }
        d.dither(16);
        stars(d, self.t, 41, 2, None);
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
            d.poly(&pts[..n], A + 3);
            d.poly(&shade[..n], if o.far { SKY } else { STEEL });
            // il faro: 0,3 s ogni 1,2 s
            if o.r > 6 && (self.t + o.id as i32 * 17) % 72 < 18 {
                d.px(x - o.r * 35 / 100, y - o.r / 10, if o.far { CYAN } else { X });
            }
        }
    }

    /// TITAN: lo stesso pianeta di PADD con le bande nel colore del pilota e le scure verso il magenta,
    /// la notte indaco (non nera) con le luci delle città, un orizzonte al neon (una riga ciano sul
    /// bordo e una magenta appena sopra) e la luna in cromo.
    fn titan77(&mut self, d: &mut Pen) {
        // colore per (fascia, luce 0-6): fascia chiara, media (il colore del tema), scura
        const IDX: [[u8; 7]; 3] = [[SKY, A, A + 1, A + 2, A + 3, A + 4, A + 4], [SKY, SKY_LOW, A, X, X, X, X], [SKY, SKY, SKY_LOW, SKY_LOW, A, A, A + 1]];
        let (cx, cy, r) = (W * 42 / 100, H + 215, 270);
        let inside = |x: i32, y: i32| (x - cx) * (x - cx) + (y - cy) * (y - cy) < r * r;
        let drift = (self.t * 43) >> 8;
        let mut colors = [0u8; 32];
        for (base, row) in IDX.iter().enumerate() {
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
        // luci delle città sul lato in ombra (a destra), che girano con il pianeta: latitudine in
        // 256esimi di giro fra 38 e 63 (le righe sullo schermo), longitudine che scorre
        let spin = (self.t * 14) >> 10;
        for i in 0..40u32 {
            let h = hash(i * 13 + 977);
            let (lat, lon) = (38 + (h % 26) as i32, ((h >> 8) & 255) as i32 + spin);
            let (cl, sl) = (cos(lat), sin(lat));
            let (nx, nz) = ((cl * sin(lon)) >> 7, (cl * cos(lon)) >> 7);
            // nz > 0 (davanti) e poca luce: L = (-0,46, -0,76, 0,51), qui in 128esimi con ny = -sl
            let light = -59 * nx + 98 * sl + 65 * nz;
            if nz <= 0 || light > 1700 {
                continue;
            }
            let (x, y) = (cx + nx * r / 128, cy - sl * r / 128);
            if (h >> 16).is_multiple_of(3) &&((self.t >> 3) + i as i32) % 5 != 0 {
                d.px(x, y, CORE);
            } else {
                d.px(x, y, CYAN);
            }
        }
        // orizzonte al neon: il bordo del pianeta a tratti di 16 pixel
        let edge = |x: i32| cy - isqrt(r * r - (x - cx) * (x - cx));
        let mut x = cx - 163;
        while x < cx + 163 {
            let x1 = (x + 16).min(cx + 163);
            d.line((x, edge(x) - 1), (x1, edge(x1) - 1), MAGENTA);
            d.line((x, edge(x)), (x1, edge(x1)), CYAN);
            x = x1;
        }
        stars(d, self.t, 65, 1, Some((cx, cy, r)));
        let a = (self.t * 31) >> 8;
        let (mx, my) = (cx + ((cos(a) * 300) >> 7), 150 + ((sin(a) * 22) >> 7));
        if sin(a) > 0 || !inside(mx, my) {
            for (k, &c) in tab::MOON.iter().enumerate() {
                // la luna di PADD (colori 0, 1, 2 e 12) in cromo e ciano
                let c = match c {
                    255 => continue,
                    0 => 0,
                    1 => STEEL,
                    2 => CYAN_DIM,
                    _ => CORE,
                };
                d.px(mx - 5 + k as i32 % 11, my - 5 + k as i32 / 11, c);
            }
        }
    }

    /// BLASTER: le stesse navi di PADD in cromo scuro, con lo spigolo, le finestre e il motore nel
    /// colore del pilota, una fascia magenta lungo il fianco e la luce di prua magenta.
    fn blaster77(&mut self, d: &mut Pen) {
        stars(d, self.t, 65, 4, None);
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
                ship(self.t, &o, d);
            }
        }
    }

    /// RUSH: le stesse scie di PADD, a turno ciano, magenta e nel colore del pilota, le vicine larghe
    /// due pixel con l'anima chiara; al centro il punto di fuga che pulsa.
    fn rush77(&mut self, d: &mut Pen) {
        let (cx, cy) = (W / 2, H / 2);
        let mut g = Rng(seed(5));
        for i in 0..STREAKS {
            let (a, ph, sp, w) = (g.below(256), g.below(65536), g.below(256), g.below(256));
            let u = (ph + self.t * (98 + sp * 118 / 255)) & 0xFFFF;
            let uu = ((u as u32 * u as u32) >> 16) as i32;
            let (dist, len) = (10 + ((uu * 300) >> 16), 2 + ((uu * 70) >> 16));
            let (ca, sa) = (cos(a), sin(a) * 62 / 100);
            let p0 = (cx + ((ca * dist) >> 7), cy + ((sa * dist) >> 7));
            let back = (dist - len).max(0);
            let p1 = (cx + ((ca * back) >> 7), cy + ((sa * back) >> 7));
            let alpha = u >> 9;
            if alpha < 15 {
                continue;
            }
            let step = ((alpha - 15) * 3 / 113).min(2) as usize;
            let c = match i % 3 {
                0 => [CYAN_DEEP, CYAN_DIM, CYAN][step],
                1 => [SKY_LOW, X, MAGENTA][step],
                _ if alpha > 100 && w > 128 => A_LIGHT,
                _ => A + ((alpha - 15) * 5 / 113).min(4) as u8,
            };
            d.line(p0, p1, c);
            if u > 0xC000 {
                d.line((p0.0, p0.1 + 1), (p1.0, p1.1 + 1), CORE);
            }
        }
        let c = if sin((self.t * 51) >> 8) > 0 { CORE } else { CYAN_DIM };
        d.hline(cx - 1, cx + 2, cy, c);
        d.px(cx, cy - 1, c);
        d.px(cx, cy + 1, c);
    }

    /// GUARDIAN: lo stesso scudo di PADD con l'onda lenta e le onde dei colpi; i bordi nel colore del
    /// pilota, le celle accese con un velo ciano, il colmo dell'onda bianco-ciano e qualche cella che
    /// mostra per un attimo tre punti di dati.
    fn guardian77(&mut self, r: &Regs, d: &mut Pen) {
        let w46 = r.w[46];
        let hits = field(w46, 17, 4);
        if hits != self.hits {
            self.hits = hits;
            let x = if field(w46, 28, 1) != 0 { 24 } else { W - 24 };
            self.ripples.rotate_right(1);
            self.ripples[0] = [x, 2 * field(w46, 21, 7) as i32 + 1, self.t];
        }
        let r0 = (self.t * 7 / 6) % (W + 400) - 200;
        let tick = (self.t / 20) as u32;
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
                    let fill = [X, X, A][level - 2];
                    for yy in -10i32..=10 {
                        let hw = if yy.abs() <= 5 { 9 } else { 9 * (10 - yy.abs()) / 5 };
                        d.hline(x - hw, x + hw + 1, y + yy, fill);
                    }
                }
                const V: [(i32, i32); 6] = [(9, 5), (0, 10), (-9, 5), (-9, -5), (0, -10), (9, -5)];
                let c = [A + 1, A + 2, A + 3, A + 4, CORE][level];
                for k in 0..6 {
                    let (p, q) = (V[k], V[(k + 1) % 6]);
                    d.line((x + p.0, y + p.1), (x + q.0, y + q.1), c);
                }
                let cell = ((row + 2) as u32).wrapping_mul(977) ^ ((col + 2) as u32).wrapping_mul(131);
                if hash(cell ^ tick.wrapping_mul(7_919)) % 100 < 6 {
                    d.px(x - 3, y, CYAN);
                    d.px(x, y, CORE);
                    d.px(x + 3, y, CYAN);
                }
            }
        }
    }

    /// OMEGA: la stessa neve di PADD nel colore della forma, con granelli ciano e magenta, e una banda
    /// che scorre piano come in un televisore fuori sintonia; nei guasti le strisce spostate hanno i
    /// bordi sdoppiati in ciano e magenta.
    fn omega77(&mut self, r: &Regs, d: &mut Pen) {
        stars(d, self.t, 36, 7, None);
        let morph_age = field(r.w[45], 15, 8) as i32;
        let morph = morph_age < 27;
        let t = self.t;
        let on = if !morph {
            4
        } else if (11..17).contains(&morph_age) {
            0
        } else if (t / 3) & 1 == 1 {
            1
        } else {
            3
        };
        if on > 0 {
            let roll = ((t * 60) >> 8) % (H + 20) - 10;
            d.dither(4);
            d.rect(0, roll, W, 8, SKY_LOW);
            d.dither(16);
        }
        let frame = t as u32;
        if on > 0 {
            for k in 0..826u32 {
                let h = hash(frame.wrapping_mul(9_973).wrapping_add(k));
                let (x, y) = ((h % W as u32) as i32, ((h >> 9) % H as u32) as i32);
                let l = (((h >> 16) & 255) as i32 * (15 + 13 * on)) >> 8;
                if l < 15 {
                    continue;
                }
                let c = match h >> 24 {
                    0..128 => {
                        if l < 36 {
                            A
                        } else if l < 56 {
                            A + 1
                        } else {
                            A + 2
                        }
                    }
                    128..179 => {
                        if l < 56 { CYAN_DEEP } else { CYAN_DIM }
                    }
                    179..230 => {
                        if l < 56 { SKY_LOW } else { X }
                    }
                    _ => STEEL,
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
                d.rect(dx, y, W, hh, A);
                d.hline(dx - 2, W, y, CYAN);
                d.hline(dx + 2, W, y + hh - 1, MAGENTA);
            }
            for k in 0..if morph { 10 } else { 5 } {
                let h = hash(seed.wrapping_add(1000 + k * 5));
                let (x, y) = ((h % W as u32) as i32, ((h >> 9) % H as u32) as i32);
                let (w, hh) = (4 + ((h >> 18) % 24) as i32, 1 + ((h >> 23) % 2) as i32);
                d.rect(x, y, w, hh, [A + 4, CYAN, MAGENTA, CORE][(h & 3) as usize]);
            }
        }
    }
}

/// Il cielo: indaco pieno in alto che sfuma a retino nel nero fino a metà schermo, e un velo magenta
/// a retino sopra le tribune. Copre tutto lo schermo (al posto della pulizia del banco).
fn sky(d: &mut Pen) {
    d.p.write(map::BG_CLEAR, 0);
    for y in 0..150 {
        d.dither(if y < 40 { 16 } else { ((150 - y) * 16 / 110) as u32 });
        d.hline(0, W, y, SKY);
    }
    for y in 209..H {
        d.dither((((y - 190) * 32 / 50 - 12).min(16)) as u32);
        d.hline(0, W, y, SKY_LOW);
    }
    d.dither(16);
}

/// Stelle come `Pen::stars` di PADD (stesse posizioni e scintillio), nei colori della notte 77: le
/// deboli in acciaio, le altre bianco-ciano, una su cinque ciano e una magenta; le grandi con una
/// piccola croce in acciaio.
fn stars(d: &mut Pen, t: i32, n: u32, salt: u32, hole: Option<(i32, i32, i32)>) {
    for i in 0..n {
        let h = hash(i * 3 + 1 + salt * 7919);
        let h2 = hash(h);
        let (x, y) = ((h % W as u32) as i32, ((h >> 9) % H as u32) as i32);
        if hole.is_some_and(|(cx, cy, r)| (x - cx) * (x - cx) + (y - cy) * (y - cy) < r * r) {
            continue;
        }
        let b = 38 + (h2 % 155) as i32;
        let a = (b * (192 + (sin((h2 >> 8) as i32 + ((t * 226) >> 8)) >> 1))) >> 8;
        let c = if a < 77 {
            STEEL
        } else {
            match i % 5 {
                0 => if a < 128 { CYAN_DIM } else { CYAN },
                1 => MAGENTA,
                _ => if a < 128 { STEEL } else { CORE },
            }
        };
        d.px(x, y, c);
        if (h2 >> 16) % 100 < 6 {
            d.px(x - 1, y, STEEL);
            d.px(x + 1, y, STEEL);
            d.px(x, y - 1, STEEL);
            d.px(x, y + 1, STEEL);
        }
    }
}

/// Un punto della nervatura `k` della cupola (0-3: due a sinistra, due a destra) a `u` 256esimi (0 in
/// basso, 256 in alto), come `rib` del PC.
fn rib(k: usize, u: i32) -> (i32, i32) {
    let (x0, x1, bend) = [(-6, 40, -14), (-30, 92, -30), (W + 6, W - 40, 14), (W + 30, W - 92, 30)][k];
    let x = x0 + (((x1 - x0) * u * u) >> 16) + ((bend * 2 * u * (256 - u)) >> 16);
    (x, H + 6 - ((u * (H + 26)) >> 8))
}

/// La cupola di vetro: quattro nervature in acciaio con il bordo nero, luci ciano che salgono e un
/// tratto magenta che ogni tanto corre lungo il vetro, come `draw_dome` del PC.
fn dome(t: i32, d: &mut Pen) {
    const N: i32 = 14;
    for k in 0..4 {
        let side = if k < 2 { 1 } else { -1 };
        let mut p = rib(k, 0);
        for i in 1..=N {
            let q = rib(k, i * 256 / N);
            d.line((p.0 + side, p.1), (q.0 + side, q.1), 0);
            d.line(p, q, STEEL);
            p = q;
        }
        for j in 0..3 {
            let u = (((t * 76) >> 8) + j * 85 + k as i32 * 44) & 255;
            let (x, y) = rib(k, u);
            let blink = ((t / 30 + k as i32) + j) % 4 == 0;
            d.hline(x, x + 2, y, if blink { CYAN } else { CYAN_DIM });
        }
        let sweep = ((((t * 273) >> 8) + k as i32 * 79) & 255) * 3;
        if sweep < 256 {
            d.line(rib(k, sweep), rib(k, (sweep + 15).min(256)), MAGENTA);
        }
    }
}

/// Una nave come `draw_ship` di bg.rs, nei toni 77: ponte in acciaio, coperta in cromo, fianco indaco,
/// poppa nera; spigoli, finestre e motore nel colore del pilota, la fascia della livrea e la luce di
/// prua in magenta (le lontane più scure).
fn ship(t: i32, o: &Obj, d: &mut Pen) {
    let (x, y, len, h) = (o.x >> 8, o.y >> 8, o.r, o.h);
    let depth = h * if o.far { 9 } else { 11 };
    let dd = ((depth * 7 + 50) / 100, -((depth * 55 + 500) / 1000));
    let bl = (len * 9 + 5) / 10;
    let tip = (x, y + (h * 55 + 50) / 100);
    let (a, b, c, e) = ((x + bl, y), (x + len, y), (x + len, y + h), (x + bl, y + h));
    let dp = |p: (i32, i32)| (p.0 + dd.0, p.1 + dd.1);
    d.poly(&[tip, a, dp(a), dp(tip)], STEEL);
    d.poly(&[a, b, dp(b), dp(a)], X);
    d.poly(&[tip, a, b, c, e], SKY);
    d.poly(&[b, dp(b), dp(c), c], 0);
    let (near, back) = if o.far { (A + 1, A) } else { (A + 3, A + 1) };
    d.line(tip, a, near);
    d.line(a, b, near);
    d.line(dp(tip), dp(a), back);
    d.line(dp(a), dp(b), back);
    d.hline(x + bl * 4 / 10, x + len - 1, tip.1, if o.far { SKY_LOW } else { MAGENTA });
    let win = if o.far { A + 3 } else { A_LIGHT };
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
    let stern = |off: i32| [(b.0 + off, b.1 + 1), (b.0 + dd.0 + off, b.1 + dd.1 + 1), (c.0 + dd.0 + off, c.1 + dd.1 - 1), (c.0 + off, c.1 - 1)];
    const TRAIL: [[u8; 8]; 2] = [[A + 2, A + 2, A + 1, A + 1, A + 1, A, A, 0], [A + 1, A, A, A, A, 0, 0, 0]];
    for j in (1..=8).rev() {
        let col = TRAIL[o.far as usize][j as usize - 1];
        if col != 0 {
            d.poly(&stern(j), col);
        }
    }
    d.poly(&stern(0), if o.far { A + 3 } else { A_LIGHT });
    if (t + o.id as i32 * 37) % 96 < 9 {
        d.px(tip.0, tip.1 - 1, MAGENTA);
    }
}
