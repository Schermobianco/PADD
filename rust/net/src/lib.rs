//! Partita online di PADD WS.
//!
//! I due giocatori fanno girare lo stesso core deterministico e si scambiano solo i comandi
//! ([`PlayerInput`]), un pacchetto a frame su un canale che può perdere, ritardare e mescolare i
//! pacchetti. Nessun server in mezzo: chi trasporta i pacchetti (WebRTC nel browser) sta fuori da
//! questo crate, che vede solo byte in entrata ([`Session::receive`]) e in uscita
//! ([`Session::packet`]).
//!
//! - I comandi locali valgono [`Options::delay`] tick dopo essere stati letti: nel frattempo
//!   arrivano all'altro, che di solito li ha già quando gli servono.
//! - Lo stato **confermato** è quello calcolato con i comandi veri di tutti e due. Quando i
//!   comandi dell'altro tardano, lo stato **previsto** (quello a schermo) va avanti lo stesso,
//!   ripetendo l'ultimo comando noto dell'altro; all'arrivo dei comandi veri si riparte dal
//!   confermato e si ricalcola (`Match` si copia: non alloca).
//! - Un punto non si prevede mai: la previsione si ferma al tick prima, così il punteggio a
//!   schermo è sempre quello confermato.
//! - Gli eventi (suoni, effetti) si danno una volta sola per tick: alla prima previsione, e alla
//!   conferma quelli che la previsione non aveva.
//! - I due orologi si tengono allineati: chi è avanti rallenta ([`Session::rate`]).
//! - Ogni [`HASH_EVERY`] tick confermati i due si scambiano un'impronta dello stato: se differisce
//!   la partita non è più la stessa ([`Session::desync`]).

use std::collections::VecDeque;
use std::fmt::Write;

use paddws_core::{Event, Events, Input, Match, PlayerInput, Side, Special, TICK_HZ};

/// Versione del formato dei pacchetti: cambia quando cambia [`Session::packet`].
pub const PROTOCOL: u8 = 1;

/// Ogni quanti tick confermati si confronta l'impronta dello stato.
pub const HASH_EVERY: i64 = TICK_HZ as i64;

/// Byte di un comando nel pacchetto.
const INPUT_BYTES: usize = 4;
/// Intestazione del pacchetto: tipo, tick, vantaggio, conferma, primo tick, tick e impronta, serie.
const HEADER_BYTES: usize = 1 + 4 + 2 + 4 + 4 + 4 + 4 + 1;
/// Tipo del pacchetto dei comandi.
const KIND_INPUT: u8 = 1;
/// Serie di comandi uguali al massimo in un pacchetto (il resto va nel pacchetto dopo).
const MAX_RUNS: usize = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// tick tra la lettura di un comando locale e il tick in cui vale
    pub delay: u32,
    /// tick di cui lo stato previsto può superare quello confermato: oltre, la partita aspetta
    pub max_ahead: u32,
    /// tick prima del via (il conto alla rovescia): gli orologi si allineano qui
    pub preroll: u32,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            delay: TICK_HZ / 30,     // 33 ms
            max_ahead: TICK_HZ / 4,  // 250 ms
            preroll: 3 * TICK_HZ,    // 3 s
        }
    }
}

/// Numeri della sessione, per il banco e per la diagnosi a schermo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// tick calcolati in previsione (ogni tick previsto si ricalcola finché non è confermato)
    pub predicted_ticks: u64,
    /// tick previsti con un comando dell'altro diverso da quello vero
    pub corrections: u64,
    /// chiamate in cui la partita ha aspettato i comandi dell'altro
    pub stalls: u64,
    /// massimo distacco tra previsto e confermato, in tick
    pub max_ahead: u32,
    /// pacchetti ricevuti validi e scartati
    pub received: u64,
    pub discarded: u64,
}

