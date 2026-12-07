//! Tavolozza dello schermo a oggetti (scritta all'avvio): indici dei colori delle schermate.

/// trasparente
pub const NONE: u8 = 0;
/// nero "solido" della scena del titolo: la pallina ci rimbalza contro (pong_top lo riconosce)
pub const SOLID: u8 = 1;
pub const BLACK: u8 = 2;
pub const WHITE: u8 = 3;
/// giallo dell'attract, accento di NEXT
pub const YELLOW: u8 = 4;
pub const ACCENT: u8 = YELLOW;
/// fondo del titolo dell'attract: il giallo; in PADD 77 il magenta neon (`assets::at::TITLE_BG`), che
/// sta nell'indice 119, libero in PADD
#[cfg(not(feature = "padd77"))]
pub const TITLE_BG: u8 = YELLOW;
#[cfg(feature = "padd77")]
pub const TITLE_BG: u8 = 119;
/// verde dei fosfori dell'auto-test
pub const PHOSPHOR: u8 = 5;
pub const GRAY: u8 = 6;
pub const DIM: u8 = 7;
/// banda rossa del nuovo sfidante
pub const BAND: u8 = 8;
/// immagine gialla dietro al nome del RUSH
pub const GHOST: u8 = 9;
/// scia della palla, dalla più chiara
pub const TRAIL1: u8 = 10;
pub const TRAIL2: u8 = 11;
pub const TRAIL3: u8 = 12;
/// dettagli grigi delle racchette (canne del BLASTER, pesi dell'HAMMER)
pub const DETAIL: u8 = 13;
/// immagini del RUSH dietro la racchetta, dalla più scura
pub const PGHOST1: u8 = 14;
pub const PGHOST2: u8 = 15;
pub const PGHOST3: u8 = 49;
/// HOW TO PLAY: cornici, grigio, scia di RISING STRIKE; scritte (base: 1 bianco, 2 grigio, 3 giallo);
/// figurine (base: codici 1-15 di pong_howto.vh), spente e accese
pub const HT_FRAME: u8 = 50;
pub const HT_GRAY: u8 = 51;
pub const HT_TRAIL: u8 = 52;
pub const HT_TEXT: u8 = 52;
pub const HT_SPR: u8 = 56;
pub const HT_SPR_LIT: u8 = 71;
/// YOU WIN spento (prima della palla)
pub const WIN_DIM: u8 = 87;
/// grigio scuro delle racchette spente (next_render, diverso dal DIM delle schermate della scalata)
pub const NDIM: u8 = 88;
/// rosso del finale (KO)
pub const RED: u8 = 89;
/// il VS dello schermo VS in oro (ruoli 1-8 come i titoli: le tre fasce dell'oro e il bordo bruno) e il
/// suo riflesso (le fasce diventano bianche); stanno nei posti delle racchette disegnate a rettangoli di
/// prima e delle miniature di prima, che non si usano più
pub const TL_GOLD: u8 = 89;
pub const TL_GOLD_GLINT: u8 = 97;
/// OMEGA con l'easter egg RED: la sua racchetta viola
pub const PURPLE: u8 = 106;
/// titoli disegnati tutti bianchi (il sigillo di OMEGA che lampeggia): ruoli 1-8 bianchi
pub const TL_WHITE: u8 = 106;

/// viola del punto di domanda di OMEGA (casella della scelta, sfilata del finale), come gli occhi
/// della sua sagoma
pub const OMEGA_Q: u8 = 115;
/// bordo delle caselle della griglia della scelta
pub const CELL_FRAME: u8 = 116;
/// ciano brillante dell'effetto iperspazio e delle stelle di THE END
pub const CYAN: u8 = 117;
/// ciano del giocatore 2 / CPU nella scelta del personaggio (coincide con `arc::BONUS_CYAN`)
pub const P2_CYAN: u8 = 118;
/// Ritratti dei personaggi (assets::portraits, 4 bit per pixel: il ruolo + 1): la base della tavolozza
/// del personaggio k (i sette tipi, poi OMEGA) è PORTRAIT + 8 k; i colori li scrive `Ui::init`.
pub const PORTRAIT: u8 = 120;
/// PADD 77: il logo a colori del titolo dell'attract (`assets::IMG_LOGO` a 4 bit, `at::LOGO_PAL`):
/// il colore del valore v è LOGO + v, caricato da `Ui::poll` sopra i primi indici di PORTRAIT (nel
/// titolo non ci sono ritratti) e ripristinato all'uscita. pong_top fa rimbalzare la pallina su tutti
/// i suoi colori (logo, strisce e scritte, che ne usano il rosa e il bianco).
#[cfg(feature = "padd77")]
pub const LOGO: u8 = PORTRAIT;
// pong_top (attract_solid) riconosce i colori 121..135
#[cfg(feature = "padd77")]
const _: () = assert!(LOGO == 120 && crate::assets::at::LOGO_PAL.len() <= 15);
/// Illustrazione isometrica dell'astronave vincitrice su THE END (15 colori, caricati da `Ui::poll`
/// sopra i primi 15 indici di PORTRAIT — non usati su THE END — e ripristinati all'uscita).
pub const SHIP: u8 = PORTRAIT;

