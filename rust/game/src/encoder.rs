//! Encoder rotativi con pulsante del cabinato Raspberry Pi, come nella versione Python
//! (`python/paddws/hardware.py`), più i pulsanti SELEZIONA e USA del bonus di NEXT.
//!
//! Encoder meccanici con scatti (KY-040, fino a 30 impulsi per giro): il contatore si muove a ogni
//! scatto, come in Python. Encoder ottici senza scatti (360 o 600 impulsi per giro): conta ogni
//! transizione della quadratura, movimento continuo; di solito senza pulsante (lo scatto in avanti
//! va su un pulsante a parte collegato al pin dello SW) e senza antirimbalzo.
//!
//! I GPIO si leggono dal dispositivo a caratteri del kernel (`/dev/gpiochip*`, crate gpiocdev):
//! funziona su Pi 4 e Pi 5 senza il demone pigpio, che sul Pi 5 non c'è. Le linee si cercano per
//! nome (`GPIO5`...), con pull-up interno; un thread inoltra i fronti al ciclo di gioco, che li
//! decodifica in `poll`. La decodifica (`Knob`, `Button`) non dipende dai GPIO. L'antirimbalzo del
//! kernel resta solo sulle linee della manopola: sui pulsanti aspetterebbe che il contatto stia
//! fermo, e con il timer del kernel a 100 Hz (il Deck) il ritardo si vede; lì c'è `Button`.
//!
//! Su PC e nel browser il mouse può fare da spinner del giocatore 1 (`Encoders::mouse`): il suo
//! movimento verticale gira la manopola di sinistra come un encoder ottico, il sinistro è il
//! click, la rotella SELEZIONA e il destro USA. Con due mouse (PC) il secondo fa lo stesso con la manopola di
//! destra. Il mouse lo legge `mouse.rs`; qui arriva solo `MouseFrame`.

use std::time::Instant;

use crate::config;

/// Pressione oltre la quale il click diventa "lungo" (torna al menu), come in Python.
const LONG_PRESS: f64 = 1.5;
/// "Tacche" per giro: un passo del menu e del contatore. Il KY-040 ha 20 scatti per giro; gli
/// encoder ottici dividono il giro nello stesso numero di tacche, ognuna di più transizioni.
pub const NOTCHES_PER_TURN: i32 = 20;
/// Oltre questo numero di impulsi per giro l'encoder non ha scatti: si conta ogni transizione.
const MAX_DETENT_PPR: u32 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// nuovo valore del contatore
    Rotate(i32),
    /// pulsante dell'encoder: click (al rilascio) e pressione lunga
    Click,
    LongClick,
    /// pulsanti di NEXT (alla pressione)
    Select,
    Activate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    /// 0 sinistra, 1 destra
    pub player: usize,
    pub action: Action,
}

/// Un encoder: decodifica della quadratura, contatore limitato e pulsante.
#[derive(Clone, Debug)]
pub struct Knob {
    /// livelli (clk << 1 | dt) dell'ultimo fronte
    state: u8,
    /// encoder con scatti: il contatore si muove solo a scatto completato (4 transizioni)
    detents: bool,
    /// transizioni di quadratura per tacca (4 nel KY-040, 120 in un 600 impulsi per giro)
    notch: i32,
    /// transizioni dall'ultimo scatto (con scatti) o frazione di unità in 1/notch (senza)
    steps: i32,
    /// conta al contrario (giocatore 2 di fronte, nelle schermate di scelta)
    reversed: bool,
    pub counter: i32,
    min: i32,
    max: i32,
    scale: i32,
    /// pulsante premuto dal tempo indicato, e pressione lunga già segnalata
    pressed: Option<f64>,
    long_sent: bool,
}

impl Knob {
    /// Encoder da `ppr` impulsi per giro (20 = KY-040).
    pub fn new(ppr: u32) -> Self {
        let ppr = ppr.max(1);
        Self {
            state: 0b11,
            detents: ppr <= MAX_DETENT_PPR,
            notch: (4 * ppr as i32 / NOTCHES_PER_TURN).max(1),
            steps: 0,
            reversed: false,
            counter: 0,
            min: 0,
            max: 100,
            scale: 1,
            pressed: None,
            long_sent: false,
        }
    }