pub struct Session {
    side: Side,
    opts: Options,
    /// prossimo tick da giocare; negativo nel conto alla rovescia
    now: i64,
    /// stato dopo i tick prima di `confirmed_tick`, con i comandi veri di tutti e due
    confirmed: Match,
    confirmed_tick: i64,
    /// stato a schermo, dopo i tick prima di `predicted_tick`
    predicted: Match,
    predicted_tick: i64,
    /// comandi locali dal tick `local_base`
    local: VecDeque<PlayerInput>,
    local_base: i64,
    /// comandi dell'altro dal tick `confirmed_tick`
    remote: VecDeque<PlayerInput>,
    /// ultimo comando vero dell'altro, da ripetere nella previsione
    last_remote: PlayerInput,
    /// eventi già dati dei tick da `confirmed_tick` (previsti)
    presented: VecDeque<Events>,
    /// quanti dei nostri comandi l'altro ha ricevuto (il suo prossimo tick atteso)
    peer_ack: i64,
    /// ultimo tick dell'altro visto, e il suo vantaggio su di noi come lo vede lui
    remote_now: i64,
    /// tick di cui siamo avanti rispetto all'altro (media mobile; negativo se indietro)
    skew: f32,
    /// impronte dei nostri stati confermati, e l'ultima ricevuta ancora da confrontare
    hashes: VecDeque<(i64, u32)>,
    remote_hash: Option<(i64, u32)>,
    desync: Option<i64>,
    stats: Stats,
}

impl Session {
    /// Sessione del giocatore di `side`, dalla partita `game` appena creata: i due devono
    /// partire dalla stessa partita (stessi parametri e stesso seme).
    pub fn new(game: Match, side: Side, opts: Options) -> Self {
        Self {
            side,
            opts,
            now: -(opts.preroll as i64),
            predicted: game.clone(),
            confirmed: game,
            confirmed_tick: 0,
            predicted_tick: 0,
            local: VecDeque::new(),
            local_base: 0,
            remote: VecDeque::new(),
            last_remote: PlayerInput::default(),
            presented: VecDeque::new(),
            peer_ack: 0,
            remote_now: -(opts.preroll as i64),
            skew: 0.0,
            hashes: VecDeque::new(),
            remote_hash: None,
            desync: None,
            stats: Stats::default(),
        }
    }

    pub fn side(&self) -> Side {
        self.side
    }

    /// Stato da disegnare.
    pub fn game(&self) -> &Match {
        &self.predicted
    }

    /// Stato confermato e quanti tick ha giocato.
    pub fn confirmed(&self) -> (&Match, i64) {
        (&self.confirmed, self.confirmed_tick)
    }

    /// Prossimo tick da giocare: negativo durante il conto alla rovescia.
    pub fn now(&self) -> i64 {
        self.now
    }

    /// Secondi che mancano al via (0 a partita iniziata).
    pub fn countdown(&self) -> f64 {
        (-self.now).max(0) as f64 / TICK_HZ as f64
    }

    /// Tick di distacco tra lo stato a schermo e quello confermato.
    pub fn ahead(&self) -> u32 {
        (self.now.max(0) - self.confirmed_tick).max(0) as u32
    }

    /// La partita aspetta i comandi dell'altro: [`Session::tick`] non andrebbe avanti.
    pub fn stalled(&self) -> bool {
        self.now >= 0 && self.now - self.confirmed_tick >= self.opts.max_ahead as i64
    }

    /// Scala del tempo per restare allineati all'altro: 1 di solito, meno di 1 se siamo avanti
    /// (chi è indietro non accelera: rallenta l'altro).
    pub fn rate(&self) -> f64 {
        if self.skew <= 1.0 {
            1.0
        } else {
            1.0 - (self.skew as f64 * 0.01).min(0.10)
        }
    }

    /// Tick di cui siamo avanti rispetto all'altro (negativo se indietro).
    pub fn skew(&self) -> f32 {
        self.skew
    }

    /// Tick confermato a cui le due partite sono risultate diverse.
    pub fn desync(&self) -> Option<i64> {
        self.desync
    }

