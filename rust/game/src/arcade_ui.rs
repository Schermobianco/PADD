//! Primitive grafiche e palette arcade in stile Neo Geo condivise dalle schermate
//! `HIGH SCORES`, `PICK 3 BONUSES`, `LEVEL CLEAR` e `FINAL SCORE` (coordinate 320x240, pixel pieni
//! senza trasparenze), più il titolo di schermata a 1x con le tre strisce gialle corte del logo
//! PADD ([`title_stripes`]), usato da tutte le schermate e uguale al pixel a quello del MiSTer
//! (`rust/mister-ui/src/arcade.rs`).

use macroquad::prelude::*;

use crate::next_ui::unit;
use crate::paddle_ui;
use crate::scenes::App;

/// Costruttore compatto di un colore opaco RGB.
const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

// ------------------------------------------------------------------- palette
//
// In PADD 77 l'accento è il rosa del "77" del logo (magenta neon della tavolozza 77): oro, arancio
// delle fasce e sfondi caldi diventano una rampa di rosa (`crate::theme::PADD77`). Il giallo di
// ARCADE e l'arancio di TITAN, colori dei personaggi, restano (`ARCADE_YELLOW`, `TITAN_ORANGE`).

/// Sceglie il colore di PADD o quello di PADD 77.
const fn themed(padd: Color, padd77: Color) -> Color {
    if crate::theme::PADD77 { padd77 } else { padd }
}

/// Oro brillante principale (coincide con l'accento di NEXT; scambiato dall'easter egg RED).
pub const GOLD: Color = themed(rgb(0xFF, 0xD2, 0x25), rgb(0xFF, 0x2A, 0x85));
/// Oro scuro per filetti, bordi interni di targhe e nastri.
pub const GOLD_DARK: Color = themed(rgb(0x96, 0x69, 0x00), rgb(0xA6, 0x14, 0x5A));
/// Ombra netta (+2, +2) del titolo giallo 2x (in PADD coincide con `OPP_ARCADE.1`).
pub const TITLE_SHADOW: Color = themed(rgb(0x6E, 0x50, 0x08), rgb(0x6E, 0x0E, 0x3E));
/// Ombra calda marrone sotto i testi oro e fuoco.
pub const SHADOW_GOLD: Color = themed(rgb(0x48, 0x24, 0x04), rgb(0x4A, 0x0A, 0x2E));
/// Giallo di ARCADE (badge e nastri della classifica): il colore del personaggio, in tutti e due i temi.
pub const ARCADE_YELLOW: Color = rgb(0xFF, 0xD2, 0x25);
/// Arancio di TITAN (badge e nastri della classifica): il colore del personaggio, in tutti e due i temi.
pub const TITAN_ORANGE: Color = rgb(0xFF, 0x88, 0x20);
/// Ombra grigia fredda e puntini guida grigi.
pub const SHADOW_DARK: Color = rgb(0x40, 0x44, 0x4C);
/// Rosso vivo per gli angolari di HIGH SCORES e la fascia bassa fuoco di TOTAL.
pub const CORNER_RED: Color = rgb(0xE0, 0x24, 0x24);

/// Fasce oro del primo posto (dalla cima al fondo).
pub const CREAM: Color = themed(rgb(0xFF, 0xFF, 0xD2), rgb(0xFF, 0xB0, 0xDC));
pub const GOLD_HI: Color = themed(rgb(0xFF, 0xE0, 0x3A), rgb(0xFF, 0x6E, 0xB0));
/// Arancio vivo (fascia fuoco, scacchiera highlight); in PADD 77 il rosa scuro.
pub const ORANGE: Color = themed(TITAN_ORANGE, rgb(0xC8, 0x18, 0x68));

/// Fasce argento del secondo posto e della scritta SCORE.
pub const SILVER_HI: Color = rgb(0xCC, 0xD4, 0xE0);
pub const SILVER_MID: Color = rgb(0x8A, 0x94, 0xA4);
pub const SILVER_LO: Color = rgb(0x58, 0x60, 0x70);
pub const GRAY_DIM: Color = rgb(0x80, 0x84, 0x8C);
pub const DIM: Color = rgb(0x3A, 0x3A, 0x3A);