    /// Manopola senza scatti mossa da un movimento continuo (il mouse): `notch` passi per tacca.
    pub fn continuous(notch: i32) -> Self {
        Self {
            detents: false,
            notch: notch.max(1),
            ..Self::new(1)
        }
    }

    /// Livelli attuali di clk e dt (all'avvio): da qui si contano le transizioni.
    pub fn sync(&mut self, clk: bool, dt: bool) {
        self.state = (clk as u8) << 1 | dt as u8;
    }

    /// Intervallo del contatore e passo per tacca, con il contatore portato a `start`.
    pub fn configure(&mut self, min: i32, max: i32, scale: i32, start: i32) {
        (self.min, self.max, self.scale) = (min, max.max(min), scale.max(1));
        self.counter = start.clamp(self.min, self.max);
        self.steps = 0;
    }

    /// Nuovi livelli di clk e dt; il nuovo valore se il contatore è cambiato. Come in Python il
    /// contatore sale quando dt scende prima di clk (11 -> 10 -> 00 -> 01 -> 11).
    pub fn rotate(&mut self, clk: bool, dt: bool) -> Option<i32> {
        let next = (clk as u8) << 1 | dt as u8;
        // passo in avanti o indietro; due livelli cambiati insieme (rimbalzo) non contano
        let delta: i8 = match (self.state, next) {
            (0b11, 0b10) | (0b10, 0b00) | (0b00, 0b01) | (0b01, 0b11) => 1,
            (0b11, 0b01) | (0b01, 0b00) | (0b00, 0b10) | (0b10, 0b11) => -1,
            _ => 0,
        };
        self.state = next;
        self.advance(if self.reversed { -delta } else { delta } as i32)
    }

    /// `delta` transizioni in avanti (positive) o indietro; il nuovo valore se il contatore è
    /// cambiato.
    fn advance(&mut self, delta: i32) -> Option<i32> {
        let moved = if self.detents {
            // a scatti: uno scatto completo sono 4 transizioni e vale `scale`
            self.steps += delta;
            if self.steps.abs() < 4 {
                return None;
            }
            let detent = self.steps.signum();
            self.steps = 0;
            detent * self.scale
        } else {
            // continuo: ogni transizione vale scale/notch, i resti si accumulano
            self.steps += delta * self.scale;
            let units = self.steps / self.notch;
            self.steps -= units * self.notch;
            units
        };
        let value = (self.counter + moved).clamp(self.min, self.max);
        // al fine corsa non si accumula verso l'esterno: girando al contrario si riparte subito
        if (value == self.max && self.steps > 0) || (value == self.min && self.steps < 0) {
            self.steps = 0;
        }
        (value != self.counter).then(|| {
            self.counter = value;
            value
        })
    }

    /// Pulsante premuto o rilasciato al tempo `now` (secondi): il click arriva al rilascio,
    /// se non è già scattata la pressione lunga.
    pub fn button(&mut self, down: bool, now: f64) -> Option<Action> {
        match (down, self.pressed) {
            (true, None) => {
                self.pressed = Some(now);
                self.long_sent = false;
                None
            }
            (false, Some(_)) => {
                self.pressed = None;
                (!self.long_sent).then_some(Action::Click)
            }
            _ => None,
        }
    }

    /// Pressione lunga: da controllare a ogni frame mentre il pulsante è giù.
    pub fn hold(&mut self, now: f64) -> Option<Action> {
        let t = self.pressed?;
        (!self.long_sent && now - t >= LONG_PRESS).then(|| {
            self.long_sent = true;
            Action::LongClick
        })
    }
}

/// Antirimbalzo di un pulsante: il primo fronte vale subito, poi per `lock` secondi la linea non
/// cambia più stato (i rimbalzi di pressione e rilascio). Se allo scadere il livello è diverso
/// dallo stato (un rilascio arrivato durante il blocco), lo prende `settle`.
#[derive(Clone, Copy, Debug)]
struct Button {
    /// stato accettato e ultimo livello letto (true = premuto)
    down: bool,
    raw: bool,
    /// istante (secondi) dell'ultimo cambio di stato
    since: f64,
}

impl Button {
    fn new(down: bool) -> Self {
        Self { down, raw: down, since: f64::NEG_INFINITY }
    }

    /// Fronte al tempo `t`: il nuovo stato (true = premuto) se cambia.
    fn edge(&mut self, down: bool, t: f64, lock: f64) -> Option<bool> {
        self.raw = down;
        self.settle(t, lock)
    }

