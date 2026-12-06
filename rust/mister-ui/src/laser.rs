//! Campo al laser (opzione dell'OSD "Laser field", come `rust/game/src/laser.rs`): nella scalata di NEXT
//! contro la CPU (anche OMEGA e l'allenamento, non nella sfida tra due) mezzeria e punteggi prendono il
//! colore dell'avversario. Nel conto alla rovescia una penna di luce disegna la mezzeria dall'alto in
//! basso (la mezzeria la scopre pong_render con `laser_net_end` di pong_top, negli stessi frame), poi
//! passa sui due punteggi, che compaiono al suo passaggio (ritaglio degli oggetti); alla fine tutto fa un
//! lampo bianco. Qui la penna, le scintille e i punteggi; i tempi sono i frame del modo partita.

use crate::dl::{CLASS_B, Dl};
use crate::pal;
use crate::regs::{self, Regs, field};

/// Frame della penna sulla mezzeria, sul punteggio sinistro e sul destro, e del lampo (come pong_top).
const NET: (i32, i32) = (15, 81);
const SCORES: [(i32, i32); 2] = [(87, 105), (108, 126)];
const FLASH: (i32, i32) = (129, 142);
/// Frame del conto alla rovescia.
const COUNTDOWN: i32 = 180;
/// Scintille, una per frame passato, e loro vita.
const SPARKS: i32 = 8;

/// Campo al laser in questa partita.
pub struct Laser {
    /// frame del modo partita
    pub frame: i32,
    /// nel conto alla rovescia: la composizione è in corso
    pub counting: bool,
    /// colore di mezzeria e punteggi (bianco nel lampo)
    pub color: u8,
    /// colore della penna e delle scintille
    pub ink: u8,
}

/// Il campo al laser, se c'è: opzione accesa, partita NEXT (scalata, sfida tra due o NEXT fuori
/// dalla scalata), partita o sua fine.
#[inline(never)]
pub fn state(r: &Regs, nxt: bool) -> Option<Laser> {
    let ch = r.w[2];
    let on = field(r.w[46], 16, 1) != 0;
    let (active, duel) = (field(ch, 16, 1) != 0, field(ch, 17, 1) != 0);
    if !on || !nxt || !matches!(r.mode, regs::M_GAME | regs::M_GAME_OVER) {
        return None;
    }
    // il colore del personaggio (i ritratti: PORTRAIT + 8 k, ruolo 5 = accento); OMEGA è il k = 7, nella
    // sfida e in NEXT fuori dalla scalata quello del tema che suona (uis[46] bit 29-31). Con l'easter
    // egg il giallo dello scambio, che diventa rosso
    let k = if !active || duel {
        field(r.w[46], 29, 3) as u8
    } else if field(r.w[45], 9, 1) != 0 {
        7
    } else {
        field(ch, 3, 3) as u8
    };
    let ink = if r.egg { pal::YELLOW } else { pal::PORTRAIT + 8 * k + 6 };
    let counting = r.mode == regs::M_GAME && r.frame < COUNTDOWN;
    let flash = counting && r.frame >= FLASH.0 && r.frame < FLASH.1;
    // ARCADE: il suo giallo sul campo è troppo, punteggi bianchi (la penna resta gialla)
    let color = if flash || (k == 0 && !r.egg) { pal::WHITE } else { ink };
    Some(Laser { frame: r.frame, counting, color, ink })
}

/// Quanto si vede del punteggio `side` (in 64esimi): 0 prima che la penna ci arrivi, 64 dopo.
pub fn score_shown(l: &Laser, side: usize) -> i32 {
    if !l.counting {
        return 64;
    }
    let (a, b) = SCORES[side];
    ((l.frame - a) * 64 / (b - a)).clamp(0, 64)
}

/// Punta della penna al frame `f`: sulla mezzeria alla riga che pong_top ha appena scoperto, poi lungo i
/// punteggi (`spots`: inizio e fine del percorso di ciascuno); None quando la penna non scrive.
fn pen(f: i32, spots: &[[(i32, i32); 2]; 2]) -> Option<(i32, i32)> {
    if f >= NET.0 && f < NET.1 {
        return Some((160, (((f - NET.0) * 233) >> 6).min(239)));
    }
    for (side, &(a, b)) in SCORES.iter().enumerate() {
        if f >= a && f < b {
            let [(x0, y0), (x1, y1)] = spots[side];
            return Some((x0 + (x1 - x0) * (f - a) / (b - a), y0 + (y1 - y0) * (f - a) / (b - a)));
        }
    }
    None
}

/// Numero a caso da un intero, senza stato (le scintille dipendono solo dal frame).
fn hash(n: u32) -> u32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^ (x >> 15)
}

/// Penna e scintille, sopra il campo (classe B). `spots`: inizio e fine del percorso della penna sui due
/// punteggi, nel verso in cui si leggono.
#[inline(never)]
pub fn draw(l: &Laser, spots: &[[(i32, i32); 2]; 2], d: &mut Dl) {
    if !l.counting {
        return;
    }
    let class = d.class;
    d.class = CLASS_B;
    // scintille: una nata a ogni frame dove stava la penna, che vola via e cade
    for age in 1..=SPARKS {
        let born = l.frame - age;
        let Some((px, py)) = pen(born, spots) else { continue };
        let h = hash(born as u32);
        let (vx, vy) = ((h & 7) as i32 - 4, ((h >> 3) & 7) as i32 - 5);
        let (x, y) = (px + vx * age / 2, py + vy * age / 2 + age * age / 8);
        if (0..320).contains(&x) && (0..240).contains(&y) {
            d.rect(x, y, 1, 1, if h & 64 != 0 { pal::WHITE } else { l.ink });
        }
    }
    if let Some((px, py)) = pen(l.frame, spots) {
        d.rect(px - 2, py - 2, 5, 5, l.ink);
        d.rect(px - 1, py - 1, 3, 3, pal::WHITE);
    }
    d.class = class;
}

