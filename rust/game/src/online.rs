//! Partita online: il collegamento diretto con l'altro giocatore e la stanza in cui i due si
//! accordano prima di giocare. Nel browser il collegamento lo tiene `rust/web/net.js` (WebRTC, con
//! il server di signaling per far incontrare i due di una stanza); fuori dal browser non c'è, e
//! aprirlo dà subito `NoServer`.
//!
//! Il collegamento è uno solo e non chiama il gioco: a ogni frame gli si chiedono lo stato e i
//! pacchetti arrivati (`pump`). La logica della partita (previsione e correzione) è nel crate
//! `paddws-net`; le schermate sono in `online_ui`.

use paddws_core::{Bonus, Match, PaddleKind, Params, Side};

use crate::config::Config;
use crate::scenes::App;

/// Stato del collegamento, con gli stessi numeri di `net.js`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkState {
    /// Chiuso.
    Idle,
    /// In attesa del server di signaling.
    Signaling,
    /// Nella stanza, da soli: si aspetta l'altro.
    Waiting,
    /// L'altro c'è: si tratta il collegamento diretto.
    Negotiating,
    /// Collegati: i due canali sono aperti.
    Connected,
    /// Il server di signaling non risponde.
    NoServer,
    /// Il collegamento diretto con l'altro non riesce.
    NoLink,
    /// Nella stanza ci sono già due giocatori.
    RoomFull,
    /// L'altro se n'è andato, o il collegamento è caduto.
    PeerLeft,
}

impl LinkState {
    fn from_code(code: i32) -> Self {
        match code {
            1 => Self::Signaling,
            2 => Self::Waiting,
            3 => Self::Negotiating,
            4 => Self::Connected,
            -1 => Self::NoServer,
            -2 => Self::NoLink,
            -3 => Self::RoomFull,
            -4 => Self::PeerLeft,
            _ => Self::Idle,
        }
    }
}

/// Chi era già nella stanza è l'host: è lui a proporre la partita all'altro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Host,
    Guest,
}

/// I due canali del collegamento.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    /// Ordinato e affidabile: gli accordi prima della partita.
    Setup = 0,
    /// Senza ordine e senza ritrasmissioni: i comandi, un pacchetto a frame.
    Inputs = 1,
}

/// Pacchetto più lungo che il gioco legge: quelli dei comandi stanno sotto i 300 byte.
const MAX_PACKET: usize = 2048;

/// Entra nella stanza: `url` è l'indirizzo WebSocket del server di signaling con il nome della
/// stanza, `ice` l'elenco dei server STUN/TURN in JSON (`iceServers` di `RTCPeerConnection`).
/// Chiude il collegamento che c'era.
pub fn open(url: &str, ice: &str) {
    backend::open(url, ice);
}

/// Lascia la stanza e l'altro giocatore.
pub fn close() {
    backend::close();
}

pub fn state() -> LinkState {
    LinkState::from_code(backend::state())
}

/// None finché l'altro non è arrivato.
pub fn role() -> Option<Role> {
    match backend::role() {
        1 => Some(Role::Host),
        2 => Some(Role::Guest),
        _ => None,
    }
}

/// Manda un pacchetto all'altro; false se il collegamento non c'è (ancora o più).
pub fn send(channel: Channel, bytes: &[u8]) -> bool {
    backend::send(channel as u32, bytes)
}

/// Prossimo pacchetto arrivato sul canale, None se non ce ne sono.
pub fn recv(channel: Channel) -> Option<Vec<u8>> {
    let mut buf = vec![0u8; MAX_PACKET];
    let len = usize::try_from(backend::recv(channel as u32, &mut buf)).ok()?;
    buf.truncate(len);
    Some(buf)
}

