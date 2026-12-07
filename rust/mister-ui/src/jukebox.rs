//! JUKEBOX (voce Jukebox dell'OSD, sbloccata battendo OMEGA o con le iniziali BAS), come
//! rust/game/src/jukebox.rs: la stanza del brano. Sotto c'è lo sfondo animato del suo avversario (bg.rs,
//! il tema del brano; pong_top lo mostra dove lo schermo a oggetti è trasparente); a sinistra il ritratto,
//! a destra il nome disegnato con la posizione, sotto le tre voci del SID come tracce di oscilloscopio una
//! sotto l'altra nel colore del personaggio. OMEGA: il suo ritratto, il logo viola, la sezione che suona e
//! le tracce nel suo viola (lo sfondo nel colore della forma della sezione); il finale: i sette ritratti
//! piccoli e il giallo. Brani, comandi e sezioni di OMEGA sono di pong_top (jb_*): qui il disegno.
//!
//! Le tracce sono una linea continua sottile nell'immagine scrivibile del motore (map::GRAM, un'immagine a
//! 1 bit per voce, di SCOPE_W punti disegnata larga il doppio), riscritta a ogni frame dagli oscilloscopi
//! di sid_scope: una finestra di 120 ms agganciata al primo passaggio per lo zero in salita
//! (omega::trigger).

use crate::arcade;
use crate::assets::game::KIND_NAMES;
use crate::assets::{IMG_NAME, IMG_NAME_OMEGA, portraits};
use crate::cast::{Cast, OMEGA, centered, pal_of, portrait};
use crate::dl::{CLASS_A, Dl, Kind, Obj};
use crate::map;
use crate::omega::{self, SEARCH, WINDOW};
use crate::pal::{ACCENT, DIM, GRAY, TL_OMEGA, WHITE};
use crate::regs::{Omega, Regs};

/// Brani: i temi nell'ordine della scala (tipi di PaddleKind), il finale, OMEGA.
const TRACKS: u32 = 9;
pub const LADDER: [usize; 7] = [0, 3, 2, 1, 4, 5, 6];
/// Tracce delle tre voci: da LANE_X, larghe LANE_W (immagini di SCOPE_W punti a 1 bit disegnate larghe il
/// doppio), alte LANE_H, la prima centrata su LANE_Y e le altre LANE_GAP righe più giù.
const LANE_X: i32 = 116;
const SCOPE_W: i32 = 96;
const LANE_W: i32 = 2 * SCOPE_W;
const LANE_Y: i32 = 120;
const LANE_GAP: i32 = 28;
const LANE_H: i32 = 25;
/// Immagine di ogni traccia: LANE_H righe di ROW_WORDS parole (SCOPE_W punti nei primi bit).
const ROW_WORDS: usize = 4;
const IMG_WORDS: usize = ROW_WORDS * LANE_H as usize;
const _: () = assert!(3 * IMG_WORDS <= map::GRAM_WORDS as usize && SCOPE_W <= 32 * ROW_WORDS as i32);
/// Scala piena (16 bit della via diretta, musica al 100%): SCOPE_FULL di scope.rs rispetto a NET_PEAK.
const SCOPE_FULL: i32 = omega::NET_PEAK * 35 / 24;
/// Il personaggio a sinistra, il nome a destra (centro), la posizione sotto.
const PORTRAIT_POS: (i32, i32) = (14, 32);
const NAME_C: (i32, i32) = (214, 52);

/// Di chi è il brano: un avversario (tipo di PaddleKind), OMEGA nella sua sezione, il finale.
#[derive(Clone, Copy)]
enum Look {
    Kind(usize),
    Omega(u32),
    Ending,
}

fn look(o: &Omega) -> Look {
    match o.track {
        t @ 0..=6 => Look::Kind(LADDER[t as usize]),
        7 => Look::Ending,
        _ => Look::Omega(o.section.min(6)),
    }
}

