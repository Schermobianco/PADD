//! Scatto in avanti con il TELEPORT e vicino ai bordi.
//! - Mentre il TELEPORT tiene la racchetta sul punto d'arrivo lo scatto non fa niente: portando la
//!   racchetta avanti, oltre una palla già passata, la farebbe perdere, e il punto d'arrivo cambiato
//!   farebbe saltare di nuovo il TELEPORT.
//! - Lo scatto che intercetta la palla conta il rimbalzo sul bordo: la palla che dopo il rimbalzo
//!   arriverebbe alla racchetta di casa la prende anche lo scatto.

use paddws_core::fixed;
use paddws_core::{Bonus, Event, Input, Match, Params, Side, TICK_HZ, Tuning};

const LOADOUTS: [[Bonus; 3]; 2] = [
    [Bonus::Smash, Bonus::Teleport, Bonus::Curve],
    [Bonus::Slow, Bonus::Ghost, Bonus::Smash],
];

/// Pixel per secondo a 60 Hz in unità del core per tick.
fn speed(px: f64) -> paddws_core::Fx {
    fixed::from_f64(px * 60.0 / TICK_HZ as f64)
}

/// Palla da destra verso la racchetta sinistra con TELEPORT armato (velocità `vx` e pendenza `vy`
/// in pixel a 60 Hz), scatto ai tick `dashes`. Esito: (presa, salti del TELEPORT).
fn teleport_rally(vx: f64, vy: f64, dashes: &[u32]) -> (bool, usize) {
    let params = Params::new(&Tuning { serve_delay: 0.0, ..Tuning::default() });
    let mut m = Match::new_next(params, LOADOUTS, 1);
    m.serve_timer = 0;
    let (w, h) = (m.params.width, m.params.height);
    let n = m.next.as_mut().unwrap();
    n.spawn_timer = u32::MAX;
    n.players[0].armed = Some(Bonus::Teleport);
    m.paddles[0].y = m.paddles[0].height / 2;
    m.ball.x = w * 3 / 4;
    m.ball.y = h / 3;
    m.ball.vx = -speed(vx);
    m.ball.vy = speed(vy);
    let mut jumps = 0;
    for t in 0..TICK_HZ * 4 {
        let mut input = Input::default();
        input.players[Side::Left as usize].forward = dashes.contains(&t);
        let e = m.step(&input);
        jumps += e.iter().filter(|&ev| ev == Event::Teleport).count();
        if e.has(Event::Score) {
            return (false, jumps);
        }
        if m.ball.vx > 0 {
            return (true, jumps);
        }
    }
    (false, jumps)
}

#[test]
fn a_dash_during_teleport_neither_loses_the_ball_nor_jumps_again() {
    for vx in [4.0, 8.0, 12.0, 16.0, 20.0] {
        for vy in [-6.0, -2.0, 0.0, 3.0, 7.0] {
            for dt in (0..TICK_HZ * 2).step_by(3) {
                for dashes in [&[dt][..], &[dt, dt + 20], &[dt, dt + 20, dt + 40]] {
                    let (caught, jumps) = teleport_rally(vx, vy, dashes);
                    assert!(caught, "palla persa: vx {vx} vy {vy} scatti {dashes:?}");
                    assert!(jumps <= 1, "TELEPORT ripetuto ({jumps}): vx {vx} vy {vy} scatti {dashes:?}");
                }
            }
        }
    }
}

/// La palla sale verso il bordo alto, tra la faccia di casa e quella avanzata della racchetta
/// sinistra (più in basso): rimbalza e scende fino all'altezza della racchetta prima del retro di
/// casa. Lo scatto deve intercettarla (EVO e NEXT hanno lo stesso scatto).
#[test]
fn a_dash_sees_the_bounce_on_the_wall() {
    let params = Params::new(&Tuning { serve_delay: 0.0, ..Tuning::default() });
    let mut m = Match::new(params, 2, true, 1);
    m.serve_timer = 0;
    let h = m.params.height;
    let r = m.ball.radius;
    let pad = m.paddles[0].clone();
    m.paddles[0].y = h - fixed::int(100);
    let high = h - fixed::ONE - r;
    m.ball.x = pad.right() + r + fixed::int(95);
    m.ball.y = high - fixed::int(10);
    m.ball.vx = -speed(12.0);
    m.ball.vy = speed(8.0);
    let mut input = Input::default();
    input.players[0].forward = true;
    let e = m.step(&input);
    assert!(e.has(Event::Boost) || e.has(Event::Hit), "lo scatto non vede il rimbalzo");
    assert!(m.ball.vx > 0);
}

