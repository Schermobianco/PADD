//! Scene: attract, menu, scelta dei bonus e della racchetta NEXT, presentazione delle mosse
//! speciali, partita, schermate di CHALLENGE (con OMEGA), JUKEBOX.

use std::f32::consts::FRAC_PI_2;

use macroquad::prelude::*;
use paddws_core::challenge::{LEVELS, OMEGA_LEVEL, RUNGS, Score, Table};
use paddws_core::fixed::to_f32;
use paddws_sid::Call;
use paddws_core::{
    Bonus, Cpu, DIFFICULTY_LEVELS, Event, Input, Match, PaddleKind, Params, Rng, Side, Special, TICK_HZ, Tuning,
};

use crate::attract::{self, Attract, AttractArt, Hud};
use crate::backdrop::{Backdrop, Theme};
use crate::stands::Stands;
use crate::laser;
use crate::launcher;
use crate::multimouse;
use crate::challenge_ui::{self, Challenger, Clear, Continue, Initials, Intro, Run, Scores, Warning};
use crate::config::{self, Config, CrtKnob, Rgb};
use crate::encoder::{self, Action, Encoders};
use crate::ending_ui::Ending;
use crate::gamepad::{self, Control};
use crate::gesture::{Dir, Gesture, Stick};
use crate::input::{self, PadKeys};
use crate::jukebox::Jukebox;
use crate::moves_ui::HowTo;
use crate::mouse;
use crate::next_ui::{self, NextFx, Pick};
use crate::online::{self, Channel, Fault, Room};
use crate::online_ui::Lobby;
use crate::paddle_ui::PaddlePick;
use crate::platform;
use crate::render::{GameFont, Renderer};
use crate::touch;

const PHYSICS_STEP: f64 = 1.0 / TICK_HZ as f64;
/// evita la "spirale della morte" dopo un blocco
const MAX_FRAME_TIME: f64 = 0.25;
/// lampo bianco quando viene segnato un punto
const FLASH_TIME: f64 = 0.05;
/// conto alla rovescia (3, 2, 1) prima del primo servizio
const COUNTDOWN_TIME: f64 = 3.0;
/// spostamenti più lunghi in un tick sono teletrasporti: niente interpolazione
const SNAP_DISTANCE: f32 = 40.0;

/// Scatto in avanti a schermo: la racchetta raggiunge la nuova x dimezzando la distanza ogni
/// 1/60 s (almeno 6 pixel arcade), in circa 5 frame invece di teletrasportarsi, come nel core
/// MiSTer. Solo grafica: la logica resta istantanea. `unit` è un pixel dello schermo 320x240.
/// Un pezzo della mezzeria, senza le righe `hole` (da, a) se ci sono: lì passa la scritta del bonus.
fn net_rect(x: f32, y: f32, w: f32, h: f32, color: Color, hole: Option<(f32, f32)>) {
    match hole {
        Some((a, b)) if y < b && y + h > a => {
            if y < a {
                draw_rectangle(x, y, w, a - y, color);
            }
            if y + h > b {
                draw_rectangle(x, b, w, y + h - b, color);
            }
        }
        _ => draw_rectangle(x, y, w, h, color),
    }
}

fn slide(cur: f32, target: f32, dt: f64, unit: f32) -> f32 {
    let d = target - cur;
    if d.abs() > 100.0 * unit {
        return target; // nuova partita: nessuna animazione
    }
    let frames = (dt * 60.0) as f32;
    let step = (d.abs() * (1.0 - 0.5f32.powf(frames)))
        .max(6.0 * unit * frames)
        .min(d.abs());
    cur + step * d.signum()
}

pub struct Assets {
    pub font_text: GameFont,
    pub font_score: GameFont,
    pub titles: crate::titles::Titles,
    pub portraits: crate::portraits::Portraits,
    pub story: crate::story::Story,
    pub flags: crate::flags::Flags,
}

/// Effetti del SID: i bit degli eventi di `paddws_sid::player::effect_of` (come `sid_events` di
/// pong_top.v).
const SFX_WALL: u16 = 1 << 0;
const SFX_HIT: u16 = 1 << 1;
const SFX_BOOST: u16 = 1 << 2;
const SFX_SCORE: u16 = 1 << 3;
const SFX_COIN: u16 = 1 << 4;
const SFX_MOVE: u16 = 1 << 5;
const SFX_SPECIAL_HIT: u16 = 1 << 6;
const SFX_LASER: u16 = 1 << 7;
/// rimbalzo della pallina del continue quando tocca terra
const SFX_BOUNCE: u16 = 1 << 8;

/// I suoni degli eventi di un frame (anche di più tick), da suonare con `App::play_frame`.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameSound {
    /// effetti del SID (`SFX_*`)
    sid: u16,
    /// voce di partita: l'urlo della mossa speciale al colpo, insieme alla scritta (`special_hit`),
    /// o YOU WIN / PERFECT a fine partita, che vincono sugli urli
    shout: Option<Call>,
}

impl FrameSound {
    pub fn add(&mut self, event: Event) {
        self.sid |= match event {
            Event::Wall => SFX_WALL,
            Event::Hit => SFX_HIT,
            Event::Boost => SFX_BOOST,
            Event::Score => SFX_SCORE,
            // NEXT: capsula raccolta, bonus attivato, colpo con il SUPER, salto del TELEPORT
            Event::Collect => SFX_WALL,
            Event::Activate | Event::Teleport => SFX_BOOST,
            Event::Super => SFX_SCORE,
            // tipi di racchetta: sparo del BLASTER (laser), rimbalzo sulla barriera del GUARDIAN
            Event::Fire => SFX_LASER,
            Event::Barrier => SFX_WALL,
            // mosse speciali: i loro effetti, e l'urlo con il nome della mossa
            Event::Straight | Event::Rise => SFX_MOVE,
            Event::SpecialHit => SFX_SPECIAL_HIT,
        };
    }

    /// Colpo di una mossa speciale: l'urlo con il suo nome parte insieme al tiro e alla scritta.
    pub fn special_hit(&mut self, special: Special) {
        self.shout = self.shout.or(Some(match special {
            Special::Straight => Call::Straight,
            Special::Rise => Call::Rise,
        }));
    }
}

/// Musiche del SID (tools/gen_sid_music.py), suonate in tempo reale dal SID Rust (`music`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Song {
    Title,
    Intro,
    Clear,
    Continue,
    GameOver,
    Champion,
    /// CHALLENGE: il tema dell'avversario, in partita contro la CPU
    Theme(PaddleKind),
    /// il finale della CHALLENGE: ENDING se la ROM ce l'ha, altrimenti CHAMPION
    Ending,
    /// OMEGA: la sezione della sua forma (0 ARCADE ... 6 GUARDIAN, OMEGA0-OMEGA6)
    Omega(u8),
}

/// Con l'easter egg (`App::egg`) al posto della canzone del titolo suona quella del finale.
fn egg_song(song: Option<Song>, egg: bool) -> Option<Song> {
    match song {
        Some(Song::Title) if egg => Some(Song::Ending),
        s => s,
    }
}

impl Song {
    /// Numero della canzone nella ROM del SID, cercato per nome (`SID_SONG_*` di sid_music.vh, in
    /// minuscolo): così una canzone nuova nella ROM non sposta le altre. Le musiche di sottofondo
    /// e i temi si ripetono da soli (le loro tracce ricominciano), i jingle finiscono. 0 (silenzio)
    /// se il nome non c'è.
    fn number(self) -> u8 {
        static ROM: std::sync::OnceLock<paddws_sid::Rom> = std::sync::OnceLock::new();
        let rom = ROM.get_or_init(paddws_sid::Rom::builtin);
        let name = match self {
            Song::Title => "title".to_string(),
            Song::Intro => "intro".into(),
            Song::Clear => "clear".into(),
            Song::Continue => "continue".into(),
            Song::GameOver => "game_over".into(),
            Song::Champion => "champion".into(),
            Song::Theme(kind) => format!("theme_{}", kind.name()),
            Song::Omega(form) => format!("omega{form}"),
            Song::Ending => return rom.song_number("ending").unwrap_or_else(|| Song::Champion.number()),
        };
        rom.song_number(&name).unwrap_or(0)
    }
}

/// Numero della voce del nome di OMEGA nella ROM delle voci (`VOICE_OMEGA` di sid_voices.vh,
/// cercato per nome come le canzoni); 0 se manca.
fn omega_voice() -> u8 {
    static ID: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *ID.get_or_init(|| {
        include_str!("../../../mister/rtl/gen/sid_voices.vh")
            .lines()
            .find_map(|l| {
                let v = l.trim().strip_prefix("localparam [3:0] VOICE_OMEGA")?.trim_start().strip_prefix('=')?;
                v.split_once('d')?.1.trim().trim_end_matches(';').trim().parse().ok()
            })
            .unwrap_or(0)
    })
}

/// GAME TYPE e PLAYERS letti dalla configurazione: (evo, next, giocatori, VS CPU). NEXT è la
/// scalata e non ha PLAYERS: i giocatori restano quelli scelti per CLASSIC ed EVO. Il
/// "challenge" delle versioni di prima (PLAYERS CHALLENGE, da soli contro la scala di CPU) porta
/// a NEXT con qualsiasi GAME TYPE, e per CLASSIC ed EVO vale VS CPU; in EVO non si gioca da soli.
fn mode_of(game_type: &str, players: &str) -> (bool, bool, u8, bool) {
    let next = game_type == "next" || players == "challenge";
    let evo = game_type == "evo" && !next;
    let (players, cpu) = match players {
        "cpu" | "challenge" => (2, true),
        "one" if !evo => (1, false),
        _ => (2, false),
    };
    (evo, next, players, cpu)
}

/// Nomi di GAME TYPE e PLAYERS da salvare nella configurazione (il contrario di `mode_of`).
fn mode_names(evo: bool, next: bool, players: u8, cpu: bool) -> (&'static str, &'static str) {
    let game_type = if next {
        "next"
    } else if evo {
        "evo"
    } else {
        "classic"
    };
    let players = match (players, cpu) {
        (1, _) => "one",
        (_, true) => "cpu",
        _ => "two",
    };
    (game_type, players)
}

/// Stato condiviso tra le scene.
pub struct App {
    pub cfg: Config,
    pub config_path: std::path::PathBuf,
    pub params: Params,
    pub renderer: Renderer,
    pub assets: Assets,
    /// CLASSIC ed EVO (PLAYERS): giocatori e, in due, se il giocatore di destra è il computer.
    /// In NEXT non contano e restano quelli dell'ultima scelta per CLASSIC ed EVO.
    pub players: u8,
    pub cpu: bool,
    pub evo: bool,
    /// GAME TYPE NEXT: la scalata contro le CPU (`Run`), o l'allenamento contro un avversario
    pub next: bool,
    /// bonus scelti da ciascun giocatore per la partita NEXT
    pub loadout: [[Bonus; 3]; 2],
    /// tipi di racchetta scelti per la partita NEXT
    pub paddles: [Option<PaddleKind>; 2],
    /// NEXT, voce OPPONENT del menu (con l'allenamento sbloccato, `Game::training`): None per la
    /// scalata, altrimenti il livello (da 0) dell'avversario dell'allenamento. Non si salva: a
    /// ogni accensione si riparte da LADDER.
    pub opponent: Option<usize>,
    /// scalata o allenamento in corso, e classifica
    pub run: Option<Run>,
    pub scores: Table,
    pub on_raspberry: bool,
    pub quit: bool,
    /// partite con seme diverso a ogni avvio
    pub seed: u32,
    pub attract: AttractArt,
    /// crediti inseriti (contano solo senza Free Play)
    pub credits: u8,
    /// lo Start del giocatore 2 nell'attract ha pagato due crediti (o Free Play): PLAY in NEXT
    /// comincia la scalata con la sfida tra i due (`PaddlePick::opening_duel`)
    pub duel_start: bool,
    /// si gioca con il touch: in pausa compaiono i comandi da toccare
    pub touch: bool,
    /// encoder del cabinato (Raspberry Pi) o mouse come spinner, ed eventi dell'ultimo frame
    pub encoders: Option<Encoders>,
    pub knob_events: Vec<encoder::Event>,
    /// il mouse letto come spinner (cursore catturato)
    pub mouse: mouse::Spinner,
    /// gamepad e stick arcade dei due giocatori, e se l'ultimo comando usato è stato un gamepad
    /// (la HOW TO PLAY mostra allora i comandi del joystick)
    pub pads: gamepad::Pads,
    pub pad_used: bool,
    /// musica che sta suonando, e la musica del SID suonata in tempo reale
    pub music: Option<Song>,
    pub sid_music: crate::music::SidMusic,
    /// easter egg (iniziali "RED", `challenge_ui::egg_after`): fino allo spegnimento, mai nella
    /// configurazione
    pub egg: bool,
    /// l'attract dopo il titolo mostra la storia un giro sì e uno no (`story::Intro`): tocca a lei
    pub story_turn: bool,
    /// partita lasciata per il menu (pausa, Esc, encoder): la voce RESUME la riprende
    pub suspended: Option<Box<Play>>,
    /// partita online: la stanza aperta (`online::pump` a ogni frame, `online::leave` uscendo)
    pub online: Option<Room>,
    /// partita online: la nazione da cui ci si collega (dal servizio dell'elenco, o dalla lingua
    /// del browser finché non risponde); vuota se non la si sa. Vale per chi non ne ha scelta una
    pub net_country: String,
}

impl App {
    pub fn color(c: Rgb) -> Color {
        Color::from_rgba(c[0], c[1], c[2], 255)
    }

    /// Accende o spegne l'easter egg: giallo e rosso scambiati in tutto quello che si disegna
    /// (`Renderer::set_color_swap`) e la canzone del finale al posto di quella del titolo
    /// (`egg_song`). Si vede subito, già nella classifica dopo le iniziali.
    pub fn set_egg(&mut self, on: bool) {
        self.egg = on;
        self.renderer.set_color_swap(on);
    }

    /// Cambia la larghezza del campo (nel browser, quando cambia la tela): parametri del core e
    /// coordinate del disegno. Solo fuori dalla partita: chi ha uno stato del campo va rifatto.
    pub fn set_field_width(&mut self, width: u32) {
        self.cfg.resolution.width = width;
        self.params = Params::new(&self.cfg.tuning());
        self.renderer.set_world_width(width);
    }

    /// GAME TYPE e PLAYERS della configurazione (`Game::game_type`, `Game::players`, vedi
    /// `mode_of`).
    pub fn load_mode(&mut self) {
        let g = &self.cfg.game;
        (self.evo, self.next, self.players, self.cpu) = mode_of(&g.game_type, &g.players);
    }

    /// Salva GAME TYPE e PLAYERS scelti nel menu (nel browser nel localStorage), per ritrovarli
    /// alla prossima accensione.
    fn save_mode(&mut self) {
        let (game_type, players) = mode_names(self.evo, self.next, self.players, self.cpu);
        (self.cfg.game.game_type, self.cfg.game.players) = (game_type.into(), players.into());
        config::save_preferences(&self.config_path, &self.cfg);
    }

    /// Il giocatore di destra è il computer: nella scalata e nell'allenamento, o in CLASSIC ed EVO
    /// con PLAYERS VS CPU.
    pub fn vs_cpu(&self) -> bool {
        self.run.is_some() || self.cpu
    }

    /// La partita lasciata per il menu non si riprende più (se ne sceglie un'altra o si esce).
    pub fn drop_suspended(&mut self) {
        if self.suspended.take().is_some() {
            self.run = None;
        }
    }

    /// Click di un encoder in questo frame.
    pub fn knob_clicked(&self) -> bool {
        self.knob_events.iter().any(|e| e.action == Action::Click)
    }

    /// Il mouse fa da spinner del giocatore 1.
    pub fn mouse_spinner(&self) -> bool {
        self.encoders.as_ref().is_some_and(Encoders::is_mouse)
    }

    /// Mouse come spinner: 0 spento, 1 del giocatore 1, 2 uno per giocatore.
    pub fn mouse_mice(&self) -> u8 {
        self.encoders.as_ref().map_or(0, Encoders::mice)
    }

    /// Encoder all'avvio: quelli del cabinato se ci sono, altrimenti il mouse se fa da spinner.
    pub fn open_encoders(cfg: &Config) -> Option<Encoders> {
        let two = cfg.mouse.two_mice && multimouse::available();
        let enc = Encoders::open(&cfg.encoder)
            .or_else(|| cfg.mouse.spinner.then(|| Encoders::mouse(cfg.mouse.travel_pixels, two)));
        touch::set_mouse_spinner(enc.as_ref().is_some_and(Encoders::is_mouse));
        enc
    }

    /// Mouse come spinner (voce del menu): `mice` 0 spento, 1 del giocatore 1, 2 uno per
    /// giocatore (dove i mouse si leggono uno per uno); salva la scelta. Con gli encoder del
    /// cabinato il mouse non serve e la voce non c'è.
    fn set_mouse_mice(&mut self, mice: u8) {
        if self.encoders.as_ref().is_some_and(|e| !e.is_mouse()) {
            return;
        }
        let mice = if multimouse::available() { mice.min(2) } else { mice.min(1) };
        self.cfg.mouse.spinner = mice > 0;
        if mice > 0 {
            self.cfg.mouse.two_mice = mice == 2;
        }
        self.encoders = (mice > 0).then(|| Encoders::mouse(self.cfg.mouse.travel_pixels, mice == 2));
        // i due mouse si riassegnano: il primo che si muove è del giocatore 1
        self.mouse.forget();
        touch::set_mouse_spinner(mice > 0);
        config::save_preferences(&self.config_path, &self.cfg);
    }

    pub fn hud(&self) -> Hud {
        Hud {
            credits: if self.cfg.game.free_play {
                None
            } else {
                Some(self.credits)
            },
            next: self.next,
        }
    }

    /// Fa suonare `want` (o il silenzio, con il rilascio delle note); la musica cambia solo quando
    /// cambia quella richiesta, e riparte da capo. Il volume segue MUSIC VOLUME anche mentre la
    /// canzone suona; a 0 non suona nessuna musica.
    pub fn set_music(&mut self, want: Option<Song>) {
        self.sid_music.set_gain(config::volume_gain(self.cfg.game.music_volume));
        self.sid_music.set_fx_gain(config::volume_gain(self.cfg.game.effects_volume));
        let want = want.filter(|_| self.cfg.game.music_volume > 0);
        if want == self.music {
            return;
        }
        self.sid_music.set_song(want.map_or(0, Song::number));
        self.music = want;
    }

    /// Tempo della musica: più veloce al match point, rallentata nel bullet time (vedi
    /// `Scene::tempo`).
    pub fn set_tempo(&mut self, (fast, slow): (bool, bool)) {
        self.sid_music.set_tempo(fast, slow);
    }

    pub fn scale(&self) -> f32 {
        to_f32(self.params.scale)
    }

    /// Gettone inserito: l'effetto più importante, non rallenta mai.
    pub fn play_coin(&self) {
        self.sid_music.effect(SFX_COIN, false);
    }

    /// Continue: la pallina tocca terra (il rimbalzo, non più nella canzone).
    pub fn play_bounce(&self) {
        self.sid_music.effect(SFX_BOUNCE, false);
    }

    /// CHALLENGE: il nome dell'avversario, detto dal SID con il trucco di $D418 (intanto la musica
    /// tace), al volume degli effetti.
    pub fn announce(&self, kind: PaddleKind) {
        self.sid_music.say(kind as u8);
    }

    /// Presentazione di OMEGA: il suo nome ("O-MAY-GAAA"), detto come quelli degli avversari.
    pub fn announce_omega(&self) {
        self.sid_music.say(omega_voice());
    }

    /// Scelta della racchetta: il nome della racchetta sommato all'uscita come le voci di partita,
    /// così la musica non si ferma; interrompe quello di prima.
    pub fn announce_paddle(&self, kind: PaddleKind) {
        self.sid_music.call_name(kind as u8);
    }

    /// Fine della presentazione: il nome dell'avversario si ferma, se c'è ancora.
    pub fn stop_announce(&self) {
        self.sid_music.stop_voice();
    }

    /// L'effetto di un evento fuori dalla partita (menu, scelte, attract).
    pub fn play(&self, event: Event) {
        let mut sound = FrameSound::default();
        sound.add(event);
        self.play_frame(sound, false);
    }

    /// Una delle voci di partita "da SID" (gli urli delle mosse, READY, GO, YOU WIN, PERFECT):
    /// la suona il SID Rust sopra musica ed effetti, al volume degli effetti.
    pub fn say(&self, call: Call) {
        self.sid_music.call(call);
    }

    /// I suoni degli eventi di un frame, come il MiSTer: l'urlo della mossa speciale attivata e un
    /// solo effetto del SID sulla voce 3, scelto per priorità (`paddws_sid::player::effect_of`),
    /// che interrompe quello in corso; con `slow` (bullet time) a metà velocità, un'ottava sotto.
    pub fn play_frame(&self, sound: FrameSound, slow: bool) {
        if let Some(call) = sound.shout {
            self.say(call);
        }
        if sound.sid != 0 {
            self.sid_music.effect(sound.sid, slow);
        }
    }

    /// Schermo intero, come lo mostra la voce del menu: nel browser quello vero della pagina.
    pub fn fullscreen(&self) -> bool {
        if platform::WEB { platform::web_fullscreen() } else { self.cfg.game.fullscreen }
    }

    pub fn toggle_fullscreen(&mut self) {
        if platform::WEB {
            // nel browser decide la pagina (`rust/web/fullscreen.js`): niente preferenza salvata
            platform::set_web_fullscreen(!platform::web_fullscreen());
            return;
        }
        self.cfg.game.fullscreen = !self.cfg.game.fullscreen;
        set_fullscreen(self.cfg.game.fullscreen);
        config::save_preferences(&self.config_path, &self.cfg);
    }

    pub fn toggle_crt(&mut self) {
        self.cfg.crt_effects.enabled = !self.cfg.crt_effects.enabled;
        config::save_preferences(&self.config_path, &self.cfg);
    }

    pub fn toggle_crt_type(&mut self) {
        self.cfg.crt_effects.light = !self.cfg.crt_effects.light;
        config::save_preferences(&self.config_path, &self.cfg);
    }

    /// Un passo di una regolazione del filtro CRT (`step` come in `Menu::change`): si vede
    /// subito, `Renderer::update_layout` segue i parametri.
    pub fn step_crt(&mut self, knob: CrtKnob, step: i8) {
        let rows = self.renderer.world_h;
        self.cfg.crt_effects.step(knob, step, rows);
        config::save_preferences(&self.config_path, &self.cfg);
    }

    /// I parametri del filtro CRT tornano quelli di default; restano acceso o spento e il tipo.
    pub fn reset_crt(&mut self) {
        let (enabled, light) = (self.cfg.crt_effects.enabled, self.cfg.crt_effects.light);
        self.cfg.crt_effects = config::Crt { enabled, light, ..config::Crt::default() };
        config::save_preferences(&self.config_path, &self.cfg);
    }

    /// Passa al livello di difficoltà successivo (vale dalla prossima partita).
    pub fn next_difficulty(&mut self) {
        self.cfg.game.difficulty = (self.cfg.game.difficulty.min(DIFFICULTY_LEVELS - 1) + 1) % DIFFICULTY_LEVELS;
        self.params = Params::new(&self.cfg.tuning());
        config::save_preferences(&self.config_path, &self.cfg);
    }
}

pub enum Scene {
    Attract(Attract),
    Menu(Menu),
    Pick(Pick),
    Paddles(PaddlePick),
    HowTo(HowTo),
    Game(Box<Play>),
    Demo(Box<Demo>),
    Intro(Intro),
    Challenger(Challenger),
    Clear(Clear),
    Continue(Continue),
    Initials(Initials),
    Scores(Scores),
    Ending(Ending),
    /// l'allarme prima di OMEGA
    Warning(Warning),
    Jukebox(Jukebox),
    /// partita online: stanza, attesa dell'altro, via alla partita
    Online(Lobby),
    /// la storia nell'attract, dopo il titolo un giro sì e uno no
    Story(crate::story::Intro),
}

impl Scene {
    /// Aggiorna la scena; restituisce la prossima scena se cambia.
    pub fn update(&mut self, app: &mut App, dt: f64) -> Option<Scene> {
        match self {
            Scene::Attract(s) => update_attract(s, app, dt),
            Scene::Menu(s) => s.update(app, dt),
            Scene::Pick(s) => s.update(app, dt),
            Scene::Paddles(s) => s.update(app, dt),
            Scene::HowTo(s) => s.update(app, dt),
            Scene::Game(s) => s.update(app, dt),
            Scene::Demo(s) => s.update(app, dt),
            Scene::Intro(s) => s.update(app, dt),
            Scene::Challenger(s) => s.update(app, dt),
            Scene::Clear(s) => s.update(app, dt),
            Scene::Continue(s) => s.update(app, dt),
            Scene::Initials(s) => s.update(app, dt),
            Scene::Scores(s) => s.update(app, dt),
            Scene::Ending(s) => s.update(app, dt),
            Scene::Warning(s) => s.update(app, dt),
            Scene::Jukebox(s) => s.update(app, dt),
            Scene::Online(s) => s.update(app, dt),
            Scene::Story(s) => s.update(app, dt),
        }
    }

    /// La scena fa parte della partita online: fuori da queste la stanza si lascia.
    pub fn online(&self) -> bool {
        matches!(self, Scene::Online(_) | Scene::Paddles(_) | Scene::Pick(_) | Scene::Intro(_) | Scene::Game(_))
    }

    /// La scena legge le voci del SID (`scope`): la partita contro OMEGA (la rete segue il basso)
    /// e il JUKEBOX.
    pub fn uses_scope(&self) -> bool {
        match self {
            Scene::Game(s) => s.omega(),
            Scene::Jukebox(_) => true,
            _ => false,
        }
    }

    /// Musica della scena: il titolo nell'attract (se ha i suoni) e nei menu, i jingle di
    /// CHALLENGE, il game over a fine partita; in partita e nella demo silenzio, tranne in CHALLENGE
    /// contro la CPU (non nella sfida tra due giocatori), dove suona il tema dell'avversario del
    /// livello. Con MUSIC VOLUME a 0 (`game.music_volume`) nessuna musica, gli effetti restano; con
    /// ATTRACT SOUND spento l'attract è muto, musica compresa.
    pub fn music(&self, app: &App) -> Option<Song> {
        if app.cfg.game.music_volume == 0 {
            return None;
        }
        egg_song(self.scene_music(app), app.egg)
    }

