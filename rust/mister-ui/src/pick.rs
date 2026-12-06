//! Schermate di scelta di NEXT: prima la racchetta (con i ritratti dei personaggi, come
//! `PaddlePick` di paddle_ui.rs), poi i bonus (come il vecchio next_render.v: ogni colonna sta nella
//! sua metà dello schermo, gli oggetti di un lato sono ritagliati sulla sua metà).

use crate::arcade::{
    self, BANDS_FIRE_BIG, BANDS_P1_CUR, BANDS_P2_CUR, BANDS_P2_TITLE, BANDS_TITLE,
};
use crate::assets::game::{BONUS_NAMES, KIND_TAGS};
use crate::assets::{IMG_NAME, IMG_PICK_NET, portraits};
use crate::cast::{
    Cast, HALF_X, OMEGA, PADDLE_X, PORTRAIT_W, PORTRAIT_X, TOP, centered, flip_for_side, line, name_art, name_x,
    pal_of, portrait,
};
use crate::dl::{CLASS_A, Dl, Kind, Obj, code};
use crate::map;
use crate::moves::{self, PICK_FIRST_DELAY, PICK_INITIAL_STAGGER, PICK_REPEAT_PERIOD};
use crate::pal::{ACCENT, BLACK, CELL_FRAME, DIM, GRAY, OMEGA_Q, P2_CYAN, TL, WHITE, arc};
use crate::regs::{Regs, field};

const W: i32 = 320;

/// Stato della scelta dai registri.
struct Pick {
    cur: [u32; 2],
    mask: [u32; 2],
    ready: bool,
    cpu: bool,
    lock: u32,
    paddle: bool,
    kcur: [u32; 2],
    chosen: u32,
}

impl Pick {
    fn new(r: &Regs) -> Self {
        let w = r.w[7];
        let k = r.w[28];
        Self {
            cur: [field(w, 0, 3), field(w, 3, 3)],
            mask: [field(w, 6, 6), field(w, 12, 6)],
            ready: field(w, 22, 1) != 0,
            cpu: field(w, 23, 1) != 0,
            lock: field(w, 24, 2),
            paddle: field(w, 26, 1) != 0,
            kcur: [field(k, 0, 3), field(k, 3, 3)],
            chosen: field(k, 6, 2),
        }
    }
}

/// Booster accesi al cambio di racchetta (15 frame, come lo scatto) e alla conferma (il doppio).
const KICK_FRAMES: i32 = 15;
const CONFIRM_FRAMES: i32 = 30;
/// Crescita/rientro della cella selezionata (4 frame a 60 Hz, +1 px per lato a passo -> 40x40),
/// identici a `PICK_ZOOM_STEPS` / `PICK_ZOOM_STEP_PX` in `rust/game/src/paddle_ui.rs`.
const PICK_ZOOM_STEPS: i32 = 4;
const PICK_ZOOM_STEP_PX: i32 = 1;

/// Stato della scelta della racchetta che resta da un frame all'altro: cursori e conferme del frame
/// prima (per accorgersi dei cambi), booster accesi, crescita delle celle selezionate (0..=4) e
/// contatore di sosta di ciascun lato per la mossa tipica (avanzato a passo di `r.frame` a 11 bit).
pub struct PickFx {
    on: bool,
    kcur: [u32; 2],
    chosen: u32,
    kick: [(i32, i32); 2],
    last_f: i32,
    idle: [i32; 2],
    delay: [i32; 2],
    cell_zoom: [u8; 7],
    /// ordine di scelta dei bonus (0..6) per ciascun lato nella schermata PICK 3 BONUSES:
    /// tracciato lato firmware da `pick_mask` senza toccare l'RTL
    bonus_on: bool,
    bonus_mask: [u32; 2],
    bonus_order: [[u8; 3]; 2],
    bonus_len: [u8; 2],
}

impl PickFx {
    pub const fn new() -> Self {
        Self {
            on: false,
            kcur: [0; 2],
            chosen: 0,
            kick: [(0, 0); 2],
            last_f: 0,
            idle: [0; 2],
            delay: [PICK_FIRST_DELAY, PICK_FIRST_DELAY + PICK_INITIAL_STAGGER],
            cell_zoom: [0; 7],
            bonus_on: false,
            bonus_mask: [0; 2],
            bonus_order: [[0; 3]; 2],
            bonus_len: [0; 2],
        }
    }

    /// Fuori dalla scelta: alla prossima si riparte senza booster e si riazzerano gli ordini dei bonus.
    pub fn off(&mut self) {
        self.on = false;
        self.bonus_on = false;
    }

    /// Aggiorna l'ordine di scelta dei 3 bonus da `pick_mask` (0..6): un bit acceso si accoda,
    /// uno spento si toglie; all'ingresso (o su preset CPU/campione) si popola in ordine crescente.
    fn update_bonuses(&mut self, mask: [u32; 2]) {
        if !self.bonus_on {
            for (side, &m) in mask.iter().enumerate() {
                let mut len = 0usize;
                for br in 0..6u8 {
                    if (m >> br) & 1 != 0 && len < 3 {
                        self.bonus_order[side][len] = br;
                        len += 1;
                    }
                }
                self.bonus_len[side] = len as u8;
            }
            self.bonus_mask = mask;
            self.bonus_on = true;
            return;
        }
        for (side, &cur) in mask.iter().enumerate() {
            let old = self.bonus_mask[side];
            if old == cur {
                continue;
            }
            // rimuove i bonus deselezionati preservando l'ordine degli altri
            let mut len = self.bonus_len[side] as usize;
            let mut dst = 0usize;
            for src in 0..len {
                let b = self.bonus_order[side][src];
                if (cur >> b) & 1 != 0 {
                    self.bonus_order[side][dst] = b;
                    dst += 1;
                }
            }
            len = dst;
            // accoda i nuovi bonus accesi in questo frame
            for br in 0..6u8 {
                if (cur >> br) & 1 != 0 && (old >> br) & 1 == 0 && len < 3 {
                    self.bonus_order[side][len] = br;
                    len += 1;
                }
            }
            // controllo di coerenza (es. salto di stato nel simulatore)
            if len as u32 != cur.count_ones().min(3) {
                len = 0;
                for br in 0..6u8 {
                    if (cur >> br) & 1 != 0 && len < 3 {
                        self.bonus_order[side][len] = br;
                        len += 1;
                    }
                }
            }
            self.bonus_len[side] = len as u8;
        }
        self.bonus_mask = mask;
    }

    /// Posizione 0..3 del bonus `br` (0..6) nelle scelte del lato `side`, se presente.
    fn order_of(&self, side: usize, br: u8) -> Option<usize> {
        let len = self.bonus_len[side] as usize;
        (0..len).find(|&k| self.bonus_order[side][k] == br)
    }

