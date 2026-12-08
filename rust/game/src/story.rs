//! La storia di PADD (`assets/story/story.json`, docs/it/storia.md), uguale su PC, web e MiSTer
//! (tools/gen_mister_ui.py legge lo stesso file): l'introduzione nell'attract (`Intro`), la scheda
//! dell'avversario prima dello schermo VS (`draw_card`), il finale del personaggio del giocatore
//! (`draw_ending`, una parte di `ending_ui`) e le righe dell'allarme e della fine di OMEGA.
//!
//! Le illustrazioni sono a 320x240 e 16 colori, ferme: entrano dal nero e ci tornano a fine scena con la
//! tavolozza (`fade`), con conti interi uguali a quelli del firmware del MiSTer. I gruppi di colori
//! animati (`animate`) restano possibili, ma nessuna illustrazione li usa: fatti a mano su immagini
//! non disegnate per questo sembravano rumore. Le scritte escono una
//! lettera ogni `char_frames` frame e restano ferme mentre crescono (`Renderer::text_typed`). Ogni
//! scena dura un numero fisso di frame (`page_frames`, `card_frames`, `ending_frames`), che pong_top.v
//! conta allo stesso modo.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

use macroquad::prelude::*;
use paddws_core::PaddleKind;
use serde::Deserialize;

use crate::backdrop::{Backdrop, Theme};
use crate::challenge_ui::{self, T1};
use crate::input;
use crate::next_ui::unit;
use crate::paddle_ui;
use crate::scenes::{App, Scene};
use crate::titles;

pub const ART_W: usize = 320;
pub const ART_H: usize = 240;

// ------------------------------------------------------------------ dati

/// Colore di una riga: bianco, giallo del gioco, colore del personaggio della scena, viola di OMEGA.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Ink {
    White,
    Yellow,
    Accent,
    Omega,
}

pub type Line = (Ink, String);

#[derive(Deserialize)]
pub struct Page {
    /// illustrazione ("" = schermo nero, le righe al centro)
    pub image: String,
    pub lines: Vec<Line>,
}

#[derive(Deserialize)]
pub struct Card {
    pub job: String,
    pub home: String,
    pub quote: Vec<String>,
}

#[derive(Deserialize)]
pub struct OmegaEnding {
    pub plug: Vec<Line>,
    pub rack: Vec<Line>,
}

/// Animazione di un gruppo di colori dell'illustrazione.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Anim {
    None,
    /// i colori del gruppo girano di un posto ogni 8 frame
    Cycle,
    /// la luce sale e scende (88 frame)
    Pulse,
    /// un riflesso bianco passa da un colore all'altro (un passo ogni 6 frame)
    Shine,
}

#[derive(Deserialize)]
pub struct Group {
    pub range: [usize; 2],
    pub anim: Anim,
}

#[derive(Deserialize)]
pub struct Spec {
    pub char_frames: i32,
    /// frame in cui comincia a scriversi la prima riga (nella scheda `card_type_at`)
    pub type_at: i32,
    pub card_type_at: i32,
    pub page_frames: i32,
    pub card_frames: i32,
    pub ending_frames: i32,
    /// fine di OMEGA e allarme prima di OMEGA (le costanti di ending_ui.rs e challenge_ui.rs)
    #[cfg_attr(not(test), allow(dead_code))]
    pub unplug_frames: i32,
    #[cfg_attr(not(test), allow(dead_code))]
    pub rack_at: i32,
    #[cfg_attr(not(test), allow(dead_code))]
    pub warning_frames: i32,
    /// frame dell'entrata dal nero e dell'uscita verso il nero delle illustrazioni
    pub fade_in: i32,
    pub fade_out: i32,
    pub intro: Vec<Page>,
    pub cards: HashMap<String, Card>,
    pub mirror: Vec<String>,
    pub warning: Vec<Line>,
    pub endings: HashMap<String, Vec<Line>>,
    pub omega_ending: OmegaEnding,
    pub images: HashMap<String, HashMap<String, Group>>,
}

/// Chiave del personaggio nel file della storia.
fn key(kind: Option<PaddleKind>) -> String {
    kind.map_or("omega".into(), |k| k.name().to_lowercase())
}

// ------------------------------------------------------------------ illustrazioni

