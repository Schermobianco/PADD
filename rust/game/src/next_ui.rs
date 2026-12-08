//! Modalità NEXT a schermo: scelta dei bonus, capsule, riserve, barra delle mosse speciali ed
//! effetti.
//!
//! La logica è tutta nel core (`paddws_core::next`); qui ci sono solo il disegno
//! e lo stato puramente grafico (scie, scritte, trattini spazzati dalla COMETA).

use std::collections::VecDeque;

use macroquad::prelude::*;
use paddws_core::fixed::{ONE, to_f32};
use paddws_core::{
    Bonus, Event, Events, GUARDIAN_SECTORS, MAX_SPECIAL_LEVEL, Match, PaddleKind, ReserveSlot, Side, Special,
    SuperAnim, guardian_sector,
};

use crate::encoder::Action;
use crate::gamepad::Control;
use crate::input::{self, PadKeys};
use crate::paddle_ui::{self, Anim, Shape};
use crate::render::Renderer;
use crate::scenes::{App, Menu, Scene};
use crate::ships;
use crate::touch;

/// Icone 9x9 a 1 bit, come le bitmap del core MiSTer, nell'ordine di `Bonus`.
const ICONS: [[&str; 9]; Bonus::COUNT] = [
    [
        "#.......#",
        "#.......#",
        "#....#..#",
        "#.....#.#",
        "#.#######",
        "#.....#.#",
        "#....#..#",
        "#.......#",
        "#.......#",
    ],
    [
        "......##.",
        ".....##..",
        "....##...",
        "...##....",
        "..######.",
        "....##...",
        "...##....",
        "..##.....",
        ".##......",
    ],
    [
        "#########",
        ".#.....#.",
        "..#...#..",
        "...#.#...",
        "....#....",
        "...#.#...",
        "..#.#.#..",
        ".#.###.#.",
        "#########",
    ],
    [
        "......###",
        ".....####",
        "....#.###",
        "...#.....",
        "..#......",
        "..#......",
        "..#......",
        "...#.....",
        "....####.",
    ],
    [
        "..#.#.#..",
        ".........",
        "#.......#",
        ".........",
        "#...#...#",
        ".........",
        "#.......#",
        ".........",
        "..#.#.#..",
    ],
    [
        "#...#...#",
        ".#..#..#.",
        "..#.#.#..",
        "...###...",
        "#########",
        "...###...",
        "..#.#.#..",
        ".#..#..#.",
        "#...#...#",
    ],
    [
        "..#####..",
        ".#.....#.",
        "#.......#",
        "#.......#",
        "#########",
        "#...#...#",
        "#...#...#",
        ".#..#..#.",
        "..#####..",
    ],
    // BULLET: il proiettile con le due onde d'urto dietro
    [
        "..#......",
        ".#..#....",
        "#..#.....",
        "#.#.####.",
        "#.#.#####",
        "#.#.####.",
        "#..#.....",
        ".#..#....",
        "..#......",
    ],
];

/// Scelte predefinite quando scade il tempo.
const DEFAULT_PICK: [Bonus; 3] = [Bonus::Smash, Bonus::Teleport, Bonus::Slow];
/// Secondi per scegliere e pausa prima del servizio.
pub const READY_SECONDS: f64 = 1.2;
/// Geometria 320x240 della schermata arcade PICK 3 BONUSES (variante A con capsule bianche,
/// condivisa con `rust/mister-ui/src/pick.rs`).
const PICK_COL_X: [i32; 2] = [14, 168];
const PICK_COL_W: i32 = 138;
const PICK_HEAD_Y: i32 = 42;
const PICK_HEAD_H: i32 = 15;
const PICK_ROW_Y0: i32 = 61;
const PICK_ROW_STEP: i32 = 17;
const PICK_ROW_H: i32 = 15;
const PICK_SLOTS_Y: i32 = 166;
const PICK_DESC_X: i32 = 10;
const PICK_DESC_Y: i32 = 188;
const PICK_DESC_W: i32 = 300;
const PICK_DESC_H: i32 = 32;
const PICK_HINT_Y: i32 = 226;

/// Descrizione breve in inglese maiuscolo di ciascun bonus scegliibile (riquadro inferiore di
/// PICK 3 BONUSES, entro 30 caratteri così con l'etichetta P1/P2/CPU resta sotto 36).
fn bonus_desc(bonus: Bonus) -> &'static str {
    match bonus {
        Bonus::Teleport => "TELEPORT: PADDLE JUMPS TO BALL",
        Bonus::Smash => "SMASH: FASTER ANGLED SHOT",
        Bonus::Slow => "SLOW: BALL LOSES 1/3 SPEED",
        Bonus::Curve => "CURVE: THE NEXT SHOT CURVES",
        Bonus::Ghost => "GHOST: SEEN ONLY IN FLASHES",
        Bonus::Steer => "STEER: GUIDE BALL UP AND DOWN",
        _ => "",
    }
}
/// Scatto in avanti: booster accesi di tutte le racchette e immagini del RUSH (l'avanzamento a
/// schermo dura meno).
const RUSH_GHOST_SECONDS: f64 = paddle_ui::BOOST_SECONDS as f64;
/// Nome di una mossa speciale di livello `level`: al livello massimo con "MAX" davanti.
pub fn special_title(special: Special, level: u8) -> String {
    if level >= MAX_SPECIAL_LEVEL {
        format!("MAX {}", special.name())
    } else {
        special.name().to_string()
    }
}

/// Lampo del blocco del muro del GUARDIAN che rimanda la palla (0,25 s), poi si sbriciola in
/// schegge (0,45 s).
const BARRIER_FLASH_SECONDS: f64 = 0.7;
const BARRIER_BLINK_SECONDS: f64 = 0.25;
/// Durata della scritta "P1 SMASH!": si accende e si spegne come un vecchio televisore. Una riga
/// bianca si allarga (`CRT_STEP`) e si apre in altezza (`CRT_STEP`) mostrando la scritta; alla fine
/// si richiude in una riga, la riga si stringe e resta un puntino (`CRT_DOT`).
const LABEL_SECONDS: f64 = 1.2;
const CRT_STEP: f64 = 5.0 / 60.0;
const CRT_DOT: f64 = 3.0 / 60.0;
/// Scritta della mossa speciale, solo al colpo (con la mossa armata non si scrive niente: la dice
/// la barra che lampeggia nel suo colore). Per `SPECIAL_BLOCK` blocchi bianchi al posto delle
/// lettere, poi le lettere, bianche fino a `SPECIAL_WHITE`; i trattini sotto le lettere (due righe
/// con la MAX) restano accesi per `SPECIAL_DASH_LIT`; da `SPECIAL_BLINK` lampeggia, fino a
/// `SPECIAL_HIT_SECONDS`.
const SPECIAL_BLOCK: f64 = 2.0 / 60.0;
const SPECIAL_WHITE: f64 = 4.0 / 60.0;
const SPECIAL_DASH_LIT: f64 = 24.0 / 60.0;
const SPECIAL_BLINK: f64 = 44.0 / 60.0;
const SPECIAL_HIT_SECONDS: f64 = 1.0;
/// Quadrato che si allarga sul colpo speciale e dove RISING STRIKE s'impenna.
const BURST_SECONDS: f64 = 0.3;
/// Colpo di una mossa speciale, sulla racchetta di chi l'ha fatto: rinculo e onda d'urto (con la MAX
/// anche le immagini della racchetta) e lampo nei primi `KICK_FLASH_SECONDS`. La scossa del campo
/// sulla MAX la gestisce `Play` insieme a SMASH e punti (`screen_shake`).
const KICK_SECONDS: f64 = 0.3;
const KICK_FLASH_SECONDS: f64 = 0.07;