/// Sfondi scuri di righe, nastri e riquadri.
pub const ZEBRA_BG: Color = rgb(0x10, 0x12, 0x1A);
pub const HL_BG: Color = themed(rgb(0x5C, 0x2A, 0x00), rgb(0x54, 0x0A, 0x30));
pub const RIBBON_BG: Color = rgb(0x10, 0x16, 0x24);
pub const PERFECT_BG: Color = themed(rgb(0x2C, 0x1A, 0x04), rgb(0x28, 0x06, 0x1A));
pub const TOTAL_BG: Color = rgb(0x0A, 0x12, 0x24);

/// Azzurri e ciani di FINAL SCORE e della colonna P2 in PICK 3 BONUSES.
pub const TOTAL_BORDER: Color = rgb(0x48, 0xB8, 0xFF);
pub const TOTAL_CYAN: Color = rgb(0xA8, 0xEC, 0xFF);
pub const BONUS_CYAN: Color = rgb(0x38, 0xEC, 0xEC);
pub const BONUS_CYAN_SH: Color = rgb(0x12, 0x42, 0x78);
/// Bordo ciano scuro dell'intestazione P2 in PICK 3 BONUSES (coincide con `OPP_RUSH.1` / `arc::RUSH_BG`).
pub const CYAN_BORDER: Color = rgb(0x10, 0x68, 0x70);

/// Colori dei badge e dei nastri per avversario: `(brillante, scuro)`.
/// Ordine della scala: 1 ARCADE giallo, 2 TWIST viola, 3 HAMMER rosso, 4 TITAN arancio,
/// 5 BLASTER verde, 6 RUSH ciano, 7 GUARDIAN blu, 8 ALL oro campione, 9 OMEGA/ALL+ magenta.
pub const OPP_ARCADE: (Color, Color) = (ARCADE_YELLOW, rgb(0x6E, 0x50, 0x08));
pub const OPP_TWIST: (Color, Color) = (rgb(0x9C, 0x5C, 0xE8), rgb(0x3A, 0x1A, 0x68));
pub const OPP_HAMMER: (Color, Color) = (rgb(0xEB, 0x30, 0x30), rgb(0x74, 0x10, 0x10));
pub const OPP_TITAN: (Color, Color) = (TITAN_ORANGE, rgb(0x74, 0x34, 0x08));
pub const OPP_BLASTER: (Color, Color) = (rgb(0x48, 0xE0, 0x60), rgb(0x14, 0x68, 0x24));
pub const OPP_RUSH: (Color, Color) = (BONUS_CYAN, rgb(0x10, 0x68, 0x70));
pub const OPP_GUARDIAN: (Color, Color) = (rgb(0x52, 0x80, 0xFF), rgb(0x1A, 0x30, 0x84));
pub const OPP_ALL: (Color, Color) = (GOLD, HL_BG);
pub const OPP_OMEGA: (Color, Color) = (rgb(0xFF, 0x48, 0xDC), rgb(0x70, 0x14, 0x54));

/// Coppia `(brillante, scuro)` per numero di livello della classifica (`1..=7`, `8 = ALL`, `9+ = ALL+`).
pub fn badge_colors(level: u8) -> (Color, Color) {
    match level {
        1 => OPP_ARCADE,
        2 => OPP_TWIST,
        3 => OPP_HAMMER,
        4 => OPP_TITAN,
        5 => OPP_BLASTER,
        6 => OPP_RUSH,
        7 => OPP_GUARDIAN,
        8 => OPP_ALL,
        _ => OPP_OMEGA,
    }
}

/// Coppia `(brillante, scuro)` per indice del livello di gioco (`0..=6` scala, `7` OMEGA).
pub fn stage_colors(level: usize) -> (Color, Color) {
    match level {
        0 => OPP_ARCADE,
        1 => OPP_TWIST,
        2 => OPP_HAMMER,
        3 => OPP_TITAN,
        4 => OPP_BLASTER,
        5 => OPP_RUSH,
        6 => OPP_GUARDIAN,
        _ => OPP_OMEGA,
    }
}

// ----------------------------------------------------------------- bande testo

