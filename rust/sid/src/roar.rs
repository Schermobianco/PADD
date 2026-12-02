//! Boato del pubblico a ogni punto (con le tribune, STANDS & GLASS) suonato dalle tre voci del secondo
//! SID: un player che scrive i registri del chip 2, un passo ogni `ROAR_STEP_CYCLES` cicli (1 kHz),
//! con le stesse scritture nel core MiSTer. Tutto a numeri interi, con due generatori di numeri a caso
//! a 16 bit (un LFSR e uno xorshift) che avanzano una volta per passo.
//!
//! - **Voce 1, il muro di voci**: rumore nel passa-banda del filtro, con l'ADSR del chip (attacco di
//!   68 ms, tenuta fino a `WALL_HOLD`, rilascio di 2,4 s). La folla respira con tre onde triangolari
//!   lente: ondeggia il taglio del filtro e, nella tenuta, il gate si chiude per brevi tratti (il volume
//!   scende con il rilascio e risale con l'attacco, senza toccare $D418, che nel 6581 fa il clic).
//! - **Voce 2, gli applausi**: raffiche di fruscio (attacco di 8 ms interrotto fra il 25% e il 75%,
//!   decadimento di 24 ms), circa trenta al secondo con la folla forte, ognuna con un suo colore.
//! - **Voce 3, i fischi**: onda triangolare che sale in fretta e poi scivola giù; al più tre nei primi
//!   tre quarti di secondo, con un attacco lungo interrotto a metà (fischi più o meno forti).
//!
//! Un punto durante il boato lo fa ripartire dall'intensità che ha. Quando una voce di partita ha il
//! chip 2 (il trucco di $D418, `voice`), il player conta ma non scrive (`step` con `write` falso);
//! alla fine della voce riscrive filtro, volume e registri delle voci. Se la voce l'ha interrotto
//! prima della fine della tenuta (YOU WIN subito dopo il punto finale), il boato riparte da capo.

use crate::player::Writes;

/// Cicli del SID (1 MHz) per passo del boato: 1 kHz.
pub const ROAR_STEP_CYCLES: u32 = 1_000;

/// Frequenza del rumore del muro di voci (circa 1.500 valori nuovi al secondo).
const WALL_FREQ: u16 = 0x0600;
/// Passi di tenuta del muro di voci (gate aperto), dall'innesco.
const WALL_HOLD: u16 = 650;
/// Il respiro chiude il gate dopo l'attacco, quando le tre onde insieme scendono sotto `BREATH_LOW`.
const BREATH_FROM: u16 = 130;
const BREATH_LOW: i32 = -25;
/// Taglio del passa-banda a riposo (11 bit, circa 6 Hz per passo nell'8580) e risonanza.
const FC_BASE: i32 = 88;
const RES: u8 = 0x6;
/// Volume del chip 2 con il passa-banda acceso ($D418).
const MODE_VOL: u8 = 0x2F;
/// Passi dopo l'innesco in cui il boato si spegne (il rilascio del muro è finito).
const ROAR_END: u16 = 3_600;
/// Fischi: finestra in cui possono partire e quanti al più.
const WHISTLE_FROM: u16 = 50;
const WHISTLE_UNTIL: u16 = 770;
const WHISTLES: u8 = 3;

/// Onda triangolare dalla fase a 16 bit: da -16384 a 16384.
fn tri(p: u16) -> i32 {
    (p as i32 - 32768).abs() - 16384
}

#[derive(Clone, Debug)]
pub struct Roar {
    on: bool,
    /// passi dall'innesco
    t: u16,
    /// generatori a caso: LFSR (applausi) e xorshift (fischi)
    s: u16,
    r: u16,
    /// registri da riscrivere tutti al prossimo passo (innesco, fine di una voce di partita)
    setup: bool,
    /// interrotto da una voce di partita prima della fine della tenuta: riparte da capo dopo la voce
    again: bool,
    /// il muro di voci si riaccende al prossimo passo (dopo il gate chiuso dell'innesco), e il suo gate
    wall_gate: bool,
    wall_open: bool,
    /// fasi del respiro
    p1: u16,
    p2: u16,
    p3: u16,
    /// applausi: passi alla fine della raffica (gate aperto) e alla prossima
    clap_left: u8,
    clap_gap: u8,
    /// fischi: passi rimasti, età, passi di salita, frequenza, quanti in questo boato
    wh_left: u16,
    wh_age: u16,
    wh_rise: u16,
    wh_up: u16,
    wh_freq: u16,
    wh_count: u8,
}

impl Default for Roar {
    fn default() -> Self {
        Self::new()
    }
}

impl Roar {
    pub fn new() -> Self {
        Self {
            on: false,
            t: 0,
            s: 0xACE1,
            r: 0x1D2B,
            setup: false,
            again: false,
            wall_gate: false,
            wall_open: false,
            p1: 0,
            p2: 0,
            p3: 0,
            clap_left: 0,
            clap_gap: 0,
            wh_left: 0,
            wh_age: 0,
            wh_rise: 0,
            wh_up: 0,
            wh_freq: 0,
            wh_count: 0,
        }
    }

    /// Un punto: il boato riparte (dall'intensità che ha, se c'è ancora).
    pub fn trigger(&mut self) {
        self.on = true;
        self.t = 0;
        self.setup = true;
        self.again = false;
        self.wall_gate = true;
        self.wh_count = 0;
    }

    /// Il boato suona (il chip 2 è suo, se non c'è una voce di partita).
    pub fn on(&self) -> bool {
        self.on
    }

