//! Tribune e vetro (menu VIDEO, STANDS & GLASS) nelle partite con lo sfondo dell'avversario: il
//! campo è una lastra di vetro nello spazio e sotto, lungo il bordo in basso, galleggiano due navi
//! tribuna col pubblico.
//! - Le navi: scafo, ponti col pubblico (alieni e caschi; quella di destra coi colori
//!   dell'avversario), ponte di comando al centro verso il campo, paraurti a strisce gialle e nere ai
//!   due lati con le luci di posizione (rossa a sinistra, verde a destra), un varco in mezzo per la
//!   mezzeria.
//! - Derivano piano, ognuna per conto suo, e i razzi di manovra sugli angoli e verso il campo
//!   sparano piccoli sbuffi per tenerle in posizione (e lontane l'una dall'altra).
//! - A ogni punto la ola parte dal lato di chi ha segnato, con i flash e i razzi tutti insieme.
//! - Il vetro: il riflesso degli oggetti (`Renderer::begin_ghost`, nella partita).
//!
//! In stile Neo Geo: niente trasparenze, solo colori pieni (aloni e riflesso a retino a scacchi).
//! Tutto a numeri interi e per pixel (`Now::pixel`): il colore di un pixel dipende solo dal frame (a
//! 60 Hz), dal punto segnato e dalla posizione, esattamente come in `mister/rtl/stands_render.v`,
//! che fa lo stesso conto nel core MiSTer. Il PC disegna così una striscia in fondo al campo e la
//! posa come immagine. Solo grafica: la partita resta identica tick per tick.

use std::cell::RefCell;

use macroquad::prelude::*;

pub type Rgb8 = [u8; 3];

/// Righe dello schermo arcade, e quante ne occupano in fondo le tribune (con l'ondeggiare e gli
/// sbuffi verso il campo).
const H: i32 = 240;
pub const STRIP: i32 = 44;
/// Spazio del paraurti alle estremità delle navi.
const END: i32 = 6;

// Colori, gli stessi di stands_render.v. Quelli dello scafo sono già un po' più freddi e scuri del
// campo: le navi stanno sotto il vetro.
const HULL: Rgb8 = [30, 35, 53];
const HULL_HI: Rgb8 = [34, 40, 61];
const DECK: Rgb8 = [22, 26, 41];
const RAIL: Rgb8 = [64, 74, 105];
const RAIL_DIM: Rgb8 = [43, 49, 70];
const EDGE: Rgb8 = [104, 118, 159];
const EDGE_DIM: Rgb8 = [78, 88, 119];
const EDGE_MID: Rgb8 = [99, 112, 151];
const STRIPE_Y: Rgb8 = [191, 164, 42];
const STRIPE_K: Rgb8 = [23, 24, 32];
const BUMP_HI: Rgb8 = [69, 79, 113];
const BUMP_LO: Rgb8 = [53, 61, 87];
const POD: Rgb8 = [83, 93, 127];
const POD_LO: Rgb8 = [67, 74, 102];
const NOZZLE: Rgb8 = [30, 34, 49];
const WINDOW: Rgb8 = [255, 220, 140];
const WINDOW_OFF: Rgb8 = [140, 121, 77];
const RED: Rgb8 = [255, 58, 58];
const GREEN: Rgb8 = [58, 255, 106];
const WHITE: Rgb8 = [255, 255, 255];
const FLASH_GRAY: Rgb8 = [150, 152, 164];
const SKIN: Rgb8 = [230, 190, 150];
const FAN_WHITE: Rgb8 = [225, 232, 255];
/// Maglie e teste viste dall'alto: alieni di tutti i colori e qualche casco.
const SHIRTS: [Rgb8; 8] = [
    [200, 60, 60],
    [220, 190, 60],
    [80, 170, 80],
    [140, 80, 190],
    [210, 120, 50],
    [90, 140, 230],
    [200, 205, 220],
    [220, 110, 160],
];
const HEADS: [Rgb8; 8] = [
    [110, 210, 110],
    [170, 120, 230],
    [120, 180, 240],
    [200, 205, 220],
    [240, 150, 70],
    [235, 240, 250],
    [235, 240, 250],
    [90, 60, 40],
];

/// Dopo un punto (frame a 60 Hz): la ola dura `WAVE_FRAMES` e corre di `WAVE_SPEED` pixel a
/// frame; flash e razzi tutti insieme durano `BURST_FRAMES`.
const WAVE_FRAMES: u32 = 150;
const WAVE_SPEED: i32 = 5;
const BURST_FRAMES: u32 = 78;

