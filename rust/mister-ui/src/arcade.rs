//! Primitive grafiche e tavolozza arcade in stile Neo Geo condivise dalle schermate
//! `HIGH SCORES`, `PICK 3 BONUSES`, `LEVEL CLEAR` e `FINAL SCORE` sul core MiSTer (coordinate
//! 320x240), più il titolo di schermata a 1x con le tre strisce gialle corte del logo PADD
//! ([`title`]), usato da tutte le schermate e uguale al pixel a `title_stripes` di
//! `rust/game/src/arcade_ui.rs`.
//!
//! Riutilizza la `GRAM` scrivibile (`map::GRAM`, 43 parole su 512) per scacchiera, tratteggio
//! guida, corona, scintille e angolari: nessun nuovo asset in ROM né modifiche all'RTL.

use crate::dl::{Dl, Kind, Obj, text_w};
use crate::map;
use crate::pal::arc;
use crate::pal::{ACCENT, WHITE};

// ------------------------------------------------------------ layout in GRAM

const G_CHECK: u32 = 0; // 2 parole: 1 bpp scacchiera (riga pari / dispari)
const G_DASH: u32 = 2; // 4 parole: 1 bpp tratteggio guida 2 px ogni 4 px (fino a 128 px)
const G_CROWN: u32 = 6; // 6 parole: 2 bpp corona 9x6
const G_SPARK_BIG: u32 = 12; // 7 parole: 2 bpp scintilla 7x7
const G_SPARK_SM: u32 = 19; // 7 parole: 2 bpp scintilla 5x5 (centrata in 7x7)
const G_CORNER_RED: u32 = 26; // 8 parole: 2 bpp angolare rosso 8x8 con puntino oro
const G_CORNER_W: u32 = 34; // 9 parole: 1 bpp angolare bianco 9x9
const G_PLQ_CORNER: u32 = 43; // 4 parole: 2 bpp angolo smussato 4x4 del riquadro TOTAL (1=outer, 2=inner)
const GRAM_LEN: usize = 47;
/// Prima parola libera in `GRAM` dopo le primitive arcade condivise (`pick.rs` vi carica capsule, badge e slot).
pub const GRAM_FREE: u32 = GRAM_LEN as u32;

/// Codifica una riga di al più 16 pixel a 2 bpp (MSB = pixel 0).
const fn pack2(row: &[u8]) -> u32 {
    let mut w = 0u32;
    let mut i = 0;
    while i < row.len() {
        let v = (row[i] - b'0') as u32;
        w |= (v & 3) << (30 - 2 * i);
        i += 1;
    }
    w
}

/// Dati statici da copiare in `GRAM` all'inizio del frame delle schermate arcade.
const GRAM_DATA: [u32; GRAM_LEN] = [
    // G_CHECK (2)
    0xAAAA_AAAA,
    0x5555_5555,
    // G_DASH (4): 1100 1100 ... (2 px accesi, 2 spenti)
    0xCCCC_CCCC,
    0xCCCC_CCCC,
    0xCCCC_CCCC,
    0xCCCC_CCCC,
    // G_CROWN (6): 9x6 a 2 bpp (1=GOLD, 2=ORANGE)
    pack2(b"100010001"),
    pack2(b"100111001"),
    pack2(b"110111011"),
    pack2(b"111111111"),
    pack2(b"011111110"),
    pack2(b"022222220"),
    // G_SPARK_BIG (7): 7x7 a 2 bpp (1=GOLD, 2=WHITE)
    pack2(b"0001000"),
    pack2(b"0001000"),
    pack2(b"0012100"),
    pack2(b"1122211"),
    pack2(b"0012100"),
    pack2(b"0001000"),
    pack2(b"0001000"),
    // G_SPARK_SM (7): 5x5 centrata in 7x7 a 2 bpp
    pack2(b"0000000"),
    pack2(b"0001000"),
    pack2(b"0001000"),
    pack2(b"0112110"),
    pack2(b"0001000"),
    pack2(b"0001000"),
    pack2(b"0000000"),
    // G_CORNER_RED (8): 8x8 a 2 bpp (1=CORNER_RED, 2=GOLD)
    pack2(b"11111111"),
    pack2(b"10000000"),
    pack2(b"10200000"),
    pack2(b"10000000"),
    pack2(b"10000000"),
    pack2(b"10000000"),
    pack2(b"10000000"),
    pack2(b"10000000"),
    // G_CORNER_W (9): 9x9 a 1 bpp
    0xFF80_0000,
    0x8000_0000,
    0x8000_0000,
    0x8000_0000,
    0x8000_0000,
    0x8000_0000,
    0x8000_0000,
    0x8000_0000,
    0x8000_0000,
    // G_PLQ_CORNER (4): 4x4 a 2 bpp (1=bordo esterno, 2=filetto interno)
    pack2(b"0001"),
    pack2(b"0010"),
    pack2(b"0102"),
    pack2(b"1020"),
];

