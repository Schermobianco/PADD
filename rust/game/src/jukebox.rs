//! JUKEBOX (voce del menu, sbloccata battendo OMEGA o con le iniziali BAS): i temi del gioco, ognuno
//! nella stanza del suo avversario (sfondo animato, ritratto, nome) con le tre voci del SID come
//! tracce di oscilloscopio, come i visualizzatori delle musiche chiptune (`Jukebox::draw`).
//!
//! Brani: i sette temi degli avversari nell'ordine della scala, il finale e OMEGA, che passa da
//! una sezione alla successiva ogni due giri (da OMEGA0 a OMEGA6, poi da capo). Su e giù scelgono
//! il brano e lo fanno partire, il fuoco (Invio, Spazio, A, il click) lo ferma o lo fa ripartire,
//! Esc (B, la pressione lunga dell'encoder) torna al menu. Il volume è quello della musica.

use macroquad::prelude::*;
use paddws_core::challenge::{LEVELS, RUNGS};

use crate::backdrop::{Backdrop, Theme};
use crate::challenge_ui::{T1, scale};
use crate::encoder::Action;
use crate::gamepad::Control;
use crate::input::{self, PadKeys};
use crate::next_ui::unit;
use crate::paddle_ui::{PORTRAIT_H, PORTRAIT_W, at};
use crate::render::ArtPart;
use crate::scenes::{App, Menu, Scene, Song};
use crate::scope;
use crate::touch;

/// Brani: i temi della scala, il finale, OMEGA.
pub const TRACKS: usize = LEVELS + 2;
/// Giri di ogni sezione di OMEGA prima della successiva.
const OMEGA_LOOPS: u32 = 2;
/// Passi del player al secondo (a tempo normale).
const STEPS_PER_SECOND: f64 = 50.0;

/// Nome del brano `i`.
pub fn track_name(i: usize) -> &'static str {
    match i {
        i if i < LEVELS => RUNGS[i].kind.name(),
        i if i == LEVELS => "ENDING",
        _ => "OMEGA",
    }
}

/// Passi del player di un giro della traccia della voce `voice` della canzone `song` (da 1): la
/// somma delle durate delle note e delle pause fino al comando che la fa ricominciare (formato in
/// tools/gen_sid_music.py). 0 se la traccia finisce senza ricominciare.
fn loop_steps(rom: &paddws_sid::Rom, song: u8, voice: usize) -> u32 {
    let Some(start) = rom.songs.get(song as usize - 1).map(|s| s[voice]) else { return 0 };
    let mut ptr = start;
    let mut steps = 0u32;
    for _ in 0..4096 {
        let cmd = rom.byte(ptr);
        ptr = ptr.wrapping_add(match cmd {
            // nota o pausa e la durata
            0x00..=0x6F => {
                steps += rom.byte(ptr.wrapping_add(1)) as u32;
                2
            }
            // strumento, arpeggio
            0x70..=0x7F | 0x90..=0x9F => 1,
            // scivolata, taglio
            0x80 | 0xA0..=0xAF => 2,
            // scivolata del taglio, wobble
            0xB0 | 0xC0..=0xCF => 3,
            0xFE => return steps,
            _ => return 0,
        });
    }
    0
}

/// Secondi di ogni sezione di OMEGA nel JUKEBOX: `OMEGA_LOOPS` giri della traccia del basso.
fn omega_sections() -> [f64; LEVELS] {
    let rom = paddws_sid::Rom::builtin();
    std::array::from_fn(|k| {
        let song = rom.song_number(&format!("omega{k}")).unwrap_or(0);
        let steps = if song == 0 { 0 } else { loop_steps(&rom, song, 1) };
        // senza la canzone (una ROM vecchia) si passa alla sezione dopo ogni 15 secondi
        if steps == 0 { 15.0 } else { (OMEGA_LOOPS * steps) as f64 / STEPS_PER_SECOND }
    })
}

/// La canzone del brano `track` con `played` secondi di ascolto (per OMEGA, la sezione).
fn song_of(track: usize, played: f64, sections: &[f64; LEVELS]) -> Song {
    match track {
        t if t < LEVELS => Song::Theme(RUNGS[t].kind),
        t if t == LEVELS => Song::Ending,
        _ => {
            let total: f64 = sections.iter().sum();
            let mut t = played % total.max(1.0);
            for (k, len) in sections.iter().enumerate() {
                if t < *len {
                    return Song::Omega(k as u8);
                }
                t -= len;
            }
            Song::Omega(0)
        }
    }
}

pub struct Jukebox {
    track: usize,
    playing: bool,
    /// secondi di ascolto del brano (da quando è partito)
    played: f64,
    sections: [f64; LEVELS],
    knobs_ready: bool,
    /// lo sfondo animato dell'avversario del brano (niente per il finale), e la forma di OMEGA
    /// già vista (quando cambia lo sfondo si guasta, come in partita)
    backdrop: Option<Backdrop>,
    omega_seen: Option<u8>,
}