/// Uno scoppio di scintille da impatto della palla su una racchetta (solo stato compatto; le posizioni
/// delle singole scintille si calcolano a ogni frame dal seme e dall'età, come `laser::draw`).
#[derive(Clone, Copy, Default)]
struct ImpactBurst {
    /// 0 = spento, 1..=max_life = frame dall'impatto
    age: u8,
    x: i16,
    y: i16,
    /// +1 verso destra, -1 verso sinistra
    dir: i8,
    /// 0 normale (4), 1 forte (9), 2 massimo (16)
    tier: u8,
    seed: u16,
}

/// Scintille d'impatto sui colpi di racchetta (uis[48]): due slot per non tagliare colpi ravvicinati,
/// zero allocazioni, colori solidi in stile Neo Geo (bianco, giallo/accento, grigio, scuro).
pub struct ImpactSparks {
    last_seq: u8,
    synced: bool,
    slot: u8,
    bursts: [ImpactBurst; 2],
}

impl Default for ImpactSparks {
    fn default() -> Self {
        Self::new()
    }
}

impl ImpactSparks {
    pub const fn new() -> Self {
        let empty = ImpactBurst { age: 0, x: 0, y: 0, dir: 1, tier: 0, seed: 0 };
        Self { last_seq: 0, synced: false, slot: 0, bursts: [empty; 2] }
    }

    /// Azzera gli scoppi e sincronizza il contatore (fuori partita, per non esplodere al rientro).
    pub fn reset(&mut self, r: &Regs) {
        self.last_seq = (r.w[48] & 0xF) as u8;
        self.synced = true;
        for b in &mut self.bursts {
            b.age = 0;
        }
    }

    /// Avanza gli scoppi attivi, controlla eventuali nuovi impatti in `uis[48]` e disegna in classe B.
    #[inline(never)]
    pub fn update_and_draw(&mut self, r: &Regs, nxt: bool, d: &mut Dl) {
        let w = r.w[48];
        let seq = (w & 0xF) as u8;
        for b in &mut self.bursts {
            if b.age != 0 {
                let max_life: u8 = match b.tier { 0 => 14, 1 => 20, _ => 26 };
                if b.age >= max_life {
                    b.age = 0;
                } else {
                    b.age += 1;
                }
            }
        }
        if !self.synced {
            self.last_seq = seq;
            self.synced = true;
        } else if seq != self.last_seq {
            self.last_seq = seq;
            let x = ((w >> 4) & 0x1FF) as i16;
            let y = ((w >> 13) & 0xFF) as i16;
            let dir = if (w >> 21) & 1 != 0 { 1i8 } else { -1i8 };
            let tier = ((w >> 22) & 3) as u8;
            let s = self.slot as usize & 1;
            self.slot = (self.slot + 1) & 1;
            self.bursts[s] = ImpactBurst {
                age: 1,
                x,
                y,
                dir,
                tier,
                seed: ((r.frame as u16) << 4) ^ (seq as u16) ^ ((y as u16) << 3),
            };
        }
        let accent = if nxt { pal::ACCENT } else { pal::WHITE };
        let class = d.class;
        d.class = CLASS_B;
        for b in &self.bursts {
            if b.age == 0 {
                continue;
            }
            let age = b.age as i32;
            let (count, max_life, vx_base, vy_span): (u32, i32, i32, i32) = match b.tier {
                0 => (4, 14, 4, 6),
                1 => (9, 20, 7, 10),
                _ => (16, 26, 10, 14),
            };
            for i in 0..count {
                let h = hash((b.seed as u32).wrapping_mul(31) ^ i.wrapping_mul(17) ^ (b.tier as u32).wrapping_mul(131));
                let life = (max_life - 5 + (h & 7) as i32).min(max_life);
                if age > life {
                    continue;
                }
                let vx = b.dir as i32 * (vx_base + ((h >> 3) & 7) as i32);
                let vy = ((((h >> 6) & 31) as i32 * (2 * vy_span + 1)) >> 5) - vy_span - 2;
                let px = b.x as i32 + ((vx * age) >> 2);
                let py = b.y as i32 + ((vy * age) >> 2) + (age * age) / 14;
                if !(0..320).contains(&px) || !(0..240).contains(&py) {
                    continue;
                }
                let rem = life - age;
                // negli ultimi 3 frame la scintilla lampeggia a frame alterni prima di spegnersi
                if rem <= 2 && ((age + i as i32) & 1) != 0 {
                    continue;
                }
                let col = if age * 3 <= life {
                    pal::WHITE
                } else if age * 4 <= life * 3 {
                    if b.tier >= 2 || (h & 512) != 0 { accent } else { pal::GRAY }
                } else if rem <= 3 {
                    pal::DIM
                } else {
                    pal::GRAY
                };
                if b.tier >= 1 && age <= 4 && (h & 256) != 0 {
                    let sx = if b.dir > 0 { px - 1 } else { px };
                    d.rect(sx, py, 2, 1, col);
                } else {
                    d.rect(px, py, 1, 1, col);
                }
            }
        }
        d.class = class;
    }
}