/// Mescolamento a 16 bit (xorshift), lo stesso di stands_render.v: pubblico, flash e razzi a caso.
pub fn mix16(x: u32) -> u32 {
    let mut h = (x ^ 0xA5C3) & 0xFFFF;
    h ^= (h << 7) & 0xFFFF;
    h ^= h >> 9;
    h ^= (h << 8) & 0xFFFF;
    h ^= h >> 3;
    h
}

/// `c` per `k16` sedicesimi, fino a 255.
fn scale(c: Rgb8, k16: u32) -> Rgb8 {
    c.map(|v| ((u32::from(v) * k16) >> 4).min(255) as u8)
}

/// Fasi a 64 passi (seno): -1, 0 o 1 pixel di deriva, e quando la nave va verso il lato positivo
/// o negativo abbastanza da accendere i razzi.
fn bob(p: u32) -> i32 {
    match p {
        5..=27 => 1,
        37..=59 => -1,
        _ => 0,
    }
}
fn sway(p: u32) -> i32 {
    match p {
        4..=28 => 1,
        36..=60 => -1,
        _ => 0,
    }
}
fn going_pos(p: u32) -> bool {
    (2..=13).contains(&p)
}
fn going_neg(p: u32) -> bool {
    (34..=45).contains(&p)
}
/// Luci di bordo: un'onda lenta, quattro livelli (sedicesimi).
fn glow16(p: u32) -> u32 {
    match p {
        0..=3 | 61..=63 => 16,
        4 | 60 => 12,
        5 | 6 | 58 | 59 => 10,
        _ => 8,
    }
}

/// Una nave tribuna: estremità sinistra, larghezza, profondità (righe dal bordo in basso), le fasi
/// e i tempi suoi.
struct Ship {
    x: i32,
    w: i32,
    h: i32,
    fans: bool,
    id: u32,
    bob_off: u32,
    sway_off: u32,
    nav_off: u32,
    beacon_off: u32,
}

/// Le due navi su un campo largo `wa` pixel arcade (320 sul MiSTer): un varco in mezzo per la
/// mezzeria, più corte se il campo è stretto.
fn layout(wa: i32) -> [Ship; 2] {
    let cx = wa / 2;
    let wl = 174.min(cx - 25);
    let wr = 172.min(cx - 27);
    [
        Ship { x: cx - 15 - wl, w: wl, h: 22, fans: false, id: 0, bob_off: 41722, sway_off: 5393, nav_off: 0, beacon_off: 72 },
        Ship { x: cx + 17, w: wr, h: 26, fans: true, id: 1, bob_off: 13559, sway_off: 23052, nav_off: 31, beacon_off: 23 },
    ]
}

/// Una nave in questo frame.
struct ShipNow {
    x0: i32,
    w: i32,
    h: i32,
    bob: i32,
    rows: i32,
    mid: i32,
    bw: i32,
    pods_x: [i32; 2],
    fans: bool,
    id: u32,
    /// razzi accesi (già a scatti) e lunghezza degli sbuffi: angoli a sinistra (riga 1, h-5), a
    /// destra (riga 1, h-5), verso il campo (22% e 78%)
    fire: [bool; 6],
    len: [i32; 6],
    strobe: bool,
    beacon: bool,
}

/// Un frame delle tribune: tutto quello che serve per sapere il colore di ogni pixel.
pub struct Now {
    wa: i32,
    ships: [ShipNow; 2],
    acc: Rgb8,
    k16: u32,
    /// dopo un punto: frame dall'inizio e lato da cui parte la ola (true: da sinistra)
    wave: Option<(u32, bool)>,
    burst: bool,
    alive: u32,
    lit: u32,
    flash_mix: u32,
    glow_base: u32,
}