/// Un'illustrazione a tavolozza: 320x240 indici, i 16 colori e i gruppi da animare.
pub struct Art {
    pub idx: Vec<u8>,
    pub pal: Vec<[u8; 3]>,
    groups: Vec<(Range<usize>, Anim)>,
}

impl Art {
    pub fn new(bytes: &[u8]) -> Self {
        let (w, h, idx) = crate::render::decode_indexed(bytes);
        assert_eq!((w, h), (ART_W, ART_H), "illustrazione a 320x240");
        Self {
            idx,
            pal: crate::render::decode_palette(bytes),
            groups: Vec::new(),
        }
    }

    fn with_groups(mut self, groups: Option<&HashMap<String, Group>>) -> Self {
        let mut g: Vec<_> = groups.into_iter().flatten().map(|(_, g)| (g.range[0]..g.range[1], g.anim)).collect();
        g.sort_by_key(|(r, _)| r.start);
        self.groups = g;
        self
    }

    /// La tavolozza al frame `f`.
    pub fn palette(&self, f: i32) -> Vec<[u8; 3]> {
        animate(&self.pal, &self.groups, f)
    }
}

const WHITE8: [u8; 3] = [255, 255, 255];

/// `a` verso `b` di `k`/256, con i conti del firmware.
pub fn mix256(a: [u8; 3], b: [u8; 3], k: i32) -> [u8; 3] {
    [0, 1, 2].map(|i| ((i32::from(a[i]) * (256 - k) + i32::from(b[i]) * k) >> 8) as u8)
}

/// Luce di un'illustrazione (256 piena) a `f` frame dall'inizio di una scena di `len` frame: entra
/// dal nero in `fade_in` frame (se `enter`) ed esce in `fade_out` (se `leave`), come il firmware.
pub fn fade(spec: &Spec, f: i32, len: i32, enter: bool, leave: bool) -> i32 {
    let mut k = 256;
    if enter {
        k = k.min(f.max(0) * 256 / spec.fade_in);
    }
    if leave {
        k = k.min((len - f).max(0) * 256 / spec.fade_out);
    }
    k
}

/// La tavolozza `base` animata al frame `f` (vedi `Anim`), con interi come `story.rs` del firmware.
pub fn animate(base: &[[u8; 3]], groups: &[(Range<usize>, Anim)], f: i32) -> Vec<[u8; 3]> {
    let mut pal = base.to_vec();
    for (r, anim) in groups {
        let n = r.len() as i32;
        for (j, i) in r.clone().enumerate() {
            let j = j as i32;
            pal[i] = match anim {
                Anim::None => base[i],
                Anim::Cycle => base[r.start + (j + f / 8).rem_euclid(n) as usize],
                Anim::Pulse => {
                    let p = f.rem_euclid(88);
                    let k = 210 + (if p < 44 { p } else { 88 - p }) * 77 / 44;
                    base[i].map(|v| ((i32::from(v) * k) >> 8).min(255) as u8)
                }
                Anim::Shine => {
                    let k = match ((f / 6).rem_euclid(n + 8) - j).abs() {
                        0 => 140,
                        1 => 60,
                        _ => 0,
                    };
                    mix256(base[i], WHITE8, k)
                }
            };
        }
    }
    pal
}

/// La tela delle illustrazioni: l'immagine rifatta a ogni frame con la sua tavolozza, posata al
/// centro del campo in 4:3, alta quanto lo schermo.
pub struct Canvas(RefCell<(Image, Texture2D)>);

impl Default for Canvas {
    fn default() -> Self {
        let image = Image::gen_image_color(ART_W as u16, ART_H as u16, BLACK);
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest);
        Self(RefCell::new((image, texture)))
    }
}