#[cfg(target_arch = "wasm32")]
mod backend {
    unsafe extern "C" {
        fn paddws_net_open(url: *const u8, url_len: u32, ice: *const u8, ice_len: u32);
        fn paddws_net_close();
        fn paddws_net_state() -> i32;
        fn paddws_net_role() -> i32;
        fn paddws_net_send(channel: u32, bytes: *const u8, len: u32) -> bool;
        /// Lunghezza del pacchetto copiato in `out`, -1 se non ce ne sono.
        fn paddws_net_recv(channel: u32, out: *mut u8, out_len: u32) -> i32;
        /// Codice della stanza nell'indirizzo della pagina (`?room=`), copiato in `out`: la sua
        /// lunghezza, -1 se non c'è.
        fn paddws_net_linked_room(out: *mut u8, out_len: u32) -> i32;
        /// Mette il codice della stanza nell'indirizzo della pagina, che così si può mandare
        /// all'altro giocatore; vuoto lo toglie.
        fn paddws_net_share_room(code: *const u8, len: u32);
        /// Annuncia la stanza aperta al servizio dell'elenco (`base`) finché si aspetta da soli:
        /// `query` sono i parametri della stanza.
        fn paddws_net_announce(base: *const u8, base_len: u32, query: *const u8, query_len: u32);
        /// Chiede l'elenco delle stanze in attesa.
        fn paddws_net_rooms_fetch(url: *const u8, len: u32);
        /// L'elenco arrivato (una riga per stanza) copiato in `out`: la sua lunghezza, -1 se non
        /// è arrivato niente di nuovo, -2 se il servizio non ha risposto.
        fn paddws_net_rooms_take(out: *mut u8, out_len: u32) -> i32;
        /// Nazione della lingua del browser (due lettere) copiata in `out`: 2, o -1.
        fn paddws_net_region(out: *mut u8, out_len: u32) -> i32;
        /// Chiede al servizio dell'elenco la nazione da cui ci si collega.
        fn paddws_net_where_fetch(url: *const u8, len: u32);
        /// La nazione arrivata (due lettere) copiata in `out`: 2, o -1 se non c'è (ancora).
        fn paddws_net_where_take(out: *mut u8, out_len: u32) -> i32;
    }

    pub fn where_fetch(url: &str) {
        unsafe { paddws_net_where_fetch(url.as_ptr(), url.len() as u32) }
    }

    pub fn where_take(out: &mut [u8]) -> i32 {
        unsafe { paddws_net_where_take(out.as_mut_ptr(), out.len() as u32) }
    }

    pub fn announce(base: &str, query: &str) {
        unsafe { paddws_net_announce(base.as_ptr(), base.len() as u32, query.as_ptr(), query.len() as u32) }
    }

    pub fn rooms_fetch(url: &str) {
        unsafe { paddws_net_rooms_fetch(url.as_ptr(), url.len() as u32) }
    }

    pub fn rooms_take(out: &mut [u8]) -> i32 {
        unsafe { paddws_net_rooms_take(out.as_mut_ptr(), out.len() as u32) }
    }

    pub fn region(out: &mut [u8]) -> i32 {
        unsafe { paddws_net_region(out.as_mut_ptr(), out.len() as u32) }
    }

    pub fn linked_room(out: &mut [u8]) -> i32 {
        unsafe { paddws_net_linked_room(out.as_mut_ptr(), out.len() as u32) }
    }

    pub fn share_room(code: &str) {
        unsafe { paddws_net_share_room(code.as_ptr(), code.len() as u32) }
    }

    pub fn open(url: &str, ice: &str) {
        unsafe { paddws_net_open(url.as_ptr(), url.len() as u32, ice.as_ptr(), ice.len() as u32) }
    }

    pub fn close() {
        unsafe { paddws_net_close() }
    }

    pub fn state() -> i32 {
        unsafe { paddws_net_state() }
    }

    pub fn role() -> i32 {
        unsafe { paddws_net_role() }
    }

    pub fn send(channel: u32, bytes: &[u8]) -> bool {
        unsafe { paddws_net_send(channel, bytes.as_ptr(), bytes.len() as u32) }
    }

    pub fn recv(channel: u32, out: &mut [u8]) -> i32 {
        unsafe { paddws_net_recv(channel, out.as_mut_ptr(), out.len() as u32) }
    }

