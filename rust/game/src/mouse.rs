//! Il mouse come spinner (opzione `mouse.spinner`, voce MOUSE SPINNER del menu), su PC e nel
//! browser: del giocatore 1, o con due mouse (`mouse.two_mice`, MOUSE SPINNER: DOUBLE) uno per
//! giocatore.
//!
//! Finché l'opzione è accesa il cursore resta catturato: su PC bloccato nella finestra (su Windows
//! liberato quando la finestra perde il fuoco, altrimenti resterebbe chiuso lì anche nelle altre
//! applicazioni), nel browser con il Pointer Lock, che macroquad richiede a ogni frame
//! e che il browser concede solo dopo un clic sulla pagina (Esc lo rilascia, un altro clic lo
//! riprende). Con il cursore catturato macroquad somma i movimenti grezzi del mouse, senza i bordi
//! dello schermo: la differenza tra due frame è il giro della manopola (`encoder::MouseFrame`).
//!
//! Con due mouse i movimenti arrivano dispositivo per dispositivo (`multimouse`): il primo che si
//! muove (o fa clic) è del giocatore 1, il secondo del giocatore 2; SWAP MICE li scambia.
//!
//! Comandi: sinistro = scatto (tenuto: il raggio del BLASTER), destro = USA il bonus, rotella (o
//! scorrimento a due dita sul trackpad) = SELEZIONA. Il centrale vale USA solo con un mouse: con due
//! no, perché il software di certi mouse lo rimanda a Windows come input generato, senza il
//! dispositivo, e arriverebbe all'altro giocatore (quello del trackpad, che ha lo stesso "nessun
//! dispositivo").

use macroquad::prelude::*;

use crate::encoder::MouseFrame;
use crate::{multimouse, platform};

/// Pixel (o un clic) con cui un mouse ancora di nessuno diventa del primo giocatore libero: un
/// tremolio del tavolo non basta.
const CLAIM_PIXELS: f32 = 8.0;
/// Secondi senza rotella dopo i quali la rotella seleziona di nuovo: uno scatto o una passata di
/// due dita sul trackpad è un passo solo, qualunque sia la quantità che il sistema manda.
const WHEEL_PAUSE: f64 = 0.25;

/// Stato del mouse tra un frame e l'altro.
#[derive(Default)]
pub struct Spinner {
    /// cursore catturato e posizione del frame precedente (pixel logici)
    grabbed: bool,
    last: Option<f32>,
    /// due mouse: i dispositivi dei giocatori 1 e 2, e lo spostamento di quelli ancora di nessuno
    owners: [Option<u64>; 2],
    unclaimed: Vec<(u64, f32)>,
    /// tasto sinistro tenuto giù, per giocatore (il raggio continuo del BLASTER)
    held: [bool; 2],
    /// ultimo movimento della rotella, per giocatore (secondi)
    wheel_at: [f64; 2],
}

impl Spinner {
    /// I mouse di questo frame, per giocatore; `mice` quanti fanno da spinner (0 nessuno, 1 quello
    /// del giocatore 1, 2 uno per giocatore). Spento (o con la finestra in secondo piano) il
    /// cursore torna libero e non arriva niente.
    pub fn frame(&mut self, mice: u8) -> [MouseFrame; 2] {
        let grab = mice > 0 && platform::window_focused();
        if grab != self.grabbed {
            set_cursor_grab(grab);
            self.grabbed = grab;
            self.last = None; // la posizione salta tra quella vera e quella dei movimenti grezzi
        }
        // i dispositivi, una volta aperti, si leggono a ogni frame: riaccendendo i due mouse non
        // arrivano movimenti vecchi
        if mice == 2 {
            multimouse::start();
        }
        let reports = multimouse::take();
        self.held = [false; 2];
        if !grab {
            return Default::default();
        }
        let now = get_time();
        if mice == 2 {
            return self.per_device(&reports, now);
        }
        let y = mouse_position().1;
        let dy = self.last.map_or(0.0, |last| y - last);
        self.last = Some(y);
        self.held[0] = is_mouse_button_down(MouseButton::Left);
        [
            MouseFrame {
                dy,
                click: is_mouse_button_pressed(MouseButton::Left),
                select: self.wheel(0, mouse_wheel().1 != 0.0, now),
                activate: is_mouse_button_pressed(MouseButton::Right) || is_mouse_button_pressed(MouseButton::Middle),
            },
            MouseFrame::default(),
        ]
    }

    /// La rotella del giocatore si è mossa (`moved`) al tempo `now`: seleziona se era ferma da
    /// `WHEEL_PAUSE`.
    fn wheel(&mut self, player: usize, moved: bool, now: f64) -> bool {
        if !moved {
            return false;
        }
        let quiet = now - self.wheel_at[player] >= WHEEL_PAUSE;
        self.wheel_at[player] = now;
        quiet
    }