    pub fn stats(&self) -> Stats {
        self.stats
    }

    fn local_end(&self) -> i64 {
        self.local_base + self.local.len() as i64
    }

    fn remote_end(&self) -> i64 {
        self.confirmed_tick + self.remote.len() as i64
    }

    /// Un tick: `local` sono i comandi letti adesso (varranno tra [`Options::delay`] tick).
    /// Rende gli eventi da far sentire e vedere: quelli del tick nuovo e quelli dei tick appena
    /// confermati che la previsione non aveva dato, uniti (un evento dello stesso tipo in due
    /// tick conta una volta; di punti ce n'è al massimo uno, perché tra due punti passa più
    /// tempo di [`Options::max_ahead`]). Se la partita aspetta ([`Session::stalled`]) non va
    /// avanti e `local` si perde: in quel caso chiamare [`Session::poll`].
    pub fn tick(&mut self, local: PlayerInput) -> Events {
        if self.stalled() {
            return self.poll();
        }
        let target = self.now + self.opts.delay as i64;
        if target >= 0 {
            // con un conto alla rovescia più corto del ritardo i primi tick restano senza comandi
            while self.local_end() < target {
                self.local.push_back(PlayerInput::default());
            }
            // lo stesso comando che arriva all'altro (`encode`)
            self.local.push_back(wire(local));
        }
        self.now += 1;
        self.advance()
    }

    /// Senza andare avanti: conferma quello che si può con i comandi arrivati e rende gli eventi.
    pub fn poll(&mut self) -> Events {
        if self.stalled() {
            self.stats.stalls += 1;
        }
        self.advance()
    }

    fn input(&self, local: PlayerInput, remote: PlayerInput) -> Input {
        let mut input = Input::default();
        input.players[self.side as usize] = local;
        input.players[self.side.opponent() as usize] = remote;
        input
    }

    fn advance(&mut self) -> Events {
        let mut out = Events::default();
        // 1. conferma: tutti i tick di cui ci sono i comandi veri, fino ad adesso
        let limit = self.now.min(self.remote_end()).min(self.local_end());
        while self.confirmed_tick < limit {
            let local = self.local[(self.confirmed_tick - self.local_base) as usize];
            let remote = self.remote.pop_front().expect("comando dell'altro");
            let guess = held(self.last_remote);
            self.last_remote = remote;
            let events = self.confirmed.step(&self.input(local, remote));
            self.confirmed_tick += 1;
            // eventi che la previsione non aveva dato (tutti, se il tick non era stato previsto)
            let shown = self.presented.pop_front();
            if shown.is_some() && remote != guess {
                self.stats.corrections += 1;
            }
            let shown = shown.unwrap_or_default();
            for e in events.iter().filter(|&e| !shown.has(e)) {
                out.add(e);
            }
            if self.confirmed_tick % HASH_EVERY == 0 {
                self.hashes.push_back((self.confirmed_tick, state_hash(&self.confirmed)));
                if self.hashes.len() > 8 {
                    self.hashes.pop_front();
                }
                self.check_hash();
            }
        }
        while self.local_base < self.confirmed_tick.min(self.peer_ack) {
            self.local.pop_front();
            self.local_base += 1;
        }
        // 2. previsione: dal confermato fino ad adesso, ripetendo l'ultimo comando dell'altro
        self.predicted = self.confirmed.clone();
        self.predicted_tick = self.confirmed_tick;
        let remote = held(self.last_remote);
        let mut n = 0;
        while self.predicted_tick < self.now {
            let local = self.local[(self.predicted_tick - self.local_base) as usize];
            let before = self.predicted.clone();
            let events = self.predicted.step(&self.input(local, remote));
            if events.has(Event::Score) {
                // un punto si vede solo confermato
                self.predicted = before;
                break;
            }
            self.stats.predicted_ticks += 1;
            if n == self.presented.len() {
                self.presented.push_back(events);
                for e in events.iter() {
                    out.add(e);
                }
            }
            n += 1;
            self.predicted_tick += 1;
        }
        self.stats.max_ahead = self.stats.max_ahead.max(self.ahead());
        out
    }