    /// Al frame `f`: booster accesi dove il cursore è cambiato o la racchetta è appena confermata
    /// (non al primo frame della scelta); il contatore di sosta si azzera al cambio di cursore.
    fn update(&mut self, p: &Pick, f: i32) {
        let df = if self.on { (f - self.last_f).rem_euclid(2048) } else { 0 };
        for side in 0..2usize {
            let confirmed = p.chosen >> side & 1 != 0 && self.chosen >> side & 1 == 0;
            if !self.on {
                self.kick[side] = (0, 0);
                self.idle[side] = 0;
                self.delay[side] = PICK_FIRST_DELAY + if side == 1 { PICK_INITIAL_STAGGER } else { 0 };
            } else if confirmed {
                self.kick[side] = (f, CONFIRM_FRAMES);
                self.idle[side] += df;
            } else if p.kcur[side] != self.kcur[side] {
                self.kick[side] = (f, KICK_FRAMES);
                self.idle[side] = 0;
                self.delay[side] = PICK_FIRST_DELAY;
            } else {
                self.idle[side] += df;
            }
            if self.idle[side] >= self.delay[side] + PICK_REPEAT_PERIOD {
                self.idle[side] -= PICK_REPEAT_PERIOD;
            }
        }
        if !self.on {
            self.cell_zoom = [0; 7];
            for &c in &p.kcur {
                if (c as usize) < 7 {
                    self.cell_zoom[c as usize] = PICK_ZOOM_STEPS as u8;
                }
            }
        } else {
            let step = df.min(PICK_ZOOM_STEPS) as u8;
            for (i, z) in self.cell_zoom.iter_mut().enumerate() {
                let active = p.kcur[0] as usize == i || p.kcur[1] as usize == i;
                let locked = ((p.chosen & 1) != 0 && p.kcur[0] as usize == i)
                    || ((p.chosen & 2) != 0 && p.kcur[1] as usize == i);
                if locked {
                    *z = PICK_ZOOM_STEPS as u8;
                } else if active {
                    *z = z.saturating_add(step).min(PICK_ZOOM_STEPS as u8);
                } else {
                    *z = z.saturating_sub(step);
                }
            }
        }
        (self.on, self.kcur, self.chosen, self.last_f) = (true, p.kcur, p.chosen, f);
    }

    /// Fase dei booster del lato `side` al frame `f` (3, 2, 1, 0), come `Boost::new` di paddle_ui.rs
    /// con `fade` da 1 a 0 lungo la durata: i frame che restano su 15, arrotondati.
    fn stage(&self, side: usize, f: i32) -> u32 {
        let (t0, len) = self.kick[side];
        let e = (f - t0).rem_euclid(2048);
        if len == 0 || e >= len {
            return 0;
        }
        match ((len - e) * 30 + len) / (2 * len) {
            13.. => 3,
            7.. => 2,
            1.. => 1,
            _ => 0,
        }
    }

    /// Frame locale della mossa tipica del lato `side` (None se in attesa/pausa).
    fn move_frame(&self, side: usize, kind: u32) -> Option<i32> {
        moves::pick_move_frame(self.idle[side], self.delay[side], kind)
    }
}

// -------------------------------------------------- PICK 3 BONUSES arcade (variante A, capsule bianche)

/// Geometria 320x240 di PICK 3 BONUSES, allineata a `rust/game/src/next_ui.rs`.
const B_COL_X: [i32; 2] = [14, 168];
const B_COL_W: i32 = 138;
const B_HEAD_Y: i32 = 42;
const B_HEAD_H: i32 = 15;
const B_ROW_Y0: i32 = 61;
const B_ROW_STEP: i32 = 17;
const B_ROW_H: i32 = 15;
const B_SLOTS_Y: i32 = 166;
const B_DESC_X: i32 = 10;
const B_DESC_Y: i32 = 188;
const B_DESC_W: i32 = 300;
const B_DESC_H: i32 = 32;
const B_HINT_Y: i32 = 226;

/// Descrizioni brevi in inglese maiuscolo dei 6 bonus scegliibili (identiche a `next_ui.rs`).
const BONUS_DESCS: [&[u8]; 6] = [
    b"TELEPORT: PADDLE JUMPS TO BALL",
    b"SMASH: FASTER ANGLED SHOT",
    b"SLOW: BALL LOSES 1/3 SPEED",
    b"CURVE: THE NEXT SHOT CURVES",
    b"GHOST: SEEN ONLY IN FLASHES",
    b"STEER: GUIDE BALL UP AND DOWN",
];

/// Icone 9x9 dei 6 bonus scegliibili (TELEPORT, SMASH, SLOW, CURVE, GHOST, STEER), identiche a
/// `ICONS` di `next_ui.rs`, impacchettate in GRAM come capsule 13x13 da 1 solo oggetto per capsula.
const BONUS_ICONS: [[&[u8; 9]; 9]; 6] = [
    [
        b"#.......#",
        b"#.......#",
        b"#....#..#",
        b"#.....#.#",
        b"#.#######",
        b"#.....#.#",
        b"#....#..#",
        b"#.......#",
        b"#.......#",
    ],
    [
        b"......##.",
        b".....##..",
        b"....##...",
        b"...##....",
        b"..######.",
        b"....##...",
        b"...##....",
        b"..##.....",
        b".##......",
    ],
    [
        b"#########",
        b".#.....#.",
        b"..#...#..",
        b"...#.#...",
        b"....#....",
        b"...#.#...",
        b"..#.#.#..",
        b".#.###.#.",
        b"#########",
    ],
    [
        b"......###",
        b".....####",
        b"....#.###",
        b"...#.....",
        b"..#......",
        b"..#......",
        b"..#......",
        b"...#.....",
        b"....####.",
    ],
    [
        b"..#.#.#..",
        b".........",
        b"#.......#",
        b".........",
        b"#...#...#",
        b".........",
        b"#.......#",
        b".........",
        b"..#.#.#..",
    ],
    [
        b"..#####..",
        b".#.....#.",
        b"#.......#",
        b"#.......#",
        b"#########",
        b"#...#...#",
        b"#...#...#",
        b".#..#..#.",
        b"..#####..",
    ],
];

// Layout in GRAM a partire da `arcade::GRAM_FREE` (47..231 su 512 parole disponibili):
// - G_BADGE (11 parole): riquadro 13x11 a 1 bpp con bordo di 1 px
// - G_SLOT  (17 parole): riquadro 17x17 a 1 bpp con bordo di 1 px
// - G_CAP_FILL (6*13 = 78): capsule 13x13 piene (1=pittogramma, 0=fondo pieno; opaque=true)
// - G_CAP_OUT  (6*13 = 78): capsule 13x13 a contorno (1=bordo+pittogramma; opaque=false)
const G_BADGE: u32 = arcade::GRAM_FREE;
const G_SLOT: u32 = G_BADGE + 11;
const G_CAP_FILL: u32 = G_SLOT + 17;
const G_CAP_OUT: u32 = G_CAP_FILL + 6 * 13;
const BONUS_GRAM_LEN: usize = 11 + 17 + 6 * 13 + 6 * 13;

