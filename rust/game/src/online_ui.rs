//! Schermate della partita online: il nome e la nazione del giocatore, la ricerca di un
//! avversario (QUICK MATCH), l'elenco delle stanze pubbliche, le stanze private con il codice,
//! l'attesa dell'altro giocatore, il via alla partita e i messaggi quando il collegamento
//! finisce. La stanza e i suoi messaggi sono in `online`; scelta di racchetta e bonus, schermo VS
//! e partita sono quelli di sempre (`PaddlePick::online`, `Pick::online`, `Intro::duel`,
//! `Play::online`).

use macroquad::prelude::*;
use paddws_core::Event;

use crate::challenge_ui::{Run, T1, scale};
use crate::config;
use crate::flags;
use crate::input;
use crate::next_ui::unit;
use crate::online::{self, ALIAS_LEN, CODE_LEN, Fault, LinkState, Listed, NAME_LEN, QUICK_ALIAS, Room, Rooms};
use crate::paddle_ui::PaddlePick;
use crate::scenes::{App, Menu, Play, START_KEYS, Scene};
use crate::touch;

/// Voci della prima schermata.
#[derive(Clone, Copy, PartialEq)]
enum Item {
    Quick,
    Rooms,
    Private,
    Join,
    Name,
    Country,
    Back,
}

const ITEMS: [Item; 7] = [
    Item::Quick,
    Item::Rooms,
    Item::Private,
    Item::Join,
    Item::Name,
    Item::Country,
    Item::Back,
];
/// y (unità a 480 righe) del titolo, della prima voce e passo tra le voci.
const TITLE_Y: f32 = 70.0;
const ITEMS_Y: f32 = 130.0;
const ITEM_STEP: f32 = 40.0;
/// Codice, nome e alias: y della scritta sopra, dei caratteri e dei pulsanti sotto (OK e BACK).
const LABEL_Y: f32 = 150.0;
const CODE_Y: f32 = 230.0;
const BUTTONS_Y: f32 = 380.0;
/// Le stesse con la tastiera a schermo aperta, che comincia a `KEYS_TOP`: tutto sale per farle
/// posto. I tasti sono `KEY_W` x `KEY_H` in righe da `KEY_COLS`, più stretti se il campo è stretto.
const KEYS_TITLE_Y: f32 = 34.0;
const KEYS_LABEL_Y: f32 = 70.0;
const KEYS_ENTRY_Y: f32 = 114.0;
const KEYS_TOP: f32 = 152.0;
const KEYS_BUTTONS_Y: f32 = 430.0;
const KEY_COLS: usize = 10;
const KEY_W: f32 = 60.0;
const KEY_H: f32 = 60.0;
/// Caratteri del codice di una stanza, e del nome e dell'alias (lo spazio è un posto vuoto).
const CODE_CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const NAME_CHARS: &[u8] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
/// Elenco delle stanze pubbliche: y della prima riga (CREATE A ROOM), passo, stanze mostrate al
/// più e secondi tra due letture dell'elenco.
const ROOMS_Y: f32 = 150.0;
const ROOMS_STEP: f32 = 36.0;
const ROOMS_SHOWN: usize = 6;
const ROOMS_EVERY: f64 = 4.0;
/// y di BACK sotto l'elenco (touch).
const ROOMS_BACK_Y: f32 = 432.0;
/// Secondi da soli in una stanza dell'elenco dopo i quali la si dà per abbandonata.
const EMPTY_ROOM_SECONDS: f64 = 5.0;
/// Scelta della nazione: bandiere per riga, y della prima riga, casella (unità a 480 righe),
/// pixel di una bandiera nella griglia e in quella scelta, y del nome scelto.
const FLAG_COLS: usize = 20;
const FLAG_CELLS_BEFORE: usize = 2;
const FLAGS_Y: f32 = 62.0;
const FLAG_CELL: Vec2 = vec2(28.0, 21.0);
const FLAG_PX: f32 = 1.5;
const FLAG_PX_BIG: f32 = 3.0;
/// Pixel di una bandiera accanto a una scritta: quelli dei caratteri.
pub const FLAG_PX_TEXT: f32 = 2.0;
const COUNTRY_Y: f32 = 372.0;

/// Pixel arcade tra una bandiera e il nome che la segue.
const FLAG_GAP: f32 = 4.0;

/// Il nome `name` del giocatore del lato `side`, a 1x con il centro in (`cx`, `cy`); nella partita
/// online lo precede la sua bandiera, e il centro è quello dei due insieme. Dà i pixel arcade che
/// la bandiera aggiunge alla larghezza (0 se non c'è).
pub fn draw_player_name(app: &App, side: usize, name: &str, cx: f32, cy: f32, color: Color) -> f32 {
    let r = &app.renderer;
    let (font, t1, px) = (&app.assets.font_text, r.text_1x(), r.arcade_px());
    let flag = online::player_flag(app, side).filter(|flag| app.assets.flags.index(flag).is_some());
    let Some(flag) = flag else {
        r.text_centered(name, font, t1, cx, cy, 0.0, color);
        return 0.0;
    };
    let extra = flags::W + FLAG_GAP;
    let w = r.text_width(name, font, t1);
    app.assets.flags.draw(&flag, cx - (w + FLAG_GAP * px) / 2.0, cy, px);
    r.text_centered(name, font, t1, cx + extra * px / 2.0, cy, 0.0, color);
    extra
}

/// Quello che si scrive un carattere alla volta.
#[derive(Clone, Copy, PartialEq)]
enum What {
    /// il nome del giocatore
    Name,
    /// il codice della stanza in cui entrare
    Code,
    /// l'alias della stanza pubblica da aprire
    Alias,
}

struct Field {
    chars: &'static [u8],
    len: usize,
    /// passo tra i caratteri, in unità a 480 righe
    step: f32,
    label: &'static str,
    hint: &'static str,
    /// lo spazio si può scrivere (nella tastiera a schermo ha il suo tasto)
    space: bool,
}

impl What {
    fn field(self) -> &'static Field {
        match self {
            What::Name => &Field {
                chars: NAME_CHARS,
                len: NAME_LEN,
                step: 40.0,
                label: "YOUR NAME",
                hint: "TYPE YOUR NAME, THEN ENTER",
                space: false,
            },
            What::Code => &Field {
                chars: CODE_CHARS,
                len: CODE_LEN,
                step: 56.0,
                label: "ROOM CODE",
                hint: "TYPE THE CODE, THEN ENTER",
                space: false,
            },
            What::Alias => &Field {
                chars: NAME_CHARS,
                len: ALIAS_LEN,
                step: 40.0,
                label: "ROOM NAME",
                hint: "TYPE THE ROOM NAME, THEN ENTER",
                space: true,
            },
        }
    }
}