/// Di chi è il brano, per la grafica: un avversario, OMEGA nella sua sezione, o il finale.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Kind(paddws_core::PaddleKind),
    Omega(u8),
    Ending,
}

impl Jukebox {
    pub fn new() -> Self {
        Self {
            track: 0,
            playing: true,
            played: 0.0,
            sections: omega_sections(),
            knobs_ready: false,
            backdrop: None,
            omega_seen: None,
        }
    }

    /// Per la verifica automatica: il brano `track` dopo `played` secondi.
    pub fn show(&mut self, track: usize, played: f64) {
        self.track = track.min(TRACKS - 1);
        self.played = played;
    }

    /// Gamepad: su e giù scelgono, A e Start fermano o fanno ripartire, B torna al menu.
    pub fn pad_keys(&self) -> PadKeys {
        input::pad_keys(|_, c| match c {
            Control::Up => Some(KeyCode::Up),
            Control::Down => Some(KeyCode::Down),
            Control::A | Control::Start => Some(KeyCode::Enter),
            Control::B => Some(KeyCode::Escape),
            _ => None,
        })
    }

    /// Canzone che suona (None se fermo).
    pub fn song(&self) -> Option<Song> {
        self.playing.then(|| song_of(self.track, self.played, &self.sections))
    }

    /// Di chi è il brano scelto (anche fermo).
    fn look(&self) -> Look {
        match song_of(self.track, self.played, &self.sections) {
            Song::Theme(kind) => Look::Kind(kind),
            Song::Omega(form) => Look::Omega(form),
            _ => Look::Ending,
        }
    }

    /// Colore del brano (tracce e scritte): quello dell'avversario, il viola di OMEGA in tutte le
    /// sezioni, il giallo di accento per il finale.
    fn accent(&self, app: &App) -> [u8; 3] {
        match self.look() {
            Look::Kind(kind) => app.assets.portraits.accent_rgb(kind),
            Look::Omega(_) => app.assets.portraits.omega_accent(),
            Look::Ending => app.cfg.colors.accent,
        }
    }

    /// Colore dello sfondo: come `accent`, ma per OMEGA quello della forma della sezione, come lo
    /// sfondo di OMEGA in partita.
    fn backdrop_accent(&self, app: &App) -> [u8; 3] {
        match self.look() {
            Look::Omega(form) => app.assets.portraits.accent_rgb(RUNGS[form as usize].kind),
            _ => self.accent(app),
        }
    }

    fn choose(&mut self, track: usize) {
        (self.track, self.played, self.playing) = (track % TRACKS, 0.0, true);
    }