    /// Una voce di partita ha preso il chip 2: alla fine si riscrive tutto.
    pub fn lost_chip(&mut self) {
        if self.on {
            self.setup = true;
            self.again = self.t < WALL_HOLD;
            // muro, raffiche e fischi in corso sono stati spenti dalla voce
            self.wall_open = false;
            self.clap_left = 0;
            self.wh_left = 0;
        }
    }

    /// Intensità della folla 0-255 al passo `t`: sale in 100 ms, tiene, scende in circa mezzo secondo.
    fn level(t: u16) -> u16 {
        if t < 100 {
            t * 5 / 2
        } else if t < 700 {
            255
        } else {
            255u16.saturating_sub((t - 700) >> 1)
        }
    }

    /// Un passo: le scritture del chip 2 (solo con `write`: se no una voce di partita ha il chip, e il
    /// boato conta soltanto).
    pub fn step(&mut self, write: bool, w: &mut impl Writes) {
        // i generatori avanzano a ogni passo, anche a riposo
        let mut s = self.s;
        let bit = (s ^ (s >> 2) ^ (s >> 3) ^ (s >> 5)) & 1;
        s = (s >> 1) | (bit << 15);
        self.s = s;
        let mut r = self.r;
        r ^= r << 7;
        r ^= r >> 9;
        r ^= r << 8;
        self.r = r;
        if !self.on {
            return;
        }
        if write && self.again {
            self.t = 0;
            self.wh_count = 0;
            self.again = false;
        }
        let t = self.t;
        let mut put = |reg: u8, v: u8| {
            if write {
                w.write(reg, v)
            }
        };
        // la folla respira: le tre onde lente
        self.p1 = self.p1.wrapping_add(219);
        self.p2 = self.p2.wrapping_add(344);
        self.p3 = self.p3.wrapping_add(563);
        let wob = (tri(self.p1) * 45 + tri(self.p2) * 27 + tri(self.p3) * 18) >> 14;
        if write && self.setup {
            // voce 1 a rumore nel filtro, gate chiuso (riparte con il passo dopo, se tiene ancora)
            put(0x00, WALL_FREQ as u8);
            put(0x01, (WALL_FREQ >> 8) as u8);
            put(0x05, 0x60);
            put(0x06, 0xFB);
            put(0x04, 0x80);
            put(0x0C, 0x11);
            put(0x0D, 0x00);
            put(0x0B, 0x80);
            put(0x12, 0x10);
            put(0x17, (RES << 4) | 1);
            put(0x18, MODE_VOL);
            self.setup = false;
            self.wall_gate = t < WALL_HOLD;
            self.wall_open = false;
        } else if self.wall_gate {
            put(0x04, 0x81);
            self.wall_gate = false;
            self.wall_open = true;
        } else {
            // nella tenuta il gate segue il respiro, alla fine si chiude
            let open = (BREATH_FROM..WALL_HOLD).contains(&t) && wob >= BREATH_LOW
                || t < BREATH_FROM && self.wall_open;
            if open != self.wall_open {
                put(0x04, 0x80 | open as u8);
                self.wall_open = open;
            }
        }
        // il taglio del passa-banda
        let fc = (FC_BASE + ((wob * 3) >> 3)) as u16;
        put(0x15, (fc & 7) as u8);
        put(0x16, (fc >> 3) as u8);
        // applausi
        let lev = Self::level(t);
        if self.clap_left > 0 {
            self.clap_left -= 1;
            if self.clap_left == 0 {
                put(0x0B, 0x80);
            }
        } else if self.clap_gap > 0 {
            self.clap_gap -= 1;
        } else if lev > 0 {
            if (s >> 8) < lev {
                // una raffica: colore, gate aperto per 2-5 passi nell'attacco di 8 ms (il picco cambia
                // con la durata), poi il decadimento di 24 ms
                put(0x08, 0x10 | ((s as u8) & 0x0B));
                put(0x0B, 0x81);
                self.clap_left = 2 + ((s >> 4) & 3) as u8 + (lev >> 7) as u8;
            }
            self.clap_gap = 12 + (s & 31) as u8 + ((255 - lev) >> 3) as u8;
        }
        // fischi
        if self.wh_left > 0 {
            self.wh_left -= 1;
            self.wh_age += 1;
            if self.wh_age < self.wh_rise {
                self.wh_freq += self.wh_up;
            } else {
                self.wh_freq -= 25;
            }
            put(0x0E, self.wh_freq as u8);
            put(0x0F, (self.wh_freq >> 8) as u8);
            if self.wh_left == 0 {
                put(0x12, 0x10);
            }
        } else if self.wh_count < WHISTLES && (WHISTLE_FROM..WHISTLE_UNTIL).contains(&t) && r & 127 == 0 {
            let len = 150 + ((r >> 7) & 127);
            self.wh_left = len;
            self.wh_age = 0;
            // salita per circa un terzo del fischio (senza divisione, come nel Verilog)
            self.wh_rise = (len >> 2) + (len >> 4);
            self.wh_up = 96 + ((r >> 4) & 63);
            self.wh_freq = 21_800 + ((((r >> 3) & 4095) * 13) >> 3);
            self.wh_count += 1;
            put(0x0E, self.wh_freq as u8);
            put(0x0F, (self.wh_freq >> 8) as u8);
            // attacco di 800 ms o di 1 s, interrotto alla fine del fischio
            put(0x13, if r & 0x8000 != 0 { 0xB0 } else { 0xC0 });
            put(0x14, 0xF3);
            put(0x12, 0x11);
        }
        self.t = t + 1;
        if self.t >= ROAR_END {
            put(0x04, 0x80);
            put(0x0B, 0x80);
            put(0x12, 0x10);
            self.on = false;
        }
    }
}