const fn icon_row_bits(row: &[u8; 9]) -> u32 {
    let mut w = 0u32;
    let mut c = 0usize;
    while c < 9 {
        if row[c] == b'#' {
            w |= 1u32 << (29 - c);
        }
        c += 1;
    }
    w
}

const fn build_bonus_gram() -> [u32; BONUS_GRAM_LEN] {
    let mut out = [0u32; BONUS_GRAM_LEN];
    let mut idx = 0usize;
    // G_BADGE: 13x11 (bit 31..=19)
    let mut r = 0usize;
    while r < 11 {
        out[idx] = if r == 0 || r == 10 { 0xFFF8_0000 } else { 0x8008_0000 };
        idx += 1;
        r += 1;
    }
    // G_SLOT: 17x17 (bit 31..=15)
    r = 0;
    while r < 17 {
        out[idx] = if r == 0 || r == 16 { 0xFFFF_8000 } else { 0x8000_8000 };
        idx += 1;
        r += 1;
    }
    // G_CAP_FILL: 6 capsule 13x13 con sola icona 9x9 centrata a (+2, +2)
    let mut b = 0usize;
    while b < 6 {
        r = 0;
        while r < 13 {
            out[idx] = if r >= 2 && r < 11 {
                icon_row_bits(BONUS_ICONS[b][r - 2])
            } else {
                0
            };
            idx += 1;
            r += 1;
        }
        b += 1;
    }
    // G_CAP_OUT: 6 capsule 13x13 con bordo 1 px + icona 9x9 centrata
    b = 0;
    while b < 6 {
        r = 0;
        while r < 13 {
            let border = if r == 0 || r == 12 { 0xFFF8_0000 } else { 0x8008_0000 };
            let icon = if r >= 2 && r < 11 {
                icon_row_bits(BONUS_ICONS[b][r - 2])
            } else {
                0
            };
            out[idx] = border | icon;
            idx += 1;
            r += 1;
        }
        b += 1;
    }
    out
}

const BONUS_GRAM: [u32; BONUS_GRAM_LEN] = build_bonus_gram();
const _: () = assert!((arcade::GRAM_FREE as usize) + BONUS_GRAM_LEN <= map::GRAM_WORDS as usize);

/// Oggetto 1 bpp dalla GRAM per riquadri/capsule della schermata PICK 3 BONUSES.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn gram_1bpp(d: &mut Dl, x: i32, y: i32, w: i32, h: i32, off: u32, opaque: bool, ca: u8, cb: u8) {
    let mut o = Obj::new(Kind::Img, x, y, w, h);
    o.base = map::GRAM_BASE as u32 + off;
    o.bpp = 0;
    o.ssh = 0;
    o.opaque = opaque;
    o.ca = ca;
    o.cb = cb;
    o.class = d.class;
    d.push(&o);
}

/// Scrive `src` dentro `buf` a partire da `pos` nel colore `col`, restituendo la nuova posizione.
fn push_cells(buf: &mut [(u8, u8)], mut pos: usize, src: &[u8], col: u8) -> usize {
    for &ch in src {
        if pos >= buf.len() {
            break;
        }
        buf[pos] = (code(ch), col);
        pos += 1;
    }
    pos
}

#[inline(never)]
pub fn draw(r: &Regs, fx: &mut PickFx, d: &mut Dl) {
    let p = Pick::new(r);
    d.class = CLASS_A;
    if p.paddle {
        // lo sfondo è il cielo visto da un'astronave, con le stelle cadenti nel colore del personaggio di
        // destra (l'avversario o P2)
        crate::space::draw(d, r.frame, p.kcur[1] as usize);
        fx.bonus_on = false;
        fx.update(&p, r.frame);
        paddles(r, fx, d, &p);
        return;
    }
    fx.on = false;
    fx.update_bonuses(p.mask);
    bonuses(r, fx, d, &p);
}

