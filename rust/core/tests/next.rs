use paddws_core::fixed::{self, ONE};
use paddws_core::{
    Bonus, Capsule, Event, Fx, GUARDIAN_SECTORS, GUARDIAN_WALL, Input, Match, PaddleKind, Params, PlayerInput, Side,
    SuperAnim, TICK_HZ, Tuning, guardian_sector,
};
use paddws_core::Cpu;

const LOADOUTS: [[Bonus; 3]; 2] = [
    [Bonus::Smash, Bonus::Teleport, Bonus::Curve],
    [Bonus::Slow, Bonus::Ghost, Bonus::Smash],
];

fn make() -> Match {
    let params = Params::new(&Tuning {
        serve_delay: 0.0,
        ..Tuning::default()
    });
    Match::new_next(params, LOADOUTS, 1)
}

fn idle(m: &mut Match, ticks: u32) -> Vec<Event> {
    (0..ticks)
        .flat_map(|_| m.step(&Input::default()).iter().collect::<Vec<_>>())
        .collect()
}

fn press(m: &mut Match, side: Side, select: bool, activate: bool) -> Vec<Event> {
    let mut input = Input::default();
    input.players[side as usize] = PlayerInput {
        select,
        activate,
        ..Default::default()
    };
    m.step(&input).iter().collect()
}

/// Palla verso la racchetta di `side`, ferma al centro in altezza.
fn aim_at_paddle(m: &mut Match, side: Side) {
    let (w, h) = (m.params.width, m.params.height);
    m.paddles[side as usize].y = h / 2;
    m.ball.x = w / 2;
    m.ball.y = h / 2;
    let vx = fixed::from_f64(3.0 * 60.0 / TICK_HZ as f64);
    m.ball.vx = if side == Side::Left { -vx } else { vx };
    m.ball.vy = 0;
}

#[test]
fn capsule_is_collected_by_touching_it() {
    let mut m = make();
    let n = m.next.as_mut().unwrap();
    n.spawn_timer = u32::MAX; // niente capsule casuali
    let pad = &m.paddles[0];
    n.capsules[0] = Some(Capsule {
        x: pad.x + fixed::int(40),
        y: pad.y,
        vx: -m.params.capsule_speed,
        vy: 0,
        bonus: Bonus::Curve,
    });
    m.ball.vx = fixed::int(1); // la palla va dall'altra parte
    let events = idle(&mut m, TICK_HZ * 2);
    assert!(events.contains(&Event::Collect));
    let pl = &m.next.as_ref().unwrap().players[0];
    assert_eq!(pl.reserve, [Some(Bonus::Curve), None, None]);
}

/// Scatto di `side` (avanti o indietro) in un tick, senza altri comandi.
fn dash(m: &mut Match, side: Side) -> Vec<Event> {
    let mut input = Input::default();
    input.players[side as usize] = PlayerInput {
        forward: true,
        ..Default::default()
    };
    m.step(&input).iter().collect()
}

#[test]
fn dash_collects_the_capsules_it_jumps_over() {
    for back in [false, true] {
        let mut m = make();
        m.ball.vx = fixed::int(1); // la palla va dall'altra parte
        if back {
            dash(&mut m, Side::Left); // prima avanti, senza capsule
        }
        let n = m.next.as_mut().unwrap();
        n.spawn_timer = u32::MAX; // niente capsule casuali
        let pad = &m.paddles[0];
        // a metà del tratto dello scatto, che la racchetta salta in un tick
        n.capsules[0] = Some(Capsule {
            x: (pad.home_x + pad.fwd_x) / 2,
            y: pad.y,
            vx: -m.params.capsule_speed,
            vy: 0,
            bonus: Bonus::Curve,
        });
        let events = dash(&mut m, Side::Left);
        assert!(events.contains(&Event::Collect), "ritorno {back}");
        assert_eq!(m.paddles[0].x, if back { m.paddles[0].home_x } else { m.paddles[0].fwd_x });
        let n = m.next.as_ref().unwrap();
        assert_eq!(n.players[0].reserve, [Some(Bonus::Curve), None, None]);
        assert!(n.capsules[0].is_none());
    }
}

#[test]
fn dash_does_not_collect_capsules_going_to_the_opponent() {
    let mut m = make();
    m.ball.vx = fixed::int(1);
    let n = m.next.as_mut().unwrap();
    n.spawn_timer = u32::MAX;
    let pad = &m.paddles[0];
    n.capsules[0] = Some(Capsule {
        x: (pad.home_x + pad.fwd_x) / 2,
        y: pad.y,
        vx: m.params.capsule_speed, // verso destra
        vy: 0,
        bonus: Bonus::Curve,
    });
    let events = dash(&mut m, Side::Left);
    assert!(!events.contains(&Event::Collect));
    assert!(m.next.as_ref().unwrap().capsules[0].is_some());
}

#[test]
fn capsules_carry_the_receivers_bonuses() {
    let mut m = make();
    let mut seen = 0;
    for _ in 0..TICK_HZ * 120 {
        m.step(&Input::default());
        for c in m.next.as_ref().unwrap().capsules.iter().flatten() {
            let side = c.toward() as usize;
            assert!(c.bonus.rare() || LOADOUTS[side].contains(&c.bonus), "{c:?}");
            seen += 1;
        }
    }
    assert!(seen > 0);
}

#[test]
fn smash_lasts_one_shot() {
    let mut m = make();
    let n = m.next.as_mut().unwrap();
    n.spawn_timer = u32::MAX;
    n.players[0].reserve = [Some(Bonus::Smash), None, None];
    let events = press(&mut m, Side::Left, false, true);
    assert!(events.contains(&Event::Activate));
    assert_eq!(m.next.as_ref().unwrap().players[0].armed, Some(Bonus::Smash));

    aim_at_paddle(&mut m, Side::Left);
    idle(&mut m, TICK_HZ * 2);
    assert!(m.ball.vx > 0);
    assert_eq!(m.ball.boost, m.params.smash_mul);
    assert_eq!(m.next.as_ref().unwrap().players[0].armed, None);

    // la schiacciata è angolata: va lontano dalla racchetta avversaria
    assert_ne!(m.ball.vy, 0);
    // l'avversario la insegue e la ribatte: si torna alla velocità normale
    let mut hit = false;
    for _ in 0..TICK_HZ * 2 {
        m.paddles[1].y = m.ball.y;
        if m.step(&Input::default()).has(Event::Hit) {
            hit = true;
            break;
        }
    }
    assert!(hit);
    assert_eq!(m.ball.boost, ONE);
}