/// Tavolozza delle schermate arcade (`HIGH SCORES`, `PICK 3 BONUSES`, `LEVEL CLEAR`, `FINAL SCORE`): caricata da
/// `Ui::poll` sopra gli indici di `PORTRAIT` (64 posti liberi, nessun ritratto in queste schermate)
/// e ripristinata all'uscita. Gli indici raggruppati per `GRAM` a 2 bpp (+1, +2, +3) sono contigui.
pub mod arc {
    use super::PORTRAIT;

    pub const BASE: u8 = PORTRAIT;

    // gruppo 2 bpp: corona (G_CROWN: 1=GOLD, 2=ORANGE, 3=CREAM)
    pub const G_CROWN: u8 = BASE;
    pub const GOLD: u8 = BASE + 1;
    pub const ORANGE: u8 = BASE + 2;
    pub const CREAM: u8 = BASE + 3;

    // gruppo 2 bpp: scintilla (G_SPARK: 1=SPARK_GOLD, 2=SPARK_WHITE; 0 è trasparente, quindi
    // l'indice BASE + 4 ospita TWIST_FG, come RED/TL_GOLD e PURPLE/TL_WHITE sopra)
    pub const G_SPARK: u8 = BASE + 4;
    pub const TWIST_FG: u8 = BASE + 4;
    pub const SPARK_GOLD: u8 = BASE + 5;
    pub const SPARK_WHITE: u8 = BASE + 6;

    // gruppo 2 bpp: angolare rosso con puntino (G_CORNER: 1=CORNER_RED, 2=GOLD)
    pub const G_CORNER: u8 = BASE + 7;
    pub const CORNER_RED: u8 = BASE + 8;
    pub const CORNER_GOLD: u8 = BASE + 9;

    // gruppo 2 bpp: angolo smussato 4x4 del riquadro TOTAL (G_PLQ: 1=PLQ_GOLD, 2=TOTAL_BORDER)
    pub const G_PLQ: u8 = BASE + 10;
    pub const PLQ_GOLD: u8 = BASE + 11;
    pub const TOTAL_BORDER: u8 = BASE + 12;

    // colori singoli (ARCADE_BG è anche l'ombra del titolo e dei numeri grandi)
    pub const GOLD_DARK: u8 = BASE + 13;
    pub const SHADOW_GOLD: u8 = BASE + 14;
    pub const SHADOW_DARK: u8 = BASE + 15;
    pub const GOLD_HI: u8 = BASE + 16;
    pub const SILVER_HI: u8 = BASE + 17;
    pub const SILVER_MID: u8 = BASE + 18;
    pub const SILVER_LO: u8 = BASE + 19;
    pub const GRAY_DIM: u8 = BASE + 20;
    pub const ZEBRA_BG: u8 = BASE + 21;
    pub const HL_BG: u8 = BASE + 22;
    pub const RIBBON_BG: u8 = BASE + 23;
    pub const PERFECT_BG: u8 = BASE + 24;
    pub const TOTAL_BG: u8 = BASE + 25;
    pub const TOTAL_CYAN: u8 = BASE + 26;
    pub const BONUS_CYAN: u8 = BASE + 27;
    pub const BONUS_CYAN_SH: u8 = BASE + 28;

    // colori avversari per badge e nastri (quelli non già sopra)
    pub const ARCADE_BG: u8 = BASE + 29;
    pub const TWIST_BG: u8 = BASE + 30;
    pub const HAMMER_FG: u8 = BASE + 31;
    pub const HAMMER_BG: u8 = BASE + 32;
    pub const TITAN_BG: u8 = BASE + 33;
    pub const BLASTER_FG: u8 = BASE + 34;
    pub const BLASTER_BG: u8 = BASE + 35;
    pub const RUSH_BG: u8 = BASE + 36;
    pub const GUARDIAN_FG: u8 = BASE + 37;
    pub const GUARDIAN_BG: u8 = BASE + 38;
    pub const OMEGA_FG: u8 = BASE + 39;
    pub const OMEGA_BG: u8 = BASE + 40;