    /// Due mouse: ogni dispositivo al suo giocatore; quelli di nessuno lo diventano quando si
    /// muovono abbastanza o fanno clic.
    fn per_device(&mut self, reports: &[multimouse::Report], now: f64) -> [MouseFrame; 2] {
        let mut out = [MouseFrame::default(); 2];
        for r in reports {
            let player = match self.owners.iter().position(|o| *o == Some(r.id)) {
                Some(p) => p,
                None => {
                    let Some(free) = self.owners.iter().position(Option::is_none) else {
                        continue; // un terzo mouse non conta
                    };
                    let moved = match self.unclaimed.iter_mut().find(|(id, _)| *id == r.id) {
                        Some((_, m)) => {
                            *m += r.dy.abs();
                            *m
                        }
                        None => {
                            self.unclaimed.push((r.id, r.dy.abs()));
                            r.dy.abs()
                        }
                    };
                    if moved < CLAIM_PIXELS && !r.pressed[0] && !r.pressed[1] {
                        continue;
                    }
                    self.owners[free] = Some(r.id);
                    if std::env::var_os("PADDWS_MICE_LOG").is_some() {
                        println!("mouse {:#x} -> giocatore {}", r.id, free + 1);
                    }
                    self.unclaimed.retain(|(id, _)| *id != r.id);
                    free
                }
            };
            // (il centrale no: vedi in cima)
            let select = self.wheel(player, r.wheel, now);
            let f = &mut out[player];
            f.dy += r.dy;
            f.click |= r.pressed[0];
            f.activate |= r.pressed[1];
            f.select |= select;
            self.held[player] = r.left_down;
        }
        out
    }

    /// Il giocatore tiene giù il tasto sinistro del suo mouse.
    pub fn held(&self, player: usize) -> bool {
        self.held[player]
    }

    /// Due mouse: scambia quello del giocatore 1 con quello del giocatore 2 (SWAP MICE).
    pub fn swap(&mut self) {
        self.owners.swap(0, 1);
    }

    /// Due mouse: i giocatori riprendono il primo mouse che si muove (accendendo l'opzione).
    pub fn forget(&mut self) {
        self.owners = [None; 2];
        self.unclaimed.clear();
    }
}

impl Drop for Spinner {
    /// All'uscita dal gioco il cursore torna libero.
    fn drop(&mut self) {
        if self.grabbed {
            platform::release_cursor();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(id: u64, dy: f32) -> multimouse::Report {
        multimouse::Report {
            id,
            dy,
            ..Default::default()
        }
    }

    #[test]
    fn the_first_mouse_that_moves_is_player_one_and_swap_exchanges_them() {
        let mut s = Spinner::default();
        // un tremolio non basta: nessuno dei due ha ancora un mouse
        assert_eq!(s.per_device(&[report(7, 3.0)], 0.0), [MouseFrame::default(); 2]);
        // il 7 arriva a 8 pixel: è del giocatore 1; il 9 con un clic del giocatore 2
        let f = s.per_device(&[report(7, 5.0)], 0.0);
        assert_eq!(f[0].dy, 5.0);
        let click = multimouse::Report {
            id: 9,
            pressed: [true, false, false],
            left_down: true,
            ..Default::default()
        };
        let f = s.per_device(&[click, report(7, -2.0)], 0.0);
        assert!(f[1].click && s.held(1) && !s.held(0));
        assert_eq!(f[0].dy, -2.0);
        // un terzo mouse non conta
        assert_eq!(s.per_device(&[report(4, 50.0)], 0.0), [MouseFrame::default(); 2]);
        s.swap();
        let f = s.per_device(&[report(7, 10.0)], 0.0);
        assert_eq!((f[0].dy, f[1].dy), (0.0, 10.0));
        s.forget();
        let f = s.per_device(&[report(4, 50.0)], 0.0);
        assert_eq!(f[0].dy, 50.0);
    }

    #[test]
    fn right_uses_the_wheel_selects_once_per_stroke_and_the_middle_is_ignored_with_two_mice() {
        let mut s = Spinner::default();
        s.per_device(&[report(7, 20.0)], 0.0);
        let with = |wheel, pressed| multimouse::Report {
            id: 7,
            wheel,
            pressed,
            ..Default::default()
        };
        let f = s.per_device(&[with(false, [false, true, false])], 1.0);
        assert!(f[0].activate && !f[0].select);
        // il centrale (che il software di certi mouse rimanda senza dispositivo) non fa niente
        assert_eq!(s.per_device(&[with(false, [false, false, true])], 1.1), [MouseFrame::default(); 2]);
        // una passata di rotella è un passo solo; dopo una pausa un altro
        let wheel = |s: &mut Spinner, t| s.per_device(&[with(true, [false; 3])], t)[0].select;
        assert!(wheel(&mut s, 2.0));
        assert!(!wheel(&mut s, 2.1) && !wheel(&mut s, 2.3));
        assert!(wheel(&mut s, 2.6));
    }
}