    /// Versione del plugin JavaScript che si aspetta il gioco (controllata da miniquad).
    #[unsafe(no_mangle)]
    pub extern "C" fn paddws_net_crate_version() -> u32 {
        1
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod backend {
    use std::sync::atomic::{AtomicBool, Ordering};

    /// Aperto: senza collegamento vale come server che non risponde.
    static OPENED: AtomicBool = AtomicBool::new(false);

    pub fn open(_url: &str, _ice: &str) {
        OPENED.store(true, Ordering::Relaxed);
    }

    pub fn close() {
        OPENED.store(false, Ordering::Relaxed);
    }

    pub fn state() -> i32 {
        if OPENED.load(Ordering::Relaxed) { -1 } else { 0 }
    }

    pub fn role() -> i32 {
        0
    }

    pub fn send(_channel: u32, _bytes: &[u8]) -> bool {
        false
    }

    pub fn recv(_channel: u32, _out: &mut [u8]) -> i32 {
        -1
    }

    pub fn linked_room(_out: &mut [u8]) -> i32 {
        -1
    }

    pub fn share_room(_code: &str) {}

    pub fn announce(_base: &str, _query: &str) {}

    pub fn rooms_fetch(_url: &str) {}

    pub fn rooms_take(_out: &mut [u8]) -> i32 {
        -2
    }

    pub fn region(_out: &mut [u8]) -> i32 {
        -1
    }

    pub fn where_fetch(_url: &str) {}

    pub fn where_take(_out: &mut [u8]) -> i32 {
        -1
    }
}

// ------------------------------------------------------------------ stanza

/// Indirizzo WebSocket del server di signaling e server STUN/TURN (JSON, `iceServers` di
/// `RTCPeerConnection`): si danno alla compilazione, con le variabili d'ambiente
/// `PADDWS_NET_SERVER` e `PADDWS_NET_ICE`. Senza il primo la partita online non c'è.
const SERVER: Option<&str> = option_env!("PADDWS_NET_SERVER");
const ICE: Option<&str> = option_env!("PADDWS_NET_ICE");
/// Indirizzo del servizio dell'elenco delle stanze pubbliche, se non è quello del server di
/// signaling con `/rooms` (`wss://host` diventa `https://host/rooms`): serve per le prove.
const LOBBY: Option<&str> = option_env!("PADDWS_NET_LOBBY");

/// Lettere del codice di una stanza.
pub const CODE_LEN: usize = 4;
/// Caratteri del nome di un giocatore, al più.
pub const NAME_LEN: usize = 8;
/// Caratteri dell'alias di una stanza pubblica, al più.
pub const ALIAS_LEN: usize = 12;
/// Alias delle stanze aperte da QUICK MATCH.
pub const QUICK_ALIAS: &str = "QUICK MATCH";

/// Nome di un giocatore come lo si mostra: lettere maiuscole e cifre, `NAME_LEN` al più (anche
/// quello che arriva dall'altro passa di qui).
pub fn clean_name(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .take(NAME_LEN)
        .collect()
}

/// Parole non accettate nei nomi e negli alias (`tools/gen_name_filter.py`): una per riga; con
/// `*` in fondo si cerca anche dentro una parola più lunga, senza solo come parola intera.
const BLOCKED: &str = include_str!("../../../assets/online/blocked.txt");

/// Il nome o l'alias `text` si può mostrare agli altri: non ha parole di `BLOCKED`, nemmeno
/// scritte con le cifre al posto delle lettere che sembrano (0 O, 1 I, 3 E, 4 A, 5 S, 7 T).
pub fn allowed(text: &str) -> bool {
    let plain: String = text
        .chars()
        .map(|c| match c.to_ascii_uppercase() {
            '0' => 'O',
            '1' => 'I',
            '3' => 'E',
            '4' => 'A',
            '5' => 'S',
            '7' => 'T',
            c => c,
        })
        .collect();
    let joined: String = plain.chars().filter(|c| *c != ' ').collect();
    let words = BLOCKED.lines().filter(|line| !line.is_empty() && !line.starts_with('#'));
    !words.into_iter().any(|line| match line.strip_suffix('*') {
        Some(word) => joined.contains(word),
        None => joined == line || plain.split(' ').any(|token| token == line),
    })
}

/// Alias di una stanza pubblica come lo si mostra: lettere maiuscole, cifre e spazi, `ALIAS_LEN`
/// al più.
pub fn clean_alias(alias: &str) -> String {
    let alias: String = alias
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ')
        .map(|c| c.to_ascii_uppercase())
        .take(ALIAS_LEN)
        .collect();
    alias.trim().to_string()
}

/// Sigla della nazione (due lettere maiuscole), o vuota.
pub fn clean_flag(flag: &str) -> String {
    let flag = flag.to_ascii_uppercase();
    if flag.len() == 2 && flag.bytes().all(|b| b.is_ascii_uppercase()) { flag } else { String::new() }
}

/// Nazione della lingua del browser, se la dice.
pub fn region() -> Option<String> {
    let mut buf = [0u8; 2];
    (backend::region(&mut buf) == 2).then(|| clean_flag(&String::from_utf8_lossy(&buf))).filter(|f| !f.is_empty())
}

/// Chiede al servizio dell'elenco da quale nazione ci si collega (la deduce dall'indirizzo di
/// rete): la risposta arriva con `take_where`.
pub fn ask_where() {
    if let Some(url) = lobby_url() {
        backend::where_fetch(&format!("{url}/where"));
    }
}

/// La risposta a `ask_where`, quando arriva e se il servizio lo sa.
pub fn take_where() -> Option<String> {
    let mut buf = [0u8; 2];
    (backend::where_take(&mut buf) == 2).then(|| clean_flag(&String::from_utf8_lossy(&buf))).filter(|f| !f.is_empty())
}

/// Valore di `game.country` di chi non vuole mostrare nessuna bandiera.
pub const NO_COUNTRY: &str = "--";

/// La nazione con cui questo giocatore si mostra agli altri: quella che ha scelto, altrimenti
/// quella da cui si collega (`App::net_country`); vuota se non ne vuole o non la si sa.
pub fn own_flag(app: &App) -> String {
    match app.cfg.game.country.as_str() {
        "" => clean_flag(&app.net_country),
        chosen => clean_flag(chosen),
    }
}

/// Indirizzo del servizio dell'elenco delle stanze pubbliche.
fn lobby_url() -> Option<String> {
    if let Some(url) = LOBBY.filter(|s| !s.is_empty()) {
        return Some(url.trim_end_matches('/').to_string());
    }
    let server = SERVER?.trim_end_matches('/');
    let host = server.strip_prefix("wss://").map(|h| format!("https://{h}"));
    let host = host.or_else(|| server.strip_prefix("ws://").map(|h| format!("http://{h}")))?;
    Some(format!("{host}/rooms"))
}

/// Una stanza pubblica in attesa, dall'elenco.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub code: String,
    pub alias: String,
    /// nome e nazione di chi l'ha aperta (vuoti se non li ha scelti)
    pub name: String,
    pub flag: String,
    /// secondi da quando è stata aperta
    pub age: u32,
}

/// Risposta del servizio dell'elenco.
pub enum Rooms {
    /// le stanze in attesa, dalla più vecchia
    Waiting(Vec<Listed>),
    /// il servizio non ha risposto
    Failed,
}

/// Chiede l'elenco delle stanze in attesa: la risposta arriva con `take_rooms`.
pub fn ask_rooms() {
    if let Some(url) = lobby_url() {
        backend::rooms_fetch(&format!("{url}?p={}", paddws_net::PROTOCOL));
    }
}

/// La risposta all'ultimo `ask_rooms`, quando arriva.
pub fn take_rooms() -> Option<Rooms> {
    if lobby_url().is_none() {
        return Some(Rooms::Failed);
    }
    let mut buf = vec![0u8; 16 * 1024];
    let len = match backend::rooms_take(&mut buf) {
        -1 => return None,
        len => match usize::try_from(len) {
            Ok(len) => len,
            Err(_) => return Some(Rooms::Failed),
        },
    };
    let text = String::from_utf8_lossy(&buf[..len.min(buf.len())]);
    Some(Rooms::Waiting(text.lines().filter_map(listed).collect()))
}

/// Una riga dell'elenco: codice, alias, nome, nazione ed età separati da `|`.
fn listed(line: &str) -> Option<Listed> {
    let mut fields = line.split('|');
    let code = fields.next()?.to_string();
    // quello che hanno scritto gli altri si mostra solo se passa il filtro
    let alias = Some(clean_alias(fields.next()?)).filter(|a| allowed(a)).unwrap_or_else(|| "ROOM".into());
    let name = Some(clean_name(fields.next()?)).filter(|n| allowed(n)).unwrap_or_default();
    let flag = clean_flag(fields.next()?);
    let age = fields.next()?.parse().ok()?;
    (code.len() == CODE_LEN && code.bytes().all(|b| b.is_ascii_uppercase())).then_some(Listed {
        code,
        alias,
        name,
        flag,
        age,
    })
}

/// Nazione del giocatore del lato `side` nella partita online (vuota se non l'ha scelta). None
/// fuori dalla partita online.
pub fn player_flag(app: &App, side: usize) -> Option<String> {
    let room = app.online.as_ref()?;
    let me = room.side()? as usize;
    Some(if side == me { own_flag(app) } else { room.peer.flag.clone() })
}

/// Nome del giocatore del lato `side` nella partita online: il suo nickname, o P1 e P2 se non
/// l'ha scelto. None fuori dalla partita online.
pub fn player_name(app: &App, side: usize) -> Option<String> {
    let room = app.online.as_ref()?;
    let me = room.side()? as usize;
    let name = if side == me { clean_name(&app.cfg.game.nickname) } else { room.peer.name.clone() };
    Some(if name.is_empty() { format!("P{}", side + 1) } else { name })
}

/// La partita online c'è: solo nel browser, e con il server dato alla compilazione.
pub fn available() -> bool {
    crate::platform::WEB && SERVER.is_some_and(|s| !s.is_empty())
}

/// Codice della stanza nell'indirizzo della pagina (`?room=ABCD`), se c'è ed è valido.
pub fn linked_code() -> Option<String> {
    let mut buf = [0u8; 16];
    let len = usize::try_from(backend::linked_room(&mut buf)).ok()?;
    let code = std::str::from_utf8(buf.get(..len)?).ok()?.to_ascii_uppercase();
    (code.len() == CODE_LEN && code.bytes().all(|b| b.is_ascii_uppercase())).then_some(code)
}

/// Perché la partita online è finita prima del tempo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    NoServer,
    NoLink,
    RoomFull,
    PeerLeft,
    /// i due giochi non sono la stessa versione, o non si accordano sulla partita
    Version,
    /// le due partite sono risultate diverse
    Desync,
}