    fn scene_music(&self, app: &App) -> Option<Song> {
        match self {
            Scene::Attract(_) | Scene::Scores(_) | Scene::Story(_) => app.cfg.game.attract_sound.then_some(Song::Title),
            // il menu e le scelte che seguono suonano il titolo come l'attract: ATTRACT SOUND
            // spegne anche loro
            Scene::Menu(_) | Scene::Pick(_) | Scene::Paddles(_) | Scene::HowTo(_) | Scene::Online(_) => {
                app.cfg.game.attract_sound.then_some(Song::Title)
            }
            Scene::Game(s) => match (s.game_over, &s.challenge) {
                // l'allenamento finisce come le altre partite, con il GAME OVER
                (Some(_), None) => Some(Song::GameOver),
                (Some(_), Some(_)) if s.training => Some(Song::GameOver),
                (None, Some((level, _))) if *level == OMEGA_LEVEL => Some(Song::Omega(s.omega_form())),
                (None, Some((level, _))) => Some(Song::Theme(RUNGS[*level].kind)),
                // sfida della CHALLENGE, partita online o NEXT a due fuori dalla scalata: il tema di un avversario a caso
                (None, None) if s.duel.is_some() || s.online.is_some() || s.fx.is_some() => Some(Song::Theme(s.theme)),
                _ => None,
            },
            Scene::Demo(_) => None,
            // nuovo sfidante: il jingle della presentazione, da capo
            Scene::Intro(_) | Scene::Challenger(_) => Some(Song::Intro),
            Scene::Clear(s) => Some(if s.last() { Song::Champion } else { Song::Clear }),
            Scene::Continue(s) => Some(if s.game_over() { Song::GameOver } else { Song::Continue }),
            Scene::Initials(_) => Some(Song::Champion),
            Scene::Ending(_) => Some(Song::Ending),
            // l'allarme di OMEGA: la canzone tesa del continue fa da sirena
            Scene::Warning(_) => Some(Song::Continue),
            Scene::Jukebox(s) => s.song(),
        }
    }

    /// Tempo della musica della scena (match point, bullet time): solo il tema della partita lo
    /// cambia, le altre musiche suonano normali.
    pub fn tempo(&self, app: &App) -> (bool, bool) {
        match self {
            Scene::Game(s) if matches!(self.music(app), Some(Song::Theme(_) | Song::Omega(_))) => s.tempo(app),
            _ => (false, false),
        }
    }

    /// Tasti che valgono i comandi dei gamepad in questa schermata (vedi `input`): nei menu
    /// direzioni, A per confermare e B per tornare indietro; nell'attract A e Start sono lo Start e
    /// Select il gettone; nelle scelte e nelle iniziali ogni gamepad fa i tasti del suo lato.
    pub fn pad_keys(&self, app: &App) -> PadKeys {
        let start = |key: KeyCode| {
            input::pad_keys(move |_, c| match c {
                Control::A | Control::Start => Some(key),
                Control::Select => Some(KeyCode::Key5),
                _ => None,
            })
        };
        match self {
            // nell'attract lo Start del secondo gamepad è quello del giocatore 2 (`coin_and_start`)
            Scene::Attract(_) | Scene::Scores(_) | Scene::Demo(_) | Scene::Story(_) => input::pad_keys(|slot, c| match c {
                Control::A | Control::Start => Some(challenge_ui::SIDE_START[slot.min(1)]),
                Control::Select => Some(KeyCode::Key5),
                _ => None,
            }),
            Scene::Ending(_) | Scene::Warning(_) => start(KeyCode::Key1),
            Scene::Jukebox(s) => s.pad_keys(),
            Scene::Menu(_) | Scene::Online(_) => input::pad_keys(|_, c| match c {
                Control::Up => Some(KeyCode::Up),
                Control::Down => Some(KeyCode::Down),
                Control::Left => Some(KeyCode::Left),
                Control::Right => Some(KeyCode::Right),
                Control::A | Control::Start => Some(KeyCode::Enter),
                Control::B => Some(KeyCode::Escape),
                _ => None,
            }),
            Scene::Pick(s) => s.pad_keys(app),
            Scene::Paddles(s) => s.pad_keys(app),
            Scene::HowTo(_) => input::pad_keys(|_, c| match c {
                Control::A | Control::Start => Some(KeyCode::Key1),
                Control::B => Some(KeyCode::Escape),
                _ => None,
            }),
            Scene::Game(s) => s.pad_keys(app),
            Scene::Intro(_) | Scene::Challenger(_) | Scene::Clear(_) | Scene::Continue(_) => challenge_ui::pad_keys(app),
            Scene::Initials(s) => s.pad_keys(app),
        }
    }

    /// La scena usa C come tasto di gioco (NEXT): il tasto rapido del filtro CRT va spento. Anche
    /// nella HOW TO PLAY delle mosse (mostra C come USE) e nella presentazione VS, tra la scelta e
    /// la partita, dove il giocatore 1 ha la mano sui tasti delle mosse.
    pub fn uses_bonus_keys(&self) -> bool {
        match self {
            Scene::Pick(_) | Scene::Paddles(_) | Scene::HowTo(_) | Scene::Intro(_) => true,
            // il codice della stanza si scrive con la tastiera
            Scene::Online(_) => true,
            Scene::Game(s) => s.fx.is_some(),
            _ => false,
        }
    }

    /// Prima di cominciare il frame (`Renderer::begin`): i buffer a parte da rifare (lo sfondo
    /// della partita), così il disegno dello schermo non si interrompe (vedi `Backdrop::prepare`).
    pub fn prepare(&self, app: &App) {
        match self {
            Scene::Game(s) => s.prepare(app),
            Scene::Demo(s) => s.play.prepare(app),
            _ => {}
        }
    }

    pub fn draw(&self, app: &App) {
        match self {
            Scene::Attract(s) => s.draw(&app.attract, &app.renderer, app.hud()),
            Scene::Menu(s) => s.draw(app),
            Scene::Pick(s) => s.draw(app),
            Scene::Paddles(s) => s.draw(app),
            Scene::HowTo(s) => s.draw(app),
            Scene::Game(s) => s.draw(app),
            Scene::Demo(s) => s.draw(app),
            Scene::Intro(s) => s.draw(app),
            Scene::Challenger(s) => s.draw(app),
            Scene::Clear(s) => s.draw(app),
            Scene::Continue(s) => s.draw(app),
            Scene::Initials(s) => s.draw(app),
            Scene::Scores(s) => s.draw(app),
            Scene::Ending(s) => s.draw(app),
            Scene::Warning(s) => s.draw(app),
            Scene::Story(s) => s.draw(app),
            Scene::Jukebox(s) => s.draw(app),
            Scene::Online(s) => s.draw(app),
        }
    }
}

// --------------------------------------------------------------------- attract

/// Tasti di avvio partita: Invio, Spazio e 1 (come lo Start dei cabinati).
pub(crate) const START_KEYS: [KeyCode; 4] = [KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space, KeyCode::Key1];

/// Moneta con il tasto 5 (come nei core arcade), Start per giocare se c'è credito o in Free Play.
/// Dopo il titolo l'attract mostra la storia (un giro sì e uno no), la classifica di CHALLENGE,
/// poi la demo.
fn update_attract(attract: &mut Attract, app: &mut App, dt: f64) -> Option<Scene> {
    if input::pressed(KeyCode::Escape) {
        app.quit = true;
        return None;
    }
    if let Some(scene) = coin_and_start(app) {
        return Some(scene);
    }
    let hud = app.hud();
    let title = attract.phase == attract::Phase::Title;
    for event in attract.update(&app.attract, &app.renderer, hud, dt) {
        if app.cfg.game.attract_sound {
            app.play(event);
        }
    }
    (title && attract.phase != attract::Phase::Title).then(|| {
        app.story_turn = !app.story_turn;
        if app.story_turn {
            Scene::Story(crate::story::Intro::new())
        } else {
            Scene::Scores(Scores::attract())
        }
    })
}

/// Gettone (tasto 5) e Start nell'attract e nella classifica: Start va al menu. Con due crediti
/// (o in Free Play) lo Start del giocatore 2 (tasto 2 o secondo gamepad) li paga tutti e due e PLAY
/// in NEXT comincia con la sfida tra i due giocatori (`App::duel_start`).
pub(crate) fn coin_and_start(app: &mut App) -> Option<Scene> {
    if input::pressed(KeyCode::Key5) && !app.cfg.game.free_play && app.credits < 9 {
        app.credits += 1;
        app.play_coin();
    }
    // un tocco o il click di un encoder valgono come Start
    let tapped = !touch::taps().is_empty() || app.knob_clicked();
    if tapped && !app.cfg.game.free_play && app.credits == 0 {
        app.credits = 1; // touch: il primo tocco è il gettone, il secondo lo Start
        app.play_coin();
        return None;
    }
    // (sul Deck anche il click della manopola del giocatore 2)
    let p2 = input::pressed(challenge_ui::SIDE_START[1])
        || app.knob_events.iter().any(|e| e.player == 1 && e.action == Action::Click);
    if p2 && (app.cfg.game.free_play || app.credits >= 2) {
        if !app.cfg.game.free_play {
            app.credits -= 2;
        }
        app.duel_start = true;
        app.play(Event::Hit);
        return Some(Scene::Menu(Menu::new(app)));
    }
    if (tapped || p2 || input::any_pressed(&START_KEYS)) && (app.cfg.game.free_play || app.credits > 0) {
        if !app.cfg.game.free_play {
            app.credits -= 1;
        }
        app.duel_start = false;
        app.play(Event::Hit);
        return Some(Scene::Menu(Menu::new(app)));
    }
    None
}

// ------------------------------------------------------------------------ menu

/// Nomi dei livelli di difficoltà del core (`Tuning::difficulty`).
const DIFFICULTY_NAMES: [&str; DIFFICULTY_LEVELS as usize] = ["EASY", "NORMAL", "HARD", "EXPERT"];
/// Livelli del bianco proposti dal menu, in percento (gli stessi dell'OSD del MiSTer).
const WHITE_LEVELS: [u8; 4] = [100, 87, 75, 62];
/// Spessori di pallina e racchette proposti dal menu ZOOM, in percento (`Game::zoom`).
const ZOOM_LEVELS: [u16; 5] = [100, 125, 150, 175, 200];
/// Corse proposte dalla voce SENSITIVITY, dalla meno sensibile: giri di manopola per portare la
/// racchetta da un bordo all'altro, con la scritta. Con il mouse come spinner la corsa è
/// `MOUSE_TRAVEL` pixel per giro e la scritta è in percento (100% = un giro).
const SENSITIVITY: [(f64, &str); 8] = [
    (2.0, "2 TURNS"),
    (1.5, "1 1/2 TURNS"),
    (1.0, "1 TURN"),
    (0.75, "3/4 TURN"),
    (2.0 / 3.0, "2/3 TURN"),
    (0.5, "1/2 TURN"),
    (1.0 / 3.0, "1/3 TURN"),
    (0.25, "1/4 TURN"),
];
/// Pixel di mouse per un giro di SENSITIVITY (il `mouse.travel_pixels` di default).
const MOUSE_TRAVEL: f64 = 1000.0;

/// Posto in `SENSITIVITY` della corsa più vicina a `turns` giri (anche scritta a mano nel file).
fn sensitivity_index(turns: f64) -> usize {
    let far = |t: f64| (t.max(0.01).ln() - turns.max(0.01).ln()).abs();
    (0..SENSITIVITY.len())
        .min_by(|&a, &b| far(SENSITIVITY[a].0).total_cmp(&far(SENSITIVITY[b].0)))
        .unwrap_or(2)
}

/// SENSITIVITY dopo un passo: destra più sensibile, sinistra meno, fermandosi agli estremi; con la
/// conferma più sensibile e dopo l'ultima da capo.
fn step_sensitivity(i: usize, step: i8) -> usize {
    match step {
        s if s < 0 => i.saturating_sub(1),
        s if s > 0 => (i + 1).min(SENSITIVITY.len() - 1),
        _ => (i + 1) % SENSITIVITY.len(),
    }
}

/// Intensità del riflesso nel vetro proposte dal menu GLASS REFLEX, in percento (come l'opzione
/// Glass reflex del MiSTer).
const REFLEX_LEVELS: [u16; 4] = [50, 100, 150, 200];

/// GLASS REFLEX dopo un passo: avanti (destra o conferma) e indietro in giro; un valore fuori dai
/// passi (dal file) va al passo vicino in quel verso.
fn step_reflex(level: u16, step: i8) -> u16 {
    let n = REFLEX_LEVELS.len();
    let i = REFLEX_LEVELS.iter().position(|&l| l >= level).unwrap_or(n);
    let exact = REFLEX_LEVELS.get(i) == Some(&level);
    if step < 0 {
        REFLEX_LEVELS[(i + n - 1) % n]
    } else {
        REFLEX_LEVELS[if exact { (i + 1) % n } else { i % n }]
    }
}

/// Intensità degli sfondi degli avversari proposte dal menu BACKGROUND (`Game::background`).
const BACKGROUND_LEVELS: [u8; 5] = [0, 25, 50, 75, 100];

/// BACKGROUND dopo un passo: avanti con +1 e con la conferma (dopo il 100 torna a 0), indietro con
/// -1 (dallo 0 al 100). Un valore fuori dai passi (dal file) va al passo successivo.
fn step_background(level: u8, step: i8) -> u8 {
    let n = BACKGROUND_LEVELS.len();
    let i = BACKGROUND_LEVELS.iter().position(|&l| l >= level).unwrap_or(n);
    let exact = BACKGROUND_LEVELS.get(i) == Some(&level);
    if step < 0 {
        BACKGROUND_LEVELS[(i + n - 1) % n]
    } else {
        BACKGROUND_LEVELS[if exact { (i + 1) % n } else { i % n }]
    }
}

/// Volume del menu dopo un passo (vedi `Menu::change`): +1 e -1 si fermano a 0 e a 100, 0 (la
/// conferma) sale e dopo il 100 torna a 0. Un valore fuori dai passi (dal file) va al passo vicino.
fn step_volume(volume: u8, step: i8) -> u8 {
    let volume = volume.min(100);
    let v = volume / config::VOLUME_STEP * config::VOLUME_STEP;
    if step < 0 {
        if v < volume { v } else { v.saturating_sub(config::VOLUME_STEP) }
    } else if step == 0 && volume == 100 {
        0
    } else {
        (v + config::VOLUME_STEP).min(100)
    }
}

/// Simbolo della pausa per il touch: dove finisce sotto la cima del campo (unità a 480 righe,
/// scalate con `App::scale`) e luminosità in partita rispetto al grigio chiaro.
const PAUSE_ICON_BOTTOM: f32 = 26.0;
/// PADD 77: altezza, sotto il simbolo della pausa, delle due righe TAP TO / PAUSE con il loro margine
/// (`draw_pause_hint`), dove la mezzeria non si disegna.
const PAUSE_TEXT_H: f32 = 44.0;
const PAUSE_ICON_DIM: f32 = 0.3;
/// Fondo della zona che mette in pausa (`in_pause_zone`), sotto la scritta TAP TO / PAUSE.
const PAUSE_ZONE_BOTTOM: f32 = 72.0;

/// Zona del touch che mette in pausa: in cima al centro, intorno al simbolo e alla scritta di
/// `Play::draw_pause_hint` (punto in coordinate di disegno).
fn in_pause_zone(app: &App, p: Vec2) -> bool {
    let (w, s) = (app.renderer.world_w, app.scale());
    (p.x - w / 2.0).abs() < w * 0.08 && p.y < PAUSE_ZONE_BOTTOM * s
}

/// Simbolo della pausa (due barrette) centrato in orizzontale su `cx`, da `top` alto `height`.
fn pause_icon(cx: f32, top: f32, height: f32, s: f32, color: Color) {
    let (bar_w, gap) = ((4.0 * s).round().max(1.0), (4.0 * s).round().max(1.0));
    for x in [cx - gap / 2.0 - bar_w, cx + gap / 2.0] {
        draw_rectangle(x, top, bar_w, height, color);
    }
}

/// Ruota del menu: angolo sul rullo tra una voce e la successiva (rad), raggio del rullo e altezza
/// del suo centro (in unità del campo a 480 righe, scalate con `App::scale`).
const WHEEL_STEP: f32 = 0.30;
const WHEEL_RADIUS: f32 = 150.0;
const WHEEL_CENTER: f32 = 300.0;
/// Le voci oltre questo angolo sul rullo non si vedono più.
const WHEEL_EDGE: f32 = FRAC_PI_2 * 0.95;
/// Durata dello scorrimento da una voce all'altra (s).
const WHEEL_SCROLL: f32 = 0.18;
/// Touch: corsa del dito oltre la quale trascina la ruota invece di toccare una voce.
const DRAG_START: f32 = 16.0;
/// secondi tra due passi della rotella del mouse
const WHEEL_GAP: f64 = 0.06;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    GameType,
    /// solo in CLASSIC ed EVO
    Players,
    /// solo in NEXT, con l'allenamento sbloccato: LADDER (la scalata) o un avversario
    Opponent,
    Difficulty,
    /// volume di tutte le musiche, in percento (0 = nessuna musica)
    MusicVolume,
    /// volume degli effetti e delle voci, in percento
    EffectsVolume,
    AttractSound,
    WhiteLevel,
    /// spessore di pallina e racchette, per gli schermi piccoli
    Zoom,
    /// solo in NEXT: intensità degli sfondi degli avversari (0 = nessuno sfondo)
    Background,
    /// solo in NEXT: mezzeria e punteggi nel colore dell'avversario, composti al laser
    LaserField,
    /// solo in NEXT: vetro nelle partite con lo sfondo dell'avversario
    Glass,
    /// solo in NEXT: intensità del riflesso nel vetro
    GlassReflex,
    /// solo in NEXT: tribune nelle partite con lo sfondo dell'avversario
    Stands,
    /// scossa del campo sui colpi forti (mosse MAX, SMASH) e sui punti (menu VIDEO)
    ScreenShake,
    /// contatore dei frame (menu VIDEO)
    Fps,
    Fullscreen,
    Crt,
    /// nella pagina CRT EFFECTS: filtro completo o leggero
    CrtType,
    /// apre la pagina CRT EFFECTS
    CrtSettings,
    /// apre la pagina VIDEO (bianco, zoom, sfondi, campo al laser, tribune, schermo intero, punteggi)
    Graphics,
    /// apre la pagina AUDIO (volumi e suoni dell'attract)
    Audio,
    /// nella pagina CRT EFFECTS: una regolazione del filtro
    CrtKnob(CrtKnob),
    /// nella pagina CRT EFFECTS: i parametri di default
    CrtDefaults,
    /// in una pagina: torna al menu principale
    Back,
    /// punteggi dritti o rivolti ai giocatori (tavolo)
    Scores,
    /// il mouse come spinner (OFF, SINGLE, DOUBLE con un mouse per giocatore): non con il touch né con
    /// gli encoder del cabinato
    MouseSpinner,
    /// con due mouse: scambia quello del giocatore 1 con quello del giocatore 2
    MouseSwap,
    /// nella pagina CONTROLS: la corsa della manopola (encoder del cabinato o mouse come spinner)
    /// per portare la racchetta da un bordo all'altro
    Sensitivity,
    /// apre la pagina CONTROLS (mouse come spinner e sensibilità della manopola)
    Controls,
    /// riprende la partita lasciata per il menu (`App::suspended`)
    Resume,
    Play,
    /// partita online contro un altro giocatore (solo nel browser, `online::available`)
    Online,
    /// i temi con gli oscilloscopi, sbloccato battendo OMEGA o con le iniziali BAS
    Jukebox,
    Quit,
    Shutdown,
}

/// Le prime voci del menu, che dipendono da GAME TYPE: PLAYERS solo in CLASSIC ed EVO, OPPONENT
/// solo in NEXT con l'allenamento sbloccato (`training`).
fn mode_items(next: bool, training: bool) -> Vec<Item> {
    match (next, training) {
        (false, _) => vec![Item::GameType, Item::Players],
        (true, true) => vec![Item::GameType, Item::Opponent],
        (true, false) => vec![Item::GameType],
    }
}

/// GAME TYPE dopo una pressione: CLASSIC -> EVO -> NEXT -> CLASSIC (da `(evo, next)`).
fn next_game_type(evo: bool, next: bool) -> (bool, bool) {
    match (evo, next) {
        (false, false) => (true, false),
        (true, _) => (false, true),
        (false, true) => (false, false),
    }
}

/// OPPONENT dopo un passo (`step` -1 indietro, altrimenti avanti): LADDER (None), poi gli
/// avversari nell'ordine della scalata (`RUNGS`), poi OMEGA (`OMEGA_LEVEL`) se è sbloccato
/// (`omega`), e da capo.
fn step_opponent(opponent: Option<usize>, step: i8, omega: bool) -> Option<usize> {
    let last = if omega { OMEGA_LEVEL } else { RUNGS.len() - 1 };
    let n = last + 2;
    let i = opponent.map_or(0, |level| level.min(last) + 1);
    let i = if step < 0 { (i + n - 1) % n } else { (i + 1) % n };
    i.checked_sub(1)
}

/// Voce scelta quando le voci del menu passano da `old` a `new`: la stessa se c'è ancora,
/// altrimenti quella che ha preso il suo posto (mai oltre l'ultima).
fn keep_selection(old: &[Item], selected: usize, new: &[Item]) -> usize {
    let item = old.get(selected);
    new.iter()
        .position(|i| Some(i) == item)
        .unwrap_or_else(|| selected.min(new.len().saturating_sub(1)))
}

/// Un dito sulla ruota: dove è partito, la posizione della ruota in quel momento e se la sta
/// trascinando.
#[derive(Clone, Copy)]
struct Drag {
    id: u64,
    y0: f32,
    pos0: f32,
    dragging: bool,
}

/// Pagina del menu: il menu principale, o una delle pagine con le opzioni raggruppate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Main,
    /// bianco, zoom, sfondi e campo al laser (in NEXT), schermo intero, punteggi
    Graphics,
    /// il filtro CRT e le sue regolazioni
    Crt,
    /// volumi di musica ed effetti, suoni dell'attract
    Audio,
    /// mouse come spinner e sensibilità della manopola (encoder del cabinato o mouse)
    Controls,
}

impl Page {
    /// La voce del menu principale che apre la pagina.
    fn opener(self) -> Option<Item> {
        match self {
            Page::Main => None,
            Page::Graphics => Some(Item::Graphics),
            Page::Crt => Some(Item::CrtSettings),
            Page::Audio => Some(Item::Audio),
            Page::Controls => Some(Item::Controls),
        }
    }

    /// Titolo della pagina (il menu principale ha il suo, o il logo in NEXT).
    fn heading(self) -> &'static str {
        match self {
            Page::Main => "MAIN MENU",
            Page::Graphics => "VIDEO",
            Page::Crt => "CRT EFFECTS",
            Page::Audio => "AUDIO",
            Page::Controls => "CONTROLS",
        }
    }
}

/// Menu principale a ruota: la voce scelta al centro, gialla e grande, le altre sopra e sotto su un
/// rullo, sempre più piccole e scure con la distanza. Su e giù (o la manopola, o il dito) girano la
/// ruota, sinistra e destra cambiano il valore, Invio (o Start, A, il click) conferma. CRT EFFECTS,
/// VIDEO e AUDIO aprono una pagina sulla stessa ruota (`page`) con le loro opzioni; Esc (o B) e
/// BACK tornano al menu principale.
pub struct Menu {
    items: Vec<Item>,
    /// la pagina mostrata
    page: Page,
    selected: usize,
    /// voce al centro della ruota (frazionaria durante lo scorrimento), da dove parte lo
    /// scorrimento in corso e da quanto
    pos: f32,
    from: f32,
    t: f32,
    drag: Option<Drag>,
    /// encoder già impostati per questa schermata
    knobs_ready: bool,
    /// ultimo passo della rotella del mouse (nel browser)
    wheel_at: f64,
}

impl Menu {
    pub fn new(app: &App) -> Self {
        Self::with_resume(app, app.suspended.is_some())
    }

    /// Menu con o senza la voce RESUME (`resume`: la partita che si lascia ora, non ancora in
    /// `App::suspended`); la voce al centro è RESUME se c'è, altrimenti PLAY.
    fn with_resume(app: &App, resume: bool) -> Self {
        let items = Self::items(app, resume, Page::Main);
        let start = if resume { Item::Resume } else { Item::Play };
        let selected = items.iter().position(|i| *i == start).unwrap_or(0);
        Self {
            items,
            page: Page::Main,
            selected,
            pos: selected as f32,
            from: selected as f32,
            t: WHEEL_SCROLL,
            drag: None,
            knobs_ready: false,
            wheel_at: 0.0,
        }
    }

    /// Voci del menu principale (le mosse speciali di NEXT sono sempre accese: non hanno una voce) o
    /// di una pagina.
    fn items(app: &App, resume: bool, page: Page) -> Vec<Item> {
        match page {
            Page::Main => {}
            Page::Graphics => {
                let mut items = vec![Item::WhiteLevel, Item::Zoom];
                // sfondi, campo al laser e tribune ci sono solo nella scalata di NEXT
                if app.next {
                    items.extend([Item::Background, Item::LaserField, Item::Glass, Item::GlassReflex, Item::Stands]);
                }
                items.extend([Item::ScreenShake, Item::Fullscreen, Item::Scores, Item::Fps, Item::Back]);
                return items;
            }
            Page::Crt => {
                let mut items = vec![Item::Crt, Item::CrtType];
                if app.cfg.crt_effects.light {
                    items.extend(CrtKnob::LIGHT.map(Item::CrtKnob));
                } else {
                    items.extend(CrtKnob::ALL.map(Item::CrtKnob));
                }
                items.extend([Item::CrtDefaults, Item::Back]);
                return items;
            }
            Page::Audio => return vec![Item::MusicVolume, Item::EffectsVolume, Item::AttractSound, Item::Back],
            Page::Controls => {
                let mut items = Self::control_items(app);
                items.push(Item::Back);
                return items;
            }
        }
        let mut items = mode_items(app.next, app.cfg.game.training);
        items.extend([Item::Difficulty, Item::CrtSettings, Item::Graphics, Item::Audio]);
        // CONTROLS solo se ha qualcosa da regolare (non con il solo touch)
        if !Self::control_items(app).is_empty() {
            items.push(Item::Controls);
        }
        if resume {
            items.push(Item::Resume);
        }
        items.push(Item::Play);
        if online::available() {
            items.push(Item::Online);
        }
        if app.cfg.game.jukebox {
            items.push(Item::Jukebox);
        }
        // nel browser QUIT torna alla scelta del gioco, se c'è anche l'altro (altrimenti si chiude la
        // pagina)
        if !platform::WEB || platform::web_other_game() {
            items.push(Item::Quit);
        }
        if app.on_raspberry {
            items.push(Item::Shutdown);
        }
        items
    }

    /// Voci della pagina CONTROLS, senza BACK: MOUSE SPINNER (non con il touch né con gli encoder del
    /// cabinato), SWAP MICE con due mouse, SENSITIVITY con una manopola (encoder o mouse).
    fn control_items(app: &App) -> Vec<Item> {
        let mut items = Vec::new();
        if !app.touch && (app.encoders.is_none() || app.mouse_spinner()) {
            items.push(Item::MouseSpinner);
            if app.mouse_mice() == 2 {
                items.push(Item::MouseSwap);
            }
        }
        if app.encoders.is_some() {
            items.push(Item::Sensitivity);
        }
        items
    }