/// Carica le piccole bitmap condivise nella `GRAM` (43 parole).
#[inline(never)]
pub fn init_gram(d: &mut Dl) {
    d.port().write_block(map::GRAM, &GRAM_DATA);
}

// ----------------------------------------------------------- colori livelli

/// Coppia `(brillante, scuro)` per numero di livello della classifica (`1..=7`, `8 = ALL`, `9+ = ALL+`).
pub fn badge_colors(level: u32) -> (u8, u8) {
    match level {
        1 => (arc::ARCADE_FG, arc::ARCADE_BG),
        2 => (arc::TWIST_FG, arc::TWIST_BG),
        3 => (arc::HAMMER_FG, arc::HAMMER_BG),
        4 => (arc::TITAN_FG, arc::TITAN_BG),
        5 => (arc::BLASTER_FG, arc::BLASTER_BG),
        6 => (arc::BONUS_CYAN, arc::RUSH_BG),
        7 => (arc::GUARDIAN_FG, arc::GUARDIAN_BG),
        8 => (arc::GOLD, arc::HL_BG),
        _ => (arc::OMEGA_FG, arc::OMEGA_BG),
    }
}

/// Coppia `(brillante, scuro)` per indice del livello di gioco (`0..=6` scala, `7` OMEGA). In PADD 77
/// LEVEL CLEAR usa il rosa dell'accento e questa non serve.
#[cfg_attr(feature = "padd77", allow(dead_code))]
pub fn stage_colors(level: u32) -> (u8, u8) {
    match level {
        0 => (arc::ARCADE_FG, arc::ARCADE_BG),
        1 => (arc::TWIST_FG, arc::TWIST_BG),
        2 => (arc::HAMMER_FG, arc::HAMMER_BG),
        3 => (arc::TITAN_FG, arc::TITAN_BG),
        4 => (arc::BLASTER_FG, arc::BLASTER_BG),
        5 => (arc::BONUS_CYAN, arc::RUSH_BG),
        6 => (arc::GUARDIAN_FG, arc::GUARDIAN_BG),
        _ => (arc::OMEGA_FG, arc::OMEGA_BG),
    }
}

// ----------------------------------------------------------------- bande testo