#[test]
fn one_bonus_at_a_time_with_cooldown() {
    let mut m = make();
    let n = m.next.as_mut().unwrap();
    n.players[0].reserve = [Some(Bonus::Slow), Some(Bonus::Smash), None];
    m.serve_timer = 0;
    assert!(press(&mut m, Side::Left, false, true).contains(&Event::Activate));
    assert!(m.next.as_ref().unwrap().slow_timer > 0);
    // subito dopo non si può: pausa tra due attivazioni
    assert!(!press(&mut m, Side::Left, false, true).contains(&Event::Activate));
    assert_eq!(
        m.next.as_ref().unwrap().players[0].reserve,
        [Some(Bonus::Smash), None, None]
    );
}

#[test]
fn slow_lasts_until_its_owner_hits_the_ball_then_the_speed_comes_back() {
    let mut m = make();
    m.next.as_mut().unwrap().spawn_timer = u32::MAX;
    m.serve_timer = 0;
    // palla veloce verso il giocatore destro, che usa SLOW
    aim_at_paddle(&mut m, Side::Right);
    m.ball.vx *= 2;
    let fast = m.ball.vx;
    m.next.as_mut().unwrap().players[1].reserve = [Some(Bonus::Slow), None, None];
    assert!(press(&mut m, Side::Right, false, true).contains(&Event::Activate));
    assert_eq!(m.next.as_ref().unwrap().slow, Some(Side::Right));
    assert!(m.ball.vx < fast, "rallentata");
    let slowed = m.ball.vx;
    // l'alone resta finché la palla è lenta, e la palla non accelera da sola
    idle(&mut m, TICK_HZ / 4);
    let n = m.next.as_ref().unwrap();
    assert_eq!(n.slow_timer, m.params.slow_ticks);
    assert_eq!(m.ball.vx, slowed);
    // al colpo di chi l'ha usato riparte alla velocità di prima (più l'accelerazione del colpo)
    let mut hit = false;
    for _ in 0..TICK_HZ * 4 {
        m.paddles[1].y = m.ball.y;
        if m.step(&Input::default()).has(Event::Hit) {
            hit = true;
            break;
        }
    }
    assert!(hit);
    let n = m.next.as_ref().unwrap();
    assert_eq!((n.slow, n.slow_timer), (None, 0));
    assert!(m.ball.vx < 0);
    let expected = fixed::mul(fixed::mul(-slowed, m.kspeed()), m.params.slow_back);
    assert!((m.ball.vx - expected).abs() <= 2, "{} invece di {expected}", m.ball.vx);
    assert!(-m.ball.vx > fast, "più veloce di prima del rallentamento");
}

#[test]
fn select_cycles_through_the_reserve() {
    let mut m = make();
    let n = m.next.as_mut().unwrap();
    n.players[1].reserve = [Some(Bonus::Slow), Some(Bonus::Ghost), Some(Bonus::Teleport)];
    for expected in [1, 2, 0] {
        press(&mut m, Side::Right, true, false);
        assert_eq!(m.next.as_ref().unwrap().players[1].selected, expected);
    }
}

#[test]
fn hit_stop_freezes_the_game() {
    let mut m = make();
    let n = m.next.as_mut().unwrap();
    n.spawn_timer = u32::MAX;
    n.players[0].armed = Some(Bonus::Super);
    n.players[0].super_anim = SuperAnim::HitStop;
    aim_at_paddle(&mut m, Side::Left);
    let mut ticks = 0;
    while !m.step(&Input::default()).has(Event::Super) {
        ticks += 1;
        assert!(ticks < TICK_HZ * 3);
    }
    let x = m.ball.x;
    let frozen = m.params.hitstop_ticks;
    idle(&mut m, frozen);
    assert_eq!(m.ball.x, x); // fermo
    idle(&mut m, 2);
    assert!(m.ball.x > x);
    assert_eq!(m.ball.boost, m.params.super_mul);
}

#[test]
fn next_matches_are_reproducible() {
    let run = || {
        let mut m = make();
        for t in 0..TICK_HZ * 60u32 {
            let mut input = Input::default();
            input.players[0].direction = if (t / 200) % 2 == 0 { 1 } else { -1 };
            input.players[1].activate = t % 500 == 0;
            input.players[0].activate = t % 700 == 0;
            m.step(&input);
        }
        m
    };
    assert_eq!(run(), run());
}

#[test]
fn teleport_jumps_at_the_centre_line_and_returns_the_ball() {
    let mut m = make();
    let (w, h) = (m.params.width, m.params.height);
    let n = m.next.as_mut().unwrap();
    n.spawn_timer = u32::MAX;
    n.players[0].armed = Some(Bonus::Teleport);
    // palla veloce dalla destra verso l'alto, racchetta sinistra in basso
    m.paddles[0].y = m.paddles[0].height / 2;
    m.ball.x = w * 3 / 4;
    m.ball.y = h * 3 / 4;
    m.ball.vx = -fixed::from_f64(20.0 * 60.0 / TICK_HZ as f64);
    m.ball.vy = fixed::from_f64(2.0 * 60.0 / TICK_HZ as f64);
    let start_y = m.paddles[0].y;
    let mut jumps = 0;
    while m.ball.vx < 0 {
        let past_half = m.ball.x < w / 2;
        let events: Vec<Event> = m.step(&Input::default()).iter().collect();
        jumps += events.iter().filter(|&&e| e == Event::Teleport).count();
        assert!(!events.contains(&Event::Score), "palla persa con TELEPORT");
        if !past_half {
            assert_eq!(m.paddles[0].y, start_y, "salto prima della metà campo");
        }
    }
    assert_eq!(jumps, 1);
    assert_eq!(m.next.as_ref().unwrap().players[0].armed, None);
}