impl Canvas {
    /// `idx` con i colori `pal`, spostata in giù di `dy` pixel (il rack alla deriva).
    pub fn draw(&self, app: &App, idx: &[u8], pal: &[[u8; 3]], dy: i32) {
        let mut screen = self.0.borrow_mut();
        let (image, texture) = &mut *screen;
        for y in 0..ART_H {
            let sy = (y as i32 - dy).clamp(0, ART_H as i32 - 1) as usize;
            for x in 0..ART_W {
                let c = pal[usize::from(idx[sy * ART_W + x]) % pal.len()];
                image.set_pixel(x as u32, y as u32, Color::from_rgba(c[0], c[1], c[2], 255));
            }
        }
        texture.update(image);
        let r = &app.renderer;
        let h = r.world_h;
        let w = h * ART_W as f32 / ART_H as f32;
        draw_texture_ex(
            texture,
            (r.world_w - w) / 2.0,
            0.0,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() },
        );
    }

    /// L'illustrazione al frame `f`, con la luce `k` (256 piena, 0 nero: `fade`).
    pub fn art(&self, app: &App, art: &Art, f: i32, k: i32) {
        let pal: Vec<[u8; 3]> = art.palette(f).into_iter().map(|c| mix256([0, 0, 0], c, k)).collect();
        self.draw(app, &art.idx, &pal, 0);
    }
}

/// La storia caricata: i testi e le illustrazioni.
pub struct Story {
    pub spec: Spec,
    arts: HashMap<&'static str, Art>,
}

macro_rules! story_art {
    ($($name:literal),*) => {
        [$(($name, &asset_bytes!(concat!("story/", $name, ".png"))[..])),*]
    };
}

impl Story {
    pub fn load() -> Self {
        let spec: Spec =
            serde_json::from_str(asset_str!("story/story.json")).expect("assets/story/story.json");
        // le illustrazioni del tema: in PADD 77 la città e l'arena al posto del vetro nello spazio
        #[cfg(not(feature = "padd77"))]
        let intro = story_art!("intro_glass");
        #[cfg(feature = "padd77")]
        let intro = story_art!("intro_city", "intro_arena");
        let files = story_art!(
            "intro_omega",
            "intro_group",
            "ending_arcade",
            "ending_titan",
            "ending_hammer",
            "ending_twist",
            "ending_blaster",
            "ending_rush",
            "ending_guardian"
        );
        let arts = intro
            .into_iter()
            .chain(files)
            .map(|(name, bytes)| (name, Art::new(bytes).with_groups(spec.images.get(name))))
            .collect();
        Self { spec, arts }
    }

    pub fn art(&self, name: &str) -> Option<&Art> {
        self.arts.get(name)
    }

    pub fn card(&self, kind: Option<PaddleKind>) -> &Card {
        &self.spec.cards[&key(kind)]
    }

    pub fn ending(&self, kind: PaddleKind) -> (&Art, &[Line]) {
        let k = key(Some(kind));
        (&self.arts[format!("ending_{k}").as_str()], &self.spec.endings[&k])
    }

    /// Solo i testi (per i test).
    #[cfg(test)]
    pub fn load_spec() -> Spec {
        serde_json::from_str(asset_str!("story/story.json")).expect("assets/story/story.json")
    }
}

// ------------------------------------------------------------------ scritte

/// Le righe scritte fino a `f` frame dall'inizio della scrittura: per ogni riga quanti caratteri.
pub fn typed<S: AsRef<str>>(lines: &[S], f: i32, char_frames: i32) -> Vec<usize> {
    let mut left = (f.max(0) / char_frames) as usize;
    lines
        .iter()
        .map(|s| {
            let n = s.as_ref().chars().count().min(left);
            left -= n;
            n
        })
        .collect()
}

/// Il colore `ink` con `accent` per il personaggio della scena.
pub fn ink(app: &App, ink: Ink, accent: Color) -> Color {
    let c = &app.cfg.colors;
    match ink {
        Ink::White => App::color(c.white),
        Ink::Yellow => App::color(c.accent),
        Ink::Accent => accent,
        Ink::Omega => crate::next_ui::omega_color(app),
    }
}

/// Una riga di testo (unità a 480 righe) che esce lettera per lettera: `shown` caratteri, con un
/// bordo nero di un pixel arcade tutto intorno (le otto direzioni) per leggerla sopra le illustrazioni.
pub fn typed_line(app: &App, s: &str, shown: usize, y: f32, color: Color) {
    if shown == 0 {
        return;
    }
    let sc = app.scale();
    let r = &app.renderer;
    let font = &app.assets.font_text;
    let u = unit(app);
    let (cx, cy) = (r.world_w / 2.0, y * sc);
    for (dx, dy) in OUTLINE {
        r.text_typed(s, shown, font, T1 * sc, cx + dx * u, cy + dy * u, BLACK);
    }
    r.text_typed(s, shown, font, T1 * sc, cx, cy, color);
}

