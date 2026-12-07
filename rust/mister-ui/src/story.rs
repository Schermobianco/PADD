//! La storia di PADD (`assets/story/story.json`, come `rust/game/src/story.rs`): l'introduzione
//! nell'attract (modo M_STORY), la scheda dell'avversario prima dello schermo VS (la prima parte di
//! M_INTRO, `ch_card` di pong_top), le righe dell'allarme di OMEGA, il finale del personaggio del giocatore
//! (nella parte del campione del finale, da `ending::STORY_AT`) e le righe della fine di OMEGA.
//!
//! Le illustrazioni (320x240 a 16 colori) sono nella ROM del firmware, compresse
//! (`tools/gen_mister_ui.py`, `story_pack`): `Unpack` le scrive nel banco nascosto dello sfondo
//! (bg_render.v) qualche riga per frame, con lo sfondo spento; finita l'immagine i banchi si scambiano e
//! da lì si cambia solo la tavolozza: l'entrata dal nero e l'uscita verso il nero (`fade`, gli stessi
//! conti interi del PC). I gruppi di colori animati (`animate`) non li usa nessuna illustrazione. Le scritte escono una
//! lettera ogni `CHAR_FRAMES` frame, ferme dove starà la riga intera, con un'ombra nera di un pixel.

use crate::assets::story as s;
use crate::assets::{IMG_NAME, IMG_NAME_OMEGA};
use crate::cast::{Cast, OMEGA, PORTRAIT_W, pal_of};
use crate::dl::{CLASS_A, Dl, text_w};
use crate::pal::{BLACK, GRAY, TL_OMEGA, WHITE, YELLOW};
use crate::regs::{self, Regs, field};
use crate::{Port, map};

const W: i32 = 320;
const H: i32 = 240;
/// Righe dell'illustrazione decompresse e scritte in un frame.
const ROWS_PER_FRAME: i32 = 24;
/// Riga in alto dell'ultima scritta sotto le illustrazioni (al centro 226, come `story::BOTTOM` del PC).
pub const BOTTOM: i32 = 222;
/// Scheda: angolo del ritratto grande, centro del nome, riga del mestiere (la casa 12 pixel sotto).
const CARD_PORTRAIT_Y: i32 = 14;
const CARD_NAME_Y: i32 = 136;
const CARD_JOB_Y: i32 = 162;
/// Allarme: la seconda riga della storia centrata qui (come `WARNING_LINES_Y` del PC), dopo i tre
/// lampeggi della targa.
const WARNING_LINES_Y: i32 = 180;
const WARNING_TYPE_AT: i32 = 135;
/// La viola di OMEGA nella tavolozza dello schermo a oggetti.
const OMEGA_INK: u8 = TL_OMEGA + 4;

// ------------------------------------------------------------------ illustrazioni

/// Decompressione di un'illustrazione nello sfondo, a pezzi (vedi l'intestazione).
pub struct Unpack {
    /// illustrazione in corso (255 nessuna) e se è tutta nel banco mostrato
    img: u8,
    ready: bool,
    /// lettura nei dati compressi, pixel scritti, gettone in corso (letterali o copia che restano)
    src: usize,
    out: u32,
    lit: u16,
    nib: bool,
    copy: u16,
    dist: u16,
    ring: [u8; 1024],
}

impl Unpack {
    pub const fn new() -> Self {
        Self { img: 255, ready: false, src: 0, out: 0, lit: 0, nib: false, copy: 0, dist: 0, ring: [0; 1024] }
    }

    /// Nessuna illustrazione: la prossima riparte da capo.
    pub fn drop(&mut self) {
        self.img = 255;
    }

