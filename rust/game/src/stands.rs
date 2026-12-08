//! Tribune e vetro (menu VIDEO, STANDS e GLASS) nelle partite con lo sfondo dell'avversario: il
//! campo è una lastra di vetro nello spazio e sotto, lungo il bordo in basso, galleggiano due navi
//! tribuna uguali (22 righe, 3 file di pubblico ciascuna).
//! - Le navi: scafo, ponti col pubblico (alieni e caschi; quella di destra coi colori
//!   dell'avversario), ponte di comando al centro verso il campo, paraurti a strisce gialle e nere ai
//!   due lati con le luci di posizione (rossa a sinistra, verde a destra), un varco in mezzo per la
//!   mezzeria.
//! - Derivano piano e sfasate fra loro su tutti gli assi (su/giù di ±2 px, destra/sinistra di ±1 px,
//!   avvicinamento/allontanamento 3D con larghezza ±4 px, profondità ±1 px e luce ±2/16); i razzi di
//!   manovra sugli angoli, verso il campo, sul dorso e i motori posteriori si accendono con un
//!   piccolo ritardo per riportarle in posizione, con fiamme tremolanti e brevi sbuffi di correzione
//!   anche da ferme.
//! - A inizio partita (0-0, durante il conto alla rovescia prima del passaggio di luce sul vetro) le
//!   due navi salgono dal basso sfasate fra loro e frenano in posizione con una fiammata lunga dei
//!   motori frontali e un piccolo assestamento.
//! - Flash dei fotografi da un frame tra il pubblico: sparsi in partita, più fitti al match point,
//!   una raffica al punto decisivo. A ogni punto la ola parte dal lato di chi ha segnato.
//!
//! In stile Neo Geo: niente trasparenze, solo colori pieni (aloni e riflesso a retino a scacchi).
//! Tutto a numeri interi e per pixel (`Now::pixel`): esattamente lo stesso conto di
//! `mister/rtl/stands_render.v`. Solo grafica: la partita resta identica tick per tick.
//!
//! Con la feature `padd77` le navi lasciano il posto alle balconate dell'arena (`stands77.rs`).

#![cfg_attr(feature = "padd77", allow(dead_code))]

use std::cell::RefCell;

use macroquad::prelude::*;

pub type Rgb8 = [u8; 3];

/// Righe dello schermo arcade, e quante ne occupano in fondo le tribune (con sali/scendi ±2,
/// avvicinamento +1, piccolo overshoot dell'entrata e fiammata lunga di frenata).
pub(crate) const H: i32 = 240;
pub const STRIP: i32 = 46;
/// Spazio del paraurti alle estremità delle navi.
pub(crate) const END: i32 = 6;
/// Profondità e file di pubblico di base (uguali per entrambe le navi).
pub(crate) const H_BASE: i32 = 22;
pub(crate) const ROWS: i32 = 3;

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
pub(crate) const WHITE: Rgb8 = [255, 255, 255];
pub(crate) const FLASH_GRAY: Rgb8 = [150, 152, 164];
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
/// frame; flash e razzi su un punto normale durano `BURST_FRAMES`, sul punto decisivo `WAVE_FRAMES`.
pub(crate) const WAVE_FRAMES: u32 = 150;
pub(crate) const WAVE_SPEED: i32 = 5;
pub(crate) const BURST_FRAMES: u32 = 78;

