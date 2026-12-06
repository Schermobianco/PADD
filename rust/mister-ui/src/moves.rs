//! Mosse tipiche delle racchette nella scelta (`pick.rs`) e nello schermo VS (`intro.rs`).
//!
//! Una sola funzione ([`draw`]) condivisa fra scelta e VS, allineata al pixel arcade (320x240) e al
//! frame (60 Hz) con `draw_showcase_paddle` di `rust/game/src/paddle_ui.rs`. Usa solo le immagini
//! già presenti (`assets::pads`, `IMG_CAP_FRAME`, `IMG_ICON`) e rettangoli solidi Neo Geo su `Dl`:
//! nessuna modifica all'RTL né nuovi asset in ROM grafica.

use crate::assets::{IMG_CAP_FRAME, IMG_ICON, pads};
use crate::cast::{pad_image_ex, paddle_boost};
use crate::dl::Dl;
use crate::pal::{BLACK, PADS, PADS_OMEGA, WHITE};

/// Tempi comuni a scelta e VS (frame a 60 Hz), identici a `rust/game/src/paddle_ui.rs`.
pub const PICK_FIRST_DELAY: i32 = 30;
pub const PICK_INITIAL_STAGGER: i32 = 16;
pub const PICK_REPEAT_PERIOD: i32 = 180;
pub const VS_MOVE_AT: i32 = 50;
pub const VS_MOVE_STAGGER: i32 = 16;

/// Volo da fermi leggero (pixel verso il basso, un passo ogni `HOVER_STEP` frame = 2 s a giro).
const HOVER: [i32; 12] = [0, 1, 2, 2, 2, 1, 0, -1, -2, -2, -2, -1];
const HOVER_STEP: i32 = 10;

/// Durate delle mosse per tipo `0..=6` (ARCADE, TITAN, HAMMER, TWIST, BLASTER, RUSH, GUARDIAN).
const MOVE_LENS: [i32; 7] = [84, 84, 78, 84, 78, 80, 90];
const OMEGA_MOVE_LEN: i32 = 64;

/// Curva di scatto in avanti del RUSH (12 frame, pixel verso il centro).
const RUSH_DASH_CURVE: [i32; 12] = [3, 7, 11, 15, 18, 20, 22, 23, 24, 24, 24, 24];

/// Forme attraversate da OMEGA nella sua breve mossa nello schermo VS.
const OMEGA_VS_FORMS: [u32; 4] = [2, 1, 4, 0];

/// Durata (in frame a 60 Hz) della mossa tipica del personaggio (`omega`: cambio di forma nel VS).
pub const fn move_len(kind: u32, omega: bool) -> i32 {
    if omega { OMEGA_MOVE_LEN } else { MOVE_LENS[(kind as usize) % 7] }
}

/// Spostamento verticale del volo leggero (pixel verso il basso) al frame `f`.
pub const fn hover(f: i32, side: usize) -> i32 {
    let n = HOVER.len() as i32;
    let m = f.rem_euclid(HOVER_STEP * n) / HOVER_STEP;
    let idx = (m + side as i32 * (n / 2)) % n;
    HOVER[idx as usize]
}

/// Frame locale della mossa nella scelta dati i frame di sosta del cursore e il ritardo iniziale.
pub const fn pick_move_frame(idle: i32, first_delay: i32, kind: u32) -> Option<i32> {
    if idle < first_delay {
        return None;
    }
    let phase = (idle - first_delay) % PICK_REPEAT_PERIOD;
    if phase < move_len(kind, false) { Some(phase) } else { None }
}

/// Frame locale della mossa nello schermo VS (una sola volta per lato, sfalsate di `VS_MOVE_STAGGER`).
pub const fn vs_move_frame(vs_f: i32, theirs: bool, kind: u32, omega: bool) -> Option<i32> {
    let start = VS_MOVE_AT + if theirs { VS_MOVE_STAGGER } else { 0 };
    let age = vs_f - start;
    if age >= 0 && age < move_len(kind, omega) { Some(age) } else { None }
}

/// I tre toni dei segni del personaggio `kind` (`0..=6`) nella tavolozza delle racchette:
/// `(mark, mark_dark, mark_light)`.
const fn marks(kind: u32, omega: bool) -> (u8, u8, u8) {
    let base = if omega { PADS_OMEGA } else { PADS } + 13 + 3 * (kind as u8);
    (base, base + 1, base + 2)
}