    #[inline(always)]
    fn pixel(&mut self, data: &[u8]) -> u8 {
        let v = if self.copy > 0 {
            self.copy -= 1;
            self.ring[(self.out.wrapping_sub(u32::from(self.dist)) & 1023) as usize]
        } else if self.lit > 0 {
            self.lit -= 1;
            let b = data[self.src];
            let v = if self.nib {
                self.src += 1;
                b & 15
            } else {
                b >> 4
            };
            self.nib = !self.nib;
            // fine dei letterali a metà byte: il byte dopo è un gettone
            if self.lit == 0 && self.nib {
                self.src += 1;
                self.nib = false;
            }
            v
        } else {
            let c = data[self.src];
            self.src += 1;
            if c < 0x80 {
                self.lit = u16::from(c) + 1;
                self.nib = false;
            } else {
                self.copy = u16::from((c >> 2) & 31) + 3;
                self.dist = (u16::from(c & 3) << 8) | u16::from(data[self.src]);
                self.src += 1;
            }
            return self.pixel(data);
        };
        self.ring[(self.out & 1023) as usize] = v;
        self.out += 1;
        v
    }

    /// L'illustrazione `img` con la tavolozza al frame `f` e la luce `k` (`fade`): la scrive (le prime
    /// volte) o cambia solo i colori. Restituisce se è a schermo.
    #[inline(never)]
    pub fn show(&mut self, img: usize, f: i32, k: i32, p: &mut dyn Port) -> bool {
        let (data, base, groups) = (s::IMAGES[img].0, &s::IMAGES[img].1, s::IMAGES[img].2);
        if self.img != img as u8 {
            *self = Self { img: img as u8, ..Self::new() };
        }
        if !self.ready {
            let row = (self.out / W as u32) as i32;
            p.write(map::BG_CUR, (row as u32) << 9);
            let end = ((row + ROWS_PER_FRAME).min(H) * W) as u32;
            while self.out < end {
                let mut w = 0u32;
                for j in 0..8 {
                    w |= u32::from(self.pixel(data)) << (4 * j);
                }
                p.write(map::BG_PX8, w);
            }
            if self.out < (W * H) as u32 {
                // ancora a metà: lo sfondo resta spento (si vede il nero)
                p.write(map::BG_CTRL, 0);
                return false;
            }
            self.ready = true;
            p.write_block(map::BG_PAL, &dim(animate(base, groups, f), k));
            p.write(map::BG_CTRL, 3);
            return true;
        }
        p.write_block(map::BG_PAL, &dim(animate(base, groups, f), k));
        p.write(map::BG_CTRL, 1);
        true
    }

    /// PADD 77: la città `img` dietro il campo (bg.rs) con la tavolozza `pal`, come `show`.
    #[cfg(feature = "padd77")]
    #[inline(never)]
    pub fn show_city(&mut self, img: usize, pal: &[u32; 16], p: &mut dyn Port) -> bool {
        let data = s::IMAGES[img].0;
        if self.img != img as u8 {
            *self = Self { img: img as u8, ..Self::new() };
        }
        if !self.ready {
            let row = (self.out / W as u32) as i32;
            p.write(map::BG_CUR, (row as u32) << 9);
            let end = ((row + ROWS_PER_FRAME).min(H) * W) as u32;
            while self.out < end {
                let mut w = 0u32;
                for j in 0..8 {
                    w |= u32::from(self.pixel(data)) << (4 * j);
                }
                p.write(map::BG_PX8, w);
            }
            if self.out < (W * H) as u32 {
                p.write(map::BG_CTRL, 0);
                return false;
            }
            self.ready = true;
            p.write_block(map::BG_PAL, pal);
            p.write(map::BG_CTRL, 3);
            return true;
        }
        p.write_block(map::BG_PAL, pal);
        p.write(map::BG_CTRL, 1);
        true
    }
}

/// `a` verso `b` di `k`/256, canale per canale.
fn mix256(a: u32, b: u32, k: i32) -> u32 {
    let mut out = 0;
    for sh in [16, 8, 0] {
        let (x, y) = (((a >> sh) & 255) as i32, ((b >> sh) & 255) as i32);
        out |= (((x * (256 - k) + y * k) >> 8) as u32) << sh;
    }
    out
}