/// Quello su cui i due si accordano: lo decide l'host, dalle sue opzioni (DIFFICULTY e ZOOM del
/// menu) e dai due schermi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    /// larghezza del campo: la più stretta delle due
    pub width: u32,
    pub difficulty: u8,
    pub zoom: u16,
    pub points: u16,
    pub seed: u32,
}

/// Quello che l'altro ha detto di sé e delle sue scelte.
#[derive(Clone, Debug, Default)]
pub struct Peer {
    /// larghezza e altezza del suo campo, arrivate con il saluto
    field: Option<(u32, u32)>,
    /// il suo nome e la sua nazione (vuoti se non li ha scelti)
    pub name: String,
    pub flag: String,
    /// cursore sulla racchetta e scelta confermata
    pub paddle: (usize, bool),
    /// cursore sui bonus, bonus presi e scelta chiusa
    pub bonus_cursor: usize,
    pub bonuses: Vec<Bonus>,
    pub bonuses_done: bool,
    /// pronto a partire: l'impronta della partita che ha preparato
    pub ready: Option<u32>,
}

/// La stanza: da quando la si apre a quando la si lascia, per tutte le partite giocate dentro.
pub struct Room {
    pub code: String,
    /// lato di questo giocatore: l'host a sinistra, l'altro a destra. None finché si è soli
    side: Option<Side>,
    greeted: bool,
    setup: Option<Setup>,
    pub peer: Peer,
    fault: Option<Fault>,
    /// partite cominciate in questa stanza
    round: u32,
    /// larghezza del campo di questo giocatore fuori dalla stanza
    own_width: u32,
}

