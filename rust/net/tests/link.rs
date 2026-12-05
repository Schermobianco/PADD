//! Banco della partita online: due sessioni collegate da un canale finto che ritarda, perde,
//! raddoppia e mescola i pacchetti, con due giocatori finti che seguono la palla. Alla fine lo
//! stato confermato di ciascuno deve essere quello di una partita giocata senza rete con gli
//! stessi comandi.

use paddws_core::{Bonus, Event, Input, Match, PaddleKind, Params, PlayerInput, Rng, Side, Special, TICK_HZ, Tuning};
use paddws_net::{Options, Session, setup_hash, state_hash, wire};

/// Tick di tempo vero tra due frame di un giocatore (60 frame al secondo).
const FRAME: u64 = TICK_HZ as u64 / 60;

/// Canale in un verso: i tempi sono in tick di tempo vero.
struct Link {
    rng: Rng,
    /// ritardo minimo e massimo
    delay: (u32, u32),
    /// pacchetti persi e raddoppiati, su cento
    loss: u32,
    dup: u32,
    queue: Vec<(u64, Vec<u8>)>,
}

impl Link {
    fn new(seed: u32, delay: (u32, u32), loss: u32, dup: u32) -> Self {
        Self {
            rng: Rng::new(seed),
            delay,
            loss,
            dup,
            queue: Vec::new(),
        }
    }

    fn send(&mut self, now: u64, packet: Vec<u8>) {
        if self.rng.below(100) < self.loss {
            return;
        }
        let copies = 1 + (self.rng.below(100) < self.dup) as usize;
        for _ in 0..copies {
            let delay = self.delay.0 + self.rng.below(self.delay.1 - self.delay.0 + 1);
            self.queue.push((now + delay as u64, packet.clone()));
        }
    }

    /// Pacchetti arrivati entro `now`: con ritardi diversi escono in un ordine diverso dall'invio.
    fn deliver(&mut self, now: u64) -> Vec<Vec<u8>> {
        let (ready, later) = std::mem::take(&mut self.queue).into_iter().partition(|(at, _)| *at <= now);
        self.queue = later;
        ready.into_iter().map(|(_, packet)| packet).collect()
    }
}

/// Giocatore finto: segue la palla con qualche errore, e ogni tanto scatta, spara, usa i bonus e
/// le mosse, o porta la racchetta a una posizione assoluta come con il touch.
struct Pilot {
    rng: Rng,
    held: PlayerInput,
    left: u32,
}

impl Pilot {
    fn new(seed: u32) -> Self {
        Self {
            rng: Rng::new(seed),
            held: PlayerInput::default(),
            left: 0,
        }
    }

    fn next(&mut self, game: &Match, side: Side) -> PlayerInput {
        if self.left == 0 {
            self.left = 4 + self.rng.below(40);
            let pad = &game.paddles[side as usize];
            let toward = (game.ball.y - pad.y).signum() as i8;
            self.held = PlayerInput {
                direction: if self.rng.below(100) < 80 { toward } else { self.rng.range(-1, 2) as i8 },
                fast: self.rng.below(4) == 0,
                fire: self.rng.below(8) == 0,
                top_offset: (self.rng.below(10) == 0).then(|| self.rng.range(0, 400)),
                ..PlayerInput::default()
            };
        }
        self.left -= 1;
        let mut input = self.held;
        match self.rng.below(600) {
            0..=5 => input.forward = true,
            6..=8 => input.select = true,
            9..=11 => input.activate = true,
            12 => input.special = Some(Special::Straight),
            13 => input.special = Some(Special::Rise),
            _ => {}
        }
        input
    }
}

struct Peer {
    session: Session,
    pilot: Pilot,
    /// tick di tempo vero del primo frame, e velocità dell'orologio (1 = giusto)
    start: u64,
    speed: f64,
    accumulator: f64,
    /// comandi letti a ogni tick andato avanti, in ordine
    fed: Vec<PlayerInput>,
    /// quante volte è stato dato ciascun evento (per bit)
    events: [u32; 16],
}

impl Peer {
    fn new(game: Match, side: Side, opts: Options, seed: u32) -> Self {
        Self {
            session: Session::new(game, side, opts),
            pilot: Pilot::new(seed),
            start: 0,
            speed: 1.0,
            accumulator: 0.0,
            fed: Vec::new(),
            events: [0; 16],
        }
    }

