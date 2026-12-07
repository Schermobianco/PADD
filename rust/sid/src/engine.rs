//! Musica in tempo reale: il player (`player`) che pilota il SID (`chip`), con l'uscita
//! ricampionata alla frequenza del dispositivo audio.
//!
//! Regole di tempo (da replicare uguali sul MiSTer e sul C64):
//!
//! - **Normale**: un passo del player ogni 20.000 cicli del SID a 1 MHz (50 Hz).
//! - **Match point** (`set_fast`): un passo ogni 16.000 cicli (62,5 Hz, tempo ×1,25), con le note
//!   alla stessa altezza. Nel MiSTer il divisore del frame del player conta fino a 319.999 invece
//!   di 399.999 (a 20 MHz); dove il player è legato al frame da 50 Hz (C64) si fanno 5 passi ogni
//!   4 frame, meglio con il passo in più a metà frame: stessa sequenza di scritture.
//! - **Rallentata** (`set_slow`, bullet time): come gli effetti rallentati del MiSTer (`fx_slow`),
//!   i canali della canzone sono serviti un passo su due e scrivono le frequenze dimezzate; al
//!   cambio, al passo dopo, le frequenze dei canali attivi della canzone si riscrivono subito
//!   (vedi `player`). Si somma al match point: un passo su due di quelli da 62,5 Hz.
//!
//! L'arpeggio avanza a ogni passo, come nel player Verilog. Gli effetti (`effect`, sulla voce 3)
//! hanno il loro passo, sempre a 50 Hz come nel MiSTer, anche al match point.
//!
//! Voci "da SID" (`voice`), come in pong_sid.v: il nome dell'avversario (`say`) prende il SID con
//! il trucco di $D418, e intanto le scritture del player si saltano (la canzone continua a contare)
//! e gli effetti del SID (`effect`) aspettano la fine. Volumi (`set_volume`, `set_fx_volume`) come i
//! guadagni per voce del MiSTer: voci 1 e 2 della musica, la 3 degli effetti mentre ne suona uno; con il
//! nome dell'avversario le voci 2 e 3, che ne danno il DC, degli effetti. Gli eventi delle voci cadono
//! al ciclo giusto anche dentro un campione d'uscita.
//!
//! Secondo SID (`sid2`), sommato all'uscita come nel core: le voci di partita (`call`, `call_name`) con
//! lo stesso trucco di $D418 (musica ed effetti del primo continuano; una voce nuova interrompe quella
//! in corso) e il boato del pubblico a ogni punto (`crowd`, `roar`), un passo ogni millisecondo. Mentre
//! una voce di partita ha il chip, il boato conta ma non scrive. Tutte le sue voci hanno il volume degli
//! effetti.
//!
//! Ricampionamento: ogni campione d'uscita è la media dei cicli del SID che copre (22 o 23 a
//! 44,1 kHz), come la registrazione del core simulato (`mister/sim/sid/render.cpp`): un filtro
//! anti-aliasing semplice, e lo stesso suono delle registrazioni. I passi del player cadono sul
//! confine del campione (al più 23 microsecondi di scarto, senza deriva).
//!
//! Oscilloscopi (`set_scope`, `scope`): con la richiesta accesa, per ogni campione d'uscita si
//! tiene anche l'uscita di ciascuna delle tre voci (`Sid::take_voice_out`), in un buffer
//! circolare per voce. Solo lettura: le scritture del player e il suono restano gli stessi.

use crate::chip::{CLOCK_HZ, Sid};
use crate::player::Player;
use crate::roar::{ROAR_STEP_CYCLES, Roar};
use crate::rom::Rom;
use crate::voice::{Call, NameVoice, VoiceRom};

/// Cicli del SID per passo del player: 50 Hz.
pub const STEP_CYCLES: u32 = 20_000;
/// Al match point: 62,5 Hz, tempo ×1,25.
pub const FAST_STEP_CYCLES: u32 = 16_000;
/// Uscita a 16 bit del SID in [-1, 1].
const SCALE: f32 = 1.0 / 32768.0;

/// Campioni tenuti per voce dagli oscilloscopi (`Scope`): circa 370 ms a 44,1 kHz.
pub const SCOPE_LEN: usize = 1 << 14;

/// Ultimi `SCOPE_LEN` campioni d'uscita di ogni voce, nella scala dell'uscita (volume compreso).
#[derive(Clone, Debug)]
pub struct Scope {
    voices: [Vec<f32>; 3],
    /// campioni scritti dall'accensione
    written: u64,
}