const MSG_HELLO: u8 = 1;
const MSG_SETUP: u8 = 2;
const MSG_PADDLE: u8 = 3;
const MSG_BONUS: u8 = 4;
const MSG_READY: u8 = 5;

impl Room {
    /// Apre la stanza pubblica `code`: finché si aspetta l'altro sta nell'elenco con il suo
    /// `alias`, il nome e la nazione di chi l'ha aperta.
    pub fn open_public(app: &App, code: &str, alias: &str) -> Self {
        let room = Self::open(app, code);
        if let Some(url) = lobby_url() {
            // la chiave con cui rinnovare e togliere l'annuncio: a caso, la sa solo questa pagina
            let mut rng = paddws_core::Rng::new(crate::platform::clock_seed() ^ app.seed.rotate_left(13) ^ 0x5bd1_e995);
            let key: String = (0..16).map(|_| (b'a' + rng.below(26) as u8) as char).collect();
            let query = format!(
                "code={code}&key={key}&p={}&alias={}&name={}&flag={}",
                paddws_net::PROTOCOL,
                clean_alias(alias).replace(' ', "+"),
                clean_name(&app.cfg.game.nickname),
                own_flag(app),
            );
            backend::announce(&url, &query);
        }
        room
    }

    /// Entra nella stanza `code` (la crea, se non c'è nessuno).
    pub fn open(app: &App, code: &str) -> Self {
        // nel nome della stanza anche il protocollo: versioni diverse non si incontrano
        let url = format!("{}/paddws{}-{code}", SERVER.unwrap_or_default().trim_end_matches('/'), paddws_net::PROTOCOL);
        open(&url, ICE.filter(|s| !s.is_empty()).unwrap_or("[]"));
        backend::share_room(code);
        Self {
            code: code.to_string(),
            side: None,
            greeted: false,
            setup: None,
            peer: Peer::default(),
            fault: None,
            round: 0,
            own_width: app.cfg.resolution.width,
        }
    }