    /// Un frame: i pacchetti arrivati, i tick del frame, il pacchetto da mandare.
    fn frame(&mut self, incoming: Vec<Vec<u8>>) -> Vec<u8> {
        for packet in incoming {
            self.session.receive(&packet);
        }
        self.accumulator += FRAME as f64 * self.speed * self.session.rate();
        while self.accumulator >= 1.0 {
            self.accumulator -= 1.0;
            let events = if self.session.stalled() {
                // come nel gioco: il tempo in attesa non si recupera
                self.accumulator = 0.0;
                self.session.poll()
            } else {
                let input = self.pilot.next(self.session.game(), self.session.side());
                self.fed.push(input);
                self.session.tick(input)
            };
            for e in events.iter() {
                self.events[(e as u16).trailing_zeros() as usize] += 1;
            }
            // il punteggio a schermo è sempre quello confermato
            assert_eq!(self.session.game().score, self.session.confirmed().0.score);
        }
        self.session.packet()
    }

    /// Comandi del giocatore per tick di partita: quello letto al tick `n` vale `delay` tick dopo.
    fn inputs(&self, opts: Options) -> Vec<PlayerInput> {
        let skip = opts.preroll.saturating_sub(opts.delay) as usize;
        let pad = opts.delay.saturating_sub(opts.preroll) as usize;
        std::iter::repeat_n(PlayerInput::default(), pad)
            .chain(self.fed.iter().skip(skip).map(|&i| wire(i)))
            .collect()
    }
}

fn classic(seed: u32) -> Match {
    Match::new(Params::new(&Tuning::default()), 2, false, seed)
}

fn next(seed: u32) -> Match {
    let loadouts = [
        [Bonus::Teleport, Bonus::Smash, Bonus::Curve],
        [Bonus::Slow, Bonus::Ghost, Bonus::Steer],
    ];
    let kinds = [Some(PaddleKind::ALL[seed as usize % PaddleKind::COUNT]), Some(PaddleKind::ALL[(seed as usize / 7) % PaddleKind::COUNT])];
    let mut game = Match::new_next_paddles(Params::new(&Tuning::default()), loadouts, kinds, seed);
    game.set_super_moves(true);
    game
}

struct Run {
    peers: [Peer; 2],
    opts: Options,
    game: Match,
}

/// Gioca `seconds` secondi con i due canali dati, poi mezzo secondo con un canale perfetto perché
/// i due confermino tutto quello che hanno giocato.
fn play(game: Match, opts: Options, seconds: u64, mut links: [Link; 2], tweak: impl FnOnce(&mut [Peer; 2])) -> Run {
    let mut peers = [
        Peer::new(game.clone(), Side::Left, opts, 0xA11CE),
        Peer::new(game.clone(), Side::Right, opts, 0xB0B),
    ];
    tweak(&mut peers);
    let steps = seconds * TICK_HZ as u64;
    for now in 0..steps + TICK_HZ as u64 / 2 {
        if now == steps {
            for link in &mut links {
                (link.delay, link.loss, link.dup) = ((0, 0), 0, 0);
            }
        }
        for i in 0..2 {
            if now >= peers[i].start && (now - peers[i].start).is_multiple_of(FRAME) {
                // links[i] porta i pacchetti verso il giocatore i
                let incoming = links[i].deliver(now);
                let packet = peers[i].frame(incoming);
                links[1 - i].send(now, packet);
            }
        }
    }
    Run { peers, opts, game }
}

impl Run {
    /// La partita senza rete con i comandi dei due, per `ticks` tick, e gli eventi contati.
    fn reference(&self, ticks: i64) -> (Match, [u32; 16]) {
        let inputs = [self.peers[0].inputs(self.opts), self.peers[1].inputs(self.opts)];
        let mut game = self.game.clone();
        let mut events = [0; 16];
        assert!(inputs.iter().all(|i| i.len() >= ticks as usize), "mancano comandi fino al tick {ticks}");
        for (&left, &right) in inputs[0].iter().zip(&inputs[1]).take(ticks as usize) {
            let input = Input { players: [left, right] };
            for e in game.step(&input).iter() {
                events[(e as u16).trailing_zeros() as usize] += 1;
            }
        }
        (game, events)
    }