impl Now {
    /// Il frame `f` (a 60 Hz) su un campo largo `wa`, col colore dell'avversario `acc` e la
    /// luminosità `k16` (sedicesimi); `point`: frame e lato dell'ultimo punto.
    pub fn new(wa: i32, f: u32, point: Option<(u32, bool)>, acc: Rgb8, k16: u32) -> Self {
        let wave = point.map(|(f0, left)| (f.wrapping_sub(f0), left)).filter(|&(df, _)| df < WAVE_FRAMES);
        let burst = wave.is_some_and(|(df, _)| df < BURST_FRAMES);
        let ships = layout(wa).map(|s| {
            let pb = (f.wrapping_mul(124).wrapping_add(s.bob_off) & 0xFFFF) >> 10;
            let ps = (f.wrapping_mul(76).wrapping_add(s.sway_off) & 0xFFFF) >> 10;
            let mut fire = [false; 6];
            let mut len = [0; 6];
            for (pod, (on, l)) in fire.iter_mut().zip(len.iter_mut()).enumerate() {
                let pid = s.id * 6 + pod as u32;
                // angoli a sinistra quando la nave va a sinistra, a destra quando va a destra; verso
                // il campo (in su) quando sale
                let drift = match pod {
                    0 | 1 => going_neg(ps),
                    2 | 3 => going_pos(ps),
                    _ => going_neg(pb),
                };
                let settle = (f.wrapping_mul(228).wrapping_add(pid * 10923) & 0xFFFF) < 2390;
                let shake = burst && mix16(f ^ (pid << 11)) < 19661;
                let blink = !(f / 3 + pid).is_multiple_of(3);
                *on = (drift || settle || shake) && blink;
                *l = 3 + ((f / 5 + pid) & 1) as i32;
            }
            let nav = f.wrapping_add(s.nav_off) % 96;
            ShipNow {
                x0: s.x + sway(ps),
                w: s.w,
                h: s.h,
                bob: bob(pb),
                rows: (s.h - 5) / 5,
                mid: (s.w + 1) / 2,
                bw: 14.min(s.w / 6),
                pods_x: [(s.w * 22 + 50) / 100, (s.w * 78 + 50) / 100],
                fans: s.fans,
                id: s.id,
                fire,
                len,
                strobe: nav < 4 || (11..15).contains(&nav),
                beacon: f.wrapping_add(s.beacon_off) % 81 < 27,
            }
        });
        Self {
            wa,
            ships,
            acc,
            k16,
            wave,
            burst,
            alive: (f / 36) % 31,
            lit: (f / 54) % 4,
            flash_mix: mix16(f / 6),
            glow_base: f.wrapping_mul(87),
        }
    }

    /// Colore del pixel arcade (x, y), o None dove non ci sono tribune.
    pub fn pixel(&self, x: i32, y: i32) -> Option<Rgb8> {
        let s = &self.ships[usize::from(x >= self.wa / 2)];
        let v = H - 1 - y + s.bob;
        let rel = x - s.x0;
        if v < -2 || v > s.h + 10 || rel < -10 || rel > s.w + 9 {
            return None;
        }
        self.layers(s, x, y, rel, v).map(|c| scale(c, self.k16))
    }