    pub fn update(&mut self, app: &mut App, dt: f64) -> Option<Scene> {
        if input::pressed(KeyCode::Escape) {
            return Some(Scene::Menu(Menu::new(app)));
        }
        if self.playing {
            self.played += dt;
        }
        // lo sfondo del brano: nuovo quando cambia l'avversario, guasto quando OMEGA cambia forma
        let look = self.look();
        let theme = match look {
            Look::Kind(kind) => Some(Theme::Kind(kind)),
            Look::Omega(_) => Some(Theme::Omega),
            // PADD 77: il finale sui tetti della città (il pilota è libero), nel giallo di accento
            Look::Ending if cfg!(feature = "padd77") => Some(Theme::Kind(paddws_core::PaddleKind::Twist)),
            Look::Ending => None,
        };
        if self.backdrop.as_ref().map(Backdrop::theme) != theme {
            self.backdrop = theme.map(|t| Backdrop::new(t, 0x000D_15C0));
        }
        let form = match look {
            Look::Omega(f) => Some(f),
            _ => None,
        };
        if form.is_some()
            && self.omega_seen.is_some()
            && form != self.omega_seen
            && let Some(b) = &mut self.backdrop
        {
            b.morph();
        }
        self.omega_seen = form;
        let accent = self.backdrop_accent(app);
        let wide = app.renderer.world_w / unit(app);
        if let Some(b) = &mut self.backdrop {
            b.update(dt as f32, wide, accent);
        }
        // encoder: la manopola sceglie il brano, il click ferma, la pressione lunga esce
        if let Some(enc) = &mut app.encoders
            && !std::mem::replace(&mut self.knobs_ready, true)
        {
            enc.configure(0, TRACKS as i32 - 1, 1, self.track as i32);
        }
        let mut toggle = false;
        for e in app.knob_events.clone() {
            match e.action {
                Action::Rotate(v) if v.max(0) as usize != self.track => self.choose((v.max(0) as usize).min(TRACKS - 1)),
                Action::Click => toggle = true,
                Action::LongClick => return Some(Scene::Menu(Menu::new(app))),
                _ => {}
            }
        }
        let mut step = 0i32;
        if input::pressed(KeyCode::Up) || input::pressed(KeyCode::W) {
            step = -1;
        }
        if input::pressed(KeyCode::Down) || input::pressed(KeyCode::S) {
            step = 1;
        }
        // touch: in alto il brano dopo, in basso ferma o fa ripartire, MENU in fondo esce
        let h = app.renderer.world_h;
        for p in touch::taps() {
            if p.y > h - 50.0 * scale(app) {
                return Some(Scene::Menu(Menu::new(app)));
            } else if p.y < h / 2.0 {
                step = 1;
            } else {
                toggle = true;
            }
        }
        if step != 0 {
            self.choose((self.track as i32 + step).rem_euclid(TRACKS as i32) as usize);
            self.knobs_ready = false;
        }
        toggle |= input::any_pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space]);
        if toggle {
            self.playing = !self.playing;
            self.played = 0.0;
        }
        None
    }

    /// La stanza del brano: lo sfondo animato del suo avversario, il ritratto a sinistra, il nome
    /// a destra con la posizione, sotto le tre voci del SID come tracce di oscilloscopio una sotto
    /// l'altra nel colore del personaggio (per OMEGA della forma della sezione; per il finale la
    /// sfilata dei sette). Coordinate del campo 320x240 (`at`), al centro anche sullo schermo largo.
    pub fn draw(&self, app: &App) {
        let r = &app.renderer;
        let (sc, u) = (scale(app), unit(app));
        let colors = &app.cfg.colors;
        let (white, gray, yellow) = (App::color(colors.white), App::color(colors.lgray), App::color(colors.accent));
        r.fill(BLACK);
        let look = self.look();
        let rgb = self.accent(app);
        let accent = Color::from_rgba(rgb[0], rgb[1], rgb[2], 255);
        if let Some(b) = &self.backdrop {
            b.draw(r, r.world_w, r.world_h, self.backdrop_accent(app), 0.8);
        }
        let font = &app.assets.font_text;
        let text = |s: &str, x: f32, y: f32, color: Color| {
            let p = at(app, x, y);
            r.text_centered(s, font, T1 * sc, p.x, p.y, 0.0, color);
        };
        crate::arcade_ui::title_stripes(app, "JUKEBOX", 12);
        // il personaggio: ritratto a sinistra, nome a destra (il finale: i sette in fila)
        let paint = crate::titles::paint(colors);
        let portrait = |texture: &Texture2D, x: f32, y: f32, w: f32, h: f32| {
            let corner = at(app, x, y);
            let params = DrawTextureParams {
                dest_size: Some(vec2(w, h) * u),
                ..Default::default()
            };
            draw_texture_ex(texture, corner.x, corner.y, WHITE, params);
        };
        let name_c = at(app, 214.0, 52.0);
        match look {
            Look::Kind(kind) => {
                portrait(app.assets.portraits.big(kind), 14.0, 32.0, PORTRAIT_W, PORTRAIT_H);
                r.art_centered(app.assets.titles.name(kind), 1.0, name_c.x, name_c.y, 0.0, ArtPart::Whole, &paint);
            }
            Look::Omega(form) => {
                portrait(&app.assets.portraits.omega_big, 14.0, 32.0, PORTRAIT_W, PORTRAIT_H);
                // il logo con il sigillo e le righe nel viola di OMEGA invece che rossi
                let omega_paint = crate::titles::tint_red(&paint, crate::next_ui::omega_color(app));
                r.art_centered(&app.assets.titles.omega, 1.0, name_c.x, name_c.y, 0.0, ArtPart::Whole, &omega_paint);
                text(&format!("SECTION {}  {}", form + 1, RUNGS[form as usize].kind.name()), 214.0, 98.0, accent);
            }
            Look::Ending => {
                for (i, rung) in RUNGS.iter().enumerate() {
                    let (w, h) = (PORTRAIT_W * 0.4, PORTRAIT_H * 0.4);
                    let y = 40.0 + (i % 2) as f32 * 30.0;
                    portrait(app.assets.portraits.big(rung.kind), 6.0 + i as f32 * 15.0, y, w, h);
                }
                text(track_name(self.track), 214.0, 52.0, yellow);
            }
        }
        // (la grafica di OMEGA, con il sigillo, è più alta dei nomi)
        let nav_y = if matches!(look, Look::Omega(_)) { 84.0 } else { 76.0 };
        text(&format!("<  {}/{TRACKS}  >", self.track + 1), 214.0, nav_y, white);
        // le tre voci, una sotto l'altra, senza riquadri: la riga di base tenue e la traccia piena
        let gain = crate::music::VOLUME * crate::config::volume_gain(app.cfg.game.music_volume);
        let (x0, x1) = (116.0, 308.0);
        let points = (x1 - x0) as usize;
        let base = Color::new(accent.r, accent.g, accent.b, 0.3);
        // PADD 77: le tracce su un pannello scuro con il bordo ciano, la riga di base nel ciano
        // profondo e un alone intorno alla traccia
        let p77 = cfg!(feature = "padd77");
        let base = if p77 { Color::from_rgba(8, 60, 84, 255) } else { base };
        if p77 {
            let (a, b) = (at(app, x0 - 14.0, 104.0), at(app, x1 + 4.0, 188.0));
            draw_rectangle(a.x - u, a.y - u, b.x - a.x + 2.0 * u, b.y - a.y + 2.0 * u, Color::from_rgba(24, 240, 255, 255));
            draw_rectangle(a.x, a.y, b.x - a.x, b.y - a.y, Color::from_rgba(4, 5, 14, 255));
            draw_rectangle(a.x, a.y, b.x - a.x, u, Color::from_rgba(13, 140, 168, 255));
        }
        for v in 0..3 {
            let mid = 120.0 + v as f32 * 28.0;
            let a = at(app, x0, mid);
            draw_rectangle(a.x, a.y, (x1 - x0) * u, u, base);
            text(&format!("{}", v + 1), 108.0, mid + 1.0, gray);
            let trace = match scope::read(&app.sid_music, v).filter(|_| self.playing) {
                Some((x, rate)) => scope::trace(&x, rate, scope::SCOPE_FULL * gain, points),
                None => vec![0.0; points],
            };
            let half = 12.0 * u;
            for (k, pair) in trace.windows(2).enumerate() {
                let xa = a.x + k as f32 * (x1 - x0) * u / (points - 1) as f32;
                let xb = a.x + (k + 1) as f32 * (x1 - x0) * u / (points - 1) as f32;
                if p77 {
                    let glow = Color::new(accent.r, accent.g, accent.b, 0.3);
                    draw_line(xa, a.y - pair[0] * half, xb, a.y - pair[1] * half, 3.0 * u, glow);
                }
                draw_line(xa, a.y - pair[0] * half, xb, a.y - pair[1] * half, u, accent);
            }
        }
        let state = if !self.playing {
            "STOPPED"
        } else if app.cfg.game.music_volume == 0 {
            "MUSIC VOLUME 0%"
        } else {
            "PLAYING"
        };
        text(state, 160.0, 206.0, if self.playing { white } else { gray });
        if app.touch {
            text("TAP TOP: NEXT   BOTTOM: STOP", 160.0, 224.0, gray);
            text("MENU", 160.0, 236.0, white);
        } else {
            text("UP DOWN TO CHOOSE, FIRE TO STOP", 160.0, 224.0, gray);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tracks_are_the_themes_the_ending_and_omega() {
        let names: Vec<&str> = (0..TRACKS).map(track_name).collect();
        assert_eq!(names, ["ARCADE", "TWIST", "HAMMER", "TITAN", "BLASTER", "RUSH", "GUARDIAN", "ENDING", "OMEGA"]);
        let s = omega_sections();
        assert_eq!(song_of(2, 99.0, &s), Song::Theme(paddws_core::PaddleKind::Hammer));
        assert_eq!(song_of(LEVELS, 0.0, &s), Song::Ending);
    }

    /// OMEGA: ogni sezione dura due giri del basso (4 battute di 8 ottavi, `OMEGA_EIGHTH` di
    /// tools/gen_sid_music.py), la batteria fa giri della stessa lunghezza; poi da capo.
    #[test]
    fn omega_moves_to_the_next_section_every_two_loops() {
        let rom = paddws_sid::Rom::builtin();
        let eighths = [11, 11, 10, 10, 9, 9, 8];
        for (k, e) in eighths.iter().enumerate() {
            let song = rom.song_number(&format!("omega{k}")).unwrap();
            assert_eq!(loop_steps(&rom, song, 1), 32 * e, "omega{k}");
            assert_eq!(loop_steps(&rom, song, 0), 32 * e, "omega{k} batteria");
        }
        let s = omega_sections();
        assert_eq!(s[0], 2.0 * 32.0 * 11.0 / 50.0);
        let omega = LEVELS + 1;
        assert_eq!(song_of(omega, 0.0, &s), Song::Omega(0));
        assert_eq!(song_of(omega, s[0] - 0.01, &s), Song::Omega(0));
        assert_eq!(song_of(omega, s[0] + 0.01, &s), Song::Omega(1));
        let total: f64 = s.iter().sum();
        assert_eq!(song_of(omega, total - 0.01, &s), Song::Omega(6));
        assert_eq!(song_of(omega, total + 0.01, &s), Song::Omega(0));
    }
}