#[test]
fn steer_guides_the_ball_until_three_quarters_with_the_paddle_still() {
    let mut m = make();
    let w = m.params.width;
    let n = m.next.as_mut().unwrap();
    n.spawn_timer = u32::MAX;
    n.players[0].armed = Some(Bonus::Steer);
    aim_at_paddle(&mut m, Side::Left);
    // la palla arriva dritta: dopo il colpo si tiene premuto su
    let mut up = Input::default();
    up.players[0].direction = 1;
    while !m.step(&Input::default()).has(Event::Hit) {}
    assert_eq!(m.next.as_ref().unwrap().steer, Some(Side::Left));
    let (pad_y, vy) = (m.paddles[0].y, m.ball.vy);
    let mut steered = false;
    while m.ball.x < w - w / 4 {
        m.step(&up);
        assert_eq!(m.paddles[0].y, pad_y, "racchetta mossa durante la guida");
        steered |= m.ball.vy != vy;
        // mai più ripida del doppio della velocità orizzontale
        assert!(m.ball.vy.abs() <= m.ball.vx.abs() * 2);
    }
    assert!(steered);
    // passati i 3/4 la guida finisce: la palla va dritta e la racchetta si muove di nuovo
    m.step(&up);
    assert_eq!(m.next.as_ref().unwrap().steer, None);
    let vy = m.ball.vy;
    idle(&mut m, 4);
    assert!(m.ball.vy == vy || m.ball.vy == -vy, "sterzata dopo i 3/4");
    m.step(&up);
    m.step(&up);
    assert!(m.paddles[0].y > pad_y);
}

#[test]
fn steer_ends_when_the_opponent_returns_the_ball() {
    let mut m = make();
    let n = m.next.as_mut().unwrap();
    n.spawn_timer = u32::MAX;
    n.players[0].armed = Some(Bonus::Steer);
    aim_at_paddle(&mut m, Side::Left);
    while !m.step(&Input::default()).has(Event::Hit) {}
    assert!(m.next.as_ref().unwrap().steer.is_some());
    let mut hit = false;
    for _ in 0..TICK_HZ * 4 {
        m.paddles[1].y = m.ball.y;
        if m.step(&Input::default()).has(Event::Hit) {
            hit = true;
            break;
        }
    }
    assert!(hit);
    assert_eq!(m.next.as_ref().unwrap().steer, None);
}

fn make_kinds(kinds: [Option<PaddleKind>; 2]) -> Match {
    let params = Params::new(&Tuning {
        serve_delay: 0.0,
        ..Tuning::default()
    });
    Match::new_next_paddles(params, LOADOUTS, kinds, 1)
}

#[test]
fn kinds_change_height_speed_and_dash() {
    let plain = make();
    // ARCADE: più capsule, pagate con una racchetta un po' più corta (stessa velocità)
    let arcade = make_kinds([Some(PaddleKind::Arcade); 2]);
    assert!(arcade.paddles[0].height < plain.paddles[0].height);
    assert_eq!(arcade.paddles[0].max_speed, plain.paddles[0].max_speed);
    let titan = make_kinds([Some(PaddleKind::Titan), None]);
    assert!(titan.paddles[0].height > plain.paddles[0].height);
    assert!(titan.paddles[0].max_speed < plain.paddles[0].max_speed);
    let rush = make_kinds([None, Some(PaddleKind::Rush)]);
    // scatto più lungo: la racchetta destra avanza di più verso il centro
    assert!(rush.paddles[1].fwd_x < plain.paddles[1].fwd_x);
}

#[test]
fn blaster_shot_steals_a_capsule_heading_to_the_opponent() {
    let mut m = make_kinds([Some(PaddleKind::Blaster), None]);
    let n = m.next.as_mut().unwrap();
    n.spawn_timer = u32::MAX;
    let y = m.paddles[0].y;
    n.capsules[0] = Some(Capsule {
        x: m.params.width / 2,
        y,
        vx: m.params.capsule_speed, // verso il giocatore destro
        vy: 0,
        bonus: Bonus::Ghost,
    });
    m.ball.vx = -fixed::int(1);
    m.ball.x = m.params.width - fixed::int(100);
    let mut input = Input::default();
    input.players[0].fire = true;
    assert!(m.step(&input).has(Event::Fire));
    assert!(m.paddles[0].at_home(), "sparare non fa scattare la racchetta");
    // subito dopo non si spara: pausa tra due colpi
    assert!(!m.step(&input).has(Event::Fire));
    let events = idle(&mut m, TICK_HZ);
    assert!(events.contains(&Event::Collect));
    let pl = &m.next.as_ref().unwrap().players[0];
    assert_eq!(pl.reserve, [Some(Bonus::Ghost), None, None]);
    assert!(pl.shots.iter().all(Option::is_none));
}

#[test]
fn blaster_fires_six_shots_in_a_row_then_reloads() {
    let mut m = make_kinds([Some(PaddleKind::Blaster), None]);
    m.next.as_mut().unwrap().spawn_timer = u32::MAX;
    m.ball.vx = -fixed::int(1);
    m.ball.x = m.params.width - fixed::int(100);
    // sposta la racchetta avversaria fuori linea per provare i colpi fino al fondo
    m.paddles[1].y = m.params.height - m.paddles[1].height / 2;
    let mut fire = Input::default();
    fire.players[0].fire = true;
    let gap = m.params.blaster_gap_ticks;
    let mut shots = 0;
    let mut max_in_flight = 0;
    for _ in 0..6 * (gap + 1) {
        shots += m.step(&fire).has(Event::Fire) as u32;
        let in_flight = m.next.as_ref().unwrap().players[0].shots.iter().filter(|s| s.is_some()).count();
        max_in_flight = max_in_flight.max(in_flight);
    }
    assert_eq!(m.params.blaster_shots, 6);
    assert_eq!(shots, 6, "sei colpi di fila, poi la carica è scarica");
    let pl = &m.next.as_ref().unwrap().players[0];
    assert_eq!(pl.ammo, 0);
    assert!(max_in_flight >= 2, "più colpi in volo insieme");
    // la carica torna piena alla fine della ricarica, contata dal primo colpo
    let reload = m.params.blaster_reload_ticks;
    idle(&mut m, reload);
    assert_eq!(m.next.as_ref().unwrap().players[0].ammo, m.params.blaster_shots);
}