impl Scope {
    fn new() -> Scope {
        Scope {
            voices: std::array::from_fn(|_| vec![0.0; SCOPE_LEN]),
            written: 0,
        }
    }

    fn push(&mut self, out: [f32; 3]) {
        let i = (self.written % SCOPE_LEN as u64) as usize;
        for (v, s) in self.voices.iter_mut().zip(out) {
            v[i] = s;
        }
        self.written += 1;
    }

    /// Campioni scritti dall'accensione dell'oscilloscopio.
    pub fn written(&self) -> u64 {
        self.written
    }

    /// Campione numero `i` (contato dall'accensione) della voce `voice` (0-2): 0 se non c'è più o
    /// non c'è ancora.
    pub fn sample(&self, voice: usize, i: u64) -> f32 {
        if i >= self.written || i + (SCOPE_LEN as u64) < self.written {
            return 0.0;
        }
        self.voices[voice][(i % SCOPE_LEN as u64) as usize]
    }
}

/// Volume come guadagno di una voce del SID (256 = 1).
fn gain(volume: f32) -> u32 {
    (volume.max(0.0) * 256.0).round() as u32
}

/// Il SID con il suo player e il ricampionatore.
#[derive(Clone, Debug)]
pub struct Music {
    player: Player,
    sid: Sid,
    rate: u32,
    /// resto dei cicli del SID per campione (in unità di 1/rate)
    frac: u32,
    /// cicli del SID al prossimo passo della canzone e degli effetti
    until_step: i64,
    until_fx: i64,
    fast: bool,
    volume: f32,
    fx_volume: f32,
    voices: VoiceRom,
    name: NameVoice,
    /// effetto chiesto mentre il nome dell'avversario ha il SID: parte alla fine
    pending_fx: Option<(u16, bool)>,
    /// passi fatti (per le prove)
    steps: u64,
    /// oscilloscopi delle voci, se richiesti
    scope: Option<Box<Scope>>,
    /// campioni prodotti
    samples: u64,
    /// gate della voce 1 (il basso) acceso, e i campioni delle note nuove non ancora ritirate
    bass_gate: bool,
    bass_notes: Vec<u64>,
    /// il secondo SID, con il boato del pubblico (`roar`) e i cicli al suo prossimo passo, e le voci
    /// di partita con il trucco di $D418 (`call2`), che intanto hanno il chip
    sid2: Sid,
    roar: Roar,
    until_roar: i64,
    call2: NameVoice,
}

impl Music {
    /// Musica con la ROM inclusa, uscita a `rate` Hz.
    pub fn new(rate: u32) -> Music {
        Music::with_rom(Rom::builtin(), rate)
    }

    pub fn with_rom(rom: Rom, rate: u32) -> Music {
        Music {
            player: Player::new(rom),
            sid: Sid::new(),
            rate: rate.max(1),
            frac: 0,
            until_step: 0,
            until_fx: 0,
            fast: false,
            volume: 1.0,
            fx_volume: 1.0,
            voices: VoiceRom::builtin(),
            name: NameVoice::default(),
            pending_fx: None,
            steps: 0,
            scope: None,
            samples: 0,
            bass_gate: false,
            bass_notes: Vec::new(),
            sid2: Sid::new(),
            roar: Roar::new(),
            until_roar: 0,
            call2: NameVoice::default(),
        }
    }

    /// Campioni prodotti da quando esiste la musica.
    pub fn samples(&self) -> u64 {
        self.samples
    }

    /// Ritira in `out` i campioni (da `samples`) in cui è partita una nota del basso (gate della voce 1
    /// che si accende) dall'ultima volta: il gioco ci aggancia l'impulso della griglia delle
    /// schermate prima della partita, come il core MiSTer fa con il suo player.
    pub fn take_bass_notes(&mut self, out: &mut Vec<u64>) {
        out.append(&mut self.bass_notes);
    }

    /// Accende o spegne gli oscilloscopi delle voci (`scope`): accesi riprendono da capo.
    pub fn set_scope(&mut self, on: bool) {
        if on != self.scope.is_some() {
            self.scope = on.then(|| Box::new(Scope::new()));
        }
    }

    /// Gli oscilloscopi delle voci, se accesi.
    pub fn scope(&self) -> Option<&Scope> {
        self.scope.as_deref()
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    pub fn rom(&self) -> &Rom {
        self.player.rom()
    }

    /// Canzone (da 1; 0 = silenzio, con il rilascio delle note): riparte da capo al prossimo passo
    /// se cambia.
    pub fn set_song(&mut self, song: u8) {
        self.player.set_song(song);
    }

    pub fn song(&self) -> u8 {
        self.player.song()
    }

    /// Match point: tempo ×1,25, note alla stessa altezza. Vale dal passo dopo quello già in
    /// attesa.
    pub fn set_fast(&mut self, on: bool) {
        self.fast = on;
    }

    /// Bullet time: un passo su due, un'ottava sotto.
    pub fn set_slow(&mut self, on: bool) {
        self.player.set_slow(on);
    }

    /// Volume della musica (1 = il livello delle registrazioni del core simulato).
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume;
        self.update_gains();
    }