    fn check_hash(&mut self) {
        let Some((tick, theirs)) = self.remote_hash else {
            return;
        };
        if let Some(&(_, ours)) = self.hashes.iter().find(|(t, _)| *t == tick) {
            if ours != theirs && self.desync.is_none() {
                self.desync = Some(tick);
            }
            self.remote_hash = None;
        }
    }

    /// Pacchetto da mandare all'altro (uno a frame): i comandi locali che non ha ancora
    /// ricevuto, a serie di comandi uguali, e l'impronta dell'ultimo stato confermato.
    pub fn packet(&self) -> Vec<u8> {
        let first = self.peer_ack.max(self.local_base).min(self.local_end());
        let (hash_tick, hash) = self.hashes.back().copied().unwrap_or((0, 0));
        let mut out = Vec::with_capacity(HEADER_BYTES + 16 * (1 + INPUT_BYTES));
        out.push(KIND_INPUT);
        out.extend_from_slice(&(self.now as i32).to_le_bytes());
        let advantage = (self.now - self.remote_now).clamp(i16::MIN as i64, i16::MAX as i64) as i16;
        out.extend_from_slice(&advantage.to_le_bytes());
        out.extend_from_slice(&(self.remote_end() as i32).to_le_bytes());
        out.extend_from_slice(&(first as i32).to_le_bytes());
        out.extend_from_slice(&(hash_tick as i32).to_le_bytes());
        out.extend_from_slice(&hash.to_le_bytes());
        let runs_at = out.len();
        out.push(0);
        let mut runs = 0;
        let mut iter = self.local.iter().skip((first - self.local_base) as usize).peekable();
        while let Some(&input) = iter.next() {
            if runs == MAX_RUNS {
                break;
            }
            let mut run = 1u8;
            while run < u8::MAX && iter.peek().is_some_and(|&&next| next == input) {
                iter.next();
                run += 1;
            }
            out.push(run);
            out.extend_from_slice(&encode(input));
            runs += 1;
        }
        out[runs_at] = runs as u8;
        out
    }

    /// Pacchetto arrivato dall'altro. Quelli rovinati o di un altro formato si scartano.
    pub fn receive(&mut self, bytes: &[u8]) {
        if self.parse(bytes).is_none() {
            self.stats.discarded += 1;
        } else {
            self.stats.received += 1;
        }
    }

    fn parse(&mut self, bytes: &[u8]) -> Option<()> {
        let mut r = Reader(bytes);
        if r.u8()? != KIND_INPUT {
            return None;
        }
        let now = r.i32()? as i64;
        let advantage = r.i16()?;
        let ack = r.i32()? as i64;
        let first = r.i32()? as i64;
        let hash_tick = r.i32()? as i64;
        let hash = r.u32()?;
        let runs = r.u8()? as usize;
        if first < 0 || ack < 0 || r.0.len() != runs * (1 + INPUT_BYTES) {
            return None;
        }
        let mut inputs = Vec::with_capacity(runs);
        for _ in 0..runs {
            inputs.push((r.u8()?, decode(r.take::<INPUT_BYTES>()?)?));
        }
        // i comandi: solo quelli nuovi, in fila (un pacchetto vecchio o doppio non aggiunge nulla)
        let mut tick = first;
        for (run, input) in inputs {
            for _ in 0..run {
                if tick == self.remote_end() {
                    self.remote.push_back(input);
                }
                tick += 1;
            }
        }
        self.peer_ack = self.peer_ack.max(ack.min(self.local_end()));
        // orologi: un pacchetto arrivato fuori ordine non conta
        if now >= self.remote_now {
            self.remote_now = now;
            let sample = ((self.now - now) as f32 - advantage as f32) / 2.0;
            self.skew += (sample - self.skew) * 0.1;
        }
        if hash_tick > 0 && self.remote_hash.is_none_or(|(t, _)| hash_tick > t) {
            self.remote_hash = Some((hash_tick, hash));
            self.check_hash();
        }
        Some(())
    }
}