    /// Lo stato confermato di ciascuno è quello della partita senza rete, e i punti sono stati
    /// annunciati una volta sola. Rende i tick confermati dai due.
    fn check(&self) -> [i64; 2] {
        let score_bit = (Event::Score as u16).trailing_zeros() as usize;
        let mut ticks = [0; 2];
        for (i, peer) in self.peers.iter().enumerate() {
            assert_eq!(peer.session.desync(), None, "giocatore {i}: partite diverse");
            let (confirmed, tick) = peer.session.confirmed();
            let (reference, events) = self.reference(tick);
            assert!(*confirmed == reference, "giocatore {i}: stato confermato diverso al tick {tick}");
            assert_eq!(peer.events[score_bit], events[score_bit], "giocatore {i}: punti annunciati");
            assert_eq!(events[score_bit], (reference.score[0] + reference.score[1]) as u32);
            // gli altri eventi di più tick confermati insieme arrivano uniti (un bit per tipo):
            // contarli non ha senso, ma nessun tipo deve mancare del tutto
            for (bit, (&given, &real)) in peer.events.iter().zip(&events).enumerate() {
                assert!(given > 0 || real == 0, "giocatore {i}: evento {bit} mai dato su {real}");
            }
            ticks[i] = tick;
        }
        ticks
    }
}

#[test]
fn on_a_fast_link_nothing_is_predicted_wrong() {
    // 4-8 ms a tratta: i comandi arrivano prima di servire (ritardo locale 33 ms)
    let opts = Options::default();
    let links = [Link::new(1, (1, 2), 0, 0), Link::new(2, (1, 2), 0, 0)];
    let run = play(next(41), opts, 40, links, |_| {});
    let ticks = run.check();
    for (i, peer) in run.peers.iter().enumerate() {
        let stats = peer.session.stats();
        assert_eq!((stats.corrections, stats.stalls, stats.discarded), (0, 0, 0), "giocatore {i}: {stats:?}");
        // tutto confermato: gli eventi dati sono esattamente quelli della partita
        assert_eq!(peer.session.ahead(), 0);
        assert_eq!(peer.events, run.reference(ticks[i]).1);
        assert!(ticks[i] > 36 * TICK_HZ as i64, "giocatore {i}: solo {} tick", ticks[i]);
    }
    assert!(run.peers[0].session.confirmed().0.score.iter().sum::<u16>() > 3, "partita senza punti");
}

#[test]
fn a_typical_link_never_stops_the_match() {
    // 40-75 ms a tratta con il 2% di pacchetti persi e l'1% raddoppiati
    let opts = Options::default();
    for (seed, game) in [(7, classic(7)), (8, next(8)), (9, next(9))] {
        let links = [Link::new(seed, (10, 18), 2, 1), Link::new(seed + 100, (10, 18), 2, 1)];
        let run = play(game, opts, 60, links, |_| {});
        let ticks = run.check();
        for (i, peer) in run.peers.iter().enumerate() {
            let stats = peer.session.stats();
            eprintln!("canale tipico, seme {seed}, giocatore {i}: {} tick, {stats:?}", ticks[i]);
            assert_eq!(stats.stalls, 0, "giocatore {i}: {stats:?}");
            assert!(stats.max_ahead < 60, "giocatore {i}: {stats:?}");
            assert!(stats.corrections > 0, "giocatore {i}: con questo canale qualcosa si prevede");
            assert!(ticks[i] > 56 * TICK_HZ as i64);
        }
    }
}

#[test]
fn a_bad_link_slows_the_match_but_keeps_it_the_same() {
    // 125-330 ms a tratta, un pacchetto su cinque perso: la partita aspetta, ma resta una
    let opts = Options::default();
    let links = [Link::new(5, (30, 80), 20, 5), Link::new(6, (30, 80), 20, 5)];
    let run = play(next(77), opts, 60, links, |_| {});
    let ticks = run.check();
    for (i, peer) in run.peers.iter().enumerate() {
        let stats = peer.session.stats();
        eprintln!("canale cattivo, giocatore {i}: {} tick, {stats:?}", ticks[i]);
        assert!(stats.stalls > 0, "giocatore {i}: {stats:?}");
        assert!(stats.max_ahead <= opts.max_ahead, "giocatore {i}: {stats:?}");
        assert!(ticks[i] > 20 * TICK_HZ as i64, "giocatore {i}: solo {} tick", ticks[i]);
    }
}