    /// I livelli dall'alto in basso: il primo che copre il pixel ne dà il colore.
    fn layers(&self, s: &ShipNow, x: i32, y: i32, rel: i32, v: i32) -> Option<Rgb8> {
        let (w, h) = (s.w, s.h);
        let chamf = |v: i32| if v > h - 3 { 2 * (v - (h - 3)) } else { 0 };
        let in_row = |v: i32| (-2..=h).contains(&v) && rel >= chamf(v) && rel <= w - 1 - chamf(v);
        if let Some(c) = self.crowd(s, rel, v) {
            return Some(c);
        }
        // fari rossi sugli spigoli
        if s.beacon && v == h - 4 && (rel == END + 1 || rel == w - END - 2) {
            return Some(RED);
        }
        // razzi verso il campo, poi quelli degli angoli (a destra sopra a sinistra); alone a scacchi
        let even = (x + y) & 1 == 0;
        for pod in [5, 4] {
            let px = s.pods_x[pod - 4];
            if s.fire[pod] {
                if rel == px && v > h + 2 && v <= h + 2 + s.len[pod] {
                    return Some(self.puff(v - h - 2, s.len[pod]));
                }
                let (ox, oy) = (rel - px, v - h - 4);
                if even && ox * ox + oy * oy <= 5 {
                    return Some(scale(self.acc, 6));
                }
            }
            if v == h + 1 && rel == px {
                return Some(POD);
            }
            if v == h + 1 && rel == px + 1 {
                return Some(POD_LO);
            }
            if v == h + 2 && rel == px {
                return Some(NOZZLE);
            }
        }
        for pod in [3, 2, 1, 0] {
            let right = pod >= 2;
            let pv = if pod % 2 == 0 { 1 } else { h - 5 };
            let (e, d) = if right { (w - 1, -1) } else { (0, 1) };
            let nozzle = e - 2 * d;
            if s.fire[pod] {
                let i = (nozzle - rel) * d;
                if v == pv && i >= 1 && i <= s.len[pod] {
                    return Some(self.puff(i, s.len[pod]));
                }
                let (ox, oy) = (rel - (e - 4 * d), v - pv);
                if even && ox * ox + oy * oy <= 5 {
                    return Some(scale(self.acc, 6));
                }
            }
            if rel == e - d && v == pv {
                return Some(POD);
            }
            if rel == e - d && v == pv + 1 {
                return Some(POD_LO);
            }
            if rel == nozzle && v == pv {
                return Some(NOZZLE);
            }
        }
        // luci di posizione: rossa a sinistra, verde a destra; due lampi bianchi di fila
        for (lx, c) in [(w - 3, GREEN), (2, RED)] {
            let (dx, dv) = (rel - lx, v - (h - 3));
            if dx == 0 && dv == 0 {
                return Some(if s.strobe { WHITE } else { c });
            }
            if s.strobe && dx.abs() + dv.abs() == 1 {
                return Some(FLASH_GRAY);
            }
        }
        // paraurti ai due lati: strisce gialle e nere, poi la testata di metallo
        if (-2..h).contains(&v) {
            let (l, r) = (chamf(v), w - 1 - chamf(v));
            let i = if rel >= l && rel < l + 4 {
                rel - l
            } else if rel <= r && rel > r - 4 {
                r - rel
            } else {
                -1
            };
            if i >= 0 {
                return Some(match i {
                    0 | 1 if ((v + i + 40) >> 1) & 1 == 1 => STRIPE_Y,
                    0 | 1 => STRIPE_K,
                    2 => BUMP_HI,
                    _ => BUMP_LO,
                });
            }
        }
        // luci di bordo verso il campo, nel colore dell'avversario, con un'onda lenta
        if v == h - 1 && rel >= 10 && rel <= w - 11 && (rel - 9) % 6 == 0 {
            let p = (((x as u32).wrapping_mul(145).wrapping_sub(self.glow_base) & 0xFFFF) >> 8) & 63;
            return Some(scale(self.acc, glow16(p)));
        }
        // bordo chiaro
        if in_row(v) && (v == h || rel == chamf(v) || rel == w - 1 - chamf(v)) {
            return Some(if v == h {
                EDGE
            } else if v < (h - 2) / 2 {
                EDGE_DIM
            } else {
                EDGE_MID
            });
        }
        // ponte di comando con le finestre accese
        let (mid, bw) = (s.mid, s.bw);
        if v == h + 2 && rel >= mid - bw + 3 && rel < mid + bw - 3 && (rel - (mid - bw + 3)) % 2 == 0 {
            let lit = !((x >> 1) as u32 + self.lit).is_multiple_of(4);
            return Some(if lit { WINDOW } else { WINDOW_OFF });
        }
        if v == h + 4 && rel >= mid - bw + 4 && rel <= mid + bw - 5 {
            return Some(EDGE);
        }
        if (h + 1..=h + 4).contains(&v) {
            let c = v - h - 1;
            if rel >= mid - bw + c && rel < mid + bw - c {
                return Some(HULL_HI);
            }
        }
        // scaletta in mezzo
        if (0..h - 2).contains(&v) && v % 2 == 0 && (rel == mid - 1 || rel == mid) {
            return Some(RAIL_DIM);
        }
        // ponti: una fascia per fila, il parapetto chiaro verso il campo
        for j in 0..s.rows {
            let inset = 6 + j * 2;
            let v0 = h - 7 - j * 5;
            if rel >= inset && rel <= w - 1 - inset {
                if (v0 - 1..=v0 + 2).contains(&v) {
                    return Some(DECK);
                }
                if v == v0 + 3 {
                    return Some(RAIL);
                }
            }
        }
        in_row(v).then_some(HULL)
    }

    /// Pixel `i` (da 1) di uno sbuffo lungo `len`: il primo è il colore dell'avversario schiarito.
    fn puff(&self, i: i32, len: i32) -> Rgb8 {
        match (i, len) {
            (1, _) => self.acc.map(|c| (((u32::from(c) * 37) >> 6) + 80) as u8),
            (2, 3) => scale(self.acc, 13),
            (2, _) => scale(self.acc, 14),
            (3, 3) => scale(self.acc, 8),
            (3, _) => scale(self.acc, 10),
            _ => scale(self.acc, 6),
        }
    }