/// Titolo bicolore bianco / oro (HIGH SCORES, FINAL SCORE, PICK 3 BONUSES, P1).
pub const BANDS_TITLE: &[(u8, u8, Color)] = &[(0, 4, WHITE), (4, 8, GOLD)];
/// Intestazione P2 bicolore bianco / ciano (PICK 3 BONUSES).
pub const BANDS_P2_TITLE: &[(u8, u8, Color)] = &[(0, 4, WHITE), (4, 8, BONUS_CYAN)];
/// Riga cursore P2 in PICK 3 BONUSES (bianco / ciano chiaro / ciano).
pub const BANDS_P2_HL: &[(u8, u8, Color)] = &[(0, 2, WHITE), (2, 5, TOTAL_CYAN), (5, 8, BONUS_CYAN)];
/// Primo posto in classifica (oro a tre fasce).
pub const BANDS_FIRST: &[(u8, u8, Color)] = &[(0, 2, CREAM), (2, 4, GOLD_HI), (4, 8, ORANGE)];
/// Secondo posto in classifica (argento a fasce).
pub const BANDS_SECOND: &[(u8, u8, Color)] = &[
    (0, 2, WHITE),
    (2, 4, SILVER_HI),
    (4, 5, SILVER_MID),
    (5, 8, SILVER_LO),
];
/// Riga evidenziata in classifica (giallo chiaro / oro / arancio).
pub const BANDS_HL: &[(u8, u8, Color)] = &[(0, 2, CREAM), (2, 5, GOLD), (5, 8, ORANGE)];
/// Scritta PERFECT nel nastro oro.
pub const BANDS_PERFECT: &[(u8, u8, Color)] = &[(0, 2, CREAM), (2, 5, GOLD_HI), (5, 8, ORANGE)];
/// Scritta SCORE sopra il totale in LEVEL CLEAR.
pub const BANDS_SCORE_LBL: &[(u8, u8, Color)] = &[(0, 4, WHITE), (4, 8, SILVER_HI)];
/// Scritta 2x READY! di PICK 3 BONUSES (quattro fasce fuoco-oro).
pub const BANDS_FIRE_BIG: &[(u8, u8, Color)] = &[
    (0, 2, WHITE),
    (2, 4, GOLD),
    (4, 5, ORANGE),
    (5, 8, CORNER_RED),
];

// ------------------------------------------------------------- primitive 320x240

/// Rettangolo pieno in pixel arcade 320x240.
pub fn rect(app: &App, x: i32, y: i32, w: i32, h: i32, color: Color) {
    if w <= 0 || h <= 0 {
        return;
    }
    let u = unit(app);
    let p = paddle_ui::at(app, x as f32, y as f32);
    draw_rectangle(p.x, p.y, w as f32 * u, h as f32 * u, color);
}

/// Rettangolo smussato a 45° di `cut` pixel sugli angoli.
fn chamfer_fill(app: &App, x: i32, y: i32, w: i32, h: i32, cut: i32, color: Color) {
    for k in 0..=cut {
        let inset = cut - k;
        rect(app, x + inset, y + k, w - 2 * inset, h - 2 * k, color);
    }
}

/// Riquadro ad angoli smussati con doppia cornice (TOTAL di FINAL SCORE):
/// bordo esterno `outer` 1 px, stacco nero 1 px, filetto interno `inner` 1 px, riempimento `fill`.
#[allow(clippy::too_many_arguments)]
pub fn plaque(app: &App, x: i32, y: i32, w: i32, h: i32, outer: Color, inner: Color, fill: Color) {
    chamfer_fill(app, x, y, w, h, 4, outer);
    chamfer_fill(app, x + 1, y + 1, w - 2, h - 2, 3, BLACK);
    chamfer_fill(app, x + 2, y + 2, w - 4, h - 4, 2, inner);
    chamfer_fill(app, x + 3, y + 3, w - 6, h - 6, 1, fill);
}

/// Lunghezza standard (in pixel arcade 320x240) di ciascuna delle tre strisce gialle ai lati del
/// titolo a 1x (modo 2: alte 2 px, 1 px di stacco).
pub const TITLE_STRIPE_LEN: i32 = 32;
/// Stacco (in pixel arcade) fra le strisce e il testo del titolo.
const TITLE_STRIPE_GAP: i32 = 8;