    // giallo di ARCADE e arancio di TITAN (badge e nastri: i colori dei personaggi) e ombra del titolo
    // e dei numeri grandi: in PADD sono GOLD, ORANGE e ARCADE_BG; in PADD 77, dove oro e arancio
    // diventano rosa (l'accento), hanno indici loro
    #[cfg(not(feature = "padd77"))]
    pub const ARCADE_FG: u8 = GOLD;
    #[cfg(not(feature = "padd77"))]
    pub const TITAN_FG: u8 = ORANGE;
    #[cfg(not(feature = "padd77"))]
    pub const TITLE_SHADOW: u8 = ARCADE_BG;
    #[cfg(feature = "padd77")]
    pub const ARCADE_FG: u8 = BASE + 41;
    #[cfg(feature = "padd77")]
    pub const TITAN_FG: u8 = BASE + 42;
    #[cfg(feature = "padd77")]
    pub const TITLE_SHADOW: u8 = BASE + 43;

    /// Colori RGB a 24 bit da `BASE` in poi.
    #[cfg(not(feature = "padd77"))]
    pub const COLORS: [u32; 41] = PADD_COLORS;

    /// PADD 77: oro, arancio e sfondi caldi diventano la rampa di rosa dell'accento (come
    /// `rust/game/src/arcade_ui.rs`), più il giallo di ARCADE, l'arancio di TITAN e l'ombra del titolo.
    #[cfg(feature = "padd77")]
    pub const COLORS: [u32; 44] = {
        let mut c = [0u32; 44];
        let mut i = 0;
        while i < PADD_COLORS.len() {
            c[i] = PADD_COLORS[i];
            i += 1;
        }
        let pink = 0xFF2A85;
        c[(GOLD - BASE) as usize] = pink;
        c[(ORANGE - BASE) as usize] = 0xC81868;
        c[(CREAM - BASE) as usize] = 0xFFB0DC;
        c[(SPARK_GOLD - BASE) as usize] = pink;
        c[(CORNER_GOLD - BASE) as usize] = pink;
        c[(PLQ_GOLD - BASE) as usize] = pink;
        c[(GOLD_DARK - BASE) as usize] = 0xA6145A;
        c[(SHADOW_GOLD - BASE) as usize] = 0x4A0A2E;
        c[(GOLD_HI - BASE) as usize] = 0xFF6EB0;
        c[(HL_BG - BASE) as usize] = 0x540A30;
        c[(PERFECT_BG - BASE) as usize] = 0x28061A;
        c[(ARCADE_FG - BASE) as usize] = 0xFFD225;
        c[(TITAN_FG - BASE) as usize] = 0xFF8820;
        c[(TITLE_SHADOW - BASE) as usize] = 0x6E0E3E;
        c
    };

    /// I colori di PADD (`0xFFD225` è scambiato da `egg_swap` nell'easter egg RED).
    const PADD_COLORS: [u32; 41] = [
        0x000000, // BASE (0)
        0xFFD225, // GOLD
        0xFF8820, // ORANGE
        0xFFFFD2, // CREAM
        0x9C5CE8, // G_SPARK (0 trasparente) / TWIST_FG
        0xFFD225, // SPARK_GOLD
        0xFFFFFF, // SPARK_WHITE
        0x000000, // G_CORNER
        0xE02424, // CORNER_RED
        0xFFD225, // CORNER_GOLD
        0x000000, // G_PLQ
        0xFFD225, // PLQ_GOLD
        0x48B8FF, // TOTAL_BORDER
        0x966900, // GOLD_DARK
        0x482404, // SHADOW_GOLD
        0x40444C, // SHADOW_DARK
        0xFFE03A, // GOLD_HI
        0xCCD4E0, // SILVER_HI
        0x8A94A4, // SILVER_MID
        0x586070, // SILVER_LO
        0x80848C, // GRAY_DIM
        0x10121A, // ZEBRA_BG
        0x5C2A00, // HL_BG
        0x101624, // RIBBON_BG
        0x2C1A04, // PERFECT_BG
        0x0A1224, // TOTAL_BG
        0xA8ECFF, // TOTAL_CYAN
        0x38ECEC, // BONUS_CYAN / RUSH_FG
        0x124278, // BONUS_CYAN_SH
        0x6E5008, // ARCADE_BG
        0x3A1A68, // TWIST_BG
        0xEB3030, // HAMMER_FG
        0x741010, // HAMMER_BG
        0x743408, // TITAN_BG
        0x48E060, // BLASTER_FG
        0x146824, // BLASTER_BG
        0x106870, // RUSH_BG
        0x5280FF, // GUARDIAN_FG
        0x1A3084, // GUARDIAN_BG
        0xFF48DC, // OMEGA_FG
        0x701454, // OMEGA_BG
    ];
    const _: () = assert!((BASE as usize) + COLORS.len() <= super::PADS as usize);
}
/// Racchette dei personaggi fuori dalla partita (assets::pads, 8 bit per pixel: il colore è la base più
/// il valore del pixel, da 1 a `pads::PAL.len()`): PADS con il corpo bianco, PADS_OMEGA con quello di
/// OMEGA (rosso, viola con l'easter egg). I colori li scrive `Ui`.
pub const PADS: u8 = 183;
pub const PADS_OMEGA: u8 = PADS + crate::assets::pads::PAL.len() as u8;