    /// Il pubblico e i flash. Le file (j = 0 la più vicina al campo) sono alte 5 righe: maglia,
    /// testa e braccia di chi si alza stanno nelle 5 righe dalla maglia in su.
    fn crowd(&self, s: &ShipNow, rel: i32, v: i32) -> Option<Rgb8> {
        for j in 0..s.rows {
            let r = s.rows - 1 - j;
            let vb = s.h - 6 - j * 5;
            let dv = v - vb;
            if !(0..=4).contains(&dv) {
                continue;
            }
            let inset = 7 + j * 2;
            let q = rel - inset + 3;
            if q < 0 {
                return None;
            }
            let (sx, o) = (q / 3 - 1, q % 3);
            let n = (s.w - 2 * inset + 1) / 3;
            // la persona in questo posto (A) e in quello dopo (B, il suo braccio sinistro)
            let seats = [(sx + 1, o - 3), (sx, o)];
            let person = |k: i32| {
                if k < 0 || k >= n || (2 * (inset + 3 * k) - s.w).abs() < 6 {
                    return None;
                }
                let id = (s.id << 10) | ((r as u32) << 8) | k as u32;
                let h1 = mix16(mix16(id));
                (h1 >= 13107).then_some((id, h1))
            };
            for &(k, dx) in &seats {
                if let Some((id, h1)) = person(k) {
                    let hx = ((h1 >> 9) & 1) as i32;
                    let thr = if self.burst { 3000 } else { 94 };
                    if mix16(id ^ self.flash_mix) < thr {
                        if dx == hx && dv == 1 {
                            return Some(WHITE);
                        }
                        if (dx - hx).abs() + (dv - 1).abs() == 1 {
                            return Some(FLASH_GRAY);
                        }
                    }
                }
            }
            for &(k, dx) in &seats {
                let Some((_, h1)) = person(k) else { continue };
                let px = s.x0 + inset + 3 * k;
                let up = match self.wave {
                    Some((df, left)) => {
                        let run = WAVE_SPEED * df as i32;
                        let d = if left { run - px } else { px - (self.wa - run) };
                        if d > 0 && d < 18 {
                            2
                        } else if (18..34).contains(&d) {
                            1
                        } else {
                            0
                        }
                    }
                    None => i32::from((self.alive + ((h1 >> 10) & 31)).is_multiple_of(31)),
                };
                let kk = 13 + 2 * r as u32 + if up > 0 { 5 } else { 0 };
                let hx = ((h1 >> 9) & 1) as i32;
                if dv == up && (dx == 0 || dx == 1) {
                    let shirt = if s.fans {
                        match (h1 >> 3) & 3 {
                            1 => FAN_WHITE,
                            2 => self.acc.map(|c| c / 2),
                            _ => self.acc,
                        }
                    } else {
                        SHIRTS[((h1 >> 3) & 7) as usize]
                    };
                    return Some(scale(shirt, kk));
                }
                if dv == up + 1 && dx == hx {
                    return Some(scale(HEADS[((h1 >> 6) & 7) as usize], kk));
                }
                if up == 2 && dv == 4 && (dx == -1 || dx == 2) {
                    return Some(scale(SKIN, kk));
                }
            }
            return None;
        }
        None
    }
}

/// Le tribune di una partita: il tempo, l'ultimo punto e la striscia in fondo al campo.
pub struct Stands {
    t: f32,
    point: Option<(u32, bool)>,
    /// la striscia rifatta a ogni frame (qui si disegna con lo stato in sola lettura)
    strip: RefCell<(Image, Texture2D)>,
}

impl Stands {
    pub fn new() -> Self {
        let image = Image::gen_image_color(1, 1, BLANK);
        let texture = Texture2D::from_image(&image);
        Self { t: 0.0, point: None, strip: RefCell::new((image, texture)) }
    }

    /// Frame a 60 Hz dall'inizio della partita.
    fn frame(&self) -> u32 {
        (self.t * 60.0) as u32
    }

    pub fn update(&mut self, dt: f32) {
        self.t += dt;
    }

    /// Punto di chi gioca a sinistra (`left`) o a destra: la ola parte da quel lato.
    pub fn point(&mut self, left: bool) {
        self.point = Some((self.frame(), left));
    }