/// Spara dal BLASTER sinistro e avanza finché il colpo raggiunge la racchetta destra (ferma davanti).
fn fire_and_hit_right(m: &mut Match) {
    m.next.as_mut().unwrap().players[0].ammo = m.params.blaster_shots;
    m.next.as_mut().unwrap().players[0].gap = 0;
    let mut fire = Input::default();
    fire.players[0].fire = true;
    assert!(m.step(&fire).has(Event::Fire));
    for _ in 0..TICK_HZ * 2 {
        let had = m.next.as_ref().unwrap().players[0].shots.iter().any(Option::is_some);
        m.step(&Input::default());
        let has = m.next.as_ref().unwrap().players[0].shots.iter().any(Option::is_some);
        if had && !has {
            return;
        }
    }
    panic!("il colpo del BLASTER non ha raggiunto la racchetta destra");
}

#[test]
fn blaster_laser_slows_opponent_paddle_on_hit() {
    let mut m = make_kinds([Some(PaddleKind::Blaster), None]);
    m.next.as_mut().unwrap().spawn_timer = u32::MAX;
    m.serve_timer = u32::MAX;
    let (slow_ticks, stun_ticks, guard_ticks) = (
        m.params.blaster_slow_ticks,
        m.params.blaster_stun_ticks,
        m.params.blaster_guard_ticks,
    );
    assert_eq!(stun_ticks, TICK_HZ / 2, "stordimento di mezzo secondo");
    assert_eq!(slow_ticks, 3 * TICK_HZ, "rallentamento di 3 secondi");
    assert_eq!(guard_ticks, 3 * TICK_HZ, "immunità di 3 secondi");
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_guard, 0);
    // spara verso l'avversario fermo davanti alla stessa altezza
    fire_and_hit_right(&mut m);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_slow, slow_ticks);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_guard, 0);
    // prima stordita (un quarto della velocità per 0,5 s), poi a metà fino alla fine (2,5 s)
    assert_eq!(m.paddle_slow_shifts()[1], paddws_core::next::PAD_STUNNED);
    assert_eq!(paddws_core::next::pad_slowed(fixed::int(8), paddws_core::next::PAD_STUNNED), fixed::int(2));
    idle(&mut m, stun_ticks - 1);
    assert_eq!(m.paddle_slow_shifts()[1], paddws_core::next::PAD_STUNNED);
    idle(&mut m, 1);
    assert_eq!(m.paddle_slow_shifts()[1], 1);
    // a fine durata il rallentamento sparisce e parte la finestra di immunità allo stordimento
    idle(&mut m, slow_ticks - stun_ticks);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_slow, 0);
    assert_eq!(m.paddle_slow_shifts()[1], 0);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_guard, guard_ticks);
    idle(&mut m, guard_ticks);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_guard, 0);
}

#[test]
fn blaster_hit_during_immunity_only_halves_and_restarts_immunity() {
    let mut m = make_kinds([Some(PaddleKind::Blaster), None]);
    m.next.as_mut().unwrap().spawn_timer = u32::MAX;
    m.serve_timer = u32::MAX;
    let (slow_ticks, stun_ticks, guard_ticks) = (
        m.params.blaster_slow_ticks,
        m.params.blaster_stun_ticks,
        m.params.blaster_guard_ticks,
    );
    let half_slow = slow_ticks - stun_ticks;
    // primo colpo: stordimento completo, poi finisce e parte l'immunità
    fire_and_hit_right(&mut m);
    idle(&mut m, slow_ticks);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_slow, 0);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_guard, guard_ticks);
    // a metà della finestra di immunità arriva un altro colpo: solo metà velocità, niente quarto
    idle(&mut m, guard_ticks / 2);
    assert!(m.next.as_ref().unwrap().players[1].laser_guard > 0);
    fire_and_hit_right(&mut m);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_slow, half_slow);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_guard, 0);
    assert_eq!(m.paddle_slow_shifts()[1], 1);
    // finito anche il rallentamento solo a metà, l'immunità riparte da capo
    idle(&mut m, half_slow);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_slow, 0);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_guard, guard_ticks);
    // scaduta l'immunità, un colpo stordisce di nuovo
    idle(&mut m, guard_ticks);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_guard, 0);
    fire_and_hit_right(&mut m);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_slow, slow_ticks);
    assert_eq!(m.paddle_slow_shifts()[1], paddws_core::next::PAD_STUNNED);
}

#[test]
fn blaster_hit_during_slow_does_not_restun_and_refreshes_half() {
    let mut m = make_kinds([Some(PaddleKind::Blaster), None]);
    m.next.as_mut().unwrap().spawn_timer = u32::MAX;
    m.serve_timer = u32::MAX;
    let (slow_ticks, stun_ticks, guard_ticks) = (
        m.params.blaster_slow_ticks,
        m.params.blaster_stun_ticks,
        m.params.blaster_guard_ticks,
    );
    let half_slow = slow_ticks - stun_ticks;
    // primo colpo: entra nello stordimento
    fire_and_hit_right(&mut m);
    // durante lo stordimento arriva un secondo colpo: lo stordimento NON si allunga
    idle(&mut m, 10);
    let before_hit = m.next.as_ref().unwrap().players[1].laser_slow;
    assert!(before_hit > half_slow);
    // mette un colpo proprio davanti alla racchetta destra così colpisce al tick dopo
    m.next.as_mut().unwrap().players[0].shots[0] = Some(paddws_core::next::Shot {
        x: m.paddles[1].left() - fixed::int(1),
        y: m.paddles[1].y,
        vx: m.params.blaster_shot_speed,
    });
    m.step(&Input::default());
    assert_eq!(
        m.next.as_ref().unwrap().players[1].laser_slow,
        before_hit - 1,
        "un colpo durante lo stordimento non allunga il quarto di velocità"
    );
    assert_eq!(m.paddle_slow_shifts()[1], paddws_core::next::PAD_STUNNED);
    // avanza nella parte a metà velocità (sotto half_slow) e colpisce di nuovo: riparte half_slow senza stordire
    idle(&mut m, stun_ticks + 100);
    assert_eq!(m.paddle_slow_shifts()[1], 1);
    assert!(m.next.as_ref().unwrap().players[1].laser_slow < half_slow);
    fire_and_hit_right(&mut m);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_slow, half_slow);
    assert_eq!(m.paddle_slow_shifts()[1], 1);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_guard, 0);
    // alla fine del rallentamento riparte l'immunità
    idle(&mut m, half_slow);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_slow, 0);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_guard, guard_ticks);
}

