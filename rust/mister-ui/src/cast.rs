//! Personaggi e disposizione comuni alla scelta della racchetta (pick.rs), allo schermo VS
//! (intro.rs) e alla sfilata del finale (ending.rs), come `paddle_ui.rs` del gioco Rust: le
//! posizioni sono pixel del campo 320x240 sulle righe di caratteri del C64 (40x25 da `TOP`).
//!
//! I ritratti (assets::portraits) hanno 4 bit per pixel, il ruolo del colore + 1, e la tavolozza del
//! personaggio da `pal::PORTRAIT`. I grandi hanno le righe una dopo l'altra (11 parole, non 16): si
//! leggono con la tabella delle righe, scritta una volta per frame ([`Cast::big`]). Grandi e medi
//! stanno nella DDR3: si disegnano dalla finestra ([`crate::win`]), dopo la copia.

use crate::Img;
use crate::assets::game::{KIND_H, PW};
use crate::assets::{IMG_NAME, pads, portraits};
use crate::dl::{Dl, text_w};
use crate::pal::{PADS, PADS_OMEGA, PORTRAIT};

/// prima riga della griglia di caratteri del C64 nello schermo 320x240
pub const TOP: i32 = 20;
pub const PORTRAIT_W: i32 = 88;
pub const PORTRAIT_H: i32 = 104;
/// colonna dei ritratti grandi di ciascun lato
pub const PORTRAIT_X: [i32; 2] = [0, 320 - PORTRAIT_W];
/// centro delle racchette nel campo di ciascun lato
pub const PADDLE_X: [i32; 2] = [14 * 8 + 4, 25 * 8 + 4];
/// centro di ciascuna metà, per le frasi e i comandi
pub const HALF_X: [i32; 2] = [80, 240];
/// OMEGA nelle tabelle dei ritratti (dopo i sette tipi)
pub const OMEGA: usize = 7;

/// Vero se il ritratto originale del personaggio `k` (nell'ordine di `PaddleKind`: 0 ARCADE,
/// 1 TITAN, 2 HAMMER, 3 TWIST, 4 BLASTER, 5 RUSH, 6 GUARDIAN; 7 = OMEGA) guarda verso sinistra.
/// I personaggi frontali o rivolti a destra restituiscono `false`.
/// Deve restare allineata a `portraits::faces_left` in `rust/game/src/portraits.rs`.
pub const fn faces_left(k: usize) -> bool {
    matches!(k, 0 | 2 | 3)
}

/// Vero se il ritratto grande del personaggio `k` sul lato `side` (`0` = sinistra, `1` = destra)
/// va specchiato in orizzontale per guardare verso il centro dello schermo:
/// `(lato == destra) XOR (il ritratto originale guarda a sinistra)`.
pub const fn flip_for_side(k: usize, side: usize) -> bool {
    (side == 1) ^ faces_left(k)
}

/// Centro verticale della riga di caratteri `row`.
pub const fn line(row: i32) -> i32 {
    TOP + row * 8 + 4
}

/// Base della tavolozza del personaggio `k` (i sette tipi, poi OMEGA).
pub const fn pal_of(k: usize) -> u8 {
    PORTRAIT + 8 * k as u8
}

/// Scritta del font 8x8 centrata nel punto (cx, cy).
#[inline(never)]
pub fn centered(d: &mut Dl, s: &[u8], cx: i32, cy: i32, c: u8) {
    d.text(cx - text_w(s) / 2, cy - 4, s, c, 0);
}

/// Il nome disegnato del tipo `kind` (assets/titles) centrato in (cx, cy), nei colori `pal`.
#[inline(never)]
pub fn name_art(d: &mut Dl, kind: u32, cx: i32, cy: i32, pal: u8) {
    let img = &IMG_NAME[kind as usize];
    d.img(cx - img.w as i32 / 2, cy - img.h as i32 / 2, img, pal);
}

/// Centro x di un nome disegnato largo `w` sotto il ritratto di centro `mid`, dentro lo schermo.
pub fn name_x(mid: i32, w: i32) -> i32 {
    let half = w / 2 + 2;
    mid.clamp(half, 320 - half)
}

/// Ritratti dei personaggi nel frame in disegno.
pub struct Cast {
    /// tabella delle righe dei ritratti grandi (scritta al primo che serve)
    rows: Option<u32>,
}

impl Cast {
    pub const fn new() -> Self {
        Self { rows: None }
    }

    /// Ritratto grande del personaggio `k` con l'angolo in (x, y); `mirror` lo specchia in orizzontale.
    #[inline(never)]
    pub fn big(&mut self, d: &mut Dl, k: usize, x: i32, y: i32, mirror: bool) {
        let lt = match self.rows {
            Some(lt) => lt,
            None => {
                let mut rows = [0i32; PORTRAIT_H as usize];
                for (v, row) in rows.iter_mut().enumerate() {
                    *row = v as i32 * portraits::BIG_ROW_WORDS;
                }
                let lt = d.lines(&rows);
                self.rows = Some(lt);
                lt
            }
        };
        // dalla DDR3: 4 posti nella finestra (2 mostrati e 2 per il cambio senza strappi)
        let words = (portraits::BIG_ROW_WORDS * PORTRAIT_H) as u16;
        let Some(img) = d.ddr(&portraits::BIG[k], words, words, 4) else { return };
        let mut o = d.img_obj(x, y, &img, pal_of(k));
        o.lt = Some(lt);
        o.ltrow = true;
        o.fx = mirror;
        d.push(&o);
    }
}