pub const BANDS_TITLE: &[(i32, i32, u8)] = &[(0, 4, WHITE), (4, 8, arc::GOLD)];
pub const BANDS_P2_TITLE: &[(i32, i32, u8)] = &[(0, 4, WHITE), (4, 8, arc::BONUS_CYAN)];
pub const BANDS_P1_CUR: &[(i32, i32, u8)] = &[(0, 3, arc::CREAM), (3, 8, arc::GOLD)];
pub const BANDS_P2_CUR: &[(i32, i32, u8)] = &[(0, 3, WHITE), (3, 8, arc::BONUS_CYAN)];
pub const BANDS_FIRST: &[(i32, i32, u8)] = &[(0, 2, arc::CREAM), (2, 4, arc::GOLD_HI), (4, 8, arc::ORANGE)];
pub const BANDS_SECOND: &[(i32, i32, u8)] = &[
    (0, 2, WHITE),
    (2, 4, arc::SILVER_HI),
    (4, 5, arc::SILVER_MID),
    (5, 8, arc::SILVER_LO),
];
pub const BANDS_HL: &[(i32, i32, u8)] = &[(0, 2, arc::CREAM), (2, 5, arc::GOLD), (5, 8, arc::ORANGE)];
pub const BANDS_PERFECT: &[(i32, i32, u8)] = &[(0, 2, arc::CREAM), (2, 5, arc::GOLD_HI), (5, 8, arc::ORANGE)];
pub const BANDS_SCORE_LBL: &[(i32, i32, u8)] = &[(0, 4, WHITE), (4, 8, arc::SILVER_HI)];
pub const BANDS_FIRE_BIG: &[(i32, i32, u8)] = &[
    (0, 2, WHITE),
    (2, 4, arc::GOLD),
    (4, 5, arc::ORANGE),
    (5, 8, arc::CORNER_RED),
];

// ------------------------------------------------------------- primitive 320x240

/// Lunghezza standard (in pixel 320x240) di ciascuna delle tre strisce gialle ai lati del titolo
/// a 1x (modo 2: alte 2 px, 1 px di stacco).
pub const TITLE_STRIPE_LEN: i32 = 32;
/// Stacco (in pixel) fra le strisce e il testo del titolo.
const TITLE_STRIPE_GAP: i32 = 8;

/// Titolo di schermata a 1x: scritta 8x8 gialla piatta (`pal::ACCENT`, `#FFD225`, sempre presente
/// nella tavolozza fissa e scambiata dall'easter egg `RED`) senza ombra centrata su `x = 160` con
/// bordo alto a `ty`, affiancata ai lati dalle tre strisce gialle del logo PADD alte 2 px con 1 px
/// di stacco sulle righe `ty`, `ty + 3`, `ty + 6` (32 px per lato, stacco 8 px dal testo). Se il
/// titolo è molto largo, le strisce si accorciano simmetricamente dentro `8..312` e si saltano
/// sotto 4 px: 7 oggetti (1 senza strisce).
#[inline(never)]
pub fn title(d: &mut Dl, s: &[u8], ty: i32) {
    let tw = text_w(s);
    let tx0 = 160 - tw / 2;
    let tx1 = tx0 + tw;
    let avail = (tx0 - TITLE_STRIPE_GAP - 8).min(312 - (tx1 + TITLE_STRIPE_GAP));
    let len = TITLE_STRIPE_LEN.min(avail);
    if len >= 4 {
        for dy in [0, 3, 6] {
            d.rect(tx0 - TITLE_STRIPE_GAP - len, ty + dy, len, 2, ACCENT);
            d.rect(tx1 + TITLE_STRIPE_GAP, ty + dy, len, 2, ACCENT);
        }
    }
    d.text(tx0, ty, s, ACCENT, 0);
}

/// Numero grande 2x (codici del font) giallo piatto con ombra netta (+2, +2) come il titolo
/// (SCORE di LEVEL CLEAR e TOTAL di FINAL SCORE), centrato su `x` con bordo alto a `y`: 2 oggetti.
#[inline(never)]
pub fn codes_big(d: &mut Dl, codes: &[u8], x: i32, y: i32) {
    let vis_w = (8 * codes.len() as i32 - 1) << 1;
    let x0 = x - vis_w / 2;
    let mut buf = [(0u8, 0u8); 16];
    let n = codes.len().min(buf.len());
    for i in 0..n {
        buf[i] = (codes[i], arc::TITLE_SHADOW);
    }
    let sh = d.codes(&buf[..n]);
    let o = d.text_obj(x0 + 2, y + 2, sh, n, 1);
    d.push(&o);
    for i in 0..n {
        buf[i] = (codes[i], arc::GOLD);
    }
    let fg = d.codes(&buf[..n]);
    let o = d.text_obj(x0, y, fg, n, 1);
    d.push(&o);
}