/// RUSH, il pilota agitato che non sta fermo: la nave è ferma e ogni tanto fa un tic, un pixel
/// arcade in avanti per due frame, a volte due di fila, a intervalli irregolari (circa uno al
/// secondo). Il tick (240 al secondo) si divide in quarti di secondo: in uno su cinque c'è un tic
/// (doppio una volta su quattro), nel punto scelto da un hash del quarto e del lato. Spostamento
/// in pixel arcade (0 o 1) verso l'avversario.
fn rush_twitch(tick: u64, side: usize) -> f32 {
    const SLOT: u64 = 60;
    const TIC: u64 = 8;
    let mut h = ((tick / SLOT) ^ ((side as u64) << 40)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 29;
    if h % 10 >= 2 {
        return 0.0;
    }
    let start = (h >> 8) % 24;
    let k = tick % SLOT;
    let tic = |at: u64| (at..at + TIC).contains(&k);
    if tic(start) || ((h >> 16) & 3 == 0 && tic(start + 20)) { 1.0 } else { 0.0 }
}
/// Coda della palla con boost, curva, STEER e SLOW: posizioni dei tick precedenti (240 al secondo,
/// quindi 0,1 s), larghe quanto la palla, che sfumano dal grigio al nero.
const TRAIL_TICKS: usize = 24;
/// Salto del TELEPORT, seguendo la palla in arrivo dalla metà campo fino alla racchetta (così in
/// posizione di dash, anche quello lungo del RUSH, l'animazione accelera e termina sempre prima
/// dell'impatto): la racchetta si scompone a righe nei primi `WARP_SPAN` della corsa, poi si
/// ricompone sul punto d'arrivo da `WARP_EXIT_AT` per altri `WARP_SPAN`.
const WARP_SPAN: f32 = 0.32;
const WARP_EXIT_AT: f32 = 0.36;
/// Bullet time, solo con i colori della palette (come sul MiSTer e sul C64): quello che è bianco
/// diventa grigio, tranne la racchetta di chi l'ha attivato, che ha un bordo di accento; la coda
/// della palla è lunga il doppio e lascia immagini grigie ogni `BULLET_GHOST_STEP` posizioni, fino
/// a `BULLET_GHOST_TICKS` (meno immagini, e bordo che lampeggia, durante le rampe).
const BULLET_GHOST_STEP: usize = 12;
const BULLET_GHOST_TICKS: usize = 96;
/// OMEGA: la racchetta ha il corpo normale e i segni nel viola di OMEGA (il suo accento, come in
/// `portraits.json`; l'easter egg RED lascia stare i viola). A ogni trasformazione un lampo bianco di
/// 8 frame, anche sui segni.
const OMEGA_PURPLE: Color = Color::new(224.0 / 255.0, 64.0 / 255.0, 1.0, 1.0);
pub const MORPH_FLASH_SECONDS: f64 = 8.0 / 60.0;
/// OMEGA: a ogni trasformazione, con il lampo, il nome disegnato della forma nuova (la grafica delle
/// presentazioni) per `MORPH_NAME_SECONDS`, nella metà del campo di OMEGA in alto; negli ultimi
/// `MORPH_NAME_BLINK` lampeggia e sparisce.
pub const MORPH_NAME_SECONDS: f64 = 1.0;
const MORPH_NAME_BLINK: f64 = 10.0 / 60.0;
/// Altezza del centro del nome (frazione dell'altezza del campo, dall'alto).
const MORPH_NAME_Y: f32 = 0.3;

/// Colore dei segni della racchetta di OMEGA (il viola del suo accento, come il sigillo e il C64).
pub fn omega_color(_app: &App) -> Color {
    OMEGA_PURPLE
}

/// BULLET a schermo, per chi l'ha attivato.
#[derive(Clone, Copy)]
pub struct BulletLook {
    /// lato di chi l'ha attivato
    pub side: usize,
    /// scattato (bullet time in corso); false = armato, in attesa della palla
    pub on: bool,
    /// intensità da 0 a 1: sale con la rampa d'entrata del core, torna a 0 subito alla fine
    pub k: f32,
}

/// Il BULLET a schermo; None se nessuno l'ha attivato.
pub fn bullet_look(game: &Match) -> Option<BulletLook> {
    let n = game.next.as_ref()?;
    let side = n.bullet? as usize;
    let k = if n.bullet_on {
        // `bullet_timer` scende da `bullet_ramp_ticks` a 0 dallo scatto
        let ramp = game.params.bullet_ramp_ticks.max(1) as f32;
        ((ramp - n.bullet_timer as f32 + 1.0) / ramp).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Some(BulletLook {
        side,
        on: n.bullet_on,
        k,
    })
}

/// Bullet time in corso (il BULLET è scattato): intensità e lato di chi l'ha attivato.
pub fn bullet_time(game: &Match) -> Option<BulletLook> {
    bullet_look(game).filter(|b| b.on)
}

/// Colore di un oggetto rallentato dal bullet time: con `on` il bianco diventa grigio, gli altri
/// colori (grigio, accento, nero) restano.
pub fn slowed_color(c: Color, on: bool, white: Color, gray: Color) -> Color {
    if on && c == white { gray } else { c }
}

/// Tasti della scelta per giocatore: (su, giù, prendi/lascia).
pub const PICK_KEYS: [(KeyCode, KeyCode, KeyCode); 2] = [
    (KeyCode::W, KeyCode::S, KeyCode::C),
    (KeyCode::Up, KeyCode::Down, KeyCode::Minus),
];

/// Tasti NEXT in partita per giocatore: (seleziona, attiva).
pub const BONUS_KEYS: [(KeyCode, KeyCode); 2] = [(KeyCode::F, KeyCode::C), (KeyCode::Period, KeyCode::Minus)];

/// Avanzamento (0..=30) della materializzazione a righe della palla nuova al centro prima della
/// battuta (come il TELEPORT, in circa 0,3 s = 72 tick a 240 Hz): `None` quando la palla è già
/// intera o in gioco. Stessa formula di `pong_top.v` (`(elapsed * 7) >> 4`).
pub fn serve_scan_level(game: &Match) -> Option<i32> {
    if !game.serving() {
        return None;
    }
    let total = game.params.serve_ticks;
    let elapsed = total.saturating_sub(game.serve_timer);
    let lvl = if total >= 72 {
        ((elapsed * 7) >> 4).min(32) as i32
    } else {
        (elapsed * 32 / total.max(1)).min(32) as i32
    };
    (lvl < 31).then_some(lvl)
}

/// Palla che si materializza riga per riga come la racchetta del TELEPORT (`paddle_ui::scan_row`):
/// le righe in luce (`1`) tremolano di ±1 pixel arcade nel colore `glow`, quelle piene (`2`)
/// prendono `color` (con il rilievo di NEXT se `relief`).
#[allow(clippy::too_many_arguments)]
pub fn draw_scan_ball(
    r: &Renderer,
    (x, y): (f32, f32),
    size: f32,
    u: f32,
    color: Color,
    glow: Color,
    level: i32,
    jitter: bool,
    relief: bool,
    rightward: bool,
) {
    let (x0, y0) = (x - size / 2.0, r.screen_y(y) - size / 2.0);
    let rows = (size / u).round().max(1.0) as i32;
    let row_h = size / rows as f32;
    let shade = Color::new(color.r * 212.0 / 255.0, color.g * 214.0 / 255.0, color.b * 224.0 / 255.0, color.a);
    let back_x = if rightward { x0 } else { x0 + size - u };
    for v in 0..rows {
        let st = paddle_ui::scan_row(v, level, true);
        if st == 0 {
            continue;
        }
        let ry = y0 + v as f32 * row_h;
        if st == 1 {
            let dx = if ((v & 1) == 1) ^ jitter { u } else { -u };
            draw_rectangle(x0 + dx, ry, size, row_h, glow);
        } else {
            draw_rectangle(x0, ry, size, row_h, color);
            if relief {
                draw_rectangle(back_x, ry, u, row_h, shade);
                if v == rows - 1 {
                    draw_rectangle(x0, ry, size, row_h, shade);
                }
            }
        }
    }
}

/// La palla quadrata di lato `size` centrata in (x, y) (coordinate del core) con il rilievo delle
/// racchette (`paddle_ui`): ombra portata grigio scuro 1 pixel in basso e 1 dietro rispetto al
/// moto (con `shadow`), colonna del retro e fila di fondo un tono sotto il colore. Solo colori pieni.
fn draw_relief_ball(r: &Renderer, (x, y): (f32, f32), size: f32, u: f32, color: Color, rightward: bool, shadow: bool) {
    let back = if rightward { -1.0 } else { 1.0 };
    let (x0, y0) = (x - size / 2.0, r.screen_y(y) - size / 2.0);
    if shadow {
        draw_rectangle(x0 + back * u, y0 + u, size, size, Color::from_rgba(48, 48, 58, 255));
    }
    draw_rectangle(x0, y0, size, size, color);
    let shade = Color::new(color.r * 212.0 / 255.0, color.g * 214.0 / 255.0, color.b * 224.0 / 255.0, color.a);
    draw_rectangle(if rightward { x0 } else { x0 + size - u }, y0, u, size, shade);
    draw_rectangle(x0, y0 + size - u, size, u, shade);
}

/// Lato di un pixel "arcade" (lo schermo a 320x240 del core MiSTer).
pub fn unit(app: &App) -> f32 {
    app.renderer.world_h / 240.0
}

/// Centro del posto `i` della riserva del giocatore `side`, in coordinate di disegno.
fn reserve_slot(w: f32, u: f32, size: f32, side: usize, i: usize) -> (f32, f32) {
    let step = size + 4.0 * u;
    let cx = if side == 0 {
        6.0 * u + size / 2.0 + i as f32 * step
    } else {
        w - 6.0 * u - size / 2.0 - i as f32 * step
    };
    (cx, 4.0 * u + size / 2.0)
}

/// Bonus della riserva di `side` sotto il punto `p` (coordinate di disegno), con un margine per
/// il dito: l'area di ogni posto è larga quanto il passo tra le capsule e alta il doppio. Restituisce
/// l'indice del bonus nella riserva del core: i posti a schermo seguono `shown_reserve`, e il posto
/// del bonus armato non si può scegliere.
pub fn reserve_slot_at(app: &App, game: &Match, side: usize, p: Vec2) -> Option<usize> {
    let n = game.next.as_ref()?;
    let (u, size) = (unit(app), to_f32(game.params.capsule_half) * 2.0);
    n.players[side].shown_reserve().into_iter().enumerate().find_map(|(i, slot)| {
        let ReserveSlot::Held(_, j) = slot else { return None };
        let (cx, cy) = reserve_slot(app.renderer.world_w, u, size, side, i);
        ((p.x - cx).abs() <= size / 2.0 + 2.0 * u && (p.y - cy).abs() <= size).then_some(j as usize)
    })
}

/// Icona 9x9 con l'angolo in alto a sinistra in (x, y), coordinate di disegno.
pub fn draw_icon(bonus: Bonus, x: f32, y: f32, u: f32, color: Color) {
    draw_bits(&ICONS[bonus as usize], x, y, u, false, color);
}

/// Bitmap 9x9 con l'angolo in alto a sinistra in (x, y), coordinate di disegno; `mirror` la
/// specchia in orizzontale.
pub fn draw_bits(rows: &[&str; 9], x: f32, y: f32, u: f32, mirror: bool, color: Color) {
    for (r, row) in rows.iter().enumerate() {
        for (c, ch) in row.bytes().enumerate() {
            if ch == b'#' {
                let c = if mirror { 8 - c } else { c };
                draw_rectangle(x + c as f32 * u, y + r as f32 * u, u, u, color);
            }
        }
    }
}

/// Raggi dei due archi delle righe di rotazione oltre la punta della racchetta, in pixel arcade.
const SPIN_RADII: [f32; 2] = [5.0, 2.0];
/// Per ogni arco, da dove a dove resta dietro la punta (radianti); e dove il bianco diventa
/// grigio e il grigio scuro a scacchi, per tutti e due.
const SPIN_SPANS: [(f32, f32); 2] = [(0.30, 1.75), (0.65, 1.45)];
const SPIN_GRAY_AT: f32 = 0.80;
const SPIN_DARK_AT: f32 = 1.15;

/// Righe di rotazione della racchetta che gira con il SUPER armato (centro `(cx, cy)` sullo schermo,
/// alta `ph`, girata di `angle` in senso orario): due archi dietro ogni punta, fermi rispetto alla
/// racchetta, quindi girano con lei. Bianchi vicino alla punta, poi grigi, poi scuri e a scacchi;
/// a pixel arcade (`u`).
fn draw_spin_lines((cx, cy): (f32, f32), ph: f32, angle: f32, u: f32, (white, gray): (Color, Color)) {
    let dark = Color::new(gray.r * 0.5, gray.g * 0.5, gray.b * 0.5, 1.0);
    for tip in [-std::f32::consts::FRAC_PI_2, std::f32::consts::FRAC_PI_2] {
        for (extra, (from, to)) in SPIN_RADII.into_iter().zip(SPIN_SPANS) {
            let rad = ph * 0.5 + extra * u;
            // un passo di mezzo pixel arcade: nessun buco lungo l'arco
            let steps = ((to - from) * rad / u * 2.0).ceil() as usize;
            for i in 0..=steps {
                let behind = from + (to - from) * i as f32 / steps as f32;
                let a = tip + angle - behind;
                let (px, py) = ((rad * a.cos() / u).round(), (rad * a.sin() / u).round());
                let color = if behind < SPIN_GRAY_AT {
                    white
                } else if behind < SPIN_DARK_AT {
                    gray
                } else if (px + py).rem_euclid(2.0) == 0.0 {
                    dark
                } else {
                    continue;
                };
                draw_rectangle(cx + (px - 0.5) * u, cy + (py - 0.5) * u, u, u, color);
            }
        }
    }
}

/// Onda d'urto del colpo di una mossa davanti alla racchetta in (x, y) (coordinate del core), a
/// `k` (0..1) della sua durata; `back` è il verso del fondo del campo di chi colpisce. STRAIGHT
/// SHOT: due righe orizzontali che partono dalla faccia e corrono avanti accorciandosi; RISING
/// STRIKE: un gallone a 45 gradi, come l'impennata, che si allontana (aperto in su e in giù: non
/// dice da che parte la palla s'impennerà). Con la MAX anche due immagini della racchetta dietro.
#[allow(clippy::too_many_arguments)]
fn draw_kick(
    r: &Renderer,
    special: Special,
    max: bool,
    k: f32,
    (x, y): (f32, f32),
    (pw, ph): (f32, f32),
    back: f32,
    u: f32,
    accent: Color,
) {
    let fwd = -back;
    let face = x + fwd * pw / 2.0;
    let fade = Color { a: 1.0 - k, ..accent };
    match special {
        Special::Straight => {
            let len = 12.0 * u * (1.0 - k) + 2.0 * u;
            let from = face + fwd * (2.0 * u + 30.0 * u * k);
            for dy in [-ph / 4.0, ph / 4.0] {
                r.rect_centered(from + fwd * len / 2.0, y + dy, len, u, fade);
            }
        }
        Special::Rise => {
            let tip = face + fwd * (4.0 * u + 24.0 * u * k);
            let arm = ((6.0 + 6.0 * k) as u32).max(1);
            for i in 0..arm {
                let d = i as f32 * u;
                r.rect_centered(tip - fwd * d, y + d, u, u, fade);
                r.rect_centered(tip - fwd * d, y - d, u, u, fade);
            }
        }
    }
    if max {
        for i in 1..=2 {
            let off = back * i as f32 * 4.0 * u * (1.0 + k);
            let a = (1.0 - k) * 0.5 / i as f32;
            r.rect_centered(x + off, y, pw, ph, Color { a, ..accent });
        }
    }
}

/// Barra delle mosse speciali: rettangolo (x, y, w, h) in coordinate di disegno, riempito per
/// `value / max` a partire dal lato destro (`from_right`) o sinistro, con le tacche del costo di
/// una mossa. Sotto il costo il riempimento è grigio, sopra bianco; `ready` (una mossa
/// disponibile) lo colora con l'accento e `flash` lo fa lampeggiare; `armed` (mossa armata) gli dà
/// il colore della mossa. Le tacche sono larghe `tick_w` e sporgono di `tick_out` sopra e sotto.
#[allow(clippy::too_many_arguments)]
pub fn draw_meter(
    (x, y, w, h): (f32, f32, f32, f32),
    u: f32,
    value: f32,
    max: f32,
    cost: f32,
    from_right: bool,
    (ready, flash, armed): (bool, bool, Option<Color>),
    (tick_w, tick_out): (f32, f32),
    (white, gray, accent): (Color, Color, Color),
) {
    let max = max.max(1.0);
    let inner = w - 2.0 * u;
    let fill = (value / max).clamp(0.0, 1.0) * inner;
    let color = if let Some(c) = armed {
        c
    } else if ready {
        if flash { white } else { accent }
    } else if value >= cost {
        white
    } else {
        gray
    };
    draw_rectangle_lines(x, y, w, h, u, if ready { accent } else { Color { a: 0.6, ..gray } });
    let fx = if from_right { x + w - u - fill } else { x + u };
    draw_rectangle(fx, y + u, fill, h - 2.0 * u, color);
    // tacche del costo: a metà con i valori di default (due mosse a barra piena)
    let mut k = cost.max(1.0);
    while k < max - 0.5 {
        let off = k / max * inner;
        let tx = if from_right { x + w - u - off } else { x + u + off };
        let color = if ready { accent } else { gray };
        draw_rectangle(tx - tick_w / 2.0, y - tick_out, tick_w, h + 2.0 * tick_out, color);
        k += cost.max(1.0);
    }
}

/// Capsula di lato `size` centrata in (cx, cy): bordo e icona, oppure in negativo.
pub fn draw_capsule(bonus: Bonus, cx: f32, cy: f32, size: f32, u: f32, inverted: bool, color: Color) {
    let (x, y) = (cx - size / 2.0, cy - size / 2.0);
    let icon = 9.0 * u;
    let (ix, iy) = (cx - icon / 2.0, cy - icon / 2.0);
    if inverted {
        draw_rectangle(x, y, size, size, color);
        draw_icon(bonus, ix, iy, u, BLACK);
    } else {
        draw_rectangle_lines(x, y, size, size, u * 2.0, color);
        draw_icon(bonus, ix, iy, u, color);
    }
}

/// Posizione della palla come frazione della larghezza del campo, dal bordo del giocatore `side`.
fn field_share(game: &Match, side: usize) -> f32 {
    let share = to_f32(game.ball.x) / to_f32(game.params.width);
    if side == 0 { share } else { 1.0 - share }
}

/// Posizione della racchetta di `side` come frazione della larghezza del campo, dal suo bordo.
fn pad_share(game: &Match, side: usize) -> f32 {
    let share = to_f32(game.paddles[side].x) / to_f32(game.params.width);
    if side == 0 { share } else { 1.0 - share }
}

/// Avanzamento del salto del TELEPORT con la palla a `share` e la racchetta a `pad` (da metà campo
/// alla racchetta): parte affondata nel primo portale e parte uscita dal secondo, da 0 a 1.
/// In posizione di dash la corsa dalla metà campo è più corta, quindi il salto accelera e termina
/// sempre prima che la palla arrivi alla racchetta.
fn warp_progress(share: f32, pad: f32) -> (f32, f32) {
    let span = (0.5 - pad).max(0.05);
    let t = ((0.5 - share) / span).clamp(0.0, 1.0);
    let sunk = (t / WARP_SPAN).clamp(0.0, 1.0);
    let out = ((t - WARP_EXIT_AT) / WARP_SPAN).clamp(0.0, 1.0);
    (sunk, out)
}

/// Salto del TELEPORT (coordinate del core, y verso l'alto): la racchetta vera (con il suo tipo e i
/// suoi dettagli) si scompone a righe dove si trovava (`sunk`) e si ricompone a righe sul punto
/// d'arrivo (`out`), con le righe che passano per il colore del personaggio (`paddle_ui::scan_row`).
/// `draw_at(y, scan)` disegna la racchetta.
fn draw_warp((from, to): (f32, f32), (sunk, out): (f32, f32), jitter: bool, mut draw_at: impl FnMut(f32, paddle_ui::Scan)) {
    let (s, o) = ((sunk * 32.0).round() as i32, (out * 32.0).round() as i32);
    draw_at(from, paddle_ui::Scan { level: s, arriving: false, jitter });
    draw_at(to, paddle_ui::Scan { level: o, arriving: true, jitter });
}

// ------------------------------------------------------------------ scelta

/// Scelta dei 3 bonus di ciascun giocatore prima della partita.
pub struct Pick {
    /// il giocatore di destra è il computer: sceglie da solo
    cpu: bool,
    /// lato che ha già i suoi bonus e non sceglie: la CPU, o il campione quando entra uno sfidante
    fixed: Option<usize>,
    /// CHALLENGE: sceglie lo sfidante di questo lato, poi si gioca la sfida
    duel: Option<Side>,
    cursor: [usize; 2],
    chosen: [Vec<Bonus>; 2],
    /// scelta chiusa: con tasti ed encoder al terzo bonus, con il touch toccando OK
    confirmed: [bool; 2],
    ready: Option<f64>,
    /// encoder già impostati per la scelta
    knobs_ready: bool,
    /// partita online: il lato fisso è dell'altro giocatore, che sceglie sul suo schermo; i suoi
    /// bonus arrivano dalla stanza (`online::Room`). Una scelta chiusa non si riapre
    remote: bool,
}

impl Pick {
    pub fn new(app: &App) -> Self {
        let mut chosen = [Vec::new(), Vec::new()];
        if let Some(run) = &app.run {
            // i bonus dell'avversario del primo livello (nell'allenamento di quello scelto)
            chosen[1] = crate::challenge_ui::rung(run.level).loadout.to_vec();
        } else if app.cpu {
            // tre bonus diversi a caso, dal seme della partita
            let mut rng = paddws_core::Rng::new(app.seed ^ 0x9E37_79B9);
            while chosen[1].len() < 3 {
                let b = Bonus::PICKABLE[rng.below(Bonus::PICKABLE.len() as u32) as usize];
                if !chosen[1].contains(&b) {
                    chosen[1].push(b);
                }
            }
        }
        Self {
            cpu: app.vs_cpu(),
            fixed: app.vs_cpu().then_some(1),
            duel: None,
            cursor: [0; 2],
            chosen,
            confirmed: [false; 2],
            ready: None,
            knobs_ready: false,
            remote: false,
        }
    }

    /// Partita online: questo giocatore sceglie i suoi bonus, l'altro sul suo schermo.
    pub fn online(app: &App) -> Self {
        let me = app.online.as_ref().and_then(|room| room.side()).unwrap_or(Side::Left);
        let mut pick = Self::opening_duel(app);
        pick.fixed = Some(me.opponent() as usize);
        pick.duel = Some(me);
        pick.remote = true;
        if let Some(room) = &app.online {
            room.send_bonuses(0, &[], false);
        }
        pick
    }

    /// CHALLENGE, nuovo sfidante sul lato `free`: sceglie solo lui, il campione tiene i suoi bonus.
    pub fn challenger(app: &App, free: Side) -> Self {
        let champion = free.opponent() as usize;
        let mut pick = Self::new(app);
        pick.cpu = false;
        pick.fixed = Some(champion);
        pick.duel = Some(free);
        pick.chosen = [Vec::new(), Vec::new()];
        pick.chosen[champion] = app.loadout[champion].to_vec();
        pick
    }

    /// CHALLENGE che comincia con la sfida (`PaddlePick::opening_duel`): scelgono tutti e due.
    pub fn opening_duel(app: &App) -> Self {
        let mut pick = Self::new(app);
        pick.cpu = false;
        pick.fixed = None;
        pick.duel = Some(Side::Right);
        pick.chosen = [Vec::new(), Vec::new()];
        pick
    }


    /// Gamepad come i tasti del lato (`input`): su e giù spostano il cursore, A prende o lascia il bonus, B torna al
    /// menu. Con un solo gamepad è di chi sceglie.
    pub fn pad_keys(&self, app: &App) -> PadKeys {
        let solo = self.fixed.map(|f| 1 - f);
        input::pad_keys(|slot, c| {
            let (up, down, toggle) = PICK_KEYS[app.pads.side_of(slot, solo)];
            match c {
                Control::Up => Some(up),
                Control::Down => Some(down),
                Control::A => Some(toggle),
                Control::B => Some(KeyCode::Escape),
                _ => None,
            }
        })
    }

    /// Nome sopra la colonna del lato `side`.
    fn name(&self, app: &App, side: usize) -> String {
        if let Some(name) = crate::online::player_name(app, side) {
            return name;
        }
        if self.cpu && self.fixed == Some(side) {
            "CPU".to_string()
        } else {
            format!("P{}", side + 1)
        }
    }

    /// y del centro della riga `i` e altezza delle righe (coordinate di disegno, allineate alla
    /// griglia 320x240 della schermata arcade PICK 3 BONUSES).
    fn row(app: &App, i: usize) -> (f32, f32) {
        let u = unit(app);
        let cy = paddle_ui::at(
            app,
            0.0,
            (PICK_ROW_Y0 + i as i32 * PICK_ROW_STEP) as f32 + PICK_ROW_H as f32 / 2.0,
        )
        .y;
        (cy, PICK_ROW_STEP as f32 * u)
    }

    /// Per la verifica automatica (`--screenshot-tour`): imposta cursori, bonus già scelti,
    /// eventuale stato `READY!` e modalità CPU.
    pub fn demo_state(&mut self, cursors: [usize; 2], chosen: [&[Bonus]; 2], ready: bool, cpu: bool) {
        self.cpu = cpu;
        self.fixed = cpu.then_some(1);
        self.remote = false;
        self.cursor = cursors;
        self.chosen = [chosen[0].to_vec(), chosen[1].to_vec()];
        self.confirmed = [chosen[0].len() == 3, chosen[1].len() == 3];
        self.ready = ready.then_some(READY_SECONDS + 0.5);
    }

    /// Per la verifica automatica: imposta lo stato di conferma del lato `side` (es. touch OK).
    pub fn set_confirmed(&mut self, side: usize, yes: bool) {
        self.confirmed[side] = yes;
    }

    /// Prende o lascia il bonus sotto il cursore del giocatore `side`.
    fn toggle(&mut self, app: &App, side: usize) {
        let b = Bonus::PICKABLE[self.cursor[side]];
        let chosen = &mut self.chosen[side];
        if let Some(i) = chosen.iter().position(|&c| c == b) {
            chosen.remove(i);
            app.play(Event::Wall);
        } else if chosen.len() < 3 {
            chosen.push(b);
            app.play(Event::Hit);
        }
    }

    fn loadouts(&self) -> [[Bonus; 3]; 2] {
        std::array::from_fn(|i| std::array::from_fn(|k| self.chosen[i][k]))
    }

    pub fn update(&mut self, app: &mut App, dt: f64) -> Option<Scene> {
        if input::pressed(KeyCode::Escape) {
            return Some(Scene::Menu(Menu::new(app)));
        }
        // scalata da solo, prima della prima partita: entra il giocatore 2, si torna alla scelta
        // della racchetta (per la sua; P1 tiene la sua), poi i bonus di tutti e due
        if self.duel.is_none()
            && crate::challenge_ui::ladder_at_start(app)
            && crate::challenge_ui::joins_before_match(app)
        {
            app.play(Event::Hit);
            let left = app.paddles[0].map_or(0, |k| k as usize);
            return Some(Scene::Paddles(paddle_ui::PaddlePick::joined(app, (left, true))));
        }
        if let Some(t) = &mut self.ready {
            *t -= dt;
            if *t <= 0.0 {
                // la racchetta è già scelta (`PaddlePick`, prima di qui)
                app.loadout = self.loadouts();
                // online: subito lo schermo VS, poi la partita
                if self.remote {
                    return Some(Scene::Intro(crate::challenge_ui::Intro::duel(app)));
                }
                if let Some(free) = self.duel {
                    // sfida in CHALLENGE: lo sfidante vede le mosse speciali se dal suo lato non
                    // le ha ancora viste nessuno in questa sessione
                    // (nella sfida che apre la scalata la vedono tutti e due insieme)
                    let i = free as usize;
                    let run = app.run.as_mut().expect("sfida senza CHALLENGE");
                    let seen = if self.fixed.is_none() {
                        std::mem::replace(&mut run.howto, [true; 2]) == [true; 2]
                    } else {
                        std::mem::replace(&mut run.howto[i], true)
                    };
                    if !seen {
                        return Some(Scene::HowTo(crate::moves_ui::HowTo::duel(app)));
                    }
                    // prima della sfida lo schermo VS con i due giocatori
                    return Some(Scene::Intro(crate::challenge_ui::Intro::duel(app)));
                }
                // poi la presentazione delle mosse speciali (in CHALLENGE solo qui, prima del
                // primo incontro)
                if let Some(run) = &mut app.run {
                    run.howto[run.side as usize] = true;
                }
                return Some(Scene::HowTo(crate::moves_ui::HowTo::new(app)));
            }
            return None;
        }
        let n = Bonus::PICKABLE.len();
        // online: che cosa sta scegliendo l'altro, e la scelta di questo giocatore prima dei comandi
        let remote = self.fixed.filter(|_| self.remote);
        if let (Some(peer), Some(room)) = (remote, &app.online) {
            self.cursor[peer] = room.peer.bonus_cursor;
            self.chosen[peer].clone_from(&room.peer.bonuses);
            self.confirmed[peer] = room.peer.bonuses_done;
        }
        let mine = remote.map(|peer| 1 - peer);
        let before = mine.map(|me| (self.cursor[me], self.chosen[me].clone(), self.confirmed[me]));
        let closed = mine.is_some_and(|me| self.confirmed[me]);
        for (set, &(up, down, toggle)) in PICK_KEYS.iter().enumerate() {
            // online valgono i tasti di tutti e due i giocatori, per il lato di chi sceglie
            let side = mine.unwrap_or(set);
            if self.fixed == Some(side) || closed {
                continue;
            }
            let chosen = &mut self.chosen[side];
            if chosen.len() == 3 && !input::pressed(toggle) {
                continue;
            }
            let cur = &mut self.cursor[side];
            if input::pressed(up) {
                *cur = (*cur + n - 1) % n;
            }
            if input::pressed(down) {
                *cur = (*cur + 1) % n;
            }
            if input::pressed(toggle) {
                self.toggle(app, side);
                self.confirmed[side] = self.chosen[side].len() == 3;
            }
        }
        // encoder: la rotazione sposta il cursore, il click (o USA) prende o lascia il bonus
        if let Some(enc) = &mut app.encoders
            && !std::mem::replace(&mut self.knobs_ready, true)
        {
            enc.configure(0, n as i32 - 1, 1, 0);
        }
        for e in app.knob_events.clone() {
            if self.fixed == Some(e.player) || closed {
                continue;
            }
            match e.action {
                Action::Rotate(v) => self.cursor[e.player] = (v.max(0) as usize).min(n - 1),
                Action::Click | Action::Activate => {
                    self.toggle(app, e.player);
                    self.confirmed[e.player] = self.chosen[e.player].len() == 3;
                }
                _ => {}
            }
        }
        // touch: un tocco su una riga della propria colonna prende o lascia quel bonus; con tre
        // bonus si conferma toccando OK in cima alla colonna (vale tutto lo spazio sopra le righe)
        let (first, row_h) = Self::row(app, 0);
        for p in touch::taps() {
            let side = mine.unwrap_or(usize::from(p.x >= app.renderer.world_w / 2.0));
            if self.fixed == Some(side) || closed {
                continue;
            }
            if p.y < first - row_h / 2.0 {
                if self.chosen[side].len() == 3 && !self.confirmed[side] {
                    self.confirmed[side] = true;
                    app.play(Event::Hit);
                }
            } else if let Some(i) = (0..n).find(|&i| {
                let (cy, row_h) = Self::row(app, i);
                (p.y - cy).abs() < row_h / 2.0
            }) {
                self.cursor[side] = i;
                self.toggle(app, side);
                self.confirmed[side] = false;
            }
        }
        // online: la scelta di questo giocatore, per lo schermo dell'altro
        if let (Some(me), Some(room)) = (mine, &app.online) {
            let now = (self.cursor[me], self.chosen[me].clone(), self.confirmed[me]);
            if before.as_ref() != Some(&now) {
                room.send_bonuses(now.0, &now.1, now.2);
            }
        }
        let done = (0..2).all(|i| (self.fixed == Some(i) && !self.remote) || self.confirmed[i]);
        if done {
            // chi non ha scelto (la CPU, il campione) ha le scelte predefinite
            for chosen in &mut self.chosen {
                for b in DEFAULT_PICK.iter().chain(Bonus::PICKABLE.iter()) {
                    if chosen.len() < 3 && !chosen.contains(b) {
                        chosen.push(*b);
                    }
                }
            }
            self.ready = Some(READY_SECONDS);
            app.play(Event::Boost);
        }
        None
    }

    pub fn draw(&self, app: &App) {
        use crate::arcade_ui as arc;

        let r = &app.renderer;
        let u = unit(app);
        let t1 = r.text_1x();
        let font = &app.assets.font_text;
        let now = get_time();
        let blink_slow = (now * 3.0) as i64 % 2 != 0;
        let checker_phase = (now * 3.75) as i64 % 2 != 0;

        r.fill(BLACK);
        // sfondo spaziale con stelle cadenti nel colore della racchetta di destra (se già scelta)
        let peak = app.paddles[1].map_or(crate::space::NEUTRAL, |k| app.assets.portraits.accent_rgb(k));
        crate::space::draw(app, peak);

        // titolo 1x giallo con le tre strisce gialle corte ai lati
        arc::title_stripes(app, "PICK 3 BONUSES", 16);

        // angolari rossi con puntino oro attorno alle due colonne
        arc::corners(app, 8, 38, 304, 134, 8, arc::CORNER_RED, Some(arc::GOLD));

        // mezzeria verticale tratteggiata grigia fra le due colonne
        let mut dy = 44;
        while dy < 168 {
            arc::rect(app, 159, dy, 2, 4, arc::SHADOW_DARK);
            dy += 8;
        }

        let cap_size = 13.0 * u;
        for (side, &col_x) in PICK_COL_X.iter().enumerate() {
            let chosen = &self.chosen[side];
            let locked_preset = self.fixed == Some(side) && !self.remote;
            let (p_col, p_border, p_dark, hl_bg, chk_a, head_bands, hl_bands) = if side == 0 {
                (
                    arc::GOLD,
                    arc::GOLD_DARK,
                    arc::PERFECT_BG,
                    arc::HL_BG,
                    arc::ORANGE,
                    arc::BANDS_TITLE,
                    arc::BANDS_HL,
                )
            } else {
                (
                    arc::BONUS_CYAN,
                    arc::CYAN_BORDER,
                    arc::TOTAL_BG,
                    arc::BONUS_CYAN_SH,
                    arc::TOTAL_BORDER,
                    arc::BANDS_P2_TITLE,
                    arc::BANDS_P2_HL,
                )
            };

            // intestazione colonna: nastro nel colore del giocatore con nome (e bandiera online) e n/3
            arc::ribbon(app, col_x, PICK_HEAD_Y, PICK_COL_W, PICK_HEAD_H, p_border, p_dark, p_col);
            let name = self.name(app, side);
            let name_y = PICK_HEAD_Y + 4;
            let flag = crate::online::player_flag(app, side).filter(|f| app.assets.flags.index(f).is_some());
            if let Some(code) = flag {
                let fy = paddle_ui::at(app, 0.0, (PICK_HEAD_Y + PICK_HEAD_H / 2) as f32).y;
                let fx = paddle_ui::at(app, (col_x + 8) as f32 + crate::flags::W / 2.0, 0.0).x;
                app.assets.flags.draw(&code, fx, fy, r.arcade_px());
                let nx = col_x + 8 + crate::flags::W as i32 + 3;
                arc::text_banded(app, &name, nx, name_y, 1, -1, Some(BLACK), head_bands);
            } else {
                arc::text_banded(app, &name, col_x + 9, name_y, 1, -1, Some(BLACK), head_bands);
            }

            if app.touch
                && chosen.len() == 3
                && !self.confirmed[side]
                && self.fixed != Some(side)
                && self.ready.is_none()
            {
                // touch: pulsante OK nell'intestazione per chiudere la scelta
                arc::rect(app, col_x + PICK_COL_W - 31, PICK_HEAD_Y + 2, 23, 11, p_col);
                arc::text_solid(app, "OK", col_x + PICK_COL_W - 20, PICK_HEAD_Y + 4, 1, 0, None, BLACK);
            } else {
                let cnt = format!("{}/3", chosen.len());
                let cnt_col = if chosen.len() == 3 { WHITE } else { p_col };
                arc::text_solid(app, &cnt, col_x + PICK_COL_W - 9, name_y, 1, 1, Some(BLACK), cnt_col);
            }

            // sei righe a strisce alterne: capsula bianca 13x13, nome e badge d'ordine [1]/[2]/[3]
            for (i, &b) in Bonus::PICKABLE.iter().enumerate() {
                let y = PICK_ROW_Y0 + i as i32 * PICK_ROW_STEP;
                let order = chosen.iter().position(|&c| c == b);
                let on = order.is_some();
                let here = self.cursor[side] == i && !locked_preset && chosen.len() < 3 && self.ready.is_none();

                if here {
                    arc::rect(app, col_x, y + 1, PICK_COL_W - 8, PICK_ROW_H - 2, hl_bg);
                    let (ca, cb) = if checker_phase { (chk_a, hl_bg) } else { (hl_bg, chk_a) };
                    arc::checker_rect(app, col_x + PICK_COL_W - 8, y + 1, 8, PICK_ROW_H - 2, ca, cb);
                    arc::rect(app, col_x, y, PICK_COL_W, 1, p_col);
                    arc::rect(app, col_x, y + PICK_ROW_H - 1, PICK_COL_W, 1, p_col);
                    arc::text_solid(app, ">", col_x + 4, y + 4, 1, -1, Some(BLACK), p_col);
                } else if i % 2 == 0 {
                    arc::rect(app, col_x, y, PICK_COL_W, PICK_ROW_H, arc::ZEBRA_BG);
                }

                // capsula 13x13 tutta bianca (piena con pittogramma nero se scelta o sotto cursore;
                // contorno e pittogramma attenuati altrimenti)
                let filled = on || here;
                let cap_col = if filled { WHITE } else { arc::GRAY_DIM };
                let cap_c = paddle_ui::at(app, (col_x + 15) as f32 + 6.5, (y + 1) as f32 + 6.5);
                draw_capsule(b, cap_c.x, cap_c.y, cap_size, u, filled, cap_col);

                if here {
                    arc::text_banded(app, b.name(), col_x + 32, y + 4, 1, -1, Some(BLACK), hl_bands);
                } else if on {
                    arc::text_solid(app, b.name(), col_x + 32, y + 4, 1, -1, None, WHITE);
                } else {
                    arc::text_solid(app, b.name(), col_x + 32, y + 4, 1, -1, None, arc::GRAY_DIM);
                }

                if let Some(ord) = order {
                    let bx = col_x + 117;
                    let by = y + 2;
                    arc::rect(app, bx, by, 13, 11, p_col);
                    arc::rect(app, bx + 1, by + 1, 11, 9, p_dark);
                    let num = (b'1' + ord as u8) as char;
                    let mut buf = [0u8; 4];
                    let s = num.encode_utf8(&mut buf);
                    arc::text_solid(app, s, bx + 3, by + 2, 1, -1, None, p_col);
                }
            }

            // vassoi PICKS sotto la colonna: tre slot 17x17 che si riempiono con le capsule bianche
            arc::text_solid(app, "PICKS", col_x + 5, PICK_SLOTS_Y + 5, 1, -1, None, arc::SILVER_MID);
            for k in 0..3usize {
                let sx = col_x + 56 + k as i32 * 24;
                if let Some(&b) = chosen.get(k) {
                    arc::rect(app, sx, PICK_SLOTS_Y, 17, 17, p_col);
                    arc::rect(app, sx + 1, PICK_SLOTS_Y + 1, 15, 15, p_dark);
                    let sc = paddle_ui::at(app, (sx + 2) as f32 + 6.5, (PICK_SLOTS_Y + 2) as f32 + 6.5);
                    draw_capsule(b, sc.x, sc.y, cap_size, u, true, WHITE);
                } else {
                    arc::rect(app, sx, PICK_SLOTS_Y, 17, 17, arc::DIM);
                    arc::rect(app, sx + 1, PICK_SLOTS_Y + 1, 15, 15, arc::ZEBRA_BG);
                    let num = (b'1' + k as u8) as char;
                    let mut buf = [0u8; 4];
                    let s = num.encode_utf8(&mut buf);
                    arc::text_solid(app, s, sx + 5, PICK_SLOTS_Y + 5, 1, -1, None, arc::SHADOW_DARK);
                }
            }
        }

        // fondo: quando entrambi hanno scelto, nastro dorato con READY! 2x e scintille; altrimenti
        // riquadro con una riga di descrizione per giocatore e i tasti in fondo
        if self.ready.is_some() {
            arc::gold_ribbon(app, 46, PICK_DESC_Y, 228, PICK_DESC_H);
            let (ca, cb) = if checker_phase {
                (arc::ORANGE, arc::HL_BG)
            } else {
                (arc::HL_BG, arc::ORANGE)
            };
            arc::checker_rect(app, 52, PICK_DESC_Y + 5, 12, PICK_DESC_H - 10, ca, cb);
            arc::checker_rect(app, 256, PICK_DESC_Y + 5, 12, PICK_DESC_H - 10, cb, ca);
            arc::sparkle(app, 20, PICK_DESC_Y + 8, blink_slow);
            arc::sparkle(app, 32, PICK_DESC_Y + 20, !blink_slow);
            arc::sparkle(app, 299, PICK_DESC_Y + 8, !blink_slow);
            arc::sparkle(app, 287, PICK_DESC_Y + 20, blink_slow);
            let ready_on = self.ready.is_some_and(|rem| ((READY_SECONDS - rem).max(0.0) * 6.0) as i64 % 2 == 0);
            if ready_on {
                arc::text_banded(
                    app,
                    "READY!",
                    160,
                    PICK_DESC_Y + 9,
                    2,
                    0,
                    Some(arc::SHADOW_GOLD),
                    arc::BANDS_FIRE_BIG,
                );
            }
        } else {
            arc::rect(app, PICK_DESC_X, PICK_DESC_Y, PICK_DESC_W, PICK_DESC_H, arc::GOLD_DARK);
            arc::rect(
                app,
                PICK_DESC_X + 1,
                PICK_DESC_Y + 1,
                PICK_DESC_W - 2,
                PICK_DESC_H - 2,
                arc::RIBBON_BG,
            );
            for side in 0..2usize {
                let ry = PICK_DESC_Y + 4 + side as i32 * 14;
                let (p_col, text_col) = if side == 0 {
                    (arc::GOLD, arc::CREAM)
                } else {
                    (arc::BONUS_CYAN, arc::TOTAL_CYAN)
                };
                let is_cpu = self.cpu && self.fixed == Some(side);
                let tag = if is_cpu {
                    "CPU"
                } else if side == 0 {
                    "P1"
                } else {
                    "P2"
                };
                let bw = if is_cpu { 28 } else { 20 };
                let tx = if is_cpu { 48 } else { 40 };
                arc::rect(app, 13, ry, bw, 11, p_col);
                arc::text_solid(app, tag, 16, ry + 2, 1, -1, None, BLACK);

                let locked_preset = self.fixed == Some(side) && !self.remote;
                let chosen = &self.chosen[side];
                let line_buf: String;
                let desc: &str = if locked_preset {
                    if chosen.len() == 3 {
                        line_buf = format!("LOCKED: {}, {}, {}", chosen[0].name(), chosen[1].name(), chosen[2].name());
                        &line_buf
                    } else {
                        ""
                    }
                } else if chosen.len() == 3 {
                    if app.touch && !self.confirmed[side] && self.fixed != Some(side) {
                        "TAP OK TO CONFIRM"
                    } else {
                        line_buf = format!("READY: {}, {}, {}", chosen[0].name(), chosen[1].name(), chosen[2].name());
                        &line_buf
                    }
                } else {
                    bonus_desc(Bonus::PICKABLE[self.cursor[side]])
                };
                arc::text_solid(app, desc, tx, ry + 2, 1, -1, None, text_col);
            }

            if !app.touch {
                let hy = paddle_ui::at(app, 0.0, (PICK_HINT_Y + 4) as f32).y;
                if self.fixed != Some(0) {
                    let hx = paddle_ui::at(app, (PICK_COL_X[0] + PICK_COL_W / 2) as f32, 0.0).x;
                    r.text_centered("W S + C", font, t1, hx, hy, 0.0, arc::SILVER_HI);
                }
                if self.fixed != Some(1) {
                    let hx = paddle_ui::at(app, (PICK_COL_X[1] + PICK_COL_W / 2) as f32, 0.0).x;
                    r.text_centered("UP DOWN + -", font, t1, hx, hy, 0.0, arc::SILVER_HI);
                }
            }
        }
    }
}

// --------------------------------------------------------------- partita

/// Scritta del colpo di una mossa speciale: mossa, livello e secondi dal colpo.
#[derive(Clone, Copy)]
struct SpecialLabel {
    special: Special,
    level: u8,
    t: f64,
}

/// Stato grafico di NEXT durante la partita.
pub struct NextFx {
    /// posizioni recenti della palla (coordinate del core) per le scie
    trail: VecDeque<(f32, f32)>,
    /// salto del TELEPORT in corso: y di partenza (l'avanzamento segue la palla)
    warp: [Option<f32>; 2],
    /// TELEPORT di questa palla già saltato (fino al colpo o al punto): il core segnala un salto
    /// ogni volta che rimette la racchetta sul punto d'arrivo da lontano, e con il mouse o lo
    /// spinner, che la riportano altrove a ogni tick, lo fa di continuo; si anima e si sente solo
    /// il primo
    jumped: [bool; 2],
    /// in questo tick è partito un salto del TELEPORT (il suo suono, `Play`)
    pub new_jump: bool,
    label: Option<(String, f64)>,
    /// spostamento dei trattini della mezzeria spazzati dalla COMETA, per trattino
    dash_kick: Vec<f32>,
    counts: [usize; 2],
    /// chi aveva il BULLET prima del tick (per riconoscere quello appena attivato)
    bullet_before: Option<Side>,
    pad_last: [f32; 2],
    /// secondi del lampo e settore del muro del GUARDIAN appena colpito
    barrier_flash: [(f64, usize); 2],
    /// secondi che restano dello scatto in avanti (booster accesi; RUSH anche le immagini)
    rush_ghost: [f64; 2],
    pad_home: [bool; 2],
    /// mosse speciali: scritta del colpo per giocatore, RISING STRIKE ancora da impennare prima
    /// del tick e quadrato del colpo o dell'impennata (x, y, secondi)
    special_label: [Option<SpecialLabel>; 2],
    rise_pending: bool,
    burst: Option<(f32, f32, f64)>,
    /// verso della palla al tick prima: la coda riparte a ogni colpo
    ball_left: bool,
    /// colpo di una mossa speciale per racchetta: mossa, livello e secondi dall'inizio
    kick: [Option<(Special, u8, f64)>; 2],
    /// OMEGA: tipi delle racchette prima del tick e secondi del lampo della trasformazione
    kinds_before: [Option<PaddleKind>; 2],
    morph_flash: [f64; 2],
    /// OMEGA: nome della forma nuova, lato di OMEGA e secondi che restano
    morph_name: Option<(PaddleKind, usize, f64)>,
    /// racchette dei personaggi (`paddle_ui::Anim`): colpi della cartuccera, muro del GUARDIAN e
    /// cooldown prima del tick; secondi dal gettone ARCADE, dallo sparo BLASTER, dal colpo potente
    /// di HAMMER e dal colpo che fa rientrare un corso del GUARDIAN (con l'altezza del colpo, 0 in
    /// cima e 1 in fondo); secondi dalla rottura di ogni corso
    ammo_before: [u8; 2],
    wall_before: [u8; 2],
    cooldown_before: [u32; 2],
    coin: [Option<f32>; 2],
    fire: [Option<f32>; 2],
    spark: [Option<(f32, f32)>; 2],
    recoil: [Option<(f32, f32)>; 2],
    wall_age: [[f32; GUARDIAN_SECTORS]; 2],
}

/// Scritta del bonus attivato, dall'accensione (`e` secondi): riga che si allarga, immagine che si
/// apre, ferma, che si richiude, riga che si stringe, puntino. Restituisce (apertura della fascia,
/// larghezza della riga), da 0 a 1.
/// Riga (in pixel arcade, su 240) del centro della scritta del bonus: 46 sotto i punteggi dritti; in
/// PADD 77 con i punteggi rivolti ai giocatori 68, sotto le cifre girate in alto (che arrivano alla
/// riga 51), come `LABEL_MID_ROT` di mister/rtl/next_render.v. In PADD resta 46 anche con i
/// punteggi girati.
fn label_mid(app: &App) -> f32 {
    if crate::theme::PADD77 && !app.cfg.game.scores_upright { 68.0 } else { 46.0 }
}

fn label_phase(e: f64) -> (f64, f64) {
    let close = LABEL_SECONDS - 2.0 * CRT_STEP - CRT_DOT;
    if e < CRT_STEP {
        (0.0, e / CRT_STEP)
    } else if e < 2.0 * CRT_STEP {
        ((e - CRT_STEP) / CRT_STEP, 1.0)
    } else if e < close {
        (1.0, 1.0)
    } else if e < close + CRT_STEP {
        (1.0 - (e - close) / CRT_STEP, 1.0)
    } else {
        (0.0, (1.0 - (e - close - CRT_STEP) / CRT_STEP).max(0.0))
    }
}

impl NextFx {
    /// PADD 77: le righe (da, a, in coordinate di disegno) della scritta del bonus attivato, dove la
    /// mezzeria non si disegna, così la scritta sta sopra (la fascia aperta, o la riga e il puntino
    /// alti 2 pixel arcade). In PADD la mezzeria passa fra le lettere, come sul MiSTer.
    pub fn label_hole(&self, app: &App) -> Option<(f32, f32)> {
        if !crate::theme::PADD77 {
            return None;
        }
        let (_, t) = self.label.as_ref()?;
        let (open, _) = label_phase(LABEL_SECONDS - t);
        let u = unit(app);
        // come in `draw_labels`: centro a `label_mid`, fascia alta fino a 20 pixel arcade
        let y = label_mid(app) * u;
        let band = if open > 0.0 { (20.0 * u * open as f32).max(2.0 * u) } else { 2.0 * u };
        Some((y - band / 2.0, y + band / 2.0))
    }

    pub fn new() -> Self {
        Self {
            trail: VecDeque::new(),
            warp: [None; 2],
            jumped: [false; 2],
            new_jump: false,
            label: None,
            dash_kick: Vec::new(),
            counts: [0; 2],
            bullet_before: None,
            pad_last: [0.0; 2],
            barrier_flash: [(0.0, 0); 2],
            rush_ghost: [0.0; 2],
            pad_home: [true; 2],
            special_label: [None; 2],
            rise_pending: false,
            burst: None,
            ball_left: false,
            kick: [None; 2],
            kinds_before: [None; 2],
            morph_flash: [0.0; 2],
            morph_name: None,
            ammo_before: [0; 2],
            wall_before: [0; 2],
            cooldown_before: [0; 2],
            coin: [None; 2],
            fire: [None; 2],
            spark: [None; 2],
            recoil: [None; 2],
            wall_age: [[paddle_ui::BREAK_SECONDS; GUARDIAN_SECTORS]; 2],
        }
    }

    /// Nome della forma `kind` di OMEGA (dal lato `side`), già acceso da `seconds` (per le
    /// schermate di verifica; in partita parte con il lampo della trasformazione).
    pub fn show_morph_name(&mut self, kind: PaddleKind, side: usize, seconds: f64) {
        self.morph_name = Some((kind, side, MORPH_NAME_SECONDS - seconds));
    }

    /// Lampo della trasformazione di OMEGA sulla racchetta `side`, già acceso da `seconds` (per le
    /// schermate di verifica; in partita parte quando il tipo cambia).
    pub fn show_morph(&mut self, side: usize, seconds: f64) {
        self.morph_flash[side] = MORPH_FLASH_SECONDS - seconds;
    }

    /// Effetti della racchetta del giocatore `side` già avanti di `seconds` (per le schermate di
    /// verifica; in partita partono dagli eventi): sparo del BLASTER, scintille di HAMMER, onda di TWIST, rientro
    /// del corso del GUARDIAN colpito a metà altezza, rottura dei settori già persi con il lampo
    /// sul muro del primo.
    pub fn show_paddle_fx(&mut self, game: &Match, side: usize, seconds: f32) {
        let Some(n) = &game.next else { return };
        let pl = &n.players[side];
        match pl.kind {
            Some(PaddleKind::Arcade) => self.coin[side] = Some(seconds),
            Some(PaddleKind::Blaster) => self.fire[side] = Some(seconds),
            Some(PaddleKind::Hammer | PaddleKind::Twist) => self.spark[side] = Some((seconds, 0.5)),
            Some(PaddleKind::Guardian) => {
                self.recoil[side] = Some((seconds, 0.5));
                for (i, age) in self.wall_age[side].iter_mut().enumerate() {
                    if pl.barrier & (1 << i) == 0 {
                        *age = seconds;
                    }
                }
                if let Some(hit) = (0..GUARDIAN_SECTORS).find(|&i| pl.barrier & (1 << i) == 0) {
                    self.barrier_flash[side] = (BARRIER_FLASH_SECONDS - f64::from(seconds), hit);
                }
            }
            _ => {}
        }
    }

    /// Scritta di un bonus in alto al centro, sotto i punteggi (come "P1 SMASH!"), come sul MiSTer.
    pub fn show_label(&mut self, text: &str) {
        self.show_label_at(text, 0.0);
    }

    /// Come `show_label`, già accesa da `seconds` (per le schermate di verifica).
    pub fn show_label_at(&mut self, text: &str, seconds: f64) {
        self.label = Some((text.to_string(), LABEL_SECONDS - seconds));
    }

    /// Scritta del colpo di una mossa speciale di livello `level` del giocatore `side`.
    pub fn show_special(&mut self, side: usize, special: Special, level: u8) {
        self.special_label[side] = Some(SpecialLabel { special, level, t: 0.0 });
    }

    /// Colpo di una mossa sulla racchetta del giocatore `side`, già avanti di `seconds` (per le
    /// schermate di verifica; in partita parte dall'evento del colpo).
    pub fn show_kick(&mut self, side: usize, special: Special, level: u8, seconds: f64) {
        self.kick[side] = Some((special, level, seconds));
    }

    /// Da chiamare prima di ogni tick: serve a capire chi ha attivato un bonus.
    pub fn before_tick(&mut self, game: &Match) {
        if let Some(n) = &game.next {
            self.counts = [n.players[0].count(), n.players[1].count()];
            self.rise_pending = n.rise_break.is_some();
            self.bullet_before = n.bullet;
            self.kinds_before = [n.players[0].kind, n.players[1].kind];
            self.ammo_before = n.players.each_ref().map(|pl| pl.ammo);
            self.wall_before = n.players.each_ref().map(|pl| pl.barrier);
            self.cooldown_before = n.players.each_ref().map(|pl| pl.cooldown);
        }
    }

    pub fn after_tick(&mut self, game: &Match, events: Events, scale: f32) {
        let Some(n) = &game.next else { return };
        // OMEGA: la racchetta che cambia tipo in questo tick lampeggia
        if let Some(side) = game.morph()
            && n.players[side as usize].kind != self.kinds_before[side as usize]
        {
            self.morph_flash[side as usize] = MORPH_FLASH_SECONDS;
            if let Some(kind) = n.players[side as usize].kind {
                self.morph_name = Some((kind, side as usize, MORPH_NAME_SECONDS));
            }
        }
        if events.has(Event::Activate) {
            for side in 0..2 {
                let pl = &n.players[side];
                if pl.count() < self.counts[side] {
                    // SLOW e BULLET non restano armati: il BULLET si riconosce da chi lo ha da questo tick
                    let bullet = n.bullet == Some(if side == 0 { Side::Left } else { Side::Right })
                        && self.bullet_before != n.bullet;
                    let name = if bullet {
                        Bonus::Bullet.name()
                    } else {
                        pl.armed.map_or("SLOW", Bonus::name)
                    };
                    self.label = Some((format!("P{} {name}!", side + 1), LABEL_SECONDS));
                }
            }
        }
        let b = &game.ball;
        // mossa speciale: con la mossa armata non si scrive niente (lampeggia la barra, `draw_hud`);
        // il nome compare al colpo
        if events.has(Event::SpecialHit)
            && let Some(special) = n.special_flight
        {
            let side = if b.vx > 0 { 0 } else { 1 };
            self.show_special(side, special, n.special_level);
            self.burst = Some((to_f32(b.x), to_f32(b.y), BURST_SECONDS));
            self.kick[side] = Some((special, n.special_level, 0.0));
        }
        // RISING STRIKE: un altro quadrato dove la palla s'impenna
        if self.rise_pending && n.rise_break.is_none() && n.special_flight == Some(Special::Rise) {
            self.burst = Some((to_f32(b.x), to_f32(b.y), BURST_SECONDS));
        }
        // il colpo di HAMMER (un piccolo boost a ogni tiro) non lascia la scia: resta per i bonus
        let boosted = b.boost != ONE && b.boost != game.params.hammer_mul;
        let effect = boosted
            || n.curve != 0
            || n.steer.is_some()
            || n.super_flight.is_some()
            || n.special_flight.is_some()
            || n.slow_timer > 0
            || n.bullet_on;
        // a ogni colpo (la palla cambia verso) la coda riparte: altrimenti resterebbe piegata sul
        // percorso d'arrivo, e nel colore del nuovo tiro
        if (b.vx < 0) != self.ball_left {
            self.ball_left = b.vx < 0;
            self.trail.clear();
        }
        if effect {
            self.trail.push_back((to_f32(b.x), to_f32(b.y)));
            if self.trail.len() > BULLET_GHOST_TICKS {
                self.trail.pop_front();
            }
        } else {
            // finito l'effetto la coda si svuota come prima del bullet time (al massimo 40 posizioni)
            self.trail.pop_front();
            while self.trail.len() > 40 {
                self.trail.pop_front();
            }
        }
        // racchette dei personaggi: sparo del BLASTER (la cartuccera perde un colpo), corsi del
        // GUARDIAN appena rotti, colpo della racchetta (la palla riparte dall'altra parte)
        let hit = events.has(Event::Hit) || events.has(Event::Boost) || events.has(Event::Super);
        let hitter = if b.vx > 0 { 0 } else { 1 };
        for (side, pl) in n.players.iter().enumerate() {
            // ARCADE: doppio clic USE a riserva vuota (Event::Collect + cooldown appena partito)
            if events.has(Event::Collect)
                && pl.kind == Some(PaddleKind::Arcade)
                && pl.count() == 0
                && self.counts[side] == 0
                && self.cooldown_before[side] == 0
                && pl.cooldown > 0
            {
                self.coin[side] = Some(0.0);
            }
            if pl.kind == Some(PaddleKind::Blaster) && pl.ammo < self.ammo_before[side] {
                self.fire[side] = Some(0.0);
            }
            for (i, age) in self.wall_age[side].iter_mut().enumerate() {
                if self.wall_before[side] & !pl.barrier & (1 << i) != 0 {
                    *age = 0.0;
                }
            }
            if hit && side == hitter {
                let pad = &game.paddles[side];
                let top = to_f32(pad.y) + to_f32(pad.height) / 2.0;
                let at = ((top - to_f32(b.y)) / to_f32(pad.height)).clamp(0.0, 1.0);
                match pl.kind {
                    // HAMMER (scintille + propulsore) e TWIST (onda): a ogni colpo, anche in dash
                    Some(PaddleKind::Hammer | PaddleKind::Twist) => self.spark[side] = Some((0.0, at)),
                    Some(PaddleKind::Guardian) => self.recoil[side] = Some((0.0, at)),
                    _ => {}
                }
            }
        }
        // GUARDIAN: la palla rimbalzata va ora verso l'avversario di chi aveva il muro, alla
        // stessa altezza del settore colpito
        if events.has(Event::Barrier) {
            self.barrier_flash[if b.vx > 0 { 0 } else { 1 }] =
                (BARRIER_FLASH_SECONDS, guardian_sector(&game.params, b.y));
        }
        // TELEPORT: salta la racchetta verso cui va la palla, dalla y del tick precedente; il
        // salto finisce quando la racchetta è uscita, al colpo o al punto
        let toward = if b.vx < 0 { 0 } else { 1 };
        self.new_jump = events.has(Event::Teleport) && !self.jumped[toward];
        if self.new_jump {
            self.warp[toward] = Some(self.pad_last[toward]);
            self.jumped[toward] = true;
        }
        for (side, warp) in self.warp.iter_mut().enumerate() {
            let over = side != toward || n.players[side].armed != Some(Bonus::Teleport);
            let out = warp_progress(field_share(game, side), pad_share(game, side)).1 >= 1.0;
            if over || out {
                *warp = None;
            }
            if over {
                self.jumped[side] = false;
            }
        }
        for (side, pad) in game.paddles.iter().enumerate() {
            self.pad_last[side] = to_f32(pad.y);
            if self.pad_home[side] && !pad.at_home() {
                self.rush_ghost[side] = RUSH_GHOST_SECONDS;
            }
            self.pad_home[side] = pad.at_home();
        }
        // la COMETA spazza i trattini della mezzeria vicini alla palla
        if n.super_flight == Some(SuperAnim::Comet) {
            let w = to_f32(game.params.width);
            let h = to_f32(game.params.height);
            let dash = 10.0 * scale;
            let count = (h / (dash * 2.0)).ceil() as usize;
            self.dash_kick.resize(count, 0.0);
            if (to_f32(b.x) - w / 2.0).abs() < 12.0 * scale {
                let sy = h - to_f32(b.y);
                let dir = if b.vx > 0 { 1.0 } else { -1.0 };
                for (i, k) in self.dash_kick.iter_mut().enumerate() {
                    let dy = i as f32 * dash * 2.0 + dash / 2.0 - sy;
                    if dy.abs() < 36.0 * scale && *k == 0.0 {
                        *k = dir * (30.0 - dy.abs() * 0.5) * scale;
                    }
                }
            }
        }
    }

    pub fn update(&mut self, dt: f64) {
        let flashes = self.barrier_flash.iter_mut().map(|(t, _)| t).chain(&mut self.rush_ghost);
        for t in flashes.chain(&mut self.morph_flash) {
            *t = (*t - dt).max(0.0);
        }
        let step = dt as f32;
        let advance = |t: &mut f32, limit: f32| {
            *t += step;
            *t < limit
        };
        for side in 0..2 {
            if let Some(t) = &mut self.coin[side]
                && !advance(t, paddle_ui::COIN_SECONDS)
            {
                self.coin[side] = None;
            }
            if let Some(t) = &mut self.fire[side]
                && !advance(t, paddle_ui::FIRE_SECONDS)
            {
                self.fire[side] = None;
            }
            if let Some((t, _)) = &mut self.spark[side]
                && !advance(t, paddle_ui::SPARK_SECONDS.max(paddle_ui::RING_SECONDS))
            {
                self.spark[side] = None;
            }
            if let Some((t, _)) = &mut self.recoil[side]
                && !advance(t, paddle_ui::RECOIL_SECONDS)
            {
                self.recoil[side] = None;
            }
            for age in &mut self.wall_age[side] {
                *age = (*age + step).min(paddle_ui::BREAK_SECONDS);
            }
        }
        if let Some((_, t)) = &mut self.label {
            *t -= dt;
            if *t <= 0.0 {
                self.label = None;
            }
        }
        if let Some((_, _, t)) = &mut self.morph_name {
            *t -= dt;
            if *t <= 0.0 {
                self.morph_name = None;
            }
        }
        for label in &mut self.special_label {
            if let Some(l) = label {
                l.t += dt;
                if l.t >= SPECIAL_HIT_SECONDS {
                    *label = None;
                }
            }
        }
        if let Some((_, _, t)) = &mut self.burst {
            *t -= dt;
            if *t <= 0.0 {
                self.burst = None;
            }
        }
        for kick in &mut self.kick {
            if let Some((_, _, t)) = kick {
                *t += dt;
                if *t >= KICK_SECONDS {
                    *kick = None;
                }
            }
        }
        let decay = (0.04f32).powf(dt as f32); // i trattini tornano al loro posto in circa un secondo
        for k in &mut self.dash_kick {
            *k *= decay;
            if k.abs() < 0.3 {
                *k = 0.0;
            }
        }
    }

    /// Spostamento orizzontale del trattino `i` della mezzeria.
    pub fn dash_offset(&self, i: usize) -> f32 {
        self.dash_kick.get(i).copied().unwrap_or(0.0)
    }

    /// Hit-stop del SUPER: (schermo invertito, scossa orizzontale).
    pub fn hit_stop(game: &Match, u: f32) -> (bool, f32) {
        match &game.next {
            Some(n) if n.freeze > 0 => {
                let invert = n.freeze * 3 > game.params.hitstop_ticks * 2;
                let shake = if (n.freeze / 8) % 2 == 0 { 2.0 * u } else { -2.0 * u };
                (invert, shake)
            }
            _ => (false, 0.0),
        }
    }

    /// Racchette, palla ed effetti di NEXT (al posto del disegno normale); la racchetta `skip`
    /// no (nel bullet time quella di chi l'ha attivato si disegna a parte, nitida: `draw_pad`).
    /// `build`: secondi dall'inizio del conto alla rovescia, mentre c'è (il GUARDIAN costruisce il muro).
    /// `ball`: false con YOU WIN e CPU WINS, dove la palla ferma al centro non va sotto la scritta.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_field(
        &self,
        app: &App,
        game: &Match,
        pos: &[(f32, f32); 3],
        shake: f32,
        skip: Option<usize>,
        build: Option<f32>,
        ball: bool,
        pads: bool,
    ) {
        let Some(n) = &game.next else { return };
        let r = &app.renderer;
        let u = unit(app);
        let white = App::color(app.cfg.colors.white);
        let gray = App::color(app.cfg.colors.lgray);
        let accent = App::color(app.cfg.colors.accent);
        // bullet time: il bianco diventa grigio tranne per la racchetta (e i colpi) di chi l'ha attivato
        let time = bullet_time(game);
        let owner = time.map(|b| b.side);
        let cold = |c: Color| slowed_color(c, owner.is_some(), white, gray);
        let tint = |side: usize, c: Color| if owner == Some(side) { c } else { cold(c) };

        // GUARDIAN: il muro non si vede in campo (è nei corsi della racchetta); dove la palla lo
        // colpisce, sulla sua linea, il blocco del settore lampeggia e poi si sbriciola in schegge
        // che cadono verso il fondo
        for (side, pl) in n.players.iter().enumerate() {
            let (flash, hit) = self.barrier_flash[side];
            if pl.kind != Some(PaddleKind::Guardian) || flash <= 0.0 {
                continue;
            }
            let p = &game.params;
            let bx = to_f32(p.guardian_barrier_x);
            let lx = if side == 0 { bx } else { to_f32(p.width) - bx } + shake;
            let back = if side == 0 { -1.0 } else { 1.0 };
            let top = if hit == 0 { to_f32(p.guardian_top) } else { to_f32(p.guardian_bounds[hit - 1]) };
            let bottom = p.guardian_bounds.get(hit).map_or(0.0, |&b| to_f32(b));
            // dall'alto dello schermo, in pixel arcade (la y del core cresce verso l'alto)
            let (s0, s1) = (r.screen_y(top) / u, r.screen_y(bottom) / u);
            let blue = app.assets.portraits.accent(PaddleKind::Guardian);
            let age = (BARRIER_FLASH_SECONDS - flash) as f32;
            let blink = BARRIER_BLINK_SECONDS as f32;
            if age < blink {
                let color = if (age * 16.0) as i64 % 2 == 1 { blue } else { Color::from_rgba(190, 214, 255, 255) };
                draw_rectangle(lx - 2.0 * u, (s0 + 3.0) * u, 4.0 * u, (s1 - s0 - 6.0) * u, tint(side, color));
                let mut y = s0 + 11.0;
                while y < s1 - 3.0 {
                    draw_rectangle(lx - 2.0 * u, y * u, 4.0 * u, u, BLACK);
                    y += 9.0;
                }
            } else {
                let k = (age - blink) / (BARRIER_FLASH_SECONDS as f32 - blink);
                let fade = 1.0 - 0.5 * k;
                let color = Color::new(blue.r * fade, blue.g * fade, blue.b * fade, 1.0);
                for j in 0..8 {
                    let jf = j as f32;
                    let y = s0 + 5.0 + jf * (s1 - s0 - 10.0) / 7.0;
                    let (dx, dy) = (k * (3.0 + (j % 3) as f32 * 3.0), k * k * 10.0);
                    let size = if j % 2 == 1 { 1.0 } else { 2.0 };
                    // le schegge vanno verso il fondo dietro il muro
                    let x = (lx / u + back * (1.0 + dx)).round() - if side == 0 { 0.0 } else { size };
                    draw_rectangle(x * u, (y + dy).round() * u, size * u, size * u, tint(side, color));
                }
            }
        }

        // BLASTER: colpi singoli (2 fasci laser verdi dai cannoni alari) oppure raggio laser
        // continuo quando più colpi ravvicinati partono tenendo premuto il fuoco
        let laser = app.assets.portraits.accent(PaddleKind::Blaster);
        let laser_core = Color::new(
            (laser.r + 0.55).min(1.0),
            (laser.g + 0.35).min(1.0),
            (laser.b + 0.55).min(1.0),
            1.0,
        );
        let beam_pulse = 0.5 + 0.5 * ((game.tick as f32 / paddws_core::TICK_HZ as f32) * 32.0).sin();
        let beam_span = 215.0 * (to_f32(game.params.scale));
        for (side, pl) in n.players.iter().enumerate() {
            let mut active: Vec<(f32, f32)> = pl
                .shots
                .iter()
                .flatten()
                .map(|s| (to_f32(s.x) + shake, to_f32(s.y)))
                .collect();
            if active.is_empty() {
                continue;
            }
            active.sort_by(|a, b| a.0.total_cmp(&b.0));
            let dir = if side == 0 { 1.0 } else { -1.0 };
            // distanza verticale tra il centro della racchetta e i due cannoni (gli agganci delle
            // armi dello sprite del BLASTER)
            let gun_dy = ships::gun_dy(to_f32(game.paddles[side].height)).max(2.0 * u);
            let draw_beam = |x0: f32, x1: f32, sy: f32| {
                let cx = (x0 + x1) * 0.5;
                let w = (x1 - x0).abs().max(9.0 * u);
                let halo = Color {
                    a: 0.24 + 0.16 * beam_pulse,
                    ..tint(side, laser)
                };
                for dy in [-gun_dy, gun_dy] {
                    r.rect_centered(cx, sy + dy, w, 3.0 * u, halo);
                    r.rect_centered(cx, sy + dy, w, 1.5 * u, tint(side, laser));
                    r.rect_centered(cx, sy + dy, w, 0.85 * u, tint(side, laser_core));
                }
            };
            // collega in un raggio continuo i colpi consecutivi ravvicinati (sparati tenendo premuto)
            let mut linked = vec![false; active.len()];
            for i in 0..active.len().saturating_sub(1) {
                let (x0, y0) = active[i];
                let (x1, y1) = active[i + 1];
                if (x1 - x0).abs() <= beam_span && (y1 - y0).abs() <= 12.0 * u {
                    draw_beam(x0, x1, (y0 + y1) * 0.5);
                    linked[i] = true;
                    linked[i + 1] = true;
                }
            }
            // se il raggio è attivo dalla navicella, collega la bocca dei cannoni al primo colpo
            if pl.kind == Some(PaddleKind::Blaster) && self.fire[side].is_some_and(|t| t < 0.25) {
                let pad = &game.paddles[side];
                let muzzle_x = to_f32(if side == 0 { pad.right() } else { pad.left() }) + shake + dir * ships::barrel() * u;
                let pad_y = to_f32(pad.y);
                let near = if side == 0 { 0 } else { active.len() - 1 };
                let (nx, ny) = active[near];
                if (nx - muzzle_x).abs() <= beam_span && (ny - pad_y).abs() <= 12.0 * u && (linked[near] || active.len() >= 2) {
                    draw_beam(muzzle_x, nx, (ny + pad_y) * 0.5);
                }
            }
            // colpi singoli isolati (e teste brillanti del raggio dai due cannoni)
            for &(sx, sy) in &active {
                for dy in [-gun_dy, gun_dy] {
                    r.rect_centered(sx, sy + dy, 9.0 * u, 1.5 * u, tint(side, laser));
                    r.rect_centered(sx + dir * 2.0 * u, sy + dy, 4.0 * u, 0.85 * u, tint(side, laser_core));
                }
            }
        }

        for (side, &at) in pos.iter().take(2).enumerate() {
            if pads && skip != Some(side) {
                self.draw_pad(app, game, at, shake, side, build);
            }
        }

        // STEER: segni sui bordi alto e basso dove finisce la guida (3/4 del campo)
        if let Some(side) = n.steer {
            let w = to_f32(game.params.width);
            let lx = if side == Side::Left { w - w / 4.0 } else { w / 4.0 };
            draw_rectangle(lx - u, 0.0, 2.0 * u, 6.0 * u, accent);
            draw_rectangle(lx - u, r.world_h - 6.0 * u, 2.0 * u, 6.0 * u, accent);
        }

        // capsule in volo: stanno nel campo (e tremano con lui; le riserve e le barre in alto no)
        let cap_size = to_f32(game.params.capsule_half) * 2.0;
        let cap_blink = (game.tick / 32).is_multiple_of(2);
        for c in n.capsules.iter().flatten() {
            let inverted = c.bonus == Bonus::Super && cap_blink;
            let base = if c.bonus.rare() { accent } else { white };
            let color = slowed_color(base, owner.is_some(), white, gray);
            draw_capsule(c.bonus, to_f32(c.x) + shake, r.screen_y(to_f32(c.y)), cap_size, u, inverted, color);
        }

        self.draw_trail(app, game, shake);
        if ball {
            self.draw_ball(app, game, pos[2], shake);
        }
        // colpo speciale: un quadrato che si allarga dal punto del colpo
        let d = to_f32(game.ball.radius) * 2.0;
        if let Some((cx, cy, t)) = self.burst {
            let k = 1.0 - (t / BURST_SECONDS) as f32;
            let side = d * (1.5 + 5.0 * k);
            let color = Color { a: 1.0 - k, ..accent };
            draw_rectangle_lines(cx + shake - side / 2.0, r.screen_y(cy) - side / 2.0, side, side, u, color);
        }
    }

    /// Scie della palla: lunga e piena per la COMETA; per gli altri effetti una coda larga quanto la
    /// palla che dal grigio sfuma fino a sparire (dalla più vecchia, così le nuove la coprono), e nel
    /// bullet time le immagini della palla lungo la scia.
    fn draw_trail(&self, app: &App, game: &Match, shake: f32) {
        let Some(n) = &game.next else { return };
        let r = &app.renderer;
        let u = unit(app);
        let gray = App::color(app.cfg.colors.lgray);
        let accent = App::color(app.cfg.colors.accent);
        let time = bullet_time(game);
        let owner = time.map(|b| b.side);
        let d = to_f32(game.ball.radius) * 2.0;
        let comet = n.super_flight == Some(SuperAnim::Comet);
        // la coda delle mosse speciali in volo sfuma dall'accento invece che dal grigio (la palla:
        // `draw_ball`)
        let tail = if n.special_flight.is_some() { accent } else { gray };
        // con GHOST la coda non si disegna: tradirebbe la palla quando è nascosta
        let len = if n.ghost.is_some() { 0 } else { self.trail.len() };
        // nel bullet time la coda è lunga il doppio, con le immagini della palla lungo la scia
        let trail_ticks = if owner.is_some() { TRAIL_TICKS * 2 } else { TRAIL_TICKS };
        let ghosts = if time.is_some_and(|b| b.k >= 1.0) {
            BULLET_GHOST_TICKS
        } else {
            BULLET_GHOST_TICKS / 2
        };
        for (i, &(tx, ty)) in self.trail.iter().take(len).enumerate() {
            let age = len - i;
            if owner.is_some() && age <= ghosts && age.is_multiple_of(BULLET_GHOST_STEP) {
                // immagine della palla: solo il contorno grigio, così non si confonde con la palla
                let (gx, gy) = (tx + shake - d / 2.0, r.screen_y(ty) - d / 2.0);
                draw_rectangle_lines(gx, gy, d, d, u, gray);
            }
        }
        for (i, &(tx, ty)) in self.trail.iter().take(len).enumerate() {
            let age = len - i;
            if comet && age < 30 {
                let size = d * 1.6 * (1.0 - age as f32 / 34.0);
                r.rect_centered(tx + shake, ty, size, size, if age < 8 { accent } else { gray });
            } else if !comet && age <= trail_ticks {
                // sfuma verso il trasparente, non verso il nero: sopra gli sfondi non lascia quadrati scuri
                let fade = 1.0 - age as f32 / (trail_ticks + 1) as f32;
                r.rect_centered(tx + shake, ty, d, d, Color { a: fade, ..tail });
            }
        }
    }

    /// La palla in (x, y) (coordinate del core, già interpolate), con le righe dello STRAIGHT SHOT e
    /// l'alone di SLOW (prima della battuta si materializza a righe; niente quando GHOST la nasconde).
    fn draw_ball(&self, app: &App, game: &Match, (x, y): (f32, f32), shake: f32) {
        let Some(n) = &game.next else { return };
        if n.ball_hidden(&game.params, game.tick) {
            return;
        }
        let r = &app.renderer;
        let u = unit(app);
        let white = App::color(app.cfg.colors.white);
        let gray = App::color(app.cfg.colors.lgray);
        let accent = App::color(app.cfg.colors.accent);
        let blink = (game.tick / 16).is_multiple_of(2);
        let ball = &game.ball;
        let d = to_f32(ball.radius) * 2.0;
        if let Some(level) = serve_scan_level(game) {
            let jitter = (game.tick / 32).is_multiple_of(2);
            draw_scan_ball(r, (x + shake, y), d, u, white, accent, level, jitter, true, ball.vx > 0);
            return;
        }
        let comet = n.super_flight == Some(SuperAnim::Comet);
        // la palla del SUPER e delle mosse speciali in volo (e la testa della cometa) ha il colore
        // di accento
        let special = n.special_flight;
        let ball_color = if n.super_flight.is_some() || special.is_some() {
            accent
        } else {
            white
        };
        let size = if comet { d * 1.6 } else { d };
        let (bx, by) = (x + shake, y);
        // con la scia dietro niente ombra portata: sopra la scia chiara sarebbe un bordo nero (la
        // profondità la dà già la scia)
        let shadow = comet || n.ghost.is_some() || self.trail.is_empty();
        match special {
            // STRAIGHT SHOT: righe di velocità orizzontali dietro la palla
            Some(Special::Straight) => {
                let back = if ball.vx > 0 { -1.0 } else { 1.0 };
                for (dy, len) in [(-d, 5.0 * d), (0.0, 9.0 * d), (d, 5.0 * d)] {
                    let lx = bx + back * (d + len / 2.0);
                    r.rect_centered(lx, by + dy, len, u, Color { a: 0.8, ..accent });
                }
                draw_relief_ball(r, (bx, by), size, u, ball_color, ball.vx > 0, shadow);
            }
            // RISING STRIKE: la palla girata di 45 gradi, un rombo
            Some(Special::Rise) => {
                draw_rectangle_ex(
                    bx,
                    r.screen_y(by),
                    size * 1.2,
                    size * 1.2,
                    DrawRectangleParams {
                        offset: vec2(0.5, 0.5),
                        rotation: std::f32::consts::FRAC_PI_4,
                        color: ball_color,
                    },
                );
            }
            None => draw_relief_ball(r, (bx, by), size, u, ball_color, ball.vx > 0, shadow),
        }
        if n.slow_timer > 0 && blink {
            draw_rectangle_lines(bx - d * 1.5, r.screen_y(by) - d * 1.5, d * 3.0, d * 3.0, u, gray);
        }
    }

    /// La racchetta del giocatore `side` in (x, y) (coordinate del core, x già interpolata), con i
    /// segni dei bonus, del tipo e del BULLET.
    pub fn draw_pad(&self, app: &App, game: &Match, (x, y): (f32, f32), shake: f32, side: usize, build: Option<f32>) {
        let Some(n) = &game.next else { return };
        let r = &app.renderer;
        let u = unit(app);
        let blink = (game.tick / 16).is_multiple_of(2);
        let bullet = bullet_look(game);
        let pad = &game.paddles[side];
        let white = App::color(app.cfg.colors.white);
        // il colore degli stati del corpo (bonus armato, bullet time, guida): il grigio, in PADD 77 il
        // magenta neon (`theme::paddle_state`)
        let gray = crate::theme::paddle_state(App::color(app.cfg.colors.lgray));
        let accent = App::color(app.cfg.colors.accent);
        // nel bullet time la racchetta avversaria diventa grigia
        let cold = bullet.is_some_and(|b| b.on && b.side != side);
        let (white, gray, accent) = (
            slowed_color(white, cold, white, gray),
            slowed_color(gray, cold, white, gray),
            slowed_color(accent, cold, white, gray),
        );
        let x = x + shake;
        let (pw, ph) = (to_f32(pad.width), to_f32(pad.height));
        // OMEGA: il corpo è quello di tutte, grigio nel bullet time dell'avversario; sono i segni a
        // prendere il viola di OMEGA, bianchi nel lampo della trasformazione e grigi nel bullet time
        let morphing = game.morph().is_some_and(|s| s as usize == side);
        let skin = if morphing && cold { gray } else { white };
        let omega_mark = morphing.then(|| {
            if self.morph_flash[side] > 0.0 {
                white
            } else if cold {
                gray
            } else {
                omega_color(app)
            }
        });
        let pl = &n.players[side];
        // colpita dal laser del BLASTER (rallentata): il corpo bianco del verde dei suoi laser a tratti, come il C64,
        // con il ritmo del lampeggio del bonus armato; i segni restano nel colore del personaggio, e un
        // corpo grigio (bullet time dell'avversario) o giallo resta com'è
        let zapped = (pl.laser_slow > 0 && blink && !cold).then(|| app.assets.portraits.accent(PaddleKind::Blaster));
        let make_look = |kind: Option<PaddleKind>, color: Color| {
            let body = match zapped {
                Some(z) if color == white => z,
                _ => color,
            };
            let mut look = paddle_ui::look(app, kind, body);
            if let Some(m) = omega_mark {
                look.mark = m;
            }
            look
        };
        let front = if side == 0 { 1.0 } else { -1.0 };
        // TELEPORT armato con la palla in arrivo oltre la metà campo: il core tiene la racchetta sul
        // punto d'arrivo rimettendocela a ogni tick, ma il movimento che intanto riceve resta nella
        // sua velocità (`motion`). Ferma, non deve sembrare in moto: niente inclinazione del TWIST
        // né propulsori.
        let held = pl.armed == Some(Bonus::Teleport) && {
            let (b, half) = (&game.ball, game.params.width / 2);
            if side == 0 { b.vx < 0 && b.x < half } else { b.vx > 0 && b.x > half }
        };
        let motion = if held { 0 } else { pad.motion };
        // la racchetta con il segno del suo tipo e lo stato delle sue animazioni (l'orologio è
        // quello della partita: si ferma con la pausa)
        let hz = paddws_core::TICK_HZ as f32;
        let anim = Anim {
            t: game.tick as f32 / hz,
            vy: -to_f32(motion) * hz / 60.0 / u,
            coin: self.coin[side],
            ammo: pl.ammo,
            reload: (pl.reload > 0)
                .then(|| 1.0 - pl.reload as f32 / game.params.blaster_reload_ticks.max(1) as f32),
            fire: self.fire[side],
            spark: self.spark[side],
            wall: std::array::from_fn(|i| (pl.barrier & (1 << i) == 0).then_some(self.wall_age[side][i])),
            build,
            recoil: self.recoil[side].map(|(_, at)| at),
            dashing: self.rush_ghost[side] > 0.0,
            clock: get_time() as f32,
        };
        if let Some(from) = self.warp[side] {
            let progress = warp_progress(field_share(game, side), pad_share(game, side));
            let look = make_look(pl.kind, skin);
            // tremolio delle righe in luce a 7,5 al secondo, come sul MiSTer
            let jitter = (game.tick / 32).is_multiple_of(2);
            draw_warp((from, y), progress, jitter, |cy, scan| {
                let shape = Shape {
                    kind: pl.kind,
                    x,
                    y: cy,
                    w: pw,
                    h: ph,
                    front,
                    tilt: 0.0,
                    dash: None,
                    preview: false,
                    scan: Some(scan),
                    anim,
                };
                paddle_ui::draw_paddle(r, &shape, u, look);
            });
            return;
        }
        // RUSH, il pilota agitato: ogni tanto un tic in avanti (`rush_twitch`), di un pixel arcade
        // intero (lo sprite resta sulla sua griglia e si legge)
        let x = if pl.kind == Some(PaddleKind::Rush) {
            x + front * u * rush_twitch(game.tick, side)
        } else {
            x
        };
        // colpo di una mossa: la racchetta rincula verso il fondo e torna (di più con la MAX)
        let back = if side == 0 { -1.0 } else { 1.0 };
        let kick = self.kick[side].map(|(special, level, t)| (special, level >= MAX_SPECIAL_LEVEL, t));
        let x = match kick {
            Some((_, max, t)) => {
                let k = (t / KICK_SECONDS) as f32;
                x + back * if max { 5.0 } else { 3.0 } * u * (1.0 - k) * (1.0 - k)
            }
            None => x,
        };
        let steering = n.steer.is_some_and(|s| s as usize == side);
        // scatto dalla posizione di casa: booster accesi e, per RUSH, immagini che sfumano
        let dash = (self.rush_ghost[side] > 0.0)
            .then(|| (to_f32(pad.home_x) + shake, (self.rush_ghost[side] / RUSH_GHOST_SECONDS) as f32));
        let tilt = if pl.kind == Some(PaddleKind::Twist) && !held {
            paddle_ui::twist_tilt(pad)
        } else {
            0.0
        };
        let body_rot = |color: Color, rot: f32| {
            let shape = Shape {
                kind: pl.kind,
                x,
                y,
                w: pw,
                h: ph,
                front,
                tilt: rot,
                dash,
                preview: false,
                scan: None,
                anim,
            };
            let look = make_look(pl.kind, color);
            paddle_ui::draw_paddle(r, &shape, u, look);
        };
        let body = |color: Color| body_rot(color, tilt);
        // colpo di una mossa: lampo della racchetta (giallo; con la MAX giallo e bianco a scatti)
        let mut flash = None;
        if let Some((special, max, t)) = kick {
            draw_kick(r, special, max, (t / KICK_SECONDS) as f32, (x, y), (pw, ph), back, u, accent);
            if t < KICK_FLASH_SECONDS * if max { 2.0 } else { 1.0 } {
                flash = Some(if max && (t * 30.0) as u32 % 2 == 1 { white } else { accent });
            }
        }
        // accanto alla racchetta non si disegna niente: il bonus armato lampeggia nel suo posto
        // della riserva e la mossa armata nella barra (`draw_hud`)
        match pl.armed {
            // STEER: racchetta ferma e grigia finché si guida la palla (i segni sui bordi dove
            // finisce la guida sono in `draw_field`)
            _ if steering => body(gray),
            Some(Bonus::Super) if pl.super_anim == SuperAnim::Spin => {
                // la racchetta vera (astronave del personaggio) ruota su se stessa attorno al centro
                let angle = game.tick as f32 * 0.09;
                draw_spin_lines((x, r.screen_y(y)), ph, angle, u, (white, gray));
                body_rot(skin, -angle * front);
            }
            // bonus armato: la racchetta lampeggia in grigio, in fase con il bonus nella riserva
            Some(_) => body(if blink { gray } else { skin }),
            // mossa armata: al livello 2 la racchetta nel colore di accento
            _ if pl.straight > 0 || pl.rise > 0 => {
                body(if pl.straight.max(pl.rise) >= MAX_SPECIAL_LEVEL { accent } else { skin })
            }
            _ => body(flash.unwrap_or(skin)),
        }
    }

    /// OMEGA: il nome della forma nuova (`morph_name`), centrato nella metà del campo di OMEGA in
    /// alto; dritto con i punteggi dritti, altrimenti girato verso il giocatore come il suo
    /// punteggio.
    fn draw_morph_name(&self, app: &App) {
        let Some((kind, side, left)) = self.morph_name else { return };
        if left < MORPH_NAME_BLINK && ((left * 30.0) as i64) % 2 == 0 {
            return;
        }
        let r = &app.renderer;
        let (w, h) = (r.world_w, r.world_h);
        let x = if side == 0 { w / 4.0 } else { w * 3.0 / 4.0 };
        // il giocatore sta dall'altra parte: a sinistra legge girato di 90 gradi in senso orario
        let rotation = if app.cfg.game.scores_upright {
            0.0
        } else if side == 1 {
            std::f32::consts::FRAC_PI_2
        } else {
            -std::f32::consts::FRAC_PI_2
        };
        let paint = crate::titles::paint(&app.cfg.colors);
        let art = app.assets.titles.name(kind);
        r.art_centered(art, 1.0, x, h * MORPH_NAME_Y, rotation, crate::render::ArtPart::Whole, &paint);
    }

    /// Riserve in alto e barre delle mosse speciali (fisse a schermo, non tremano con il campo;
    /// le capsule in volo stanno in `draw_field`, le scritte in `draw_labels`).
    pub fn draw_hud(&self, app: &App, game: &Match) {
        let Some(n) = &game.next else { return };
        let r = &app.renderer;
        let w = r.world_w;
        let u = unit(app);
        let white = App::color(app.cfg.colors.white);
        let gray = App::color(app.cfg.colors.lgray);
        let accent = App::color(app.cfg.colors.accent);
        let size = to_f32(game.params.capsule_half) * 2.0;
        // le capsule rare (SUPER e BULLET) hanno il colore di accento
        let capsule_color = |b: Bonus| if b.rare() { accent } else { white };
        // lampeggio del bonus e della mossa armati, con il ritmo e nella fase della racchetta grigia
        // (`draw_pad`): spento quando la racchetta è grigia
        let lit = !(game.tick / 16).is_multiple_of(2);
        // bonus armato nella fase spenta: grigio scuro (#3F3F3F con i colori di default, il DIM del
        // MiSTer)
        let dim = Color::new(gray.r * 0.35, gray.g * 0.35, gray.b * 0.35, 1.0);
        let empty = |cx: f32, cy: f32| {
            draw_rectangle_lines(cx - size / 2.0, cy - size / 2.0, size, size, u, Color { a: 0.5, ..gray })
        };

        // riserve posto per posto (`shown_reserve`): il bonus armato nel posto che aveva, che
        // lampeggia, gli altri nell'ordine; il segno della selezione sul posto del bonus selezionato
        for (side, pl) in n.players.iter().enumerate() {
            for (i, slot) in pl.shown_reserve().into_iter().enumerate() {
                let (cx, cy) = reserve_slot(w, u, size, side, i);
                match slot {
                    ReserveSlot::Held(b, j) => {
                        let selected = j == pl.selected;
                        draw_capsule(b, cx, cy, size, u, selected, capsule_color(b));
                        if selected {
                            draw_triangle(
                                vec2(cx - 3.0 * u, cy + size / 2.0 + 2.0 * u),
                                vec2(cx + 3.0 * u, cy + size / 2.0 + 2.0 * u),
                                vec2(cx, cy + size / 2.0 + 5.0 * u),
                                accent,
                            );
                        }
                    }
                    ReserveSlot::Armed(b) => {
                        draw_capsule(b, cx, cy, size, u, false, if lit { capsule_color(b) } else { dim })
                    }
                    ReserveSlot::Empty => empty(cx, cy),
                }
            }
        }

        // mosse speciali: barra sotto la riserva, come sul MiSTer (pixel arcade = `u`): dal bordo
        // esterno del primo posto (6), un pixel per unità della barra più la cornice (66 con i
        // valori di default), cornice dalla riga 22 alla 26; le tacche del costo, larghe 2, sporgono
        // di 2 righe sopra e sotto (righe 20-28), sotto la freccetta della selezione (righe 18-20).
        // Con la mossa armata la barra resta al suo livello (si paga al colpo) e lampeggia,
        // alternando il colore della mossa (bianca per STRAIGHT SHOT, gialla per RISING STRIKE) e
        // il grigio scuro della fase spenta con il ritmo del bonus armato
        if n.super_moves {
            let p = &game.params;
            let flash = (game.tick / 16).is_multiple_of(2);
            let (bw, bh, by) = ((p.super_meter_max as f32 + 2.0) * u, 5.0 * u, 22.0 * u);
            for (side, pl) in n.players.iter().enumerate() {
                let x = if side == 0 { 6.0 * u } else { w - 6.0 * u - bw };
                let ready = pl.special_ready(p) && !game.serving();
                let armed = (!pl.special_idle()).then_some(if !lit {
                    dim
                } else if pl.straight > 0 {
                    white
                } else {
                    accent
                });
                draw_meter(
                    (x, by, bw, bh),
                    u,
                    pl.meter as f32,
                    p.super_meter_max as f32,
                    p.super_cost as f32,
                    side == 1,
                    (ready, ready && flash, armed),
                    (2.0 * u, 2.0 * u),
                    (white, gray, accent),
                );
            }
        }
    }

    /// Scritte della mossa speciale e del bonus attivato: sopra tutto, nitide anche nel bullet time,
    /// tranne le racchette e la palla in `pos` (coordinate del core) e la scia della palla, che si
    /// ridisegnano sopra quelle che toccano: le scritte passano sotto.
    pub fn draw_labels(&self, app: &App, game: &Match, pos: &[(f32, f32); 3], shake: f32) {
        self.draw_morph_name(app);
        let ball = pos[2];
        let r = &app.renderer;
        let (w, h) = (r.world_w, r.world_h);
        let s = app.scale();
        let white = App::color(app.cfg.colors.white);
        let accent = App::color(app.cfg.colors.accent);
        let u = unit(app);
        // riquadri delle scritte disegnate in questo frame
        let mut boxes: [Option<Rect>; 3] = [None; 3];
        if game.next.as_ref().is_some_and(|n| n.super_moves) {
            let p = &game.params;
            let font = &app.assets.font_text;
            // sotto le riserve e la barra delle mosse (le sue tacche arrivano alla riga 28): la scritta
            // comincia 3 pixel arcade più in basso; con i punteggi dritti (che stanno proprio lì, a 42
            // righe su 480) sotto di loro, così il titolo non li copre
            let y = if app.cfg.game.scores_upright {
                42.0 * h / 480.0 + 50.0 * s
            } else if crate::theme::PADD77 {
                // PADD 77, punteggi rivolti ai giocatori: nella riga della scritta del bonus, sotto le
                // cifre girate in alto (a destra il titolo arriverebbe sopra il punteggio)
                label_mid(app) * u
            } else {
                to_f32(p.capsule_margin_top) + 12.0 * u
            };
            let size = r.text_1x();
            for (side, label) in self.special_label.iter().enumerate() {
                let Some(l) = *label else { continue };
                let cx = if side == 0 { w / 4.0 } else { 3.0 * w / 4.0 };
                let title = special_title(l.special, l.level);
                let th = r.text_height(&title, font, size);
                // lettere (dall'inchiostro)
                let letters: Vec<(f32, f32)> = r.ink_boxes(&title, font, size).into_iter().flatten().collect();
                // trattini sotto le lettere: due righe con la MAX
                let dash_y = y + th / 2.0 + 3.0 * u;
                let dash = |(x0, x1): (f32, f32), color: Color| {
                    for row in 0..l.level.clamp(1, 2) {
                        draw_rectangle(cx + x0, dash_y + row as f32 * 4.0 * u, x1 - x0, 2.0 * u, color);
                    }
                };
                // colpo: si accende, nell'ultima parte lampeggia
                if l.t >= SPECIAL_BLINK && (l.t * 7.5) as i64 % 2 == 1 {
                    continue;
                }
                let color = if l.t < SPECIAL_WHITE { white } else { accent };
                if l.t < SPECIAL_DASH_LIT {
                    for &letter in &letters {
                        dash(letter, color);
                    }
                }
                if l.t < SPECIAL_BLOCK {
                    for &(x0, x1) in &letters {
                        draw_rectangle(cx + x0, y - th / 2.0, x1 - x0, th, white);
                    }
                } else {
                    r.text_centered(&title, font, size, cx, y, 0.0, color);
                }
                let tw = r.text_width(&title, font, size);
                boxes[side] = Some(Rect::new(cx - tw / 2.0, y - size / 2.0, tw, size));
            }
        }

        if let Some((text, t)) = &self.label {
            let (open, line) = label_phase(LABEL_SECONDS - t);
            let font = &app.assets.font_text;
            // in alto sotto i punteggi, nella stessa posizione del MiSTer (`label_mid`, riquadro alto
            // 20 pixel arcade e largo quanto la scritta con 4 pixel di margine per lato)
            let y = label_mid(app) * u;
            let bw = r.text_width(text, font, r.text_1x()) + 8.0 * u;
            let bh = 20.0 * u;
            let back = Rect::new(w / 2.0 - bw / 2.0, y - bh / 2.0, bw, bh);
            if open > 0.0 {
                // la scritta solo dentro la fascia aperta, senza riquadro (si vede lo sfondo); durante
                // l'apertura e la chiusura i bordi della fascia sono bianchi
                let band = (back.h * open as f32).max(2.0 * u);
                let top = y - band / 2.0;
                r.text_centered_band(text, font, r.text_1x(), (w / 2.0, y), (top, top + band), accent);
                if open < 1.0 {
                    draw_rectangle(back.x, top, back.w, u, white);
                    draw_rectangle(back.x, top + band - u, back.w, u, white);
                }
                boxes[2] = Some(back);
            } else if line > 0.0 {
                let lw = (back.w * line as f32).max(2.0 * u);
                draw_rectangle(w / 2.0 - lw / 2.0, y - u, lw, 2.0 * u, white);
            } else {
                draw_rectangle(w / 2.0 - u, y - u, 2.0 * u, 2.0 * u, white);
            }
        }

        // palla e scia stanno sopra alle scritte: si ridisegnano solo quando ne toccano una, così
        // nel bullet time restano sfocate con il resto del campo finché non ci passano sopra
        let d = to_f32(game.ball.radius) * 3.0; // anche il rombo del RISING e la testa della cometa
        let near = |(x, y): (f32, f32)| {
            let at = Rect::new(x + shake - d / 2.0, r.screen_y(y) - d / 2.0, d, d);
            boxes.iter().flatten().any(|b| b.overlaps(&at))
        };
        // le racchette (con un po' di margine per i segni dei tipi) che toccano una scritta
        for (side, (&(x, y), pad)) in pos.iter().zip(&game.paddles).enumerate() {
            let (pw, ph) = (to_f32(pad.width) * 3.0, to_f32(pad.height));
            let at = Rect::new(x + shake - pw / 2.0, r.screen_y(y) - ph / 2.0, pw, ph);
            if boxes.iter().flatten().any(|b| b.overlaps(&at)) {
                self.draw_pad(app, game, (x, y), shake, side, None);
            }
        }
        if near(ball) || self.trail.iter().any(|&p| near(p)) {
            self.draw_trail(app, game, shake);
            self.draw_ball(app, game, ball, shake);
        }
    }
}

#[cfg(test)]
mod omega_tests {
    use super::*;
    use paddws_core::challenge::OMEGA;

    /// RUSH: tic di un pixel intero, irregolari, fra 45 e 100 al minuto, mai più di due in un
    /// quarto di secondo; i due lati non scattano insieme.
    #[test]
    fn rush_twitches_now_and_then_by_a_whole_pixel() {
        for side in 0..2 {
            let mut tics = 0;
            let mut was = 0.0;
            for tick in 0..240 * 60 {
                let x = rush_twitch(tick, side);
                assert!(x == 0.0 || x == 1.0);
                if x > was {
                    tics += 1;
                }
                was = x;
            }
            assert!((45..=100).contains(&tics), "lato {side}: {tics} tic al minuto");
        }
        let same = (0..240 * 60).filter(|&t| rush_twitch(t, 0) != rush_twitch(t, 1)).count();
        assert!(same > 1000);
    }

    /// Il nome della forma nuova compare solo quando la racchetta di OMEGA cambia tipo, non
    /// all'inizio della partita, e sparisce dopo `MORPH_NAME_SECONDS`.
    #[test]
    fn the_new_form_is_named_only_at_a_transformation() {
        let params = paddws_core::Params::new(&paddws_core::Tuning::default());
        let mut m = Match::new_next_paddles(params, [OMEGA.loadout; 2], [None, Some(OMEGA.kind)], 3);
        m.set_morph(Side::Right);
        let mut fx = NextFx::new();
        fx.before_tick(&m);
        m.step(&paddws_core::Input::default());
        fx.after_tick(&m, Events::default(), 1.0);
        assert!(fx.morph_name.is_none() && fx.morph_flash[1] <= 0.0);
        // la racchetta era un'altra prima del tick: trasformazione
        fx.kinds_before[1] = Some(PaddleKind::Titan);
        fx.after_tick(&m, Events::default(), 1.0);
        assert_eq!(fx.morph_name, Some((OMEGA.kind, 1, MORPH_NAME_SECONDS)));
        assert_eq!(fx.morph_flash[1], MORPH_FLASH_SECONDS);
        fx.update(MORPH_NAME_SECONDS - 0.01);
        assert!(fx.morph_name.is_some());
        fx.update(0.02);
        assert!(fx.morph_name.is_none());
    }

    /// TELEPORT: dei salti che il core segnala mentre tiene la racchetta (con il mouse a ogni tick)
    /// si sente e si anima solo il primo; dopo il colpo il TELEPORT successivo di nuovo.
    #[test]
    fn only_the_first_teleport_jump_of_a_ball_sounds() {
        let params = paddws_core::Params::new(&paddws_core::Tuning::default());
        let loadout = [Bonus::Smash, Bonus::Teleport, Bonus::Slow];
        let mut m = Match::new_next_paddles(params, [loadout; 2], [None, None], 5);
        m.ball.vx = -m.ball.vx.abs();
        m.next.as_mut().unwrap().players[0].armed = Some(Bonus::Teleport);
        let mut jump = Events::default();
        jump.add(Event::Teleport);
        let mut fx = NextFx::new();
        fx.after_tick(&m, jump, 1.0);
        assert!(fx.new_jump);
        for _ in 0..5 {
            fx.after_tick(&m, jump, 1.0);
            assert!(!fx.new_jump);
        }
        // colpo: il bonus è usato, la palla torna indietro; poi un altro TELEPORT
        m.next.as_mut().unwrap().players[0].armed = None;
        fx.after_tick(&m, Events::default(), 1.0);
        m.next.as_mut().unwrap().players[0].armed = Some(Bonus::Teleport);
        fx.after_tick(&m, jump, 1.0);
        assert!(fx.new_jump);
    }

    /// ARCADE: il doppio clic su USE a riserva vuota avvia l'animazione del gettone (0,5 s).
    #[test]
    fn arcade_double_click_triggers_coin_animation() {
        let params = paddws_core::Params::new(&paddws_core::Tuning::default());
        let loadout = [Bonus::Smash, Bonus::Teleport, Bonus::Slow];
        let mut m = Match::new_next_paddles(params, [loadout; 2], [Some(PaddleKind::Arcade), None], 7);
        m.serve_timer = 0;
        let mut fx = NextFx::new();
        let mut press = paddws_core::Input::default();
        press.players[0].activate = true;
        // primo clic: apre la finestra, nessun gettone
        fx.before_tick(&m);
        let ev1 = m.step(&press);
        fx.after_tick(&m, ev1, 1.0);
        assert!(fx.coin[0].is_none());
        // secondo clic: chiama il bonus e fa partire l'animazione del gettone
        fx.before_tick(&m);
        let ev2 = m.step(&press);
        fx.after_tick(&m, ev2, 1.0);
        assert_eq!(fx.coin[0], Some(0.0));
        fx.update(f64::from(paddle_ui::COIN_SECONDS) - 0.01);
        assert!(fx.coin[0].is_some());
        fx.update(0.02);
        assert!(fx.coin[0].is_none());
    }

    /// TELEPORT: il salto termina sempre prima che la palla arrivi alla racchetta, anche in dash
    /// normale (0,25) e in dash lungo del RUSH (0,344).
    #[test]
    fn teleport_warp_finishes_before_ball_reaches_dashed_paddle() {
        for pad in [20.0 / 320.0, 80.0 / 320.0, 110.0 / 320.0] {
            // appena passata la metà campo: inizia l'affondo, non ancora uscita
            let (s0, o0) = warp_progress(0.49, pad);
            assert!(s0 > 0.0 && o0 == 0.0);
            // ben prima che la palla arrivi alla racchetta: salto già completato
            let margin = (0.5 - pad) * 0.25;
            let (s1, o1) = warp_progress(pad + margin, pad);
            assert_eq!((s1, o1), (1.0, 1.0), "pad={pad}");
        }
    }
}