    /// Fuori dal blocco lo stato segue l'ultimo livello letto: il nuovo stato se cambia.
    fn settle(&mut self, t: f64, lock: f64) -> Option<bool> {
        (self.raw != self.down && t - self.since >= lock).then(|| {
            (self.down, self.since) = (self.raw, t);
            self.down
        })
    }
}

/// Pixel per tacca perché `turns` giri di manopola portino la racchetta da un bordo all'altro.
fn travel_scale(travel: i32, turns: f64) -> i32 {
    ((travel as f64 / (turns.max(0.05) * NOTCHES_PER_TURN as f64)).round() as i32).max(1)
}

/// Ruolo di una linea GPIO.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Clock,
    Data,
    Switch,
    Select,
    Activate,
}

/// Linee del cabinato per giocatore, dalla configurazione: (pin, giocatore, ruolo).
fn pins(cfg: &config::Encoder) -> Vec<(u32, usize, Role)> {
    let all = [
        (cfg.e1_clock_pin, 0, Role::Clock),
        (cfg.e1_data_pin, 0, Role::Data),
        (cfg.e1_switch_pin, 0, Role::Switch),
        (cfg.e1_select_pin, 0, Role::Select),
        (cfg.e1_activate_pin, 0, Role::Activate),
        (cfg.e2_clock_pin, 1, Role::Clock),
        (cfg.e2_data_pin, 1, Role::Data),
        (cfg.e2_switch_pin, 1, Role::Switch),
        (cfg.e2_select_pin, 1, Role::Select),
        (cfg.e2_activate_pin, 1, Role::Activate),
    ];
    all.into_iter()
        .filter(|(pin, ..)| *pin >= 0)
        .map(|(pin, player, role)| (pin as u32, player, role))
        .collect()
}

/// Il mouse usato come spinner in questo frame: movimento verticale (pixel, positivo in giù) e
/// pulsanti appena premuti.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MouseFrame {
    pub dy: f32,
    /// sinistro: click (scatto in avanti), rotella: SELEZIONA, destro: USA
    pub click: bool,
    pub select: bool,
    pub activate: bool,
}

/// I due encoder con i loro pulsanti, oppure il mouse come manopola del giocatore 1 (o due mouse,
/// uno per giocatore).
pub struct Encoders {
    knobs: [Knob; 2],
    /// giri di manopola per attraversare il campo
    turns_per_travel: f64,
    /// livello attuale di ogni linea (true = alto), indice come in `lines`
    levels: Vec<bool>,
    lines: Vec<(u32, usize, Role)>,
    /// antirimbalzo dei pulsanti, indice come in `lines` (inutile su clk e dt), e sua durata
    buttons: Vec<Button>,
    lock: f64,
    /// origine dei tempi dei fronti
    epoch: Instant,
    /// giocatori uno di fronte all'altro (SCORES : FACING): nelle schermate di scelta la manopola del
    /// giocatore 2 conta al contrario, così il cursore va per tutti e due dalla stessa parte
    facing: bool,
    /// None con il mouse
    gpio: Option<gpio::Lines>,
    /// mouse: frazione di pixel non ancora contata, per manopola
    mouse_rest: Option<[f32; 2]>,
    /// due mouse: anche la manopola di destra
    two_mice: bool,
}

impl Encoders {
    /// Il mouse come spinner del giocatore 1 (con `two_mice` anche un secondo mouse per il
    /// giocatore 2): `travel_pixels` pixel di movimento verticale per portare la racchetta da un
    /// bordo all'altro (un "giro" della manopola).
    pub fn mouse(travel_pixels: f64, two_mice: bool) -> Self {
        let notch = (travel_pixels / NOTCHES_PER_TURN as f64).round() as i32;
        Self {
            knobs: [Knob::continuous(notch), Knob::continuous(notch)],
            turns_per_travel: 1.0,
            levels: Vec::new(),
            lines: Vec::new(),
            buttons: Vec::new(),
            lock: 0.0,
            epoch: Instant::now(),
            facing: false,
            gpio: None,
            mouse_rest: Some([0.0; 2]),
            two_mice,
        }
    }

    /// È il mouse e non gli encoder del cabinato.
    pub fn is_mouse(&self) -> bool {
        self.mouse_rest.is_some()
    }