#[inline(never)]
pub fn draw(r: &Regs, o: &Omega, d: &mut Dl) {
    d.class = CLASS_A;
    // niente fondo: sotto c'è lo sfondo del brano (nero dove non c'è)
    let look = look(o);
    // colore delle tracce e delle scritte del brano (l'accento del personaggio, il viola di OMEGA, il
    // giallo per il finale) e della riga di base delle tracce (il suo tono scuro)
    let (acc, base) = match look {
        Look::Kind(k) => (pal_of(k) + 6, pal_of(k) + 7),
        Look::Omega(_) => (pal_of(OMEGA) + 6, pal_of(OMEGA) + 7),
        Look::Ending => (ACCENT, DIM),
    };
    arcade::title(d, b"JUKEBOX", 12);
    let mut cast = Cast::new();
    let (px, py) = PORTRAIT_POS;
    match look {
        Look::Kind(k) => {
            cast.big(d, k, px, py, false);
            let img = &IMG_NAME[k];
            d.img(NAME_C.0 - img.w as i32 / 2, NAME_C.1 - img.h as i32 / 2, img, name_tl!(k));
        }
        Look::Omega(sec) => {
            cast.big(d, OMEGA, px, py, false);
            let img = &IMG_NAME_OMEGA;
            d.img(NAME_C.0 - img.w as i32 / 2, NAME_C.1 - img.h as i32 / 2, img, TL_OMEGA);
            // la sezione che suona: il numero e la forma
            let mut s = [b' '; 20];
            let mut n = 0;
            for &c in b"SECTION ".iter().chain(&[b'1' + sec as u8, b' ', b' ']).chain(KIND_NAMES[LADDER[sec as usize]]) {
                s[n] = c;
                n += 1;
            }
            centered(d, &s[..n], NAME_C.0, 98, acc);
        }
        Look::Ending => {
            // i sette in due file sfalsate
            for (i, &k) in LADDER.iter().enumerate() {
                let (col, row) = (i as i32 % 4, i as i32 / 4);
                portrait(d, &portraits::SMALL[k], k, 6 + col * 34 + row * 17, 36 + row * 34);
            }
            centered(d, b"ENDING", NAME_C.0, NAME_C.1, ACCENT);
        }
    }
    // la posizione, con le frecce del cambio (più giù sotto il logo di OMEGA, che è più alto)
    let nav_y = if matches!(look, Look::Omega(_)) { 84 } else { 76 };
    let nav = [b'<', b' ', b' ', b'1' + o.track.min(TRACKS - 1) as u8, b'/', b'0' + TRACKS as u8, b' ', b' ', b'>'];
    centered(d, &nav, NAME_C.0, nav_y, WHITE);
    // le tre voci, una sotto l'altra, senza riquadri: la riga di base nel tono scuro e la traccia
    let gain = if o.music_off { 0 } else { omega::music_gain(o.music_vol) };
    let full = SCOPE_FULL * gain / 64;
    let mut bits = [0u32; IMG_WORDS];
    for v in 0..3 {
        let mid = LANE_Y + v * LANE_GAP;
        d.rect(LANE_X, mid, LANE_W, 1, base);
        centered(d, &[b'1' + v as u8], LANE_X - 9, mid + 1, GRAY);
        for b in bits.iter_mut() {
            *b = 0;
        }
        let half = LANE_H / 2;
        let put = |c: i32, y: i32, bits: &mut [u32; IMG_WORDS]| {
            bits[y as usize * ROW_WORDS + (c / 32) as usize] |= 1 << (31 - (c & 31));
        };
        if o.playing && full > 0 {
            let mut x = [0i32; SEARCH + WINDOW];
            omega::read_voice(d, o.scope_wptr, v as u32, true, &mut x);
            let i0 = omega::trigger(&x);
            let mut prev = -1;
            for c in 0..SCOPE_W {
                let i = (i0 + c as usize * (WINDOW - 1) / (SCOPE_W as usize - 1)).min(x.len() - 1);
                let y = (half - (x[i] * (half - 1) / full).clamp(-(half - 1), half - 1)).clamp(0, LANE_H - 1);
                // linea continua: nella colonna, dal punto di prima a questo
                let p = if prev < 0 { y } else { prev };
                for yy in p.min(y)..=p.max(y) {
                    put(c, yy, &mut bits);
                }
                prev = y;
            }
        } else {
            // fermo: la traccia piatta sulla riga di base
            for c in 0..SCOPE_W {
                put(c, half, &mut bits);
            }
        }
        let at = v as u32 * IMG_WORDS as u32;
        d.port().write_block(map::GRAM + at, &bits);
        let mut ob = Obj::new(Kind::Img, LANE_X, mid - half, LANE_W, LANE_H);
        ob.base = map::GRAM_BASE as u32 + at;
        ob.ssh = 2;
        ob.bpp = 0;
        ob.sx = 1;
        ob.ca = acc;
        ob.class = d.class;
        d.push(&ob);
    }
    let (state, c): (&[u8], u8) = if !o.playing {
        (b"STOPPED", GRAY)
    } else if o.music_off {
        (b"MUSIC VOLUME 0%", WHITE)
    } else {
        (b"PLAYING", WHITE)
    };
    centered(d, state, 160, 206, c);
    centered(d, b"UP/DOWN: TRACK   A: STOP/PLAY", 160, 224, GRAY);
    let _ = r;
}