/// Rettangolo pieno espresso rispetto alla casa `(hx, hy)` lungo il verso `dir` (+1 destra, -1 sinistra):
/// `fwd_min` è il bordo arretrato lungo `dir`, `w` si estende verso `dir`. Specchiatura esatta.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn frect(d: &mut Dl, hx: i32, hy: i32, dir: i32, fwd_min: i32, dy: i32, w: i32, h: i32, col: u8) {
    let x = if dir > 0 { hx + fwd_min } else { hx - fwd_min - w };
    d.rect(x, hy + dy, w, h, col);
}

/// Tremolio leggero della punta della fiamma da fermo (un solo oggetto per racchetta: per le navi a
/// due motori alterna ugello alto e basso).
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn idle_flame(d: &mut Dl, kind: u32, hx: i32, cy: i32, dir: i32, frame: i32, side: usize, col: u8) {
    if ((frame / 6) + side as i32) & 1 != 0 {
        return;
    }
    let alt = (((frame / 12) + side as i32) & 1) != 0;
    let (fwd, dy, w, h) = match kind {
        0 => (-15, if alt { -7 } else { 5 }, 2, 1),
        1 => (-22, if alt { -13 } else { 12 }, 2, 1),
        2 => (-19, -1, 2, 2),
        3 => (-15, -1, 2, 2),
        4 => (-25, if alt { -5 } else { 3 }, 2, 1),
        5 => (-18, -1, 3, 2),
        _ => (-17, if alt { -5 } else { 3 }, 2, 1),
    };
    frect(d, hx, cy, dir, fwd, dy, w, h, col);
}