/// Schermata arcade PICK 3 BONUSES (variante A con capsule bianche), coerente con `next_ui.rs`
/// e dentro il tetto di 128 oggetti / ~310 cicli per riga di `ui_render.v`.
#[inline(never)]
fn bonuses(r: &Regs, fx: &PickFx, d: &mut Dl, p: &Pick) {
    arcade::init_gram(d);
    d.port().write_block(map::GRAM + arcade::GRAM_FREE, &BONUS_GRAM);

    let blink_slow = ((r.frame / 20) & 1) != 0;
    let phase = (r.frame / 16) & 1;

    // targa rossa smussata con titolo bicolore 2x e scintille ai lati
    arcade::plaque(d, 24, 6, 272, 28, arc::GOLD, arc::GOLD_DARK, arc::PLAQUE_RED);
    arcade::text_banded(d, b"PICK 3 BONUSES", 160, 13, 1, 0, Some(BLACK), BANDS_TITLE);
    arcade::sparkle(d, 13, 20, blink_slow);
    arcade::sparkle(d, 306, 20, !blink_slow);

    // angolari rossi con puntino oro attorno alle due colonne
    arcade::corners_red(d, 8, 38, 304, 134);

    // mezzeria verticale tratteggiata (un solo oggetto da IMG_PICK_NET ritagliato)
    let div = d.img_obj(159, 44, &IMG_PICK_NET, arc::SHADOW_DARK).clip(0, W, 44, 168);
    d.push(&div);

    let lt_a = arcade::checker_lt(d, 22, phase);
    let lt_b = arcade::checker_lt(d, 22, phase ^ 1);

    for (side, &col_x) in B_COL_X.iter().enumerate() {
        let mask = p.mask[side];
        let count = mask.count_ones();
        let locked = (p.lock >> side) & 1 != 0;
        let (p_col, p_border, p_dark, hl_bg, chk_a, head_bands, cur_bands) = if side == 0 {
            (
                arc::GOLD,
                arc::GOLD_DARK,
                arc::PERFECT_BG,
                arc::HL_BG,
                arc::ORANGE,
                BANDS_TITLE,
                BANDS_P1_CUR,
            )
        } else {
            (
                arc::BONUS_CYAN,
                arc::RUSH_BG,
                arc::TOTAL_BG,
                arc::BONUS_CYAN_SH,
                arc::TOTAL_BORDER,
                BANDS_P2_TITLE,
                BANDS_P2_CUR,
            )
        };

        // intestazione colonna: nastro con nome + contatore n/3 in una sola riga (3 oggetti)
        arcade::ribbon(d, col_x, B_HEAD_Y, B_COL_W, B_HEAD_H, p_border, p_dark, p_col);
        let head: &[u8] = if side == 0 {
            b"P1"
        } else if p.cpu {
            b"CPU"
        } else {
            b"P2"
        };
        let mut hbuf = [b' '; 15];
        hbuf[..head.len()].copy_from_slice(head);
        hbuf[12] = b'0' + (count.min(3) as u8);
        hbuf[13] = b'/';
        hbuf[14] = b'3';
        arcade::text_banded(d, &hbuf, col_x + 9, B_HEAD_Y + 4, 0, -1, Some(BLACK), head_bands);

        // sei righe a strisce alterne con capsula bianca 13x13, nome e badge d'ordine [1]/[2]/[3]
        for br in 0..6u32 {
            let y = B_ROW_Y0 + br as i32 * B_ROW_STEP;
            let rb = if br == 5 { 6 } else { br } as usize;
            let order = fx.order_of(side, br as u8);
            let taken = (mask >> br) & 1 != 0;
            let here = p.cur[side] == br && !locked && count < 3 && !p.ready;

            if here {
                d.rect(col_x, y + 1, B_COL_W - 8, B_ROW_H - 2, hl_bg);
                arcade::checker_rect(
                    d,
                    col_x + B_COL_W - 8,
                    y + 1,
                    8,
                    B_ROW_H - 2,
                    chk_a,
                    hl_bg,
                    if side == 0 { lt_a } else { lt_b },
                );
                d.rect(col_x, y, B_COL_W, 1, p_col);
                d.rect(col_x, y + B_ROW_H - 1, B_COL_W, 1, p_col);
                d.text(col_x + 4, y + 4, b">", p_col, 0);
            } else if br % 2 == 0 {
                d.rect(col_x, y, B_COL_W, B_ROW_H, arc::ZEBRA_BG);
            }

            // capsula bianca 13x13 da GRAM (1 solo oggetto)
            if taken || here {
                gram_1bpp(d, col_x + 15, y + 1, 13, 13, G_CAP_FILL + br * 13, true, BLACK, WHITE);
            } else {
                gram_1bpp(d, col_x + 15, y + 1, 13, 13, G_CAP_OUT + br * 13, false, arc::GRAY_DIM, 0);
            }

            if order.is_some() {
                gram_1bpp(d, col_x + 117, y + 2, 13, 11, G_BADGE, true, p_col, p_dark);
            }

            if here {
                arcade::text_banded(d, BONUS_NAMES[rb], col_x + 32, y + 4, 0, -1, Some(BLACK), cur_bands);
                if let Some(ord) = order {
                    let digit = [b'1' + ord as u8];
                    d.text(col_x + 120, y + 4, &digit, p_col, 0);
                }
            } else if let Some(ord) = order {
                // nome + cifra del badge in un solo oggetto `Kind::Text` (col 11 = +88 px = col_x + 120)
                let mut cells = [(code(b' '), WHITE); 12];
                let _ = push_cells(&mut cells, 0, BONUS_NAMES[rb], WHITE);
                cells[11] = (code(b'1' + ord as u8), p_col);
                d.cells(col_x + 32, y + 4, &cells);
            } else {
                d.text(col_x + 32, y + 4, BONUS_NAMES[rb], arc::GRAY_DIM, 0);
            }
        }

        // vassoi PICKS: tre slot 17x17 da GRAM + riga unica per "PICKS" e cifre degli slot vuoti
        let mut pcells = [(code(b' '), arc::SILVER_MID); 14];
        let _ = push_cells(&mut pcells, 0, b"PICKS", arc::SILVER_MID);
        let chosen_len = fx.bonus_len[side] as usize;
        for k in 0..3usize {
            let sx = col_x + 56 + k as i32 * 24;
            if k < chosen_len {
                let br = u32::from(fx.bonus_order[side][k]);
                gram_1bpp(d, sx, B_SLOTS_Y, 17, 17, G_SLOT, true, p_col, p_dark);
                gram_1bpp(d, sx + 2, B_SLOTS_Y + 2, 13, 13, G_CAP_FILL + br * 13, true, BLACK, WHITE);
            } else {
                gram_1bpp(d, sx, B_SLOTS_Y, 17, 17, G_SLOT, true, DIM, arc::ZEBRA_BG);
                pcells[7 + k * 3] = (code(b'1' + k as u8), arc::SHADOW_DARK);
            }
        }
        d.cells(col_x + 5, B_SLOTS_Y + 5, &pcells);
    }

    // fondo: nastro dorato READY! con scintille quando entrambi hanno scelto, altrimenti riquadro descrizioni + tasti
    if p.ready {
        arcade::gold_ribbon(d, 46, B_DESC_Y, 228, B_DESC_H);
        arcade::checker_rect(d, 52, B_DESC_Y + 5, 12, B_DESC_H - 10, arc::ORANGE, arc::HL_BG, lt_a);
        arcade::checker_rect(d, 256, B_DESC_Y + 5, 12, B_DESC_H - 10, arc::ORANGE, arc::HL_BG, lt_b);
        arcade::sparkle(d, 20, B_DESC_Y + 8, blink_slow);
        arcade::sparkle(d, 32, B_DESC_Y + 20, !blink_slow);
        arcade::sparkle(d, 299, B_DESC_Y + 8, !blink_slow);
        arcade::sparkle(d, 287, B_DESC_Y + 20, blink_slow);
        if r.blink < 37 {
            arcade::text_banded(d, b"READY!", 160, B_DESC_Y + 9, 1, 0, Some(arc::SHADOW_GOLD), BANDS_FIRE_BIG);
        }
    } else {
        d.rect(B_DESC_X + 1, B_DESC_Y + 1, B_DESC_W - 2, B_DESC_H - 2, arc::RIBBON_BG);
        d.rect(B_DESC_X, B_DESC_Y, B_DESC_W, 1, arc::GOLD_DARK);
        d.rect(B_DESC_X, B_DESC_Y + B_DESC_H - 1, B_DESC_W, 1, arc::GOLD_DARK);
        d.rect(B_DESC_X, B_DESC_Y + 1, 1, B_DESC_H - 2, arc::GOLD_DARK);
        d.rect(B_DESC_X + B_DESC_W - 1, B_DESC_Y + 1, 1, B_DESC_H - 2, arc::GOLD_DARK);

        for side in 0..2usize {
            let ry = B_DESC_Y + 4 + side as i32 * 14;
            let (p_col, text_col) = if side == 0 {
                (arc::GOLD, arc::CREAM)
            } else {
                (arc::BONUS_CYAN, arc::TOTAL_CYAN)
            };
            let is_cpu = p.cpu && side == 1;
            let tag: &[u8] = if is_cpu {
                b"CPU"
            } else if side == 0 {
                b"P1"
            } else {
                b"P2"
            };
            let bw = if is_cpu { 28 } else { 20 };
            d.rect(13, ry, bw, 11, p_col);

            // etichetta P1/P2/CPU + descrizione in un solo oggetto `Kind::Text`
            let mut line_cells = [(code(b' '), text_col); 36];
            let mut pos = push_cells(&mut line_cells, 0, tag, BLACK);
            pos += 1; // 1 spazio tra badge e testo (col 3 = x 40 per P1/P2, col 4 = x 48 per CPU)

            let locked = (p.lock >> side) & 1 != 0;
            let chosen_len = fx.bonus_len[side] as usize;
            if locked || chosen_len == 3 {
                let prefix: &[u8] = if locked { b"LOCKED: " } else { b"READY: " };
                pos = push_cells(&mut line_cells, pos, prefix, text_col);
                for k in 0..chosen_len {
                    if k > 0 {
                        pos = push_cells(&mut line_cells, pos, b", ", text_col);
                    }
                    let br = fx.bonus_order[side][k];
                    let rb = if br == 5 { 6 } else { br } as usize;
                    pos = push_cells(&mut line_cells, pos, BONUS_NAMES[rb], text_col);
                }
            } else {
                let cur = (p.cur[side] as usize).min(5);
                pos = push_cells(&mut line_cells, pos, BONUS_DESCS[cur], text_col);
            }
            d.cells(16, ry + 2, &line_cells[..pos]);
        }

        let hint: &[u8] = if field(r.w[7], 27, 2) == 0 { b"STICK + A" } else { b"TURN + A" };
        for (side, &cx) in B_COL_X.iter().enumerate() {
            if (p.lock >> side) & 1 == 0 {
                arcade::text_solid(d, hint, cx + B_COL_W / 2, B_HINT_Y, 0, 0, None, arc::SILVER_HI);
            }
        }
    }
}