/// Il bordo nero delle scritte: le otto direzioni a un pixel arcade.
const OUTLINE: [(f32, f32); 8] = [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)];

/// Le righe `lines` di una pagina in fondo allo schermo (l'ultima a `bottom`, unità a 480 righe),
/// scritte fino a `f` frame dall'inizio della scrittura.
pub fn draw_lines(app: &App, lines: &[Line], f: i32, bottom: f32, accent: Color) {
    let shown = typed(&lines.iter().map(|(_, s)| s.as_str()).collect::<Vec<_>>(), f, app.assets.story.spec.char_frames);
    let n = lines.len();
    for (i, ((c, s), k)) in lines.iter().zip(shown).enumerate() {
        typed_line(app, s, k, bottom - (n - 1 - i) as f32 * 24.0, ink(app, *c, accent));
    }
}

/// Riga dell'ultima scritta sotto le illustrazioni (unità a 480 righe).
pub const BOTTOM: f32 = 452.0;

// ------------------------------------------------------------------ introduzione

/// L'introduzione nell'attract, dopo il titolo un giro sì e uno no: le pagine di `intro`, poi la
/// classifica. Gettone e Start come nell'attract.
pub struct Intro {
    f: i32,
    acc: f64,
    canvas: Canvas,
}

impl Intro {
    pub fn new() -> Self {
        Self { f: 0, acc: 0.0, canvas: Canvas::default() }
    }

    /// Per la verifica automatica: la pagina `page`, `frames` frame dopo il suo inizio.
    pub fn at(page: usize, frames: i32, spec: &Spec) -> Self {
        Self { f: page as i32 * spec.page_frames + frames, ..Self::new() }
    }

    pub fn update(&mut self, app: &mut App, dt: f64) -> Option<Scene> {
        if input::pressed(KeyCode::Escape) {
            return Some(Scene::Attract(crate::attract::Attract::new(&app.attract, false)));
        }
        if let Some(scene) = crate::scenes::coin_and_start(app) {
            return Some(scene);
        }
        self.acc += dt * 60.0;
        let n = self.acc.floor();
        self.acc -= n;
        self.f += n as i32;
        let spec = &app.assets.story.spec;
        (self.f >= spec.page_frames * spec.intro.len() as i32)
            .then(|| Scene::Scores(challenge_ui::Scores::attract()))
    }

    pub fn draw(&self, app: &App) {
        app.renderer.fill(BLACK);
        let story = &app.assets.story;
        let spec = &story.spec;
        let page = (self.f / spec.page_frames) as usize;
        let Some(p) = spec.intro.get(page) else { return };
        let f = self.f % spec.page_frames;
        let yellow = App::color(app.cfg.colors.accent);
        // fra due pagine con la stessa illustrazione niente dissolvenza: cambiano solo le righe
        let image = |i: usize| spec.intro.get(i).map(|p| p.image.as_str());
        let enter = page == 0 || image(page - 1) != Some(p.image.as_str());
        let leave = image(page + 1) != Some(p.image.as_str());
        match story.art(&p.image) {
            Some(art) => {
                self.canvas.art(app, art, self.f, fade(spec, f, spec.page_frames, enter, leave));
                draw_lines(app, &p.lines, f - spec.type_at, BOTTOM, yellow);
            }
            // pagina senza illustrazione: le righe al centro
            None => draw_lines(app, &p.lines, f - spec.type_at, 252.0, yellow),
        }
    }
}

// ------------------------------------------------------------------ scheda dell'avversario

/// La scheda dell'avversario prima dello schermo VS: il suo cielo (lo sfondo della partita,
/// all'intensità di BACKGROUND), il ritratto grande, il nome, mestiere e casa, poi la sua frase
/// lettera per lettera. Contro il proprio personaggio la frase è quella della copia di OMEGA.
pub struct CardScene {
    pub f: i32,
    acc: f64,
    backdrop: Backdrop,
}