/// Disegna la racchetta `kind` (o OMEGA nel suo VS) centrata sulla casa `(hx, hy)` (già inclusa di
/// eventuale scossa), con volo leggero da fermo, fiamme vive e la sua mossa tipica quando `move_f` è
/// `Some(mf)`. `kick_stage` (`0..=3`) accende i booster del cambio/conferma nella scelta.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn draw(
    d: &mut Dl,
    kind: u32,
    omega: bool,
    hx: i32,
    hy: i32,
    side: usize,
    frame: i32,
    move_f: Option<i32>,
    kick_stage: u32,
) {
    let right = side == 0;
    let dir: i32 = if right { 1 } else { -1 };
    let base_cy = hy + hover(frame, side);
    let (mark, mark_dark, mark_light) = marks(kind, omega);

    let mut dx_fwd: i32 = 0;
    let mut dy_move: i32 = 0;
    let mut boost_stage: u32 = 0;
    let mut shown_kind = kind;
    let mut use_preview = false;
    let mut fy = false;
    let mut clip_x: Option<(i32, i32)> = None;
    let mut pal = if omega { PADS_OMEGA } else { PADS };

    // --- 1. Cinematica della mossa ed effetti dietro la racchetta ---
    if let Some(mf) = move_f {
        if omega {
            let slot = (mf / 16).min(3) as usize;
            let local = mf - slot as i32 * 16;
            shown_kind = OMEGA_VS_FORMS[slot];
            let flash_len = if slot == 3 { 6 } else { 4 };
            if local < flash_len {
                pal = PADS;
            }
        } else {
            match kind {
                // ARCADE: gettone che entra nella cabina + scintille
                0 => {
                    if (20..24).contains(&mf) {
                        dx_fwd = -1;
                    }
                    if mf < 18 {
                        let c0 = -6;
                        let cx = c0 - 14 + mf;
                        let w = if mf < 12 {
                            4
                        } else if mf < 14 {
                            3
                        } else if mf < 16 {
                            2
                        } else {
                            1
                        };
                        let x0 = if mf < 12 { cx } else { c0 - (w - 1) };
                        frect(d, hx, base_cy, dir, x0, -2, w, 4, mark);
                        let glint = if (mf / 3) % 2 == 0 { WHITE } else { mark_light };
                        frect(d, hx, base_cy, dir, x0 + (w > 2) as i32, -1, 1, 2, glint);
                    }
                }
                // TITAN: avanzata pesante con booster
                1 => {
                    if mf < 20 {
                        dx_fwd = (mf * 5) / 20;
                        boost_stage = if mf < 4 { 3 } else { 2 };
                    } else if mf == 20 {
                        dx_fwd = 6;
                        dy_move = 1;
                    } else if mf < 56 {
                        dx_fwd = 5;
                    } else {
                        dx_fwd = 5 - ((mf - 56) * 5) / 28;
                        if mf < 64 {
                            boost_stage = 2;
                        }
                    }
                }
                // HAMMER: carica indietro con pistone + martellata in avanti
                2 => {
                    if mf < 18 {
                        let jitter = if mf >= 8 && (mf / 2) % 2 == 1 { -1 } else { 0 };
                        dx_fwd = -(mf * 5) / 18 + jitter;
                        if mf >= 8 {
                            boost_stage = 2;
                        }
                    } else if mf < 25 {
                        dx_fwd = -5 + ((mf - 18) * 15) / 7;
                        boost_stage = if mf < 23 { 3 } else { 2 };
                    } else if mf < 34 {
                        dx_fwd = if (27..30).contains(&mf) { 9 } else { 10 };
                        if mf < 29 {
                            boost_stage = 2;
                        }
                    } else if mf < 68 {
                        dx_fwd = 10 - ((mf - 34) * 10) / 34;
                    }
                }
                // TWIST: virata S su/giù con inclinazione (PREVIEW + fy), getti RCS e scia viola
                3 => {
                    let tilt_dir: i32 = if mf < 20 {
                        dy_move = -(mf * 10) / 20;
                        1
                    } else if mf < 26 {
                        dy_move = -10;
                        0
                    } else if mf < 54 {
                        dy_move = -10 + ((mf - 26) * 20) / 28;
                        -1
                    } else if mf < 62 {
                        dy_move = 10;
                        0
                    } else if mf < 78 {
                        dy_move = 10 - ((mf - 62) * 10) / 16;
                        1
                    } else {
                        0
                    };
                    use_preview = tilt_dir != 0;
                    fy = tilt_dir < 0;
                    if tilt_dir != 0 {
                        let cy_t = base_cy + dy_move;
                        let phase = (mf / 2) % 3;
                        let trail_y = if tilt_dir > 0 { 16 } else { -17 };
                        frect(d, hx, cy_t, dir, -14 - phase, trail_y, 4, 1, mark_light);
                        frect(d, hx, cy_t, dir, -18 - phase, trail_y + tilt_dir * 2, 3, 1, mark);
                        frect(d, hx, cy_t, dir, -21 - phase, trail_y + tilt_dir * 4, 2, 1, mark_dark);
                        // getto RCS dal pod opposto al moto
                        let pod_y = if tilt_dir > 0 { 9 } else { -11 };
                        let tail_y = if tilt_dir > 0 { 11 } else { -14 - (mf & 1) };
                        frect(d, hx, cy_t, dir, -12, pod_y, 2, 2, WHITE);
                        frect(d, hx, cy_t, dir, -13, tail_y, 2, 3 + (mf & 1), mark_light);
                    }
                }
                // BLASTER: rinculo ai due colpi + impulso ricarica
                4 => {
                    for shot_at in [8, 30] {
                        if (shot_at..shot_at + 6).contains(&mf) {
                            let age = mf - shot_at;
                            dx_fwd = if age < 3 { -2 } else { -1 };
                        }
                    }
                    if (66..74).contains(&mf) {
                        boost_stage = 2;
                    }
                }
                // RUSH: carica + scatto lungo con 3 sagome ciano (`pads::PREVIEW[5]` ritagliato) + ritorno
                5 => {
                    if mf < 10 {
                        dx_fwd = if (mf / 2) % 2 == 0 { -1 } else { 0 };
                        if mf >= 7 {
                            boost_stage = 3;
                        }
                    } else if mf < 22 {
                        dx_fwd = RUSH_DASH_CURVE[(mf - 10) as usize];
                        boost_stage = if mf < 13 { 3 } else { 2 };
                        use_preview = true;
                        clip_x = Some(if right { (hx - 15, 320) } else { (0, hx + 15) });
                    } else if mf < 46 {
                        dx_fwd = 24;
                        if mf < 38 {
                            use_preview = true;
                            let adv = if mf < 24 { 0 } else { ((mf - 24) * 24) / 14 };
                            clip_x = Some(if right { (hx - 15 + adv, 320) } else { (0, hx + 15 - adv) });
                        }
                    } else if mf < 76 {
                        dx_fwd = 24 - ((mf - 46) * 24) / 30;
                        if mf < 68 {
                            let step = (mf / 2) % 3;
                            frect(d, hx, base_cy, dir, dx_fwd + 4 + step, -11, 3, 1, mark_dark);
                            frect(d, hx, base_cy, dir, dx_fwd + 4 + step, 10, 3, 1, mark_dark);
                        }
                    } else if mf < 78 {
                        dx_fwd = -1;
                    }
                }
                // GUARDIAN: scivola avanti e alza il muro a 5 settori dietro di sé (ancorato in `hy`)
                _ => {
                    if mf < 14 {
                        dx_fwd = (mf * 10) / 14;
                        if mf < 10 {
                            boost_stage = 2;
                        }
                    } else if mf < 72 {
                        dx_fwd = 10;
                    } else {
                        dx_fwd = 10 - ((mf - 72) * 10) / 18;
                    }
                    if (14..72).contains(&mf) {
                        for i in 0..5i32 {
                            let t_on = 14 + (4 - i) * 4;
                            let t_off = match i {
                                0 | 4 => 64,
                                1 | 3 => 68,
                                _ => 72,
                            };
                            if mf < t_on || mf >= t_off {
                                continue;
                            }
                            let col = if mf < t_on + 2 {
                                WHITE
                            } else if mf < t_on + 4 {
                                mark_light
                            } else if mf >= t_off - 2 {
                                mark_dark
                            } else if i == 2 && (50..60).contains(&mf) {
                                if ((mf - 50) / 2) % 2 == 0 { WHITE } else { mark_light }
                            } else if (34..54).contains(&mf) && (mf - 34) / 4 == i {
                                mark_light
                            } else {
                                mark
                            };
                            frect(d, hx, hy, dir, -18, -26 + i * 11, 4, 9, col);
                        }
                    }
                }
            }
        }
    }

    // --- 2. Disegno della racchetta vera (immagini già in ROM: `pads::PLAIN` / `PREVIEW` / `BOOST`) ---
    let cx = hx + dir * dx_fwd;
    let cy = base_cy + dy_move;
    let set = if use_preview { &pads::PREVIEW } else { &pads::PLAIN };
    pad_image_ex(d, set, shown_kind, cx, cy, right, fy, clip_x, pal);

    let effective_boost = if boost_stage > 0 { boost_stage } else { kick_stage };
    if effective_boost > 0 && !omega && !fy {
        paddle_boost(d, shown_kind, cx, cy, right, effective_boost);
    } else if !use_preview {
        idle_flame(d, shown_kind, cx, cy, dir, frame, side, mark_light);
    }

    // --- 3. Effetti davanti / sopra la racchetta ---
    let Some(mf) = move_f else { return };
    if omega {
        let slot = (mf / 16).min(3);
        let local = mf - slot * 16;
        if local < 4 {
            let spread = local * 2;
            let col = if local < 2 { WHITE } else { mark_light };
            for sy in [-1, 1] {
                for sx in [-1, 1] {
                    frect(d, hx, base_cy, dir, sx * (9 + spread), sy * (13 + spread), 2, 2, col);
                }
            }
        }
        return;
    }
    match kind {
        // ARCADE: lampo cabina + scintille (18..26), capsula SUPER che avanza (24..74), pop finale (74..82)
        0 => {
            if (18..24).contains(&mf) {
                let col = if mf < 21 { WHITE } else { mark_light };
                frect(d, hx, base_cy, dir, -6, -3, 3, 6, col);
                let d_sp = (mf - 18) / 2;
                frect(d, hx, base_cy, dir, -5 - d_sp * 2, -5 - d_sp, 1, 1, col);
                frect(d, hx, base_cy, dir, -5 - d_sp * 2, 4 + d_sp, 1, 1, col);
            } else if (24..74).contains(&mf) {
                let u_age = mf - 24;
                let cap_fwd = 10 + (16 * u_age.min(20)) / 20;
                let bounce = [-2, -3, -2, 0, 1, 0, -1, 0][((u_age / 6) % 8) as usize];
                let inverted = (8..13).contains(&u_age) || (26..31).contains(&u_age) || (44..50).contains(&u_age);
                let col = if u_age >= 47 { WHITE } else { mark };
                let ccx = hx + dir * cap_fwd;
                let ccy = base_cy + bounce;
                let (x, y) = (ccx - 6, ccy - 6);
                if inverted {
                    d.rect(x, y, 12, 12, col);
                    d.img(x + 2, y + 2, &IMG_ICON[5], BLACK);
                } else {
                    d.img(x, y, &IMG_CAP_FRAME, col);
                    d.img(x + 2, y + 2, &IMG_ICON[5], col);
                }
            } else if (74..82).contains(&mf) {
                let d_sp = 2 + (mf - 74) / 2;
                let col = if mf < 77 { WHITE } else { mark_light };
                for &(ox, oy) in &[(d_sp, -d_sp), (d_sp, d_sp), (-d_sp, -d_sp), (-d_sp, d_sp)] {
                    frect(d, hx, base_cy, dir, 26 + ox, oy, 2, 1, col);
                }
            }
        }
        // TITAN: riflesso metallico lungo i 48 px + 2 stelline a croce sulle piastre alta e bassa
        1 => {
            if (24..48).contains(&mf) {
                let vy = -22 + (mf - 24) * 2;
                let top = (vy - 2).max(-23);
                let bot = (vy + 2).min(23);
                let mid_y = vy.min(23);
                if top < mid_y {
                    frect(d, hx, base_cy, dir, dx_fwd - 4, top, 6, mid_y - top, mark_light);
                }
                let lo = vy.max(-23);
                if lo < bot {
                    frect(d, hx, base_cy, dir, dx_fwd - 3, lo, 5, bot - lo, WHITE);
                }
            }
            for &(start, sy) in &[(30, -17), (44, 17)] {
                if (start..start + 14).contains(&mf) {
                    let age = mf - start;
                    let arm = if (3..10).contains(&age) { 2 } else { 1 };
                    let col = if (4..9).contains(&age) { WHITE } else { mark_light };
                    frect(d, hx, base_cy, dir, dx_fwd - 1 - arm, sy, arm * 2 + 1, 1, col);
                    frect(d, hx, base_cy, dir, dx_fwd - 1, sy - arm, 1, arm * 2 + 1, col);
                }
            }
        }
        // HAMMER: lampo faccia + onda d'urto rossa a 3 gradini + scintille in avanti
        2 => {
            if (25..29).contains(&mf) {
                let col = if mf < 27 { WHITE } else { mark_light };
                frect(d, hx, base_cy, dir, dx_fwd + 2, -18, 2, 36, col);
            }
            if (25..51).contains(&mf) {
                let age = mf - 25;
                if age < 20 || age % 2 == 0 {
                    let xw = 13 + (age * 21) / 25;
                    let hh = 11 + (age * 7) / 25;
                    let col = if age < 4 {
                        WHITE
                    } else if age < 12 {
                        mark_light
                    } else if age < 20 {
                        mark
                    } else {
                        mark_dark
                    };
                    let half_c = hh / 2;
                    frect(d, hx, base_cy, dir, xw, -half_c, 2, half_c * 2, col);
                    frect(d, hx, base_cy, dir, xw - 2, -hh, 2, hh - half_c, col);
                    frect(d, hx, base_cy, dir, xw - 2, half_c, 2, hh - half_c, col);
                }
                if age < 16 && (age < 12 || age % 2 == 0) {
                    let scol = if age < 5 { WHITE } else if age < 11 { mark_light } else { mark };
                    // max 2 scintille mentre c'è il lampo sulla faccia, poi 3
                    let n_sp = if mf < 29 { 2 } else { 3 };
                    let vels = [(9, -7), (9, 7), (12, 0)];
                    for &(vx, vy) in &vels[..n_sp] {
                        let sx = 12 + (vx * age) / 6;
                        let sy = (vy * age) / 6;
                        frect(d, hx, base_cy, dir, sx, sy, 2, 1, scol);
                    }
                }
            }
        }
        // TWIST: onda viola alle due punte durante la pausa in fondo (54..62, prima della risalita)
        3 => {
            if (54..62).contains(&mf) {
                let age = mf - 54;
                let r_arc = 2 + age / 2;
                let col = if age < 4 { mark_light } else { mark };
                for sy in [-19, 19] {
                    frect(d, hx, base_cy + dy_move, dir, -2 + r_arc / 2, sy + if sy < 0 { -r_arc / 2 } else { r_arc / 2 }, 2, 1, col);
                    frect(d, hx, base_cy + dy_move, dir, -4 - r_arc / 2, sy + if sy < 0 { -r_arc / 3 } else { r_arc / 3 }, 2, 1, col);
                }
            }
        }
        // BLASTER: lampo alle bocche + doppia raffica di fasci laser verdi + pop finale
        4 => {
            for shot_at in [8, 30] {
                if !(shot_at..shot_at + 20).contains(&mf) {
                    continue;
                }
                let age = mf - shot_at;
                if age < 4 {
                    let fcol = if age < 2 { WHITE } else { mark_light };
                    for gun_y in [-10, 10] {
                        frect(d, hx, base_cy, dir, 5, gun_y - 2, 4, 4, fcol);
                    }
                }
                if age < 14 {
                    let x_beam = 8 + (age * 26) / 14;
                    let core_col = if age < 3 { WHITE } else { mark_light };
                    for gun_y in [-10, 10] {
                        frect(d, hx, base_cy, dir, x_beam - 4, gun_y - 1, 9, 2, mark);
                        if age >= 4 {
                            frect(d, hx, base_cy, dir, x_beam, gun_y - 1, 5, 1, core_col);
                        }
                    }
                } else {
                    let pop = age - 14;
                    let col = if pop < 3 { WHITE } else { mark_light };
                    let sz = if pop < 3 { 3 } else { 1 };
                    let off = if pop < 3 { -1 } else { 0 };
                    for gun_y in [-10, 10] {
                        frect(d, hx, base_cy, dir, 34 + off, gun_y + off, sz, sz, col);
                    }
                }
            }
        }
        // RUSH: scie alari luminose durante lo scatto in avanti
        5 if (10..26).contains(&mf) => {
            let step = (mf / 2) % 3;
            for wy in [-12, 11] {
                frect(d, hx, base_cy, dir, dx_fwd - 14 - step, wy, 4, 1, mark_light);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cast::PADDLE_X;
    use crate::dl::Dl;
    use crate::map;
    use crate::regs::{M_INTRO, M_PICK, Regs};
    use crate::win::Win;
    use crate::Port;

    struct MockPort {
        obj_count: u32,
        objs: [(i32, i32, i32, i32); 128],
    }

    impl MockPort {
        fn new() -> Self {
            Self { obj_count: 0, objs: [(0, 0, 0, 0); 128] }
        }
    }

    impl Port for MockPort {
        fn read(&mut self, word: u32) -> u32 {
            if word == map::STATUS { map::GFX_OK } else { 0 }
        }
        fn write(&mut self, word: u32, value: u32) {
            if word == map::CTRL {
                self.obj_count = value & 0xFF;
            }
            if (map::OBJ..map::OBJ + 8 * map::MAX_OBJ).contains(&word) {
                let idx = ((word - map::OBJ) / 8) as usize;
                let sub = (word - map::OBJ) % 8;
                if sub == 1 {
                    // x0 (11 bit signed), y0 (11 bit signed), w (10 bit)
                    let mut x = (value & 0x7FF) as i32;
                    if x >= 1024 { x -= 2048; }
                    let mut y = ((value >> 11) & 0x7FF) as i32;
                    if y >= 1024 { y -= 2048; }
                    let w = ((value >> 22) & 0x3FF) as i32;
                    self.objs[idx].0 = x;
                    self.objs[idx].1 = y;
                    self.objs[idx].2 = w;
                } else if sub == 2 {
                    self.objs[idx].3 = (value & 0x3FF) as i32;
                } else if sub == 3 {
                    // ritaglio orizzontale [cx0, cx1): restringe il rettangolo effettivo
                    let cx0 = (value & 0x1FF) as i32;
                    let cx1 = ((value >> 9) & 0x1FF) as i32;
                    let x0 = self.objs[idx].0.max(cx0);
                    let x1 = (self.objs[idx].0 + self.objs[idx].2).min(cx1);
                    self.objs[idx].0 = x0;
                    self.objs[idx].2 = (x1 - x0).max(0);
                }
            }
        }
    }

    /// Ogni mossa tipica (tutti gli 8 personaggi, su entrambi i lati) sta rigorosamente dentro la
    /// propria area del campo, senza mai invadere ritratti (x < 88 / x >= 232), il centro (160) o
    /// le righe dei motti/griglia.
    #[test]
    fn moves_stay_inside_paddle_box_on_both_sides() {
        for (side, &px) in PADDLE_X.iter().enumerate() {
            let (xmin, xmax) = if side == 0 { (88, 159) } else { (161, 232) };
            for kind in 0..8u32 {
                let omega = kind == 7;
                let k = if omega { 0 } else { kind };
                let len = move_len(k, omega);
                for mf in 0..len {
                    let mut port = MockPort::new();
                    let mut win = Win::new();
                    let mut d = Dl::new(&mut port, &mut win);
                    draw(&mut d, k, omega, px, 160, side, 60 + mf, Some(mf), 0);
                    d.finish();
                    assert!(port.obj_count <= 8, "troppi oggetti per tipo {kind} mf={mf}: {}", port.obj_count);
                    for i in 0..port.obj_count as usize {
                        let (x, y, w, h) = port.objs[i];
                        assert!(
                            x >= xmin && x + w <= xmax,
                            "tipo {kind} side={side} mf={mf} obj {i}: x={x}..{} fuori [{xmin}..{xmax}]",
                            x + w
                        );
                        assert!(
                            y >= 125 && y + h <= 195,
                            "tipo {kind} side={side} mf={mf} obj {i}: y={y}..{} fuori [125..195]",
                            y + h
                        );
                    }
                }
            }
        }
    }

    /// Scelta e VS con le mosse attive non superano mai il tetto di 128 oggetti di `ui_render.v`.
    #[test]
    fn pick_and_vs_never_overflow_128_objects() {
        // tutte le coppie 7x7 in PICK (entrambi OK) e nel VS (glint + 6 capsule + join hint + wins)
        for k0 in 0..7u32 {
            for k1 in 0..7u32 {
                let mut fx = crate::pick::PickFx::new();
                for f in (0..150i32).step_by(3) {
                    let mut w = [0u32; crate::regs::WORDS];
                    w[0] = M_PICK | ((f as u32) << 4);
                    w[7] = 1 << 26;
                    w[28] = k0 | (k1 << 3) | (3 << 6);
                    let r = Regs::decode(w);
                    let mut port = MockPort::new();
                    let mut win = Win::new();
                    let mut d = Dl::new(&mut port, &mut win);
                    crate::pick::draw(&r, &mut fx, &mut d);
                    d.finish();
                    assert!(
                        port.obj_count < map::MAX_OBJ,
                        "PICK overflow ({k0},{k1}) al frame {f}: {}",
                        port.obj_count
                    );
                }
                for f in (42..165i32).step_by(3) {
                    let mut w = [0u32; crate::regs::WORDS];
                    w[0] = M_INTRO | ((f as u32) << 4);
                    w[2] = k1 | (k1 << 3) | (1 << 16);
                    w[6] = 1 | (1 << 8);
                    w[47] = k0 << 9;
                    let r = Regs::decode(w);
                    let mut port = MockPort::new();
                    let mut win = Win::new();
                    let mut d = Dl::new(&mut port, &mut win);
                    crate::intro::draw(&r, &mut d);
                    d.finish();
                    assert!(
                        port.obj_count < map::MAX_OBJ,
                        "VS overflow ({k0},{k1}) al frame {f}: {}",
                        port.obj_count
                    );
                }
            }
        }
    }

    /// Nel VS (anche per OMEGA che dura 150 frame dopo OMEGA_VS_AT) entrambe le mosse finiscono
    /// prima della fine della schermata.
    #[test]
    fn vs_moves_finish_before_match_starts() {
        for kind in 0..7u32 {
            assert!(VS_MOVE_AT + move_len(kind, false) <= 145);
            assert!(VS_MOVE_AT + VS_MOVE_STAGGER + move_len(kind, false) <= 160);
        }
        // OMEGA nel VS: parte a 50+16=66, finisce a 130 < 150
        assert!(VS_MOVE_AT + VS_MOVE_STAGGER + move_len(0, true) < 150);
    }
}