// Scelta della racchetta (PaddlePick::draw di paddle_ui.rs), sulle righe di caratteri del C64: riga
// 0 il titolo, 1-3 il tempo, 4 P1/P2 e OK, 5-17 i ritratti grandi (colonne 0-10 e 29-39, quello di
// destra girato verso il centro), 5-12 la griglia 4x2 di caselle 4x4 (colonne 12-27, l'ultima è
// OMEGA, che non si sceglie), 13-21 il campo con le due racchette a grandezza reale, 18-21 i nomi
// disegnati, 22 le frasi, 24 i comandi o READY!.
const PORTRAIT_Y: i32 = TOP + 5 * 8;
const GRID_X: i32 = 12 * 8;
const GRID_Y: i32 = PORTRAIT_Y;
const CELL: i32 = 32;
const COURT_Y: i32 = TOP + 13 * 8;
const COURT_H: i32 = 9 * 8;
/// Centro verticale del nome disegnato: a metà fra il fondo comune dei ritratti (`ART_BASE`) e la
/// frase della riga 22 (le maiuscole cominciano 3 pixel e mezzo sopra il suo centro), come
/// `pick_name_y` di paddle_ui.rs.
fn name_y() -> i32 {
    TOP + (portraits::ART_BASE + 217) / 2
}

/// Angolo della casella `i` della griglia (prima riga ARCADE-TWIST, seconda BLASTER-OMEGA).
fn cell_xy(i: u32) -> (i32, i32) {
    (GRID_X + (i % 4) as i32 * CELL, GRID_Y + (i / 4) as i32 * CELL)
}

// Layout in GRAM per PICK YOUR PADDLE (507 parole su 512 disponibili):
// - G_PADDLE_HALO (3*9 = 27 parole): contorni neri 1 bpp a 8 direzioni per 1P, 2P e CPU
// - G_PADDLE_ZOOM (3*160 = 480 parole): fino a 3 ritratti ingranditi (32 righe x 5 parole a 4 bpp)
const G_PADDLE_HALO: u32 = 0;
const G_PADDLE_ZOOM: u32 = 27;
const G_ZOOM_STRIDE: u32 = 160;
const _: () = assert!(G_PADDLE_ZOOM + 3 * G_ZOOM_STRIDE <= map::GRAM_WORDS);

/// Ritratto 32x32 del personaggio `kind` (0..7) ingrandito a `size x size` (`32..=40`, pixel
/// nearest-neighbor centrati `((2*j+1)*16)/size` come il filtro Nearest di OpenGL su PC/web).
/// A `32` usa la ROM grafica; oltre scrive le 32 righe allargate in `GRAM` (`slot_base`) e le
/// scala in verticale con la tabella delle righe (`ltrow`), in un solo oggetto `Dl`.
#[inline(never)]
fn zoomed_portrait(d: &mut Dl, kind: usize, x: i32, y: i32, size: i32, slot_base: u32) {
    if size <= CELL {
        portrait(d, &portraits::SMALL[kind], kind, x, y);
        return;
    }
    let sz = size as usize;
    let mut col_map = [0u8; 40];
    for (dx, slot) in col_map[..sz].iter_mut().enumerate() {
        *slot = (((2 * dx as i32 + 1) * 16) / size) as u8;
    }
    let src_px = &portraits::SMALL_PX[kind];
    for v in 0..32usize {
        let src = &src_px[v * 4..v * 4 + 4];
        let mut dst = [0u32; 5];
        for (dx, &sx_u8) in col_map[..sz].iter().enumerate() {
            let sx = sx_u8 as usize;
            let nib = (src[sx >> 3] >> (28 - 4 * (sx & 7))) & 0xF;
            dst[dx >> 3] |= nib << (28 - 4 * (dx & 7));
        }
        d.port().write_block(map::GRAM + slot_base + (v * 5) as u32, &dst);
    }
    let mut rows = [0i32; 40];
    for (j, slot) in rows[..sz].iter_mut().enumerate() {
        *slot = (((2 * j as i32 + 1) * 16) / size) * 5;
    }
    let lt = d.lines(&rows[..sz]);
    let mut o = Obj::new(Kind::Img, x, y, size, size);
    o.base = map::GRAM_BASE as u32 + slot_base;
    o.bpp = 2;
    o.ssh = 0;
    o.ca = pal_of(kind);
    o.lt = Some(lt);
    o.ltrow = true;
    o.class = d.class;
    d.push(&o);
}