    /// Mouse come spinner: quanti (1 o 2; 0 con gli encoder del cabinato).
    pub fn mice(&self) -> u8 {
        match (self.is_mouse(), self.two_mice) {
            (false, _) => 0,
            (true, false) => 1,
            (true, true) => 2,
        }
    }

    /// Il giocatore ha una manopola: con un mouse solo il primo.
    pub fn has_knob(&self, player: usize) -> bool {
        player == 0 || !self.is_mouse() || self.two_mice
    }

    /// Apre gli encoder se abilitati in configurazione; None se disabilitati o non disponibili.
    pub fn open(cfg: &config::Encoder) -> Option<Self> {
        if !cfg.enabled {
            return None;
        }
        let lines = pins(cfg);
        let offsets: Vec<u32> = lines.iter().map(|l| l.0).collect();
        // antirimbalzo del kernel solo su clk e dt; i pulsanti hanno `Button`
        let request: Vec<(u32, u32)> = lines
            .iter()
            .map(|&(pin, _, role)| {
                let us = match role {
                    Role::Clock | Role::Data => cfg.debounce_us,
                    _ => 0,
                };
                (pin, us)
            })
            .collect();
        let epoch = Instant::now();
        match gpio::Lines::open(&request, epoch) {
            Ok((gpio, levels)) => {
                println!(
                    "Encoders on GPIO {offsets:?}, {} pulses per revolution",
                    cfg.pulses_per_revolution
                );
                let mut enc = Self {
                    knobs: [
                        Knob::new(cfg.pulses_per_revolution),
                        Knob::new(cfg.pulses_per_revolution),
                    ],
                    turns_per_travel: cfg.turns_per_travel,
                    // pulsanti verso massa: premuto = livello basso
                    buttons: levels.iter().map(|&high| Button::new(!high)).collect(),
                    lock: f64::from(cfg.button_debounce_us) / 1e6,
                    epoch,
                    facing: false,
                    levels,
                    lines,
                    gpio: Some(gpio),
                    mouse_rest: None,
                    two_mice: false,
                };
                // si parte dai livelli reali: un encoder ottico può fermarsi in qualunque stato
                for player in 0..2 {
                    let (clk, dt) = (enc.level(player, Role::Clock), enc.level(player, Role::Data));
                    enc.knobs[player].sync(clk, dt);
                }
                Some(enc)
            }
            Err(err) => {
                eprintln!("Rotary encoders disabled: {err}");
                None
            }
        }
    }

    /// Giocatori uno di fronte all'altro (SCORES : FACING): vale dalla prossima `configure`.
    pub fn set_facing(&mut self, facing: bool) {
        self.facing = facing;
    }

    /// Schermate di scelta: imposta l'intervallo dei contatori di entrambi gli encoder e li porta a
    /// `start`; con i giocatori di fronte la manopola del giocatore 2 conta al contrario.
    pub fn configure(&mut self, min: i32, max: i32, scale: i32, start: i32) {
        for (player, knob) in self.knobs.iter_mut().enumerate() {
            knob.configure(min, max, scale, start);
            knob.reversed = player == 1 && self.facing;
        }
    }

    /// Partita: come `configure`, per la sola manopola di `player`, sempre nel suo verso.
    pub fn configure_one(&mut self, player: usize, min: i32, max: i32, scale: i32, start: i32) {
        self.knobs[player].configure(min, max, scale, start);
        self.knobs[player].reversed = false;
    }

    /// Nuova sensibilità (voce SENSITIVITY): `turns` giri di manopola per tutta la corsa con gli
    /// encoder del cabinato, `mouse_pixels` pixel di movimento con il mouse come spinner. Vale dalla
    /// prossima `configure` (la partita reimposta le manopole quando riparte).
    pub fn set_travel(&mut self, turns: f64, mouse_pixels: f64) {
        if self.is_mouse() {
            // il mouse è una manopola da un "giro" per corsa: cambia quanti pixel fanno una tacca
            let notch = ((mouse_pixels / NOTCHES_PER_TURN as f64).round() as i32).max(1);
            for knob in &mut self.knobs {
                (knob.notch, knob.steps) = (notch, 0);
            }
        } else {
            self.turns_per_travel = turns;
        }
    }