/// Il comando dell'altro ripetuto nella previsione: resta quello che si tiene premuto, non quello
/// che vale per un solo tick.
fn held(input: PlayerInput) -> PlayerInput {
    PlayerInput {
        forward: false,
        select: false,
        activate: false,
        special: None,
        ..input
    }
}

/// Un comando in quattro byte: bit del primo (direzione 0-1, fast 2, forward 3, select 4,
/// activate 5, fire 6, posizione assoluta presente 7), mossa speciale, posizione assoluta a 16 bit.
fn encode(input: PlayerInput) -> [u8; INPUT_BYTES] {
    let direction = match input.direction.signum() {
        1 => 1,
        -1 => 2,
        _ => 0,
    };
    let flags = direction
        | (input.fast as u8) << 2
        | (input.forward as u8) << 3
        | (input.select as u8) << 4
        | (input.activate as u8) << 5
        | (input.fire as u8) << 6
        | (input.top_offset.is_some() as u8) << 7;
    let special = input.special.map_or(0, |s| s as u8);
    let offset = input.top_offset.unwrap_or(0).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    let [lo, hi] = offset.to_le_bytes();
    [flags, special, lo, hi]
}

fn decode([flags, special, lo, hi]: [u8; INPUT_BYTES]) -> Option<PlayerInput> {
    let direction = match flags & 3 {
        0 => 0,
        1 => 1,
        2 => -1,
        _ => return None,
    };
    let special = match special {
        0 => None,
        1 => Some(Special::Straight),
        2 => Some(Special::Rise),
        _ => return None,
    };
    Some(PlayerInput {
        direction,
        fast: flags & 4 != 0,
        forward: flags & 8 != 0,
        select: flags & 16 != 0,
        activate: flags & 32 != 0,
        fire: flags & 64 != 0,
        top_offset: (flags & 128 != 0).then(|| i16::from_le_bytes([lo, hi]) as i32),
        special,
    })
}

/// Il comando come arriva all'altro: la posizione assoluta sta in 16 bit e la direzione vale
/// solo per il segno. Le due partite devono usare lo stesso.
pub fn wire(input: PlayerInput) -> PlayerInput {
    decode(encode(input)).expect("comando codificato")
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*head)
    }

    fn u8(&mut self) -> Option<u8> {
        self.take::<1>().map(|[b]| b)
    }

    fn i16(&mut self) -> Option<i16> {
        self.take().map(i16::from_le_bytes)
    }

    fn i32(&mut self) -> Option<i32> {
        self.take().map(i32::from_le_bytes)
    }

    fn u32(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }
}

/// FNV-1a a 32 bit su quello che ci si scrive.
struct Fnv(u32);

impl Fnv {
    fn new() -> Self {
        Self(2_166_136_261)
    }
}

impl Write for Fnv {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for b in s.bytes() {
            self.0 = (self.0 ^ b as u32).wrapping_mul(16_777_619);
        }
        Ok(())
    }
}

/// Impronta dello stato di una partita, sulla sua descrizione: due partite uguali hanno la stessa
/// impronta su qualsiasi macchina, perché nello stato ci sono solo interi. I parametri non ci
/// sono: non cambiano durante la partita, basta [`setup_hash`] all'inizio.
pub fn state_hash(game: &Match) -> u32 {
    let mut h = Fnv::new();
    let _ = write!(
        h,
        "{:?}{:?}{:?}{:?}{:?}{:?}{:?}",
        game.paddles, game.ball, game.score, game.serve_timer, game.tick, game.rng, game.next
    );
    h.0
}

/// Impronta di una partita con i suoi parametri: i due la confrontano prima di cominciare.
pub fn setup_hash(game: &Match) -> u32 {
    let mut h = Fnv::new();
    let _ = write!(h, "{game:?}");
    h.0
}