/// Riquadro ad angoli smussati con doppia cornice (TOTAL di FINAL SCORE: esterno 1 px, nero 1 px,
/// interno 1 px, fondo): disegnato con un solo rettangolo di fondo, otto filetti da 1 px e quattro
/// angoli 4x4 da `GRAM` (colori del gruppo `arc::G_PLQ`), così su ogni riga di `ui_render.v` costa
/// ~300 cicli invece di sovrapporre rettangoli larghi.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn plaque(d: &mut Dl, x: i32, y: i32, w: i32, h: i32, outer: u8, inner: u8, fill: u8) {
    // sfondo interno (sulle righe centrali e sulle righe 3 / h-4)
    d.rect(x + 4, y + 3, w - 8, h - 6, fill);
    d.rect(x + 3, y + 4, 1, h - 8, fill);
    d.rect(x + w - 4, y + 4, 1, h - 8, fill);
    // bordi orizzontali esterno e interno (alti 1 px)
    d.rect(x + 4, y, w - 8, 1, outer);
    d.rect(x + 4, y + h - 1, w - 8, 1, outer);
    d.rect(x + 4, y + 2, w - 8, 1, inner);
    d.rect(x + 4, y + h - 3, w - 8, 1, inner);
    // bordi verticali esterno e interno (larghi 1 px)
    d.rect(x, y + 4, 1, h - 8, outer);
    d.rect(x + w - 1, y + 4, 1, h - 8, outer);
    d.rect(x + 2, y + 4, 1, h - 8, inner);
    d.rect(x + w - 3, y + 4, 1, h - 8, inner);
    // quattro angoli smussati 4x4 da GRAM (specchiati con fx/fy)
    let spots = [
        (x, y, false, false),
        (x + w - 4, y, true, false),
        (x, y + h - 4, false, true),
        (x + w - 4, y + h - 4, true, true),
    ];
    for (cx, cy, fx, fy) in spots {
        let mut o = Obj::new(Kind::Img, cx, cy, 4, 4);
        o.base = map::GRAM_BASE as u32 + G_PLQ_CORNER;
        o.bpp = 1;
        o.ssh = 0;
        o.ca = arc::G_PLQ;
        o.fx = fx;
        o.fy = fy;
        o.class = d.class;
        d.push(&o);
    }
}

/// Nastro orizzontale con bordo 1 px, fondo scuro e barrette laterali larghe 4 px (WIN BONUS).
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn ribbon(d: &mut Dl, x: i32, y: i32, w: i32, h: i32, border: u8, fill: u8, bar: u8) {
    d.rect(x + 5, y + 1, w - 10, h - 2, fill);
    d.rect(x + 1, y + 1, 4, h - 2, bar);
    d.rect(x + w - 5, y + 1, 4, h - 2, bar);
    d.rect(x, y, w, 1, border);
    d.rect(x, y + h - 1, w, 1, border);
    d.rect(x, y + 1, 1, h - 2, border);
    d.rect(x + w - 1, y + 1, 1, h - 2, border);
}

/// Nastro dorato a doppia cornice (PERFECT) senza rettangoli larghi sovrapposti.
#[inline(never)]
pub fn gold_ribbon(d: &mut Dl, x: i32, y: i32, w: i32, h: i32) {
    d.rect(x + 1, y + 1, w - 2, h - 2, arc::PERFECT_BG);
    d.rect(x, y, w, 1, arc::GOLD);
    d.rect(x, y + h - 1, w, 1, arc::GOLD);
    d.rect(x, y + 1, 1, h - 2, arc::GOLD);
    d.rect(x + w - 1, y + 1, 1, h - 2, arc::GOLD);
    d.rect(x + 2, y + 2, w - 4, 1, arc::GOLD_DARK);
    d.rect(x + 2, y + h - 3, w - 4, 1, arc::GOLD_DARK);
    d.rect(x + 2, y + 3, 1, h - 6, arc::GOLD_DARK);
    d.rect(x + w - 3, y + 3, 1, h - 6, arc::GOLD_DARK);
}