    /// Pixel per tacca della racchetta, con una corsa `travel` (pixel) per `turns_per_travel` giri.
    pub fn travel_scale(&self, travel: i32) -> i32 {
        travel_scale(travel, self.turns_per_travel)
    }

    /// Livello della linea con quel ruolo (alto se la linea non c'è).
    fn level(&self, player: usize, role: Role) -> bool {
        self.lines
            .iter()
            .position(|l| l.1 == player && l.2 == role)
            .is_none_or(|j| self.levels[j])
    }

    /// Valore del contatore dell'encoder di `player`.
    pub fn value(&self, player: usize) -> i32 {
        self.knobs[player].counter
    }

    /// Eventi dall'ultimo frame; `now` in secondi (per la pressione lunga), `mice` i mouse del
    /// frame per giocatore (contano solo se fanno da spinner; il secondo solo con due mouse).
    pub fn poll(&mut self, now: f64, mice: [MouseFrame; 2]) -> Vec<Event> {
        let mut events = Vec::new();
        if let Some(rest) = &mut self.mouse_rest {
            let players = if self.two_mice { 2 } else { 1 };
            for (player, mouse) in mice.iter().enumerate().take(players) {
                // pixel interi alla manopola, i resti al frame dopo; il click arriva alla pressione
                let total = rest[player] + mouse.dy;
                let whole = total.trunc();
                rest[player] = total - whole;
                let actions = [
                    self.knobs[player].advance(whole as i32).map(Action::Rotate),
                    mouse.click.then_some(Action::Click),
                    mouse.select.then_some(Action::Select),
                    mouse.activate.then_some(Action::Activate),
                ];
                events.extend(actions.into_iter().flatten().map(|action| Event { player, action }));
            }
            return events;
        }
        let edges = self.gpio.as_mut().map(gpio::Lines::edges).unwrap_or_default();
        for (pin, high, t) in edges {
            let Some(i) = self.lines.iter().position(|l| l.0 == pin) else {
                continue;
            };
            self.levels[i] = high;
            let (_, player, role) = self.lines[i];
            let action = match role {
                Role::Clock | Role::Data => {
                    let (clk, dt) = (self.level(player, Role::Clock), self.level(player, Role::Data));
                    self.knobs[player].rotate(clk, dt).map(Action::Rotate)
                }
                // pulsanti verso massa: premuto = livello basso
                _ => {
                    let lock = self.lock;
                    self.buttons[i].edge(!high, t, lock).and_then(|down| self.press(i, down, now))
                }
            };
            events.extend(action.map(|action| Event { player, action }));
        }
        // rilasci (o pressioni) arrivati durante il blocco dell'antirimbalzo
        let t = self.epoch.elapsed().as_secs_f64();
        for i in 0..self.lines.len() {
            if matches!(self.lines[i].2, Role::Clock | Role::Data) {
                continue;
            }
            let lock = self.lock;
            if let Some(action) = self.buttons[i].settle(t, lock).and_then(|down| self.press(i, down, now)) {
                events.push(Event { player: self.lines[i].1, action });
            }
        }
        for (player, knob) in self.knobs.iter_mut().enumerate() {
            events.extend(knob.hold(now).map(|action| Event { player, action }));
        }
        events
    }

    /// Pulsante della linea `i` premuto o rilasciato (dopo l'antirimbalzo): l'azione, se c'è.
    fn press(&mut self, i: usize, down: bool, now: f64) -> Option<Action> {
        let (_, player, role) = self.lines[i];
        match role {
            Role::Switch => self.knobs[player].button(down, now),
            Role::Select => down.then_some(Action::Select),
            Role::Activate => down.then_some(Action::Activate),
            Role::Clock | Role::Data => None,
        }
    }
}

#[cfg(target_os = "linux")]
mod gpio {
    use std::sync::mpsc::{Receiver, channel};
    use std::time::{Duration, Instant};

    use gpiocdev::Request;
    use gpiocdev::line::{Bias, EdgeDetection, EdgeKind, Value};

    /// Fronti delle linee richieste, letti da un thread.
    pub struct Lines {
        rx: Receiver<(u32, bool, f64)>,
    }