#[test]
fn blaster_laser_guard_resets_on_point() {
    let mut m = make_kinds([Some(PaddleKind::Blaster), None]);
    m.next.as_mut().unwrap().spawn_timer = u32::MAX;
    m.serve_timer = u32::MAX;
    let slow_ticks = m.params.blaster_slow_ticks;
    // entra nella finestra di immunità
    fire_and_hit_right(&mut m);
    idle(&mut m, slow_ticks);
    assert!(m.next.as_ref().unwrap().players[1].laser_guard > 0);
    // un punto azzera l'immunità
    m.serve_timer = 0;
    m.paddles[1].y = m.params.height - m.paddles[1].height / 2;
    m.ball.x = m.params.width - fixed::int(2);
    m.ball.y = fixed::int(20);
    m.ball.vx = fixed::int(2);
    m.ball.vy = 0;
    assert!(m.step(&Input::default()).has(Event::Score));
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_slow, 0);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_guard, 0);
    // il colpo dopo il punto stordisce subito
    m.serve_timer = u32::MAX;
    m.paddles[0].y = m.paddles[1].y;
    fire_and_hit_right(&mut m);
    assert_eq!(m.next.as_ref().unwrap().players[1].laser_slow, slow_ticks);
    assert_eq!(m.paddle_slow_shifts()[1], paddws_core::next::PAD_STUNNED);
}

#[test]
fn twist_angles_shots_up_to_sixty_degrees() {
    let mut m = make_kinds([Some(PaddleKind::Twist), None]);
    m.next.as_mut().unwrap().spawn_timer = u32::MAX;
    aim_at_paddle(&mut m, Side::Left);
    // racchetta TWIST che sale forte mentre impatta la palla: può superare i 45° fino a 1,75 * |vx| (~60°)
    m.paddles[0].y = m.params.height / 3;
    m.ball.y = m.paddles[0].y + fixed::int(12);
    m.ball.vy = m.ball.vx.abs();
    let mut up = Input::default();
    up.players[0].direction = 1;
    let mut hit = false;
    for _ in 0..TICK_HZ * 2 {
        m.paddles[0].motion = m.paddles[0].max_speed;
        if m.step(&up).has(Event::Hit) {
            hit = true;
            break;
        }
    }
    assert!(hit);
    let abs_vx = m.ball.vx.abs();
    let limit_60 = abs_vx + (abs_vx >> 1) + (abs_vx >> 2);
    assert!(m.ball.vy > abs_vx, "TWIST deve poter angolare oltre i 45 gradi");
    assert!(m.ball.vy <= limit_60, "TWIST non deve superare ~60 gradi (1,75 * |vx|)");
}

#[test]
fn arcade_gets_more_capsules() {
    // capsule partite in 10 minuti verso ciascun lato, a palla ferma lontana dalle racchette
    let count = |kinds| {
        let mut m = make_kinds(kinds);
        let mut toward = [0u32; 2];
        for _ in 0..TICK_HZ * 600 {
            m.serve_timer = 1;
            let before = m.next.as_ref().unwrap().spawned;
            m.step(&Input::default());
            let n = m.next.as_mut().unwrap();
            if n.spawned > before {
                let c = n
                    .capsules
                    .iter()
                    .flatten()
                    .find(|c| (c.x - m.params.width / 2).abs() <= c.vx.abs())
                    .unwrap();
                toward[c.toward() as usize] += 1;
            }
            n.capsules = [None; 4]; // nessun posto pieno
        }
        toward
    };
    let plain = count([None, None]);
    let arcade = count([Some(PaddleKind::Arcade), None]);
    assert!(arcade[0] as f64 > 1.5 * plain[0] as f64, "{arcade:?} contro {plain:?}");
    assert!(
        arcade[1] as f64 > 0.7 * plain[1] as f64,
        "l'avversario ne riceve poche meno: {arcade:?}"
    );
}

#[test]
fn arcade_double_click_activate_when_empty_spawns_capsule() {
    let mut m = make_kinds([Some(PaddleKind::Arcade), Some(PaddleKind::Titan)]);
    m.next.as_mut().unwrap().spawn_timer = u32::MAX;
    m.serve_timer = 0;
    let mut act = Input::default();
    act.players[0].activate = true;
    // primo clic a riserva vuota: arma solo la finestra del doppio clic, nessuna capsula
    assert!(!m.step(&act).has(Event::Collect));
    assert!(m.next.as_ref().unwrap().capsules.iter().all(Option::is_none));
    assert!(m.next.as_ref().unwrap().players[0].arcade_tap > 0);
    // secondo clic entro 0,4 s: genera subito una capsula diretta verso ARCADE
    idle(&mut m, 10);
    assert!(m.step(&act).has(Event::Collect));
    let n = m.next.as_ref().unwrap();
    let cap = n.capsules.iter().flatten().next().expect("capsula chiamata da ARCADE");
    assert_eq!(cap.toward(), Side::Left);
    assert_eq!(n.players[0].cooldown, m.params.bonus_cooldown_ticks - 1);
    // durante il cooldown un altro doppio clic non genera una seconda capsula
    assert!(!m.step(&act).has(Event::Collect));
    assert!(!m.step(&act).has(Event::Collect));
    assert_eq!(m.next.as_ref().unwrap().capsules.iter().flatten().count(), 1);
    // un'altra racchetta (TITAN) non chiama capsule col doppio clic
    let mut act2 = Input::default();
    act2.players[1].activate = true;
    assert!(!m.step(&act2).has(Event::Collect));
    assert!(!m.step(&act2).has(Event::Collect));
    assert_eq!(m.next.as_ref().unwrap().capsules.iter().flatten().count(), 1);
}