/// Titoli disegnati (4 bit per pixel: il ruolo del colore, 0 trasparente): basi della tavolozza per
/// il ruolo 1-8 (nero, bianco, giallo, giallo scuro, grigio, grigio scuro, rosso, rosso scuro). HI:
/// il bianco diventa giallo (lampo); GHOST: tutto giallo scuro (immagine del RUSH); GLINT: il giallo
/// diventa bianco (riflesso di PERFECT).
pub const TL: u8 = 16;
pub const TL_HI: u8 = 24;
pub const TL_GHOST: u8 = 32;
pub const TL_GLINT: u8 = 40;
/// il logo di OMEGA con il rosso nel suo viola: usa solo i ruoli 2 bianco, 3 giallo, 4 e 5, dove
/// tools/gen_mister_ui.py ha spostato il rosso e il rosso scuro (7 e 8), così la tavolozza sta negli
/// ultimi indici, liberi dopo PADS_OMEGA (il ruolo 1 cadrebbe su un colore delle racchette: non usato)
pub const TL_OMEGA: u8 = 248;
/// i suoi colori: (indice, RGB), scritti da `Ui::init`
#[cfg(not(feature = "padd77"))]
pub const TL_OMEGA_COLORS: [(u8, u32); 4] =
    [(TL_OMEGA + 2, W), (TL_OMEGA + 3, Y), (TL_OMEGA + 4, 0xE040FF), (TL_OMEGA + 5, 0x641C72)];
/// PADD 77: i colori del logo di OMEGA dal valore 2 (tools/gen_mister_ui.py, `title_px_77`)
#[cfg(feature = "padd77")]
pub const TL_OMEGA_COLORS: [(u8, u32); crate::assets::theme77::TL_OMEGA.len()] = {
    let src = crate::assets::theme77::TL_OMEGA;
    let mut out = [(0u8, 0u32); crate::assets::theme77::TL_OMEGA.len()];
    let mut i = 0;
    while i < src.len() {
        out[i] = (TL_OMEGA + src[i].0, src[i].1);
        i += 1;
    }
    out
};
const _: () = assert!(PADS_OMEGA as usize + crate::assets::pads::PAL.len() < TL_OMEGA as usize + 2);

/// PADD 77: il "colore" dei riquadri della fine partita: non si vede (resta quello che c'è sotto) ma
/// toglie la mezzeria (pong_top, `ui_hole`), così la scritta sta sopra la città e la mezzeria non la
/// attraversa. Ultimo indice, libero.
#[cfg(feature = "padd77")]
pub const HOLE: u8 = 255;
#[cfg(feature = "padd77")]
const _: () = assert!(TL_OMEGA as usize + crate::assets::theme77::TL_OMEGA.len() + 1 < HOLE as usize);

/// PADD 77: il colore di accento (il magenta neon del "77" del logo).
#[cfg(feature = "padd77")]
pub const ACCENT_77: u32 = 0xFF2A85;

const K: u32 = 0x000000;
const W: u32 = 0xFFFFFF;
const Y: u32 = 0xFFD225;
const DY: u32 = 0x8A7114;
const TG: u32 = 0x6E6E6E;
const DG: u32 = 0x3A3A3A;
const R: u32 = 0xE62828;
const DR: u32 = 0x5A0A0A;
const GH: u32 = 0x7F6912;
// oro del VS: le tre fasce, dalla più chiara, e il bordo (come `vs_paint` di rust/game/src/titles.rs)
const GOLD1: u32 = 0xF5D778;
const GOLD2: u32 = 0xD7A528;
const GOLD3: u32 = 0x8C5F0F;
const GOLD4: u32 = 0x3C2305;