    /// Nomi della linea del GPIO BCM `pin`: `GPIO<n>`, e per i pin 0 e 1 (EEPROM delle HAT) quelli
    /// che hanno sul Raspberry Pi (ID_SDA e ID_SCL).
    fn line_names(pin: u32) -> Vec<String> {
        let mut names = vec![format!("GPIO{pin}")];
        match pin {
            0 => names.extend(["ID_SDA".into(), "ID_SD".into()]),
            1 => names.extend(["ID_SCL".into(), "ID_SC".into()]),
            _ => {}
        }
        names
    }

    impl Lines {
        /// Richiede le linee `GPIO<n>` come ingressi con pull-up, fronti e l'antirimbalzo di ognuna
        /// (pin, microsecondi; 0 = nessuno); restituisce anche il livello iniziale di ognuna. I
        /// fronti hanno il tempo in secondi da `epoch`, preso quando il thread li riceve.
        pub fn open(pins: &[(u32, u32)], epoch: Instant) -> Result<(Self, Vec<bool>), String> {
            let mut builder = Request::builder();
            // un 600 impulsi per giro girato forte manda migliaia di fronti al secondo: il kernel ne
            // tiene fino a 1024 e il thread li legge a blocchi di 64 per chiamata (di base uno solo,
            // una chiamata di sistema per fronte)
            builder
                .with_consumer("paddws")
                .with_kernel_event_buffer_size(1024)
                .with_user_event_buffer_size(64);
            // (pin BCM, offset sul chip): sul Pi coincidono, ma l'offset si legge dal nome
            let mut offsets = Vec::new();
            for &(pin, debounce_us) in pins {
                let found = line_names(pin)
                    .iter()
                    .find_map(|name| gpiocdev::find_named_line(name))
                    .ok_or_else(|| format!("GPIO{pin} non trovato"))?;
                offsets.push((pin, found.info.offset));
                builder
                    .with_found_line(&found)
                    .as_input()
                    .with_bias(Bias::PullUp)
                    .with_edge_detection(EdgeDetection::BothEdges);
                if debounce_us > 0 {
                    builder.with_debounce_period(Duration::from_micros(debounce_us as u64));
                }
            }
            let req = builder.request().map_err(|e| e.to_string())?;
            let levels = offsets
                .iter()
                .map(|&(_, o)| req.value(o).map(|v| v == Value::Active).map_err(|e| e.to_string()))
                .collect::<Result<Vec<_>, _>>()?;
            let (tx, rx) = channel();
            std::thread::spawn(move || {
                for edge in req.edge_events() {
                    let Ok(edge) = edge else { break };
                    let Some(&(pin, _)) = offsets.iter().find(|&&(_, o)| o == edge.offset) else {
                        continue;
                    };
                    let t = epoch.elapsed().as_secs_f64();
                    if tx.send((pin, edge.kind == EdgeKind::Rising, t)).is_err() {
                        break; // il gioco è finito
                    }
                }
            });
            Ok((Self { rx }, levels))
        }