    /// Volume degli effetti del SID e delle voci "da SID" (1 = come nel core simulato).
    pub fn set_fx_volume(&mut self, volume: f32) {
        self.fx_volume = volume;
        self.update_gains();
    }

    /// Effetto del SID sulla voce 3 per gli eventi del frame (bit come in `player::effect_of`: ne
    /// suona uno, per priorità, e interrompe quello in corso); con `slow` a metà velocità (bullet
    /// time). Mentre il nome dell'avversario ha il SID aspetta la fine.
    pub fn effect(&mut self, events: u16, slow: bool) {
        if self.name.on() {
            self.pending_fx = Some((events, slow));
            return;
        }
        let sid = &mut self.sid;
        self.player.effect(events, slow, &mut |r, v| sid.write(r, v));
        self.update_gains();
    }

    /// CHALLENGE: il nome dell'avversario `id` (`PaddleKind`) detto dal SID con il trucco di
    /// $D418; niente se la voce di prima ha ancora il SID.
    pub fn say(&mut self, id: u8) {
        let sid = &mut self.sid;
        self.name.start(&self.voices, id, &mut |r, v| sid.write(r, v));
        if self.name.on() {
            self.player.voice_has_sid();
        }
        self.update_gains();
    }

    /// Fine della presentazione: il nome dell'avversario si ferma (il DC scende con il rilascio).
    pub fn stop_voice(&mut self) {
        let sid = &mut self.sid;
        self.name.stop(&mut |r, v| sid.write(r, v));
    }

    /// Il nome dell'avversario ha il SID (anche durante attacco e rilascio del DC).
    pub fn voice_on(&self) -> bool {
        self.name.on()
    }

    /// Voce di partita sul secondo SID: interrompe quella in corso.
    pub fn call(&mut self, call: Call) {
        let id = self.voices.call_id(call);
        self.call_id(id);
    }

    /// Voce di partita `id` della ROM delle voci: sul secondo SID, sopra quella in corso; il boato
    /// intanto tace e poi riprende.
    fn call_id(&mut self, id: u8) {
        let sid2 = &mut self.sid2;
        self.call2.restart(&self.voices, id, &mut |r, v| sid2.write(r, v));
        self.roar.lost_chip();
    }

    /// Un punto con le tribune: il boato del pubblico sul secondo SID, al volume degli effetti.
    pub fn crowd(&mut self) {
        self.roar.trigger();
    }

    /// Il nome della racchetta `id` (`PaddleKind`) sul secondo SID come le voci di partita: la musica
    /// continua. Interrompe la voce di partita in corso.
    pub fn call_name(&mut self, id: u8) {
        self.call_id(id);
    }

    pub fn voices(&self) -> &VoiceRom {
        &self.voices
    }