impl CardScene {
    pub fn new(kind: Option<PaddleKind>, seed: u32) -> Self {
        let theme = kind.map_or(Theme::Omega, Theme::Kind);
        Self { f: 0, acc: 0.0, backdrop: Backdrop::new(theme, seed) }
    }

    /// Avanza di `dt` secondi; true a scheda finita.
    pub fn update(&mut self, app: &App, dt: f64, accent: [u8; 3]) -> bool {
        self.acc += dt * 60.0;
        let n = self.acc.floor();
        self.acc -= n;
        self.f += n as i32;
        let u = unit(app);
        self.backdrop.update(dt as f32, app.renderer.world_w / u, accent);
        self.f >= app.assets.story.spec.card_frames
    }

    /// `kind`: l'avversario (None: OMEGA); `mirror`: è il personaggio del giocatore.
    pub fn draw(&self, app: &App, kind: Option<PaddleKind>, mirror: bool, accent: [u8; 3]) {
        let r = &app.renderer;
        r.fill(BLACK);
        let k = f32::from(app.cfg.game.background.min(100)) / 100.0;
        if k > 0.0 {
            self.backdrop.draw(r, r.world_w, r.world_h, accent, k);
        }
        let u = unit(app);
        let story = &app.assets.story;
        let spec = &story.spec;
        let card = story.card(kind);
        let accent_c = Color::from_rgba(accent[0], accent[1], accent[2], 255);
        // ritratto grande in alto al centro
        let p = &app.assets.portraits;
        let tex = match kind {
            Some(k) => p.big(k),
            None => &p.omega_big,
        };
        let corner = paddle_ui::at(app, 160.0 - CARD_PORTRAIT.0 / 2.0, CARD_PORTRAIT_Y);
        draw_texture_ex(
            tex,
            corner.x,
            corner.y,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(CARD_PORTRAIT.0, CARD_PORTRAIT.1) * u), ..Default::default() },
        );
        // nome nella sua grafica, sotto il ritratto
        let paint = titles::paint(&app.cfg.colors);
        let (art, paint) = match kind {
            Some(k) => (app.assets.titles.name(k), paint),
            None => (&app.assets.titles.omega, titles::tint_red(&paint, crate::next_ui::omega_color(app))),
        };
        let name = paddle_ui::at(app, 160.0, CARD_NAME_Y);
        r.art_centered(art, 1.0, name.x, name.y, 0.0, crate::render::ArtPart::Whole, &paint);
        // mestiere e casa: le etichette grigie, il resto bianco
        let white = App::color(app.cfg.colors.white);
        let gray = App::color(app.cfg.colors.lgray);
        for (label, value, y) in [("JOB:", &card.job, CARD_JOB_Y), ("HOME:", &card.home, CARD_JOB_Y + 12.0)] {
            let s = format!("{label} {value}");
            let n = s.chars().count();
            typed_line(app, &s, n, y * 2.0, white);
            typed_line(app, &s, label.len(), y * 2.0, gray);
        }
        // la frase: la prima riga nel colore del personaggio, la battuta in bianco
        let quote = if mirror { &spec.mirror } else { &card.quote };
        let lines: Vec<Line> = quote
            .iter()
            .enumerate()
            .map(|(i, s)| (if i == 0 { Ink::Accent } else { Ink::White }, s.clone()))
            .collect();
        draw_lines(app, &lines, self.f - spec.card_type_at, BOTTOM, accent_c);
    }
}

/// Scheda: ritratto grande (pixel del campo), riga in alto del ritratto, centro del nome, riga del
/// mestiere (la casa 12 pixel sotto).
const CARD_PORTRAIT: (f32, f32) = (paddle_ui::PORTRAIT_W, paddle_ui::PORTRAIT_H);
const CARD_PORTRAIT_Y: f32 = 14.0;
const CARD_NAME_Y: f32 = 136.0;
const CARD_JOB_Y: f32 = 162.0;

// ------------------------------------------------------------------ finale del personaggio