    /// Disegna le tribune sul campo di `w` x `h` unità, col colore dell'avversario `accent` e la
    /// luminosità `k` (0-1: più tenui nel bullet time, si spengono col campo a GAME OVER).
    pub fn draw(&self, w: f32, h: f32, accent: [u8; 3], k: f32) {
        let k16 = (k * 16.0).round().clamp(0.0, 16.0) as u32;
        let u = h / H as f32;
        let wa = (w / u).floor() as i32;
        if k16 == 0 || wa <= 0 {
            return;
        }
        let mut strip = self.strip.borrow_mut();
        let (image, texture) = &mut *strip;
        if i32::from(image.width) != wa {
            *image = Image::gen_image_color(wa as u16, STRIP as u16, BLANK);
            *texture = Texture2D::from_image(image);
            texture.set_filter(FilterMode::Nearest);
        }
        let now = Now::new(wa, self.frame(), self.point, accent, k16);
        let top = H - STRIP;
        for y in 0..STRIP {
            for x in 0..wa {
                let c = now.pixel(x, top + y).map_or(BLANK, |c| Color::from_rgba(c[0], c[1], c[2], 255));
                image.set_pixel(x as u32, y as u32, c);
            }
        }
        texture.update(image);
        draw_texture_ex(
            texture,
            0.0,
            top as f32 * u,
            macroquad::color::WHITE,
            DrawTextureParams { dest_size: Some(vec2(wa as f32 * u, STRIP as f32 * u)), ..Default::default() },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACC: Rgb8 = [60, 200, 220];

    #[test]
    fn the_stands_fit_the_mister_field_with_a_gap_for_the_centre_line() {
        let [l, r] = layout(320);
        assert_eq!((l.x, l.w, r.x, r.w), (10, 135, 177, 133));
        // varco libero intorno alla mezzeria anche con gli sbuffi (10 pixel oltre le estremità)
        assert!(l.x + l.w + 10 < 160 - 2 && r.x - 10 > 160 + 2);
    }

    #[test]
    fn a_point_lifts_the_crowd_from_the_scorer_side() {
        let changed = |now: &Now, calm: &Now| -> Vec<i32> {
            (0..320).filter(|&x| (H - STRIP..H).any(|y| now.pixel(x, y) != calm.pixel(x, y))).collect()
        };
        // nello stesso frame (stessi flash e razzi), la ola appena partita da sinistra e 10 frame
        // dopo, a 50 pixel dal bordo: cambia solo il pubblico a sinistra
        let start = Now::new(320, 1010, Some((1010, true)), ACC, 16);
        let now = Now::new(320, 1010, Some((1000, true)), ACC, 16);
        let xs = changed(&now, &start);
        assert!(!xs.is_empty() && xs.iter().all(|&x| x < 60), "{xs:?}");
    }

    /// Le tribune di un frame del simulatore del MiSTer (mister/sim/frames, st_*.ppm), per il
    /// confronto pixel per pixel: PADDWS_STANDS_REF="frame,colore,luce,punto,df,da_sinistra,file.ppm"
    /// con i numeri che stampa il simulatore (colore in esadecimale). Scrive file.ppm, 320x240.
    #[test]
    #[ignore]
    fn stands_reference() {
        let spec = std::env::var("PADDWS_STANDS_REF").expect("PADDWS_STANDS_REF");
        let p: Vec<&str> = spec.split(',').collect();
        let f: u32 = p[0].parse().unwrap();
        let acc = u32::from_str_radix(p[1], 16).unwrap();
        let acc = [(acc >> 16) as u8, (acc >> 8) as u8, acc as u8];
        let k16: u32 = p[2].parse().unwrap();
        let df: u32 = p[4].parse().unwrap();
        let point = (p[3] == "1").then(|| (f.wrapping_sub(df), p[5] == "1"));
        let now = Now::new(320, f, point, acc, k16);
        let mut out = b"P6\n320 240\n255\n".to_vec();
        for y in 0..240 {
            for x in 0..320 {
                out.extend(now.pixel(x, y).unwrap_or([0, 0, 0]));
            }
        }
        std::fs::write(p[6], out).unwrap();
    }

    #[test]
    fn the_colours_dim_with_the_field() {
        let dim = Now::new(320, 5, None, [255, 0, 0], 8);
        let full = Now::new(320, 5, None, [255, 0, 0], 16);
        for x in 0..320 {
            for y in H - STRIP..H {
                assert_eq!(dim.pixel(x, y), full.pixel(x, y).map(|c| scale(c, 8)));
            }
        }
    }
}