    /// Lato di questo giocatore, da quando c'è anche l'altro.
    pub fn side(&self) -> Option<Side> {
        self.side
    }

    /// Accordi presi: si può scegliere e giocare.
    pub fn setup(&self) -> Option<Setup> {
        self.setup
    }

    pub fn fault(&self) -> Option<Fault> {
        self.fault
    }

    /// Segna la stanza come finita (partite diverse, versioni diverse): la prima causa resta.
    pub fn fail(&mut self, fault: Fault) {
        self.fault.get_or_insert(fault);
    }

    /// La scelta della racchetta di questo giocatore, per lo schermo dell'altro.
    pub fn send_paddle(&self, cursor: usize, chosen: bool) {
        send(Channel::Setup, &[MSG_PADDLE, cursor as u8, u8::from(chosen)]);
    }

    /// La scelta dei bonus di questo giocatore, per lo schermo dell'altro.
    pub fn send_bonuses(&self, cursor: usize, bonuses: &[Bonus], done: bool) {
        let mut msg = vec![MSG_BONUS, cursor as u8, u8::from(done), bonuses.len() as u8];
        msg.extend(bonuses.iter().map(|&b| b as u8));
        send(Channel::Setup, &msg);
    }

    /// Pronto a partire con la partita di impronta `hash` (`paddws_net::setup_hash`).
    pub fn send_ready(&self, hash: u32) {
        let mut msg = vec![MSG_READY];
        msg.extend(hash.to_le_bytes());
        send(Channel::Setup, &msg);
    }

    /// La partita che sta per cominciare, uguale per i due: campo e regole degli accordi, bonus e
    /// racchette scelti, un seme diverso a ogni partita della stanza.
    pub fn new_match(&self, app: &App) -> Match {
        let seed = self.setup.map_or(0, |s| s.seed).wrapping_add(self.round.wrapping_mul(0x9E37_79B9)) | 1;
        let mut game = Match::new_next_paddles(app.params.clone(), app.loadout, app.paddles, seed);
        game.set_super_moves(true);
        game
    }

    /// La partita comincia: le scelte dell'altro valevano per questa, le prossime che manda sono
    /// per la rivincita.
    pub fn start_round(&mut self) {
        self.round += 1;
        self.peer = Peer {
            field: self.peer.field,
            name: std::mem::take(&mut self.peer.name),
            flag: std::mem::take(&mut self.peer.flag),
            ..Peer::default()
        };
    }