/// Immagine di un ritratto (casella) del personaggio `k`.
#[inline(never)]
pub fn portrait(d: &mut Dl, img: &Img, k: usize, x: i32, y: i32) {
    d.img(x, y, img, pal_of(k));
}

/// Ritratto medio (della sfilata, nella DDR3) del personaggio `k`: 9 posti nella finestra (8 mostrati
/// e uno per il cambio senza strappi).
#[inline(never)]
pub fn mid_portrait(d: &mut Dl, img: &Img, k: usize, x: i32, y: i32) {
    let words = img.h << img.stride_sh;
    if let Some(img) = d.ddr(img, words, words, 9) {
        d.img(x, y, &img, pal_of(k));
    }
}

/// Riquadro vuoto spesso `t` pixel verso l'interno del rettangolo (x, y, w, h).
#[inline(never)]
pub fn frame(d: &mut Dl, x: i32, y: i32, w: i32, h: i32, t: i32, c: u8) {
    d.rect(x, y, w, t, c);
    d.rect(x, y + h - t, w, t, c);
    d.rect(x, y + t, t, h - 2 * t, c);
    d.rect(x + w - t, y + t, t, h - 2 * t, c);
}

/// Booster accesi sopra la racchetta (stessi argomenti): `stage` 3 l'accensione con il
/// lampo agli ugelli, 2 o 1 le fiamme lunghe (come `Boost` di paddle_ui.rs, senza scia), 0 niente.
#[inline(never)]
pub fn paddle_boost(d: &mut Dl, kind: u32, cx: i32, cy: i32, right: bool, stage: u32) {
    if stage > 0 {
        pad_image_ex(d, &pads::BOOST[(stage < 3) as usize], kind, cx, cy, right, false, None, PADS);
    }
}

/// Racchetta del tipo `kind` dritta, senza le immagini del RUSH: le forme di OMEGA, rosse (`omega`) o
/// bianche nel lampo.
#[inline(never)]
pub fn plain_paddle(d: &mut Dl, kind: u32, cx: i32, cy: i32, right: bool, omega: bool) {
    pad_image_ex(d, &pads::PLAIN, kind, cx, cy, right, false, None, if omega { PADS_OMEGA } else { PADS });
}

/// Racchetta del tipo `kind` allungata orizzontalmente di `1 << sx` (`0=1x, 1=2x, 2=4x`) centrata
/// in `(cx, cy)`: usata nello scatto iperspaziale del finale.
#[inline(never)]
pub fn paddle_warp(d: &mut Dl, kind: u32, cx: i32, cy: i32, right: bool, sx: u32) {
    let (img, _t0, r0) = &pads::PLAIN[kind as usize];
    let w = (img.w as i32) << sx;
    let mut o = d.img_obj(cx - w / 2, cy - (KIND_H[kind as usize] >> 1) + r0, img, PADS);
    o.w = w;
    o.sx = sx;
    o.fx = !right;
    d.push(&o);
}

/// Immagine della racchetta `kind` di `set` (colonna t = 0 al retro del corpo, specchiata se è
/// rivolta a sinistra, specchiata in verticale se `fy` e con eventuale ritaglio orizzontale
/// `clip_x`) centrata in `(cx, cy)`, con la tavolozza da `base`.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn pad_image_ex(
    d: &mut Dl,
    set: &[(Img, i32, i32); 7],
    kind: u32,
    cx: i32,
    cy: i32,
    right: bool,
    fy: bool,
    clip_x: Option<(i32, i32)>,
    base: u8,
) {
    let (img, t0, r0) = &set[kind as usize];
    let xa = cx - PW / 2;
    let xb = xa + PW - 1;
    let x = if right { xa + t0 } else { xb - t0 - img.w as i32 + 1 };
    let mut o = d.img_obj(x, cy - (KIND_H[kind as usize] >> 1) + r0, img, base);
    o.fx = !right;
    o.fy = fy;
    if let Some((x0, x1)) = clip_x {
        o = o.clip(x0, x1, 0, 240);
    }
    d.push(&o);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portrait_flip_rule_faces_center_on_both_sides() {
        let expected: [(usize, bool); 8] = [
            (0, true),  // ARCADE
            (1, false), // TITAN
            (2, true),  // HAMMER
            (3, true),  // TWIST
            (4, false), // BLASTER
            (5, false), // RUSH
            (6, false), // GUARDIAN
            (OMEGA, false),
        ];
        for (k, left) in expected {
            assert_eq!(faces_left(k), left);
            assert_eq!(flip_for_side(k, 0), left);
            assert!(!(faces_left(k) ^ flip_for_side(k, 0)));
            assert_eq!(flip_for_side(k, 1), !left);
            assert!(faces_left(k) ^ flip_for_side(k, 1));
        }
    }
}