impl Field {
    /// Tasti della tastiera a schermo (indici in `chars`): le lettere e le cifre, poi lo spazio
    /// se si può scrivere. DEL prende le caselle che restano nell'ultima riga.
    fn keys(&self) -> Vec<u8> {
        let mut keys: Vec<u8> = (0..self.chars.len() as u8).filter(|&i| self.chars[usize::from(i)] != b' ').collect();
        if self.space && let Some(i) = self.chars.iter().position(|&c| c == b' ') {
            keys.push(i as u8);
        }
        keys
    }

    /// Righe della tastiera: nell'ultima resta sempre almeno una casella per DEL.
    fn key_rows(&self) -> usize {
        self.keys().len() / KEY_COLS + 1
    }
}

/// Un tasto della tastiera a schermo: un carattere (indice in `chars`) o DEL.
#[derive(Clone, Copy, PartialEq)]
enum Key {
    Char(u8),
    Delete,
}

/// Larghezza e altezza di un tasto in coordinate di disegno (`sc`: la scala delle schermate).
fn key_size(world_w: f32, sc: f32) -> Vec2 {
    vec2((KEY_W * sc).min(world_w / (KEY_COLS as f32 + 0.5)), KEY_H * sc)
}

/// Centro della casella `cell` della tastiera (per righe, da in alto a sinistra).
fn key_centre(world_w: f32, sc: f32, cell: usize) -> Vec2 {
    let size = key_size(world_w, sc);
    let (row, col) = (cell / KEY_COLS, cell % KEY_COLS);
    vec2(
        world_w / 2.0 + (col as f32 - (KEY_COLS as f32 - 1.0) / 2.0) * size.x,
        KEYS_TOP * sc + (row as f32 + 0.5) * size.y,
    )
}

/// Il tasto di `field` sotto il punto `p`, se ce n'è uno.
fn key_at(field: &Field, world_w: f32, sc: f32, p: Vec2) -> Option<Key> {
    let size = key_size(world_w, sc);
    let col = ((p.x - world_w / 2.0) / size.x + KEY_COLS as f32 / 2.0).floor();
    let row = ((p.y - KEYS_TOP * sc) / size.y).floor();
    if !(0.0..KEY_COLS as f32).contains(&col) || !(0.0..field.key_rows() as f32).contains(&row) {
        return None;
    }
    let cell = row as usize * KEY_COLS + col as usize;
    Some(field.keys().get(cell).map_or(Key::Delete, |&i| Key::Char(i)))
}

enum Phase {
    /// la prima schermata, con le voci di `ITEMS`
    Choose,
    /// si scrive il nome, un codice o un alias
    Edit(What),
    /// la nazione, dalla griglia delle bandiere
    Country,
    /// QUICK MATCH: si legge l'elenco per entrare nella stanza che aspetta da più tempo
    Quick,
    /// l'elenco delle stanze pubbliche
    List,
    /// nella stanza: si aspetta l'altro e gli accordi
    Wait,
    /// dopo lo schermo VS: pronti con l'impronta della partita, si aspetta che lo sia l'altro
    Start { hash: Option<u32> },
    /// la partita online è finita prima del tempo
    Fault(Fault),
}

/// Com'è finita la scrittura di un codice, di un nome o di un alias.
enum Edit {
    Going,
    Ok,
    Back,
}

/// Come si è arrivati nella stanza in cui si aspetta.
#[derive(Clone, Copy, PartialEq)]
enum Via {
    /// stanza privata: aperta da qui, o con il codice o il link di chi l'ha aperta
    Code,
    /// stanza pubblica aperta da qui, con il suo alias
    Public,
    /// QUICK MATCH: `created` se la stanza l'ha aperta questo giocatore, perché non ce n'erano
    Quick { created: bool },
    /// stanza scelta dall'elenco
    Listed,
}

pub struct Lobby {
    phase: Phase,
    selected: usize,
    /// caratteri che si stanno scrivendo (indici nei caratteri del campo) e quello che si sta
    /// cambiando
    entry: Vec<u8>,
    slot: usize,
    /// la tastiera a schermo è aperta: si gioca con il touch, o è arrivato un tocco (anche del
    /// mouse)
    keys: bool,
    /// stanza del link con cui si è aperto il gioco: ci si entra dopo aver scelto il nome
    linked: Option<String>,
    /// la stanza in cui si aspetta: il codice, come ci si è arrivati e l'alias, se è pubblica
    code: String,
    via: Via,
    alias: String,
    /// QUICK MATCH: stanze dell'elenco già provate, dove non c'era più nessuno o era già arrivato
    /// un altro
    tried: Vec<String>,
    /// l'ultimo elenco letto, se il servizio non ha risposto, la riga scelta (0: CREATE A ROOM) e
    /// quando lo si è chiesto l'ultima volta
    rooms: Vec<Listed>,
    rooms_failed: bool,
    row: usize,
    asked: f64,
    /// scelta della nazione: casella sotto il cursore (0: nessuna) e ultime lettere battute
    country: usize,
    typed: String,
    /// fino a quando si dice che il nome o l'alias scritto non è accettato (`online::allowed`)
    refused: f64,
    time: f64,
}

impl Lobby {
    fn with(phase: Phase) -> Self {
        Self {
            phase,
            selected: 0,
            entry: Vec::new(),
            slot: 0,
            keys: false,
            linked: None,
            code: String::new(),
            via: Via::Code,
            alias: String::new(),
            tried: Vec::new(),
            rooms: Vec::new(),
            rooms_failed: false,
            row: 0,
            asked: 0.0,
            country: 0,
            typed: String::new(),
            refused: -1.0,
            time: 0.0,
        }
    }

    /// Dal menu, o aprendo il gioco da un link con il codice (`?room=`): allora si entra subito.
    /// Chi non ha ancora un nome lo sceglie prima (può anche lasciarlo vuoto). La nazione di chi
    /// non l'ha scelta è quella da cui si collega: la si chiede al servizio dell'elenco, e finché
    /// non risponde vale quella della lingua del browser.
    pub fn new(app: &mut App) -> Self {
        let mut lobby = Self::with(Phase::Choose);
        lobby.linked = online::linked_code();
        if app.net_country.is_empty()
            && let Some(region) = online::region().filter(|r| app.assets.flags.index(r).is_some())
        {
            app.net_country = region;
        }
        online::ask_where();
        if app.cfg.game.nickname.is_empty() {
            lobby.begin_edit(app, What::Name);
        } else if let Some(code) = lobby.linked.take() {
            lobby.enter_room(app, &code, Via::Code);
        }
        lobby
    }