/// Quattro angolari rossi 8x8 con puntino oro (da `G_CORNER_RED`, specchiati con `fx`/`fy`).
#[inline(never)]
pub fn corners_red(d: &mut Dl, x: i32, y: i32, w: i32, h: i32) {
    let spots = [
        (x, y, false, false),
        (x + w - 8, y, true, false),
        (x, y + h - 8, false, true),
        (x + w - 8, y + h - 8, true, true),
    ];
    for (cx, cy, fx, fy) in spots {
        let mut o = Obj::new(Kind::Img, cx, cy, 8, 8);
        o.base = map::GRAM_BASE as u32 + G_CORNER_RED;
        o.bpp = 1;
        o.ssh = 0;
        o.ca = arc::G_CORNER;
        o.fx = fx;
        o.fy = fy;
        o.class = d.class;
        d.push(&o);
    }
}

/// Quattro angolari bianchi 9x9 (da `G_CORNER_W`, specchiati con `fx`/`fy`).
#[inline(never)]
pub fn corners_white(d: &mut Dl, x: i32, y: i32, w: i32, h: i32) {
    let spots = [
        (x, y, false, false),
        (x + w - 9, y, true, false),
        (x, y + h - 9, false, true),
        (x + w - 9, y + h - 9, true, true),
    ];
    for (cx, cy, fx, fy) in spots {
        let mut o = Obj::new(Kind::Img, cx, cy, 9, 9);
        o.base = map::GRAM_BASE as u32 + G_CORNER_W;
        o.bpp = 0;
        o.ssh = 0;
        o.ca = WHITE;
        o.fx = fx;
        o.fy = fy;
        o.class = d.class;
        d.push(&o);
    }
}

/// Prepara nella tabella delle righe `h` voci alternate `0, 1, 0, 1...` per la scacchiera in `GRAM`.
#[inline(never)]
pub fn checker_lt(d: &mut Dl, h: usize, phase: i32) -> u32 {
    let mut rows = [0i32; 32];
    let n = h.min(rows.len());
    for (j, slot) in rows[..n].iter_mut().enumerate() {
        *slot = (j as i32 + phase) & 1;
    }
    d.lines(&rows[..n])
}

/// Rettangolo a scacchiera 1x1 (largo fino a 32 px) che usa la tabella `lt` preparata da `checker_lt`.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn checker_rect(d: &mut Dl, x: i32, y: i32, w: i32, h: i32, col_a: u8, col_b: u8, lt: u32) {
    let mut o = Obj::new(Kind::Img, x, y, w, h);
    o.base = map::GRAM_BASE as u32 + G_CHECK;
    o.bpp = 0;
    o.opaque = true;
    o.ca = col_a;
    o.cb = col_b;
    o.lt = Some(lt);
    o.ltrow = true;
    o.class = d.class;
    d.push(&o);
}

/// Tratteggio guida orizzontale (2 px ogni 4 px, fino a 128 px) in un solo oggetto da `G_DASH`.
#[inline(never)]
pub fn dotted_line(d: &mut Dl, x0: i32, x1: i32, y: i32, color: u8) {
    let w = (x1 - x0).clamp(0, 128);
    if w <= 0 {
        return;
    }
    let mut o = Obj::new(Kind::Img, x0, y, w, 1);
    o.base = map::GRAM_BASE as u32 + G_DASH;
    o.bpp = 0;
    o.ssh = 2;
    o.ca = color;
    o.class = d.class;
    d.push(&o);
}