        /// Fronti arrivati dall'ultima chiamata: (pin BCM, livello alto, secondi).
        pub fn edges(&mut self) -> Vec<(u32, bool, f64)> {
            self.rx.try_iter().collect()
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod gpio {
    /// Fuori da Linux non ci sono GPIO.
    pub struct Lines;

    impl Lines {
        pub fn open(_pins: &[(u32, u32)], _epoch: std::time::Instant) -> Result<(Self, Vec<bool>), String> {
            Err("GPIO disponibili solo su Linux (Raspberry Pi)".into())
        }

        pub fn edges(&mut self) -> Vec<(u32, bool, f64)> {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uno scatto in avanti (dt scende per primo) o indietro, a partire dal riposo (11).
    fn detent(k: &mut Knob, forward: bool) -> Option<i32> {
        let seq: [(bool, bool); 4] = if forward {
            [(true, false), (false, false), (false, true), (true, true)]
        } else {
            [(false, true), (false, false), (true, false), (true, true)]
        };
        seq.into_iter().map(|(c, d)| k.rotate(c, d)).last().flatten()
    }

    #[test]
    fn a_detent_moves_the_counter_by_one_scale_within_the_limits() {
        let mut k = Knob::new(20);
        k.configure(0, 400, 20, 200);
        assert_eq!(detent(&mut k, true), Some(220));
        assert_eq!(detent(&mut k, false), Some(200));
        for _ in 0..30 {
            detent(&mut k, true);
        }
        assert_eq!(k.counter, 400);
        assert_eq!(detent(&mut k, true), None); // già al massimo
    }

    #[test]
    fn bounces_do_not_count() {
        let mut k = Knob::new(20);
        k.configure(0, 10, 1, 5);
        // mezzo scatto avanti e ritorno: nessun movimento
        for (c, d) in [(true, false), (false, false), (true, false), (true, true)] {
            assert_eq!(k.rotate(c, d), None);
        }
        // due livelli che cambiano insieme: ignorati
        assert_eq!(k.rotate(false, false), None);
        assert_eq!(k.counter, 5);
    }

    #[test]
    fn click_on_release_and_long_press_after_one_and_a_half_seconds() {
        let mut k = Knob::new(20);
        assert_eq!(k.button(true, 10.0), None);
        assert_eq!(k.hold(10.5), None);
        assert_eq!(k.button(false, 10.6), Some(Action::Click));
        k.button(true, 20.0);
        assert_eq!(k.hold(21.6), Some(Action::LongClick));
        assert_eq!(k.hold(22.0), None);
        assert_eq!(k.button(false, 22.1), None); // niente click dopo la pressione lunga
    }

    /// `n` transizioni in avanti (11 -> 10 -> 00 -> 01 -> 11) o indietro dallo stato dell'encoder.
    fn turn(k: &mut Knob, forward: bool, n: usize) -> Option<i32> {
        let mut last = None;
        for _ in 0..n {
            let next = match (k.state, forward) {
                (0b11, true) | (0b00, false) => 0b10,
                (0b10, true) | (0b01, false) => 0b00,
                (0b00, true) | (0b11, false) => 0b01,
                _ => 0b11,
            };
            last = k.rotate(next & 0b10 != 0, next & 0b01 != 0).or(last);
        }
        last
    }

    #[test]
    fn optical_encoders_count_every_transition() {
        let mut k = Knob::new(600);
        k.configure(0, 400, 20, 200);
        // una tacca (1/20 di giro) sono 120 transizioni: 20 pixel, cioè 1 pixel ogni 6
        assert_eq!(turn(&mut k, true, 6), Some(201));
        assert_eq!(turn(&mut k, true, 114), Some(220));
        assert_eq!(turn(&mut k, false, 120), Some(200));
        // mezzo giro (1200 transizioni) porta da metà al fondo, oltre resta al fine corsa
        turn(&mut k, true, 1200);
        assert_eq!(k.counter, 400);
        turn(&mut k, true, 400);
        assert_eq!(k.counter, 400);
        assert_eq!(turn(&mut k, false, 6), Some(399)); // e si torna indietro subito
    }

    #[test]
    fn the_travel_scale_follows_turns_per_travel() {
        // un giro intero per 400 pixel: 20 pixel per tacca, come il KY-040; mezzo giro: 40
        assert_eq!(travel_scale(400, 1.0), 20);
        assert_eq!(travel_scale(400, 0.5), 40);
        let mut k = Knob::new(360);
        k.configure(0, 400, travel_scale(400, 0.5), 0);
        turn(&mut k, true, 360 * 4 / 2); // mezzo giro di un 360 impulsi per giro
        assert_eq!(k.counter, 400);
    }

    #[test]
    fn the_mouse_turns_the_left_knob_and_its_buttons_are_click_select_and_use() {
        // 1000 pixel di mouse per tutta la corsa di 400: 50 pixel per tacca da 20
        let mut enc = Encoders::mouse(1000.0, false);
        let scale = enc.travel_scale(400);
        enc.configure(0, 400, scale, 200);
        let moved = |dy| MouseFrame {
            dy,
            ..Default::default()
        };
        let one = |f| [f, MouseFrame::default()];
        let rotate = |v| vec![Event {
            player: 0,
            action: Action::Rotate(v),
        }];
        assert_eq!(enc.poll(0.0, one(moved(25.0))), rotate(210));
        // i pezzi di pixel e di tacca si accumulano
        assert!(enc.poll(0.0, one(moved(1.2))).is_empty());
        assert!(enc.poll(0.0, one(moved(1.3))).is_empty());
        assert_eq!(enc.poll(0.0, one(moved(0.5))), rotate(211));
        // al fine corsa si ferma e tornando indietro riparte subito
        assert_eq!(enc.poll(0.0, one(moved(5000.0))), rotate(400));
        assert_eq!(enc.poll(0.0, one(moved(-50.0))), rotate(380));
        // con un mouse solo il secondo non conta
        assert!(enc.poll(0.0, [MouseFrame::default(), moved(500.0)]).is_empty());
        let pressed = MouseFrame {
            click: true,
            activate: true,
            ..Default::default()
        };
        let actions: Vec<Action> = enc.poll(0.0, one(pressed)).into_iter().map(|e| e.action).collect();
        assert_eq!(actions, [Action::Click, Action::Activate]);
        assert!(enc.is_mouse() && enc.has_knob(0) && !enc.has_knob(1) && enc.mice() == 1);
    }

    #[test]
    fn sensitivity_changes_the_travel_of_the_mouse_and_of_the_knobs() {
        // mouse: da 1000 a 500 pixel per tutta la corsa, 25 pixel per tacca (20 pixel di racchetta)
        let mut enc = Encoders::mouse(1000.0, false);
        enc.set_travel(2.0, 500.0);
        let scale = enc.travel_scale(400);
        enc.configure(0, 400, scale, 200);
        let moved = MouseFrame {
            dy: 25.0,
            ..Default::default()
        };
        let events = enc.poll(0.0, [moved, MouseFrame::default()]);
        assert_eq!(events, [Event { player: 0, action: Action::Rotate(220) }]);
        // encoder del cabinato: mezzo giro per tutta la corsa, 40 pixel per tacca
        let mut enc = Encoders::mouse(1000.0, false);
        enc.mouse_rest = None;
        enc.set_travel(0.5, 1000.0);
        assert_eq!(enc.travel_scale(400), 40);
    }

    #[test]
    fn with_two_mice_the_second_turns_the_right_knob() {
        let mut enc = Encoders::mouse(1000.0, true);
        let scale = enc.travel_scale(400);
        enc.configure(0, 400, scale, 200);
        let p2 = MouseFrame {
            dy: -25.0,
            click: true,
            ..Default::default()
        };
        let events = enc.poll(0.0, [MouseFrame::default(), p2]);
        let want = [Action::Rotate(190), Action::Click].map(|action| Event { player: 1, action });
        assert_eq!(events, want);
        assert!(enc.has_knob(1) && enc.mice() == 2 && enc.value(0) == 200);
    }

    #[test]
    fn buttons_react_on_the_first_edge_and_ignore_the_bounces() {
        let lock = 0.01;
        let mut b = Button::new(false);
        // pressione subito, i rimbalzi dei 10 ms dopo non contano
        assert_eq!(b.edge(true, 1.000, lock), Some(true));
        assert_eq!(b.edge(false, 1.001, lock), None);
        assert_eq!(b.edge(true, 1.002, lock), None);
        // rilascio dopo il blocco: subito, con i suoi rimbalzi ignorati
        assert_eq!(b.edge(false, 1.100, lock), Some(false));
        assert_eq!(b.edge(true, 1.103, lock), None);
        assert_eq!(b.edge(false, 1.104, lock), None);
        assert_eq!(b.settle(1.200, lock), None);
        // tocco più breve del blocco: il rilascio lo prende settle allo scadere
        assert_eq!(b.edge(true, 2.000, lock), Some(true));
        assert_eq!(b.edge(false, 2.005, lock), None);
        assert_eq!(b.settle(2.008, lock), None);
        assert_eq!(b.settle(2.011, lock), Some(false));
    }

    #[test]
    fn facing_players_turn_the_second_knob_the_other_way_only_in_the_choice_screens() {
        let mut enc = Encoders::mouse(1000.0, false);
        enc.mouse_rest = None;
        enc.knobs = [Knob::new(20), Knob::new(20)];
        enc.set_facing(true);
        enc.configure(0, 10, 1, 5);
        assert_eq!(turn(&mut enc.knobs[0], true, 4), Some(6));
        assert_eq!(turn(&mut enc.knobs[1], true, 4), Some(4));
        // in partita ognuno nel suo verso
        enc.configure_one(1, 0, 10, 1, 5);
        assert_eq!(turn(&mut enc.knobs[1], true, 4), Some(6));
        // giocatori affiancati: lo stesso verso anche nelle scelte
        enc.set_facing(false);
        enc.configure(0, 10, 1, 5);
        assert_eq!(turn(&mut enc.knobs[1], true, 4), Some(6));
    }
}