    /// Per la verifica automatica: la ruota ferma sulla voce `i`.
    pub fn show(&mut self, i: usize) {
        self.select(i);
        (self.pos, self.from) = (self.selected as f32, self.selected as f32);
    }

    /// Per la verifica automatica: la ruota ferma sulla voce la cui scritta comincia con `label`.
    pub fn show_item(&mut self, app: &App, label: &str) {
        if let Some(i) = self.items.iter().position(|&it| Self::label(app, it).starts_with(label)) {
            self.show(i);
        }
    }

    /// Dopo un cambio di modalità le voci possono cambiare (PLAYERS e OPPONENT seguono GAME TYPE):
    /// la ruota resta sulla stessa voce (`keep_selection`).
    fn refresh_items(&mut self, app: &App) {
        let items = Self::items(app, app.suspended.is_some(), self.page);
        if items != self.items {
            let selected = keep_selection(&self.items, self.selected, &items);
            let shift = selected as f32 - self.selected as f32;
            (self.pos, self.from) = (self.pos + shift, self.from + shift);
            self.selected = selected;
            self.items = items;
            self.knobs_ready = false; // gli encoder ripartono con il nuovo numero di voci
        }
    }

    /// Apre la pagina `page` con la ruota ferma sulla prima voce, o torna al menu principale
    /// (`Page::Main`) con la ruota sulla voce che apre la pagina lasciata.
    pub fn open_page(&mut self, app: &App, page: Page) {
        let left = self.page;
        self.page = page;
        self.items = Self::items(app, app.suspended.is_some(), page);
        let at = if page == Page::Main { left.opener() } else { None };
        let i = at.and_then(|at| self.items.iter().position(|&it| it == at)).unwrap_or(0);
        self.selected = i;
        (self.pos, self.from, self.t) = (i as f32, i as f32, WHEEL_SCROLL);
        self.drag = None;
        self.knobs_ready = false; // gli encoder ripartono con le voci della pagina
    }

    /// Porta la voce `i` al centro, con lo scorrimento.
    fn select(&mut self, i: usize) {
        let i = i.min(self.items.len() - 1);
        if i != self.selected {
            self.selected = i;
            self.from = self.pos;
            self.t = 0.0;
        }
    }

    /// Avanza lo scorrimento della ruota verso la voce scelta (rallenta all'arrivo).
    fn scroll(&mut self, dt: f64) {
        if self.drag.is_some_and(|d| d.dragging) {
            return; // la ruota la tiene il dito
        }
        self.t = (self.t + dt as f32).min(WHEEL_SCROLL);
        let k = 1.0 - (1.0 - self.t / WHEEL_SCROLL).powi(3);
        self.pos = self.from + (self.selected as f32 - self.from) * k;
    }

    /// Voce `i` sul rullo con la ruota in `pos`: y del centro (coordinate di disegno) e coseno
    /// dell'angolo (1 al centro, verso 0 ai bordi); None se è oltre il bordo del rullo.
    fn place(app: &App, i: usize, pos: f32) -> Option<(f32, f32)> {
        let s = app.scale();
        let angle = (i as f32 - pos) * WHEEL_STEP;
        (angle.abs() <= WHEEL_EDGE).then(|| ((WHEEL_CENTER + WHEEL_RADIUS * angle.sin()) * s, angle.cos()))
    }

