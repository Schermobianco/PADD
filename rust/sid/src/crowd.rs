//! Boato del pubblico a ogni punto (con le tribune, STANDS & GLASS): sintetizzato a numeri interi,
//! uguale nel core MiSTer (`mister/rtl/crowd.v`). Un passo a 31.250 Hz (1 MHz del SID / 32, 20 MHz /
//! 640 nel core):
//! - il muro di voci: rumore da un LFSR a 16 bit in un passa-banda (due filtri a un polo in basso
//!   meno uno lento), con un inviluppo (attacco lineare di 0,13 s, tenuta di 0,45 s, coda
//!   esponenziale di circa 1,5 s) e un'ondulazione lenta, tre onde triangolari: la folla respira;
//! - applausi: raffiche di 8-16 ms di rumore filtrato, più fitte quando la folla è forte;
//! - fischi: al più tre nei primi tre quarti di secondo, onde triangolari che salgono e scendono.
//!
//! Uscita a 16 bit con segno (picco circa metà scala, sotto le voci di partita).

/// Passi al secondo.
pub const CROWD_RATE: u32 = 31_250;

#[derive(Clone, Debug)]
pub struct Crowd {
    /// rumore (LFSR) e caso (xorshift)
    s: u32,
    r: u32,
    on: bool,
    /// 0 attacco, 1 tenuta, 2 coda
    phase: u8,
    env: i32,
    hold: u32,
    t: u32,
    lp1: i32,
    lp2: i32,
    lp3: i32,
    cn1: i32,
    cn2: i32,
    p1: u32,
    p2: u32,
    p3: u32,
    clap_left: i32,
    clap_amp: i32,
    wh_left: i32,
    wh_age: i32,
    wh_rise: i32,
    wh_step: u32,
    wh_ph: u32,
    wh_count: u32,
}

impl Default for Crowd {
    fn default() -> Self {
        Self::new()
    }
}

/// Onda triangolare dalla fase a 16 bit: da -16384 a 16384.
fn tri(p: u32) -> i32 {
    (p as i32 - 32768).abs() - 16384
}

impl Crowd {
    pub fn new() -> Self {
        Self {
            s: 0xACE1,
            r: 0x1D2B,
            on: false,
            phase: 0,
            env: 0,
            hold: 0,
            t: 0,
            lp1: 0,
            lp2: 0,
            lp3: 0,
            cn1: 0,
            cn2: 0,
            p1: 0,
            p2: 0,
            p3: 0,
            clap_left: 0,
            clap_amp: 0,
            wh_left: 0,
            wh_age: 0,
            wh_rise: 0,
            wh_step: 0,
            wh_ph: 0,
            wh_count: 0,
        }
    }

    /// Un punto: il boato riparte (dall'intensità che ha, se c'è ancora).
    pub fn trigger(&mut self) {
        self.on = true;
        self.phase = 0;
        self.hold = 0;
        self.t = 0;
        self.wh_count = 0;
    }

    /// Il boato suona.
    pub fn on(&self) -> bool {
        self.on
    }

    /// Un passo: il prossimo campione.
    pub fn step(&mut self) -> i32 {
        let mut s = self.s;
        let bit = (s ^ (s >> 2) ^ (s >> 3) ^ (s >> 5)) & 1;
        s = (s >> 1) | (bit << 15);
        self.s = s;
        let n = (s & 0xFFF) as i32 - 0x800;
        let mut r = self.r;
        r ^= (r << 7) & 0xFFFF;
        r ^= r >> 9;
        r ^= (r << 8) & 0xFFFF;
        self.r = r;
        // filtri: passa-banda del boato e rumore degli applausi
        self.lp1 += (n - self.lp1) >> 2;
        self.lp2 += (self.lp1 - self.lp2) >> 2;
        self.lp3 += (self.lp2 - self.lp3) >> 5;
        let band = self.lp2 - self.lp3;
        self.cn1 += (n - self.cn1) >> 1;
        self.cn2 += (self.cn1 - self.cn2) >> 1;
        if !self.on {
            return 0;
        }
        // inviluppo
        match self.phase {
            0 => {
                self.env += 1;
                if self.env >= 4095 {
                    self.env = 4095;
                    self.phase = 1;
                }
            }
            1 => {
                self.hold += 1;
                if self.hold >= 14_063 {
                    self.phase = 2;
                }
            }
            _ if self.t.is_multiple_of(48) => {
                self.env -= (self.env >> 8) + 1;
                if self.env <= 0 {
                    self.env = 0;
                    self.on = false;
                }
            }
            _ => {}
        }
        self.t += 1;
        // la folla respira
        self.p1 = (self.p1 + 7) & 0xFFFF;
        self.p2 = (self.p2 + 11) & 0xFFFF;
        self.p3 = (self.p3 + 18) & 0xFFFF;
        let wob = 256 + ((tri(self.p1) * 45 + tri(self.p2) * 27 + tri(self.p3) * 18) >> 14);
        let roar = (((band * self.env) >> 12) * wob) >> 8;
        // applausi
        let mut clap = 0;
        if self.clap_left > 0 {
            clap = (((self.cn2 * self.clap_amp) >> 8) * self.clap_left) >> 9;
            self.clap_left -= 1;
        } else if (r as i32) < (self.env >> 6) {
            self.clap_left = 256 + (s & 255) as i32;
            self.clap_amp = 102 + ((s >> 8) & 127) as i32;
        }
        // fischi
        let mut whistle = 0;
        if self.wh_left > 0 {
            self.wh_ph = (self.wh_ph + self.wh_step) & 0xFFFF;
            if self.wh_age < self.wh_rise {
                if self.wh_age & 1 == 0 {
                    self.wh_step += 1;
                }
            } else if self.wh_age & 7 == 0 {
                self.wh_step -= 1;
            }
            let amp = self.wh_age.min(self.wh_left).min(1024);
            whistle = (((tri(self.wh_ph) * 307) >> 14) * amp) >> 10;
            self.wh_age += 1;
            self.wh_left -= 1;
        } else if self.wh_count < 3 && self.t > 1562 && self.t < 24_062 && r < 9 {
            let len = 4688 + (s & 4095) as i32;
            self.wh_left = len;
            self.wh_age = 0;
            self.wh_rise = (len >> 1) - (len >> 3);
            self.wh_step = 2726 + ((((s >> 6) & 1023) * 3) >> 2);
            self.wh_count += 1;
        }
        (roar + (clap >> 1) + whistle) << 3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gli stessi campioni del modello di riferimento (e di crowd.v): 1000 passi a vuoto, il punto,
    /// 2,4 s di boato; poi tace.
    #[test]
    fn the_roar_matches_the_reference_model() {
        let mut c = Crowd::new();
        for _ in 0..1000 {
            assert_eq!(c.step(), 0);
        }
        c.trigger();
        let out: Vec<i32> = (0..CROWD_RATE * 24 / 10).map(|_| c.step()).collect();
        let check = out.iter().fold(0u32, |h, &v| h.wrapping_mul(31).wrapping_add(v as u32));
        assert_eq!(check, 0x3F37_0E48);
        assert_eq!(out.iter().map(|v| v.abs()).max(), Some(15_600));
        assert!(!c.on());
    }
}