#[test]
fn the_clocks_align_when_one_starts_late_and_runs_slow() {
    // il secondo parte 150 ms dopo e il suo orologio perde lo 0,5%
    let opts = Options::default();
    let links = [Link::new(11, (8, 12), 1, 0), Link::new(12, (8, 12), 1, 0)];
    let run = play(classic(3), opts, 60, links, |peers| {
        peers[1].start = 36;
        peers[1].speed = 0.995;
    });
    run.check();
    let [a, b] = [run.peers[0].session.now(), run.peers[1].session.now()];
    assert!((a - b).abs() <= 6, "orologi lontani: {a} e {b}");
    // senza allineamento il secondo sarebbe indietro di 36 + 72 tick
    assert!(a < 60 * TICK_HZ as i64 - 40, "il primo non ha rallentato: {a}");
    for peer in &run.peers {
        assert_eq!(peer.session.stats().stalls, 0, "{:?}", peer.session.stats());
    }
}

#[test]
fn different_matches_are_noticed() {
    let opts = Options::default();
    assert_ne!(setup_hash(&classic(1)), setup_hash(&classic(2)));
    assert_eq!(setup_hash(&next(5)), setup_hash(&next(5)));
    let mut peers = [
        Peer::new(classic(1), Side::Left, opts, 1),
        Peer::new(classic(2), Side::Right, opts, 2),
    ];
    let mut links = [Link::new(1, (4, 6), 0, 0), Link::new(2, (4, 6), 0, 0)];
    for now in 0..20 * TICK_HZ as u64 {
        for i in 0..2 {
            if now.is_multiple_of(FRAME) {
                let incoming = links[i].deliver(now);
                // senza i controlli di `Peer::frame` sul punteggio: qui le partite sono diverse
                for packet in incoming {
                    peers[i].session.receive(&packet);
                }
                for _ in 0..FRAME {
                    let input = peers[i].pilot.next(peers[i].session.game(), peers[i].session.side());
                    peers[i].session.tick(input);
                }
                let packet = peers[i].session.packet();
                links[1 - i].send(now, packet);
            }
        }
    }
    for peer in &peers {
        assert!(peer.session.desync().is_some());
    }
}

#[test]
fn broken_packets_are_discarded() {
    let opts = Options {
        preroll: 0,
        ..Options::default()
    };
    let mut a = Session::new(classic(1), Side::Left, opts);
    let mut b = Session::new(classic(1), Side::Right, opts);
    for i in 0..40 {
        a.tick(PlayerInput {
            direction: if i % 3 == 0 { 1 } else { -1 },
            top_offset: (i % 5 == 0).then_some(100_000),
            ..PlayerInput::default()
        });
    }
    let packet = a.packet();
    let mut rng = Rng::new(9);
    // tagliato, allungato, di un altro tipo, con un byte cambiato a caso, o rumore
    for cut in 0..packet.len() {
        b.receive(&packet[..cut]);
    }
    b.receive(&[packet.as_slice(), &[0]].concat());
    let mut other = packet.clone();
    other[0] = 9;
    b.receive(&other);
    for _ in 0..2000 {
        let mut noisy = packet.clone();
        let at = rng.below(noisy.len() as u32) as usize;
        noisy[at] ^= 1 << rng.below(8);
        b.receive(&noisy);
        let noise: Vec<u8> = (0..rng.below(64)).map(|_| rng.next_u32() as u8).collect();
        b.receive(&noise);
    }
    assert!(b.stats().discarded > packet.len() as u64);
    // una posizione fuori dai 16 bit arriva tagliata, uguale da tutte e due le parti
    let far = PlayerInput {
        top_offset: Some(100_000),
        direction: 5,
        ..PlayerInput::default()
    };
    assert_eq!(wire(far).top_offset, Some(i16::MAX as i32));
    assert_eq!(wire(far).direction, 1);
    assert_eq!(wire(wire(far)), wire(far));
}

#[test]
fn the_state_hash_sees_the_place_of_the_armed_bonus() {
    // il posto del bonus armato (`NextPlayer::armed_slot`) è stato del core: il rollback lo copia
    // con `Match` e l'impronta lo vede anche quando cambia solo lui
    let mut a = next(5);
    a.next.as_mut().unwrap().players[0].armed = Some(Bonus::Smash);
    let mut b = a.clone();
    assert_eq!(state_hash(&a), state_hash(&b));
    b.next.as_mut().unwrap().players[0].armed_slot = 2;
    assert_ne!(state_hash(&a), state_hash(&b));
}