/// Il finale del personaggio `kind` a `f` frame dal suo inizio: l'illustrazione e le righe.
pub fn draw_ending(app: &App, canvas: &Canvas, kind: PaddleKind, f: i32) {
    let story = &app.assets.story;
    let (art, lines) = story.ending(kind);
    canvas.art(app, art, f, fade(&story.spec, f, story.spec.ending_frames, true, true));
    draw_lines(app, lines, f - story.spec.type_at, BOTTOM, app.assets.portraits.accent(kind));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> Spec {
        serde_json::from_str(asset_str!("story/story.json")).unwrap()
    }

    #[test]
    fn every_line_fits_the_mister_screen_with_a_margin() {
        let s = spec();
        let mut all: Vec<String> = Vec::new();
        all.extend(s.intro.iter().flat_map(|p| p.lines.iter().map(|(_, l)| l.clone())));
        for c in s.cards.values() {
            all.extend(c.quote.iter().cloned());
            all.push(format!("JOB: {}", c.job));
            all.push(format!("HOME: {}", c.home));
        }
        all.extend(s.mirror.iter().cloned());
        all.extend(s.warning.iter().map(|(_, l)| l.clone()));
        all.extend(s.endings.values().flat_map(|e| e.iter().map(|(_, l)| l.clone())));
        all.extend(s.omega_ending.plug.iter().chain(&s.omega_ending.rack).map(|(_, l)| l.clone()));
        for l in all {
            assert!(l.chars().count() <= 36, "{l}");
            assert!(l.chars().all(|c| c.is_ascii() && !c.is_ascii_lowercase()), "{l}");
        }
    }

    #[test]
    fn every_scene_finishes_typing_a_second_before_it_ends() {
        let s = spec();
        let chars = |l: &[Line]| l.iter().map(|(_, s)| s.len() as i32).sum::<i32>() * s.char_frames;
        for p in &s.intro {
            assert!(s.type_at + chars(&p.lines) <= s.page_frames - 60);
        }
        for (k, c) in &s.cards {
            let n = c.quote.iter().chain(&s.mirror).map(|q| q.len() as i32).max().unwrap() * 2 * s.char_frames;
            assert!(s.card_type_at + n <= s.card_frames - 60, "{k}");
        }
        for (k, e) in &s.endings {
            assert!(s.type_at + chars(e) <= s.ending_frames - 60, "{k}");
        }
    }

    #[test]
    fn every_character_has_a_card_and_an_ending() {
        let s = spec();
        for kind in PaddleKind::ALL {
            let k = key(Some(kind));
            assert!(s.cards.contains_key(&k) && s.endings.contains_key(&k), "{k}");
            assert!(s.images.contains_key(&format!("ending_{k}")), "{k}");
        }
        assert!(s.cards.contains_key("omega"));
    }

    #[test]
    fn the_pictures_fade_in_and_out() {
        let s = spec();
        assert_eq!(fade(&s, 0, 300, true, true), 0);
        assert_eq!(fade(&s, s.fade_in, 300, true, true), 256);
        assert_eq!(fade(&s, 150, 300, true, true), 256);
        assert_eq!(fade(&s, 300, 300, true, true), 0);
        assert_eq!(fade(&s, 0, 300, false, false), 256);
        // nessuna illustrazione con i colori animati
        assert!(s.images.values().flat_map(|g| g.values()).all(|g| g.anim == Anim::None));
    }

    #[test]
    fn typing_fills_one_line_after_the_other() {
        assert_eq!(typed(&["AB", "CDE"], 0, 2), vec![0, 0]);
        assert_eq!(typed(&["AB", "CDE"], 6, 2), vec![2, 1]);
        assert_eq!(typed(&["AB", "CDE"], 100, 2), vec![2, 3]);
        assert_eq!(typed(&["AB", "CDE"], -10, 2), vec![0, 0]);
    }

    #[test]
    fn the_palette_animations_stay_in_their_group() {
        let base: Vec<[u8; 3]> = (0..16).map(|i| [i * 10, i * 10, i * 10]).collect();
        for anim in [Anim::Cycle, Anim::Pulse, Anim::Shine] {
            for f in [0, 7, 50, 1000] {
                let pal = animate(&base, &[(10..14, anim)], f);
                assert_eq!(&pal[..10], &base[..10]);
                assert_eq!(&pal[14..], &base[14..]);
            }
        }
        // il giro dei colori: dopo 8 frame ognuno prende quello dopo
        assert_eq!(animate(&base, &[(10..14, Anim::Cycle)], 8)[10], base[11]);
    }
}