    /// Dopo lo schermo VS: il via alla partita, quando sono pronti tutti e due.
    pub fn start() -> Self {
        Self::with(Phase::Start { hash: None })
    }

    /// La partita online è finita prima del tempo: si dice perché, poi il menu.
    pub fn fault(fault: Fault) -> Self {
        Self::with(Phase::Fault(fault))
    }

    /// La stanza in cui si aspettava è finita con `fault` (il gioco l'ha già lasciata). Se era
    /// una stanza dell'elenco già piena non è un errore: è arrivato prima un altro, e si torna a
    /// cercare o all'elenco.
    pub fn failed(mut self, app: &mut App, fault: Fault) -> Self {
        let waiting = matches!(self.phase, Phase::Wait);
        match (self.via, fault) {
            (Via::Quick { created: false }, Fault::RoomFull) if waiting => {
                self.tried.push(self.code.clone());
                self.begin_quick(app);
                self
            }
            (Via::Listed, Fault::RoomFull) if waiting => {
                self.begin_list();
                self
            }
            _ => Self::fault(fault),
        }
    }

    fn enter_room(&mut self, app: &mut App, code: &str, via: Via) {
        app.online = Some(match via {
            Via::Public => Room::open_public(app, code, &self.alias),
            Via::Quick { created: true } => Room::open_public(app, code, QUICK_ALIAS),
            _ => Room::open(app, code),
        });
        self.code = code.to_string();
        self.via = via;
        self.phase = Phase::Wait;
        self.time = 0.0;
        self.asked = 0.0;
    }

    /// Lascia la stanza in cui si aspettava.
    fn leave_room(&mut self, app: &mut App) -> Option<String> {
        let code = app.online.as_ref().map(|room| room.code.clone());
        online::leave(app);
        code
    }

    /// Codice a caso per una stanza nuova, dall'orologio.
    fn new_code(app: &App) -> String {
        let mut rng = paddws_core::Rng::new(crate::platform::clock_seed() ^ app.seed);
        (0..CODE_LEN).map(|_| (b'A' + rng.below(26) as u8) as char).collect()
    }

    /// QUICK MATCH: si chiede l'elenco, la risposta decide (`update`).
    fn begin_quick(&mut self, app: &mut App) {
        if let Some(code) = self.leave_room(app) {
            self.tried.push(code);
        }
        // una risposta rimasta da prima non vale
        let _ = online::take_rooms();
        online::ask_rooms();
        self.phase = Phase::Quick;
        self.time = 0.0;
    }

    fn begin_list(&mut self) {
        let _ = online::take_rooms();
        online::ask_rooms();
        self.asked = self.time;
        self.rooms.clear();
        self.rooms_failed = false;
        self.row = 0;
        self.phase = Phase::List;
    }

    /// Comincia a scrivere: il nome e l'alias partono da quelli che ci sono già.
    fn begin_edit(&mut self, app: &App, what: What) {
        let field = what.field();
        let text = match what {
            What::Name | What::Alias => online::clean_name(&app.cfg.game.nickname),
            What::Code => String::new(),
        };
        let index = |c: &u8| field.chars.iter().position(|k| k == c).unwrap_or(0) as u8;
        self.entry = (0..field.len).map(|i| text.as_bytes().get(i).map_or(0, index)).collect();
        self.slot = text.len().min(field.len - 1);
        self.keys = app.touch;
        // i tasti battuti prima (il gettone, le scelte del menu) non sono per questa scritta
        while get_char_pressed().is_some() {}
        self.phase = Phase::Edit(what);
    }

    /// Il nome o l'alias scritto non è accettato: lo si dice per qualche secondo e si resta lì.
    fn refuse(&mut self, app: &App) {
        self.refused = self.time + 3.0;
        app.play(Event::Score);
    }

    /// Quello che si è scritto, con i caratteri di `chars`.
    fn typed(&self, chars: &[u8]) -> String {
        self.entry.iter().map(|&i| chars[usize::from(i)] as char).collect()
    }

    /// x del centro del carattere `i` di `n`, a `step` unità uno dall'altro (coordinate di disegno).
    fn slot_x(app: &App, i: usize, n: usize, step: f32) -> f32 {
        app.renderer.world_w / 2.0 + (i as f32 - (n as f32 - 1.0) / 2.0) * step * scale(app)
    }

    /// x dei pulsanti OK e BACK (coordinate di disegno).
    fn button_x(app: &App, back: bool) -> f32 {
        let d = 90.0 * scale(app);
        app.renderer.world_w / 2.0 + if back { -d } else { d }
    }

    /// Un tocco su OK (Some(true)) o su BACK (Some(false)), con i pulsanti a `y`.
    fn button_at(app: &App, p: Vec2, y: f32) -> Option<bool> {
        let sc = scale(app);
        if (p.y / sc - y).abs() >= 30.0 {
            return None;
        }
        [true, false].into_iter().find(|&ok| (p.x - Self::button_x(app, !ok)).abs() < 70.0 * sc)
    }

    /// Scrive il carattere `i` al posto del cursore e passa al prossimo.
    fn put(&mut self, i: u8) {
        self.entry[self.slot] = i;
        self.slot = (self.slot + 1).min(self.entry.len() - 1);
    }

    /// Cancella il carattere sotto il cursore, o quello prima se è già vuoto.
    fn erase(&mut self) {
        if self.entry[self.slot] == 0 {
            self.slot = self.slot.saturating_sub(1);
        }
        self.entry[self.slot] = 0;
    }