#[test]
fn guardian_wall_sector_returns_one_missed_ball_and_is_gone() {
    let mut m = make_kinds([Some(PaddleKind::Guardian), None]);
    m.next.as_mut().unwrap().spawn_timer = u32::MAX;
    assert_eq!(m.next.as_ref().unwrap().players[0].barrier, GUARDIAN_WALL);
    let h = m.params.height;
    // palla verso sinistra all'altezza `y`, lontana dalla racchetta
    let miss = |m: &mut Match, y: Fx| {
        m.paddles[0].y = if y < h / 2 { h - m.paddles[0].height / 2 } else { m.paddles[0].height / 2 };
        m.ball.x = m.params.width / 4;
        m.ball.y = y;
        m.ball.vx = -fixed::int(2);
        m.ball.vy = 0;
    };
    // in alto, nella banda delle riserve: è il primo settore
    let top = h - fixed::int(20);
    miss(&mut m, top);
    let events = idle(&mut m, TICK_HZ);
    assert!(events.contains(&Event::Barrier));
    assert!(!events.contains(&Event::Score));
    assert_eq!(m.next.as_ref().unwrap().players[0].barrier, GUARDIAN_WALL & !1);
    // lo stesso settore non c'è più: punto
    miss(&mut m, top);
    let events = idle(&mut m, TICK_HZ);
    assert!(events.contains(&Event::Score));
    assert_eq!(m.score, [0, 1]);
    // un altro settore rimanda ancora la palla
    let y = m.params.guardian_bounds[3] - fixed::int(5);
    assert_eq!(guardian_sector(&m.params, y), 4);
    miss(&mut m, y);
    m.serve_timer = 0;
    let events = idle(&mut m, TICK_HZ);
    assert!(events.contains(&Event::Barrier), "{events:?}");
    assert_eq!(m.next.as_ref().unwrap().players[0].barrier, GUARDIAN_WALL & !1 & !(1 << 4));
}

#[test]
fn guardian_wall_sectors_split_the_field_below_the_hud_band() {
    for (w, h) in [(800, 480), (320, 240), (320, 200)] {
        let p = Params::new(&Tuning {
            width: w,
            height: h,
            ..Tuning::default()
        });
        // la y cresce verso l'alto: il muro va dal fondo (0) a sotto la banda delle riserve
        let top = p.guardian_top;
        assert_eq!(top, p.height - p.capsule_margin_top);
        let mut edges = vec![top];
        edges.extend(p.guardian_bounds);
        edges.push(0);
        let sizes: Vec<Fx> = edges.windows(2).map(|e| e[0] - e[1]).collect();
        assert!(sizes.iter().all(|&s| (s - sizes[0]).abs() <= fixed::int(1)), "{w}x{h}: {sizes:?}");
        assert!(edges.iter().all(|&e| e & 0xFFFF == 0), "pixel interi");
        assert_eq!(guardian_sector(&p, p.height - 1), 0, "la banda è nel primo settore");
        assert_eq!(guardian_sector(&p, top), 0);
        assert_eq!(guardian_sector(&p, 0), GUARDIAN_SECTORS - 1);
    }
}

#[test]
fn guardian_wall_does_not_come_back_after_points() {
    let mut m = make_kinds([Some(PaddleKind::Guardian), None]);
    m.next.as_mut().unwrap().players[0].barrier = 0;
    for _ in 0..8 {
        m.ball.x = m.params.width - fixed::int(2);
        m.ball.vx = fixed::int(2);
        m.ball.vy = 0;
        m.paddles[1].y = m.params.height - m.paddles[1].height / 2;
        m.ball.y = fixed::int(20);
        assert!(m.step(&Input::default()).has(Event::Score));
        assert_eq!(m.next.as_ref().unwrap().players[0].barrier, 0);
    }
}

#[test]
fn hammer_shot_is_faster_and_leaves_the_opponent_dash() {
    let mut m = make_kinds([Some(PaddleKind::Hammer), None]);
    m.next.as_mut().unwrap().spawn_timer = u32::MAX;
    aim_at_paddle(&mut m, Side::Left);
    idle(&mut m, TICK_HZ * 2);
    assert!(m.ball.vx > 0);
    assert_eq!(m.ball.boost, m.params.hammer_mul);
    // lo scatto dell'avversario potenzia comunque la palla
    let pad = &m.paddles[1];
    m.ball.y = pad.y;
    m.ball.x = pad.left() - fixed::int(40);
    let mut input = Input::default();
    input.players[1].forward = true;
    assert!(m.step(&input).has(Event::Boost));
    assert_eq!(m.ball.boost, m.params.boost_fwd_mul);
}

/// Lo scatto dell'HAMMER che intercetta la palla: i due boost si moltiplicano (1,5 × 1,4).
#[test]
fn hammer_dash_multiplies_the_boosts() {
    let mut m = make_kinds([Some(PaddleKind::Hammer), None]);
    m.next.as_mut().unwrap().spawn_timer = u32::MAX;
    let pad = &m.paddles[0];
    m.ball.y = pad.y;
    m.ball.x = pad.right() + fixed::int(40);
    m.ball.vx = -m.ball.vx.abs();
    let mut input = Input::default();
    input.players[0].forward = true;
    assert!(m.step(&input).has(Event::Boost));
    assert_eq!(m.ball.boost, fixed::mul(m.params.boost_fwd_mul, m.params.hammer_mul));
}

#[test]
fn slow_paddle_follows_the_encoder_with_a_top_speed() {
    let mut plain = make();
    let mut titan = make_kinds([Some(PaddleKind::Titan), None]);
    let mut input = Input::default();
    input.players[0].top_offset = Some(0); // manopola tutta in alto
    plain.step(&input);
    titan.step(&input);
    let top = |m: &Match| m.params.height - m.paddles[0].height / 2;
    assert_eq!(plain.paddles[0].y, top(&plain), "senza tipo va subito alla manopola");
    assert!(titan.paddles[0].y < top(&titan));
    for _ in 0..TICK_HZ {
        titan.step(&input);
    }
    assert_eq!(titan.paddles[0].y, top(&titan));
}

/// Un minuto di partita CPU contro CPU con i tipi `kinds`: chiama `each` dopo ogni tick con lo
/// stato prima del tick e gli eventi.
fn cpu_minute(kinds: [Option<PaddleKind>; 2], mut each: impl FnMut(&Match, &Match, &[Event])) {
    let mut m = make_kinds(kinds);
    let mut cpus = [Cpu::new(&m.params, 3, Side::Left, 11), Cpu::new(&m.params, 3, Side::Right, 12)];
    for _ in 0..TICK_HZ * 60 {
        let mut input = Input::default();
        for cpu in &mut cpus {
            input.players[cpu.side() as usize] = cpu.input(&m);
        }
        let before = m.clone();
        let events: Vec<Event> = m.step(&input).iter().collect();
        each(&before, &m, &events);
    }
}