/// La tavolozza `base` animata al frame `f` (gruppi: primo colore, fine, animazione 0 ferma, 1 giro,
/// 2 respiro, 3 riflesso), come `animate` di rust/game/src/story.rs.
pub fn animate(base: &[u32; 16], groups: &[(u8, u8, u8)], f: i32) -> [u32; 16] {
    let mut pal = *base;
    for &(a, b, anim) in groups {
        let n = i32::from(b - a);
        for i in a..b {
            let j = i32::from(i - a);
            pal[i as usize] = match anim {
                1 => base[(i32::from(a) + (j + f / 8).rem_euclid(n)) as usize],
                2 => {
                    let ph = f.rem_euclid(88);
                    let k = 210 + (if ph < 44 { ph } else { 88 - ph }) * 77 / 44;
                    let c = base[i as usize];
                    let mut out = 0;
                    for sh in [16, 8, 0] {
                        out |= (((((c >> sh) & 255) as i32 * k) >> 8).min(255) as u32) << sh;
                    }
                    out
                }
                3 => {
                    let k = match ((f / 6).rem_euclid(n + 8) - j).abs() {
                        0 => 140,
                        1 => 60,
                        _ => 0,
                    };
                    mix256(base[i as usize], 0xFFFFFF, k)
                }
                _ => base[i as usize],
            };
        }
    }
    pal
}

/// La tavolozza `pal` con la luce `k` (256 piena, 0 nero).
fn dim(pal: [u32; 16], k: i32) -> [u32; 16] {
    pal.map(|c| mix256(0, c, k))
}

/// Luce di un'illustrazione (256 piena) a `f` frame dall'inizio di una scena di `len` frame: entra dal
/// nero in FADE_IN frame (se `enter`) ed esce in FADE_OUT (se `leave`), come `fade` del PC.
pub fn fade(f: i32, len: i32, enter: bool, leave: bool) -> i32 {
    let mut k = 256;
    if enter {
        k = k.min(f.max(0) * 256 / s::FADE_IN);
    }
    if leave {
        k = k.min((len - f).max(0) * 256 / s::FADE_OUT);
    }
    k
}

/// Illustrazione da mostrare nello sfondo in questo frame, con il frame della sua tavolozza e la luce:
/// le pagine dell'introduzione, il finale del personaggio; None altrove.
pub fn picture(r: &Regs) -> Option<(usize, i32, i32)> {
    if r.mode == regs::M_STORY {
        let page = (r.frame / s::PAGE_FRAMES) as usize;
        let img = s::INTRO.get(page)?.0;
        // fra due pagine con la stessa illustrazione niente dissolvenza: cambiano solo le righe
        let at = |i: usize| s::INTRO.get(i).map(|p| p.0);
        let enter = page == 0 || at(page - 1) != Some(img);
        let leave = at(page + 1) != Some(img);
        let k = fade(r.frame % s::PAGE_FRAMES, s::PAGE_FRAMES, enter, leave);
        return (img >= 0).then_some((img as usize, r.frame, k));
    }
    let pf = ending_story(r)?;
    Some((s::ENDING_ARCADE + winner(r), pf, fade(pf, s::ENDING_FRAMES, true, true)))
}

/// Nel finale, il frame dall'inizio del finale del personaggio (dopo i fuochi del campione).
fn ending_story(r: &Regs) -> Option<i32> {
    let om = regs::Omega::new(r);
    if r.mode != regs::M_ENDING || (om.won && om.shatter < s::UNPLUG_FRAMES) {
        return None;
    }
    let (pf, part) = (field(r.w[41], 0, 11) as i32, field(r.w[41], 11, 3));
    (part == 3 && pf >= crate::assets::ending::STORY_AT).then(|| pf - crate::assets::ending::STORY_AT)
}