/// Colori RGB a 24 bit, nell'ordine degli indici.
#[cfg(not(feature = "padd77"))]
pub const COLORS: [u32; 119] = PADD_COLORS;

/// PADD 77: quelli di PADD con il fondo del titolo (119) e il testo dell'auto-test dell'attract, e i
/// colori dei titoli disegnati (`assets::theme77`): TL, TL_HI (il bianco giallo), TL_GLINT (il giallo e
/// l'oro bianchi), TL_GOLD e TL_GOLD_GLINT; il ruolo r della base B sta in B + r.
#[cfg(feature = "padd77")]
pub const COLORS: [u32; 120] = {
    use crate::assets::{at, theme77};
    let mut c = [0u32; 120];
    let mut i = 0;
    while i < PADD_COLORS.len() {
        c[i] = PADD_COLORS[i];
        i += 1;
    }
    c[PHOSPHOR as usize] = at::PHOSPHOR;
    c[TITLE_BG as usize] = at::TITLE_BG;
    // l'accento è il rosa del "77" del logo (theme::ACCENT del gioco Rust) al posto del giallo: le
    // scritte d'accento, il testo giallo e la scia (al 45%) di HOW TO PLAY, le figurine accese
    c[YELLOW as usize] = ACCENT_77;
    c[HT_TEXT as usize + 3] = ACCENT_77;
    c[HT_TRAIL as usize] = 0x73133C;
    c[HT_SPR_LIT as usize + 5] = ACCENT_77;
    c[HT_SPR_LIT as usize + 13] = ACCENT_77;
    let mut r = 1;
    while r <= 8 {
        let tl = theme77::TL[r - 1];
        c[TL as usize + r] = tl;
        c[TL_HI as usize + r] = if r == 2 { theme77::TL[2] } else { tl };
        c[TL_GLINT as usize + r] = if r == 3 || r == 4 { theme77::TL[1] } else { tl };
        let gold = theme77::TL_GOLD[r - 1];
        c[TL_GOLD as usize + r] = gold;
        c[TL_GOLD_GLINT as usize + r] = if r >= 2 && r <= 4 { theme77::TL[1] } else { gold };
        r += 1;
    }
    c
};

const PADD_COLORS: [u32; 119] = [
    0x000000, 0x000000, K, W, Y, 0xD4F7C8, 0xB4B4B4, DG, 0x8C1414, GH, 0x9A9A9A, 0x5E5E5E, 0x303030, 0xA9B0B8,
    0x2E2607, 0x5C4C0D, // TL
    0, K, W, Y, DY, TG, DG, R, // TL_HI (la voce 24 è il rosso scuro di TL)
    DR, K, Y, Y, DY, TG, DG, R, // TL_GHOST
    DR, GH, GH, GH, GH, GH, GH, GH, // TL_GLINT
    GH, K, W, W, W, TG, DG, R, DR, 0x8A7114, // 50: HOW TO PLAY
    0x464646, 0x969696, 0x735E11, W, 0x969696, Y, // 56: figurine spente (codici 1-15)
    0, 0x37373C, 0x191919, 0xBEBEC3, 0x8C1414, 0x5A5A5F, W, R, 0x8C1414, 0xFF6E6E, 0x1E1E23, 0x6E6E73, 0x505058,
    0x969696, K, // 71: figurine accese (la voce 71 è il codice 15 delle spente)
    K, 0x37373C, 0x191919, 0xBEBEC3, R, Y, W, R, 0x8C1414, 0xFF6E6E, 0x1E1E23, 0x6E6E73, 0x505058, Y, K, K,
    // 87
    0x4A4A4A, 0x3F3F3F, R, // 90: TL_GOLD (ruoli 1-8), poi TL_GOLD_GLINT
    K, GOLD1, GOLD2, GOLD3, TG, DG, R, GOLD4, K, W, W, W, TG, DG, R, GOLD4, // 106: viola di OMEGA, poi TL_WHITE (ruoli 1-8)
    0xA040E0, W, W, W, W, W, W, W, W, // 115: punto di domanda di OMEGA, bordo delle caselle, ciano iperspazio, ciano P2
    0xE040FF, 0x464646, 0x38ECFF, 0x38ECEC,
];