#[test]
fn cpu_blaster_shoots_the_opponent_paddle_to_slow_it() {
    let mut hits = 0;
    cpu_minute([Some(PaddleKind::Blaster), Some(PaddleKind::Titan)], |before, after, _| {
        let slow = |m: &Match| m.next.as_ref().unwrap().players[1].laser_slow;
        hits += (slow(after) > slow(before)) as u32;
    });
    assert!(hits >= 2, "colpi laser della CPU sulla racchetta avversaria in un minuto: {hits}");
}

#[test]
fn cpu_blaster_lines_up_with_a_paddle_away_from_the_centre() {
    // un giocatore che resta contro il bordo alto (come una persona che non torna al centro): il
    // BLASTER della CPU va a mettersi alla sua altezza mentre la palla va verso di lui e gli spara
    let mut m = make_kinds([Some(PaddleKind::Blaster), Some(PaddleKind::Titan)]);
    let mut cpu = Cpu::new(&m.params, 3, Side::Left, 11);
    let mut hits = 0;
    for _ in 0..TICK_HZ * 60 {
        let mut input = Input::default();
        input.players[0] = cpu.input(&m);
        input.players[1].direction = 1;
        let before = m.next.as_ref().unwrap().players[1].laser_slow;
        m.step(&input);
        hits += (m.next.as_ref().unwrap().players[1].laser_slow > before) as u32;
    }
    assert!(m.paddles[1].y > m.params.height * 3 / 4, "la racchetta umana sta in alto");
    assert!(hits >= 8, "colpi laser della CPU sulla racchetta lontana dal centro in un minuto: {hits}");
}

#[test]
fn cpu_arcade_calls_a_capsule_with_a_double_click_when_empty() {
    let mut calls = 0;
    cpu_minute([Some(PaddleKind::Arcade), Some(PaddleKind::Titan)], |before, after, events| {
        // capsula chiamata: Collect a riserva vuota con la pausa tra due bonus appena partita
        let (b, a) = (&before.next.as_ref().unwrap().players[0], &after.next.as_ref().unwrap().players[0]);
        let called = events.contains(&Event::Collect) && b.count() == 0 && b.cooldown == 0 && a.cooldown > 0;
        calls += called as u32;
    });
    assert!(calls >= 2, "capsule chiamate dalla CPU ARCADE in un minuto: {calls}");
}

// --------------------------------------------------- bonus armato che tiene il suo posto

use paddws_core::ReserveSlot::{Armed, Empty, Held};

/// Riserva SMASH CURVE GHOST del giocatore sinistro, senza capsule casuali e fuori dalla battuta:
/// attiva il bonus del posto `slot`.
fn activate_from_full_reserve(slot: u8) -> Match {
    let mut m = make();
    m.serve_timer = 0;
    m.ball.vx = fixed::int(1); // la palla va dall'altra parte
    let n = m.next.as_mut().unwrap();
    n.spawn_timer = u32::MAX;
    n.players[0].reserve = [Some(Bonus::Smash), Some(Bonus::Curve), Some(Bonus::Ghost)];
    n.players[0].selected = slot;
    assert!(press(&mut m, Side::Left, false, true).contains(&Event::Activate));
    m
}

#[test]
fn armed_bonus_keeps_its_place_in_the_reserve() {
    // riserva A B C, si attiva B: il core ha A C e B armato nel posto 1; a schermo A, B, C
    let m = activate_from_full_reserve(1);
    let pl = &m.next.as_ref().unwrap().players[0];
    assert_eq!(pl.armed, Some(Bonus::Curve));
    assert_eq!(pl.armed_slot, 1);
    assert_eq!(pl.reserve, [Some(Bonus::Smash), Some(Bonus::Ghost), None]);
    assert_eq!(pl.count(), 2);
    assert!(pl.full(), "due in riserva e uno armato: piena");
    assert_eq!(pl.shown_reserve(), [Held(Bonus::Smash, 0), Armed(Bonus::Curve), Held(Bonus::Ghost, 1)]);
}

#[test]
fn armed_slot_is_the_place_the_bonus_had() {
    // (posto attivato, bonus armato, riserva come si vede, selezionato dopo l'attivazione)
    let cases = [
        (0, Bonus::Smash, [Armed(Bonus::Smash), Held(Bonus::Curve, 0), Held(Bonus::Ghost, 1)], 0),
        (1, Bonus::Curve, [Held(Bonus::Smash, 0), Armed(Bonus::Curve), Held(Bonus::Ghost, 1)], 1),
        (2, Bonus::Ghost, [Held(Bonus::Smash, 0), Held(Bonus::Curve, 1), Armed(Bonus::Ghost)], 1),
    ];
    for (slot, bonus, shown, selected) in cases {
        let m = activate_from_full_reserve(slot);
        let pl = &m.next.as_ref().unwrap().players[0];
        assert_eq!((pl.armed, pl.armed_slot), (Some(bonus), slot), "posto {slot}");
        assert_eq!(pl.shown_reserve(), shown, "posto {slot}");
        // la selezione non cambia rispetto a oggi; il suo segno va sul posto a schermo del
        // bonus selezionato (j < armed_slot: j, altrimenti j + 1)
        assert_eq!(pl.selected, selected, "posto {slot}");
        let at = pl.shown_slot(pl.selected as usize);
        assert_eq!(at, if pl.selected < slot { pl.selected as usize } else { pl.selected as usize + 1 });
        assert_eq!(pl.shown_reserve()[at], Held(pl.selected_bonus().unwrap(), pl.selected), "posto {slot}");
    }
}

#[test]
fn shown_reserve_without_armed_bonus_is_the_reserve() {
    let mut m = make();
    let pl = &mut m.next.as_mut().unwrap().players[1];
    assert_eq!(pl.shown_reserve(), [Empty; 3]);
    pl.reserve = [Some(Bonus::Slow), Some(Bonus::Ghost), None];
    assert_eq!(pl.shown_reserve(), [Held(Bonus::Slow, 0), Held(Bonus::Ghost, 1), Empty]);
    assert_eq!(pl.shown_slot(1), 1);
    assert!(!pl.full());
}