/// Il personaggio del giocatore (registro 47, [11:9]).
fn winner(r: &Regs) -> usize {
    field(r.w[47], 9, 3).min(6) as usize
}

// ------------------------------------------------------------------ scritte

/// Colore di una riga: `accent` per il personaggio della scena.
fn ink(c: u8, accent: u8) -> u8 {
    match c {
        s::YELLOW => YELLOW,
        s::ACCENT => accent,
        s::OMEGA => OMEGA_INK,
        _ => WHITE,
    }
}

/// I primi `shown` caratteri di `t`, dove sta `t` intera centrata con l'angolo in alto alla riga `y`,
/// con un bordo nero di un pixel tutto intorno, come `typed_line` del PC: otto oggetti spostati che
/// usano gli stessi caratteri neri (una sola copia nella memoria dei caratteri), poi la scritta.
#[inline(never)]
fn typed_line(d: &mut Dl, t: &[u8], shown: usize, y: i32, c: u8) {
    let n = shown.min(t.len());
    if n == 0 {
        return;
    }
    let x = (W - text_w(t)) / 2;
    let black = d.tiles(&t[..n], BLACK);
    for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
        let o = d.text_obj(x + dx, y + dy, black, n, 0);
        d.push(&o);
    }
    d.text(x, y, &t[..n], c, 0);
}

/// Le righe `ls` (l'ultima con l'angolo alla riga `bottom`), scritte fino a `f` frame dall'inizio.
#[inline(never)]
fn lines(d: &mut Dl, ls: &[s::Line], f: i32, bottom: i32, accent: u8) {
    let mut left = (f.max(0) / s::CHAR_FRAMES) as usize;
    let n = ls.len() as i32;
    for (i, &(c, t)) in ls.iter().enumerate() {
        let k = t.len().min(left);
        left -= k;
        typed_line(d, t, k, bottom - (n - 1 - i as i32) * 12, ink(c, accent));
    }
}

/// Colore del personaggio `k` (i sette tipi, OMEGA) nella tavolozza dei ritratti (ruolo accento).
fn accent(k: usize) -> u8 {
    if k == OMEGA { OMEGA_INK } else { pal_of(k) + 6 }
}

// ------------------------------------------------------------------ schermate

/// Introduzione dell'attract (M_STORY): le righe della pagina (l'illustrazione la disegna lo sfondo,
/// `picture`); senza illustrazione le righe al centro.
pub fn intro(r: &Regs, d: &mut Dl) {
    d.class = CLASS_A;
    let page = (r.frame / s::PAGE_FRAMES) as usize;
    let Some(&(img, ls)) = s::INTRO.get(page) else { return };
    let f = r.frame % s::PAGE_FRAMES - s::TYPE_AT;
    lines(d, ls, f, if img >= 0 { BOTTOM } else { 122 }, YELLOW);
}

/// La scheda dell'avversario (prima parte di M_INTRO): il suo cielo lo disegna lo sfondo (bg.rs), qui
/// ritratto, nome, mestiere e casa e la sua frase; contro il proprio personaggio la frase della copia.
#[inline(never)]
pub fn card(r: &Regs, d: &mut Dl) {
    d.class = CLASS_A;
    let ch = r.w[2];
    let omega = field(r.w[45], 9, 1) != 0;
    let kind = field(ch, 3, 3) as usize;
    let k = if omega { OMEGA } else { kind };
    let mine = field(r.w[47], 9, 3) as usize;
    let mut cast = Cast::new();
    cast.big(d, k, W / 2 - PORTRAIT_W / 2, CARD_PORTRAIT_Y, false);
    let (img, pal) = if omega { (&IMG_NAME_OMEGA, TL_OMEGA) } else { (&IMG_NAME[kind], name_tl!(kind)) };
    d.img(W / 2 - img.w as i32 / 2, CARD_NAME_Y - img.h as i32 / 2, img, pal);
    for (t, label, y) in [(s::JOB[k], 4, CARD_JOB_Y), (s::HOME[k], 5, CARD_JOB_Y + 12)] {
        typed_line(d, t, t.len(), y - 4, WHITE);
        let x = (W - text_w(t)) / 2;
        d.text(x, y - 4, &t[..label], GRAY, 0);
    }
    let quote = if !omega && kind == mine { &s::MIRROR } else { &s::QUOTE[k] };
    let ls: [s::Line; 2] = [(s::ACCENT, quote[0]), (s::WHITE, quote[1])];
    lines(d, &ls, r.frame - s::CARD_TYPE_AT, BOTTOM, accent(k));
}