    fn receive(&mut self, app: &mut App, msg: &[u8]) -> Option<()> {
        let (&kind, body) = msg.split_first()?;
        let u32_at = |i: usize| Some(u32::from_le_bytes(body.get(i..i + 4)?.try_into().ok()?));
        let u16_at = |i: usize| Some(u16::from_le_bytes(body.get(i..i + 2)?.try_into().ok()?));
        match kind {
            MSG_HELLO => {
                let protocol = *body.first()?;
                let field = (u32_at(1)?, u32_at(5)?);
                let name_len = usize::from(*body.get(9)?);
                let name = std::str::from_utf8(body.get(10..10 + name_len)?).ok()?;
                let flag = std::str::from_utf8(body.get(10 + name_len..12 + name_len)?).unwrap_or("");
                let version = body.get(12 + name_len..)?;
                let same = protocol == paddws_net::PROTOCOL
                    && version == env!("CARGO_PKG_VERSION").as_bytes()
                    && field.1 == app.cfg.resolution.height;
                if !same {
                    self.fail(Fault::Version);
                    return Some(());
                }
                self.peer.field = Some(field);
                // un nome che non passa il filtro non si mostra: resta P1 o P2
                self.peer.name = Some(clean_name(name)).filter(|n| allowed(n)).unwrap_or_default();
                self.peer.flag = clean_flag(flag);
                if self.side == Some(Side::Left) && self.setup.is_none() {
                    let setup = Setup {
                        width: field.0.min(self.own_width),
                        difficulty: app.cfg.game.difficulty,
                        zoom: app.cfg.game.zoom,
                        // come le sfide tra due giocatori di NEXT al primo livello
                        points: crate::challenge_ui::rung(0).points,
                        seed: crate::platform::clock_seed() ^ app.seed,
                    };
                    let mut msg = vec![MSG_SETUP];
                    msg.extend(setup.width.to_le_bytes());
                    msg.push(setup.difficulty);
                    msg.extend(setup.zoom.to_le_bytes());
                    msg.extend(setup.points.to_le_bytes());
                    msg.extend(setup.seed.to_le_bytes());
                    send(Channel::Setup, &msg);
                    self.agree(app, setup);
                }
            }
            MSG_SETUP if self.side == Some(Side::Right) && self.setup.is_none() => {
                let setup = Setup {
                    width: u32_at(0)?,
                    difficulty: *body.get(4)?,
                    zoom: u16_at(5)?,
                    points: u16_at(7)?.max(1),
                    seed: u32_at(9)?,
                };
                // l'host non può chiedere un campo più largo di quello che ci sta
                if setup.width == 0 || setup.width > self.own_width {
                    self.fail(Fault::Version);
                    return Some(());
                }
                self.agree(app, setup);
            }
            MSG_PADDLE => {
                let cursor = usize::from(*body.first()?);
                self.peer.paddle = (cursor.min(PaddleKind::COUNT - 1), *body.get(1)? != 0);
            }
            MSG_BONUS => {
                let n = usize::from(*body.get(2)?).min(3);
                let mut bonuses = Vec::new();
                for &code in body.get(3..3 + n)? {
                    let bonus = *Bonus::PICKABLE.iter().find(|&&b| b as u8 == code)?;
                    if !bonuses.contains(&bonus) {
                        bonuses.push(bonus);
                    }
                }
                self.peer.bonus_cursor = usize::from(*body.first()?).min(Bonus::PICKABLE.len() - 1);
                self.peer.bonuses_done = *body.get(1)? != 0 && bonuses.len() == 3;
                self.peer.bonuses = bonuses;
            }
            MSG_READY => self.peer.ready = Some(u32_at(0)?),
            _ => {}
        }
        Some(())
    }

    /// Accordi presi: il campo e le regole del gioco diventano quelli della stanza (`leave` rimette
    /// quelli di prima).
    fn agree(&mut self, app: &mut App, setup: Setup) {
        self.setup = Some(setup);
        app.set_field_width(setup.width);
        app.params = room_params(&setup, app.cfg.resolution.height);
    }
}

/// Regole della partita online: quelle di fabbrica, con il campo, la velocità della palla e lo
/// zoom degli accordi. Le altre regolazioni del file di configurazione qui non valgono: i due
/// devono giocare la stessa partita.
fn room_params(setup: &Setup, height: u32) -> Params {
    let mut cfg = Config::default();
    cfg.resolution.width = setup.width;
    cfg.resolution.height = height;
    cfg.game.difficulty = setup.difficulty;
    cfg.game.zoom = setup.zoom;
    Params::new(&cfg.tuning())
}