/// Capsula verso il giocatore sinistro, a 40 pixel dalla racchetta: true se la prende (nessun
/// colpo intanto: la palla va dall'altra parte e il bonus armato resta).
fn capsule_reaches_left(m: &mut Match, bonus: Bonus) -> bool {
    let pad = &m.paddles[0];
    let n = m.next.as_mut().unwrap();
    n.capsules[0] = Some(Capsule {
        x: pad.x + fixed::int(40),
        y: pad.y,
        vx: -m.params.capsule_speed,
        vy: 0,
        bonus,
    });
    let mut collected = false;
    for _ in 0..TICK_HZ * 2 {
        collected |= m.step(&Input::default()).has(Event::Collect);
        if m.next.as_ref().unwrap().capsules[0].is_none() {
            break;
        }
    }
    assert!(m.next.as_ref().unwrap().capsules[0].is_none(), "capsula ancora in volo");
    collected
}

#[test]
fn capsule_passes_with_two_in_reserve_and_one_armed() {
    let mut m = activate_from_full_reserve(1);
    m.next.as_mut().unwrap().players[0].cooldown = 0;
    assert!(!capsule_reaches_left(&mut m, Bonus::Teleport), "presa con la riserva piena");
    let pl = &m.next.as_ref().unwrap().players[0];
    assert_eq!(pl.armed, Some(Bonus::Curve));
    assert_eq!(pl.reserve, [Some(Bonus::Smash), Some(Bonus::Ghost), None]);
}

#[test]
fn capsule_is_collected_with_one_in_reserve_and_one_armed() {
    let mut m = make();
    m.serve_timer = 0;
    m.ball.vx = fixed::int(1);
    let n = m.next.as_mut().unwrap();
    n.spawn_timer = u32::MAX;
    n.players[0].reserve = [Some(Bonus::Smash), Some(Bonus::Curve), None];
    assert!(press(&mut m, Side::Left, false, true).contains(&Event::Activate));
    assert!(!m.next.as_ref().unwrap().players[0].full());
    assert!(capsule_reaches_left(&mut m, Bonus::Teleport));
    let pl = &m.next.as_ref().unwrap().players[0];
    assert_eq!(pl.reserve, [Some(Bonus::Curve), Some(Bonus::Teleport), None]);
    assert!(pl.full());
    // SMASH armato nel posto 0, la capsula nuova in fondo
    assert_eq!(pl.shown_reserve(), [Armed(Bonus::Smash), Held(Bonus::Curve, 0), Held(Bonus::Teleport, 1)]);
}

#[test]
fn blaster_shot_destroys_the_capsule_with_two_in_reserve_and_one_armed() {
    let mut m = make_kinds([Some(PaddleKind::Blaster), None]);
    m.serve_timer = 0;
    let n = m.next.as_mut().unwrap();
    n.spawn_timer = u32::MAX;
    n.players[0].reserve = [Some(Bonus::Smash), Some(Bonus::Curve), Some(Bonus::Steer)];
    assert!(press(&mut m, Side::Left, false, true).contains(&Event::Activate));
    let y = m.paddles[0].y;
    m.next.as_mut().unwrap().capsules[0] = Some(Capsule {
        x: m.params.width / 2,
        y,
        vx: m.params.capsule_speed,
        vy: 0,
        bonus: Bonus::Ghost,
    });
    m.ball.vx = -fixed::int(1);
    m.ball.x = m.params.width - fixed::int(100);
    let mut input = Input::default();
    input.players[0].fire = true;
    assert!(m.step(&input).has(Event::Fire));
    assert!(idle(&mut m, TICK_HZ).contains(&Event::Collect));
    let n = m.next.as_ref().unwrap();
    assert!(n.capsules[0].is_none(), "distrutta");
    assert_eq!(n.players[0].reserve, [Some(Bonus::Curve), Some(Bonus::Steer), None]);
    assert_eq!(n.players[0].armed, Some(Bonus::Smash));
}

#[test]
fn after_the_hit_the_place_is_free_and_the_reserve_compact() {
    let mut m = activate_from_full_reserve(1);
    aim_at_paddle(&mut m, Side::Left);
    let mut hit = false;
    for _ in 0..TICK_HZ * 2 {
        if m.step(&Input::default()).has(Event::Hit) {
            hit = true;
            break;
        }
    }
    assert!(hit);
    let pl = &m.next.as_ref().unwrap().players[0];
    assert_eq!((pl.armed, pl.armed_slot), (None, 0));
    assert_eq!(pl.reserve, [Some(Bonus::Smash), Some(Bonus::Ghost), None]);
    assert!(!pl.full());
    assert_eq!(pl.shown_reserve(), [Held(Bonus::Smash, 0), Held(Bonus::Ghost, 1), Empty]);
}

#[test]
fn a_point_keeps_the_armed_bonus_in_its_place() {
    let mut m = activate_from_full_reserve(2);
    // la palla va a fare punto a destra
    m.ball.x = m.params.width - fixed::int(10);
    m.ball.y = m.paddles[1].y + m.paddles[1].height;
    let mut scored = false;
    for _ in 0..TICK_HZ * 4 {
        if m.step(&Input::default()).has(Event::Score) {
            scored = true;
            break;
        }
    }
    assert!(scored);
    let pl = &m.next.as_ref().unwrap().players[0];
    assert_eq!((pl.armed, pl.armed_slot), (Some(Bonus::Ghost), 2));
    assert!(pl.full());
}

#[test]
fn slow_and_bullet_leave_their_place_free() {
    for bonus in [Bonus::Slow, Bonus::Bullet] {
        let mut m = make();
        m.serve_timer = 0;
        m.next.as_mut().unwrap().players[0].reserve = [Some(Bonus::Smash), Some(bonus), Some(Bonus::Curve)];
        m.next.as_mut().unwrap().players[0].selected = 1;
        assert!(press(&mut m, Side::Left, false, true).contains(&Event::Activate), "{bonus:?}");
        let pl = &m.next.as_ref().unwrap().players[0];
        assert_eq!((pl.armed, pl.armed_slot), (None, 0), "{bonus:?}");
        assert_eq!(pl.reserve, [Some(Bonus::Smash), Some(Bonus::Curve), None], "{bonus:?}");
        assert!(!pl.full(), "{bonus:?}");
        assert_eq!(pl.shown_reserve(), [Held(Bonus::Smash, 0), Held(Bonus::Curve, 1), Empty], "{bonus:?}");
    }
}