    /// Scrittura di un codice, di un nome o di un alias. Con la tastiera si scrive, o si cambia
    /// posto con sinistra e destra e carattere con su e giù; con il touch (e con il mouse, dal
    /// primo clic) si toccano i tasti della tastiera a schermo, poi OK o BACK in basso.
    fn edit(&mut self, app: &App, field: &Field) -> Edit {
        if input::pressed(KeyCode::Escape) {
            return Edit::Back;
        }
        let sc = scale(app);
        let (n, count) = (self.entry.len(), field.chars.len() as u8);
        let before = (self.entry.clone(), self.slot);
        if input::pressed(KeyCode::Left) {
            self.slot = self.slot.saturating_sub(1);
        }
        if input::pressed(KeyCode::Right) {
            self.slot = (self.slot + 1).min(n - 1);
        }
        if input::pressed(KeyCode::Backspace) {
            self.erase();
        }
        if input::pressed(KeyCode::Up) {
            self.entry[self.slot] = (self.entry[self.slot] + 1) % count;
        }
        if input::pressed(KeyCode::Down) {
            self.entry[self.slot] = (self.entry[self.slot] + count - 1) % count;
        }
        // tastiera: il carattere battuto, e si passa al prossimo
        while let Some(c) = get_char_pressed() {
            let c = c.to_ascii_uppercase();
            if (c != ' ' || field.space)
                && let Some(i) = field.chars.iter().position(|&k| k as char == c)
            {
                self.put(i as u8);
            }
        }
        let mut done = Edit::Going;
        if input::pressed(KeyCode::Enter) || input::pressed(KeyCode::KpEnter) {
            done = Edit::Ok;
        }
        for p in touch::taps() {
            // il primo tocco apre la tastiera a schermo
            if !std::mem::replace(&mut self.keys, true) {
                continue;
            }
            match Self::button_at(app, p, KEYS_BUTTONS_Y) {
                Some(true) => done = Edit::Ok,
                Some(false) => done = Edit::Back,
                None => match key_at(field, app.renderer.world_w, sc, p) {
                    Some(Key::Char(i)) => self.put(i),
                    Some(Key::Delete) => self.erase(),
                    // un tocco su un carattere già scritto porta lì il cursore
                    None if (p.y / sc - KEYS_ENTRY_Y).abs() < 24.0 => {
                        let near = |i: &usize| (p.x - Self::slot_x(app, *i, n, field.step)).abs() < field.step * sc / 2.0;
                        if let Some(i) = (0..n).find(near) {
                            self.slot = i;
                        }
                    }
                    None => {}
                },
            }
        }
        if before != (self.entry.clone(), self.slot) {
            app.play(Event::Wall);
        }
        done
    }

    /// Caselle della griglia delle nazioni: `FLAG_CELLS_BEFORE` scelte senza bandiera (quella da
    /// cui ci si collega, nessuna), poi le bandiere.
    fn country_cells(app: &App) -> usize {
        app.assets.flags.list().len() + FLAG_CELLS_BEFORE
    }

    /// Casella della griglia per il valore `country` della configurazione.
    fn country_cell(app: &App, country: &str) -> usize {
        match country {
            online::NO_COUNTRY => 1,
            code => app.assets.flags.index(code).map_or(0, |i| i + FLAG_CELLS_BEFORE),
        }
    }

    /// Larghezza e altezza di una casella della griglia delle nazioni (coordinate di disegno).
    fn flag_cell(app: &App) -> Vec2 {
        let sc = scale(app);
        vec2((FLAG_CELL.x * sc).min(app.renderer.world_w / (FLAG_COLS as f32 + 1.0)), FLAG_CELL.y * sc)
    }

    /// Centro della casella `i` della griglia delle nazioni.
    fn flag_centre(app: &App, i: usize) -> Vec2 {
        let cell = Self::flag_cell(app);
        let (row, col) = (i / FLAG_COLS, i % FLAG_COLS);
        vec2(
            app.renderer.world_w / 2.0 + (col as f32 - (FLAG_COLS as f32 - 1.0) / 2.0) * cell.x,
            FLAGS_Y * scale(app) + (row as f32 + 0.5) * cell.y,
        )
    }