/// A ogni frame, con una stanza aperta: stato del collegamento e messaggi dell'altro.
pub fn pump(app: &mut App) {
    let Some(mut room) = app.online.take() else { return };
    match state() {
        LinkState::NoServer => room.fail(Fault::NoServer),
        LinkState::NoLink => room.fail(Fault::NoLink),
        LinkState::RoomFull => room.fail(Fault::RoomFull),
        LinkState::PeerLeft => room.fail(Fault::PeerLeft),
        LinkState::Connected => {
            if !std::mem::replace(&mut room.greeted, true) {
                room.side = Some(if role() == Some(Role::Guest) { Side::Right } else { Side::Left });
                let mut msg = vec![MSG_HELLO, paddws_net::PROTOCOL];
                msg.extend(room.own_width.to_le_bytes());
                msg.extend(app.cfg.resolution.height.to_le_bytes());
                let name = clean_name(&app.cfg.game.nickname);
                msg.push(name.len() as u8);
                msg.extend(name.as_bytes());
                // la nazione: due lettere, o due zeri
                let flag = own_flag(app);
                msg.extend(flag.as_bytes().iter().copied().chain([0, 0]).take(2));
                msg.extend(env!("CARGO_PKG_VERSION").as_bytes());
                send(Channel::Setup, &msg);
            }
            while let Some(msg) = recv(Channel::Setup) {
                if room.receive(app, &msg).is_none() {
                    room.fail(Fault::Version);
                }
            }
        }
        _ => {}
    }
    app.online = Some(room);
}

/// Lascia la stanza: chiude il collegamento e rimette il campo e le regole di questo giocatore.
pub fn leave(app: &mut App) {
    close();
    if let Some(room) = app.online.take() {
        backend::share_room("");
        app.run = None;
        if room.setup.is_some() {
            app.set_field_width(room.own_width);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Il filtro lascia passare i nomi innocenti, anche quelli che contengono per caso una parola
    /// corta della lista, e ferma le parole della lista, anche scritte con le cifre.
    #[test]
    fn name_filter() {
        let fine = [
            "", "ANNA", "BRUNO99X", "PETER", "FRANCESC", "REGINA", "SEGA", "INFERNO", "PEACOCK", "SUCCESSO",
            "YOSHITAK", "PENISOLA", "TROIANO", "NEGRONI", "ANNA ROOM 1", "QUICK MATCH", "PUBLIC ROOM", "ROOM",
        ];
        for text in fine {
            assert!(allowed(text), "{text} deve passare");
        }
        let blocked = [
            "FUCK", "FUCKYOU1", "F0TTITI", "MERDA", "C4ZZ0", "SH1T", "A55", "BIG ASS", "PORCODIO", "D10CANE",
            "HITLER88", "STRONZO", "NAZI", "VAFFANCULO", "PUTTANA",
        ];
        for text in blocked {
            assert!(!allowed(text), "{text} non deve passare");
        }
    }

    #[test]
    fn blocked_words_are_well_formed() {
        let words: Vec<&str> = BLOCKED.lines().filter(|line| !line.starts_with('#')).collect();
        assert!(words.len() > 300);
        for line in words {
            let word = line.strip_suffix('*').unwrap_or(line);
            assert!(word.len() >= 3 && word.bytes().all(|b| b.is_ascii_uppercase()), "riga {line:?}");
        }
    }

    /// Le righe dell'elenco delle stanze: campi ripuliti, testi che non passano il filtro
    /// sostituiti, righe rotte scartate.
    #[test]
    fn listed_rooms() {
        let room = listed("ABCD|MY ROOM|ANNA|IT|12").expect("riga valida");
        assert_eq!((room.code.as_str(), room.alias.as_str(), room.name.as_str()), ("ABCD", "MY ROOM", "ANNA"));
        assert_eq!((room.flag.as_str(), room.age), ("IT", 12));
        let room = listed("ABCD|FUCK OFF|MERDA|italy|3").expect("riga valida");
        assert_eq!((room.alias.as_str(), room.name.as_str(), room.flag.as_str()), ("ROOM", "", ""));
        assert!(listed("ABC|X|Y|IT|1").is_none());
        assert!(listed("ABCD|X|Y|IT").is_none());
        assert!(listed("").is_none());
    }
}