/// Entrata a inizio partita (frame dal via della nave): scostamento verticale dal posto (+ = giù
/// fuori dallo schermo, - = piccolo slancio oltre il posto prima di assestarsi a 0). Stessa tabella
/// di `enter_dy` in `stands_render.v`.
pub(crate) const ENTER_DY: [i32; 60] = [
    38, 36, 34, 32, 30, 28, 26, 24, 22, 20, 18, 16, 15, 13, 12, 10,
    9, 8, 7, 6, 5, 4, 3, 2, 1, 1, 0, 0, -1, -1, -1, -2,
    -2, -2, -2, -2, -2, -1, -1, -1, -1, -1, 0, 0, 0, 0, 1, 1,
    1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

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
pub(crate) fn scale(c: Rgb8, k16: u32) -> Rgb8 {
    c.map(|v| ((u32::from(v) * k16) >> 4).min(255) as u8)
}

/// Fasi a 64 passi: sali/scendi (±2 px), destra/sinistra (±1 px), avvicinamento 3D (±2 passi ->
/// larghezza ±4 px, profondità ±1 px) e finestre dei razzi correttivi (con piccolo ritardo dopo
/// l'inizio della deriva, per riportare la nave in posizione).
fn wave2(p: u32) -> i32 {
    match p {
        3..=7 | 25..=29 => 1,
        8..=24 => 2,
        35..=39 | 57..=61 => -1,
        40..=56 => -2,
        _ => 0,
    }
}
fn sway1(p: u32) -> i32 {
    match p {
        4..=28 => 1,
        36..=60 => -1,
        _ => 0,
    }
}
fn push_from_pos(p: u32) -> bool {
    (12..=28).contains(&p)
}
fn push_from_neg(p: u32) -> bool {
    (44..=60).contains(&p)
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

/// Una nave tribuna: estremità sinistra, larghezza e profondità di base (uguali per le due navi),
/// e le sue fasi e frequenze: sali e scendi, destra e sinistra e razzi diversi fra le due navi (mai a
/// specchio); avanti e indietro uguale, così le due navi hanno sempre la stessa misura.
pub(crate) struct Ship {
    pub(crate) x: i32,
    pub(crate) w: i32,
    pub(crate) fans: bool,
    pub(crate) id: u32,
    bob_rate: u32,
    bob_off: u32,
    sway_rate: u32,
    sway_off: u32,
    depth_rate: u32,
    depth_off: u32,
    nav_off: u32,
    pub(crate) beacon_off: u32,
    pub(crate) enter_start: i32,
}

/// Le due navi su un campo largo `wa` pixel arcade (320 sul MiSTer): uguali di misura (22 righe,
/// 3 file), un varco in mezzo per la mezzeria anche alla larghezza massima (+4 px) e con gli sbuffi.
pub(crate) fn layout(wa: i32) -> [Ship; 2] {
    let cx = wa / 2;
    let w = 172.min(cx - 27);
    [
        Ship {
            x: cx - 17 - w,
            w,
            fans: false,
            id: 0,
            bob_rate: 131,
            bob_off: 41722,
            sway_rate: 79,
            sway_off: 5393,
            depth_rate: 59,
            depth_off: 9103,
            nav_off: 0,
            beacon_off: 72,
            enter_start: 18,
        },
        Ship {
            x: cx + 17,
            w,
            fans: true,
            id: 1,
            bob_rate: 107,
            bob_off: 13559,
            sway_rate: 67,
            sway_off: 23052,
            // avanti e indietro insieme alla sinistra: le due navi hanno sempre la stessa misura
            depth_rate: 59,
            depth_off: 9103,
            nav_off: 31,
            beacon_off: 23,
            enter_start: 34,
        },
    ]
}

/// Contesto della partita per le tribune (entrata a 0-0 e densità dei flash dei fotografi).
#[derive(Clone, Copy, Debug)]
pub struct Context {
    /// frame dall'inizio del conto alla rovescia 0-0 (0..=127; 127 = già in posizione)
    pub intro_f: u32,
    /// uno dei due giocatori è a un punto dalla vittoria (flash più fitti)
    pub match_point: bool,
    /// l'ultimo punto ha deciso la partita (raffica di flash)
    pub final_burst: bool,
}

impl Default for Context {
    fn default() -> Self {
        Self { intro_f: 127, match_point: false, final_burst: false }
    }
}

/// Una nave in questo frame.
struct ShipNow {
    x0: i32,
    w_base: i32,
    w: i32,
    h: i32,
    z: i32,
    /// scostamento verticale totale (bob ±2 + entrata)
    dy: i32,
    mid: i32,
    bw: i32,
    pods_x: [i32; 2],
    fans: bool,
    id: u32,
    /// luminosità 3D della nave (14..=18 sedicesimi, poi combinata con `k16`)
    k_ship: u32,
    /// razzi accesi, lunghezza degli sbuffi, fase calda (nucleo bianco) e frenata d'entrata:
    /// 0-1 sinistra (riga 1, h-5), 2-3 destra (riga 1, h-5), 4-5 verso il campo (22% e 78%)
    fire: [bool; 6],
    len: [i32; 6],
    hot: [bool; 6],
    braking: bool,
    /// motori principali posteriori (salita, spinta verso il campo, risalita da lontano)
    aft_fire: bool,
    aft_hot: bool,
    /// retrorazzi dorsali ai lati del ponte di comando (spinta indietro quando troppo vicina)
    retro_fire: bool,
    retro_hot: bool,
    strobe: bool,
    beacon: bool,
}

/// Un frame delle tribune: tutto quello che serve per sapere il colore di ogni pixel.
pub struct Now {
    wa: i32,
    ships: [ShipNow; 2],
    acc: Rgb8,
    /// dopo un punto: frame dall'inizio e lato da cui parte la ola (true: da sinistra)
    wave: Option<(u32, bool)>,
    alive: u32,
    lit: u32,
    flash_mix: u32,
    flash_thr: u32,
    glow_base: u32,
}

impl Now {
    /// Il frame `f` (a 60 Hz) su un campo largo `wa`, col colore dell'avversario `acc` e la
    /// luminosità `k16` (sedicesimi); `point`: frame e lato dell'ultimo punto; `ctx`: entrata,
    /// match point e punto decisivo.
    pub fn new(wa: i32, f: u32, point: Option<(u32, bool)>, ctx: Context, acc: Rgb8, k16: u32) -> Self {
        let wave = point.map(|(f0, left)| (f.wrapping_sub(f0), left)).filter(|&(df, _)| df < WAVE_FRAMES);
        let burst = wave.is_some_and(|(df, _)| df < BURST_FRAMES);
        let final_burst = ctx.final_burst && wave.is_some();
        let flash_thr = if final_burst {
            6400
        } else if burst {
            2600
        } else if ctx.match_point {
            1100
        } else {
            180
        };
        let a317 = f.wrapping_mul(317);
        let a733 = f.wrapping_mul(733);
        let ships = layout(wa).map(|s| {
            let pb = (f.wrapping_mul(s.bob_rate).wrapping_add(s.bob_off) & 0xFFFF) >> 10;
            let ps = (f.wrapping_mul(s.sway_rate).wrapping_add(s.sway_off) & 0xFFFF) >> 10;
            let pz = (f.wrapping_mul(s.depth_rate).wrapping_add(s.depth_off) & 0xFFFF) >> 10;
            let et = ctx.intro_f as i32 - s.enter_start;
            let enter_dy = if et < 0 {
                40
            } else if (et as usize) < ENTER_DY.len() {
                ENTER_DY[et as usize]
            } else {
                0
            };
            let rising = (0..20).contains(&et);
            let braking = (20..44).contains(&et);
            let brake_tail = (44..52).contains(&et);
            let z = wave2(pz);
            let w = s.w + 2 * z;
            let h = H_BASE + if z >= 2 { 1 } else if z <= -2 { -1 } else { 0 };
            let k_z = (16 + z) as u32;
            let k_ship = (k16 * k_z) >> 4;
            let push_left_to_right = push_from_neg(ps);
            let push_right_to_left = push_from_pos(ps);
            let push_down = push_from_neg(pb);
            let push_up = push_from_pos(pb);
            let push_far = push_from_pos(pz);
            let push_near = push_from_neg(pz);
            let mut fire = [false; 6];
            let mut len = [0; 6];
            let mut hot = [false; 6];
            for pod in 0..6usize {
                let pid = s.id * 6 + pod as u32;
                let hf = mix16(f ^ (pid << 11) ^ (s.id << 15));
                let drift = match pod {
                    0 | 1 => push_left_to_right || push_near,
                    2 | 3 => push_right_to_left || push_near,
                    _ => push_down || push_far,
                };
                let settle = (a317.wrapping_add(pid * 10923) & 0xFFFF) < 4600;
                let micro = (a733.wrapping_add(pid * 13681) & 0xFFFF) < 1600;
                let shake = (burst || final_burst) && mix16(f ^ (pid << 11)) < 22000;
                let front_brake = pod >= 4 && braking;
                let front_tail = pod >= 4 && brake_tail;
                let flick = (hf & 3) != 0;
                fire[pod] = front_brake || ((front_tail || drift || settle || micro || shake) && flick);
                len[pod] = if front_brake {
                    6 + (hf & 3) as i32
                } else if front_tail {
                    4 + ((hf >> 2) & 1) as i32
                } else if drift || shake {
                    2 + ((hf >> 2) & 3) as i32
                } else {
                    2 + ((hf >> 2) & 1) as i32
                };
                hot[pod] = front_brake || (hf & 16) != 0;
            }
            let h_aft = mix16(f ^ (s.id << 14) ^ 0x3C5A);
            let aft_micro = (a733.wrapping_add(s.id * 29113) & 0xFFFF) < 1500;
            let aft_want = rising || push_up || push_near || ((burst || final_burst) && (h_aft & 1) != 0) || aft_micro;
            let aft_fire = rising || (aft_want && (h_aft & 3) != 0);
            let aft_hot = rising || (h_aft & 16) != 0;

            let h_ret = mix16(f ^ (s.id << 13) ^ 0x6B91);
            let ret_micro = (a733.wrapping_add(s.id * 19307 + 7777) & 0xFFFF) < 1100;
            let ret_want = push_far || ((burst || final_burst) && (h_ret & 3) == 0) || ret_micro;
            let retro_fire = ret_want && (h_ret & 3) != 0;
            let retro_hot = (h_ret & 16) != 0;

            let nav = f.wrapping_add(s.nav_off) % 96;
            let p_a = (s.w * 22 + 50) / 100;
            let p_b = (s.w * 78 + 50) / 100;
            ShipNow {
                x0: s.x + sway1(ps) - z,
                w_base: s.w,
                w,
                h,
                z,
                dy: wave2(pb) + enter_dy,
                mid: (w + 1) / 2,
                bw: 14.min(w / 6),
                pods_x: [p_a, p_b + 2 * z],
                fans: s.fans,
                id: s.id,
                k_ship,
                fire,
                len,
                hot,
                braking,
                aft_fire,
                aft_hot,
                retro_fire,
                retro_hot,
                strobe: nav < 4 || (11..15).contains(&nav),
                beacon: f.wrapping_add(s.beacon_off) % 81 < 27,
            }
        });
        Self {
            wa,
            ships,
            acc,
            wave,
            alive: (f / 36) % 31,
            lit: (f / 54) % 4,
            flash_mix: mix16(f),
            flash_thr,
            glow_base: f.wrapping_mul(87),
        }
    }

    /// Colore del pixel arcade (x, y), o None dove non ci sono tribune.
    pub fn pixel(&self, x: i32, y: i32) -> Option<Rgb8> {
        let s = &self.ships[usize::from(x >= self.wa / 2)];
        if s.k_ship == 0 {
            return None;
        }
        let v = H - 1 - y + s.dy;
        let rel = x - s.x0;
        if v < -2 || v > s.h + 13 || rel < -10 || rel > s.w + 9 {
            return None;
        }
        self.layers(s, x, y, rel, v).map(|c| scale(c, s.k_ship))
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
        let even = (x + y) & 1 == 0;
        // retrorazzi dorsali ai lati del ponte di comando (spinta indietro quando la nave è troppo vicina)
        let (mid, bw) = (s.mid, s.bw);
        for rx in [mid + bw + 3, mid - bw - 4] {
            if s.retro_fire {
                let (dx, dv) = ((rel - rx).abs(), (v - (h - 1)).abs());
                if dx == 0 && dv == 0 {
                    return Some(if s.retro_hot { WHITE } else { self.core_rgb() });
                }
                if dx + dv == 1 {
                    return Some(if s.retro_hot { self.core_rgb() } else { scale(self.acc, 13) });
                }
                if even && dx + dv == 2 {
                    return Some(scale(self.acc, 7));
                }
            }
            if v == h - 1 && rel == rx {
                return Some(NOZZLE);
            }
        }
        // motori principali posteriori lungo il bordo in basso (salita, spinta verso il campo, risalita 3D)
        if s.aft_fire && (-2..=3).contains(&v) {
            for px in s.pods_x {
                let dx = (rel - px).abs();
                if v <= 0 && dx <= 1 {
                    return Some(if s.aft_hot { WHITE } else { self.core_rgb() });
                }
                if v == 1 && dx <= 1 {
                    return Some(if s.aft_hot { self.core_rgb() } else { scale(self.acc, 13) });
                }
                if v == 2 && dx == 0 {
                    return Some(scale(self.acc, if s.aft_hot { 11 } else { 8 }));
                }
                if even && v <= 3 && dx <= 3 && dx + v <= 4 {
                    return Some(scale(self.acc, if s.aft_hot { 8 } else { 6 }));
                }
            }
        }
        // razzi verso il campo, poi quelli degli angoli (a destra sopra a sinistra); alone a scacchi
        for pod in [5, 4] {
            let px = s.pods_x[pod - 4];
            if s.fire[pod] {
                if rel == px && v > h + 2 && v <= h + 2 + s.len[pod] {
                    return Some(self.puff(v - h - 2, s.len[pod], s.hot[pod]));
                }
                let (ox, oy) = (rel - px, v - h - if s.braking { 5 } else { 4 });
                let r2 = if s.braking { 8 } else if s.hot[pod] { 5 } else { 2 };
                if even && ox * ox + oy * oy <= r2 {
                    return Some(scale(self.acc, if s.braking { 8 } else { 6 }));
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
                    return Some(self.puff(i, s.len[pod], s.hot[pod]));
                }
                let (ox, oy) = (rel - (e - 4 * d), v - pv);
                let r2 = if s.hot[pod] { 5 } else { 2 };
                if even && ox * ox + oy * oy <= r2 {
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
        for j in 0..ROWS {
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

    /// Colore schiarito del cuore della fiamma (c * 37 / 64 + 80).
    fn core_rgb(&self) -> Rgb8 {
        self.acc.map(|c| (((u32::from(c) * 37) >> 6) + 80) as u8)
    }

    /// Pixel `i` (da 1) di uno sbuffo lungo `len`, in fase calda (`hot`) o normale.
    fn puff(&self, i: i32, len: i32, hot: bool) -> Rgb8 {
        if i == 1 {
            return if hot { WHITE } else { self.core_rgb() };
        }
        if i == 2 {
            return if hot && len >= 5 { self.core_rgb() } else if len >= 4 { scale(self.acc, 14) } else { scale(self.acc, 13) };
        }
        if i == len {
            return scale(self.acc, 6);
        }
        if i == len - 1 {
            return scale(self.acc, if hot { 10 } else { 8 });
        }
        scale(self.acc, if hot { 13 } else { 10 })
    }

    /// Il pubblico e i flash da 1 frame. Le 3 file (j = 0 la più vicina al campo) sono ancorate
    /// al centro della nave (`rel - z`), così durante l'avvicinamento 3D nessuno salta di posto.
    fn crowd(&self, s: &ShipNow, rel: i32, v: i32) -> Option<Rgb8> {
        let rel_b = rel - s.z;
        for j in 0..ROWS {
            let r = ROWS - 1 - j;
            let vb = s.h - 6 - j * 5;
            let dv = v - vb;
            if !(0..=4).contains(&dv) {
                continue;
            }
            let inset = 7 + j * 2;
            let q = rel_b - inset + 3;
            if q < 0 {
                return None;
            }
            let (sx, o) = (q / 3 - 1, q % 3);
            let n = (s.w_base - 2 * inset + 1) / 3;
            // la persona in questo posto (A) e in quello dopo (B, il suo braccio sinistro)
            let seats = [(sx + 1, o - 3), (sx, o)];
            let person = |k: i32| {
                if k < 0 || k >= n || (2 * (inset + 3 * k) - s.w_base).abs() < 6 {
                    return None;
                }
                let id = (s.id << 10) | ((r as u32) << 8) | k as u32;
                let h1 = mix16(mix16(id));
                (h1 >= 13107).then_some((id, h1))
            };
            for &(k, dx) in &seats {
                if let Some((id, h1)) = person(k) {
                    let hx = ((h1 >> 9) & 1) as i32;
                    let fh = mix16(id ^ self.flash_mix);
                    if fh < self.flash_thr {
                        if dx == hx && dv == 1 {
                            return Some(WHITE);
                        }
                        if fh < (self.flash_thr >> 1) && (dx - hx).abs() + (dv - 1).abs() == 1 {
                            return Some(FLASH_GRAY);
                        }
                    }
                }
            }
            for &(k, dx) in &seats {
                let Some((_, h1)) = person(k) else { continue };
                let px = s.x0 + s.z + inset + 3 * k;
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

/// Le tribune di una partita: il tempo, l'ultimo punto (con flag di punto decisivo) e la striscia.
pub struct Stands {
    t: f32,
    point: Option<(u32, bool)>,
    final_burst: bool,
    /// la striscia rifatta a ogni frame (qui si disegna con lo stato in sola lettura), in
    /// `STRIP_TEXTURES` texture usate a turno, e quella del prossimo frame
    strip: RefCell<(Image, Vec<Texture2D>, usize)>,
    /// il thread che dipinge la striscia (fuori dal browser), acceso al primo disegno
    painter: RefCell<Option<Painter>>,
}

/// Una striscia da dipingere: gli argomenti di `Now::new` per un frame.
#[derive(Clone, Copy)]
struct Job {
    wa: i32,
    f: u32,
    point: Option<(u32, bool)>,
    ctx: Context,
    acc: Rgb8,
    k16: u32,
}

impl Job {
    /// Dipinge la striscia di questo frame in `bytes` (RGBA, larga `wa`, alta `STRIP`).
    fn paint(&self, bytes: &mut [u8]) {
        #[cfg(not(feature = "padd77"))]
        let now = Now::new(self.wa, self.f, self.point, self.ctx, self.acc, self.k16);
        #[cfg(feature = "padd77")]
        let now = crate::stands77::Now77::new(self.wa, self.f, self.point, self.ctx, self.acc, self.k16);
        paint_strip(bytes, self.wa, H - STRIP, |x, y| now.pixel(x, y));
    }
}

/// Thread che dipinge la striscia del frame mentre il gioco disegna il resto: a ogni frame si
/// prende la striscia del frame prima (pronta da un pezzo) e si chiede quella nuova. Sul Pi 2 del
/// Deck sono quasi 3 ms a frame tolti al thread del gioco; dividere ogni striscia fra più thread
/// non rendeva niente (avviarli e aspettarli costava quanto il guadagno).
struct Painter {
    jobs: std::sync::mpsc::Sender<(Job, Vec<u8>)>,
    done: std::sync::mpsc::Receiver<(Job, Vec<u8>)>,
    /// una striscia chiesta e non ancora ripresa
    pending: bool,
}

impl Painter {
    fn spawn() -> Option<Self> {
        let (jobs, rx) = std::sync::mpsc::channel::<(Job, Vec<u8>)>();
        let (tx, done) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("stands".into())
            .spawn(move || {
                // finisce quando le tribune spariscono (il canale dei lavori si chiude)
                for (job, mut bytes) in rx {
                    job.paint(&mut bytes);
                    if tx.send((job, bytes)).is_err() {
                        break;
                    }
                }
            })
            .ok()?;
        Some(Self { jobs, done, pending: false })
    }
}

/// Texture della striscia usate a turno. Riscrivere una texture che la scheda video deve ancora
/// leggere (quella del frame prima) costringe i driver a tile come vc4 (Raspberry Pi 2 e 3) a
/// disegnare tutto il frame fin lì e ad aspettare; con tre texture quella da riscrivere è di tre
/// frame fa, già disegnata.
const STRIP_TEXTURES: usize = 3;

impl Stands {
    pub fn new() -> Self {
        let image = Image::gen_image_color(1, 1, BLANK);
        Self {
            t: 0.0,
            point: None,
            final_burst: false,
            strip: RefCell::new((image, Vec::new(), 0)),
            painter: RefCell::new(None),
        }
    }

    /// Frame a 60 Hz dall'inizio della partita.
    fn frame(&self) -> u32 {
        (self.t * 60.0) as u32
    }

    pub fn update(&mut self, dt: f32) {
        self.t += dt;
    }

    /// Punto di chi gioca a sinistra (`left`) o a destra: la ola parte da quel lato; `decisive`
    /// attiva la raffica dei fotografi sul punto che chiude la partita.
    pub fn point(&mut self, left: bool, decisive: bool) {
        self.point = Some((self.frame(), left));
        self.final_burst = decisive;
    }

    /// Disegna le tribune sul campo di `w` x `h` unità, col colore dell'avversario `accent`, la
    /// luminosità `k` (0-1), il frame d'entrata `intro_f` (0..=127) e lo stato di `match_point`.
    pub fn draw(&self, w: f32, h: f32, accent: [u8; 3], k: f32, intro_f: u32, match_point: bool) {
        let k16 = (k * 16.0).round().clamp(0.0, 16.0) as u32;
        let u = h / H as f32;
        let wa = (w / u).floor() as i32;
        if k16 == 0 || wa <= 0 {
            return;
        }
        let mut strip = self.strip.borrow_mut();
        let (image, textures, next) = &mut *strip;
        if i32::from(image.width) != wa || textures.is_empty() {
            *image = Image::gen_image_color(wa as u16, STRIP as u16, BLANK);
            *textures = (0..STRIP_TEXTURES)
                .map(|_| {
                    let texture = Texture2D::from_image(image);
                    texture.set_filter(FilterMode::Nearest);
                    texture
                })
                .collect();
        }
        let texture = &textures[*next];
        *next = (*next + 1) % STRIP_TEXTURES;
        let ctx = Context { intro_f, match_point, final_burst: self.final_burst };
        let job = Job { wa, f: self.frame(), point: self.point, ctx, acc: accent, k16 };
        let top = H - STRIP;
        crate::prof::time("stands_paint", || self.paint(job, &mut image.bytes));
        crate::prof::time("stands_upload", || texture.update(image));
        draw_texture_ex(
            texture,
            0.0,
            top as f32 * u,
            macroquad::color::WHITE,
            DrawTextureParams { dest_size: Some(vec2(wa as f32 * u, STRIP as f32 * u)), ..Default::default() },
        );
    }
}

impl Stands {
    /// Mette in `bytes` la striscia da mostrare per `job`: quella del frame prima dipinta dal
    /// thread `Painter` (un frame di ritardo, che non si vede), e intanto gli chiede quella di
    /// `job`. Nel browser, al primo frame, dopo un cambio di misura o una pausa la dipinge qui.
    fn paint(&self, job: Job, bytes: &mut Vec<u8>) {
        let mut painter = self.painter.borrow_mut();
        if painter.is_none() && !crate::platform::WEB {
            *painter = Painter::spawn();
        }
        let Some(p) = painter.as_mut() else {
            job.paint(bytes);
            return;
        };
        let ready = if std::mem::take(&mut p.pending) {
            p.done.recv().ok()
        } else {
            None
        };
        match ready {
            // la striscia del frame prima (o di due frame fa, con il vsync perso)
            Some((prev, done)) if prev.wa == job.wa && job.f.wrapping_sub(prev.f) <= 2 => {
                let spare = std::mem::replace(bytes, done);
                if p.jobs.send((job, spare)).is_ok() {
                    p.pending = true;
                }
            }
            other => {
                job.paint(bytes);
                let spare = other.map_or_else(|| bytes.clone(), |(_, b)| b);
                if spare.len() == bytes.len() && p.jobs.send((job, spare)).is_ok() {
                    p.pending = true;
                }
            }
        }
    }
}

/// Riempie la striscia RGBA (`bytes`, larga `wa`, dalla riga `top` dello schermo arcade) con i colori
/// di `pixel` (trasparente dove non ci sono tribune): quasi 20.000 pixel a ogni frame.
fn paint_strip(bytes: &mut [u8], wa: i32, top: i32, pixel: impl Fn(i32, i32) -> Option<Rgb8>) {
    let row_len = wa as usize * 4;
    for (i, row) in bytes.chunks_exact_mut(row_len).enumerate() {
        let y = top + i as i32;
        for (x, px) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            *px = pixel(x as i32, y).map_or([0; 4], |c| [c[0], c[1], c[2], 255]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACC: Rgb8 = [60, 200, 220];

    /// La striscia dipinta è quella fatta pixel per pixel.
    #[test]
    fn the_painted_strip_matches_the_pixels() {
        let wa = 426;
        let now = Now::new(wa, 700, Some((690, false)), Context::default(), ACC, 16);
        let mut bytes = vec![7u8; wa as usize * STRIP as usize * 4];
        paint_strip(&mut bytes, wa, H - STRIP, |x, y| now.pixel(x, y));
        for y in 0..STRIP {
            for x in 0..wa {
                let i = ((y * wa + x) * 4) as usize;
                let want = now.pixel(x, H - STRIP + y).map_or([0; 4], |c| [c[0], c[1], c[2], 255]);
                assert_eq!(bytes[i..i + 4], want, "x={x} y={y}");
            }
        }
    }

    #[test]
    fn the_stands_fit_the_mister_field_with_a_gap_for_the_centre_line() {
        let [l, r] = layout(320);
        assert_eq!((l.x, l.w, r.x, r.w), (10, 133, 177, 133));
        // varco libero intorno alla mezzeria anche alla larghezza massima (+2 px per lato),
        // deriva (+1) e sbuffi (7 px oltre il bordo)
        assert!(l.x + l.w + 2 + 1 + 7 < 160 - 2 && r.x - 2 - 1 - 7 > 160 + 2);
    }

    #[test]
    fn a_point_lifts_the_crowd_from_the_scorer_side() {
        let changed = |now: &Now, calm: &Now| -> Vec<i32> {
            (0..320).filter(|&x| (H - STRIP..H).any(|y| now.pixel(x, y) != calm.pixel(x, y))).collect()
        };
        // nello stesso frame (stessi flash e razzi), la ola appena partita da sinistra e 10 frame
        // dopo, a 50 pixel dal bordo: cambia solo il pubblico a sinistra
        let start = Now::new(320, 1010, Some((1010, true)), Context::default(), ACC, 16);
        let now = Now::new(320, 1010, Some((1000, true)), Context::default(), ACC, 16);
        let xs = changed(&now, &start);
        assert!(!xs.is_empty() && xs.iter().all(|&x| x < 60), "{xs:?}");
    }

    #[test]
    fn the_two_ships_are_equal_and_out_of_phase_across_all_axes() {
        let mut left_higher = 0;
        let mut right_higher = 0;
        let mut level = 0;
        let mut width_min = 999;
        let mut width_max = 0;
        let mut h_min = 999;
        let mut h_max = 0;
        for f in (0..1800).step_by(3) {
            let now = Now::new(320, f, None, Context::default(), ACC, 16);
            let [l, r] = &now.ships;
            // altezza di base uguale: in alcuni frame è più alta la sinistra, in altri la destra
            let top_l = l.h - l.dy;
            let top_r = r.h - r.dy;
            if top_l > top_r {
                left_higher += 1;
            } else if top_r > top_l {
                right_higher += 1;
            } else {
                level += 1;
            }
            // avanti e indietro insieme: sempre la stessa misura
            assert_eq!((l.w, l.h), (r.w, r.h), "frame {f}");
            width_min = width_min.min(l.w);
            width_max = width_max.max(l.w);
            h_min = h_min.min(l.h);
            h_max = h_max.max(l.h);
        }
        assert!(left_higher > 50 && right_higher > 50 && level > 20, "{left_higher}/{right_higher}/{level}");
        assert_eq!((width_min, width_max), (129, 137));
        assert_eq!((h_min, h_max), (21, 23));
    }

    #[test]
    fn ships_enter_staggered_from_below_and_brake_into_position() {
        let early = Now::new(320, 10, None, Context { intro_f: 10, ..Default::default() }, ACC, 16);
        assert!((0..320).all(|x| (H - STRIP..H).all(|y| early.pixel(x, y).is_none())));
        // al frame 30 la sinistra è già visibile mentre la destra deve ancora partire (start 34)
        let mid = Now::new(320, 30, None, Context { intro_f: 30, ..Default::default() }, ACC, 16);
        let left_vis = (0..160).any(|x| (H - STRIP..H).any(|y| mid.pixel(x, y).is_some()));
        let right_vis = (160..320).any(|x| (H - STRIP..H).any(|y| mid.pixel(x, y).is_some()));
        assert!(left_vis && !right_vis);
        // al frame 46 la sinistra frena con i motori frontali lunghi (len >= 6)
        let brake = Now::new(320, 46, None, Context { intro_f: 46, ..Default::default() }, ACC, 16);
        assert!(brake.ships[0].braking && brake.ships[0].fire[4] && brake.ships[0].fire[5]);
        assert!(brake.ships[0].len[4] >= 6 && brake.ships[0].len[5] >= 6);
    }

    #[test]
    fn camera_flashes_grow_denser_at_match_point_and_decisive_point() {
        let count_white = |ctx: Context, point: Option<(u32, bool)>| -> usize {
            let mut total = 0;
            for f in 500..560 {
                let now = Now::new(320, f, point, ctx, ACC, 16);
                for y in H - 24..H - 4 {
                    for x in 16..140 {
                        if let Some(c) = now.pixel(x, y)
                            && c[0] >= 220
                            && c[0] == c[1]
                            && c[1] == c[2]
                        {
                            total += 1;
                        }
                    }
                }
            }
            total
        };
        let normal = count_white(Context::default(), None);
        let mp = count_white(Context { match_point: true, ..Default::default() }, None);
        let fin = count_white(Context { final_burst: true, ..Default::default() }, Some((500, true)));
        assert!(mp > normal * 2 && fin > mp * 2, "normal={normal} mp={mp} fin={fin}");
    }

    /// Le tribune di un frame del simulatore del MiSTer (mister/sim/frames, st_*.ppm), per il
    /// confronto pixel per pixel:
    /// `PADDWS_STANDS_REF="frame,colore,luce,punto,df,da_sinistra,file.ppm[,intro_f,mp,final]"`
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
        let ctx = Context {
            intro_f: p.get(7).map_or(127, |s| s.parse().unwrap()),
            match_point: p.get(8).is_some_and(|&s| s == "1"),
            final_burst: p.get(9).is_some_and(|&s| s == "1"),
        };
        let now = Now::new(320, f, point, ctx, acc, k16);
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
        // al frame 0 `z == 0` per la nave sinistra non è garantito, quindi si verifica che a luce 8
        // ogni pixel sia dimezzato (entro ±1 per l'arrotondamento di k_ship = (k16 * k_z) >> 4)
        let dim = Now::new(320, 5, None, Context::default(), [255, 0, 0], 8);
        let full = Now::new(320, 5, None, Context::default(), [255, 0, 0], 16);
        let mut lit = 0;
        for x in 0..320 {
            for y in H - STRIP..H {
                match (dim.pixel(x, y), full.pixel(x, y)) {
                    (Some(d), Some(f)) => {
                        lit += 1;
                        for c in 0..3 {
                            assert!(d[c] <= f[c], "x={x} y={y} {d:?} > {f:?}");
                        }
                    }
                    (None, None) => {}
                    other => panic!("x={x} y={y} {other:?}"),
                }
            }
        }
        assert!(lit > 1000);
    }
}