    /// Guadagni delle voci del SID, come `gain_1`-`gain_3` di pong_sid.v.
    fn update_gains(&mut self) {
        let (music, fx) = (gain(self.volume), gain(self.fx_volume));
        let name = self.name.on();
        let third = if name || self.player.effect_playing() { fx } else { music };
        self.sid.set_gains([music, if name { fx } else { music }, third]);
        self.sid2.set_gains([fx; 3]);
    }

    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Prossimo campione d'uscita.
    #[inline]
    fn next(&mut self) -> f32 {
        self.samples += 1;
        self.frac += CLOCK_HZ;
        let n = self.frac / self.rate;
        self.frac %= self.rate;
        let (song, fx) = (self.until_step <= 0, self.until_fx <= 0);
        if song || fx {
            // con il nome dell'avversario il player conta ma non scrive
            let (sid, name) = (&mut self.sid, self.name.on());
            let (gate, notes, now) = (&mut self.bass_gate, &mut self.bass_notes, self.samples);
            self.player.step(song, fx, &mut |r, v| {
                if !name {
                    // controllo della voce 1: il gate che si accende è una nota del basso
                    if r == 4 {
                        let on = v & 1 != 0;
                        if on && !*gate && notes.len() < 64 {
                            notes.push(now);
                        }
                        *gate = on;
                    }
                    sid.write(r, v)
                }
            });
            if name {
                self.player.voice_has_sid();
            }
            self.update_gains();
            if song {
                self.steps += 1;
                self.until_step += if self.fast { FAST_STEP_CYCLES } else { STEP_CYCLES } as i64;
            }
            if fx {
                self.until_fx += STEP_CYCLES as i64;
            }
        }
        if self.until_roar <= 0 {
            let sid2 = &mut self.sid2;
            self.roar.step(!self.call2.on(), &mut |r, v| sid2.write(r, v));
            self.until_roar += ROAR_STEP_CYCLES as i64;
        }
        self.until_step -= n as i64;
        self.until_fx -= n as i64;
        self.until_roar -= n as i64;
        if n == 0 {
            return 0.0;
        }
        // l'uscita di ogni voce si somma dal campione prima
        self.sid.take_voice_out();
        // i cicli del campione, spezzati agli eventi delle voci
        let (mut left, mut sum) = (n, 0i64);
        while left > 0 {
            let k = left.min(self.name.until()).min(self.call2.until());
            sum += self.sid.clock(k) + self.sid2.clock(k);
            left -= k;
            let was = self.name.on();
            let sid = &mut self.sid;
            self.name.advance(k, &self.voices, &mut |r, v| sid.write(r, v));
            let sid2 = &mut self.sid2;
            self.call2.advance(k, &self.voices, &mut |r, v| sid2.write(r, v));
            if was && !self.name.on() {
                self.update_gains();
                if let Some((events, slow)) = self.pending_fx.take() {
                    self.effect(events, slow);
                }
            }
        }
        if let Some(scope) = &mut self.scope {
            let out = self.sid.take_voice_out();
            scope.push(out.map(|v| v as f32 * SCALE / n as f32));
        }
        sum as f32 * SCALE / n as f32
    }

    /// Campioni mono in `out`.
    pub fn render(&mut self, out: &mut [f32]) {
        for s in out {
            *s = self.next();
        }
    }