    /// Valore di `game.country` per la casella `i` della griglia delle nazioni.
    fn country_code(app: &App, i: usize) -> &'static str {
        match i.checked_sub(FLAG_CELLS_BEFORE) {
            Some(i) => app.assets.flags.list().get(i).map_or("", |(code, _)| code),
            None if i == 1 => online::NO_COUNTRY,
            None => "",
        }
    }

    /// Scelta della nazione: le frecce muovono il cursore nella griglia, le lettere portano alla
    /// sigla che cominciano (IT: Italia), un tocco sceglie la bandiera.
    fn edit_country(&mut self, app: &App) -> Edit {
        if input::pressed(KeyCode::Escape) {
            return Edit::Back;
        }
        let cells = Self::country_cells(app);
        let before = self.country;
        if input::pressed(KeyCode::Left) {
            self.country = (self.country + cells - 1) % cells;
        }
        if input::pressed(KeyCode::Right) {
            self.country = (self.country + 1) % cells;
        }
        if input::pressed(KeyCode::Up) && self.country >= FLAG_COLS {
            self.country -= FLAG_COLS;
        }
        if input::pressed(KeyCode::Down) && self.country + FLAG_COLS < cells {
            self.country += FLAG_COLS;
        }
        while let Some(c) = get_char_pressed() {
            let c = c.to_ascii_uppercase();
            if !c.is_ascii_uppercase() {
                continue;
            }
            // due lettere fanno una sigla; se non c'è, vale la prima sigla con l'ultima lettera
            let last = self.typed.chars().last();
            self.typed = last.into_iter().chain([c]).collect();
            let list = app.assets.flags.list();
            let found = app.assets.flags.index(&self.typed).or_else(|| {
                self.typed = c.to_string();
                list.iter().position(|(code, _)| code.starts_with(c))
            });
            if let Some(i) = found {
                self.country = i + FLAG_CELLS_BEFORE;
            }
        }
        let mut done = Edit::Going;
        if input::pressed(KeyCode::Enter) || input::pressed(KeyCode::KpEnter) {
            done = Edit::Ok;
        }
        let cell = Self::flag_cell(app);
        for p in touch::taps() {
            match Self::button_at(app, p, KEYS_BUTTONS_Y) {
                Some(true) => done = Edit::Ok,
                Some(false) => done = Edit::Back,
                None => {
                    let hit = |i: &usize| {
                        let d = p - Self::flag_centre(app, *i);
                        d.x.abs() < cell.x / 2.0 && d.y.abs() < cell.y / 2.0
                    };
                    if let Some(i) = (0..cells).find(hit) {
                        self.country = i;
                    }
                }
            }
        }
        if before != self.country {
            app.play(Event::Wall);
        }
        done
    }

    /// Righe dell'elenco delle stanze: CREATE A ROOM e le stanze.
    fn list_rows(&self) -> usize {
        self.rooms.len() + 1
    }

    /// Prima stanza mostrata: l'elenco scorre per tenere in vista la riga scelta.
    fn list_first(&self) -> usize {
        self.row.saturating_sub(ROOMS_SHOWN)
    }

    pub fn update(&mut self, app: &mut App, dt: f64) -> Option<Scene> {
        self.time += dt;
        if let Some(country) = online::take_where().filter(|c| app.assets.flags.index(c).is_some()) {
            app.net_country = country;
        }
        let sc = scale(app);
        let esc = input::pressed(KeyCode::Escape);
        let start = input::any_pressed(&START_KEYS);
        // BACK in basso, con il touch
        let back = touch::taps().iter().any(|p| (p.y / sc - BUTTONS_Y).abs() < 30.0);
        match &mut self.phase {
            Phase::Choose => {
                if esc {
                    return Some(Scene::Menu(Menu::new(app)));
                }
                let n = ITEMS.len();
                if input::pressed(KeyCode::Up) {
                    self.selected = (self.selected + n - 1) % n;
                    app.play(Event::Wall);
                }
                if input::pressed(KeyCode::Down) {
                    self.selected = (self.selected + 1) % n;
                    app.play(Event::Wall);
                }
                let mut chosen = start.then_some(self.selected);
                for p in touch::taps() {
                    let row = ((p.y / sc - ITEMS_Y) / ITEM_STEP).round();
                    if (0.0..n as f32).contains(&row) {
                        chosen = Some(row as usize);
                    }
                }
                let chosen = chosen?;
                self.selected = chosen;
                app.play(Event::Hit);
                match ITEMS[chosen] {
                    Item::Quick => {
                        self.tried.clear();
                        self.begin_quick(app);
                    }
                    Item::Rooms => self.begin_list(),
                    Item::Private => {
                        let code = Self::new_code(app);
                        self.enter_room(app, &code, Via::Code);
                    }
                    Item::Join => self.begin_edit(app, What::Code),
                    Item::Name => self.begin_edit(app, What::Name),
                    Item::Country => {
                        self.country = Self::country_cell(app, &app.cfg.game.country);
                        self.typed.clear();
                        while get_char_pressed().is_some() {}
                        self.phase = Phase::Country;
                    }
                    Item::Back => return Some(Scene::Menu(Menu::new(app))),
                }
            }
            Phase::Edit(what) => {
                let what = *what;
                let field = what.field();
                match (self.edit(app, field), what) {
                    (Edit::Going, _) => {}
                    (done, What::Name) => {
                        if matches!(done, Edit::Ok) {
                            let name = online::clean_name(&self.typed(field.chars));
                            if !online::allowed(&name) {
                                self.refuse(app);
                                return None;
                            }
                            app.play(Event::Hit);
                            app.cfg.game.nickname = name;
                            config::save_preferences(&app.config_path, &app.cfg);
                        }
                        // aperto da un link: adesso si entra nella stanza
                        match self.linked.take() {
                            Some(code) => self.enter_room(app, &code, Via::Code),
                            None => self.phase = Phase::Choose,
                        }
                    }
                    (Edit::Back, What::Code) => self.phase = Phase::Choose,
                    (Edit::Ok, What::Code) => {
                        app.play(Event::Hit);
                        let code = self.typed(field.chars);
                        self.enter_room(app, &code, Via::Code);
                    }
                    (Edit::Back, What::Alias) => self.begin_list(),
                    (Edit::Ok, What::Alias) => {
                        let alias = online::clean_alias(&self.typed(field.chars));
                        if !online::allowed(&alias) {
                            self.refuse(app);
                            return None;
                        }
                        app.play(Event::Hit);
                        self.alias = alias;
                        if self.alias.is_empty() {
                            self.alias = "PUBLIC ROOM".into();
                        }
                        let code = Self::new_code(app);
                        self.enter_room(app, &code, Via::Public);
                    }
                }
            }
            Phase::Country => match self.edit_country(app) {
                Edit::Going => {}
                done => {
                    if matches!(done, Edit::Ok) {
                        app.play(Event::Hit);
                        app.cfg.game.country = Self::country_code(app, self.country).to_string();
                        config::save_preferences(&app.config_path, &app.cfg);
                    }
                    self.phase = Phase::Choose;
                }
            },
            Phase::Quick => {
                if esc || back {
                    self.phase = Phase::Choose;
                    return None;
                }
                match online::take_rooms() {
                    Some(Rooms::Failed) => self.phase = Phase::Fault(Fault::NoServer),
                    Some(Rooms::Waiting(rooms)) => {
                        // la stanza che aspetta da più tempo; se non ce ne sono se ne apre una
                        match rooms.iter().find(|room| !self.tried.contains(&room.code)) {
                            Some(room) => self.enter_room(app, &room.code, Via::Quick { created: false }),
                            None => {
                                let code = Self::new_code(app);
                                self.enter_room(app, &code, Via::Quick { created: true });
                            }
                        }
                    }
                    None => {}
                }
            }
            Phase::List => {
                let back = touch::taps().iter().any(|p| (p.y / sc - ROOMS_BACK_Y).abs() < 24.0);
                if esc || back {
                    self.phase = Phase::Choose;
                    return None;
                }
                if self.time - self.asked > ROOMS_EVERY {
                    online::ask_rooms();
                    self.asked = self.time;
                }
                match online::take_rooms() {
                    Some(Rooms::Failed) => self.rooms_failed = true,
                    Some(Rooms::Waiting(rooms)) => {
                        // la riga scelta segue la sua stanza, se c'è ancora
                        let chosen = self.row.checked_sub(1).and_then(|i| self.rooms.get(i)).map(|room| room.code.clone());
                        self.rooms = rooms;
                        self.rooms_failed = false;
                        self.row = match chosen.and_then(|code| self.rooms.iter().position(|room| room.code == code)) {
                            Some(i) => i + 1,
                            None => self.row.min(self.rooms.len()),
                        };
                    }
                    None => {}
                }
                let n = self.list_rows();
                if input::pressed(KeyCode::Up) {
                    self.row = (self.row + n - 1) % n;
                    app.play(Event::Wall);
                }
                if input::pressed(KeyCode::Down) {
                    self.row = (self.row + 1) % n;
                    app.play(Event::Wall);
                }
                let mut chosen = start.then_some(self.row);
                let first = self.list_first();
                for p in touch::taps() {
                    let line = ((p.y / sc - ROOMS_Y) / ROOMS_STEP).round();
                    if line == 0.0 {
                        chosen = Some(0);
                    } else if (1.0..=ROOMS_SHOWN as f32).contains(&line) && first + (line as usize) < n {
                        chosen = Some(first + line as usize);
                    }
                }
                match chosen {
                    Some(0) => {
                        app.play(Event::Hit);
                        self.begin_edit(app, What::Alias);
                    }
                    Some(row) => {
                        app.play(Event::Hit);
                        let room = self.rooms[row - 1].clone();
                        self.alias = room.alias;
                        self.enter_room(app, &room.code, Via::Listed);
                    }
                    None => {}
                }
            }
            Phase::Wait => {
                let Some(code) = app.online.as_ref().map(|room| room.code.clone()) else {
                    self.phase = Phase::Choose;
                    return None;
                };
                if esc || back {
                    self.leave_room(app);
                    self.phase = Phase::Choose;
                    return None;
                }
                // accordi presi: si sceglie la racchetta
                if app.online.as_ref().is_some_and(|room| room.setup().is_some()) {
                    app.play(Event::Boost);
                    app.run = Some(Run::new());
                    return Some(Scene::Paddles(PaddlePick::online(app)));
                }
                let alone = online::state() == LinkState::Waiting;
                match self.via {
                    // due che cercano insieme aprono una stanza per uno: chi vede nell'elenco una
                    // stanza più vecchia della sua ci va
                    Via::Quick { created: true } if alone => {
                        if self.time - self.asked > ROOMS_EVERY {
                            online::ask_rooms();
                            self.asked = self.time;
                        }
                        if let Some(Rooms::Waiting(rooms)) = online::take_rooms()
                            && let Some(older) = rooms.iter().find(|room| !self.tried.contains(&room.code))
                            && older.code != code
                        {
                            self.leave_room(app);
                            self.enter_room(app, &older.code, Via::Quick { created: false });
                        }
                    }
                    // stanza dell'elenco dove non c'è più nessuno: si torna a cercare, o all'elenco
                    Via::Quick { created: false } if alone && self.time > EMPTY_ROOM_SECONDS => self.begin_quick(app),
                    Via::Listed if alone && self.time > EMPTY_ROOM_SECONDS => {
                        self.leave_room(app);
                        self.begin_list();
                    }
                    _ => {}
                }
            }
            Phase::Start { hash } => {
                let Some(room) = app.online.as_ref() else {
                    return Some(Scene::Menu(Menu::new(app)));
                };
                if esc {
                    return Some(Scene::Menu(Menu::new(app)));
                }
                let mine = *hash.get_or_insert_with(|| {
                    let mine = paddws_net::setup_hash(&room.new_match(app));
                    room.send_ready(mine);
                    mine
                });
                match room.peer.ready {
                    Some(theirs) if theirs == mine => return Some(Scene::Game(Box::new(Play::online(app)))),
                    // le due partite non sono la stessa: non si comincia nemmeno
                    Some(_) => {
                        if let Some(room) = app.online.as_mut() {
                            room.fail(Fault::Version);
                        }
                    }
                    None => {}
                }
            }
            Phase::Fault(_) => {
                if esc || start || !touch::taps().is_empty() || self.time > 20.0 {
                    return Some(Scene::Menu(Menu::new(app)));
                }
            }
        }
        None
    }

    /// I caratteri che si stanno scrivendo. Senza la tastiera a schermo: + e - sopra e sotto
    /// quello che si cambia e, in basso, che cosa fare; con la tastiera: i tasti, BACK e OK.
    fn draw_entry(&self, app: &App, field: &Field) {
        let r = &app.renderer;
        let (sc, u) = (scale(app), unit(app));
        let font = &app.assets.font_text;
        let (white, gray, accent) = (
            App::color(app.cfg.colors.white),
            App::color(app.cfg.colors.lgray),
            App::color(app.cfg.colors.accent),
        );
        let n = self.entry.len();
        let y = if self.keys { KEYS_ENTRY_Y } else { CODE_Y };
        for (i, &c) in self.entry.iter().enumerate() {
            let x = Self::slot_x(app, i, n, field.step);
            let color = if i == self.slot { accent } else { white };
            // un posto vuoto si vede come un trattino basso
            let c = match field.chars[usize::from(c)] {
                b' ' => '_',
                c => c as char,
            };
            r.text_centered(&c.to_string(), font, 2.0 * T1 * sc, x, y * sc, 0.0, color);
            if i == self.slot && !self.keys {
                r.text_centered("+", font, T1 * sc, x, (y - 44.0) * sc, 0.0, gray);
                r.text_centered("-", font, T1 * sc, x, (y + 44.0) * sc, 0.0, gray);
            }
        }
        if !self.keys {
            r.text_centered(field.hint, font, T1 * sc, r.world_w / 2.0, BUTTONS_Y * sc, 0.0, gray);
            return;
        }
        // la tastiera a schermo: una casella per tasto (lo spazio è una lineetta), DEL in fondo
        let frame = Color::from_rgba(0x3A, 0x3A, 0x3A, 255);
        let size = key_size(r.world_w, sc);
        let lw = r.text_1x();
        let outline = |at: Vec2, w: f32| {
            draw_rectangle_lines(at.x - size.x / 2.0 + u, at.y - size.y / 2.0 + u, w - 2.0 * u, size.y - 2.0 * u, 2.0 * u, frame);
        };
        let keys = field.keys();
        for (cell, &i) in keys.iter().enumerate() {
            let at = key_centre(r.world_w, sc, cell);
            outline(at, size.x);
            match field.chars[usize::from(i)] {
                b' ' => draw_rectangle(at.x - lw / 2.0, at.y + lw * 0.5, lw, u, white),
                c => r.text_centered(&(c as char).to_string(), font, T1 * sc, at.x, at.y, 0.0, white),
            }
        }
        let (first, last) = (
            key_centre(r.world_w, sc, keys.len()),
            key_centre(r.world_w, sc, field.key_rows() * KEY_COLS - 1),
        );
        outline(first, last.x - first.x + size.x);
        r.text_centered("DEL", font, T1 * sc, (first.x + last.x) / 2.0, first.y, 0.0, white);
        self.draw_buttons(app, KEYS_BUTTONS_Y);
    }

    /// BACK e OK in basso, per il touch.
    fn draw_buttons(&self, app: &App, y: f32) {
        let (r, sc) = (&app.renderer, scale(app));
        let font = &app.assets.font_text;
        let (gray, accent) = (App::color(app.cfg.colors.lgray), App::color(app.cfg.colors.accent));
        r.text_centered("BACK", font, T1 * sc, Self::button_x(app, true), y * sc, 0.0, gray);
        r.text_centered("OK", font, T1 * sc, Self::button_x(app, false), y * sc, 0.0, accent);
    }

    /// La griglia delle bandiere, con quella sotto il cursore incorniciata e, sotto, grande con
    /// la sigla e il nome.
    fn draw_country(&self, app: &App) {
        let r = &app.renderer;
        let (sc, u) = (scale(app), unit(app));
        let font = &app.assets.font_text;
        let (white, gray, accent) = (
            App::color(app.cfg.colors.white),
            App::color(app.cfg.colors.lgray),
            App::color(app.cfg.colors.accent),
        );
        let flags = &app.assets.flags;
        let cell = Self::flag_cell(app);
        // le prime due caselle: la nazione da cui ci si collega (A) e nessuna
        for (i, label) in ["A", "-"].into_iter().enumerate() {
            let at = Self::flag_centre(app, i);
            r.text_centered(label, font, T1 * sc, at.x, at.y, 0.0, gray);
        }
        for (i, (code, _)) in flags.list().iter().enumerate() {
            let at = Self::flag_centre(app, i + FLAG_CELLS_BEFORE);
            flags.draw(code, at.x, at.y, FLAG_PX * sc);
        }
        let at = Self::flag_centre(app, self.country);
        draw_rectangle_lines(at.x - cell.x / 2.0, at.y - cell.y / 2.0, cell.x, cell.y, 2.0 * u, accent);
        let cx = r.world_w / 2.0;
        // la bandiera scelta; con AUTO quella da cui ci si collega, se la si sa
        let auto = self.country == 0;
        let shown = if auto { flags.index(&app.net_country) } else { self.country.checked_sub(FLAG_CELLS_BEFORE) };
        match shown.and_then(|i| flags.list().get(i)) {
            Some((code, name)) => {
                let text = if auto { format!("AUTO: {code} {name}") } else { format!("{code} {name}") };
                let (w, flag_w) = (r.text_width(&text, font, T1 * sc), flags::W * FLAG_PX_BIG * sc);
                let left = cx - (w + flag_w + 16.0 * sc) / 2.0;
                flags.draw(code, left + flag_w / 2.0, COUNTRY_Y * sc, FLAG_PX_BIG * sc);
                r.text_centered(&text, font, T1 * sc, left + flag_w + 16.0 * sc + w / 2.0, COUNTRY_Y * sc, 0.0, white);
            }
            None => {
                let text = if auto { "AUTO: WHERE YOU CONNECT FROM" } else { "NO FLAG" };
                r.text_centered(text, font, T1 * sc, cx, COUNTRY_Y * sc, 0.0, white);
            }
        }
        if app.touch {
            self.draw_buttons(app, KEYS_BUTTONS_Y);
        } else {
            let hint = "ARROWS OR LETTERS, THEN ENTER";
            r.text_centered(hint, font, T1 * sc, cx, KEYS_BUTTONS_Y * sc, 0.0, gray);
        }
    }

    /// L'elenco delle stanze pubbliche: CREATE A ROOM, poi una riga per stanza con l'alias, la
    /// bandiera e il nome di chi l'ha aperta.
    fn draw_list(&self, app: &App) {
        let r = &app.renderer;
        let sc = scale(app);
        let font = &app.assets.font_text;
        let (white, gray, accent) = (
            App::color(app.cfg.colors.white),
            App::color(app.cfg.colors.lgray),
            App::color(app.cfg.colors.accent),
        );
        let cx = r.world_w / 2.0;
        let line = |s: &str, y: f32, color: Color| r.text_centered(s, font, T1 * sc, cx, y * sc, 0.0, color);
        line("PUBLIC ROOMS", 108.0, white);
        line("CREATE A ROOM", ROOMS_Y, if self.row == 0 { accent } else { gray });
        let first = self.list_first();
        for (i, room) in self.rooms.iter().enumerate().skip(first).take(ROOMS_SHOWN) {
            let y = (ROOMS_Y + (i - first + 1) as f32 * ROOMS_STEP) * sc;
            let color = if self.row == i + 1 { accent } else { white };
            // tre colonne a larghezza fissa, allineate a sinistra: alias, bandiera, nome
            let glyph = T1 * sc;
            let flag_w = flags::W * FLAG_PX_TEXT * sc + 2.0 * glyph;
            let left = cx - ((ALIAS_LEN + NAME_LEN) as f32 * glyph + flag_w) / 2.0;
            let from = |x: f32, s: &str| r.text_centered(s, font, glyph, x + r.text_width(s, font, glyph) / 2.0, y, 0.0, color);
            from(left, &room.alias);
            let flag_x = left + ALIAS_LEN as f32 * glyph + flag_w / 2.0;
            app.assets.flags.draw(&room.flag, flag_x, y, FLAG_PX_TEXT * sc);
            from(flag_x + flag_w / 2.0, if room.name.is_empty() { "-" } else { &room.name });
        }
        let more = self.rooms.len().saturating_sub(first + ROOMS_SHOWN);
        let below = ROOMS_Y + (ROOMS_SHOWN as f32 + 1.0) * ROOMS_STEP;
        if self.rooms_failed {
            line("NO ANSWER FROM THE SERVER", ROOMS_Y + 2.0 * ROOMS_STEP, gray);
        } else if self.rooms.is_empty() {
            line("NOBODY IS WAITING NOW", ROOMS_Y + 2.0 * ROOMS_STEP, gray);
        } else if more > 0 {
            line(&format!("{more} MORE"), below, gray);
        }
        line(if app.touch { "BACK" } else { "ENTER TO JOIN, ESC TO GO BACK" }, ROOMS_BACK_Y, gray);
    }

    pub fn draw(&self, app: &App) {
        let r = &app.renderer;
        let sc = scale(app);
        let font = &app.assets.font_text;
        let (white, gray, accent) = (
            App::color(app.cfg.colors.white),
            App::color(app.cfg.colors.lgray),
            App::color(app.cfg.colors.accent),
        );
        let cx = r.world_w / 2.0;
        let line = |s: &str, y: f32, color: Color| r.text_centered(s, font, T1 * sc, cx, y * sc, 0.0, color);
        let blink = (self.time * 2.0) as i64 % 2 == 0;
        r.fill(BLACK);
        crate::space::draw(app, crate::space::NEUTRAL);
        // con la tastiera a schermo e con le bandiere il titolo sale
        let high = match self.phase {
            Phase::Edit(_) => self.keys,
            Phase::Country => true,
            _ => false,
        };
        let title_y = if high { KEYS_TITLE_Y } else { TITLE_Y };
        let ty = (title_y * sc / unit(app)).round() as i32 - 4;
        crate::arcade_ui::title_stripes(app, "ONLINE", ty);
        match &self.phase {
            Phase::Choose => {
                for (i, item) in ITEMS.iter().enumerate() {
                    let color = if i == self.selected { accent } else { gray };
                    let y = ITEMS_Y + i as f32 * ITEM_STEP;
                    match item {
                        Item::Quick => line("QUICK MATCH", y, color),
                        Item::Rooms => line("PUBLIC ROOMS", y, color),
                        Item::Private => line("CREATE PRIVATE ROOM", y, color),
                        Item::Join => line("JOIN WITH CODE", y, color),
                        Item::Name => {
                            let name = online::clean_name(&app.cfg.game.nickname);
                            line(&format!("NAME : {}", if name.is_empty() { "-" } else { &name }), y, color);
                        }
                        Item::Country => {
                            // la bandiera dopo la scritta; AUTO: quella da cui ci si collega
                            let country = online::own_flag(app);
                            let auto = app.cfg.game.country.is_empty();
                            if app.assets.flags.index(&country).is_some() {
                                let text = format!("COUNTRY : {}", if auto { "AUTO" } else { &country });
                                let (w, flag_w) = (r.text_width(&text, font, T1 * sc), flags::W * FLAG_PX_TEXT * sc);
                                let gap = T1 * sc / 2.0;
                                let left = cx - (w + gap + flag_w) / 2.0;
                                r.text_centered(&text, font, T1 * sc, left + w / 2.0, y * sc, 0.0, color);
                                app.assets.flags.draw(&country, left + w + gap + flag_w / 2.0, y * sc, FLAG_PX_TEXT * sc);
                            } else {
                                line(if auto { "COUNTRY : AUTO" } else { "COUNTRY : NONE" }, y, color);
                            }
                        }
                        Item::Back => line("BACK", y, color),
                    }
                }
            }
            Phase::Edit(what) => {
                let field = what.field();
                let y = if self.keys { KEYS_LABEL_Y } else { LABEL_Y };
                if self.time < self.refused {
                    line("NOT ALLOWED, CHOOSE ANOTHER", y, accent);
                } else {
                    line(field.label, y, white);
                }
                self.draw_entry(app, field);
            }
            Phase::Country => self.draw_country(app),
            Phase::Quick => {
                line("QUICK MATCH", LABEL_Y, white);
                if blink {
                    line("LOOKING FOR A PLAYER", 300.0, white);
                }
                line(if app.touch { "BACK" } else { "ESC TO LEAVE" }, BUTTONS_Y, gray);
            }
            Phase::List => self.draw_list(app),
            Phase::Wait => {
                let waiting = online::state() == LinkState::Waiting;
                let status = match online::state() {
                    LinkState::Signaling | LinkState::Idle => "CONNECTING",
                    LinkState::Waiting => "WAITING FOR THE OTHER PLAYER",
                    _ => "PLAYER FOUND",
                };
                match self.via {
                    Via::Code => {
                        let code = app.online.as_ref().map_or("", |room| room.code.as_str());
                        line("ROOM CODE", LABEL_Y, white);
                        r.text_centered(code, font, 2.0 * T1 * sc, cx, CODE_Y * sc, 0.0, accent);
                        if waiting {
                            line("GIVE THE CODE OR THIS PAGE'S LINK", 340.0, gray);
                        }
                    }
                    Via::Public | Via::Listed => {
                        line("PUBLIC ROOM", LABEL_Y, white);
                        r.text_centered(&self.alias, font, 2.0 * T1 * sc, cx, CODE_Y * sc, 0.0, accent);
                    }
                    Via::Quick { .. } => line("QUICK MATCH", LABEL_Y, white),
                }
                // chi cerca una partita non sa se la stanza è sua o di un altro: cerca e basta
                let status = match self.via {
                    Via::Quick { .. } if waiting => "LOOKING FOR A PLAYER",
                    _ => status,
                };
                if blink || !waiting {
                    line(status, 300.0, white);
                }
                line(if app.touch { "BACK" } else { "ESC TO LEAVE" }, BUTTONS_Y, gray);
            }
            Phase::Start { .. } => {
                if blink {
                    line("GET READY", 240.0, white);
                }
            }
            Phase::Fault(fault) => {
                let (first, second) = match fault {
                    Fault::NoServer => ("NO ANSWER FROM THE SERVER", "CHECK THE NETWORK AND TRY AGAIN"),
                    Fault::NoLink => ("CAN'T REACH THE OTHER PLAYER", "ONE OF THE TWO NETWORKS BLOCKS IT"),
                    Fault::RoomFull => ("THE ROOM IS FULL", "TWO PLAYERS ARE ALREADY IN"),
                    Fault::PeerLeft => ("THE OTHER PLAYER LEFT", ""),
                    Fault::Version => ("DIFFERENT GAME VERSIONS", "RELOAD THE PAGE ON BOTH SIDES"),
                    Fault::Desync => ("THE TWO MATCHES DIFFER", "THE MATCH IS OVER"),
                };
                line(first, 220.0, white);
                line(second, 260.0, gray);
                if blink {
                    line(if app.touch { "TAP TO GO ON" } else { "PRESS START" }, BUTTONS_Y, gray);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La tastiera a schermo ha un tasto per ogni carattere che si può scrivere, DEL nelle
    /// caselle che restano, e sta sopra i pulsanti OK e BACK.
    #[test]
    fn on_screen_keys_cover_the_field() {
        let (world_w, sc) = (640.0, 1.0);
        for what in [What::Name, What::Code, What::Alias] {
            let field = what.field();
            let keys = field.keys();
            let typeable = field.chars.iter().filter(|&&c| c != b' ' || field.space).count();
            assert_eq!(keys.len(), typeable);
            let cells = field.key_rows() * KEY_COLS;
            assert!(cells > keys.len(), "serve almeno una casella per DEL");
            for cell in 0..cells {
                let expected = keys.get(cell).map_or(Key::Delete, |&i| Key::Char(i));
                assert!(key_at(field, world_w, sc, key_centre(world_w, sc, cell)) == Some(expected));
            }
            let bottom = KEYS_TOP + field.key_rows() as f32 * KEY_H;
            assert!(bottom <= KEYS_BUTTONS_Y - 30.0, "la tastiera copre i pulsanti");
        }
    }
}
