//! PADD 77: le tribune (STANDS & GLASS) come balconate dell'arena sotterranea della Grid League, al
//! posto delle navi tribuna di `stands.rs`. Il campo è il fondo di vetro di un pozzo; lungo il bordo
//! in basso due balconate uguali (stessa misura e stesso varco per la mezzeria delle navi):
//! - davanti il parapetto scuro con la striscia al neon verso il campo (ciano a sinistra, nel colore
//!   dell'avversario a destra) e una fascia di LED che scorre;
//! - dietro, il pubblico in controluce: tre file di sagome nere contro il muro illuminato (magenta a
//!   sinistra, il colore dell'avversario a destra), con i bastoncini luminosi dei tifosi a destra;
//! - ai due capi i pilastri con la luce rossa.
//!
//! Stessa logica del pubblico delle navi: ola dal lato di chi segna, flash dei telefoni sparsi, più
//! fitti al match point, raffica sul punto decisivo. A inizio partita le balconate salgono dal basso
//! sui pistoni idraulici con gli stessi tempi delle navi (`ENTER_DY`) e la fascia di LED si accende
//! quando arrivano. Tutto a numeri interi e per pixel (`Now77::pixel`), come le navi, per il MiSTer.

use crate::stands::{
    BURST_FRAMES, Context, ENTER_DY, FLASH_GRAY, H, ROWS, Rgb8, WAVE_FRAMES, WAVE_SPEED, WHITE, layout, mix16, scale,
};

// Colori dalla tavolozza 77
const NOTTE: Rgb8 = [4, 5, 14];
const GRAFITE: Rgb8 = [14, 18, 38];
const ACC_SCURO: Rgb8 = [29, 37, 66];
const PALAZZO: Rgb8 = [18, 25, 51];
const CROMO_MEDIO: Rgb8 = [52, 65, 102];
const ACCIAIO: Rgb8 = [90, 109, 148];
const CIANO: Rgb8 = [24, 240, 255];
const MAGENTA: Rgb8 = [255, 42, 133];
const ROSSO: Rgb8 = [255, 58, 58];
/// Sagome della fila di mezzo.
const BODY_MID: Rgb8 = [9, 11, 26];

/// Righe della balconata dal basso: parapetto scuro alto quanto la fascia dell'HUD (le scritte in
/// basso ci stanno sopra e si leggono), striscia al neon in cima (PARAPET), pubblico sopra; altezza.
const PARAPET: i32 = 12;
const DECK_H: i32 = 26;
/// Larghezza dei pilastri ai capi.
const PILLAR: i32 = 3;

/// Una balconata in questo frame.
struct Deck {
    x0: i32,
    w: i32,
    h: i32,
    dy: i32,
    fans: bool,
    id: u32,
    /// sale sui pistoni (entrata) o frena (le luci dei pistoni accese)
    lifting: bool,
    braking: bool,
    /// i LED del parapetto: spenti finché la balconata non è arrivata
    leds: bool,
    beacon: bool,
}

/// Un frame delle tribune 77.
pub struct Now77 {
    wa: i32,
    f: u32,
    decks: [Deck; 2],
    acc: Rgb8,
    k16: u32,
    wave: Option<(u32, bool)>,
    burst: bool,
    alive: u32,
    flash_mix: u32,
    flash_thr: u32,
}