    /// Somma i campioni a un buffer stereo interleaved (sinistro, destro).
    pub fn mix_stereo(&mut self, out: &mut [f32]) {
        for [left, right] in out.as_chunks_mut::<2>().0 {
            let s = self.next();
            *left += s;
            *right += s;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
    }

    /// Il basso della canzone del titolo (canzone 1) fa una croma ogni 12 passi a 50 Hz, cioè una nota
    /// ogni 0,24 s (in PADD 77 ogni 14 passi, 0,28 s: cassa, basso e rullante a crome):
    /// `take_bass_notes` le dà tutte, nei campioni giusti, e senza musica non dà niente.
    #[test]
    fn le_note_del_basso_battono_il_tempo() {
        let (eighth, count) = if cfg!(feature = "padd77") { (0.28, 34..=37) } else { (0.24, 40..=43) };
        let mut m = Music::new(44_100);
        let mut buf = vec![0.0; 44_100];
        let mut notes = Vec::new();
        m.render(&mut buf);
        m.take_bass_notes(&mut notes);
        assert!(notes.is_empty(), "senza canzone: {notes:?}");
        m.set_song(1);
        for _ in 0..10 {
            m.render(&mut buf);
        }
        m.take_bass_notes(&mut notes);
        assert!(count.contains(&notes.len()), "{} note in 10 s", notes.len());
        for w in notes.windows(2) {
            let gap = (w[1] - w[0]) as f64 / 44_100.0;
            assert!((gap - eighth).abs() < 0.02, "distanza {gap} s");
        }
        assert!(notes.iter().all(|&s| s <= m.samples()));
    }

    #[test]
    fn suona_e_tace() {
        let mut m = Music::new(44_100);
        m.set_song(1);
        let mut buf = vec![0.0; 44_100];
        m.render(&mut buf);
        assert!(rms(&buf) > 0.05, "{}", rms(&buf));
        assert!(buf.iter().all(|s| s.abs() <= 1.0));
        // 50 passi al secondo
        assert_eq!(m.steps(), 50);
        // silenzio: le note si rilasciano e l'uscita va a zero
        m.set_song(0);
        m.render(&mut buf);
        let tail = &buf[buf.len() - 4410..];
        assert!(rms(tail) < 1e-3, "{}", rms(tail));
    }

    /// Nome dell'avversario: il DC delle voci 2 e 3 a volume 8 (circa un quarto della scala), i
    /// campioni sopra, poi il SID torna al player e in silenzio; la canzone intanto non scrive.
    #[test]
    fn nome_dell_avversario() {
        let rate = 44_100;
        let at = |s: f64| (s * rate as f64) as usize;
        let mut m = Music::new(rate);
        m.set_song(2);
        let mut buf = vec![0.0; at(0.43)];
        m.render(&mut buf);
        m.say(2);
        assert!(m.voice_on());
        let mut buf = vec![0.0; at(m.voices().seconds(2) + 0.2)];
        m.render(&mut buf);
        let play = &buf[at(0.1)..at(0.3)];
        let mean = play.iter().sum::<f32>() / play.len() as f32;
        let dev = rms(&play.iter().map(|s| s - mean).collect::<Vec<_>>());
        assert!((0.15..0.35).contains(&mean), "{mean}");
        assert!(dev > 0.01, "{dev}");
        assert!(!m.voice_on());
        // musica ferma (canzone 0): dopo il rilascio tutto tace
        m.set_song(0);
        let mut buf = vec![0.0; at(0.5)];
        m.render(&mut buf);
        assert!(rms(&buf[at(0.4)..]) < 1e-3, "{}", rms(&buf[at(0.4)..]));
    }

    /// Al match point la canzone accelera ma gli effetti restano a 50 Hz, come nel MiSTer: senza
    /// canzone l'effetto del punto suona identico.
    #[test]
    fn effetti_a_50_hz_al_match_point() {
        let render = |fast: bool| {
            let mut m = Music::new(44_100);
            m.set_fast(fast);
            m.effect(1 << 3, false);
            let mut buf = vec![0.0; 44_100];
            m.render(&mut buf);
            buf
        };
        let (normal, fast) = (render(false), render(true));
        assert!(rms(&normal) > 0.01);
        assert_eq!(normal, fast);
    }

    /// Voce di partita sul secondo SID: suona, e segue il volume degli effetti.
    #[test]
    fn voce_di_partita() {
        let mut m = Music::new(44_100);
        m.call(Call::Go);
        let mut a = vec![0.0; 4410 * 3];
        m.render(&mut a);
        assert!(rms(&a) > 0.02, "{}", rms(&a));
        let mut m = Music::new(44_100);
        m.set_fx_volume(0.25);
        m.call(Call::Go);
        let mut b = vec![0.0; 4410 * 3];
        m.render(&mut b);
        assert!((rms(&b) / rms(&a) - 0.25).abs() < 1e-3);
    }

    /// Oscilloscopi: il suono resta identico, e in una canzone senza filtro le tre voci sommate
    /// danno l'uscita.
    #[test]
    fn oscilloscopi_delle_voci() {
        let render = |scope: bool| {
            let mut m = Music::new(44_100);
            m.set_scope(scope);
            m.set_song(7);
            let mut buf = vec![0.0; 22_050];
            m.render(&mut buf);
            (buf, m)
        };
        let ((plain, _), (seen, m)) = (render(false), render(true));
        assert_eq!(plain, seen);
        let scope = m.scope().unwrap();
        assert_eq!(scope.written(), 22_050);
        let n = scope.written();
        let mut err = 0.0f32;
        let mut voices = [0.0f32; 3];
        for i in n - 4410..n {
            let sum: f32 = (0..3).map(|v| scope.sample(v, i)).sum();
            err = err.max((sum - seen[i as usize]).abs());
            for (v, e) in voices.iter_mut().enumerate() {
                *e = e.max(scope.sample(v, i).abs());
            }
        }
        assert!(err < 1e-4, "{err}");
        assert!(voices.iter().filter(|&&e| e > 0.01).count() >= 2, "{voices:?}");
        // fuori dal buffer: zero
        assert_eq!(scope.sample(0, n), 0.0);
        assert_eq!(scope.sample(0, n - SCOPE_LEN as u64 - 1), 0.0);
    }

    /// Match point: 62,5 passi al secondo; rallentata: i canali della canzone a metà.
    #[test]
    fn tempi() {
        let mut m = Music::new(48_000);
        m.set_song(7);
        m.set_fast(true);
        let mut buf = vec![0.0; 48_000];
        m.render(&mut buf);
        assert_eq!(m.steps(), 63); // il primo passo è al campione 0
        let mut normal = Music::new(48_000);
        normal.set_song(7);
        let mut slow = Music::new(48_000);
        slow.set_song(7);
        slow.set_slow(true);
        let (mut a, mut b) = (vec![0.0; 9600], vec![0.0; 9600]);
        normal.render(&mut a);
        slow.render(&mut b);
        // un'ottava sotto: il numero di passaggi per lo zero si dimezza circa
        let crossings = |x: &[f32]| x.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count();
        let (ca, cb) = (crossings(&a), crossings(&b));
        assert!(cb * 10 < ca * 7, "{ca} {cb}");
    }
}