    /// Voce disegnata più vicina alla y toccata (coordinate di disegno), se è abbastanza vicina.
    fn item_at(&self, app: &App, y: f32) -> Option<usize> {
        let reach = WHEEL_RADIUS * WHEEL_STEP * app.scale() * 0.6;
        (0..self.items.len())
            .filter_map(|i| Self::place(app, i, self.pos).map(|(iy, _)| (i, (iy - y).abs())))
            .filter(|&(_, d)| d < reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// Touch: il dito trascina la ruota; un tocco sulla voce al centro la usa (true), un tocco su
    /// un'altra voce la porta al centro.
    fn read_touch(&mut self, app: &App) -> bool {
        let s = app.scale();
        let last = (self.items.len() - 1) as f32;
        let mut used = false;
        for f in touch::fingers() {
            let mine = self.drag.filter(|d| d.id == f.id);
            match f.phase {
                TouchPhase::Started if self.drag.is_none() => {
                    self.drag = Some(Drag {
                        id: f.id,
                        y0: f.pos.y,
                        pos0: self.pos,
                        dragging: false,
                    });
                }
                TouchPhase::Moved | TouchPhase::Stationary => {
                    if let Some(mut d) = mine {
                        d.dragging |= (f.pos.y - d.y0).abs() > DRAG_START * s;
                        if d.dragging {
                            // trascinare in su porta al centro le voci di sotto
                            self.pos = (d.pos0 - (f.pos.y - d.y0) / (WHEEL_RADIUS * WHEEL_STEP * s)).clamp(0.0, last);
                            self.selected = self.pos.round() as usize;
                        }
                        self.drag = Some(d);
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if let Some(d) = mine {
                        self.drag = None;
                        if d.dragging {
                            // la ruota si ferma sulla voce più vicina
                            (self.from, self.t) = (self.pos, 0.0);
                        } else if f.phase == TouchPhase::Ended && f.id == touch::MOUSE_ID {
                            // il click del mouse (nel browser) usa sempre la voce attiva
                            used = true;
                        } else if f.phase == TouchPhase::Ended
                            && let Some(i) = self.item_at(app, f.pos.y)
                        {
                            if i == self.selected {
                                used = true;
                            } else {
                                self.select(i);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        used
    }

    fn label(app: &App, item: Item) -> String {
        let on_off = |b: bool| if b { "ON" } else { "OFF" };
        match item {
            Item::GameType => {
                let name = if app.next {
                    "NEXT"
                } else if app.evo {
                    "EVO"
                } else {
                    "CLASSIC"
                };
                format!("GAME TYPE : {name}")
            }
            Item::Players => {
                let name = match (app.players, app.cpu) {
                    (1, _) => "ONE",
                    (_, true) => "VS CPU",
                    _ => "TWO",
                };
                format!("PLAYERS : {name}")
            }
            Item::Opponent => {
                let name = app.opponent.map_or("LADDER", challenge_ui::opponent_name);
                format!("OPPONENT : {name}")
            }
            Item::Difficulty => {
                let level = app.cfg.game.difficulty.min(DIFFICULTY_LEVELS - 1);
                format!("DIFFICULTY : {}", DIFFICULTY_NAMES[level as usize])
            }
            Item::MusicVolume => format!("MUSIC VOLUME : {}%", app.cfg.game.music_volume),
            Item::EffectsVolume => format!("EFFECTS VOLUME : {}%", app.cfg.game.effects_volume),
            Item::AttractSound => format!("ATTRACT SOUND : {}", on_off(app.cfg.game.attract_sound)),
            Item::WhiteLevel => format!("WHITE LEVEL : {}%", app.cfg.game.white_level),
            Item::Zoom => format!("ZOOM : {}%", app.cfg.game.zoom),
            Item::Background => match app.cfg.game.background {
                0 => "BACKGROUND : OFF".into(),
                level => format!("BACKGROUND : {level}%"),
            },
            Item::LaserField => format!("LASER FIELD : {}", on_off(app.cfg.game.laser_field)),
            Item::Glass => format!("GLASS : {}", ["OFF", "CRACKS", "FULL"][usize::from(app.cfg.game.glass_level())]),
            Item::GlassReflex => format!("GLASS REFLEX : {}%", app.cfg.game.reflection_gain),
            Item::Stands => format!("STANDS : {}", on_off(app.cfg.game.stands)),
            Item::ScreenShake => format!("SCREEN SHAKE : {}", on_off(app.cfg.game.screen_shake)),
            Item::Fps => format!("FPS : {}", on_off(app.cfg.game.show_fps)),
            Item::Fullscreen => format!("FULLSCREEN : {}", on_off(app.fullscreen())),
            Item::Crt => format!("CRT FILTER : {}", on_off(app.cfg.crt_effects.enabled)),
            Item::CrtType => format!("CRT TYPE : {}", if app.cfg.crt_effects.light { "LIGHT" } else { "FULL" }),
            Item::CrtSettings => "CRT EFFECTS".into(),
            Item::Graphics => "VIDEO".into(),
            Item::Audio => "AUDIO".into(),
            Item::CrtKnob(knob) => {
                let v = app.cfg.crt_effects.level(knob, app.renderer.world_h).round().max(0.0) as u32;
                match knob {
                    CrtKnob::Scanlines => format!("SCANLINES : {v}%"),
                    CrtKnob::Sharpness => format!("SHARPNESS : {v}%"),
                    CrtKnob::Curvature => format!("CURVATURE : {v}%"),
                    CrtKnob::Mask => format!("MASK : {v}%"),
                    CrtKnob::Lines => format!("LINES : {v}"),
                }
            }
            Item::CrtDefaults => "DEFAULTS".into(),
            Item::Back => "BACK".into(),
            Item::Scores => format!("SCORES : {}", if app.cfg.game.scores_upright { "UPRIGHT" } else { "FACING" }),
            // (DOUBLE, un mouse per giocatore, solo dove i mouse si leggono uno per uno: non nel browser)
            Item::MouseSpinner => {
                format!("MOUSE SPINNER : {}", ["OFF", "SINGLE", "DOUBLE"][usize::from(app.mouse_mice())])
            }
            Item::MouseSwap => "SWAP MICE".into(),
            Item::Sensitivity if app.mouse_spinner() => {
                format!("SENSITIVITY : {}%", (100.0 * MOUSE_TRAVEL / app.cfg.mouse.travel_pixels.max(1.0)).round())
            }
            Item::Sensitivity => {
                let turns = app.cfg.encoder.turns_per_travel;
                match SENSITIVITY.iter().find(|(t, _)| (t - turns).abs() < 0.001) {
                    Some((_, name)) => format!("SENSITIVITY : {name}"),
                    None => format!("SENSITIVITY : {turns:.2} TURNS"),
                }
            }
            Item::Controls => "CONTROLS".into(),
            Item::Resume => "RESUME".into(),
            // NEXT con il giocatore 2 già entrato: la scalata comincia con la sfida
            Item::Play if app.next && app.duel_start && !(app.opponent.is_some() && app.cfg.game.training) => {
                "PLAY : P1 VS P2".into()
            }
            Item::Play => "PLAY".into(),
            Item::Online => "ONLINE".into(),
            Item::Jukebox => "JUKEBOX".into(),
            Item::Quit => "QUIT".into(),
            Item::Shutdown => "SHUTDOWN".into(),
        }
    }

    /// Cambia il valore di una voce di opzione; false se la voce è un'azione. `step` è +1 o -1
    /// per destra e sinistra, 0 per la conferma (Invio, tocco, click): i volumi salgono o scendono
    /// di `VOLUME_STEP` fermandosi a 0 e a 100, con la conferma salgono e dopo il 100 tornano a 0;
    /// le altre voci passano sempre al valore successivo.
    fn change(app: &mut App, item: Item, step: i8) -> bool {
        // con un'altra partita scelta quella lasciata non si riprende più
        if matches!(item, Item::GameType | Item::Players | Item::Opponent | Item::Difficulty) {
            app.drop_suspended();
        }
        match item {
            Item::GameType => {
                // CLASSIC -> EVO -> NEXT -> CLASSIC; PLAYERS resta quello scelto per CLASSIC ed
                // EVO, tranne ONE, che in EVO non c'è
                (app.evo, app.next) = next_game_type(app.evo, app.next);
                if app.evo && app.players == 1 {
                    app.players = 2;
                }
                app.save_mode();
            }
            Item::Players => {
                // solo le voci del tipo di gioco scelto, PLAYERS non cambia GAME TYPE: in CLASSIC
                // TWO -> VS CPU -> ONE, in EVO TWO -> VS CPU (in NEXT la voce non c'è)
                let classic = !app.evo && !app.next;
                (app.players, app.cpu) = match (app.players, app.cpu) {
                    (2, false) => (2, true),
                    (2, true) if classic => (1, false),
                    _ => (2, false),
                };
                app.save_mode();
            }
            // la scelta dell'avversario non si salva
            Item::Opponent => app.opponent = step_opponent(app.opponent, step, app.cfg.game.training_omega),
            Item::Difficulty => app.next_difficulty(),
            Item::MusicVolume => {
                // la musica che suona cambia subito (`App::set_music`)
                app.cfg.game.music_volume = step_volume(app.cfg.game.music_volume, step);
                config::save_preferences(&app.config_path, &app.cfg);
            }
            Item::EffectsVolume => {
                app.cfg.game.effects_volume = step_volume(app.cfg.game.effects_volume, step);
                config::save_preferences(&app.config_path, &app.cfg);
                app.play(Event::Hit); // per sentire il volume nuovo
            }
            Item::AttractSound => {
                app.cfg.game.attract_sound = !app.cfg.game.attract_sound;
                config::save_preferences(&app.config_path, &app.cfg);
            }
            Item::WhiteLevel => {
                // come l'opzione White level del MiSTer: 100 -> 87 -> 75 -> 62 -> 100
                let levels = WHITE_LEVELS;
                let i = levels
                    .iter()
                    .position(|&l| l == app.cfg.game.white_level)
                    .map_or(0, |i| i + 1);
                app.cfg.game.white_level = levels[i % levels.len()];
                config::save_preferences(&app.config_path, &app.cfg);
            }
            Item::Zoom => {
                // 100 -> 125 -> 150 -> 175 -> 200 -> 100; vale subito nelle demo e nella partita
                // lasciata per il menu, quando si riprende (`Item::Resume`)
                let i = ZOOM_LEVELS
                    .iter()
                    .position(|&z| z == app.cfg.game.zoom)
                    .map_or(0, |i| i + 1);
                app.cfg.game.zoom = ZOOM_LEVELS[i % ZOOM_LEVELS.len()];
                app.params = Params::new(&app.cfg.tuning());
                config::save_preferences(&app.config_path, &app.cfg);
            }
            Item::Background => {
                app.cfg.game.background = step_background(app.cfg.game.background, step);
                config::save_preferences(&app.config_path, &app.cfg);
            }
            Item::LaserField => {
                app.cfg.game.laser_field = !app.cfg.game.laser_field;
                config::save_preferences(&app.config_path, &app.cfg);
            }
            Item::Glass => {
                // OFF -> CRACKS (crepe e passaggio di luce) -> FULL (anche il riflesso) -> OFF
                let level = app.cfg.game.glass_level();
                app.cfg.game.set_glass_level(if step < 0 { (level + 2) % 3 } else { (level + 1) % 3 });
                config::save_preferences(&app.config_path, &app.cfg);
            }
            Item::GlassReflex => {
                app.cfg.game.reflection_gain = step_reflex(app.cfg.game.reflection_gain, step);
                config::save_preferences(&app.config_path, &app.cfg);
            }
            Item::Stands => {
                // il vetro resta com'era: nei file vecchi seguiva STANDS & GLASS
                app.cfg.game.glass = Some(app.cfg.game.glass_on());
                app.cfg.game.stands = !app.cfg.game.stands;
                config::save_preferences(&app.config_path, &app.cfg);
            }
            Item::ScreenShake => {
                app.cfg.game.screen_shake = !app.cfg.game.screen_shake;
                config::save_preferences(&app.config_path, &app.cfg);
            }
            Item::Fps => {
                app.cfg.game.show_fps = !app.cfg.game.show_fps;
                config::save_preferences(&app.config_path, &app.cfg);
            }
            Item::Fullscreen => app.toggle_fullscreen(),
            Item::Crt => app.toggle_crt(),
            Item::CrtType => app.toggle_crt_type(),
            Item::CrtKnob(knob) => app.step_crt(knob, step),
            Item::Scores => {
                app.cfg.game.scores_upright = !app.cfg.game.scores_upright;
                config::save_preferences(&app.config_path, &app.cfg);
            }
            Item::MouseSpinner => {
                // OFF -> SINGLE -> DOUBLE -> OFF (senza DOUBLE dove i mouse non si separano)
                let n: i32 = if multimouse::available() { 3 } else { 2 };
                let mice = (i32::from(app.mouse_mice()) + if step < 0 { -1 } else { 1 }).rem_euclid(n);
                app.set_mouse_mice(mice as u8);
            }
            Item::MouseSwap => app.mouse.swap(),
            Item::Sensitivity => {
                // lo stesso posto in SENSITIVITY per le due corse: si cambia quella della manopola in
                // uso, l'altra resta com'era
                let mouse = app.mouse_spinner();
                let now = if mouse {
                    app.cfg.mouse.travel_pixels / MOUSE_TRAVEL
                } else {
                    app.cfg.encoder.turns_per_travel
                };
                let turns = SENSITIVITY[step_sensitivity(sensitivity_index(now), step)].0;
                if mouse {
                    app.cfg.mouse.travel_pixels = (turns * MOUSE_TRAVEL).round();
                } else {
                    app.cfg.encoder.turns_per_travel = turns;
                }
                if let Some(enc) = &mut app.encoders {
                    enc.set_travel(app.cfg.encoder.turns_per_travel, app.cfg.mouse.travel_pixels);
                }
                config::save_preferences(&app.config_path, &app.cfg);
            }
            _ => return false,
        }
        true
    }

    /// Usa la voce al centro: cambia il valore di un'opzione o fa l'azione.
    fn use_item(&mut self, app: &mut App) -> Option<Scene> {
        let item = self.items[self.selected];
        if Self::change(app, item, 0) {
            return None;
        }
        match item {
            Item::CrtSettings | Item::Graphics | Item::Audio | Item::Controls | Item::Back => {
                let page = match item {
                    Item::CrtSettings => Page::Crt,
                    Item::Graphics => Page::Graphics,
                    Item::Audio => Page::Audio,
                    Item::Controls => Page::Controls,
                    _ => Page::Main,
                };
                self.open_page(app, page);
                return None;
            }
            Item::CrtDefaults => {
                app.reset_crt();
                return None;
            }
            _ => {}
        }
        if item == Item::Play {
            app.drop_suspended();
        }
        match item {
            Item::Resume => app.suspended.take().map(|mut play| {
                // si torna in pausa: si riprende con un tocco (o Start), quando si è pronti
                play.suspend = false;
                play.paused = true;
                // il menu ha usato gli encoder (e il mouse come spinner) per le sue voci: si
                // rimettono per la partita, altrimenti la racchetta resterebbe quasi ferma
                play.knobs_ready = false;
                // lo ZOOM cambiato nel menu vale anche qui (non online: i due lati devono avere
                // gli stessi parametri)
                if play.online.is_none() {
                    play.game.set_sizes(&app.params);
                }
                Scene::Game(play)
            }),
            // NEXT: la scalata, o l'allenamento contro l'avversario di OPPONENT; prima la
            // racchetta, poi i bonus
            Item::Play if app.next => {
                let duel = std::mem::take(&mut app.duel_start);
                let training = app.opponent.filter(|_| app.cfg.game.training);
                app.run = Some(match training {
                    Some(level) => Run::training(level),
                    None => Run::new(),
                });
                // pagata dal giocatore 2 nell'attract: la scalata comincia con la sfida tra i due
                if duel && training.is_none() {
                    return Some(Scene::Paddles(PaddlePick::opening_duel(app)));
                }
                Some(Scene::Paddles(PaddlePick::new(app)))
            }
            Item::Play => {
                app.duel_start = false;
                Some(Scene::Game(Box::new(Play::new(app))))
            }
            Item::Online => {
                app.drop_suspended();
                Some(Scene::Online(Lobby::new(app)))
            }
            Item::Jukebox => Some(Scene::Jukebox(Jukebox::new())),
            Item::Quit if platform::WEB => {
                launcher::web_back_to_choice();
                None
            }
            Item::Quit => {
                app.quit = true;
                None
            }
            Item::Shutdown => {
                platform::shutdown_system();
                None
            }
            _ => None,
        }
    }

    fn update(&mut self, app: &mut App, dt: f64) -> Option<Scene> {
        let n = self.items.len();
        let mut confirm = self.read_touch(app);
        // nel browser la rotella del mouse gira la ruota, una voce per scatto (al più una ogni
        // WHEEL_GAP: i trackpad mandano tanti piccoli scatti), anche con il mouse come spinner
        let (_, wheel) = mouse_wheel();
        if platform::WEB && wheel != 0.0 && get_time() - self.wheel_at >= WHEEL_GAP {
            self.wheel_at = get_time();
            if wheel < 0.0 {
                self.select(self.selected + 1);
            } else {
                self.select(self.selected.saturating_sub(1));
            }
            self.knobs_ready = false; // lo spinner riparte dalla voce nuova
        }
        // encoder (o mouse come spinner): la manopola gira la ruota, il click usa la voce
        if let Some(enc) = &mut app.encoders
            && !std::mem::replace(&mut self.knobs_ready, true)
        {
            enc.configure(0, n as i32 - 1, 1, self.selected as i32);
        }
        // NEXT: il giocatore 2 può entrare già qui con il suo Start (tasto 2, click della sua
        // manopola o del suo mouse): PLAY comincia la scalata con la sfida tra i due
        let training = app.opponent.is_some() && app.cfg.game.training;
        let p2_joined = app.next && !app.duel_start && !training && challenge_ui::joins_before_match(app);
        if p2_joined {
            app.duel_start = true;
            app.play(Event::Hit);
        }
        for e in app.knob_events.clone() {
            match e.action {
                // (il click con cui il giocatore 2 è entrato non usa la voce)
                Action::Click if p2_joined && e.player == 1 => {}
                Action::Rotate(v) => {
                    self.select(v.max(0) as usize);
                    // tutte e due le manopole ripartono dalla voce nuova: girando l'altra la ruota
                    // non salta alla voce dove quella era rimasta
                    self.knobs_ready = false;
                }
                Action::Click => confirm = true,
                _ => {}
            }
        }
        // tastiera e gamepad (`input`): la ruota si ferma alla prima e all'ultima voce
        if input::pressed(KeyCode::Up) || input::pressed(KeyCode::W) {
            self.select(self.selected.saturating_sub(1));
        }
        if input::pressed(KeyCode::Down) || input::pressed(KeyCode::S) {
            self.select(self.selected + 1);
        }
        let item = self.items[self.selected];
        let had_mouse = app.mouse_mice();
        if input::pressed(KeyCode::Right) || input::pressed(KeyCode::D) {
            Self::change(app, item, 1);
        } else if input::pressed(KeyCode::Left) || input::pressed(KeyCode::A) {
            Self::change(app, item, -1);
        }
        confirm |= input::any_pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space]);
        if confirm && let Some(scene) = self.use_item(app) {
            return Some(scene);
        }
        if app.mouse_mice() != had_mouse {
            self.knobs_ready = false; // il mouse appena acceso riparte dalla voce scelta
        }
        self.refresh_items(app);
        self.scroll(dt);
        if input::pressed(KeyCode::Escape) {
            if self.page != Page::Main {
                self.open_page(app, Page::Main);
                return None;
            }
            app.drop_suspended();
            return Some(Scene::Attract(Attract::new(&app.attract, false)));
        }
        None
    }

    fn draw(&self, app: &App) {
        let r = &app.renderer;
        let s = app.scale();
        let (w, h) = (r.world_w, r.world_h);
        let colors = &app.cfg.colors;
        // con GAME TYPE: NEXT il titolo prende il colore di accento
        let title = if app.next { colors.accent } else { colors.white };

        if app.next && self.page == Page::Main {
            // in NEXT il logo PADD con le strisce, dove nel campo 320x240 era MAIN MENU
            let logo = &app.assets.titles.menu_logo;
            let (_, top) = crate::titles::LOGO_POSITION;
            let cy = (top + logo.h / 2.0) * h / 240.0;
            let paint = crate::titles::logo_paint(colors);
            r.art_centered(logo, 1.0, w / 2.0, cy, 0.0, crate::render::ArtPart::Whole, &paint);
        } else {
            let heading = self.page.heading();
            let title_y = 100.0 * s; // in coordinate di disegno (dall'alto)
            // riquadro attorno alla scritta a 1x, con un carattere di margine ai lati
            let half = r.text_width(heading, &app.assets.font_text, r.text_1x()) / 2.0 + r.text_1x();
            let half_h = r.text_1x();
            draw_rectangle(w / 2.0 - half, title_y - half_h, 2.0 * half, 2.0 * half_h, App::color(title));
            r.text_centered(
                heading,
                &app.assets.font_text,
                r.text_1x(),
                w / 2.0,
                title_y,
                0.0,
                App::color(colors.black),
            );
        }

        // le voci lontane prima, quella al centro per ultima
        let mut order: Vec<usize> = (0..self.items.len()).collect();
        order.sort_by(|a, b| {
            let d = |i: usize| (i as f32 - self.pos).abs();
            d(*b).total_cmp(&d(*a))
        });
        let white = App::color(colors.white);
        for i in order {
            let Some((y, k)) = Self::place(app, i, self.pos) else { continue };
            let d = (i as f32 - self.pos).abs();
            // tutte a 1x (Press Start 2P è netto solo a multipli interi): la voce al centro si
            // distingue per il colore, le altre si scuriscono verso i bordi del rullo
            let color = if d < 0.5 {
                App::color(colors.accent)
            } else {
                let light = 0.25 + 0.6 * k; // più scure verso i bordi del rullo
                Color::new(white.r * light, white.g * light, white.b * light, 1.0)
            };
            let label = Self::label(app, self.items[i]);
            r.text_centered(&label, &app.assets.font_text, r.text_1x(), w / 2.0, y, 0.0, color);
        }
        // versione in basso a destra: dice subito cosa gira sul cabinato
        let version = concat!("v", env!("CARGO_PKG_VERSION"));
        r.text_bottom_right(
            version,
            &app.assets.font_text,
            r.text_1x(),
            w - 8.0 * s,
            h - 6.0 * s,
            App::color(colors.lgray),
        );
    }
}

#[cfg(test)]
mod menu_tests {
    use super::*;

    #[test]
    fn glass_reflex_goes_round_its_levels() {
        assert_eq!(step_reflex(100, 1), 150);
        assert_eq!(step_reflex(200, 0), 50);
        assert_eq!(step_reflex(50, -1), 200);
        assert_eq!(step_reflex(120, 1), 150); // dal file, fuori dai passi
        assert_eq!(step_reflex(120, -1), 100);
    }

    #[test]
    fn cracks_take_every_shape_and_both_vertical_flips() {
        let mut seen = [[false; 2]; CRACK_SHAPES.len()];
        for seed in 0..400 {
            let (shape, vflip) = crack_pick(seed * 7 + 3);
            seen[shape as usize][usize::from(vflip)] = true;
        }
        assert!(seen.iter().flatten().all(|&s| s), "{seen:?}");
        // ogni forma ha il punto del colpo, o un pixel accanto, acceso
        for rows in CRACK_SHAPES {
            assert!((11..=13).any(|y| (rows[y] >> 11) & 0b111 != 0));
        }
    }

    #[test]
    fn sensitivity_steps_stop_at_the_ends_and_confirm_wraps_around() {
        // un giro (il default) è il terzo posto; un valore scritto a mano va al più vicino
        assert_eq!(sensitivity_index(1.0), 2);
        assert_eq!(sensitivity_index(0.8), 3);
        assert_eq!(sensitivity_index(0.1), SENSITIVITY.len() - 1);
        assert_eq!(step_sensitivity(0, -1), 0);
        assert_eq!(step_sensitivity(2, 1), 3);
        assert_eq!(step_sensitivity(SENSITIVITY.len() - 1, 1), SENSITIVITY.len() - 1);
        assert_eq!(step_sensitivity(SENSITIVITY.len() - 1, 0), 0);
        // dalla meno sensibile alla più sensibile: sempre meno giri
        assert!(SENSITIVITY.windows(2).all(|w| w[1].0 < w[0].0));
    }

    #[test]
    fn songs_are_found_by_name_and_the_ending_falls_back_to_champion() {
        // le sette sezioni di OMEGA, una per forma, in fila
        let omega: Vec<u8> = (0..LEVELS as u8).map(|k| Song::Omega(k).number()).collect();
        assert!(omega[0] > 0 && omega.windows(2).all(|w| w[1] == w[0] + 1), "{omega:?}");
        let mut all = vec![Song::Title, Song::Intro, Song::Clear, Song::Continue, Song::GameOver, Song::Champion];
        all.extend(PaddleKind::ALL.map(Song::Theme));
        let numbers: Vec<u8> = all.iter().map(|s| s.number()).collect();
        assert!(numbers.iter().all(|&n| n > 0));
        let mut unique = numbers.clone();
        unique.dedup();
        assert_eq!(unique.len(), numbers.len());
        // i temi in fila, nell'ordine di PaddleKind
        assert!(numbers[6..].windows(2).all(|w| w[1] == w[0] + 1));
        let rom = paddws_sid::Rom::builtin();
        let ending = rom.song_number("ending").unwrap_or(Song::Champion.number());
        assert_eq!(Song::Ending.number(), ending);
    }

    #[test]
    fn omega_has_its_name_in_the_voice_rom() {
        let id = omega_voice();
        assert!(id as usize >= PaddleKind::COUNT, "{id}");
        let secs = paddws_sid::VoiceRom::builtin().seconds(id);
        assert!((0.5..2.0).contains(&secs), "{secs}");
    }

    #[test]
    fn the_egg_plays_the_ending_instead_of_the_title() {
        assert_eq!(egg_song(Some(Song::Title), true), Some(Song::Ending));
        assert_eq!(egg_song(Some(Song::Title), false), Some(Song::Title));
        for s in [None, Some(Song::Intro), Some(Song::Champion), Some(Song::Theme(PaddleKind::Titan))] {
            assert_eq!(egg_song(s, true), s);
        }
    }

    #[test]
    fn old_configurations_load_into_the_new_modes() {
        // (game_type, players) -> (evo, next, giocatori, VS CPU)
        for ((game_type, players), want) in [
            // la CHALLENGE di prima è NEXT, con qualsiasi GAME TYPE; per CLASSIC ed EVO vale VS CPU
            (("next", "challenge"), (false, true, 2, true)),
            (("classic", "challenge"), (false, true, 2, true)),
            (("evo", "challenge"), (false, true, 2, true)),
            // NEXT con i PLAYERS di prima (la NEXT a due, VS CPU) è la scalata, PLAYERS resta
            (("next", "cpu"), (false, true, 2, true)),
            (("next", "two"), (false, true, 2, false)),
            (("next", "one"), (false, true, 1, false)),
            (("classic", "one"), (false, false, 1, false)),
            (("classic", "cpu"), (false, false, 2, true)),
            (("evo", "cpu"), (true, false, 2, true)),
            // in EVO non si gioca da soli; valori sconosciuti: CLASSIC a due
            (("evo", "one"), (true, false, 2, false)),
            (("pong", "many"), (false, false, 2, false)),
        ] {
            assert_eq!(mode_of(game_type, players), want, "{game_type} {players}");
        }
        // la prima accensione parte in NEXT
        let g = config::Game::default();
        assert!(mode_of(&g.game_type, &g.players).1);
        // si salva com'è, e "challenge" sparisce al primo salvataggio
        let (evo, next, players, cpu) = mode_of("classic", "challenge");
        assert_eq!(mode_names(evo, next, players, cpu), ("next", "cpu"));
        for (t, p) in [("classic", "one"), ("evo", "two"), ("next", "cpu"), ("classic", "cpu")] {
            let (evo, next, players, cpu) = mode_of(t, p);
            assert_eq!(mode_names(evo, next, players, cpu), (t, p));
        }
    }

    #[test]
    fn players_and_opponent_follow_the_game_type() {
        // CLASSIC -> EVO -> NEXT -> CLASSIC
        let mut mode = (false, false);
        let mut seen = Vec::new();
        for _ in 0..3 {
            mode = next_game_type(mode.0, mode.1);
            seen.push(mode);
        }
        assert_eq!(seen, [(true, false), (false, true), (false, false)]);
        for training in [false, true] {
            assert_eq!(mode_items(false, training), [Item::GameType, Item::Players]);
        }
        assert_eq!(mode_items(true, false), [Item::GameType]);
        assert_eq!(mode_items(true, true), [Item::GameType, Item::Opponent]);
        // la ruota resta su GAME TYPE mentre le voci dopo cambiano
        let tail = [Item::Difficulty, Item::Play];
        let with = |head: Vec<Item>| [head, tail.to_vec()].concat();
        let classic = with(mode_items(false, true));
        let next = with(mode_items(true, false));
        let opponent = with(mode_items(true, true));
        assert_eq!(keep_selection(&classic, 0, &next), 0);
        assert_eq!(keep_selection(&next, 0, &opponent), 0);
        // le voci dopo restano le stesse anche se si spostano
        assert_eq!(keep_selection(&classic, 3, &next), 2);
        assert_eq!(keep_selection(&next, 2, &opponent), 3);
        // una voce sparita lascia la ruota su quella che ha preso il suo posto, mai oltre l'ultima
        assert_eq!(keep_selection(&classic, 1, &next), 1);
        assert_eq!(next[1], Item::Difficulty);
        assert_eq!(keep_selection(&classic, 1, &[Item::GameType]), 0);
    }

    /// BACKGROUND gira sui suoi passi nei due versi (0 = nessuno sfondo); un valore fuori dai passi
    /// va al passo dopo.
    #[test]
    fn the_background_level_cycles_both_ways() {
        let mut level = 0;
        let mut seen = Vec::new();
        for _ in 0..BACKGROUND_LEVELS.len() {
            level = step_background(level, 1);
            seen.push(level);
        }
        assert_eq!(seen, [25, 50, 75, 100, 0]);
        assert_eq!(step_background(0, 0), 25);
        assert_eq!(step_background(0, -1), 100);
        assert_eq!(step_background(75, -1), 50);
        assert_eq!(step_background(60, 1), 75);
        assert_eq!(step_background(200, 1), 0);
        assert_eq!(config::Game::default().background, 75);
    }

    #[test]
    fn the_opponent_cycles_through_the_ladder_both_ways() {
        let mut o = None;
        let mut names = Vec::new();
        for _ in 0..=RUNGS.len() {
            o = step_opponent(o, 1, false);
            names.push(o.map_or("LADDER", challenge_ui::opponent_name));
        }
        assert_eq!(names, ["ARCADE", "TWIST", "HAMMER", "TITAN", "BLASTER", "RUSH", "GUARDIAN", "LADDER"]);
        // la conferma va avanti come la destra, la sinistra torna indietro
        assert_eq!(step_opponent(None, 0, false), Some(0));
        assert_eq!(step_opponent(None, -1, false), Some(RUNGS.len() - 1));
        assert_eq!(step_opponent(Some(0), -1, false), None);
        assert_eq!(step_opponent(Some(3), -1, false), Some(2));
    }

    #[test]
    fn omega_joins_the_opponents_once_unlocked() {
        let mut o = None;
        let mut names = Vec::new();
        for _ in 0..=RUNGS.len() + 1 {
            o = step_opponent(o, 1, true);
            names.push(o.map_or("LADDER", challenge_ui::opponent_name));
        }
        assert_eq!(names, ["ARCADE", "TWIST", "HAMMER", "TITAN", "BLASTER", "RUSH", "GUARDIAN", "OMEGA", "LADDER"]);
        assert_eq!(step_opponent(None, -1, true), Some(OMEGA_LEVEL));
        assert_eq!(step_opponent(Some(OMEGA_LEVEL), 1, true), None);
        // bloccato: da OMEGA (una scelta rimasta) si torna nella scala
        assert_eq!(step_opponent(Some(OMEGA_LEVEL), 1, false), None);
    }

    #[test]
    fn volumes_step_by_ten_and_stop_or_wrap() {
        assert_eq!(step_volume(50, 1), 60);
        assert_eq!(step_volume(50, -1), 40);
        assert_eq!(step_volume(100, 1), 100);
        assert_eq!(step_volume(0, -1), 0);
        // la conferma sale e dopo il 100 riparte da 0
        assert_eq!(step_volume(90, 0), 100);
        assert_eq!(step_volume(100, 0), 0);
        // valori scritti a mano nel file: al passo vicino
        assert_eq!(step_volume(35, 1), 40);
        assert_eq!(step_volume(35, -1), 30);
        assert_eq!(step_volume(30, -1), 20);
        assert_eq!(step_volume(95, 0), 100);
        assert_eq!(step_volume(250, -1), 90);
    }

    #[test]
    fn the_wheel_eases_into_the_chosen_item_and_stops_at_the_ends() {
        let mut m = Menu {
            items: vec![Item::GameType, Item::Players, Item::Difficulty, Item::Play, Item::Quit],
            page: Page::Main,
            selected: 3,
            pos: 3.0,
            from: 3.0,
            t: WHEEL_SCROLL,
            drag: None,
            knobs_ready: false,
            wheel_at: 0.0,
        };
        m.select(1);
        m.scroll(0.03);
        // prima veloce, poi rallenta: dopo un sesto del tempo ha già fatto più di un terzo della strada
        assert!(m.pos < 3.0 - 2.0 / 3.0 && m.pos > 1.0, "{}", m.pos);
        m.scroll(1.0);
        assert_eq!(m.pos, 1.0);
        m.select(99);
        assert_eq!(m.selected, 4);
    }

    /// Passaggio di luce sul vetro: 42 frame (0,70 s) alla fine del conto alla rovescia, a 320 pixel
    /// identico al core MiSTer (`-96 + 24 * k`) e a fine corsa fuori campo su qualunque larghezza.
    #[test]
    fn the_glass_sheen_sweeps_across_the_field_before_go() {
        assert_eq!(glass_sheen_at(SHEEN_START_FRAME - 1, 320.0), None);
        assert_eq!(glass_sheen_at(SHEEN_END_FRAME, 320.0), None);
        for k in 0..(SHEEN_END_FRAME - SHEEN_START_FRAME) {
            assert_eq!(glass_sheen_at(SHEEN_START_FRAME + k, 320.0), Some((-96 + 24 * k) as f32));
        }
        // a inizio e fine corsa nessun pixel del campo è nella fascia (d in [0, 90))
        for wa in [320.0, 400.0] {
            let start = glass_sheen_at(SHEEN_START_FRAME, wa).unwrap();
            let mid = glass_sheen_at(SHEEN_START_FRAME + 21, wa).unwrap();
            let end = glass_sheen_at(SHEEN_END_FRAME - 1, wa).unwrap();
            assert!(0.0 - start >= 90.0, "wa={wa} start={start}");
            let center_u = wa + 120.0; // (wa/2, 120) -> 2*(wa/2) + 120
            assert!((0.0..90.0).contains(&(center_u - mid)), "wa={wa} mid={mid}");
            let max_u = 2.0 * (wa - 1.0) + 239.0;
            assert!(max_u - end < 0.0, "wa={wa} end={end}");
        }
    }
}

// ---------------------------------------------------------------------- partita

/// Tasti di un giocatore: (su, giù, avanti).
const CONTROLS: [(KeyCode, KeyCode, KeyCode); 2] = [
    (KeyCode::W, KeyCode::S, KeyCode::D),
    (KeyCode::Up, KeyCode::Down, KeyCode::Left),
];

#[derive(Default)]
struct Controls {
    direction: i8,
    fast: bool,
    forward: bool,
    /// BLASTER: tasto di fuoco tenuto premuto (raggio continuo automatico)
    fire_hold: bool,
    mouse_hold: Option<f64>,
    /// NEXT: seleziona e attiva un bonus (valgono per un solo tick)
    select: bool,
    activate: bool,
    last_press: [Option<f64>; 2],
    /// touch: dito che tiene la racchetta e y (dall'alto) a cui portarne il centro
    finger: Option<u64>,
    target: Option<f32>,
    /// touch: tocco su una capsula della riserva, pressioni di "seleziona" ancora da fare e poi "usa"
    bonus_selects: u8,
    bonus_use: bool,
    /// mosse speciali: gesti del giocatore e mossa completata dall'ultimo scatto (vale per un tick)
    gesture: Gesture,
    special: Option<Special>,
    /// gamepad: verso della levetta al frame prima (1 su, -1 giù) e mezzelune del joystick
    pad_dir: i8,
    stick: Stick,
}

impl Controls {
    /// Scatto in avanti al tempo `now`; con le mosse speciali accese può completare un gesto, e
    /// allora `take_input` sceglie tra mossa e scatto.
    fn dash(&mut self, now: f64, moves: bool) {
        self.forward = true;
        if moves && let Some(special) = self.gesture.dash(now) {
            self.special = Some(special);
        }
    }
}

pub struct Play {
    /// si va al menu lasciando la partita da riprendere (`App::suspended`)
    pub suspend: bool,
    /// touch in CHALLENGE: il dito tenuto nella zona dello sfidante (`read_join`) e da quanto
    join: Option<(u64, f64)>,
    game: Match,
    controls: [Controls; 2],
    accumulator: f64,
    /// posizioni (x, y) di racchette e palla al tick precedente, per l'interpolazione
    previous: [(f32, f32); 3],
    flash: f64,
    paused: bool,
    /// vite rimaste in singolo
    lives: u8,
    /// secondi rimasti del "GAME OVER", poi si torna all'attract
    game_over: Option<f64>,
    /// effetti grafici della modalità NEXT
    pub(crate) fx: Option<NextFx>,
    /// x disegnata delle racchette (scatto in avanti animato)
    pad_draw_x: [f32; 2],
    /// secondi del conto alla rovescia iniziale: intanto la partita resta ferma
    countdown: f64,
    /// giocatori comandati dal computer: l'avversario a destra, tutti e due nella demo
    cpus: Vec<Cpu>,
    /// demo dell'attract: niente comandi, conto alla rovescia e fine partita
    demo: bool,
    /// demo di NEXT e della scalata: la racchetta di destra, di cui sono lo sfondo, le tribune e il
    /// colore del campo al laser (come una partita contro quell'avversario)
    demo_kind: Option<PaddleKind>,
    /// encoder: impostati per la partita, e posizione delle manopole (pixel dal bordo alto; con il
    /// mouse come spinner solo quella del giocatore 1)
    knobs_ready: bool,
    knob: Option<[Option<i32>; 2]>,
    /// CHALLENGE: livello e punti arcade del giocatore (dal lato di `Score::side`)
    challenge: Option<(usize, Score)>,
    /// allenamento contro l'avversario del livello di `challenge`: niente punti arcade né
    /// sfidanti, a fine partita GAME OVER e il menu
    training: bool,
    /// lato del giocatore contro la CPU: a sinistra, a destra in CHALLENGE dopo che lo sfidante
    /// di destra ha vinto
    solo: Side,
    /// CHALLENGE: sfida tra il campione e un nuovo sfidante al livello in corso
    duel: Option<usize>,
    /// secondi dall'ultimo colpo dell'HAMMER (la sua rete vibra subito dopo)
    hammer_net: f64,
    /// tema delle partite NEXT senza avversario fisso (sfida, online, NEXT a due fuori dalla scalata):
    /// quello di un avversario a caso (dal seme della partita, che il core usa per altro: la partita
    /// non cambia); musica, sfondo e campo al laser sono i suoi
    theme: PaddleKind,
    /// sfondo dell'avversario nella scalata contro la CPU, o del tema a caso nelle altre partite NEXT
    /// (`backdrop`), anche con BACKGROUND a 0 (così si accende subito se lo si cambia dal menu)
    backdrop: Option<Backdrop>,
    /// tribune (`stands`), dove ci sono (scalata, sfida, online, demo NEXT; non nelle partite NEXT a
    /// due fuori dalla scalata), anche con STANDS spento per accenderle subito dal menu
    stands: Option<Stands>,
    /// scintille della penna del campo al laser (`laser`)
    sparks: laser::Sparks,
    /// forma di OMEGA già vista: quando cambia, lo sfondo si guasta
    omega_seen: u8,
    /// partita online: l'altro giocatore è collegato (`Play::online`)
    online: Option<Online>,
    /// scossa del campo (frame rimasti a 60 Hz, 0..=8): su colpi MAX, SMASH e punti
    field_shake: f64,
    /// crepe nel vetro ai colpi delle mosse MAX (fino a `CRACK_MAX`, restano fino a fine partita)
    cracks: Vec<GlassCrack>,
    /// crepe messe finora (con il tick e il punto del colpo sceglie a caso la forma della prossima)
    crack_n: u32,
}

/// Scossa del campo sui colpi forti (mosse MAX, SMASH) e sui punti, in pixel arcade (x, y),
/// indicizzata per `rem - 1` (rem da 8 a 1: parte a ±2 px e cala a ±1 px). Stessa tabella di
/// `pong_top.v`.
const SHAKE_OFF: [(i32, i32); 8] = [
    (-1, 0),
    (1, 0),
    (-1, 1),
    (1, -1),
    (-1, 1),
    (2, -1),
    (-2, -1),
    (2, 1),
];

/// Crepe grigie sul vetro al colpo di una mossa MAX: bitmap 25x25 in pixel arcade (bit `ux` acceso
/// per colonna `0..=24`, centro in `(12, 12)` = punto del colpo), uguali a `crack_row` di
/// `mister/rtl/pong_top.v`. Otto forme, due sole a raggiera; la forma e il ribaltamento in
/// verticale si scelgono a caso (`crack_pick`), quello in orizzontale segue il lato del colpo.
/// Crepa a raggiera.
const CRACK_SPIDER_A: [u32; 25] = [
    0x0000800, 0x0000800, 0x0081000, 0x0041000, 0x0021010,
    0x0090820, 0x00688C0, 0x0019100, 0x0005200, 0x0005200,
    0x0003400, 0x0003C30, 0x031FFCC, 0x04E3C00, 0x0006600,
    0x0004100, 0x0008180, 0x0018240, 0x0020220, 0x0020210,
    0x0040408, 0x0080400, 0x0000400, 0x0000800, 0x0000000,
];
/// Crepa a raggiera, più rada.
const CRACK_SPIDER_B: [u32; 25] = [
    0x0001000, 0x0001000, 0x0002000, 0x0002000, 0x0002000,
    0x0002200, 0x0001C1C, 0x0001020, 0x1801020, 0x0631040,
    0x01CD180, 0x0003640, 0x0003840, 0x0007030, 0x001880E,
    0x0020800, 0x0040400, 0x0040400, 0x0080300, 0x0180080,
    0x0E40080, 0x0040040, 0x0020040, 0x0000040, 0x0000000,
];
/// Crepa frattura diagonale lunga con due rametti.
const CRACK_DIAGONAL: [u32; 25] = [
    0x0000000, 0x0000000, 0x0000001, 0x0000106, 0x0000138,
    0x0000140, 0x0000180, 0x0000100, 0x0000200, 0x0000400,
    0x0000800, 0x0000800, 0x0001000, 0x0006000, 0x0088000,
    0x0068000, 0x0030000, 0x00C0000, 0x0100000, 0x0100000,
    0x0200000, 0x0400000, 0x0800000, 0x1000000, 0x0000000,
];
/// Crepa biforcazione a Y.
const CRACK_FORK: [u32; 25] = [
    0x0000000, 0x1000000, 0x0800000, 0x0800000, 0x0600000,
    0x0100000, 0x0080000, 0x0040000, 0x0030000, 0x0048000,
    0x0044000, 0x0002600, 0x000199C, 0x0006063, 0x0078000,
    0x0080000, 0x0080000, 0x0100000, 0x0200000, 0x0400000,
    0x0800000, 0x0000000, 0x0000000, 0x0000000, 0x0000000,
];
/// Crepa arco a mezzaluna attorno al segno del colpo.
const CRACK_ARC: [u32; 25] = [
    0x0000000, 0x0004000, 0x0004000, 0x0004000, 0x0008000,
    0x0030000, 0x0040000, 0x0180000, 0x0100000, 0x01C0000,
    0x0238000, 0x0207800, 0x0201800, 0x0202000, 0x0204000,
    0x0108000, 0x0100000, 0x0080000, 0x0080000, 0x0040000,
    0x0030000, 0x000F000, 0x0001000, 0x0001000, 0x0000000,
];
/// Crepa zig-zag orizzontale con un ramo.
const CRACK_ZIGZAG: [u32; 25] = [
    0x0000000, 0x0000000, 0x0000000, 0x0000000, 0x0008000,
    0x0008000, 0x0010000, 0x0010000, 0x0010020, 0x0008020,
    0x0008040, 0x06160A1, 0x19A1916, 0x0040608, 0x0000000,
    0x0000000, 0x0000000, 0x0000000, 0x0000000, 0x0000000,
    0x0000000, 0x0000000, 0x0000000, 0x0000000, 0x0000000,
];
/// Crepa reticolo di vetro rotto attorno all'impatto.
const CRACK_MESH: [u32; 25] = [
    0x0000000, 0x0080000, 0x0060000, 0x0010000, 0x0008000,
    0x0008000, 0x0006000, 0x0009800, 0x0010600, 0x0020180,
    0x0E40380, 0x01F0C80, 0x004F080, 0x0042100, 0x0022100,
    0x0024100, 0x0014300, 0x001BC80, 0x000C040, 0x0010020,
    0x0010010, 0x0020010, 0x0020008, 0x0000000, 0x0000000,
];
/// Crepa fulmine verticale con due rami.
const CRACK_BOLT: [u32; 25] = [
    0x0000800, 0x0001000, 0x0001000, 0x0002000, 0x0001000,
    0x0001300, 0x0000CC0, 0x0001000, 0x0001000, 0x0002000,
    0x0002000, 0x0001000, 0x0001000, 0x0006800, 0x0008800,
    0x0010400, 0x0010800, 0x0020800, 0x0021000, 0x0040800,
    0x0080800, 0x0000400, 0x0000400, 0x0000800, 0x0000800,
];
const CRACK_SHAPES: [&[u32; 25]; 8] = [
    &CRACK_SPIDER_A,
    &CRACK_SPIDER_B,
    &CRACK_DIAGONAL,
    &CRACK_FORK,
    &CRACK_ARC,
    &CRACK_ZIGZAG,
    &CRACK_MESH,
    &CRACK_BOLT,
];
/// Riflesso delle racchette nel vetro: quanto (pixel arcade) torna indietro verso la racchetta
/// rispetto a quello degli altri oggetti, spostato di (3, 4): resta (2, 2), profondo la metà.
const PAD_GHOST_BACK: Vec2 = vec2(1.0, 2.0);
/// Grigio delle crepe rispetto al bianco del campo (160 su 255, come sul MiSTer).
const CRACK_GRAY: f32 = 160.0 / 255.0;
/// Crepe sul vetro: oltre questo numero la più vecchia viene tolta.
const CRACK_MAX: usize = 9;
/// Età (in frame a 60 Hz) a cui la crepa è tutta piena: da qui non cambia più.
const CRACK_FULL: f32 = 11.0;

/// Forma (`CRACK_SHAPES`) e ribaltamento in verticale di una crepa nuova, mescolando `seed`: a caso
/// per chi guarda, ma uguali a ogni ripetizione della stessa partita (giro delle schermate). Una
/// forma diversa da quella della crepa precedente non è garantita, come sul MiSTer.
fn crack_pick(seed: u32) -> (u8, bool) {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    ((x % CRACK_SHAPES.len() as u32) as u8, x & 0x100 != 0)
}

#[derive(Clone, Copy)]
struct GlassCrack {
    /// centro della crepa in pixel arcade (x da sinistra, y dall'alto)
    cx: i32,
    cy: i32,
    /// specchiata in orizzontale (colpo della racchetta destra)
    flip: bool,
    /// capovolta in verticale (a caso)
    vflip: bool,
    /// forma (`CRACK_SHAPES`, a caso)
    shape: u8,
    /// età in frame a 60 Hz (si ferma a `CRACK_FULL`: la crepa resta)
    age: f32,
}

impl GlassCrack {
    /// Vero se il pixel arcade `(px, py)` della crepa è visibile a questa età: nei primi 12 frame
    /// tutta piena, poi i rami esterni passano a retino a scacchi e spariscono prima del centro.
    fn pixel_at(self, px: i32, py: i32) -> bool {
        let age = self.age.floor() as i32;
        if !(0..30).contains(&age) {
            return false;
        }
        let (dx, dy) = (px - self.cx, py - self.cy);
        if dx.abs() > 12 || dy.abs() > 12 {
            return false;
        }
        let ux = if self.flip { 12 - dx } else { 12 + dx } as u32;
        let uy = if self.vflip { 12 - dy } else { 12 + dy } as usize;
        if (CRACK_SHAPES[self.shape as usize % CRACK_SHAPES.len()][uy] >> ux) & 1 == 0 {
            return false;
        }
        let r = dx.abs().max(dy.abs());
        let chk = ((px ^ py) & 1) != 0;
        if age < 12 {
            true
        } else if age < 18 {
            r <= 9 || chk
        } else if age < 24 {
            r <= 6 || (r <= 9 && chk)
        } else if age < 27 {
            r <= 3 || (r <= 6 && chk)
        } else {
            r <= 3 && chk
        }
    }

    fn draw(self, u: f32, wa: i32, color: Color) {
        for dy in -12..=12 {
            let py = self.cy + dy;
            if !(0..240).contains(&py) {
                continue;
            }
            for dx in -12..=12 {
                let px = self.cx + dx;
                if (0..wa).contains(&px) && self.pixel_at(px, py) {
                    draw_rectangle(px as f32 * u, py as f32 * u, u, u, color);
                }
            }
        }
    }
}

/// Partita online: la sessione che tiene uguali le due partite (`paddws_net`), i punti per vincere
/// degli accordi e da quanti secondi la partita aspetta i comandi dell'altro.
struct Online {
    session: paddws_net::Session,
    points: u16,
    stalled_for: f64,
}

/// Online: secondi di attesa dei comandi dell'altro dopo i quali lo si dà per perso.
const ONLINE_LOST_SECONDS: f64 = 10.0;
/// Online: secondi di attesa dopo i quali lo si scrive a schermo.
const ONLINE_WAIT_SHOWN: f64 = 0.5;

/// Colore fra `a` (t = 0) e `b` (t = 1), trasparenza compresa.
fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}

/// Passaggio di luce sul vetro a inizio partita NEXT: frame d'inizio e fine nel conto alla rovescia
/// (42 frame = 0,70 s a 60 Hz, a campo al laser già disegnato e prima del via; stessi numeri di
/// `SHEEN_START`/`SHEEN_END` in `mister/rtl/pong_top.v`).
const SHEEN_START_FRAME: i32 = 138;
const SHEEN_END_FRAME: i32 = 180;

/// Posizione `pos` della fascia di luce sul vetro (`d = 2*x + y - pos`) al frame `frame` del conto
/// alla rovescia (60 Hz), per un campo largo `wa` pixel arcade. A 320 pixel è `-96 + 24 * k`, uguale
/// al core MiSTer (`pong_top.v`).
fn glass_sheen_at(frame: i32, wa: f32) -> Option<f32> {
    if !(SHEEN_START_FRAME..SHEEN_END_FRAME).contains(&frame) {
        return None;
    }
    let k = frame - SHEEN_START_FRAME;
    let span = 2.0 * wa.round() + 344.0;
    Some(-96.0 + (span * k as f32 / (SHEEN_END_FRAME - SHEEN_START_FRAME - 1) as f32).round())
}

/// Seme della prossima partita.
fn next_seed(app: &mut App) {
    app.seed = app.seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
}

/// Parametri della partita al livello `level` di CHALLENGE (anche OMEGA): la velocità della palla
/// del livello con la difficoltà scelta.
fn rung_params(app: &App, level: usize) -> Params {
    Params::new(&Tuning {
        difficulty: challenge_ui::rung(level).speed_at(app.cfg.game.difficulty),
        ..app.cfg.tuning()
    })
}

impl Play {
    pub fn new(app: &mut App) -> Self {
        next_seed(app);
        let mut game = if app.next {
            Match::new_next_paddles(app.params.clone(), app.loadout, app.paddles, app.seed)
        } else {
            Match::new(app.params.clone(), app.players, app.evo, app.seed)
        };
        game.set_super_moves(true); // sempre accese in NEXT; fuori da NEXT non fa nulla
        let cpus = (app.cpu && app.players == 2)
            .then(|| Cpu::new(&app.params, app.cfg.game.difficulty, Side::Right, app.seed))
            .into_iter()
            .collect();
        let mut play = Self::with_match(app, game, cpus);
        // NEXT a due fuori dalla scalata: sfondo e campo al laser del tema a caso che suona, vetro se
        // GLASS è acceso, ma senza tribune né il loro boato (`stands` resta None)
        play.backdrop = play.backdrop_theme().map(|theme| Backdrop::new(theme, app.seed >> 7));
        play
    }

    /// Partita già creata, con i giocatori comandati dal computer.
    fn with_match(app: &App, game: Match, cpus: Vec<Cpu>) -> Self {
        let next = game.next.is_some();
        let mut play = Self {
            suspend: false,
            join: None,
            game,
            controls: Default::default(),
            accumulator: 0.0,
            previous: [(0.0, 0.0); 3],
            flash: 0.0,
            paused: false,
            lives: app.cfg.game.lives.max(1),
            game_over: None,
            fx: next.then(NextFx::new),
            pad_draw_x: [0.0; 2],
            countdown: COUNTDOWN_TIME,
            cpus,
            demo: false,
            demo_kind: None,
            knobs_ready: false,
            knob: None,
            challenge: None,
            training: false,
            solo: Side::Left,
            duel: None,
            hammer_net: 1.0,
            theme: PaddleKind::ALL[(app.seed >> 16) as usize % PaddleKind::COUNT],
            backdrop: None,
            stands: None,
            sparks: laser::Sparks::new(app.seed ^ 0x1A5E_2F1E),
            omega_seen: 0,
            online: None,
            field_shake: 0.0,
            cracks: Vec::new(),
            crack_n: 0,
        };
        play.pad_draw_x = [to_f32(play.game.paddles[0].x), to_f32(play.game.paddles[1].x)];
        play.previous = play.snapshot();
        for c in &mut play.controls {
            c.gesture = Gesture::new(to_f32(play.game.params.height));
        }
        play
    }

    /// Partita del livello in corso di CHALLENGE: la CPU con racchetta, bonus e abilità del
    /// livello, la velocità della palla del livello e della difficoltà scelta. Il giocatore sta
    /// dal suo lato (`Run::side`), con i bonus e la racchetta di quel lato; la CPU dall'altro.
    /// Contro OMEGA la racchetta della CPU cambia forma a ogni punto del giocatore (`set_morph`).
    pub fn challenge(app: &mut App) -> Self {
        let run = app.run.as_ref().expect("CHALLENGE senza partita");
        let (level, total, side, training) = (run.level, run.score, run.side, run.training);
        let rung = *challenge_ui::rung(level);
        let params = rung_params(app, level);
        let (loadouts, kinds) = rung.sides(side, app.loadout[side as usize], app.paddles[side as usize]);
        next_seed(app);
        let mut game = Match::new_next_paddles(params.clone(), loadouts, kinds, app.seed);
        game.set_super_moves(true);
        if level == OMEGA_LEVEL {
            game.set_morph(side.opponent());
        }
        // la CPU del livello spostata dalla difficoltà del menu (`Rung::cpu_at`)
        let cpus = vec![Cpu::new(&params, rung.cpu_at(app.cfg.game.difficulty), side.opponent(), app.seed)];
        let mut play = Self::with_match(app, game, cpus);
        play.solo = side;
        let mut score = Score::new(side);
        score.total = total;
        play.challenge = Some((level, score));
        play.training = training;
        // sfondo dell'avversario, con un seme suo (la partita non ne usa niente)
        play.backdrop = play.backdrop_theme().map(|theme| Backdrop::new(theme, app.seed >> 7));
        play.stands = play.backdrop.as_ref().map(|_| Stands::new());
        play.omega_seen = play.omega_form();
        play
    }

    /// Sfida di CHALLENGE tra il campione e un nuovo sfidante: NEXT a due giocatori, ciascuno con
    /// i bonus e la racchetta del suo lato, ai punti e alla velocità della palla del livello in
    /// corso. I punti arcade non contano.
    pub fn duel(app: &mut App) -> Self {
        let level = app.run.as_ref().expect("sfida senza CHALLENGE").level;
        let params = rung_params(app, level);
        next_seed(app);
        let mut game = Match::new_next_paddles(params, app.loadout, app.paddles, app.seed);
        game.set_super_moves(true);
        let mut play = Self::with_match(app, game, Vec::new());
        play.duel = Some(level);
        // sfondo e campo al laser dell'avversario di cui suona il tema
        play.backdrop = play.backdrop_theme().map(|theme| Backdrop::new(theme, app.seed >> 7));
        play.stands = play.backdrop.as_ref().map(|_| Stands::new());
        play
    }

    /// Partita online nella stanza aperta: NEXT a due giocatori con i bonus e le racchette scelti,
    /// questo giocatore dal suo lato e l'altro collegato. La partita va avanti con i comandi
    /// previsti dell'altro e si corregge quando arrivano (`paddws_net::Session`); il conto alla
    /// rovescia è quello della sessione, che allinea i due orologi. Non c'è pausa.
    pub fn online(app: &mut App) -> Self {
        let room = app.online.as_ref().expect("partita online senza stanza");
        let side = room.side().unwrap_or(Side::Left);
        let points = room.setup().map_or(1, |s| s.points);
        let game = room.new_match(app);
        if let Some(room) = &mut app.online {
            room.start_round();
        }
        // tema, sfondo e scintille dallo stesso numero per i due giocatori
        app.seed = paddws_net::setup_hash(&game);
        let session = paddws_net::Session::new(game.clone(), side, paddws_net::Options::default());
        let mut play = Self::with_match(app, game, Vec::new());
        play.solo = side;
        play.online = Some(Online {
            session,
            points,
            stalled_for: 0.0,
        });
        play.backdrop = play.backdrop_theme().map(|theme| Backdrop::new(theme, app.seed >> 7));
        play.stands = play.backdrop.as_ref().map(|_| Stands::new());
        app.say(Call::Ready);
        play
    }

    /// Online: i comandi dell'altro arrivati dall'ultimo frame; partite diverse o un'attesa
    /// troppo lunga chiudono la stanza (il ciclo principale mostra perché).
    fn net_receive(&mut self, app: &mut App, dt: f64) {
        let Some(o) = &mut self.online else { return };
        while let Some(packet) = online::recv(Channel::Inputs) {
            o.session.receive(&packet);
        }
        o.stalled_for = if o.session.stalled() && self.game_over.is_none() { o.stalled_for + dt } else { 0.0 };
        let fault = if o.session.desync().is_some() {
            Some(Fault::Desync)
        } else {
            (o.stalled_for > ONLINE_LOST_SECONDS).then_some(Fault::PeerLeft)
        };
        if let (Some(fault), Some(room)) = (fault, &mut app.online) {
            room.fail(fault);
        }
    }

    /// Online: i comandi di questo giocatore che l'altro non ha ancora confermato, a ogni frame
    /// (anche a partita finita: all'altro possono mancare gli ultimi).
    fn net_send(&self) {
        if let Some(o) = &self.online {
            online::send(Channel::Inputs, &o.session.packet());
        }
    }

    /// Demo dell'attract, CPU contro CPU alla difficoltà NORMAL, come nel core MiSTer: in NEXT
    /// bonus e racchette a caso per tutti e due, in CHALLENGE a destra l'avversario di un livello a
    /// caso (racchetta, bonus, CPU e velocità della palla del livello). Le mosse speciali seguono
    /// l'opzione del menu (le CPU le usano da sole).
    pub fn demo(app: &mut App, mode: DemoMode) -> Self {
        Self::demo_with(app, mode, None)
    }

    /// Partita di `--bench`: con `level` (da 0, anche `OMEGA_LEVEL`) la demo della scalata contro
    /// l'avversario di quel livello, con il suo sfondo; senza, EVO a due giocatori come sempre.
    pub fn bench(app: &mut App, level: Option<usize>) -> Self {
        let Some(level) = level else {
            (app.evo, app.next) = (true, false);
            let mut play = Play::new(app);
            play.skip_countdown();
            return play;
        };
        let mut play = Self::demo_with(app, DemoMode::Challenge, Some(level));
        if level == OMEGA_LEVEL {
            play.game.set_morph(Side::Right);
            play.backdrop = Some(Backdrop::new(Theme::Omega, app.seed >> 7));
        }
        play
    }

    /// `demo` con l'avversario della scalata scelto (`rung`, livello da 0) invece che a caso.
    fn demo_with(app: &mut App, mode: DemoMode, rung: Option<usize>) -> Self {
        next_seed(app);
        let mut rng = Rng::new(app.seed ^ 0xDE30_5EED);
        let tuning = Tuning {
            difficulty: DEMO_DIFFICULTY,
            ..app.cfg.tuning()
        };
        let mut params = Params::new(&tuning);
        let mut right_level = DEMO_DIFFICULTY;
        let mut right = None;
        let mut game = if mode >= DemoMode::Next {
            let mut loadouts = [random_loadout(&mut rng), random_loadout(&mut rng)];
            let mut kinds = [random_kind(&mut rng), random_kind(&mut rng)];
            if mode == DemoMode::Challenge {
                let rung = match rung {
                    Some(level) => *challenge_ui::rung(level),
                    None => RUNGS[rng.below(RUNGS.len() as u32) as usize],
                };
                params = Params::new(&Tuning {
                    difficulty: rung.speed_at(DEMO_DIFFICULTY),
                    ..tuning
                });
                loadouts[1] = rung.loadout;
                kinds[1] = Some(rung.kind);
                right_level = rung.cpu;
            }
            right = kinds[1];
            Match::new_next_paddles(params.clone(), loadouts, kinds, app.seed)
        } else {
            Match::new(params.clone(), 2, mode == DemoMode::Evo, app.seed)
        };
        game.set_super_moves(true);
        let cpus = vec![
            Cpu::new(&params, DEMO_DIFFICULTY, Side::Left, app.seed),
            Cpu::new(&params, right_level, Side::Right, app.seed ^ 1),
        ];
        let mut play = Self::with_match(app, game, cpus);
        play.demo = true;
        play.countdown = 0.0;
        // NEXT e scalata come le partite vere: lo sfondo dell'avversario di destra, le tribune e il
        // campo al laser nel suo colore (CLASSIC ed EVO restano classiche, come quando si giocano)
        play.demo_kind = right;
        play.backdrop = play.backdrop_theme().map(|theme| Backdrop::new(theme, app.seed >> 7));
        play.stands = play.backdrop.as_ref().map(|_| Stands::new());
        play
    }

    fn snapshot(&self) -> [(f32, f32); 3] {
        let [l, r] = &self.game.paddles;
        let b = &self.game.ball;
        [
            (to_f32(l.x), to_f32(l.y)),
            (to_f32(r.x), to_f32(r.y)),
            (to_f32(b.x), to_f32(b.y)),
        ]
    }

    /// Lati comandati dalla tastiera (o dagli encoder).
    fn active_sides(&self) -> &'static [Side] {
        if self.demo {
            &[]
        } else if self.game.players == 2 && self.cpus.is_empty() && self.online.is_none() {
            &Side::BOTH
        } else if self.solo == Side::Right {
            &[Side::Right]
        } else {
            &[Side::Left]
        }
    }

    fn read_keys(&mut self, app: &App) {
        let window = app.cfg.paddle.double_click_time / 1000.0;
        let now = get_time();
        let moves = self.game.super_moves();
        for c in &mut self.controls {
            c.fire_hold = false;
        }
        // online si gioca da soli dal proprio lato: valgono i tasti di tutti e due i giocatori
        let online = self.online.is_some();
        for &side in self.active_sides() {
            for set in (0..2).filter(|&set| online || set == side as usize) {
                let (up, down, forward) = CONTROLS[set];
                let c = &mut self.controls[side as usize];
                for (i, (key, dir)) in [(up, 1i8), (down, -1i8)].into_iter().enumerate() {
                    if input::pressed(key) {
                        // doppio tocco = accelerazione rapida
                        c.fast = c.last_press[i].is_some_and(|t| now - t <= window);
                        c.last_press[i] = Some(now);
                        c.direction = dir;
                        c.gesture.press(if dir > 0 { Dir::Up } else { Dir::Down }, now);
                    }
                }
                for (key, other, other_dir) in [(up, down, -1i8), (down, up, 1i8)] {
                    if input::released(key) {
                        // se il tasto opposto è ancora premuto si va da quella parte
                        if input::down(other) {
                            c.direction = other_dir;
                        } else {
                            c.direction = 0;
                            c.fast = false;
                        }
                    }
                }
                if input::pressed(forward) {
                    c.dash(now, moves);
                }
                if self.game.paddle_kind(side) == Some(PaddleKind::Blaster) && input::down(forward) {
                    c.fire_hold = true;
                }
                if self.fx.is_some() {
                    let (select, activate) = next_ui::BONUS_KEYS[set];
                    c.select |= input::pressed(select);
                    c.activate |= input::pressed(activate);
                }
            }
        }
    }

    /// Gamepad di ciascun lato comandato da un giocatore (`gamepad::side_of`): la levetta o la croce
    /// muove la racchetta (doppio tocco = accelerazione rapida, come i tasti), A scatta, B seleziona
    /// e C usa il bonus di NEXT. Con le mosse speciali le mezzelune del joystick + A
    /// (`gesture::Stick`, con le diagonali della levetta).
    fn read_pads(&mut self, app: &App) {
        let sides = self.active_sides();
        let solo = (sides.len() == 1).then(|| sides[0] as usize);
        let window = app.cfg.paddle.double_click_time / 1000.0;
        let now = get_time();
        let moves = self.game.super_moves();
        let pads = &app.pads;
        for &side in sides {
            let Some(slot) = pads.slot_of(side as usize, solo) else {
                continue;
            };
            let c = &mut self.controls[side as usize];
            let (dx, dy) = pads.dir(slot);
            let vertical = -dy; // 1 su, -1 giù, come `PlayerInput::direction`
            if vertical != c.pad_dir {
                if vertical != 0 {
                    let i = usize::from(vertical < 0);
                    c.fast = c.last_press[i].is_some_and(|t| now - t <= window);
                    c.last_press[i] = Some(now);
                    c.direction = vertical;
                } else if c.direction == c.pad_dir {
                    c.direction = 0;
                    c.fast = false;
                }
                c.pad_dir = vertical;
            }
            let forward = if side == Side::Left { dx > 0 } else { dx < 0 };
            c.stick.track(dy > 0, dy < 0, forward, now);
            if pads.pressed(slot, Control::A) {
                c.forward = true;
                if moves && let Some(special) = c.stick.dash(now) {
                    c.special = Some(special);
                }
            }
            if self.game.paddle_kind(side) == Some(PaddleKind::Blaster) && pads.held(slot, Control::A) {
                c.fire_hold = true;
            }
            if self.fx.is_some() {
                c.select |= pads.pressed(slot, Control::B);
                c.activate |= pads.pressed(slot, Control::C);
            }
        }
    }

    /// Gamepad come tasti in partita (`input`): Start mette e toglie la pausa, Select è il gettone;
    /// in pausa anche A riprende e B torna al menu. In CHALLENGE contro la CPU lo Start del
    /// gamepad del lato libero è quello dello sfidante.
    fn pad_keys(&self, app: &App) -> PadKeys {
        if self.demo || self.game_over.is_some() {
            return input::NO_KEYS;
        }
        let solo = self.solo as usize;
        let free = self.challenge.filter(|_| !self.training && !self.omega()).map(|_| 1 - solo);
        let paused = self.paused;
        input::pad_keys(|slot, c| match c {
            Control::Start if free.is_some_and(|f| app.pads.side_of(slot, Some(solo)) == f) => {
                free.map(|f| challenge_ui::SIDE_START[f])
            }
            Control::Start => Some(KeyCode::P),
            Control::A if paused => Some(KeyCode::P),
            Control::B if paused => Some(KeyCode::Escape),
            Control::Select => Some(KeyCode::Key5),
            _ => None,
        })
    }

    /// Touch: la racchetta segue il dito nella propria metà (tutto lo schermo se si gioca da soli),
    /// un altro dito nella stessa metà fa lo scatto in avanti, un tocco su una capsula della
    /// riserva usa quel bonus. Al centro in alto un tocco mette in pausa. Con le mosse speciali,
    /// uno scorrimento rapido del dito della racchetta (giù e su, o su e giù) seguito dallo scatto
    /// è una mossa.
    fn read_touch(&mut self, app: &mut App) -> bool {
        let fingers = touch::fingers();
        if fingers.is_empty() {
            return false;
        }
        let w = app.renderer.world_w;
        let alone = self.active_sides().len() == 1;
        let now = get_time();
        let moves = self.game.super_moves();
        for f in fingers {
            // il dito dello sfidante (`read_join`) non muove la racchetta
            if self.join.is_some_and(|(id, _)| id == f.id) {
                continue;
            }
            let held = self.controls.iter().position(|c| c.finger == Some(f.id));
            match f.phase {
                TouchPhase::Started => {
                    if in_pause_zone(app, f.pos) {
                        return true; // pausa
                    }
                    let side = if alone {
                        self.solo as usize
                    } else {
                        usize::from(f.pos.x >= w / 2.0)
                    };
                    let slot = self
                        .fx
                        .as_ref()
                        .and(next_ui::reserve_slot_at(app, &self.game, side, f.pos));
                    let c = &mut self.controls[side];
                    if let Some(slot) = slot {
                        // si seleziona quel posto un tick alla volta, poi lo si usa
                        let pl = &self.game.next.as_ref().expect("riserva solo in NEXT").players[side];
                        let n = pl.count();
                        c.bonus_selects = ((slot + n - (pl.selected as usize).min(n - 1)) % n) as u8;
                        c.bonus_use = true;
                    } else if c.finger.is_none() {
                        c.finger = Some(f.id);
                        c.target = Some(f.pos.y);
                        c.gesture.track(f.pos.y, now);
                    } else {
                        c.dash(now, moves);
                    }
                }
                TouchPhase::Moved | TouchPhase::Stationary => {
                    if let Some(i) = held {
                        self.controls[i].target = Some(f.pos.y);
                        self.controls[i].gesture.track(f.pos.y, now);
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if let Some(i) = held {
                        self.controls[i].finger = None;
                        self.controls[i].target = None;
                        self.controls[i].gesture.lift();
                    }
                }
            }
        }
        false
    }

    /// Lato dello sfidante se in questo momento può entrare (CHALLENGE contro la CPU, non durante
    /// la sfida né nella demo).
    fn join_side(&self) -> Option<Side> {
        let ladder = self.challenge.is_some() && !self.training && !self.omega();
        (ladder && self.duel.is_none() && !self.demo && self.game_over.is_none()).then(|| self.solo.opponent())
    }

    /// Zona del touch in cui lo sfidante tiene il dito per entrare: dietro la racchetta della CPU,
    /// tra lei e il bordo (e oltre, nella fascia nera per le dita), dove c'è la scritta di
    /// `draw_join_hint`.
    fn in_join_zone(&self, app: &App, p: Vec2) -> bool {
        let Some(free) = self.join_side() else { return false };
        let back = self.join_strip();
        let w = app.renderer.world_w;
        if free == Side::Right { p.x > w - back } else { p.x < back }
    }

    /// Larghezza della striscia dietro la racchetta della CPU, dal bordo del campo fin quasi al
    /// dorso della racchetta nella posizione di partenza: si ferma prima del dorso di un quarto
    /// della distanza della racchetta dal bordo, anche con lo ZOOM (10 pixel su 15 di default).
    fn join_strip(&self) -> f32 {
        let p = &self.game.params;
        to_f32(p.pad_start_pos) * 0.75 - to_f32(p.pad_width) / 2.0
    }

    /// Touch in CHALLENGE: un dito appoggiato nella zona dello sfidante (`in_join_zone`) e tenuto
    /// lì è suo, non della racchetta; true quando è stato tenuto per `HOLD_SECONDS`.
    fn read_join(&mut self, app: &App, dt: f64) -> bool {
        for f in touch::fingers() {
            let mine = self.join.is_some_and(|(id, _)| id == f.id);
            match f.phase {
                TouchPhase::Started if self.join.is_none() && self.in_join_zone(app, f.pos) => {
                    self.join = Some((f.id, 0.0));
                }
                TouchPhase::Ended | TouchPhase::Cancelled if mine => self.join = None,
                _ => {}
            }
        }
        match &mut self.join {
            Some((_, t)) => {
                *t += dt;
                *t >= challenge_ui::HOLD_SECONDS
            }
            None => false,
        }
    }

    /// Encoder del cabinato (o il mouse come spinner del giocatore 1), come nella versione Python:
    /// la manopola dà la posizione della racchetta
    /// (dal centro; un giro per tutta la corsa, `turns_per_travel`), il click lo scatto in avanti,
    /// la pressione lunga torna al
    /// menu; i pulsanti SELEZIONA e USA comandano i bonus di NEXT. Con le mosse speciali, un giro
    /// rapido in un verso e ritorno seguito dal click è una mossa. True per tornare al menu.
    fn read_knobs(&mut self, app: &mut App) -> bool {
        let Some(enc) = &mut app.encoders else { return false };
        if !std::mem::replace(&mut self.knobs_ready, true) {
            // corsa di ciascuna manopola: le racchette di NEXT possono avere altezze diverse; si
            // parte da dove è la racchetta (al centro a inizio partita, altrove ripresa dal menu)
            for (player, pad) in self.game.paddles.iter().enumerate() {
                let h = self.game.params.height;
                let travel = paddws_core::fixed::floor(h - pad.height);
                let at = paddws_core::fixed::floor(h - pad.y - pad.height / 2).clamp(0, travel);
                let scale = enc.travel_scale(travel);
                enc.configure_one(player, 0, travel, scale, at);
            }
        }
        let knob = [0, 1].map(|p| enc.has_knob(p).then(|| enc.value(p)));
        self.knob = Some(knob);
        let sides = self.active_sides();
        let now = get_time();
        let moves = self.game.super_moves();
        for &side in sides {
            if let Some(value) = knob[side as usize] {
                self.controls[side as usize].gesture.track(value as f32, now);
            }
        }
        // mouse spinner con BLASTER: clic rapido = colpo singolo, tasto sinistro tenuto premuto = raggio
        // continuo (con due mouse anche per il giocatore 2)
        let mice = enc.mice();
        for &side in sides {
            let player = side as usize;
            if usize::from(mice) <= player || self.game.paddle_kind(side) != Some(PaddleKind::Blaster) {
                continue;
            }
            let c = &mut self.controls[player];
            if app.mouse.held(player) {
                let start = *c.mouse_hold.get_or_insert(now);
                if now - start >= 0.14 {
                    c.fire_hold = true;
                }
            } else {
                c.mouse_hold = None;
            }
        }
        for e in &app.knob_events {
            if !sides.iter().any(|s| *s as usize == e.player) {
                continue;
            }
            let c = &mut self.controls[e.player];
            match e.action {
                Action::Click => c.dash(now, moves),
                Action::LongClick => return true,
                Action::Select => c.select = true,
                Action::Activate => c.activate = true,
                Action::Rotate(_) => {}
            }
        }
        false
    }

    /// Input per il prossimo tick; lo scatto in avanti vale per un solo tick.
    ///
    /// Mosse speciali: lo scatto che completa un gesto diventa la mossa solo se la mossa parte
    /// davvero (stesse condizioni del core: opzione accesa, niente battuta, barra sufficiente,
    /// nessuna mossa né bonus armato), e allora lo scatto normale di quel tick non c'è; altrimenti
    /// resta uno scatto normale, così un gesto senza barra non fa perdere lo scatto.
    fn take_input(&mut self) -> Input {
        let mut input = Input::default();
        let g = &self.game;
        let ready = Side::BOTH.map(|side| {
            g.super_moves()
                && !g.serving()
                && g.next.as_ref().is_some_and(|n| n.players[side as usize].special_ready(&g.params))
        });
        for (((cmd, c), pad), ready) in input
            .players
            .iter_mut()
            .zip(self.controls.iter_mut())
            .zip(&self.game.paddles)
            .zip(ready)
        {
            cmd.direction = c.direction;
            cmd.fast = c.fast;
            cmd.forward = std::mem::take(&mut c.forward);
            cmd.fire = c.fire_hold;
            if let Some(special) = c.special.take()
                && ready
            {
                cmd.special = Some(special);
                cmd.forward = false;
                cmd.fire = false;
            }
            cmd.select = std::mem::take(&mut c.select);
            cmd.activate = std::mem::take(&mut c.activate);
            // touch: posizione del dito come quella di un encoder (pixel dal bordo alto)
            cmd.top_offset = c.target.map(|y| (y - to_f32(pad.height) / 2.0).round() as i32);
            if c.bonus_selects > 0 {
                c.bonus_selects -= 1;
                cmd.select = true;
            } else if std::mem::take(&mut c.bonus_use) {
                cmd.activate = true;
            }
        }
        // encoder: la manopola dà la posizione a ogni tick (con STEER, lontana dalla racchetta, sterza)
        if let Some(knob) = self.knob {
            for &side in self.active_sides() {
                let cmd = &mut input.players[side as usize];
                cmd.top_offset = cmd.top_offset.or(knob[side as usize]);
            }
        }
        for cpu in &mut self.cpus {
            input.players[cpu.side() as usize] = cpu.input(&self.game);
        }
        input
    }

    fn update(&mut self, app: &mut App, dt: f64) -> Option<Scene> {
        // il lampo del punto si spegne anche a partita finita: quello del punto decisivo, se si
        // fermasse qui, coprirebbe di bianco tutto il GAME OVER (e YOU WIN)
        self.flash = (self.flash - dt).max(0.0);
        // la scossa dei colpi forti/punti scorre solo fuori dal lampo bianco (così sul punto si
        // vede intera subito dopo i 3 frame di lampo) e anche a partita appena finita
        if self.flash <= 0.0 && self.field_shake > 0.0 {
            self.field_shake = (self.field_shake - dt * 60.0).max(0.0);
        }
        for c in &mut self.cracks {
            c.age = (c.age + (dt * 60.0) as f32).min(CRACK_FULL);
        }
        self.net_receive(app, dt);
        // sfondo e scintille del laser vanno avanti sempre, anche in pausa e a partita finita
        let u = app.renderer.world_h / 240.0;
        if let Some(theme) = self.backdrop.as_ref().map(Backdrop::theme) {
            let accent = self.backdrop_accent(app, theme);
            if let Some(b) = &mut self.backdrop {
                crate::prof::time("backdrop_upd", || b.update(dt as f32, app.renderer.world_w / u, accent));
            }
        }
        if let Some(s) = &mut self.stands {
            s.update(dt as f32);
        }
        let pen = self
            .laser_time(app)
            .and_then(|e| laser::pen(e, app.renderer.world_w, app.renderer.world_h, &self.score_spots(app)));
        self.sparks.update(dt as f32, pen, u);
        // con GAME OVER, dopo la chiusura da televisore lo schermo resta nero per un po'
        let black = if self.over_texts().0 == Some("game_over") {
            app.attract.game_over_black_seconds()
        } else {
            0.0
        };
        if let Some(left) = &mut self.game_over {
            *left -= dt;
            if *left > -black {
                self.net_send();
                return None;
            }
            // online: la rivincita, dalla scelta della racchetta
            if self.online.is_some() {
                return Some(Scene::Paddles(PaddlePick::online(app)));
            }
            // CHALLENGE: fine della sfida, livello vinto o continue; altrimenti l'attract
            if self.duel.is_some() {
                let winner = if self.game.score[0] > self.game.score[1] {
                    Side::Left
                } else {
                    Side::Right
                };
                return Some(challenge_ui::duel_over(app, winner));
            }
            let Some((_, score)) = self.challenge else {
                return Some(Scene::Attract(Attract::new(&app.attract, false)));
            };
            if self.training {
                // allenamento: dopo il GAME OVER si torna al menu, pronti per un'altra
                app.run = None;
                return Some(Scene::Menu(Menu::new(app)));
            }
            let difficulty = app.cfg.game.difficulty;
            let run = app.run.as_mut().expect("CHALLENGE senza partita");
            run.score = score.total;
            let me = score.side as usize;
            let (me, cpu) = (self.game.score[me], self.game.score[1 - me]);
            return Some(if run.omega() {
                // OMEGA: vinto, i premi e il finale speciale; perso, niente continue: il finale
                // normale
                if me > cpu {
                    Scene::Clear(Clear::new(app, cpu))
                } else {
                    let guardian = run.guardian;
                    Scene::Ending(Ending::new(app, guardian))
                }
            } else if me > cpu && run.level + 1 == LEVELS {
                // l'ultimo avversario: il finale, o l'allarme di OMEGA se la scala è stata fatta
                // tutta a HARD o EXPERT
                if challenge_ui::omega_open(run, difficulty) {
                    Scene::Warning(Warning::new(app, cpu))
                } else {
                    Scene::Ending(Ending::new(app, cpu))
                }
            } else if me > cpu {
                Scene::Clear(Clear::new(app, cpu))
            } else {
                Scene::Continue(Continue::new(app))
            });
        }
        // nella demo comandano le CPU: tasti, gettone e Start li legge la scena Demo
        if !self.demo {
            if input::pressed(KeyCode::Escape) {
                return Some(self.leave_for_menu(app));
            }
            // online non c'è pausa: l'altro non può aspettare
            if (input::pressed(KeyCode::P) || input::pressed(KeyCode::Pause)) && self.online.is_none() {
                self.paused = !self.paused;
            }
            // CHALLENGE contro la CPU: può entrare un nuovo sfidante (non durante la sfida)
            let held = !self.paused && self.read_join(app, dt);
            if !self.paused
                && let Some((_, score)) = self.challenge
                && let Some(scene) = challenge_ui::challenger_during_play(app, score.total, held)
            {
                return Some(scene);
            }
            if self.paused {
                // se in pausa si gira la manopola, la racchetta alla ripresa non salta
                self.knobs_ready = false;
                // encoder e mouse spinner: il click (DASH sul Deck) riprende, la pressione lunga
                // torna al menu
                for e in app.knob_events.clone() {
                    match e.action {
                        Action::Click => self.paused = false,
                        Action::LongClick => return Some(self.leave_for_menu(app)),
                        _ => {}
                    }
                }
                // touch: MENU in basso torna al menu, un tocco altrove riprende
                let (h, s) = (app.renderer.world_h, app.scale());
                for p in touch::taps() {
                    if (p.y - (h / 2.0 + 90.0 * s)).abs() < 30.0 * s {
                        return Some(self.leave_for_menu(app));
                    }
                    self.paused = false;
                    for c in &mut self.controls {
                        (c.finger, c.target) = (None, None);
                    }
                }
                return None;
            }
            if self.countdown > 0.0 && self.online.is_none() {
                // un bip a ogni secondo, poi il via; la logica non avanza (partite identiche). In
                // CHALLENGE la voce dice "READY?" all'inizio e "GO!" al via, al posto del suo bip
                let calls = self.challenge.is_some() || self.duel.is_some();
                if calls && self.countdown == COUNTDOWN_TIME {
                    app.say(Call::Ready);
                }
                let before = self.countdown.ceil();
                self.countdown -= dt;
                if self.countdown <= 0.0 {
                    self.countdown = 0.0;
                    if calls {
                        app.say(Call::Go);
                    } else {
                        app.play(Event::Boost);
                    }
                } else if self.countdown.ceil() < before {
                    app.play(Event::Wall);
                }
                return None;
            }
            self.read_keys(app);
            self.read_pads(app);
            if self.read_knobs(app) {
                return Some(self.leave_for_menu(app));
            }
            if self.read_touch(app) && self.online.is_none() {
                self.paused = true;
                return None;
            }
        }
        if let Some(fx) = &mut self.fx {
            fx.update(dt);
        }
        // online: chi è avanti rallenta un po', finché i due orologi sono allineati
        let rate = self.online.as_ref().map_or(1.0, |o| o.session.rate());
        self.accumulator += dt.min(MAX_FRAME_TIME) * rate;
        // i suoni dei tick del frame, insieme alla fine (come il MiSTer: un effetto per frame)
        let mut sound = FrameSound::default();
        while self.accumulator >= PHYSICS_STEP {
            self.accumulator -= PHYSICS_STEP;
            self.previous = self.snapshot();
            // online: se la partita aspetta i comandi dell'altro non va avanti, e i comandi di
            // questo giocatore restano per il prossimo tick
            let waiting = self.online.as_ref().is_some_and(|o| o.session.stalled());
            let input = if waiting { Input::default() } else { self.take_input() };
            if waiting {
                self.accumulator = 0.0;
            }
            if let Some(fx) = &mut self.fx {
                fx.before_tick(&self.game);
            }
            let homes = self.game.paddles.each_ref().map(|pad| pad.at_home());
            let armed_before = self.game.next.as_ref().map(|n| [n.players[0].armed, n.players[1].armed]);
            let before = self.game.score;
            let events = match &mut self.online {
                Some(o) => {
                    let events = o.session.tick(input.players[self.solo as usize]);
                    self.game.clone_from(o.session.game());
                    events
                }
                None => self.game.step(&input),
            };
            if let Some((_, score)) = &mut self.challenge {
                score.on_tick(&self.game, before, events);
            }
            // lo scatto che intercetta la palla la colpisce subito: la racchetta a schermo non
            // scivola, altrimenti la palla rimbalzerebbe prima che arrivi
            if events.has(Event::Hit) || events.has(Event::Boost) {
                for (side, pad) in self.game.paddles.iter().enumerate() {
                    let away = if side == 0 {
                        self.game.ball.vx > 0
                    } else {
                        self.game.ball.vx < 0
                    };
                    if homes[side] && !pad.at_home() && away {
                        self.pad_draw_x[side] = to_f32(pad.x);
                    }
                }
            }
            if let Some(fx) = &mut self.fx {
                fx.after_tick(&self.game, events, app.scale());
            }
            // colpi della racchetta: scossa del campo (MAX, SMASH), crepa nel vetro (MAX), scintille
            // proporzionali alla forza (normale, scatto/Lv.1, raffica MAX/SMASH/SUPER)
            let hit_any = events.has(Event::Hit)
                || events.has(Event::Boost)
                || events.has(Event::Super)
                || events.has(Event::SpecialHit);
            if hit_any {
                let hitter = usize::from(self.game.ball.vx < 0);
                let is_wall_1p = self.game.players == 1 && hitter == 1;
                let smash_hit = events.has(Event::Boost)
                    && armed_before.is_some_and(|a| a[hitter] == Some(Bonus::Smash));
                let special_lvl = if events.has(Event::SpecialHit) {
                    self.game.next.as_ref().map_or(0, |n| n.special_level)
                } else {
                    0
                };
                let max_hit = special_lvl >= paddws_core::MAX_SPECIAL_LEVEL;
                if max_hit {
                    self.field_shake = self.field_shake.max(8.0);
                    if self.glass_on(app) {
                        let h = app.renderer.world_h;
                        let u = h / 240.0;
                        let wa = (app.renderer.world_w / u).floor() as i32;
                        let pad = &self.game.paddles[hitter];
                        let face_x = to_f32(if hitter == 0 { pad.right() } else { pad.left() });
                        let cx = (face_x / u).round().clamp(6.0, (wa - 7).max(6) as f32) as i32;
                        let cy = ((h - to_f32(self.game.ball.y)) / u).round().clamp(6.0, 233.0) as i32;
                        self.add_crack(cx, cy, hitter == 1);
                    }
                } else if smash_hit {
                    self.field_shake = self.field_shake.max(6.0);
                }
                if !is_wall_1p {
                    let strength = if max_hit || smash_hit || events.has(Event::Super) {
                        laser::HitStrength::Max
                    } else if events.has(Event::Boost) || special_lvl > 0 {
                        laser::HitStrength::Strong
                    } else {
                        laser::HitStrength::Normal
                    };
                    let h = app.renderer.world_h;
                    let u = h / 240.0;
                    let pad = &self.game.paddles[hitter];
                    let face_x = to_f32(if hitter == 0 { pad.right() } else { pad.left() });
                    let iy = h - to_f32(self.game.ball.y);
                    let dir = if hitter == 0 { 1.0 } else { -1.0 };
                    let spark_col = if self.fx.is_some() && strength != laser::HitStrength::Normal {
                        App::color(app.cfg.colors.accent)
                    } else {
                        App::color(app.cfg.colors.lgray)
                    };
                    self.sparks.burst(vec2(face_x, iy), dir, strength, u, spark_col);
                }
            }
            for event in events.iter() {
                // la demo suona solo con i suoni dell'attract
                // colpo della racchetta HAMMER della CPU (la palla riparte verso il giocatore): la
                // sua rete vibra
                if event == Event::Hit
                    && self.net_kind() == Some(PaddleKind::Hammer)
                    && (self.game.ball.vx > 0) == (self.solo == Side::Right)
                {
                    self.hammer_net = 0.0;
                }
                // colpo di racchetta: l'onda sullo scudo del GUARDIAN parte dalla palla
                if matches!(event, Event::Hit | Event::Boost)
                    && let Some(b) = &mut self.backdrop
                {
                    let h = app.renderer.world_h;
                    let u = h / 240.0;
                    b.hit(to_f32(self.game.ball.x) / u, (h - to_f32(self.game.ball.y)) / u);
                }
                // TELEPORT: si sente solo il salto vero, non i ritorni sul punto d'arrivo che il
                // mouse o lo spinner provocano a ogni tick (`NextFx::new_jump`)
                let repeat = event == Event::Teleport && !self.fx.as_ref().is_some_and(|f| f.new_jump);
                if (!self.demo || app.cfg.game.attract_sound) && !repeat {
                    sound.add(event);
                    if event == Event::SpecialHit
                        && let Some(special) = self.game.next.as_ref().and_then(|n| n.special_flight)
                    {
                        sound.special_hit(special);
                    }
                }
                if event == Event::Score {
                    self.flash = FLASH_TIME;
                    self.field_shake = self.field_shake.max(8.0);
                    let target = self.target(app);
                    let decisive = !self.demo && self.game.players == 2 && self.game.score.iter().any(|&sc| sc >= target);
                    // la ola parte dal lato di chi ha segnato, e il pubblico esulta (non nella demo)
                    if let Some(s) = &mut self.stands {
                        s.point(self.game.score[0] > before[0], decisive);
                    }
                    // il pubblico esulta anche nella demo, se l'attract ha i suoni (solo con le tribune)
                    if (!self.demo || app.cfg.game.attract_sound) && self.stands_on(app) {
                        app.sid_music.crowd();
                    }
                    if self.game.players == 1 {
                        self.lives = self.lives.saturating_sub(1); // palla mancata contro il muro
                    }
                }
            }
            // fine partita: chi arriva per primo ai punti stabiliti, o le vite finite in singolo;
            // la demo finisce invece a tempo
            if self.demo {
                continue;
            }
            let target = self.target(app);
            let over = if self.game.players == 2 {
                self.game.score.iter().any(|&s| s >= target)
            } else {
                self.lives == 0
            };
            if over {
                self.game_over = Some(app.attract.game_over_seconds());
                // online: com'è andato il collegamento, nella console del browser
                if let Some(o) = &self.online {
                    let [left, right] = self.game.score;
                    info!("online: {left}-{right} al tick {}, {:?}", o.session.now(), o.session.stats());
                }
                // vittoria contro la CPU: la voce "YOU WIN!" con la scritta (all'ultimo livello
                // della CHALLENGE la dice il finale, poco dopo); "PERFECT!" se un giocatore vince
                // senza punti dell'avversario, anche in due
                let omega_next = app.run.as_ref().is_some_and(|r| challenge_ui::omega_open(r, app.cfg.game.difficulty));
                let last = !self.training && !omega_next && self.challenge.is_some_and(|(level, _)| level + 1 == LEVELS);
                if !last && self.perfect() {
                    sound.shout = Some(Call::Perfect);
                } else if self.winner() == Some("you_win") && !last {
                    sound.shout = Some(Call::YouWin);
                }
                break;
            }
        }
        // online: i comandi all'altro, e il conto alla rovescia della sessione con i suoi suoni
        self.net_send();
        if let Some(o) = &self.online {
            let left = o.session.countdown();
            if self.countdown > 0.0 && left <= 0.0 {
                app.say(Call::Go);
            } else if left.ceil() < self.countdown.ceil() {
                app.play(Event::Wall);
            }
            self.countdown = left;
        }
        // OMEGA ha cambiato forma: lo sfondo si guasta e prende il colore nuovo
        let form = self.omega_form();
        if form != self.omega_seen {
            self.omega_seen = form;
            if let Some(b) = &mut self.backdrop {
                b.morph();
            }
        }
        // nel bullet time gli effetti rallentano con il gioco
        app.play_frame(sound, self.game.next.as_ref().is_some_and(|n| n.bullet_on));
        self.hammer_net += dt;
        let unit = app.renderer.world_h / 240.0;
        for (x, pad) in self.pad_draw_x.iter_mut().zip(&self.game.paddles) {
            *x = slide(*x, to_f32(pad.x), dt, unit);
        }
        None
    }

    /// Punti per vincere: quelli del livello in CHALLENGE, altrimenti quelli delle opzioni.
    fn target(&self, app: &App) -> u16 {
        if let Some(o) = &self.online {
            return o.points;
        }
        match (self.challenge, self.duel) {
            (Some((level, _)), _) | (None, Some(level)) => challenge_ui::rung(level).points,
            (None, None) => app.cfg.game.points_to_win.max(1),
        }
    }

    /// Tempo della musica: `fast` al match point (in due, uno dei giocatori a un punto dalla
    /// vittoria: dura fino alla fine della partita, perché i punti non calano), `slow` nel bullet
    /// time di NEXT (anche durante la rampa d'entrata).
    pub fn tempo(&self, app: &App) -> (bool, bool) {
        let target = self.target(app);
        let fast = self.game.players == 2 && self.game.score.iter().any(|&s| s.saturating_add(1) >= target);
        let slow = self.game.next.as_ref().is_some_and(|n| n.bullet_on);
        (fast, slow)
    }

    /// Posizioni interpolate tra gli ultimi due tick: movimento fluido a qualunque refresh.
    fn positions(&self, scale: f32) -> [(f32, f32); 3] {
        let alpha = (self.accumulator / PHYSICS_STEP) as f32;
        let snap = SNAP_DISTANCE * scale;
        let current = self.snapshot();
        let mut pos: [(f32, f32); 3] = std::array::from_fn(|i| {
            let ((x0, y0), (x1, y1)) = (self.previous[i], current[i]);
            if (x1 - x0).abs() > snap || (y1 - y0).abs() > snap {
                (x1, y1)
            } else {
                (x0 + (x1 - x0) * alpha, y0 + (y1 - y0) * alpha)
            }
        });
        pos[0].0 = self.pad_draw_x[0];
        pos[1].0 = self.pad_draw_x[1];
        pos
    }

    /// Rifà il buffer dello sfondo prima del frame (`Scene::prepare`).
    fn prepare(&self, app: &App) {
        if let Some(b) = &self.backdrop
            && app.cfg.game.background > 0
        {
            let r = &app.renderer;
            crate::prof::time("backdrop_prep", || b.prepare(r, r.world_w, r.world_h, self.backdrop_accent(app, b.theme())));
        }
    }

    fn draw(&self, app: &App) {
        let r = &app.renderer;
        let colors = &app.cfg.colors;
        let white = App::color(colors.white);
        if self.flash > 0.0 {
            r.fill(white);
            return;
        }
        let s = app.scale();
        let p = &self.game.params;
        let (w, h) = (r.world_w, r.world_h);
        let (invert, shake) = NextFx::hit_stop(&self.game, h / 240.0);
        if invert {
            r.fill(white); // hit-stop del SUPER: un istante a schermo invertito
            return;
        }
        // scossa del campo (colpi MAX, SMASH, punto): sposta sfondo, tribune, riflesso nel vetro,
        // campo, racchette, palla, capsule, crepa, scintille e punteggi; l'HUD in alto resta fermo
        let u = h / 240.0;
        let cam_shake = if app.cfg.game.screen_shake { self.field_shake_offset(u) } else { Vec2::ZERO };
        if cam_shake != Vec2::ZERO {
            r.set_shake(cam_shake);
        }

        // nel bullet time tutto diventa grigio e sfocato tranne la racchetta di chi l'ha attivato,
        // disegnata dopo, nitida (senza la sfocatura resta solo il grigio)
        let bullet = next_ui::bullet_time(&self.game);
        let blurred = bullet.is_some() && r.begin_blur();
        let white = next_ui::slowed_color(white, bullet.is_some(), white, App::color(colors.lgray));
        // fine partita: secondi dall'inizio (dopo il lampo del punto) e, con GAME OVER, il campo
        // che si spegne (`attract::net_off`, `attract::pads_left`)
        let over = self
            .game_over
            .map(|left| (app.attract.game_over_seconds() - left - FLASH_TIME).max(0.0));
        let field_off = over.filter(|_| self.over_texts().0 == Some("game_over"));
        // sfondo dell'avversario sotto tutto, all'intensità di BACKGROUND (più tenue nel bullet time,
        // e sfocato con il resto); OMEGA nel colore della forma che ha. Con GAME OVER si spegne
        // insieme alla mezzeria, prima che le racchette si accorcino: le racchette e le scritte si
        // tolgono con riquadri neri, che sullo sfondo si vedrebbero
        if let Some(b) = &self.backdrop {
            let k = f32::from(app.cfg.game.background.min(100)) / 100.0;
            let k = if bullet.is_some() { k * 0.5 } else { k };
            let k = k * (1.0 - field_off.map_or(0.0, attract::net_off));
            if k > 0.0 {
                crate::prof::time("backdrop", || b.draw(r, w, h, self.backdrop_accent(app, b.theme()), k));
            }
        }
        // tribune sotto il vetro (STANDS, dove c'è lo sfondo): alla luce piena anche con
        // BACKGROUND basso, più tenui nel bullet time, spente col campo a GAME OVER come lo sfondo
        let glass = self.glass_on(app);
        let glass_k = if bullet.is_some() { 0.5 } else { 1.0 } * (1.0 - field_off.map_or(0.0, attract::net_off));
        if let (true, Some(s), Some(b)) = (self.stands_on(app), &self.stands, &self.backdrop) {
            let intro_f = if self.demo || self.game.score != [0, 0] || self.countdown <= 0.0 {
                127
            } else {
                (((COUNTDOWN_TIME - self.countdown).max(0.0) * 60.0).floor() as u32).min(127)
            };
            let match_point = !self.demo && self.game_over.is_none() && self.tempo(app).0;
            crate::prof::time("stands", || s.draw(w, h, self.backdrop_accent(app, b.theme()), glass_k, intro_f, match_point));
        }
        // mezzeria e punteggi: nel colore dell'avversario con LASER FIELD (grigi nel bullet time),
        // composti dalla penna laser nel conto alla rovescia, con il lampo finale
        let laser_e = self.laser_time(app);
        let field = match self.field_accent(app) {
            Some(_) if bullet.is_some() => App::color(colors.lgray),
            Some(c) => c,
            None => white,
        };
        let field = lerp_color(field, WHITE, laser_e.map_or(0.0, laser::flash) * 0.7);
        let net_end = laser_e.map_or(h, |e| laser::net_end(e, h));
        let net_off = field_off.map_or(0.0, attract::net_off) * h;
        // touch: in cima alla linea il simbolo della pausa (`draw_pause_hint`) al posto dei trattini
        let pause_hint = self.pause_hint(app);
        let pos = self.positions(s);
        let ball = &self.game.ball;
        // YOU WIN e CPU WINS non hanno il riquadro nero: la palla ferma al centro, rimasta dopo l'ultimo
        // punto, non deve restare sotto la scritta (quella che salta è la palla dell'animazione)
        let over_no_box = over.is_some() && self.over_texts().0.is_none();
        // mezzeria, racchette, palla e punteggi: stanno sul vetro e (con GLASS) ci si
        // riflettono, una seconda volta spostati in basso a destra, scuri e a retino (`Renderer::begin_ghost`)
        // (la palla no, in nessuna forma: né scie, né cometa, né colpo speciale)
        let ghost_off = vec2(3.0, 4.0) * (h / 240.0);
        // il riflesso delle racchette è profondo la metà: spostato di 2 pixel arcade in tutti e due i
        // versi (come la memoria delle racchette di pong_top.v)
        let pad_back = PAD_GHOST_BACK * (h / 240.0);
        let objects = |ghost: bool| {
            if let Some(fx) = &self.fx {
                let field = || fx.draw_field(app, &self.game, &pos, shake, bullet.map(|b| b.side), self.wall_build(), !over_no_box && !ghost, ghost);
                if ghost {
                    crate::prof::time("ghost_field", field);
                } else {
                    field();
                }
                if ghost {
                    // il riflesso delle racchette è profondo la metà
                    crate::prof::time("ghost_pads", || {
                        r.ghost_shift(Some(pad_back));
                        for (side, &at) in pos.iter().take(2).enumerate() {
                            if bullet.map(|b| b.side) != Some(side) {
                                fx.draw_pad(app, &self.game, at, shake, side, self.wall_build());
                            }
                        }
                        r.ghost_shift(None);
                    });
                }
            }
            for (pad, &(x, y)) in self.game.paddles.iter().zip(&pos).filter(|_| self.fx.is_none()) {
                if ghost {
                    r.ghost_shift(Some(pad_back));
                }
                r.rect_centered(x, y, to_f32(pad.width), to_f32(pad.height), white);
                if self.game.evo {
                    r.rect_centered(
                        x,
                        y,
                        to_f32(pad.width),
                        to_f32(pad.boost_height),
                        App::color(colors.lgray),
                    );
                }
                if ghost {
                    r.ghost_shift(None);
                }
            }
            if self.fx.is_none() && !over_no_box && !ghost {
                let d = to_f32(ball.radius) * 2.0;
                if let Some(level) = next_ui::serve_scan_level(&self.game) {
                    let jitter = (self.game.tick / 32).is_multiple_of(2);
                    next_ui::draw_scan_ball(
                        r,
                        pos[2],
                        d,
                        u,
                        white,
                        App::color(colors.lgray),
                        level,
                        jitter,
                        false,
                        ball.vx > 0,
                    );
                } else {
                    r.rect_centered(pos[2].0, pos[2].1, d, d, white);
                }
            }
            // linea tratteggiata centrale (in NEXT la COMETA ne spazza i trattini), sopra racchette e palla
            let dash = (10.0 * s).floor().max(1.0);
            let line_w = ((to_f32(p.pad_width) / 2.0).floor() * w / 800.0).floor().max(1.0);
            let mut y = if let Some(kind) = self.net_kind() {
                self.draw_net(app, kind, field, (net_off, net_end), pause_hint);
                h
            } else if self.omega() && !self.demo {
                self.draw_omega_net(app, field, (net_off, net_end), pause_hint);
                h
            } else {
                0.0
            };
            let mut i = 0;
            let hole = self.net_hole(app);
            while y < h {
                let dx = self.fx.as_ref().map_or(0.0, |fx| fx.dash_offset(i));
                if !(pause_hint && y < PAUSE_ICON_BOTTOM * s) && y >= net_off && y <= net_end {
                    net_rect(w / 2.0 - line_w / 2.0 + dx, y, line_w, dash.min(h - y), field, hole);
                }
                y += dash * 2.0;
                i += 1;
            }

            // GAME OVER: spenta la mezzeria se ne va la palla e le racchette si accorciano fino a sparire
            if let Some(t) = field_off.filter(|_| !ghost) {
                let left = attract::pads_left(t);
                if left < 1.0 {
                    let d = to_f32(ball.radius) * 4.0;
                    r.rect_centered(pos[2].0, pos[2].1, d, d, BLACK);
                    for (pad, &(x, y)) in self.game.paddles.iter().zip(&pos) {
                        let (ph, cw) = (to_f32(pad.height) + 4.0 * s, to_f32(pad.width) * 6.0);
                        let cut = ph * (1.0 - left) / 2.0;
                        let top = r.screen_y(y) - ph / 2.0;
                        draw_rectangle(x - cw / 2.0, top, cw, cut, BLACK);
                        draw_rectangle(x - cw / 2.0, top + ph - cut, cw, cut, BLACK);
                    }
                }
            }

            // punteggi rivolti ai giocatori, seduti ai lati sinistro e destro del tavolo, oppure (SCORES:
            // UPRIGHT) dritti in alto ai lati della linea centrale, record e palle del singolo a destra,
            // come sul MiSTer
            let (ox, oy) = (60.0 * w / 800.0, 60.0 * h / 480.0);
            let font = &app.assets.font_score;
            let score = self.game.score;
            // i punteggi nel colore del campo; nel conto alla rovescia del laser compaiono al passaggio della penna
            let score_color = |side: usize| {
                let mut c = field;
                c.a = laser_e.map_or(1.0, |e| laser::score_shown(e, side));
                c
            };
            if app.cfg.game.scores_upright {
                let y = 42.0 * h / 480.0;
                r.text_centered(&format!("{:02}", score[0]), font, 50.0 * s, w / 2.0 - 2.0 * ox, y, 0.0, score_color(0));
                if self.game.players == 2 {
                    r.text_centered(&format!("{:02}", score[1]), font, 50.0 * s, w / 2.0 + 2.0 * ox, y, 0.0, score_color(1));
                } else {
                    let text = &app.assets.font_text;
                    let x = w / 2.0 + 2.0 * ox;
                    r.text_centered(&format!("TOP {:02}", self.game.best), text, r.text_1x(), x, 30.0 * h / 480.0, 0.0, white);
                    r.text_centered(&format!("BALLS {}", self.lives), text, r.text_1x(), x, 30.0 * h / 480.0 + 28.0 * s, 0.0, white);
                }
            } else {
                r.text_centered(
                    &format!("{:02}", score[0]),
                    font,
                    50.0 * s,
                    w / 2.0 - ox,
                    h - oy,
                    FRAC_PI_2,
                    score_color(0),
                );
                if self.game.players == 2 {
                    r.text_centered(
                        &format!("{:02}", score[1]),
                        font,
                        50.0 * s,
                        w / 2.0 + ox,
                        oy,
                        -FRAC_PI_2,
                        score_color(1),
                    );
                } else {
                    // record in singolo, centrato sul punteggio
                    let text = format!("TOP {:02}", self.game.best);
                    r.text_centered(
                        &text,
                        &app.assets.font_text,
                        r.text_1x(),
                        w / 2.0 - ox - 55.0 * s,
                        h - oy,
                        FRAC_PI_2,
                        white,
                    );
                    // palle rimaste, accanto al record
                    r.text_centered(
                        &format!("BALLS {}", self.lives),
                        &app.assets.font_text,
                        r.text_1x(),
                        w / 2.0 - ox - 85.0 * s,
                        h - oy,
                        FRAC_PI_2,
                        white,
                    );
                }
            }
        };
        // il riflesso prima, sotto (non nel bullet time, che disegna in uno strato suo)
        if glass && app.cfg.game.reflection_on() && !blurred && glass_k > 0.0 && r.begin_ghost(ghost_off, f32::from(app.cfg.game.reflection_gain) / 100.0) {
            crate::prof::time("ghost", || objects(true));
            r.end_ghost();
        }
        crate::prof::time("objects", || objects(false));
        // crepe grigie sul vetro (colpi MAX, con vetro acceso): restano fino a fine partita
        if glass && !blurred && bullet.is_none() {
            let wa = (w / u).floor() as i32;
            let gray = Color::new(white.r * CRACK_GRAY, white.g * CRACK_GRAY, white.b * CRACK_GRAY, white.a);
            for crack in &self.cracks {
                crack.draw(u, wa, gray);
            }
        }
        // penna laser e scintille (della penna e degli impatti)
        // (la penna nel colore dell'avversario anche quando il campo resta bianco, come con ARCADE)
        let ink = match self.pen_accent(app) {
            Some(c) if bullet.is_none() => lerp_color(c, WHITE, laser_e.map_or(0.0, laser::flash) * 0.7),
            _ => field,
        };
        self.sparks.draw(u, ink);
        if let Some(p) = laser_e.and_then(|e| laser::pen(e, w, h, &self.score_spots(app))) {
            laser::draw_head(p, u, ink);
        }
        // l'HUD fisso (riserve, barre delle mosse, punteggio arcade) resta fermo mentre il campo trema
        if cam_shake != Vec2::ZERO {
            r.set_shake(Vec2::ZERO);
        }
        if let Some(fx) = &self.fx {
            fx.draw_hud(app, &self.game);
        }
        if let Some((level, score)) = self.challenge.as_ref().filter(|_| !self.training) {
            // punti arcade in basso dalla parte dell'avversario (mai sotto la racchetta del
            // giocatore, come sul MiSTer), lontano dai punteggi e dalla linea centrale, con il
            // livello e il moltiplicatore dello scambio
            let gray = App::color(colors.lgray);
            let font = &app.assets.font_text;
            let y = h - 14.0 * s;
            let size = r.text_1x();
            // il livello verso la linea centrale, il moltiplicatore verso il bordo, a due caratteri
            // dai punti (con le misure fisse il campo 4:3 li sovrapponeva)
            let (cx, dir) = if score.side == Side::Left { (w * 0.72, 1.0) } else { (w * 0.28, -1.0) };
            let total = format!("{:07}", score.total);
            let beside = |s: &str, toward: f32| {
                let half = (r.text_width(&total, font, size) + r.text_width(s, font, size)) / 2.0;
                cx + toward * dir * (half + r.text_1x())
            };
            r.text_centered(&total, font, size, cx, y, 0.0, white);
            let level = if *level == OMEGA_LEVEL { "OMEGA".to_string() } else { format!("L{}", level + 1) };
            r.text_centered(&level, font, size, beside(&level, -1.0), y, 0.0, gray);
            if score.multiplier() > 1 {
                let accent = App::color(colors.accent);
                let mult = format!("x{}", score.multiplier());
                r.text_centered(&mult, font, size, beside(&mult, 1.0), y, 0.0, accent);
            }
        }
        if blurred {
            r.end_blur(bullet.map_or(1.0, |b| b.k));
        }
        if let Some(fx) = &self.fx {
            if let Some(b) = bullet {
                fx.draw_pad(app, &self.game, pos[b.side], shake, b.side, self.wall_build());
            }
            fx.draw_labels(app, &self.game, &pos, shake);
        }
        if pause_hint {
            self.draw_pause_hint(app);
            self.draw_join_hint(app);
        }
        if self.countdown > 0.0 {
            // il numero direttamente sul campo, senza riquadro nero: si vedono lo sfondo e la mezzeria
            let size = 110.0 * s;
            let digit = format!("{}", self.countdown.ceil() as u32);
            r.text_centered(&digit, &app.assets.font_score, size, w / 2.0, h / 2.0, 0.0, white);
            // online: chi sta da una parte e chi dall'altra
            for side in 0..2 {
                if let Some(name) = online::player_name(app, side) {
                    let x = if side == 0 { w / 4.0 } else { 3.0 * w / 4.0 };
                    crate::online_ui::draw_player_name(app, side, &name, x, h / 2.0, white);
                }
            }
        }
        // passaggio di luce sul vetro a inizio partita NEXT (solo se il vetro c'è, non nel bullet time)
        if glass && !blurred && bullet.is_none() && let Some(pos) = self.glass_sheen_pos(w / (h / 240.0)) {
            r.draw_glass_sheen(pos);
        }
        // online: la partita è ferma perché i comandi dell'altro non arrivano
        if self.online_stalled() {
            let (t1, font) = (r.text_1x(), &app.assets.font_text);
            if crate::theme::PADD77 {
                // senza riquadro: ombra nera di un pixel arcade, la mezzeria si interrompe (`net_hole`)
                let o = h / 240.0;
                r.text_centered("WAITING FOR THE OTHER PLAYER", font, t1, w / 2.0 + o, h / 2.0 + o, 0.0, BLACK);
            } else {
                let half = r.text_width("WAITING FOR THE OTHER PLAYER", font, t1) / 2.0 + 8.0 * s;
                draw_rectangle(w / 2.0 - half, h / 2.0 - 16.0 * s, 2.0 * half, 32.0 * s, BLACK);
            }
            r.text_centered("WAITING FOR THE OTHER PLAYER", font, t1, w / 2.0, h / 2.0, 0.0, white);
        }
        if self.paused {
            let t1 = r.text_1x();
            r.text_centered("PAUSE", &app.assets.font_text, t1, w / 2.0, h / 2.0, 0.0, white);
            let gray = App::color(colors.lgray);
            let font = &app.assets.font_text;
            if app.touch {
                r.text_centered("TAP TO RESUME", font, t1, w / 2.0, h / 2.0 + 30.0 * s, 0.0, gray);
                r.text_centered("MENU", font, t1, w / 2.0, h / 2.0 + 90.0 * s, 0.0, white);
            } else if app.pad_used {
                r.text_centered("START TO RESUME", font, t1, w / 2.0, h / 2.0 + 30.0 * s, 0.0, gray);
                r.text_centered("B = MENU", font, t1, w / 2.0, h / 2.0 + 56.0 * s, 0.0, gray);
            } else if app.encoders.is_some() {
                r.text_centered("CLICK TO RESUME", font, t1, w / 2.0, h / 2.0 + 30.0 * s, 0.0, gray);
                r.text_centered("HOLD = MENU", font, t1, w / 2.0, h / 2.0 + 56.0 * s, 0.0, gray);
            }
        }
        if let Some(t) = over {
            // in NEXT chi ha vinto prende il colore di accento
            let colors = &app.cfg.colors;
            let winner_color = if self.fx.is_some() { colors.accent } else { colors.white };
            let (title, winner) = self.over_texts();
            // YOU WIN: la palla parte dalla racchetta del giocatore
            let me = pos[self.solo as usize];
            let ball = (vec2(me.0, r.screen_y(me.1)), to_f32(self.game.ball.radius) * 2.0);
            let (winner_color, accent) = (App::color(winner_color), App::color(colors.accent));
            let paint = crate::titles::paint(colors);
            let perfect = (&app.assets.titles.perfect, &paint);
            let opponent = self.over_opponent(app, &paint);
            let opp_ref = opponent.as_ref().map(|(a, p)| (*a, p));
            attract::draw_game_over_anim(&app.attract, perfect, opp_ref, r, title, winner, winner_color, accent, t, ball);
            if t >= attract::extras_at(title) {
                self.draw_duel_wins(app);
            }
            if field_off.is_some() {
                attract::draw_crt_close(r, t, app.attract.game_over_seconds() - FLASH_TIME);
            }
        }
    }

    /// Fine di un duello: i duelli vinti di fila da chi ha vinto (`Run::wins_after`), nella sua metà
    /// sotto il riquadro di chi ha vinto; con i punteggi rivolti ai giocatori (tavolo) girata verso
    /// di lui, come il suo punteggio.
    fn draw_duel_wins(&self, app: &App) {
        let (Some(_), Some(run)) = (self.duel, &app.run) else { return };
        let winner = if self.game.score[0] > self.game.score[1] { Side::Left } else { Side::Right };
        let r = &app.renderer;
        let (w, h) = (r.world_w, r.world_h);
        let toward = if winner == Side::Left { -1.0 } else { 1.0 };
        let x = w / 2.0 + toward * w / 4.0;
        let (y, rotation) = if app.cfg.game.scores_upright {
            (h * 0.69, 0.0)
        } else {
            (h / 2.0, -toward * FRAC_PI_2)
        };
        challenge_ui::draw_wins(app, run.wins_after(winner), x, y, rotation);
    }

    /// Rete dell'avversario: solo nella CHALLENGE contro la CPU (non nelle sfide tra due giocatori,
    /// nelle altre modalità e nella demo). OMEGA ha la sua (`draw_omega_net`).
    fn net_kind(&self) -> Option<PaddleKind> {
        let (level, _) = self.challenge.as_ref().filter(|_| !self.demo && self.duel.is_none())?;
        (*level != OMEGA_LEVEL).then(|| RUNGS[*level].kind)
    }

    /// Vetro acceso (riflesso degli oggetti e passaggio di luce a inizio partita): GLASS nel menu, una
    /// partita con lo sfondo e BACKGROUND non spento. Separato dalle tribune (`stands_on`), così le
    /// partite NEXT a due fuori dalla scalata hanno vetro e sfondo senza tribune.
    fn glass_on(&self, app: &App) -> bool {
        self.backdrop.is_some() && app.cfg.game.glass_on() && app.cfg.game.background > 0
    }

    /// Tribune accese (e il loro boato): STANDS nel menu, dove ci sono le tribune (`self.stands`) e lo
    /// sfondo, con o senza il vetro.
    fn stands_on(&self, app: &App) -> bool {
        self.stands.is_some() && self.backdrop.is_some() && app.cfg.game.stands && app.cfg.game.background > 0
    }

    /// Posizione della fascia di luce sul vetro (`d = 2*x + y - pos`) in questa partita, se il
    /// passaggio iniziale è in corso: solo a inizio partita NEXT, 0-0, alla fine del conto alla
    /// rovescia (frame 138-179, 0,70 s, a campo al laser già disegnato e prima del via).
    fn glass_sheen_pos(&self, wa: f32) -> Option<f32> {
        if self.demo || self.fx.is_none() || self.game_over.is_some() || self.countdown <= 0.0 || self.game.score != [0, 0] {
            return None;
        }
        let elapsed = (COUNTDOWN_TIME - self.countdown).max(0.0);
        let frame = (elapsed * 60.0).floor() as i32;
        glass_sheen_at(frame, wa)
    }

    /// Di chi è lo sfondo (e il colore del campo al laser): dell'avversario della scalata contro la
    /// CPU (anche OMEGA e l'allenamento), come la sua rete; nelle sfide, online e nelle partite NEXT
    /// a due fuori dalla scalata quello dell'avversario a caso di cui suona il tema (`theme`); nella
    /// demo di NEXT e della scalata quello della racchetta di destra (`demo_kind`).
    fn backdrop_theme(&self) -> Option<Theme> {
        if self.demo {
            return self.demo_kind.map(Theme::Kind);
        }
        match self.net_kind() {
            Some(kind) => Some(Theme::Kind(kind)),
            None if self.omega() && self.duel.is_none() => Some(Theme::Omega),
            None if self.duel.is_some() || self.online.is_some() || self.fx.is_some() => Some(Theme::Kind(self.theme)),
            None => None,
        }
    }

    /// Colore dell'avversario per mezzeria e punteggi, con LASER FIELD acceso e contro la CPU della
    /// scalata; None: bianchi come sempre. Con l'easter egg RED tutti rossi: il giallo di accento, che
    /// lo scambio dei colori (`App::set_egg`) disegna rosso.
    fn field_accent(&self, app: &App) -> Option<Color> {
        // ARCADE: il suo giallo sul campo è troppo; mezzeria e punteggi restano bianchi (la penna no)
        let pen = self.pen_accent(app)?;
        let arcade = !app.egg && self.backdrop_theme() == Some(Theme::Kind(PaddleKind::Arcade));
        Some(if arcade { App::color(app.cfg.colors.white) } else { pen })
    }

    /// Colore della penna del campo al laser e delle sue scintille: quello dell'avversario (con LASER
    /// FIELD acceso e uno sfondo; con l'easter egg il giallo di accento, che diventa rosso).
    fn pen_accent(&self, app: &App) -> Option<Color> {
        if !app.cfg.game.laser_field {
            return None;
        }
        let theme = self.backdrop_theme()?;
        Some(App::color(if app.egg {
            app.cfg.colors.accent
        } else {
            match theme {
                Theme::Kind(kind) => app.assets.portraits.accent_rgb(kind),
                Theme::Omega => app.assets.portraits.omega_accent(),
            }
        }))
    }

    /// Colore dello sfondo: dell'avversario, per OMEGA della forma che ha; con l'easter egg RED il
    /// giallo di accento, che lo scambio dei colori disegna rosso.
    fn backdrop_accent(&self, app: &App, theme: Theme) -> [u8; 3] {
        match theme {
            _ if app.egg => app.cfg.colors.accent,
            Theme::Kind(kind) => app.assets.portraits.accent_rgb(kind),
            Theme::Omega => app.assets.portraits.accent_rgb(RUNGS[self.omega_form() as usize].kind),
        }
    }

    /// Secondi dall'inizio del conto alla rovescia, mentre il campo si compone al laser.
    fn laser_time(&self, app: &App) -> Option<f32> {
        (self.countdown > 0.0 && self.field_accent(app).is_some()).then_some((COUNTDOWN_TIME - self.countdown) as f32)
    }

    /// Dove stanno i due punteggi, come in `draw`: la penna del laser li percorre.
    fn score_spots(&self, app: &App) -> [laser::Spot; 2] {
        let r = &app.renderer;
        let (w, h, s) = (r.world_w, r.world_h, app.scale());
        let (ox, oy) = (60.0 * w / 800.0, 60.0 * h / 480.0);
        let half = r.text_width("00", &app.assets.font_score, 50.0 * s) / 2.0;
        let spot = |cx, cy, rotation| laser::Spot { cx, cy, rotation, half };
        if app.cfg.game.scores_upright {
            let y = 42.0 * h / 480.0;
            [spot(w / 2.0 - 2.0 * ox, y, 0.0), spot(w / 2.0 + 2.0 * ox, y, 0.0)]
        } else {
            [spot(w / 2.0 - ox, h - oy, FRAC_PI_2), spot(w / 2.0 + ox, oy, -FRAC_PI_2)]
        }
    }

    /// Partita contro OMEGA (anche nell'allenamento).
    pub fn omega(&self) -> bool {
        self.challenge.is_some_and(|(level, _)| level == OMEGA_LEVEL)
    }

    /// Forma di OMEGA (0 ARCADE ... 6 GUARDIAN, l'avversario della scala di cui ha la racchetta):
    /// la sezione della sua musica.
    pub fn omega_form(&self) -> u8 {
        let kind = self.game.morph().and_then(|side| self.game.paddle_kind(side));
        RUNGS.iter().position(|r| Some(r.kind) == kind).unwrap_or(0) as u8
    }

    /// Rete di OMEGA: la rete di sempre (trattini 2x4 a 240 righe, uno ogni 8 righe, sulla
    /// mezzeria) con ogni trattino spostato in orizzontale fino a 3 pixel dalla voce 2 del SID, il
    /// basso col wobble: 120 ms della voce su tutta l'altezza, agganciati come un oscilloscopio
    /// (`scope::net_offsets`). Come le altre reti: nel colore del campo (`white`, grigia nel bullet
    /// time), solo fra le righe `net_off` (sopra, a fine partita, è spenta) e `net_end` (sotto, nel
    /// conto alla rovescia del laser, non c'è ancora), senza la zona del simbolo della pausa; la
    /// COMETA la sposta.
    fn draw_omega_net(&self, app: &App, white: Color, (net_off, net_end): (f32, f32), pause_hint: bool) {
        let r = &app.renderer;
        let (w, h) = (r.world_w, r.world_h);
        let (s, u) = (app.scale(), h / 240.0);
        let dash = (10.0 * s).floor().max(1.0);
        let gain = crate::music::VOLUME * config::volume_gain(app.cfg.game.music_volume);
        let offsets = match crate::scope::read(&app.sid_music, 1) {
            Some((x, rate)) => crate::scope::net_offsets(&x, rate, crate::scope::NET_PEAK * gain),
            None => [0; crate::scope::NET_DASHES],
        };
        let hole = self.net_hole(app);
        for (k, dx) in offsets.iter().enumerate() {
            let y = (k * crate::scope::NET_STEP) as f32 * u;
            if y < net_off || y > net_end || (pause_hint && y < PAUSE_ICON_BOTTOM * s) {
                continue;
            }
            let kick = self.fx.as_ref().map_or(0.0, |fx| fx.dash_offset((y / (dash * 2.0)) as usize));
            net_rect(w / 2.0 + (*dx - 1) as f32 * u + kick, y, 2.0 * u, 4.0 * u, white, hole);
        }
    }

    /// Righe della scritta del bonus attivato (`NextFx::label_hole`) e, in PADD 77, delle scritte senza
    /// riquadro (fine partita, demo, pausa, attesa online), dove la mezzeria non si disegna.
    fn net_hole(&self, app: &App) -> Option<(f32, f32)> {
        if let Some(hole) = self.fx.as_ref().and_then(|fx| fx.label_hole(app)) {
            return Some(hole);
        }
        if crate::theme::PADD77 {
            let (s, h) = (app.scale(), app.renderer.world_h);
            // la scritta al centro della demo
            if self.demo {
                return attract::demo_label_hole(&app.attract, &app.renderer);
            }
            // TAP TO / PAUSE sotto il simbolo della pausa nel conto alla rovescia (`draw_pause_hint`)
            if self.pause_hint(app) && self.countdown > 0.0 {
                return Some((PAUSE_ICON_BOTTOM * s, (PAUSE_ICON_BOTTOM + PAUSE_TEXT_H) * s));
            }
            // online, WAITING FOR THE OTHER PLAYER
            if self.online_stalled() {
                return Some((h / 2.0 - 16.0 * s, h / 2.0 + 16.0 * s));
            }
        }
        // e il riquadro (trasparente) della fine partita
        let t = self.game_over.map(|left| (app.attract.game_over_seconds() - left - FLASH_TIME).max(0.0))?;
        let (title, winner) = self.over_texts();
        let opponent = self.challenge.is_some_and(|_| !self.training && self.duel.is_none());
        attract::game_over_hole(&app.attract, &app.assets.titles.perfect, &app.renderer, title, winner, opponent, t)
    }

    /// Rete dell'avversario `kind`, come `net_px` di mister/rtl/pong_render.v, in pixel di uno schermo a
    /// 240 righe: riga per riga, colonne dal centro (quelle della rete di sempre sono -1 e 0).
    /// - ARCADE: quadratini vuoti 6x6 ogni 16 righe;
    /// - TWIST: trattini inclinati di 4 righe ogni 8, che si piegano verso la palla quando passa;
    /// - HAMMER: rete doppia, trattini di 10 righe ogni 16, che vibra dopo un colpo dell'HAMMER;
    /// - TITAN: trattini lunghi 20 righe ogni 32;
    /// - BLASTER: due file di puntini 2x2 sfalsati, ogni 8 righe;
    /// - RUSH: trattini di 8 righe ogni 16 che scorrono verso il basso, con 2 righe gialle scure sopra;
    /// - GUARDIAN: mattoni 4x4 sfalsati, due per riga, ogni 8 righe, e gli angoli del campo azzurri.
    ///
    /// Come la rete di sempre: nel colore del campo (`white`, grigia nel bullet time), solo fra le
    /// righe `net_off` (sopra, a fine partita, è spenta) e `net_end` (sotto, nel conto alla rovescia
    /// del laser, non c'è ancora), senza la zona del simbolo della pausa sul touch; la COMETA ne
    /// sposta i pezzi.
    fn draw_net(&self, app: &App, kind: PaddleKind, white: Color, (net_off, net_end): (f32, f32), pause_hint: bool) {
        let r = &app.renderer;
        let (w, h) = (r.world_w, r.world_h);
        let (s, u) = (app.scale(), h / 240.0);
        let trail = Color::from_rgba(0x5C, 0x4C, 0x0D, 255);
        let dash = (10.0 * s).floor().max(1.0);
        let t = (get_time() * 60.0) as i32;
        // TWIST: palla vicina alla rete (entro 30 righe), suo verso e sua riga
        let pos = self.positions(s);
        let (bx, by) = (pos[2].0, r.screen_y(pos[2].1) / u);
        let bend_on = (bx - w / 2.0).abs() < 30.0 * u;
        let bend_dir = if self.game.ball.vx > 0 { 1 } else { -1 };
        // HAMMER: 14 frame di vibrazione, un pixel a un lato e all'altro ogni due frame
        let since = (self.hammer_net * 60.0) as i32;
        let shake = if since < 14 && since / 2 % 2 == 1 { 1 } else { 0 };
        let shake_dir = since / 4 % 2 == 1;
        let mut spans: Vec<(i32, i32, Color)> = Vec::with_capacity(2);
        let hole = self.net_hole(app);
        for yy in 0..240 {
            spans.clear();
            match kind {
                PaddleKind::Arcade => {
                    let q = yy & 15;
                    if q == 2 || q == 7 {
                        spans.push((-3, 2, white));
                    } else if (3..7).contains(&q) {
                        spans.extend([(-3, -3, white), (2, 2, white)]);
                    }
                }
                PaddleKind::Twist => {
                    if yy & 4 == 0 {
                        let d = (yy as f32 - by).abs();
                        let b = match d {
                            _ if !bend_on => 0,
                            d if d < 10.0 => 4,
                            d if d < 20.0 => 3,
                            d if d < 30.0 => 2,
                            d if d < 40.0 => 1,
                            _ => 0,
                        };
                        let x0 = ((yy >> 1) & 3) - 2 + bend_dir * b;
                        spans.push((x0, x0 + 1, white));
                    }
                }
                PaddleKind::Hammer => {
                    if yy & 15 < 10 {
                        let sh = shake * if ((yy >> 4) & 1 == 1) != shake_dir { 1 } else { -1 };
                        spans.extend([(-4 + sh, -2 + sh, white), (1 + sh, 3 + sh, white)]);
                    }
                }
                PaddleKind::Titan => {
                    if (2..22).contains(&(yy & 31)) {
                        spans.push((-1, 0, white));
                    }
                }
                PaddleKind::Blaster => match (yy >> 1) & 3 {
                    0 => spans.push((-3, -2, white)),
                    2 => spans.push((1, 2, white)),
                    _ => {}
                },
                PaddleKind::Rush => {
                    let q = ((yy & 15) - (t & 15)) & 15;
                    if q < 8 {
                        spans.push((-1, 0, white));
                    } else if q >= 14 {
                        spans.push((-1, 0, trail));
                    }
                }
                PaddleKind::Guardian => {
                    let sx = if yy & 8 != 0 { -3 } else { 0 };
                    if yy & 7 < 4 {
                        spans.extend([(-3 + sx, sx, white), (2 + sx, 5 + sx, white)]);
                    }
                }
            }
            let y = yy as f32 * u;
            if y < net_off || y > net_end || (pause_hint && y < PAUSE_ICON_BOTTOM * s) {
                continue;
            }
            let dx = self.fx.as_ref().map_or(0.0, |fx| fx.dash_offset((y / (dash * 2.0)) as usize));
            for &(a, b, color) in &spans {
                net_rect(w / 2.0 + a as f32 * u + dx, y, (b - a + 1) as f32 * u, u, color, hole);
            }
        }
        // il boss: gli angoli del campo nell'accento del GUARDIAN (azzurro), 14 pixel per lato, spessi 2
        if kind == PaddleKind::Guardian {
            let (l, t2) = (14.0 * u, 2.0 * u);
            let blue = app.assets.portraits.accent(PaddleKind::Guardian);
            for (x, y, fx, fy) in [(0.0, 0.0, 0.0, 0.0), (w, 0.0, 1.0, 0.0), (0.0, h, 0.0, 1.0), (w, h, 1.0, 1.0)] {
                draw_rectangle(x - fx * l, y - fy * t2, l, t2, blue);
                draw_rectangle(x - fx * t2, y - fy * l, t2, l, blue);
            }
        }
    }

    /// Scritte della fine partita: (titolo, chi ha vinto). Solo chi ha vinto: YOU WIN, o l'avversario
    /// che vince un livello della scalata di NEXT contro la CPU (OMEGA compreso, come `over_solo` sul
    /// MiSTer; il GAME OVER viene dopo se il CONTINUE scade, o il finale normale dopo OMEGA); vinta
    /// senza punti dell'avversario, PERFECT al posto di YOU WIN, o di GAME OVER sopra chi ha vinto.
    fn over_texts(&self) -> (Option<&'static str>, Option<&'static str>) {
        let winner = self.winner();
        let lost_level = self.challenge.is_some() && !self.training && self.duel.is_none() && winner == Some("cpu_wins");
        match (winner, self.perfect()) {
            (Some("you_win"), true) => (None, Some("perfect")),
            (Some("you_win"), false) => (None, winner),
            (_, true) => (Some("perfect"), winner),
            _ if lost_level => (None, winner),
            _ => (Some("game_over"), winner),
        }
    }

    /// Grafica e colori del nome dell'avversario quando la CPU vince un livello della scalata di NEXT
    /// (OMEGA compreso; esclusi allenamento, sfida tra due e partite fuori dalla scalata).
    fn over_opponent<'a>(&self, app: &'a App, paint: &crate::render::ArtPaint) -> Option<(&'a crate::render::PixelArt, crate::render::ArtPaint)> {
        let (level, _) = self.challenge.filter(|_| !self.training && self.duel.is_none())?;
        if self.over_texts() != (None, Some("cpu_wins")) {
            return None;
        }
        if level == OMEGA_LEVEL {
            Some((
                &app.assets.titles.omega,
                crate::titles::tint_red(paint, crate::next_ui::omega_color(app)),
            ))
        } else {
            Some((app.assets.titles.name(RUNGS[level].kind), *paint))
        }
    }

    /// Touch: si mostra dove toccare per la pausa (non nella demo, in pausa né a partita finita).
    /// Online: la partita è ferma da abbastanza perché si scriva WAITING FOR THE OTHER PLAYER.
    fn online_stalled(&self) -> bool {
        self.online.as_ref().is_some_and(|o| o.stalled_for > ONLINE_WAIT_SHOWN)
    }

    fn pause_hint(&self, app: &App) -> bool {
        app.touch && !self.demo && !self.paused && self.game_over.is_none() && self.online.is_none()
    }

    /// Simbolo della pausa in cima alla linea centrale, dentro la zona che mette in pausa
    /// (`in_pause_zone`): in partita appena visibile; durante il conto alla rovescia in grigio
    /// chiaro, con sotto TAP TO / PAUSE su due righe brevi, che restano nella zona e tra i punteggi
    /// (nei campi stretti, dove TAP TO non ci sta, solo PAUSE; dove non ci sta neanche quella, con
    /// i punteggi rivolti ai giocatori, solo il simbolo).
    fn draw_pause_hint(&self, app: &App) {
        let r = &app.renderer;
        let (w, s) = (r.world_w, app.scale());
        let gray = App::color(app.cfg.colors.lgray);
        let counting = self.countdown > 0.0;
        let k = if counting { 1.0 } else { PAUSE_ICON_DIM };
        let color = Color::new(gray.r * k, gray.g * k, gray.b * k, 1.0);
        let top = 8.0 * s;
        pause_icon(w / 2.0, top, PAUSE_ICON_BOTTOM * s - top, s, color);
        if counting {
            let font = &app.assets.font_text;
            let size = r.text_1x();
            // dove comincia, dal centro, il punteggio più vicino in cima (vedi `draw`)
            let ox = 60.0 * w / 800.0;
            let inner = if app.cfg.game.scores_upright {
                2.0 * ox - r.text_width("00", &app.assets.font_score, 50.0 * s) / 2.0
            } else {
                ox - 25.0 * s
            };
            // nei campi stretti (4:3) TAP TO non ci sta tra i punteggi: resta solo PAUSE, o nemmeno
            let fits = |line: &str| r.text_width(line, font, size) / 2.0 + 6.0 * s < inner;
            let lines: &[&str] = if fits("TAP TO") {
                &["TAP TO", "PAUSE"]
            } else if fits("PAUSE") {
                &["PAUSE"]
            } else {
                return;
            };
            let half = lines.iter().map(|l| r.text_width(l, font, size)).fold(0.0, f32::max) / 2.0;
            let y = (PAUSE_ICON_BOTTOM + 13.0) * s;
            // fondo nero: la linea tratteggiata passa sotto la scritta; in PADD 77 niente fondo, la
            // mezzeria si interrompe (`net_hole`) e le righe hanno un'ombra nera di un pixel arcade
            if crate::theme::PADD77 {
                let o = r.world_h / 240.0;
                for (i, line) in lines.iter().enumerate() {
                    r.text_centered(line, font, size, w / 2.0 + o, y + i as f32 * 19.0 * s + o, 0.0, BLACK);
                }
            } else {
                let box_h = (lines.len() as f32 * 19.0 + 4.0) * s;
                draw_rectangle(w / 2.0 - half - 3.0 * s, y - 11.0 * s, 2.0 * half + 6.0 * s, box_h, BLACK);
            }
            for (i, line) in lines.iter().enumerate() {
                r.text_centered(line, font, size, w / 2.0, y + i as f32 * 19.0 * s, 0.0, color);
            }
        }
    }

    /// Al menu: se la partita non è finita resta da riprendere con RESUME (il ciclo principale la
    /// mette in `App::suspended`, vedi `suspend`).
    fn leave_for_menu(&mut self, app: &mut App) -> Scene {
        // online la partita non si riprende: si lascia la stanza
        if self.online.is_some() {
            return Scene::Menu(Menu::new(app));
        }
        self.suspend = self.game_over.is_none();
        if !self.suspend {
            app.run = None;
        }
        Scene::Menu(Menu::with_resume(app, self.suspend))
    }

    /// Touch in CHALLENGE: P2 HOLD HERE nella zona dello sfidante (`in_join_zone`), dietro la
    /// racchetta della CPU, in verticale lungo il bordo e girata verso chi sta da quel lato del
    /// tavolo (come il suo punteggio). Come il simbolo della pausa: appena visibile in partita, in
    /// grigio chiaro nel conto alla rovescia e mentre lo sfidante tiene il dito.
    fn draw_join_hint(&self, app: &App) {
        let Some(free) = self.join_side() else { return };
        let r = &app.renderer;
        let (w, h) = (r.world_w, r.world_h);
        let gray = App::color(app.cfg.colors.lgray);
        let k = if self.countdown > 0.0 || self.join.is_some() { 1.0 } else { PAUSE_ICON_DIM };
        let color = Color::new(gray.r * k, gray.g * k, gray.b * k, 1.0);
        let half = self.join_strip() / 2.0;
        let (x, rotation) = if free == Side::Right { (w - half, -FRAC_PI_2) } else { (half, FRAC_PI_2) };
        let text = format!("P{} HOLD HERE", free as usize + 1);
        r.text_centered(&text, &app.assets.font_text, r.text_1x(), x, h / 2.0, rotation, color);
    }

    /// Chi ha vinto, per la scritta sotto GAME OVER: in singolo nessuno; contro la CPU il
    /// giocatore è dal lato `solo`.
    fn winner(&self) -> Option<&'static str> {
        if self.game.players != 2 {
            return None;
        }
        let [left, right] = self.game.score;
        let me = self.game.score[self.solo as usize] >= self.game.score[self.solo.opponent() as usize];
        // online come contro la CPU: YOU WIN per chi vince, e a chi perde il nome dell'altro
        let online = self.online.is_some();
        Some(match (!self.cpus.is_empty() || online, me, left >= right) {
            (true, true, _) => "you_win",
            (true, false, true) if online => "p1_wins",
            (true, false, false) if online => "p2_wins",
            (true, false, _) => "cpu_wins",
            (false, _, true) => "p1_wins",
            (false, _, false) => "p2_wins",
        })
    }

    /// Partita vinta da un giocatore (non dalla CPU) senza punti dell'avversario: PERFECT, scritto e
    /// detto, come il bonus PERFECT dei livelli della CHALLENGE.
    fn perfect(&self) -> bool {
        let [left, right] = self.game.score;
        matches!(self.winner(), Some("you_win" | "p1_wins" | "p2_wins")) && left.min(right) == 0 && left.max(right) > 0
    }

    /// Secondi dall'inizio del conto alla rovescia, mentre c'è: il GUARDIAN costruisce il muro.
    fn wall_build(&self) -> Option<f32> {
        (self.countdown > 0.0).then_some((COUNTDOWN_TIME - self.countdown) as f32)
    }

    /// Spostamento della telecamera del campo per la scossa in corso (unità del campo).
    fn field_shake_offset(&self, u: f32) -> Vec2 {
        if self.field_shake <= 0.0 {
            return Vec2::ZERO;
        }
        let rem = (self.field_shake.ceil() as usize).clamp(1, SHAKE_OFF.len());
        let (dx, dy) = SHAKE_OFF[rem - 1];
        vec2(dx as f32 * u, dy as f32 * u)
    }

    /// Aggiunge una crepa sul vetro, centrata in `(cx, cy)` pixel arcade: forma e ribaltamento in
    /// verticale a caso (`crack_pick`); resta fino a fine partita (la più vecchia va via dopo
    /// `CRACK_MAX`).
    fn add_crack(&mut self, cx: i32, cy: i32, flip: bool) {
        if self.cracks.len() >= CRACK_MAX {
            self.cracks.remove(0);
        }
        self.crack_n = self.crack_n.wrapping_add(1);
        let seed = (self.game.tick as u32) ^ ((cx as u32) << 8) ^ ((cy as u32) << 18) ^ self.crack_n.wrapping_mul(0x9E37_79B9);
        let (shape, vflip) = crack_pick(seed);
        self.cracks.push(GlassCrack { cx, cy, flip, vflip, shape, age: 0.0 });
    }

    /// Per la verifica automatica: fa partire scossa, crepa nel vetro e scintille d'impatto.
    pub fn show_impact_demo(&mut self, app: &App, side: usize, strength: laser::HitStrength, crack: bool, shake: f64) {
        let h = app.renderer.world_h;
        let u = h / 240.0;
        let wa = (app.renderer.world_w / u).floor() as i32;
        let pad = &self.game.paddles[side];
        let face_x = to_f32(if side == 0 { pad.right() } else { pad.left() });
        let iy = h - to_f32(self.game.ball.y);
        let dir = if side == 0 { 1.0 } else { -1.0 };
        let col = if self.fx.is_some() && strength != laser::HitStrength::Normal {
            App::color(app.cfg.colors.accent)
        } else {
            App::color(app.cfg.colors.lgray)
        };
        self.sparks.burst(vec2(face_x, iy), dir, strength, u, col);
        self.field_shake = shake;
        if crack {
            let cx = (face_x / u).round().clamp(6.0, (wa - 7).max(6) as f32) as i32;
            let cy = (iy / u).round().clamp(6.0, 233.0) as i32;
            self.add_crack(cx, cy, side == 1);
        }
    }

    /// Per la verifica automatica: fa partire la ola e i flash delle tribune.
    pub fn trigger_stands_point(&mut self, left: bool, decisive: bool) {
        if let Some(s) = &mut self.stands {
            s.point(left, decisive);
        }
    }

    /// Per la verifica automatica: palla al centro ferma in attesa di battuta con `serve_timer` dato.
    pub fn set_serve_timer(&mut self, ticks: u32) {
        self.game.serve_timer = ticks;
        self.game.ball.x = self.game.params.width / 2;
        self.game.ball.y = self.game.params.height / 2;
        self.previous = self.snapshot();
    }

    /// Per la verifica automatica e il benchmark: niente conto alla rovescia.
    pub fn skip_countdown(&mut self) {
        self.countdown = 0.0;
    }

    /// Per la verifica automatica: il conto alla rovescia già avanti di `seconds`.
    pub fn set_countdown_elapsed(&mut self, seconds: f64) {
        self.countdown = (COUNTDOWN_TIME - seconds).clamp(0.0, COUNTDOWN_TIME);
    }

    /// Per la verifica automatica: imposta i punteggi mostrati.
    pub fn set_scores(&mut self, score: [u16; 2], best: u16) {
        self.game.score = score;
        self.game.best = best;
    }

    /// Per la verifica automatica: riserve piene, un SUPER armato e due capsule in volo.
    pub fn fill_next_demo(&mut self) {
        use paddws_core::{Capsule, SuperAnim};
        let p = self.game.params.clone();
        let Some(n) = &mut self.game.next else { return };
        n.players[0].reserve = [Some(Bonus::Smash), Some(Bonus::Teleport), Some(Bonus::Curve)];
        n.players[0].selected = 1;
        n.players[1].reserve = [Some(Bonus::Slow), Some(Bonus::Ghost), None];
        n.players[1].armed = Some(Bonus::Super);
        n.players[1].super_anim = SuperAnim::Spin;
        n.capsules[0] = Some(Capsule {
            x: p.width / 3,
            y: p.height / 3,
            vx: -p.capsule_speed,
            vy: 0,
            bonus: Bonus::Super,
        });
        n.capsules[1] = Some(Capsule {
            x: p.width * 2 / 3,
            y: p.height * 3 / 5,
            vx: p.capsule_speed,
            vy: 0,
            bonus: Bonus::Ghost,
        });
        self.game.score = [4, 6];
    }

    /// Per la verifica automatica: effetti delle racchette dei personaggi già avanti di `seconds`
    /// (`NextFx::show_paddle_fx`).
    pub fn show_paddle_fx(&mut self, seconds: f32) {
        if let Some(fx) = &mut self.fx {
            for side in 0..2 {
                fx.show_paddle_fx(&self.game, side, seconds);
            }
        }
    }

    /// Per la verifica automatica: segni dei tipi di racchetta in azione (colpo del BLASTER in
    /// volo, muro del GUARDIAN con un settore già usato, TWIST che sale) e una capsula in volo.
    pub fn fill_kinds_demo(&mut self) {
        use paddws_core::{Capsule, Shot};
        let p = self.game.params.clone();
        let Some(n) = &mut self.game.next else { return };
        n.spawn_timer = u32::MAX;
        n.capsules[0] = Some(Capsule {
            x: p.width * 3 / 5,
            y: p.height * 4 / 5,
            vx: -p.capsule_speed,
            vy: 0,
            bonus: Bonus::Curve,
        });
        n.players[0].reserve = [Some(Bonus::Smash), None, None];
        for side in 0..2 {
            let pad = &mut self.game.paddles[side];
            pad.y = if side == 0 { p.height / 3 } else { p.height * 2 / 3 };
            let pl = &mut n.players[side];
            match pl.kind {
                Some(PaddleKind::Blaster) => {
                    let vx = if side == 0 {
                        p.blaster_shot_speed
                    } else {
                        -p.blaster_shot_speed
                    };
                    // due colpi in volo, uno nel caricatore che si ricarica
                    for (i, slot) in pl.shots.iter_mut().take(2).enumerate() {
                        let x = p.width * (4 + i as i32) / 10;
                        *slot = Some(Shot {
                            x: if side == 0 { x } else { p.width - x },
                            y: pad.y,
                            vx,
                        });
                    }
                    pl.ammo = 1;
                    pl.reload = p.blaster_reload_ticks / 2;
                }
                Some(PaddleKind::Twist) => pad.motion = pad.max_speed / 2,
                Some(PaddleKind::Guardian) => pl.barrier &= !(1 << 2),
                _ => {}
            }
        }
        self.game.score = [3, 4];
    }

    /// Per la verifica automatica: palla appena colpita dal giocatore sinistro con STEER.
    pub fn fill_steer_demo(&mut self) {
        let (w, h) = (self.game.params.width, self.game.params.height);
        let Some(n) = &mut self.game.next else { return };
        n.spawn_timer = u32::MAX;
        n.players[0].reserve = [Some(Bonus::Steer), Some(Bonus::Slow), None];
        n.steer = Some(paddws_core::Side::Left);
        self.game.serve_timer = 0;
        let b = &mut self.game.ball;
        b.x = w / 4;
        b.y = h / 3;
        b.vx = self.game.params.serve_unit * 4;
        b.vy = b.vx * 3 / 2;
        self.game.score = [5, 5];
    }

    /// Per la verifica automatica: mosse speciali accese, barra di P1 con una mossa pronta, tiro di
    /// STRAIGHT SHOT di P1 in volo con la sua scritta, STRAIGHT SHOT armato per P2.
    pub fn fill_super_demo(&mut self) {
        let p = self.game.params.clone();
        self.game.set_super_moves(true);
        let Some(n) = &mut self.game.next else { return };
        n.spawn_timer = u32::MAX;
        n.players[0].reserve = [Some(Bonus::Smash), Some(Bonus::Curve), None];
        n.players[1].reserve = [Some(Bonus::Slow), None, None];
        n.players[0].meter = p.super_cost + p.super_cost / 4;
        n.players[1].meter = p.super_cost + p.super_cost / 4;
        n.players[1].straight = 1;
        n.special_flight = Some(Special::Straight);
        n.special_level = 2;
        self.game.serve_timer = 0;
        let b = &mut self.game.ball;
        b.x = p.width / 6;
        b.y = p.height * 2 / 5;
        b.vx = p.serve_unit * 2;
        b.vy = 0;
        b.boost = paddws_core::fixed::ONE * 2;
        self.game.paddles[0].y = b.y;
        self.game.score = [6, 5];
        if let Some(fx) = &mut self.fx {
            fx.show_special(0, Special::Straight, 2);
            // il giro delle schermate scatta dopo 30 frame (0,5 s): lì il colpo è a 0,1 s
            fx.show_kick(0, Special::Straight, 2, 0.1 - 0.5);
        }
    }

    /// Per la verifica automatica: bullet time di P1 scattato (la palla veloce arriva lontano dalla
    /// sua racchetta), capsule in volo rallentate, BULLET in arrivo verso P2 e scritta del bonus;
    /// con `armed` il BULLET è solo armato e la palla va verso P2.
    pub fn fill_bullet_demo(&mut self, armed: bool) {
        use paddws_core::Capsule;
        let p = self.game.params.clone();
        let Some(n) = &mut self.game.next else { return };
        n.spawn_timer = u32::MAX;
        n.players[0].reserve = [Some(Bonus::Smash), None, None];
        n.players[1].reserve = [Some(Bonus::Ghost), Some(Bonus::Curve), None];
        n.bullet = Some(Side::Left);
        // scattato da poco: la rampa d'entrata finisce nei frame che la verifica lascia passare
        n.bullet_on = !armed;
        n.bullet_timer = if armed { 0 } else { p.bullet_ramp_ticks };
        n.capsules[0] = Some(Capsule {
            x: p.width * 3 / 5,
            y: p.height / 4,
            vx: p.capsule_speed,
            vy: p.capsule_drift,
            bonus: Bonus::Bullet,
        });
        n.capsules[1] = Some(Capsule {
            x: p.width * 2 / 5,
            y: p.height * 3 / 5,
            vx: -p.capsule_speed,
            vy: 0,
            bonus: Bonus::Smash,
        });
        self.game.serve_timer = 0;
        let b = &mut self.game.ball;
        b.x = p.width / 2;
        b.y = p.height * 2 / 3;
        b.vx = -p.max_ball_speed_next;
        b.vy = -p.max_ball_speed_next / 3;
        if armed {
            // la palla si allontana da P1, lenta: non torna nella sua metà prima della schermata
            b.x = p.width / 3;
            b.vx = p.serve_unit * 2;
            b.vy = p.serve_unit / 2;
        }
        self.game.paddles[0].y = p.height / 4;
        self.game.paddles[1].y = p.height * 3 / 5;
        self.game.score = [7, 8];
        if let Some(fx) = &mut self.fx {
            fx.show_label("P1 BULLET!");
        }
    }

    /// Per la verifica automatica: OMEGA nella forma `form` (0 ARCADE ... 6 GUARDIAN), come dopo
    /// `form` punti del giocatore, con il lampo della trasformazione acceso da `flash` secondi (se
    /// c'è) e la palla in volo.
    pub fn fill_omega_demo(&mut self, form: usize, flash: Option<f64>) {
        let Some(side) = self.game.morph() else { return };
        let me = side.opponent();
        let rung = RUNGS[form.min(LEVELS - 1)];
        let mut loadouts = [rung.loadout; 2];
        let mut kinds = [Some(rung.kind); 2];
        if let Some(n) = &self.game.next {
            loadouts[me as usize] = n.players[me as usize].loadout;
            kinds[me as usize] = n.players[me as usize].kind;
        }
        // la partita rifatta con OMEGA già in quella forma (il core la cambia solo ai punti)
        self.game = Match::new_next_paddles(self.game.params.clone(), loadouts, kinds, 7);
        self.game.set_super_moves(true);
        self.game.set_morph(side);
        let p = self.game.params.clone();
        if let Some(n) = &mut self.game.next {
            n.spawn_timer = u32::MAX;
        }
        self.game.serve_timer = 0;
        let b = &mut self.game.ball;
        b.x = p.width * 2 / 5;
        b.y = p.height * 2 / 3;
        b.vx = p.serve_unit * 2;
        b.vy = p.serve_unit;
        self.game.score[me as usize] = form as u16;
        self.game.score[side as usize] = 2;
        self.pad_draw_x = [to_f32(self.game.paddles[0].x), to_f32(self.game.paddles[1].x)];
        self.previous = self.snapshot();
        if let (Some(fx), Some(t)) = (&mut self.fx, flash) {
            fx.show_morph(side as usize, t);
            fx.show_morph_name(rung.kind, side as usize, t);
        }
        if let Some((_, score)) = &mut self.challenge {
            score.total = 486_210;
        }
    }

    /// Per la verifica automatica: CHALLENGE con punti arcade e uno scambio lungo in corso.
    pub fn fill_challenge_demo(&mut self) {
        if let Some((_, score)) = &mut self.challenge {
            score.total = 12_340;
            score.rally = 9;
        }
        self.game.score = [4, 2]; // sotto i punti del livello: la partita non finisce
    }

    /// Per la verifica automatica: mostra la schermata di fine partita.
    pub fn show_game_over(&mut self) {
        self.game_over = Some(1.0);
    }

    /// Per la verifica automatica: fine partita a `seconds` dall'inizio (dopo il lampo del punto).
    pub fn show_game_over_at(&mut self, app: &App, seconds: f64) {
        self.game_over = Some(app.attract.game_over_seconds() - FLASH_TIME - seconds);
    }

    /// Per la verifica automatica: P1 ha armato una MAX STRAIGHT SHOT (barra che lampeggia, nessuna
    /// scritta) e la palla gli arriva contro, a metà strada; la scritta del bonus di P2 si sta
    /// accendendo.
    pub fn fill_super_armed(&mut self) {
        let p = self.game.params.clone();
        self.game.set_super_moves(true);
        let Some(n) = &mut self.game.next else { return };
        n.spawn_timer = u32::MAX;
        n.players[0].meter = p.super_meter_max;
        n.players[0].straight = 2;
        n.players[1].meter = p.super_cost / 2;
        self.game.serve_timer = 0;
        let b = &mut self.game.ball;
        b.x = p.width * 3 / 5;
        b.y = p.height / 2;
        b.vx = -p.serve_unit * 2;
        b.vy = 0;
        self.game.score = [3, 4];
        if let Some(fx) = &mut self.fx {
            fx.show_label_at("P2 SMASH!", 0.12 - 0.5);
        }
    }
}

// ------------------------------------------------------------------------ demo

/// Difficoltà della demo (NORMAL), come DEMO_DIFFICULTY del core MiSTer.
const DEMO_DIFFICULTY: u8 = 1;

/// Modalità della demo: quella scelta nel menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DemoMode {
    Classic,
    Evo,
    Next,
    Challenge,
}

impl DemoMode {
    /// In NEXT la demo della scalata (a destra l'avversario di un livello); quella di NEXT con
    /// racchette e bonus a caso resta per il giro delle schermate.
    fn of_app(app: &App) -> Self {
        if app.next {
            DemoMode::Challenge
        } else if app.evo {
            DemoMode::Evo
        } else {
            DemoMode::Classic
        }
    }

    /// Bitmap del nome (assets/attract).
    fn label(self) -> &'static str {
        match self {
            DemoMode::Classic => "mode_classic",
            DemoMode::Evo => "mode_evo",
            // la scalata è il GAME TYPE NEXT: niente più CHALLENGE nel menu
            DemoMode::Next | DemoMode::Challenge => "mode_next",
        }
    }
}

/// Tre bonus diversi a caso, come la CPU nella scelta.
fn random_loadout(rng: &mut Rng) -> [Bonus; 3] {
    let mut chosen = Vec::with_capacity(3);
    while chosen.len() < 3 {
        let b = Bonus::PICKABLE[rng.below(Bonus::PICKABLE.len() as u32) as usize];
        if !chosen.contains(&b) {
            chosen.push(b);
        }
    }
    [chosen[0], chosen[1], chosen[2]]
}

fn random_kind(rng: &mut Rng) -> Option<PaddleKind> {
    Some(PaddleKind::ALL[rng.below(PaddleKind::COUNT as u32) as usize])
}

/// Demo dell'attract dopo la classifica: una partita CPU contro CPU per il tempo della demo, con le
/// scritte del core MiSTer; gettone e Start come nell'attract, alla fine si torna alle strisce.
pub struct Demo {
    play: Box<Play>,
    mode: DemoMode,
    frame: u32,
    acc: f64,
}

impl Demo {
    /// Demo della modalità scelta nel menu.
    pub fn new(app: &mut App) -> Self {
        let mode = DemoMode::of_app(app);
        Self::of(app, mode)
    }

    /// Demo di una modalità precisa (anche per la verifica automatica).
    pub fn of(app: &mut App, mode: DemoMode) -> Self {
        Self {
            play: Box::new(Play::demo(app, mode)),
            mode,
            frame: 0,
            acc: 0.0,
        }
    }

    pub fn update(&mut self, app: &mut App, dt: f64) -> Option<Scene> {
        if input::pressed(KeyCode::Escape) {
            app.quit = true;
            return None;
        }
        if let Some(scene) = coin_and_start(app) {
            return Some(scene);
        }
        self.play.update(app, dt);
        self.acc += dt.min(MAX_FRAME_TIME);
        while self.acc >= 1.0 / 60.0 {
            self.acc -= 1.0 / 60.0;
            self.frame += 1;
        }
        (self.frame >= app.attract.demo_frames()).then(|| Scene::Attract(Attract::new(&app.attract, false)))
    }

    pub fn draw(&self, app: &App) {
        self.play.draw(app);
        let next = self.mode >= DemoMode::Next;
        attract::draw_demo_overlay(&app.attract, &app.renderer, app.hud(), self.mode.label(), self.frame, next);
    }
}