/// Titolo di schermata a 1x: scritta Press Start 2P 8x8 gialla piatta (`#FFD225`) senza ombra,
/// centrata su `x = 160` con il bordo alto a `ty`, affiancata ai lati dalle tre strisce gialle del
/// logo PADD alte 2 px con 1 px di stacco sulle righe `ty`, `ty + 3`, `ty + 6` (32 px per lato,
/// stacco 8 px dal testo). Se il titolo è molto largo, le strisce si accorciano simmetricamente
/// dentro i margini `8..312` e si saltano sotto 4 px.
pub fn title_stripes(app: &App, s: &str, ty: i32) {
    let tw = if s.ends_with(' ') {
        8 * s.len() as i32
    } else {
        (8 * s.len() as i32 - 1).max(0)
    };
    let tx0 = 160 - tw / 2;
    let tx1 = tx0 + tw;
    let avail = (tx0 - TITLE_STRIPE_GAP - 8).min(312 - (tx1 + TITLE_STRIPE_GAP));
    let len = TITLE_STRIPE_LEN.min(avail);
    if len >= 4 {
        for dy in [0, 3, 6] {
            rect(app, tx0 - TITLE_STRIPE_GAP - len, ty + dy, len, 2, GOLD);
            rect(app, tx1 + TITLE_STRIPE_GAP, ty + dy, len, 2, GOLD);
        }
    }
    text_solid(app, s, tx0, ty, 1, -1, None, GOLD);
}

/// Numero grande 2x giallo piatto con ombra netta (+2, +2) come il titolo (SCORE di LEVEL CLEAR e
/// TOTAL di FINAL SCORE), centrato su `x` con il bordo alto a `y`.
pub fn big_number(app: &App, s: &str, x: i32, y: i32) {
    let tw = (8 * s.len() as i32 - 1) * 2;
    let x0 = x - tw / 2;
    text_solid(app, s, x0 + 2, y + 2, 2, -1, None, TITLE_SHADOW);
    text_solid(app, s, x0, y, 2, -1, None, GOLD);
}

/// Nastro orizzontale con bordo 1 px, sfondo scuro e barrette laterali larghe 4 px (WIN BONUS).
#[allow(clippy::too_many_arguments)]
pub fn ribbon(app: &App, x: i32, y: i32, w: i32, h: i32, border: Color, fill: Color, bar: Color) {
    rect(app, x, y, w, h, border);
    rect(app, x + 1, y + 1, w - 2, h - 2, fill);
    rect(app, x + 1, y + 1, 4, h - 2, bar);
    rect(app, x + w - 5, y + 1, 4, h - 2, bar);
}

/// Nastro dorato a doppia cornice (PERFECT): esterno oro 1 px, stacco 1 px, interno oro scuro 1 px.
pub fn gold_ribbon(app: &App, x: i32, y: i32, w: i32, h: i32) {
    rect(app, x, y, w, h, GOLD);
    rect(app, x + 1, y + 1, w - 2, h - 2, PERFECT_BG);
    rect(app, x + 2, y + 2, w - 4, h - 4, GOLD_DARK);
    rect(app, x + 3, y + 3, w - 6, h - 6, PERFECT_BG);
}

/// Quattro angolari ai vertici del rettangolo `(x, y, w, h)`, lunghi `arm` px, con eventuale puntino.
#[allow(clippy::too_many_arguments)]
pub fn corners(app: &App, x: i32, y: i32, w: i32, h: i32, arm: i32, color: Color, dot: Option<Color>) {
    let (x1, y1) = (x + w - 1, y + h - 1);
    // alto sinistra
    rect(app, x, y, arm, 1, color);
    rect(app, x, y, 1, arm, color);
    // alto destra
    rect(app, x1 - arm + 1, y, arm, 1, color);
    rect(app, x1, y, 1, arm, color);
    // basso sinistra
    rect(app, x, y1, arm, 1, color);
    rect(app, x, y1 - arm + 1, 1, arm, color);
    // basso destra
    rect(app, x1 - arm + 1, y1, arm, 1, color);
    rect(app, x1, y1 - arm + 1, 1, arm, color);
    if let Some(dc) = dot {
        rect(app, x + 2, y + 2, 1, 1, dc);
        rect(app, x1 - 2, y + 2, 1, 1, dc);
        rect(app, x + 2, y1 - 2, 1, 1, dc);
        rect(app, x1 - 2, y1 - 2, 1, 1, dc);
    }
}