/// Le righe della storia sotto la targa dell'allarme di OMEGA.
pub fn warning(r: &Regs, d: &mut Dl) {
    lines(d, s::WARNING, r.frame - WARNING_TYPE_AT, WARNING_LINES_Y - 4, OMEGA_INK);
}

/// Il finale del personaggio del giocatore, se è il suo momento (l'illustrazione la disegna lo sfondo).
pub fn ending(r: &Regs, d: &mut Dl) -> bool {
    let Some(f) = ending_story(r) else { return false };
    d.class = CLASS_A;
    let k = winner(r);
    lines(d, s::ENDING[k], f - s::TYPE_AT, BOTTOM, accent(k));
    true
}

/// Le righe della fine di OMEGA al frame `f`: alla presa il riavvio, al rack le camere stagne.
pub fn unplug(d: &mut Dl, f: i32) {
    d.class = CLASS_A;
    if f < s::RACK_AT {
        if f < s::RACK_AT - 6 {
            lines(d, s::PLUG, f - PLUG_TYPE_AT, BOTTOM, OMEGA_INK);
        }
    } else {
        lines(d, s::RACK, f - s::RACK_AT - RACK_TYPE_AT, BOTTOM, OMEGA_INK);
    }
}

/// Fine di OMEGA: le righe della presa da questo frame, quelle del rack questi frame dopo lo stacco
/// (`PLUG_TYPE_AT`, `RACK_TYPE_AT` di ending_ui.rs).
const PLUG_TYPE_AT: i32 = 14;
const RACK_TYPE_AT: i32 = 36;

#[cfg(test)]
mod tests {
    use super::*;

    /// Il decodificatore rifà i pixel del PNG di partenza (controllati da gen_mister_ui.py): qui si
    /// controlla che legga i dati fino in fondo e senza uscire.
    #[test]
    fn every_picture_unpacks_to_the_end_of_its_data() {
        for (img, (data, _, _)) in s::IMAGES.iter().enumerate() {
            let mut u = Unpack::new();
            u.img = img as u8;
            for _ in 0..W * H {
                u.pixel(data);
            }
            assert_eq!(u.src + usize::from(u.nib), data.len(), "illustrazione {img}");
            assert_eq!((u.lit, u.copy), (0, 0));
        }
    }

    #[test]
    fn the_pictures_fade_in_and_out_like_the_pc() {
        assert_eq!(fade(0, 300, true, true), 0);
        assert_eq!(fade(s::FADE_IN, 300, true, true), 256);
        assert_eq!(fade(300, 300, true, true), 0);
        assert_eq!(fade(0, 300, false, false), 256);
        assert_eq!(dim([0xFFFFFF; 16], 128)[3], 0x7F7F7F);
    }

    #[test]
    fn the_palette_animations_stay_in_their_group() {
        let base: [u32; 16] = core::array::from_fn(|i| (i as u32 * 10) * 0x010101);
        for anim in 1..=3 {
            for f in [0, 7, 50, 1000] {
                let pal = animate(&base, &[(10, 14, anim)], f);
                assert_eq!(&pal[..10], &base[..10]);
                assert_eq!(&pal[14..], &base[14..]);
            }
        }
        assert_eq!(animate(&base, &[(10, 14, 1)], 8)[10], base[11]);
    }
}