/// Corona del primo posto (9x6 px) da `G_CROWN`.
#[inline(never)]
pub fn crown(d: &mut Dl, x: i32, y: i32) {
    let mut o = Obj::new(Kind::Img, x, y, 9, 6);
    o.base = map::GRAM_BASE as u32 + G_CROWN;
    o.bpp = 1;
    o.ssh = 0;
    o.ca = arc::G_CROWN;
    o.class = d.class;
    d.push(&o);
}

/// Scintilla a quattro punte centrata in `(cx, cy)` (7x7 o 5x5 con `small`).
#[inline(never)]
pub fn sparkle(d: &mut Dl, cx: i32, cy: i32, small: bool) {
    let mut o = Obj::new(Kind::Img, cx - 3, cy - 3, 7, 7);
    o.base = map::GRAM_BASE as u32 + if small { G_SPARK_SM } else { G_SPARK_BIG };
    o.bpp = 1;
    o.ssh = 0;
    o.ca = arc::G_SPARK;
    o.class = d.class;
    d.push(&o);
}

/// Testo a scala `1 << sh` (`0` = 1x, `1` = 2x) con ombra sfalsata `(1, 1)` e bande di colore.
/// `align`: `-1` sinistra su `x`, `0` centrato su `x`, `+1` destra su `x`.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn text_banded(
    d: &mut Dl,
    s: &[u8],
    x: i32,
    y: i32,
    sh: u32,
    align: i8,
    shadow: Option<u8>,
    bands: &[(i32, i32, u8)],
) {
    let vis_w = text_w(s) << sh;
    let x0 = match align {
        0 => x - vis_w / 2,
        1 => x - vis_w,
        _ => x,
    };
    if let Some(sc) = shadow {
        d.text(x0 + 1, y + 1, s, sc, sh);
    }
    for &(r0, r1, col) in bands {
        let base = d.tiles(s, col);
        let o = d
            .text_obj(x0, y, base, s.len(), sh)
            .clip(0, 320, y + (r0 << sh), y + (r1 << sh));
        d.push(&o);
    }
}

/// Testo in un solo colore con ombra opzionale.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn text_solid(d: &mut Dl, s: &[u8], x: i32, y: i32, sh: u32, align: i8, shadow: Option<u8>, col: u8) {
    let vis_w = text_w(s) << sh;
    let x0 = match align {
        0 => x - vis_w / 2,
        1 => x - vis_w,
        _ => x,
    };
    if let Some(sc) = shadow {
        d.text(x0 + 1, y + 1, s, sc, sh);
    }
    d.text(x0, y, s, col, sh);
}

/// Celle del font (codici puri) a scala `1 << sh` con ombra e bande di colore, allineate su `x`.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn codes_banded(
    d: &mut Dl,
    codes: &[u8],
    x: i32,
    y: i32,
    sh: u32,
    align: i8,
    shadow: Option<u8>,
    bands: &[(i32, i32, u8)],
) {
    let vis_w = (8 * codes.len() as i32 - 1) << sh;
    let x0 = match align {
        0 => x - vis_w / 2,
        1 => x - vis_w,
        _ => x,
    };
    let mut buf = [(0u8, 0u8); 24];
    let n = codes.len().min(buf.len());
    if let Some(sc) = shadow {
        for i in 0..n {
            buf[i] = (codes[i], sc);
        }
        let base = d.codes(&buf[..n]);
        let o = d.text_obj(x0 + 1, y + 1, base, n, sh);
        d.push(&o);
    }
    for &(r0, r1, col) in bands {
        for i in 0..n {
            buf[i] = (codes[i], col);
        }
        let base = d.codes(&buf[..n]);
        let o = d
            .text_obj(x0, y, base, n, sh)
            .clip(0, 320, y + (r0 << sh), y + (r1 << sh));
        d.push(&o);
    }
}