/// Etichetta `1P` (0), `2P` (1) o `CPU` (2) senza sfondo nero, con contorno nero di 1 px nelle 8
/// direzioni da `GRAM` (`TAG_HALO`) e glifi nel colore `col` (`align`: -1 sinistra, 0 centro, +1 destra).
#[inline(never)]
fn tag_outlined(d: &mut Dl, tag_idx: usize, x: i32, ly: i32, align: i8, col: u8) {
    let (bytes, l, r, hw): (&[u8], i32, i32, i32) = match tag_idx {
        0 => (b"1P", 1, 15, 18),
        1 => (b"2P", 0, 15, 18),
        _ => (b"CPU", 0, 23, 26),
    };
    let left_x = match align {
        0 => x - (l + r) / 2,
        1 => x - r,
        _ => x,
    };
    gram_1bpp(
        d,
        left_x - 1,
        ly - 1,
        hw,
        9,
        G_PADDLE_HALO + (tag_idx * 9) as u32,
        false,
        BLACK,
        0,
    );
    d.text(left_x, ly, bytes, col, 0);
}

#[inline(never)]
fn paddles(r: &Regs, fx: &PickFx, d: &mut Dl, p: &Pick) {
    let mut cast = Cast::new();
    let f = r.frame;
    centered(d, b"PICK YOUR PADDLE", 160, line(0), ACCENT);
    // griglia: le caselle dei sette tipi e quella di OMEGA in sagoma con il punto di domanda
    for i in 0..8u32 {
        let (x, y) = cell_xy(i);
        portrait(d, &portraits::SMALL[i as usize], i as usize, x, y);
        if i as usize == OMEGA {
            centered(d, b"?", x + CELL / 2, y + CELL - 6, OMEGA_Q);
        }
    }
    // cornice grigia della griglia 4x2 in 8 rettangoli (3 orizzontali + 5 verticali invece di 32):
    // pixel identici, risparmia 24 oggetti per lasciare margine alle celle ingrandite
    d.rect(GRID_X, GRID_Y, 4 * CELL, 1, CELL_FRAME);
    d.rect(GRID_X, GRID_Y + CELL - 1, 4 * CELL, 2, CELL_FRAME);
    d.rect(GRID_X, GRID_Y + 2 * CELL - 1, 4 * CELL, 1, CELL_FRAME);
    d.rect(GRID_X, GRID_Y, 1, 2 * CELL, CELL_FRAME);
    d.rect(GRID_X + CELL - 1, GRID_Y, 2, 2 * CELL, CELL_FRAME);
    d.rect(GRID_X + 2 * CELL - 1, GRID_Y, 2, 2 * CELL, CELL_FRAME);
    d.rect(GRID_X + 3 * CELL - 1, GRID_Y, 2, 2 * CELL, CELL_FRAME);
    d.rect(GRID_X + 4 * CELL - 1, GRID_Y, 1, 2 * CELL, CELL_FRAME);
    // sotto la griglia le due racchette, senza mezzeria (tolta nella 4.8, come su PC)
    for side in 0..2usize {
        let kind = p.kcur[side];
        let chosen = p.chosen >> side & 1 != 0;
        let fixed = p.lock >> side & 1 != 0;
        // tutti i personaggi finiscono sulla stessa riga: scendono fino a ART_BASE
        let drop = portraits::ART_BASE - portraits::ART_BOTTOM[kind as usize];
        cast.big(d, kind as usize, PORTRAIT_X[side], PORTRAIT_Y + drop, flip_for_side(kind as usize, side));
        let mid = PORTRAIT_X[side] + PORTRAIT_W / 2;
        let head: &[u8] = match side {
            0 => b"P1",
            _ if p.cpu && fixed => b"CPU",
            _ => b"P2",
        };
        centered(d, head, mid, line(4), WHITE);
        if chosen {
            centered(d, b"OK", mid + if side == 0 { 28 } else { -28 }, line(4), ACCENT);
        }
        let img = &IMG_NAME[kind as usize];
        name_art(d, kind, name_x(mid, img.w as i32), name_y(), TL);
        // la nave in volo, con la sua mossa tipica dopo ~0,5 s di sosta e ogni ~3 s
        moves::draw(
            d,
            kind,
            false,
            PADDLE_X[side],
            COURT_Y + COURT_H / 2,
            side,
            f,
            fx.move_frame(side, kind),
            fx.stage(side, f),
        );
        centered(d, KIND_TAGS[kind as usize], HALF_X[side], line(22), WHITE);
    }
    // cursori sopra la griglia: cella ingrandita fino a 40x40 (+4 px per lato) con contorno di 1 px
    // nel colore del giocatore (diviso in due L uguali sulla stessa cella) + 1 px nero esterno, ed
    // etichette 1P/2P/CPU senza sfondo nero, come `PaddlePick::draw_zoomed_cursors` su PC e web
    for (idx, halo) in portraits::TAG_HALO.iter().enumerate() {
        d.port().write_block(map::GRAM + G_PADDLE_HALO + (idx * 9) as u32, halo);
    }
    let mut draw_list: [(usize, i32, bool); 7] = [(0, 0, false); 7];
    let mut count = 0usize;
    for i in 0..7usize {
        let active = p.kcur[0] as usize == i || p.kcur[1] as usize == i;
        let grow = (fx.cell_zoom[i] as i32).clamp(0, PICK_ZOOM_STEPS) * PICK_ZOOM_STEP_PX;
        if active || grow > 0 {
            draw_list[count] = (i, grow, active);
            count += 1;
        }
    }
    // ordinamento per (active, grow): prima le celle in rientro, per ultime quelle puntate ora
    for a in 1..count {
        let key = draw_list[a];
        let mut b = a;
        while b > 0 && (draw_list[b - 1].2, draw_list[b - 1].1) > (key.2, key.1) {
            draw_list[b] = draw_list[b - 1];
            b -= 1;
        }
        draw_list[b] = key;
    }
    let start = count.saturating_sub(3);
    let same_cell = p.kcur[0] == p.kcur[1];
    let is_cpu = p.cpu && (p.lock >> 1 & 1 != 0);
    let mut gram_slot = 0u32;
    for &(i, grow, _) in &draw_list[start..count] {
        let cx0 = GRID_X + (i % 4) as i32 * CELL - grow;
        let cy0 = GRID_Y + (i / 4) as i32 * CELL - grow;
        let size = CELL + 2 * grow;
        let has_p1 = p.kcur[0] as usize == i;
        let has_p2 = p.kcur[1] as usize == i;

        if has_p1 || has_p2 {
            // 1 px nero esterno + 1 px colorato (alto+sinistra P1, basso+destra P2 se stessa cella)
            d.rect(cx0 - 2, cy0 - 2, size + 4, size + 4, BLACK);
            d.rect(cx0 - 1, cy0 - 1, size + 2, size + 2, if has_p1 { ACCENT } else { P2_CYAN });
            if has_p1 && has_p2 {
                d.rect(cx0 + size, cy0 - 1, 1, size + 2, P2_CYAN);
                d.rect(cx0, cy0 + size, size, 1, P2_CYAN);
            }
        } else {
            // cella in rientro: solo 1 px nero di stacco
            d.rect(cx0 - 1, cy0 - 1, size + 2, size + 2, BLACK);
        }

        let slot_base = G_PADDLE_ZOOM + gram_slot * G_ZOOM_STRIDE;
        if size > CELL {
            gram_slot += 1;
        }
        zoomed_portrait(d, i, cx0, cy0, size, slot_base);

        if has_p1 && has_p2 {
            tag_outlined(d, 0, cx0 + 2, cy0 + size - 9, -1, ACCENT);
            if is_cpu {
                tag_outlined(d, 2, cx0 + size - 2, cy0 + 2, 1, P2_CYAN);
            } else {
                tag_outlined(d, 1, cx0 + size - 2, cy0 + size - 9, 1, P2_CYAN);
            }
        } else if has_p1 || has_p2 {
            let side = usize::from(has_p2);
            let other = p.kcur[1 - side] as usize;
            let below_taken = !same_cell && i < 4 && other == i + 4;
            let ly = if below_taken { cy0 + 2 } else { cy0 + size - 9 };
            let (tag_idx, col) = if side == 0 {
                (0, ACCENT)
            } else if is_cpu {
                (2, P2_CYAN)
            } else {
                (1, P2_CYAN)
            };
            tag_outlined(d, tag_idx, cx0 + size / 2, ly, 0, col);
        }
    }
    if p.ready {
        if (f / 10) % 2 == 0 {
            centered(d, b"READY!", 160, line(24), ACCENT);
        }
    } else {
        // i comandi sotto la metà di chi sceglie (con il paddle o lo spinner si gira)
        let hint: &[u8] = if field(r.w[7], 27, 2) == 0 { b"STICK + A" } else { b"TURN + A" };
        for (side, x) in HALF_X.iter().enumerate() {
            if p.lock >> side & 1 == 0 {
                centered(d, hint, *x, line(24), GRAY);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Port;
    use crate::regs::M_PICK;
    use crate::win::Win;

    struct CountPort {
        obj_count: u32,
        objs: [(i32, i32, i32, i32); 128],
        cur_w: [u32; 8],
        max_lt: u32,
    }

    impl CountPort {
        fn new() -> Self {
            Self {
                obj_count: 0,
                objs: [(0, 0, 0, 0); 128],
                cur_w: [0; 8],
                max_lt: 0,
            }
        }

        fn max_line_pixels(&self) -> i32 {
            let mut worst = 0i32;
            for y in 0..240i32 {
                let mut px = 0i32;
                for i in 0..self.obj_count as usize {
                    let (ya, yb, x0, x1) = self.objs[i];
                    if y >= ya && y < yb {
                        px += (x1 - x0).max(0);
                    }
                }
                if px > worst {
                    worst = px;
                }
            }
            worst
        }

        /// Stima esatta dei cicli a 60 MHz per riga in `ui_render.v` (budget 3.816 cicli/riga):
        /// 320 pulizia + `obj_count` scansione + per ogni oggetto sulla riga 18 cicli fissi
        /// (`S_LOAD` 8 + `S_LT` 1 + `S_SET1` 2 + `S_SET2` 1 + `S_DRAIN` 6) + pixel disegnati.
        fn max_line_cycles(&self) -> i32 {
            let mut worst = 0i32;
            for y in 0..240i32 {
                let mut cyc = 320 + self.obj_count as i32;
                for i in 0..self.obj_count as usize {
                    let (ya, yb, x0, x1) = self.objs[i];
                    if y >= ya && y < yb {
                        cyc += 18 + (x1 - x0).max(0);
                    }
                }
                if cyc > worst {
                    worst = cyc;
                }
            }
            worst
        }
    }

    impl Port for CountPort {
        fn read(&mut self, _: u32) -> u32 {
            map::GFX_OK
        }
        fn write(&mut self, word: u32, value: u32) {
            if word == map::CTRL {
                self.obj_count = value & 0xFF;
            } else if (map::LT..map::LT + map::MAX_LT).contains(&word) {
                self.max_lt = self.max_lt.max(word - map::LT + 1);
            } else if word < map::TILE {
                let idx = (word / 8) as usize;
                let lane = (word % 8) as usize;
                self.cur_w[lane] = value;
                if lane == 7 && idx < 128 {
                    let ya = (self.cur_w[0] & 0x1FF) as i32;
                    let yb = ((self.cur_w[0] >> 9) & 0x1FF) as i32;
                    let cx0 = (self.cur_w[3] & 0x1FF) as i32;
                    let cx1 = ((self.cur_w[3] >> 9) & 0x1FF) as i32;
                    let raw_x = (self.cur_w[1] & 0x7FF) as i32;
                    let x = if raw_x >= 1024 { raw_x - 2048 } else { raw_x };
                    let w = ((self.cur_w[1] >> 22) & 0x3FF) as i32;
                    let x0 = x.max(cx0);
                    let x1 = (x + w).min(cx1);
                    self.objs[idx] = (ya, yb, x0, x1);
                }
            }
        }
    }

    #[test]
    fn bonus_order_tracks_picks_and_removals() {
        let mut fx = PickFx::new();
        fx.update_bonuses([0, 0]);
        assert_eq!(fx.bonus_len, [0, 0]);
        // P1 sceglie CURVE (3), poi TELEPORT (0), poi STEER (5)
        fx.update_bonuses([1 << 3, 1 << 4]);
        fx.update_bonuses([(1 << 3) | (1 << 0), (1 << 4) | (1 << 1)]);
        fx.update_bonuses([(1 << 3) | (1 << 0) | (1 << 5), (1 << 4) | (1 << 1)]);
        assert_eq!(fx.order_of(0, 3), Some(0));
        assert_eq!(fx.order_of(0, 0), Some(1));
        assert_eq!(fx.order_of(0, 5), Some(2));
        // toglie TELEPORT (0): STEER scala al posto 2 (indice 1)
        fx.update_bonuses([(1 << 3) | (1 << 5), (1 << 4) | (1 << 1)]);
        assert_eq!(fx.order_of(0, 3), Some(0));
        assert_eq!(fx.order_of(0, 0), None);
        assert_eq!(fx.order_of(0, 5), Some(1));
    }

    #[test]
    fn bonus_pick_never_overflows_budget() {
        // stati critici: 0/3, metà scelta (2/3 e 1/3), 2/3 ciascuno con cursori su righe già scelte,
        // 1P vs CPU, READY! (3/3 ciascuno)
        let cases: &[(u32, u32, u32, u32, bool, bool, u32)] = &[
            (0, 0, 0, 0, false, false, 0),
            (2, 4, 0b000011, 0b001000, false, false, 0),
            (0, 1, 0b000011, 0b000011, false, false, 0),
            (1, 3, 0b001010, 0b101000, false, false, 0),
            (2, 2, 0b010100, 0b010100, false, false, 0),
            (1, 0, 0b000001, 0b001110, false, true, 2),
            (2, 5, 0b000111, 0b111000, true, false, 0),
        ];
        for &(c0, c1, m0, m1, ready, cpu, lock) in cases {
            let mut fx = PickFx::new();
            for f in [0i32, 16, 20, 36] {
                let mut w = [0u32; crate::regs::WORDS];
                w[0] = M_PICK | ((f as u32) << 4);
                w[7] = c0
                    | (c1 << 3)
                    | (m0 << 6)
                    | (m1 << 12)
                    | (u32::from(ready) << 22)
                    | (u32::from(cpu) << 23)
                    | (lock << 24);
                let r = Regs::decode(w);
                let mut port = CountPort::new();
                let mut win = Win::new();
                let mut d = Dl::new(&mut port, &mut win);
                draw(&r, &mut fx, &mut d);
                d.finish();
                assert!(
                    port.obj_count < map::MAX_OBJ,
                    "overflow oggetti ({c0},{c1},{m0:#b},{m1:#b},ready={ready}): {}",
                    port.obj_count
                );
                // ui_render.v ha ~3.496 cicli utili per riga a 60 MHz (3.816 - 320 di pulizia)
                let max_px = port.max_line_pixels();
                assert!(
                    max_px <= 1200,
                    "riga troppo carica ({c0},{c1},ready={ready}): {max_px} px"
                );
            }
        }
    }

    #[test]
    fn paddle_pick_zoom_animation_and_budget() {
        // Verifica i 4 passi di crescita/rientro (32->34->36->38->40) e il budget oggetti/cicli
        // in tutte le combinazioni critiche (stessa cella 2P/CPU, riga bassa, mosse al picco, stella cadente).
        let mut fx = PickFx::new();
        let make_regs = |f: i32, k0: u32, k1: u32, chosen: u32, cpu: bool, lock: u32, ready: bool| {
            let mut w = [0u32; crate::regs::WORDS];
            w[0] = M_PICK | (((f as u32) & 0x7FF) << 4);
            w[7] = (1 << 26)
                | (u32::from(ready) << 22)
                | (u32::from(cpu) << 23)
                | (lock << 24);
            w[28] = k0 | (k1 << 3) | (chosen << 6);
            Regs::decode(w)
        };
        // Apertura: le celle puntate partono subito a regime (4 = 40x40)
        let r0 = make_regs(0, 0, 6, 2, false, 0, false);
        let mut port = CountPort::new();
        let mut win = Win::new();
        let mut d = Dl::new(&mut port, &mut win);
        draw(&r0, &mut fx, &mut d);
        d.finish();
        assert_eq!(fx.cell_zoom[0], 4);
        assert_eq!(fx.cell_zoom[6], 4);
        // P1 si sposta da ARCADE (0) a HAMMER (2): in 4 frame 0 rientra (3,2,1,0) e 2 cresce (1,2,3,4)
        for step in 1..=4i32 {
            let r = make_regs(step, 2, 6, 2, false, 0, false);
            let mut p = CountPort::new();
            let mut w = Win::new();
            let mut dl = Dl::new(&mut p, &mut w);
            draw(&r, &mut fx, &mut dl);
            dl.finish();
            assert_eq!(fx.cell_zoom[0], (4 - step) as u8);
            assert_eq!(fx.cell_zoom[2], step as u8);
            assert!(p.obj_count < map::MAX_OBJ, "overflow oggetti step {step}: {}", p.obj_count);
            assert!(p.max_line_cycles() < 3816, "overflow cicli step {step}: {}", p.max_line_cycles());
            assert!(p.max_lt <= map::MAX_LT);
        }

        // Casi peggiori: mosse tipiche al picco + stella cadente (frame 50) + 2 celle che rientrano
        let cases: &[(u32, u32, u32, bool, u32, bool)] = &[
            (2, 5, 0, false, 0, false), // HAMMER / RUSH
            (2, 2, 0, false, 0, false), // stessa cella 2P
            (2, 2, 2, true, 2, false),  // stessa cella 1P vs CPU
            (3, 5, 0, false, 0, false), // TWIST / RUSH
            (4, 1, 0, false, 0, false), // BLASTER / TITAN
            (1, 5, 0, false, 0, false), // TITAN / RUSH (verticalmente adiacenti)
            (6, 0, 3, false, 0, true),  // GUARDIAN / ARCADE (mosse piu ricche di oggetti) + READY!
        ];
        let mut worst_objs = 0u32;
        let mut worst_cyc = 0i32;
        let mut worst_lt = 0u32;
        for &(k0, k1, chosen, cpu, lock, ready) in cases {
            let mut fx = PickFx::new();
            // Frame 0..=90 (copre stella cadente a 41..87 e mosse tipiche da frame 30..90)
            // più cambio doppio al frame 52 per avere 3 celle zoomate insieme
            for f in 0..=90i32 {
                let (c0, c1) = if f == 52 { ((k0 + 1) % 7, (k1 + 1) % 7) } else { (k0, k1) };
                let r = make_regs(f, c0, c1, chosen, cpu, lock, ready);
                let mut p = CountPort::new();
                let mut w = Win::new();
                let mut dl = Dl::new(&mut p, &mut w);
                draw(&r, &mut fx, &mut dl);
                dl.finish();
                worst_objs = worst_objs.max(p.obj_count);
                worst_cyc = worst_cyc.max(p.max_line_cycles());
                worst_lt = worst_lt.max(p.max_lt);
                assert!(
                    p.obj_count < map::MAX_OBJ,
                    "overflow oggetti ({c0},{c1},f={f}): {}",
                    p.obj_count
                );
                assert!(
                    p.max_line_cycles() < 3816,
                    "overflow cicli ({c0},{c1},f={f}): {}",
                    p.max_line_cycles()
                );
                assert!(p.max_lt <= map::MAX_LT, "overflow lt ({c0},{c1},f={f}): {}", p.max_lt);
            }
        }
        extern crate std;
        std::println!(
            "paddle_pick budget max: oggetti={worst_objs}/{}, cicli/riga={worst_cyc}/3816, lt={worst_lt}/{}",
            map::MAX_OBJ,
            map::MAX_LT
        );
        assert!(worst_objs < map::MAX_OBJ && worst_cyc < 3816 && worst_lt <= map::MAX_LT);
    }
}