/// Rettangolo a scacchiera 1x1 pixel arcade (`col_a` dove `(x + y)` è pari, `col_b` dove è dispari).
pub fn checker_rect(app: &App, x: i32, y: i32, w: i32, h: i32, col_a: Color, col_b: Color) {
    rect(app, x, y, w, h, col_b);
    let u = unit(app);
    let base = paddle_ui::at(app, x as f32, y as f32);
    for dy in 0..h {
        let start = (x + y + dy) & 1;
        let py = base.y + dy as f32 * u;
        let mut dx = start;
        while dx < w {
            draw_rectangle(base.x + dx as f32 * u, py, u, u, col_a);
            dx += 2;
        }
    }
}

/// Tratteggio guida orizzontale da `x0` a `x1` (escluso) alla riga `y`.
pub fn dotted_line(app: &App, x0: i32, x1: i32, y: i32, dash: i32, step: i32, color: Color) {
    let mut x = x0;
    while x + dash <= x1 {
        rect(app, x, y, dash, 1, color);
        x += step;
    }
}

/// Corona del primo posto (9x6 px) con angolo in alto a sinistra `(x, y)`.
pub fn crown(app: &App, x: i32, y: i32) {
    // 1 = oro, 2 = arancio base
    const ROWS: [&[u8; 9]; 6] = [
        b"100010001",
        b"100111001",
        b"110111011",
        b"111111111",
        b"011111110",
        b"022222220",
    ];
    for (dy, row) in ROWS.iter().enumerate() {
        for (dx, &c) in row.iter().enumerate() {
            if c == b'1' {
                rect(app, x + dx as i32, y + dy as i32, 1, 1, GOLD);
            } else if c == b'2' {
                rect(app, x + dx as i32, y + dy as i32, 1, 1, ORANGE);
            }
        }
    }
}

/// Scintilla / stellina a quattro punte centrata in `(cx, cy)`; `small` la riduce nel lampeggio lento.
pub fn sparkle(app: &App, cx: i32, cy: i32, small: bool) {
    if small {
        rect(app, cx - 2, cy, 5, 1, GOLD);
        rect(app, cx, cy - 2, 1, 5, GOLD);
        rect(app, cx, cy, 1, 1, WHITE);
    } else {
        rect(app, cx - 3, cy, 7, 1, GOLD);
        rect(app, cx, cy - 3, 1, 7, GOLD);
        rect(app, cx - 1, cy - 1, 3, 3, GOLD);
        rect(app, cx - 1, cy, 3, 1, WHITE);
        rect(app, cx, cy - 1, 1, 3, WHITE);
    }
}

/// Testo a pixel (1x o 2x) in coordinate 320x240 con ombra e bande di colore.
#[allow(clippy::too_many_arguments)]
pub fn text_banded(
    app: &App,
    s: &str,
    x: i32,
    y: i32,
    times: u32,
    align: i8,
    shadow: Option<Color>,
    bands: &[(u8, u8, Color)],
) {
    let p = paddle_ui::at(app, x as f32, y as f32);
    app.renderer.text_pixel_banded(s, &app.assets.font_text, times, p.x, p.y, align, shadow, bands);
}

/// Testo a pixel in un solo colore con ombra opzionale.
#[allow(clippy::too_many_arguments)]
pub fn text_solid(
    app: &App,
    s: &str,
    x: i32,
    y: i32,
    times: u32,
    align: i8,
    shadow: Option<Color>,
    color: Color,
) {
    text_banded(app, s, x, y, times, align, shadow, &[(0, 8, color)]);
}

/// Riflesso diagonale bianco sul testo di una riga della classifica a coordinate arcade `(x, y)`.
pub fn text_glint(app: &App, s: &str, x: i32, y: i32, band_x: f32, band_w: f32, color: Color) {
    let p = paddle_ui::at(app, x as f32, y as f32);
    app.renderer.text_pixel_glint(s, &app.assets.font_text, p.x, p.y, band_x, band_w, color);
}