impl Now77 {
    /// Gli stessi argomenti di `stands::Now::new`.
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
        let decks = layout(wa).map(|s| {
            let et = ctx.intro_f as i32 - s.enter_start;
            let enter_dy = if et < 0 {
                40
            } else if (et as usize) < ENTER_DY.len() {
                ENTER_DY[et as usize]
            } else {
                0
            };
            Deck {
                x0: s.x,
                w: s.w,
                h: DECK_H,
                dy: enter_dy,
                fans: s.fans,
                id: s.id,
                lifting: et < 44,
                braking: (20..44).contains(&et),
                leds: et >= 52,
                beacon: f.wrapping_add(s.beacon_off) % 81 < 27,
            }
        });
        Self {
            wa,
            f,
            decks,
            acc,
            k16,
            wave,
            burst,
            alive: (f / 36) % 31,
            flash_mix: mix16(f),
            flash_thr,
        }
    }

    /// Colore del pixel arcade (x, y), o None dove non ci sono tribune.
    pub fn pixel(&self, x: i32, y: i32) -> Option<Rgb8> {
        if self.k16 == 0 {
            return None;
        }
        let d = &self.decks[usize::from(x >= self.wa / 2)];
        let v = H - 1 - y + d.dy;
        let rel = x - d.x0;
        if rel < 0 || rel >= d.w || v > d.h + 1 {
            return None;
        }
        self.layers(d, x, y, rel, v).map(|c| scale(c, self.k16))
    }

    /// Neon della balconata: ciano a sinistra, il colore dell'avversario a destra (i tifosi).
    fn neon(&self, d: &Deck) -> Rgb8 {
        if d.fans { self.acc } else { CIANO }
    }

    /// Luce del muro dietro il pubblico: magenta a sinistra, il colore dell'avversario a destra.
    fn backlight(&self, d: &Deck) -> Rgb8 {
        if d.fans { self.acc } else { MAGENTA }
    }

    fn layers(&self, d: &Deck, x: i32, y: i32, rel: i32, v: i32) -> Option<Rgb8> {
        let even = (x + y) & 1 == 0;
        // pistoni sotto la balconata mentre sale
        if v < 0 {
            if !d.lifting {
                return None;
            }
            let p = [d.w * 22 / 100, d.w * 78 / 100];
            return p.iter().find_map(|&px| match rel - px {
                -2 | 2 => Some(GRAFITE),
                -1 | 1 => Some(ACCIAIO),
                0 if d.braking && (v + (self.f / 2) as i32) % 4 == 0 => Some(self.neon(d)),
                0 => Some(CROMO_MEDIO),
                _ => None,
            });
        }
        // pilastri ai capi, con la luce rossa
        if rel < PILLAR || rel >= d.w - PILLAR {
            let edge = rel == 0 || rel == d.w - 1;
            if v == d.h - 2 && rel == if rel < PILLAR { 1 } else { d.w - 2 } && d.beacon {
                return Some(ROSSO);
            }
            return Some(if edge { ACC_SCURO } else { PALAZZO });
        }
        let neon = self.neon(d);
        // il parapetto
        if v <= PARAPET {
            if v == PARAPET {
                return Some(scale(neon, 14));
            }
            if v == 0 {
                return Some(ACC_SCURO);
            }
            if (rel - PILLAR) % 24 == 0 {
                return Some(ACC_SCURO);
            }
            // fila di LED in fondo che scorre (durante la ola e la raffica lampeggia piena)
            if v == 1 && rel % 2 == 0 && d.leds {
                let col = (rel / 2 + (self.f / 3) as i32) as u32;
                let bits = mix16((col / 5) ^ (d.id << 9));
                let lit = bits & 3 != 0 && col % 5 != 4;
                if self.burst && (self.f / 4).is_multiple_of(2) {
                    return Some(scale(neon, 13));
                }
                return Some(if lit { scale(neon, 7) } else { NOTTE });
            }
            return Some(GRAFITE);
        }
        // alone della striscia al neon sul primo pezzo del muro
        if v == PARAPET + 1 && even {
            return Some(scale(neon, 5));
        }
        if let Some(c) = self.crowd(d, rel, v) {
            return Some(c);
        }
        // bordo in cima al muro
        if v == d.h + 1 {
            return Some(scale(self.backlight(d), 6));
        }
        // il muro illuminato dietro il pubblico: più chiaro dietro le teste della fila in alto, a
        // retino nei passaggi
        let t = match v {
            ..=16 => 3,
            17..=20 => 3 + u32::from(even),
            21..=25 => 5,
            _ => 3,
        };
        Some(scale(self.backlight(d), t))
    }

    /// Il pubblico in controluce: tre file (j = 0 la più vicina, in basso) di sagome scure, una
    /// ogni 4 pixel (spalle larghe 4, testa larga 2), con qualche posto vuoto. La ola e i flash
    /// seguono le regole del pubblico delle navi.
    fn crowd(&self, d: &Deck, rel: i32, v: i32) -> Option<Rgb8> {
        for j in 0..ROWS {
            let dv = v - (PARAPET + 1 + j * 4);
            if !(0..=7).contains(&dv) {
                continue;
            }
            let q = rel - PILLAR - 1 - j * 2;
            let n = (d.w - 2 * PILLAR - 2 - j * 2) / 4;
            let (k, o) = (q.div_euclid(4), q.rem_euclid(4));
            if q < 0 || k >= n {
                continue;
            }
            let id = (d.id << 10) | ((j as u32) << 8) | k as u32;
            let h1 = mix16(mix16(id));
            if h1 < 9000 {
                continue;
            }
            let px = d.x0 + PILLAR + 1 + j * 2 + 4 * k;
            let up = match self.wave {
                Some((df, left)) => {
                    let run = WAVE_SPEED * df as i32;
                    let dd = if left { run - px } else { px - (self.wa - run) };
                    if dd > 0 && dd < 18 {
                        2
                    } else if (18..34).contains(&dd) {
                        1
                    } else {
                        0
                    }
                }
                None => i32::from((self.alive + ((h1 >> 10) & 31)).is_multiple_of(31)),
            };
            // flash dei telefoni alzati sopra la testa
            let fh = mix16(id ^ self.flash_mix);
            if fh < self.flash_thr {
                if o == 1 && dv == up + 5 {
                    return Some(WHITE);
                }
                if fh < (self.flash_thr >> 1) && (o - 1).abs() + (dv - up - 5).abs() == 1 {
                    return Some(FLASH_GRAY);
                }
            }
            // le file lontane un po' meno nere
            let body = [NOTTE, BODY_MID, GRAFITE][j as usize];
            let lean = ((h1 >> 9) & 1) as i32;
            if (up..=up + 1).contains(&dv) || (dv == up + 2 && (1 - lean..=3 - lean).contains(&o)) {
                return Some(body);
            }
            let head_lo = 2 - lean;
            if (up + 3..=up + 4).contains(&dv) && (head_lo..=head_lo + 1).contains(&o) {
                // il bordo della testa preso dalla luce del muro
                if dv == up + 4 && o == head_lo + 1 {
                    return Some(scale(self.backlight(d), 8));
                }
                return Some(body);
            }
            // braccia alzate nella ola
            if up == 2 && (up + 3..=up + 5).contains(&dv) && (o == 0 || o == 3) {
                return Some(body);
            }
            // tifosi a destra: il bastoncino luminoso, che si alza con la ola
            if d.fans && (h1 >> 3) & 3 == 2 && o == 3 && (up + 3 + i32::from(up > 0)..=up + 4 + i32::from(up > 0)).contains(&dv) {
                return Some(scale(self.acc, if (self.f / 8 + k as u32).is_multiple_of(3) { 16 } else { 11 }));
            }
            // a sinistra qualche schermo di telefono acceso
            if !d.fans && (h1 >> 3) & 7 == 5 && o == 0 && dv == up + 3 {
                return Some(scale(CIANO, 6));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACC: Rgb8 = [60, 200, 220];

    #[test]
    fn the_decks_leave_the_gap_for_the_centre_line() {
        let now = Now77::new(320, 500, None, Context::default(), ACC, 16);
        for y in H - 30..H {
            for x in 155..166 {
                assert!(now.pixel(x, y).is_none(), "x={x} y={y}");
            }
        }
        assert!((H - 30..H).any(|y| now.pixel(80, y).is_some()));
    }

    #[test]
    fn a_point_lifts_the_crowd_from_the_scorer_side() {
        let changed = |a: &Now77, b: &Now77| -> Vec<i32> {
            (0..320).filter(|&x| (H - 30..H).any(|y| a.pixel(x, y) != b.pixel(x, y))).collect()
        };
        let start = Now77::new(320, 1010, Some((1010, true)), Context::default(), ACC, 16);
        let now = Now77::new(320, 1010, Some((1000, true)), Context::default(), ACC, 16);
        let xs = changed(&now, &start);
        assert!(!xs.is_empty() && xs.iter().all(|&x| x < 60), "{xs:?}");
    }

    #[test]
    fn the_decks_rise_from_below_at_the_start() {
        let early = Now77::new(320, 10, None, Context { intro_f: 10, ..Default::default() }, ACC, 16);
        // all'inizio le balconate sono sotto lo schermo: si vedono al più le cime dei pistoni
        assert!((0..320).all(|x| (H - 30..H - 4).all(|y| early.pixel(x, y).is_none())));
        let done = Now77::new(320, 200, None, Context::default(), ACC, 16);
        assert!((0..160).any(|x| done.pixel(x, H - 1 - PARAPET) == Some(scale(CIANO, 14))));
    }

    #[test]
    fn camera_flashes_grow_denser_at_match_point_and_decisive_point() {
        let count_white = |ctx: Context, point: Option<(u32, bool)>| -> usize {
            let mut total = 0;
            for f in 500..560 {
                let now = Now77::new(320, f, point, ctx, ACC, 16);
                for y in H - 30..H - 10 {
                    for x in 16..140 {
                        if now.pixel(x, y) == Some(WHITE) {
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
}
