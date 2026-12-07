//! Sequenza "attract" in stile cabinato anni '80: auto-test e titolo.
//!
//! Tempi, posizioni e bitmap vengono da `assets/attract/` (tools/gen_attract_assets.py),
//! gli stessi del core MiSTer. Tutto è definito su uno schermo virtuale 320x240 e
//! ingrandito di altezza/240 intorno al centro del campo; le strisce arrivano ai bordi
//! anche sugli schermi più larghi. Dopo il titolo e la classifica viene la demo di gioco
//! (`scenes::Demo`), di cui qui ci sono le scritte sovrapposte.

use std::collections::HashMap;

use macroquad::prelude::*;
use paddws_core::Event;
use serde::Deserialize;

use crate::render::{ArtPaint, ArtPart, PixelArt, Renderer, TEXT_1X, TEXT_2X};
use crate::titles;

const FRAME: f64 = 1.0 / 60.0;
/// Le lettere di NEXT: altezza e larghezza di ognuna, in pixel dello schermo virtuale.
const NEXT_H: i32 = 10;
const NEXT_LETTER_W: i32 = 8;
const VW: f32 = 320.0;
const VH: f32 = 240.0;

#[derive(Deserialize)]
struct Spec {
    colors: Colors,
    frames: Frames,
    boot: Boot,
    stripes: Stripes,
    logo: Logo,
    title: Title,
    next: NextSpec,
    demo: Demo,
    game_over: GameOver,
    /// PADD 77: i colori del titolo al posto del nero su giallo (il logo è a colori)
    #[serde(default)]
    title77: Option<Title77>,
}

/// Il titolo di PADD 77 (tools/padd77/gen_attract_77.py): fondo blu notte (`colors.yellow`), il
/// logo con i suoi colori, le strisce che lo continuano, NEXT e INSERT COIN nel rosa dell'accento,
/// crediti e copyright bianchi, la pallina bianca. Per i rimbalzi conta la forma, come in PADD.
#[derive(Deserialize)]
struct Title77 {
    stripe: [u8; 3],
    accent: [u8; 3],
    text: [u8; 3],
    ball: [u8; 3],
}

#[derive(Deserialize)]
struct Colors {
    yellow: [u8; 3],
    black: [u8; 3],
    white: [u8; 3],
    phosphor: [u8; 3],
}

#[derive(Deserialize)]
struct Frames {
    boot: u32,
    title: u32,
    demo: u32,
    game_over: u32,
}

#[derive(Deserialize)]
struct Boot {
    lines: Vec<Option<String>>,
    x: f32,
    y: f32,
    line_step: f32,
    line_frames: u32,
    cursor: [f32; 2],
    cursor_period: u32,
    grid_from: u32,
    grid_step: f32,
}

#[derive(Deserialize)]
struct Stripes {
    rows: Vec<f32>,
    height: f32,
    left_end: f32,
    right_start: f32,
}

#[derive(Deserialize)]
struct Logo {
    x: f32,
    y: f32,
}

/// NEXT sotto il logo (solo con il tipo di partita NEXT): le lettere partono una dopo l'altra a righe
/// sfalsate che si assestano, poi la riga larga come il logo si allarga dal centro. I numeri e le
/// tabelle sono interi (vedi `next_spec` di tools/gen_attract_assets.py): su ogni versione lo stesso
/// calcolo, con lo stesso risultato.
#[derive(Deserialize)]
struct NextSpec {
    x: i32,
    y: i32,
    pitch: i32,
    start: i32,
    step: i32,
    letter_frames: i32,
    amp: Vec<i32>,
    present: Vec<u32>,
    noise: Vec<i32>,
    line: NextLine,
}

#[derive(Deserialize)]
struct NextLine {
    x: i32,
    y: i32,
    h: i32,
    half: Vec<i32>,
    start: i32,
    frames: i32,
}

#[derive(Deserialize)]
struct Title {
    label_y: f32,
    label_scale: f32,
    credit_y: f32,
    copyright_y: f32,
    blink_period: u32,
    blink_on: u32,
    label_from: u32,
    ball: BallSpec,
}

#[derive(Deserialize)]
struct BallSpec {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    size: f32,
}

#[derive(Deserialize)]
struct Demo {
    /// riga della scritta al centro (pensata per la scala 2: a 1x la scritta sta a metà della riga)
    label_y: f32,
    /// crediti: dal bordo sinistro e dall'alto (dal basso se in alto ci sono le riserve di NEXT)
    credit_x: f32,
    credit_y: f32,
}

#[derive(Deserialize)]
struct GameOver {
    label_y: f32,
    /// riga di chi ha vinto, sotto GAME OVER
    winner_y: f32,
    /// frame di schermo nero dopo la chiusura del GAME OVER
    black_frames: u32,
}

/// Bitmap a 1 bit: texture per il disegno e pixel per i rimbalzi della pallina.
struct Bitmap {
    texture: Texture2D,
    image: Image,
}

impl Bitmap {
    fn width(&self) -> f32 {
        self.image.width as f32
    }

    fn height(&self) -> f32 {
        self.image.height as f32
    }

    fn lit(&self, x: i32, y: i32) -> bool {
        x >= 0
            && y >= 0
            && (x as u32) < self.image.width as u32
            && (y as u32) < self.image.height as u32
            && self.image.get_pixel(x as u32, y as u32).a > 0.5
    }
}

macro_rules! bitmaps {
    ($($name:literal),* $(,)?) => {
        &[$(($name, asset_bytes!(concat!("attract/", $name, ".png")))),*]
    };
}

const BITMAPS: &[(&str, &[u8])] = bitmaps!(
    "logo",
    "next",
    "insert_coin",
    "press_start",
    "credit",
    "free_play",
    "copyright",
    "game_over",
    "p1_wins",
    "p2_wins",
    "you_win",
    "cpu_wins",
    "perfect",
    "mode_classic",
    "mode_evo",
    "mode_next",
    "mode_challenge",
    "boot_0",
    "boot_2",
    "boot_3",
    "boot_4",
    "boot_5",
    "digit_0",
    "digit_1",
    "digit_2",
    "digit_3",
    "digit_4",
    "digit_5",
    "digit_6",
    "digit_7",
    "digit_8",
    "digit_9",
);

/// Spec e bitmap della sequenza, caricati una volta.
pub struct AttractArt {
    spec: Spec,
    bitmaps: HashMap<&'static str, Bitmap>,
}

impl AttractArt {
    pub fn load() -> Self {
        let spec: Spec = serde_json::from_str(asset_str!("attract/attract.json"))
            .expect("assets/attract/attract.json incluso nell'eseguibile");
        let bitmaps = BITMAPS
            .iter()
            .map(|(name, bytes)| {
                let image = Image::from_file_with_format(bytes, Some(ImageFormat::Png)).expect("bitmap PNG inclusa");
                let texture = Texture2D::from_image(&image);
                texture.set_filter(FilterMode::Nearest);
                (*name, Bitmap { texture, image })
            })
            .collect();
        Self { spec, bitmaps }
    }

    fn bm(&self, name: &str) -> &Bitmap {
        &self.bitmaps[name]
    }

    /// Durata del "GAME OVER" in secondi.
    pub fn game_over_seconds(&self) -> f64 {
        self.spec.frames.game_over as f64 * FRAME
    }

    /// Secondi di schermo nero dopo la chiusura del GAME OVER (`draw_crt_close`), prima di passare
    /// oltre: si aggiungono a `game_over_seconds` solo quando lo schermo si chiude.
    pub fn game_over_black_seconds(&self) -> f64 {
        self.spec.game_over.black_frames as f64 * FRAME
    }

    /// Durata della demo in frame a 60 Hz.
    pub fn demo_frames(&self) -> u32 {
        self.spec.frames.demo
    }
}

fn rgb(c: [u8; 3]) -> Color {
    Color::from_rgba(c[0], c[1], c[2], 255)
}

/// Schermo virtuale 320x240 ingrandito sul campo, intorno al suo centro.
struct View {
    k: f32,
    cx: f32,
    left: f32,
    right: f32,
}

impl View {
    fn of(r: &Renderer) -> Self {
        let k = r.world_h / VH;
        let half = r.world_w / 2.0 / k;
        Self {
            k,
            cx: r.world_w / 2.0,
            left: VW / 2.0 - half,
            right: VW / 2.0 + half,
        }
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        draw_rectangle(
            self.cx + (x - VW / 2.0) * self.k,
            y * self.k,
            w * self.k,
            h * self.k,
            color,
        );
    }

    fn bitmap(&self, bm: &Bitmap, x: f32, y: f32, scale: f32, color: Color) {
        self.bitmap_rows(bm, x, y, scale, color, bm.height());
    }

    fn bitmap_rows(&self, bm: &Bitmap, x: f32, y: f32, scale: f32, color: Color, rows: f32) {
        self.bitmap_part(bm, x, y, scale, color, Rect::new(0.0, 0.0, bm.width(), rows));
    }

    /// Il pezzo `src` della bitmap (in pixel della bitmap), con l'angolo in alto a sinistra del
    /// pezzo in (x, y).
    fn bitmap_part(&self, bm: &Bitmap, x: f32, y: f32, scale: f32, color: Color, src: Rect) {
        draw_texture_ex(
            &bm.texture,
            self.cx + (x - VW / 2.0) * self.k,
            y * self.k,
            color,
            DrawTextureParams {
                dest_size: Some(vec2(src.w * scale * self.k, src.h * scale * self.k)),
                source: Some(src),
                ..Default::default()
            },
        );
    }

    /// Punto dello schermo virtuale in coordinate di disegno.
    fn to_world(&self, x: f32, y: f32) -> Vec2 {
        vec2(self.cx + (x - VW / 2.0) * self.k, y * self.k)
    }

    /// Punto del campo (coordinate di disegno) nello schermo virtuale.
    fn world_to_view(&self, p: Vec2) -> Vec2 {
        vec2((p.x - self.cx) / self.k + VW / 2.0, p.y / self.k)
    }
}

/// Lettere di una bitmap di testo: colonne (da, a) di pixel accesi separate da colonne vuote.
fn letters(bm: &Bitmap) -> Vec<(f32, f32)> {
    let (w, h) = (bm.width() as i32, bm.height() as i32);
    let mut out = Vec::new();
    let mut start = None;
    for x in 0..=w {
        let lit = x < w && (0..h).any(|y| bm.lit(x, y));
        match (lit, start) {
            (true, None) => start = Some(x),
            (false, Some(s)) => {
                out.push((s as f32, x as f32));
                start = None;
            }
            _ => {}
        }
    }
    out
}

/// Scritte del titolo che dipendono dai crediti e dal tipo di partita.
#[derive(Clone, Copy)]
pub struct Hud {
    /// None = Free Play
    pub credits: Option<u8>,
    /// Tipo di partita NEXT: sotto il logo compare la scritta NEXT.
    pub next: bool,
}

impl Hud {
    /// L'invito del riquadro della demo: INSERT COIN senza crediti, altrimenti PRESS START.
    fn label(&self) -> &'static str {
        match self.credits {
            Some(0) => "insert_coin",
            _ => "press_start",
        }
    }

    /// La scritta lampeggiante del titolo: solo INSERT COIN, senza crediti (e senza NEXT, che sta al
    /// suo posto); con i crediti o in Free Play niente, bastano CREDIT n e FREE PLAY.
    fn title_label(&self) -> Option<&'static str> {
        (self.credits == Some(0) && !self.next).then_some("insert_coin")
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Boot,
    Title,
    /// Il titolo è finito: la scena passa alla classifica.
    Done,
}

pub struct Attract {
    pub phase: Phase,
    frame: u32,
    acc: f64,
    ball: [f32; 4],
    /// suoni già suonati nella fase corrente (uno per bit)
    fired: u64,
}

impl Attract {
    /// `self_test`: inizia con l'auto-test (solo all'accensione).
    pub fn new(art: &AttractArt, self_test: bool) -> Self {
        let b = &art.spec.title.ball;
        Self {
            phase: if self_test { Phase::Boot } else { Phase::Title },
            frame: 0,
            acc: 0.0,
            ball: [b.x, b.y, b.vx, b.vy],
            fired: 0,
        }
    }

    fn enter(&mut self, art: &AttractArt, phase: Phase) {
        self.phase = phase;
        self.frame = 0;
        self.fired = 0;
        let b = &art.spec.title.ball;
        self.ball = [b.x, b.y, b.vx, b.vy];
    }

    fn once(&mut self, bit: u32, event: Event, sounds: &mut Vec<Event>) {
        if self.fired & (1 << bit) == 0 {
            self.fired |= 1 << bit;
            sounds.push(event);
        }
    }

    /// Avanza la sequenza del tempo reale `dt`; restituisce i suoni da riprodurre.
    pub fn update(&mut self, art: &AttractArt, r: &Renderer, hud: Hud, dt: f64) -> Vec<Event> {
        let mut sounds = Vec::new();
        self.acc += dt.min(0.25);
        while self.acc >= FRAME {
            self.acc -= FRAME;
            self.step(art, r, hud, &mut sounds);
        }
        sounds
    }

    /// Un frame a 60 Hz.
    pub fn step(&mut self, art: &AttractArt, r: &Renderer, hud: Hud, sounds: &mut Vec<Event>) {
        let s = &art.spec;
        let f = self.frame;
        match self.phase {
            Phase::Boot => {
                if f < s.boot.grid_from {
                    let shown = (f / s.boot.line_frames + 1).min(s.boot.lines.len() as u32);
                    for i in 0..shown {
                        if s.boot.lines[i as usize].is_some() {
                            self.once(i, if i == 0 { Event::Hit } else { Event::Wall }, sounds);
                        }
                    }
                } else {
                    self.once(31, Event::Boost, sounds);
                }
            }
            Phase::Title => {
                if hud.next {
                    // un colpo a ogni lettera di NEXT, un lampo quando parte la riga
                    let n = &s.next;
                    for i in 0..4 {
                        if f as i32 >= n.start + n.step * i {
                            self.once(i as u32, Event::Hit, sounds);
                        }
                    }
                    if f as i32 >= n.line.start {
                        self.once(4, Event::Boost, sounds);
                    }
                }
                if self.step_ball(art, r, hud) {
                    sounds.push(Event::Wall);
                }
            }
            Phase::Done => return,
        }
        self.frame += 1;
        let duration = match self.phase {
            Phase::Boot => s.frames.boot,
            Phase::Title => s.frames.title,
            Phase::Done => return,
        };
        if self.frame >= duration {
            let next = match self.phase {
                Phase::Boot => Phase::Title,
                Phase::Title | Phase::Done => Phase::Done,
            };
            self.enter(art, next);
        }
    }

    // ----------------------------------------------------------------- pallina

    fn label_visible(&self, art: &AttractArt, hud: Hud) -> bool {
        let t = &art.spec.title;
        hud.title_label().is_some() && self.frame > t.label_from && self.frame % t.blink_period < t.blink_on
    }

    /// Le righe di NEXT: lo spostamento in pixel della riga `row` (0..10) della lettera `i`, o None se
    /// a questo frame non c'è. Prima che la lettera parta non c'è nulla, poi è a righe sfalsate che si
    /// assestano per `letter_frames` frame, poi intera.
    fn next_row(&self, art: &AttractArt, i: i32, row: i32) -> Option<i32> {
        let n = &art.spec.next;
        let k = self.frame as i32 - (n.start + n.step * i);
        if k < 0 {
            return None;
        }
        if k >= n.letter_frames {
            return Some(0);
        }
        let s = (k >> 1) as usize;
        let idx = ((row * 7 + s as i32 * 29 + i * 61) & 255) as usize;
        if n.noise[idx] as u32 >= n.present[s] {
            return None;
        }
        let amp = n.amp[s];
        Some(n.noise[(idx + 131) & 255] % (2 * amp + 1) - amp)
    }

    /// Mezza larghezza della riga di NEXT a questo frame.
    fn next_line_half(&self, art: &AttractArt) -> i32 {
        let l = &art.spec.next.line;
        let k = self.frame as i32 - l.start;
        if k < 0 {
            0
        } else {
            l.half[k.min(l.frames - 1) as usize]
        }
    }

    /// Il pixel virtuale (x, y) è una lettera o la riga di NEXT in questo frame?
    fn next_lit(&self, art: &AttractArt, x: i32, y: i32) -> bool {
        let n = &art.spec.next;
        let row = y - n.y;
        if (0..NEXT_H).contains(&row) {
            let bm = art.bm("next");
            for i in 0..4 {
                if let Some(dx) = self.next_row(art, i, row) {
                    let bx = x - n.x - dx;
                    if (i * n.pitch..i * n.pitch + NEXT_LETTER_W).contains(&bx) && bm.lit(bx, row) {
                        return true;
                    }
                }
            }
        }
        let half = self.next_line_half(art);
        (n.line.y..n.line.y + n.line.h).contains(&y) && (n.line.x - half..n.line.x + half).contains(&x)
    }

    /// Il pixel virtuale (x, y) del titolo è nero? Strisce, logo e scritte, esclusa la pallina.
    fn black(&self, art: &AttractArt, hud: Hud, x: i32, y: i32) -> bool {
        let s = &art.spec;
        let (fx, fy) = (x as f32, y as f32);
        for &row in &s.stripes.rows {
            if fy >= row && fy < row + s.stripes.height && (fx < s.stripes.left_end || fx >= s.stripes.right_start) {
                return true;
            }
        }
        if art.bm("logo").lit(x - s.logo.x as i32, y - s.logo.y as i32) {
            return true;
        }
        let t = &s.title;
        if hud.next && self.next_lit(art, x, y) {
            return true;
        }
        if let Some(label) = hud.title_label().filter(|_| self.label_visible(art, hud))
            && centered_lit(art.bm(label), t.label_scale, t.label_y, x, y)
        {
            return true;
        }
        if credit_line(art, hud)
            .iter()
            .any(|(bm, x0)| art.bm(bm).lit(x - *x0 as i32, y - t.credit_y as i32))
        {
            return true;
        }
        centered_lit(art.bm("copyright"), 1.0, t.copyright_y, x, y)
    }

    fn blocked(&self, art: &AttractArt, view: &View, hud: Hud, x: f32, y: f32) -> bool {
        let size = art.spec.title.ball.size;
        let (ix, iy) = (x.round() as i32, y.round() as i32);
        if (ix as f32) < view.left.ceil() || ix as f32 > view.right.floor() - size || iy < 0 || iy as f32 > VH - size {
            return true; // i bordi dello schermo
        }
        let n = size as i32;
        (0..n).any(|dy| (0..n).any(|dx| self.black(art, hud, ix + dx, iy + dy)))
    }

    /// La pallina rimbalza contro i bordi e contro qualunque pixel nero, un asse alla volta.
    fn step_ball(&mut self, art: &AttractArt, r: &Renderer, hud: Hud) -> bool {
        let view = View::of(r);
        let [x, y, vx, vy] = self.ball;
        let size = art.spec.title.ball.size;
        if self.blocked(art, &view, hud, x, y) {
            // una scritta è comparsa sopra la pallina: la si lascia uscire
            let nx = (x + vx).clamp(view.left.ceil(), view.right.floor() - size);
            let ny = (y + vy).clamp(0.0, VH - size);
            self.ball = [nx, ny, vx, vy];
            return false;
        }
        let mut bounced = false;
        let (mut nx, mut nvx) = (x + vx, vx);
        if self.blocked(art, &view, hud, nx, y) {
            nx = x;
            nvx = -vx;
            bounced = true;
        }
        let (mut ny, mut nvy) = (y + vy, vy);
        if self.blocked(art, &view, hud, nx, ny) {
            ny = y;
            nvy = -vy;
            bounced = true;
        }
        self.ball = [nx, ny, nvx, nvy];
        bounced
    }

    // ------------------------------------------------------------------ disegno

    /// NEXT: le lettere a righe sfalsate (ogni riga in pixel interi) e la riga sotto.
    fn draw_next(&self, art: &AttractArt, view: &View, color: Color) {
        let n = &art.spec.next;
        let bm = art.bm("next");
        for i in 0..4 {
            let (from, to) = (i * n.pitch, i * n.pitch + NEXT_LETTER_W);
            for row in 0..NEXT_H {
                let Some(dx) = self.next_row(art, i, row) else { continue };
                let mut x = from;
                while x < to {
                    if !bm.lit(x, row) {
                        x += 1;
                        continue;
                    }
                    let start = x;
                    while x < to && bm.lit(x, row) {
                        x += 1;
                    }
                    view.rect((n.x + start + dx) as f32, (n.y + row) as f32, (x - start) as f32, 1.0, color);
                }
            }
        }
        let half = self.next_line_half(art);
        if half > 0 {
            view.rect((n.line.x - half) as f32, n.line.y as f32, (2 * half) as f32, n.line.h as f32, color);
        }
    }

    pub fn draw(&self, art: &AttractArt, r: &Renderer, hud: Hud) {
        let s = &art.spec;
        let view = View::of(r);
        let (yellow, black, white) = (rgb(s.colors.yellow), rgb(s.colors.black), rgb(s.colors.white));
        let f = self.frame;
        match self.phase {
            Phase::Boot => {
                r.fill(black);
                let b = &s.boot;
                if f < b.grid_from {
                    let shown = (f / b.line_frames + 1).min(b.lines.len() as u32) as usize;
                    let phosphor = rgb(s.colors.phosphor);
                    let mut cursor_x = b.x;
                    for (i, line) in b.lines.iter().take(shown).enumerate() {
                        cursor_x = b.x;
                        if let Some(name) = line {
                            let bm = art.bm(name);
                            view.bitmap(bm, b.x, b.y + i as f32 * b.line_step, 1.0, phosphor);
                            cursor_x = b.x + bm.width();
                        }
                    }
                    if (f / (b.cursor_period / 2)).is_multiple_of(2) {
                        let y = b.y + (shown - 1) as f32 * b.line_step;
                        view.rect(cursor_x + 2.0, y, b.cursor[0], b.cursor[1], phosphor);
                    }
                } else {
                    // reticolo di test dei vecchi cabinati
                    let mut x = (view.left / b.grid_step).floor() * b.grid_step;
                    while x <= view.right {
                        view.rect(x, 0.0, 1.0, VH, white);
                        x += b.grid_step;
                    }
                    let mut y = 0.0;
                    while y < VH {
                        view.rect(view.left, y, view.right - view.left, 1.0, white);
                        y += b.grid_step;
                    }
                    view.rect(view.left, VH - 1.0, view.right - view.left, 1.0, white);
                }
            }
            Phase::Title | Phase::Done => {
                let t = &s.title;
                // in PADD tutto nero sul giallo; in PADD 77 i colori di `title77` (il logo con i suoi)
                let (stripe, logo, accent, text, ball) = match &s.title77 {
                    Some(c) => (rgb(c.stripe), WHITE, rgb(c.accent), rgb(c.text), rgb(c.ball)),
                    None => (black, black, black, black, black),
                };
                r.fill(yellow);
                draw_stripes(art, &view, stripe);
                view.bitmap(art.bm("logo"), s.logo.x, s.logo.y, 1.0, logo);
                if hud.next {
                    self.draw_next(art, &view, accent);
                }
                if let Some(label) = hud.title_label().filter(|_| self.label_visible(art, hud)) {
                    draw_centered(&view, art.bm(label), t.label_scale, t.label_y, accent);
                }
                for (bm, x0) in credit_line(art, hud) {
                    view.bitmap(art.bm(bm), x0, t.credit_y, 1.0, text);
                }
                draw_centered(&view, art.bm("copyright"), 1.0, t.copyright_y, text);
                let size = t.ball.size;
                view.rect(self.ball[0].round(), self.ball[1].round(), size, size, ball);
            }
        }
    }
}

/// Scala delle bitmap delle scritte (alte 8 pixel, come Press Start 2P a 1x): a 2x solo GAME
/// OVER, YOU WIN e PERFECT, le altre (CPU WINS, P1 WINS e P2 WINS anche sotto GAME OVER o PERFECT,
/// INSERT COIN, PRESS START e le modalità della demo) a 1x, come tutte le scritte del gioco.
/// PERFECT della fine partita però è la grafica di `titles`, a 1x (`Over::art`).
fn text_scale(name: &str) -> f32 {
    match name {
        "game_over" | "you_win" | "perfect" => TEXT_2X / TEXT_1X,
        _ => 1.0,
    }
}

/// Scritte e riquadro della fine partita, nello schermo virtuale.
struct Over<'a> {
    label: &'a Bitmap,
    label_color: Color,
    /// PERFECT: la grafica di `titles` al posto della bitmap, a 1x
    art: Option<&'a PixelArt>,
    /// riga in alto della prima scritta
    label_y: f32,
    /// scala della scritta e di chi ha vinto (`text_scale`)
    ls: f32,
    ws: f32,
    /// riga di chi ha vinto, sotto la prima
    win: Option<&'a Bitmap>,
    back: Rect,
}

/// PERFECT disegnato: con chi ha vinto sotto finisce `PERFECT_GAP` righe sopra la sua riga; da solo
/// sta al centro della riga di GAME OVER a 2x.
const PERFECT_GAP: f32 = 6.0;

impl<'a> Over<'a> {
    fn of(art: &'a AttractArt, perfect: &'a PixelArt, title: Option<&str>, winner: Option<&str>, winner_color: Color) -> Self {
        let s = &art.spec;
        let (name, label_color, win) = match (title, winner) {
            (None, Some(name)) => (name, winner_color, None),
            _ => (title.unwrap_or("game_over"), rgb(s.colors.white), winner),
        };
        let (label, ls) = (art.bm(name), text_scale(name));
        let ws = win.map_or(1.0, text_scale);
        let win = win.map(|name| art.bm(name));
        // con chi ha vinto sotto, il riquadro è largo almeno come GAME OVER (come sul MiSTer)
        let wide = art.bm("game_over").width() * text_scale("game_over");
        let drawn = (name == "perfect").then_some(perfect);
        let (label_w, label_y) = match drawn {
            Some(a) => {
                let y = match win {
                    Some(_) => s.game_over.winner_y - PERFECT_GAP - a.h,
                    None => (s.game_over.label_y + (TEXT_2X - a.h) / 2.0).round(),
                };
                (a.w, y)
            }
            None => (label.width() * ls, s.game_over.label_y),
        };
        let text_w = win.map_or(label_w, |b| (b.width() * ws).max(wide).max(label_w));
        let bottom = match (win, drawn) {
            (Some(b), _) => s.game_over.winner_y + b.height() * ws,
            (None, Some(a)) => label_y + a.h,
            (None, None) => label_y + label.height() * ls,
        };
        let (w, h) = (text_w + 12.0, bottom - label_y + 10.0);
        Self {
            label,
            label_color,
            art: drawn,
            label_y,
            ls,
            ws,
            win,
            back: Rect::new(((VW - w) / 2.0).round(), label_y - 5.0, w, h),
        }
    }
}

// Fine partita animata, in frame a 60 Hz dall'inizio (vedi `draw_game_over_anim`).
/// GAME OVER: trattini della mezzeria spenti dall'alto (`NET_OFF` frame), poi racchette che si
/// accorciano (`PADS_OFF`); la scritta si scrive da `TYPE_AT`, una lettera ogni `TYPE_STEP`, chi ha
/// vinto `WIN_GAP` dopo, una lettera ogni `WIN_STEP`; alla fine lo schermo si chiude in
/// `CLOSE_FRAMES` (si stringe, riga, puntino).
const NET_OFF: f64 = 48.0;
const PADS_OFF: f64 = 12.0;
const TYPE_AT: f64 = 56.0;
const TYPE_STEP: f64 = 5.0;
const WIN_GAP: f64 = 10.0;
const WIN_STEP: f64 = 3.0;
const CLOSE_SQUASH: f64 = 8.0;
const CLOSE_LINE: f64 = 8.0;
const CLOSE_DOT: f64 = 6.0;
const CLOSE_FRAMES: f64 = CLOSE_SQUASH + CLOSE_LINE + CLOSE_DOT;
/// PERFECT: scala del timbro nei primi frame (`STAMP_HOLD` frame ciascuna; poi si posa a 1x), scossa
/// del riquadro, chi ha vinto da `STAMP_WIN`, riflesso da `GLINT_AT` ogni `GLINT_PERIOD` frame.
/// Scale intere della grafica (i suoi pixel restano tutti uguali), mai più larghe del campo.
const STAMP: [f32; 2] = [3.0, 2.0];
const STAMP_HOLD: f64 = 6.0;
const STAMP_SHAKE: [(f32, f32); 8] = [
    (3.0, 0.0),
    (-3.0, 2.0),
    (3.0, -2.0),
    (-2.0, 1.0),
    (2.0, -1.0),
    (-1.0, 0.0),
    (1.0, 0.0),
    (0.0, 0.0),
];
const STAMP_WIN: f64 = 28.0;
const GLINT_AT: f64 = 48.0;
const GLINT_PERIOD: f64 = 60.0;
/// YOU WIN: la palla arriva sulla prima lettera in `HOP_FIRST` frame, poi un salto ogni `HOP`;
/// la lettera colpita si abbassa per `HOP_PRESS` frame; finiti i salti la scritta lampeggia.
const HOP_FIRST: f64 = 14.0;
const HOP: f64 = 6.0;
const HOP_PRESS: f64 = 3.0;

/// Avversario della scalata che vince un livello (grafica del nome + WINS sotto): parte al frame
/// `OPP_AT` (come CPU WINS), lampeggia bianco per `OPP_FLASH` frame (4 bianco, 4 a colori, 4 bianco),
/// poi da `OPP_WINS_AT` scrive `WINS` una lettera ogni `OPP_WINS_STEP` frame con il cursore.
const OPP_AT: i32 = 12;
const OPP_FLASH: i32 = 12;
const OPP_WINS_AT: i32 = OPP_AT + OPP_FLASH;
const OPP_WINS_STEP: i32 = 5;
const OPP_GAP: i32 = 5;
const WINS_W: i32 = 31;
const WINS_H: i32 = 7;

/// Posizioni in pixel arcade (320x240) di nome dell'avversario (largo `nw`, alto `nh`), scritta
/// `WINS` (31x7) sotto e riquadro che li contiene (margini 6 px ai lati, 5 sopra e sotto): non si
/// disegna, lo sfondo è trasparente come in YOU WIN, ma dà l'ingombro (il test lo tiene nel campo).
/// Restituisce `(box_x, box_y, box_w, box_h, name_x, name_y, wins_x, wins_y)`.
pub(crate) fn opponent_wins_layout(nw: i32, nh: i32) -> (i32, i32, i32, i32, i32, i32, i32, i32) {
    let content_h = nh + OPP_GAP + WINS_H;
    let name_y = (240 - content_h) / 2;
    let wins_y = name_y + nh + OPP_GAP;
    let name_x = (320 - nw) / 2;
    let wins_x = (320 - WINS_W) / 2;
    let box_w = nw.max(WINS_W) + 12;
    let box_h = content_h + 10;
    let box_x = (320 - box_w) / 2;
    let box_y = name_y - 5;
    (box_x, box_y, box_w, box_h, name_x, name_y, wins_x, wins_y)
}

/// Lampo bianco d'entrata del nome dell'avversario (frame `12..15` e `20..23`, come la presentazione).
fn opponent_flash_white(age: i32) -> bool {
    let t = age - OPP_AT;
    (0..4).contains(&t) || (8..OPP_FLASH).contains(&t)
}

/// Numero di lettere di `WINS` (1..=4) visibili al frame `age` (>= `OPP_WINS_AT`).
fn opponent_wins_shown(age: i32) -> usize {
    (((age - OPP_WINS_AT) / OPP_WINS_STEP) + 1).clamp(1, 4) as usize
}

/// GAME OVER senza campo da spegnere (il continue scaduto della CHALLENGE): secondi da aggiungere al
/// tempo di `draw_game_over_anim` perché la scritta parta subito, come CPU WINS.
pub const TYPE_LEAD: f64 = (TYPE_AT - 12.0) * FRAME;

/// Secondi dall'inizio della fine partita (come `t` di `draw_game_over_anim`) da cui altre scritte
/// (i duelli vinti di fila) non disturbano la scritta `title`: con GAME OVER quando il campo è
/// spento e la scritta comincia, con PERFECT quando sotto il timbro compare chi ha vinto, senza
/// titolo subito.
pub fn extras_at(title: Option<&str>) -> f64 {
    let frames = match title {
        Some("perfect") => STAMP_WIN,
        Some(_) => NET_OFF + PADS_OFF,
        None => 0.0,
    };
    frames * FRAME
}

/// GAME OVER: quanto della mezzeria è già spento, dall'alto (0..1), a `t` secondi dall'inizio.
pub fn net_off(t: f64) -> f32 {
    (t / FRAME / NET_OFF).clamp(0.0, 1.0) as f32
}

/// GAME OVER: quanto resta delle racchette (1..0) a `t` secondi dall'inizio.
pub fn pads_left(t: f64) -> f32 {
    (1.0 - (t / FRAME - NET_OFF) / PADS_OFF).clamp(0.0, 1.0) as f32
}

/// GAME OVER: lo schermo si chiude come un vecchio televisore negli ultimi frame della fine
/// partita lunga `total` secondi (`t` dall'inizio): il nero sale e scende verso il centro lasciando
/// una fascia bordata di bianco, la fascia diventa una riga che si stringe, poi un puntino.
pub fn draw_crt_close(r: &Renderer, t: f64, total: f64) {
    let f = (t - total) / FRAME + CLOSE_FRAMES;
    if f < 0.0 {
        return;
    }
    let (w, h) = (r.world_w, r.world_h);
    let u = h / VH;
    if f < CLOSE_SQUASH {
        let band = (h * (1.0 - f / CLOSE_SQUASH) as f32).max(2.0 * u);
        let top = (h - band) / 2.0;
        draw_rectangle(0.0, 0.0, w, top, BLACK);
        draw_rectangle(0.0, top + band, w, h - top - band, BLACK);
        draw_rectangle(0.0, top, w, u, WHITE);
        draw_rectangle(0.0, top + band - u, w, u, WHITE);
        return;
    }
    draw_rectangle(0.0, 0.0, w, h, BLACK);
    let f = f - CLOSE_SQUASH;
    if f < CLOSE_LINE {
        let lw = (w * (1.0 - f / CLOSE_LINE) as f32).max(2.0 * u);
        draw_rectangle((w - lw) / 2.0, h / 2.0 - u, lw, 2.0 * u, WHITE);
    } else if f < CLOSE_LINE + CLOSE_DOT {
        draw_rectangle(w / 2.0 - u, h / 2.0 - u, 2.0 * u, 2.0 * u, WHITE);
    }
}

/// Fine partita al centro, su un riquadro nero sopra la partita, a `t` secondi dall'inizio. Con
/// `title` (`game_over`, o `perfect` quando un giocatore vince senza punti dell'avversario) quella
/// PADD 77: righe (da, a, in coordinate di disegno) del riquadro della fine partita in questo momento,
/// dove la mezzeria non si disegna: il riquadro è trasparente (si vede la città), ma la mezzeria non
/// attraversa la scritta, come in PADD dove il riquadro nero la copre. Stessi tempi di
/// `draw_game_over_anim`: niente per YOU WIN, per il nome dell'avversario + WINS e durante il timbro.
pub fn game_over_hole(
    art: &AttractArt,
    perfect_art: &PixelArt,
    r: &Renderer,
    title: Option<&str>,
    winner: Option<&str>,
    opponent: bool,
    t: f64,
) -> Option<(f32, f32)> {
    if !crate::theme::PADD77 || (opponent && title.is_none() && winner == Some("cpu_wins")) {
        return None;
    }
    let view = View::of(r);
    let o = Over::of(art, perfect_art, title, winner, WHITE);
    let f = t / FRAME;
    let perfect = title == Some("perfect") || (title.is_none() && winner == Some("perfect"));
    if title.is_none() && winner == Some("you_win") {
        return None;
    }
    let dy = if let (true, Some(_)) = (perfect, o.art) {
        let stamped = STAMP.len() as f64 * STAMP_HOLD;
        if f < stamped {
            return None;
        }
        STAMP_SHAKE.get((f - stamped) as usize).copied().unwrap_or_default().1
    } else {
        // GAME OVER o CPU WINS: dalla prima lettera
        let at = if title.is_some() { TYPE_AT } else { 12.0 };
        if f < at {
            return None;
        }
        0.0
    };
    let b = o.back;
    Some((view.to_world(0.0, b.y + dy).y, view.to_world(0.0, b.y + dy + b.h).y))
}

/// scritta in bianco e, sotto, chi ha vinto (`p1_wins`, `p2_wins`, `cpu_wins`; nessuno in singolo) nel
/// colore `winner_color`, su un riquadro largo come GAME OVER (come sul MiSTer); senza, solo chi ha
/// vinto, al posto di GAME OVER e nel colore `winner_color` (YOU WIN o PERFECT, o CPU WINS a un
/// livello perso della CHALLENGE, dove si può ancora continuare). Le animazioni:
/// - GAME OVER: dopo lo spegnimento del campo (`net_off`, `pads_left`, li fa la partita) GAME OVER e
///   chi ha vinto si scrivono con un cursore; lo schermo poi si chiude (`draw_crt_close`);
/// - PERFECT è la grafica `perfect` (con i colori dei ruoli `paint`, `titles`): si stampa a 3x e
///   2x (a scale intere, mai più larga del campo), si posa a 1x e il riquadro trema; poi ogni
///   secondo un riflesso bianco attraversa le lettere;
/// - YOU WIN, senza riquadro (sfondo trasparente, si vede la partita): la palla, larga `ball`, parte
///   da `from` (la racchetta di chi ha vinto, coordinate di disegno) e salta da una lettera
///   all'altra accendendole, poi la scritta lampeggia;
/// - nome dell'avversario + WINS (livello perso della scalata di NEXT contro la CPU, OMEGA compreso):
///   al frame 12 la grafica del nome (`opponent`) compare centrata con due lampi bianchi d'entrata,
///   poi al frame 24 `WINS` si scrive sotto lettera per lettera con il cursore;
/// - CPU WINS (fuori dalla scalata: allenamento, CLASSIC, EVO) si scrive con il cursore.
#[allow(clippy::too_many_arguments)]
pub fn draw_game_over_anim(
    art: &AttractArt,
    (perfect_art, paint): (&PixelArt, &ArtPaint),
    opponent: Option<(&PixelArt, &ArtPaint)>,
    r: &Renderer,
    title: Option<&str>,
    winner: Option<&str>,
    winner_color: Color,
    accent: Color,
    t: f64,
    (from, ball): (Vec2, f32),
) {
    let s = &art.spec;
    let view = View::of(r);
    let o = Over::of(art, perfect_art, title, winner, winner_color);
    let (white, black) = (rgb(s.colors.white), rgb(s.colors.black));
    let f = t / FRAME;
    let (ly, wy) = (s.game_over.label_y, s.game_over.winner_y);
    let (ls, ws) = (o.ls, o.ws);
    let lx = centered_x(o.label, ls);
    let perfect = title == Some("perfect") || (title.is_none() && winner == Some("perfect"));
    let hop = title.is_none() && winner == Some("you_win");
    if let (true, Some((opp_art, opp_paint))) = (title.is_none() && winner == Some("cpu_wins"), opponent) {
        let age = (f.floor() as i32).max(0);
        if age < OPP_AT {
            return;
        }
        let (nw, nh) = (opp_art.w as i32, opp_art.h as i32);
        let (_, _, _, _, nx, ny, wx, wy) = opponent_wins_layout(nw, nh);
        let p = if opponent_flash_white(age) { titles::solid(white) } else { *opp_paint };
        let c = view.to_world(nx as f32 + opp_art.w / 2.0, ny as f32 + opp_art.h / 2.0);
        r.art_centered(opp_art, 1.0, c.x, c.y, 0.0, ArtPart::Whole, &p);
        if age >= OPP_WINS_AT {
            let bm = art.bm("cpu_wins");
            let spans = letters(bm);
            let wins_spans = &spans[3..];
            let w_off = wins_spans[0].0;
            let shown = opponent_wins_shown(age).min(wins_spans.len());
            let upto = wins_spans[shown - 1].1 - w_off;
            view.bitmap_part(bm, wx as f32, wy as f32, 1.0, winner_color, Rect::new(w_off, 0.0, upto, bm.height()));
            if shown < wins_spans.len() || (age & 16) != 0 {
                view.rect(wx as f32 + upto + 2.0, wy as f32, 4.0, WINS_H as f32, white);
            }
        }
        return;
    }
    if let (true, Some(pa)) = (perfect, o.art) {
        // timbro: grande nei primi frame, centrato dove si poserà, poi il riquadro trema e si
        // accende il bordo
        let cy = o.label_y + pa.h / 2.0;
        if let Some(&times) = STAMP.get((f / STAMP_HOLD) as usize) {
            let times = times.min(((view.right - view.left) / pa.w).floor()).max(1.0);
            let c = view.to_world(VW / 2.0, cy);
            r.art_centered(pa, times, c.x, c.y, 0.0, ArtPart::Whole, paint);
            return;
        }
        let stamped = STAMP.len() as f64 * STAMP_HOLD;
        let (dx, dy) = STAMP_SHAKE.get((f - stamped) as usize).copied().unwrap_or_default();
        let b = o.back;
        // in PADD 77 niente riquadro nero: dietro al campo c'è la città, la scritta sta sopra la
        // partita come YOU WIN (in PADD il nero del riquadro e quello del campo sono uguali)
        if !crate::theme::PADD77 {
            view.rect(b.x + dx, b.y + dy, b.w, b.h, black);
        }
        if f < stamped + 5.0 {
            for (x, y, w, h) in [(0.0, 0.0, b.w, 1.0), (0.0, b.h - 1.0, b.w, 1.0), (0.0, 0.0, 1.0, b.h), (b.w - 1.0, 0.0, 1.0, b.h)] {
                view.rect(b.x + dx + x, b.y + dy + y, w, h, accent);
            }
        }
        let c = view.to_world(VW / 2.0 + dx, cy + dy);
        r.art_centered(pa, 1.0, c.x, c.y, 0.0, ArtPart::Whole, paint);
        // riflesso: una banda in diagonale, colonna per colonna della grafica, sulle lettere e
        // sul filetto (bianco, giallo e giallo scuro), non sul bordo
        if let Some(g) = titles::glint_offset(f as f32, GLINT_AT as f32, GLINT_PERIOD as f32) {
            let shine = paint[titles::WHITE_ROLE].unwrap_or(white);
            titles::draw_glint(r, pa, 1.0, c, paint, shine, g, 12.0);
        }
        if let (Some(win), true) = (o.win, f >= STAMP_WIN) {
            draw_centered(&view, win, ws, wy + dy, winner_color);
        }
        return;
    }
    if hop {
        // (senza riquadro: le lettere direttamente sopra la partita)
        let bm = o.label;
        let spans = letters(bm);
        let n = spans.len();
        // dal lato di chi ha vinto
        let start = view.world_to_view(from);
        let rtl = start.x > VW / 2.0;
        let order: Vec<usize> = if rtl { (0..n).rev().collect() } else { (0..n).collect() };
        let lit_at = |i: usize| HOP_FIRST + order.iter().position(|&j| j == i).unwrap_or(0) as f64 * HOP;
        let end = HOP_FIRST + (n.max(1) - 1) as f64 * HOP;
        let blink = f > end + 14.0 && f < end + 62.0 && ((f - end - 14.0) / 6.0) as i64 % 2 == 0;
        let dim = Color { a: 0.3, ..o.label_color };
        for (i, &(c0, c1)) in spans.iter().enumerate() {
            let since = f - lit_at(i);
            let (color, dy) = if since < 0.0 {
                (dim, 0.0)
            } else if blink {
                (if o.label_color == white { dim } else { white }, 0.0)
            } else {
                (o.label_color, if since < HOP_PRESS { 1.0 } else { 0.0 })
            };
            let src = Rect::new(c0, 0.0, c1 - c0, bm.height());
            view.bitmap_part(bm, lx + ls * c0, ly + dy, ls, color, src);
        }
        // la palla: dalla racchetta alla prima lettera, poi un salto per lettera, poi via
        let d = ball / view.k;
        let top = ly - d;
        let center = |i: usize| lx + ls * (spans[i].0 + spans[i].1) / 2.0 - d / 2.0;
        if n > 0 {
            let (bx, by) = if f < HOP_FIRST {
                let u = (f / HOP_FIRST) as f32;
                let x1 = center(order[0]);
                (start.x - d / 2.0 + (x1 - start.x + d / 2.0) * u, start.y - d / 2.0 + (top - start.y + d / 2.0) * u - 80.0 * u * (1.0 - u))
            } else if f < end {
                let j = ((f - HOP_FIRST) / HOP) as usize;
                let u = (((f - HOP_FIRST) % HOP) / HOP) as f32;
                let (xa, xb) = (center(order[j]), center(order[(j + 1).min(n - 1)]));
                (xa + (xb - xa) * u, top - 72.0 * u * (1.0 - u))
            } else {
                let k = (f - end) as f32;
                let dir = if rtl { -1.0 } else { 1.0 };
                (center(order[n - 1]) + dir * 4.0 * k, top - 6.0 * k + 0.6 * k * k)
            };
            if by < VH {
                view.rect(bx.round(), by.round(), d, d, white);
            }
        }
        return;
    }
    // GAME OVER (dopo lo spegnimento del campo) o CPU WINS (subito): si scrive con il cursore
    let at = if title.is_some() { TYPE_AT } else { 12.0 };
    if f < at {
        return;
    }
    if !crate::theme::PADD77 {
        view.rect(o.back.x, o.back.y, o.back.w, o.back.h, black);
    }
    let spans = letters(o.label);
    let shown = (((f - at) / TYPE_STEP) as usize + 1).min(spans.len());
    let upto = spans.get(shown.max(1) - 1).map_or(0.0, |s| s.1);
    view.bitmap_part(o.label, lx, ly, ls, o.label_color, Rect::new(0.0, 0.0, upto, o.label.height()));
    // il cursore: grande quanto la riga che si sta scrivendo
    let mut cursor = (lx + ls * upto + ls, ly, ls * o.label.height(), 4.0 * ls);
    let mut done = shown == spans.len();
    if let (Some(win), true) = (o.win, done) {
        let at = at + spans.len() as f64 * TYPE_STEP + WIN_GAP;
        let wl = letters(win);
        done = false;
        if f >= at {
            let shown = (((f - at) / WIN_STEP) as usize + 1).min(wl.len());
            let upto = wl.get(shown.max(1) - 1).map_or(0.0, |s| s.1);
            let wx = centered_x(win, ws);
            view.bitmap_part(win, wx, wy, ws, winner_color, Rect::new(0.0, 0.0, upto, win.height()));
            cursor = (wx + ws * upto + ws, wy, ws * win.height(), 4.0 * ws);
            done = shown == wl.len();
        }
    }
    // cursore pieno mentre scrive, poi lampeggia
    if !done || (f / 15.0) as i64 % 2 == 0 {
        view.rect(cursor.0, cursor.1, cursor.3, cursor.2, white);
    }
}

/// Scritte della demo, come nel core MiSTer: "CREDIT n" (o "FREE PLAY") in alto a sinistra, in
/// basso se `credits_bottom` (in NEXT in alto ci sono le riserve), e al centro un riquadro nero con
/// INSERT COIN o PRESS START a 1x (`text_scale`), che nella parte spenta del lampeggio mostra la modalità
/// (`mode_classic`, `mode_evo`, `mode_next`, `mode_challenge`). `frame`: frame della demo.
pub fn draw_demo_overlay(art: &AttractArt, r: &Renderer, hud: Hud, mode: &str, frame: u32, credits_bottom: bool) {
    let s = &art.spec;
    let view = View::of(r);
    let white = rgb(s.colors.white);
    let d = &s.demo;
    let parts: Vec<&str> = match hud.credits {
        None => vec!["free_play"],
        Some(n) => vec!["credit", DIGITS[n.min(9) as usize]],
    };
    let y = if credits_bottom {
        VH - d.credit_y - art.bm(parts[0]).height()
    } else {
        d.credit_y
    };
    let mut x = view.left.ceil() + d.credit_x;
    for p in parts {
        view.bitmap(art.bm(p), x, y, 1.0, white);
        x += art.bm(p).width();
    }
    let t = &s.title;
    let label = if frame % t.blink_period < t.blink_on {
        hud.label()
    } else {
        mode
    };
    let (bm, k) = (art.bm(label), text_scale(label));
    let (w, y) = (bm.width() * k, d.label_y + bm.height() * (2.0 - k) / 2.0);
    if crate::theme::PADD77 {
        // senza riquadro: un'ombra nera di un pixel; la mezzeria si interrompe (`demo_label_hole`)
        view.bitmap(bm, centered_x(bm, k) + 1.0, y + 1.0, k, BLACK);
    } else {
        view.rect(((VW - w - 12.0) / 2.0).floor(), y - 4.0, w + 12.0, bm.height() * k + 8.0, rgb(s.colors.black));
    }
    draw_centered(&view, bm, k, y, white);
}

/// PADD 77: righe (coordinate di disegno) della scritta al centro della demo di `draw_demo_overlay`,
/// a 1x o a 2x, dove la mezzeria non si disegna. In PADD c'è il riquadro nero: nessun buco.
pub fn demo_label_hole(art: &AttractArt, r: &Renderer) -> Option<(f32, f32)> {
    if !crate::theme::PADD77 {
        return None;
    }
    let view = View::of(r);
    let (y, h) = (art.spec.demo.label_y, art.bm("press_start").height());
    Some((view.to_world(0.0, y - 4.0).y, view.to_world(0.0, y + 2.0 * h + 4.0).y))
}

/// Le strisce, ferme: la sinistra arriva al bordo sinistro, la destra a quello destro.
fn draw_stripes(art: &AttractArt, view: &View, color: Color) {
    let st = &art.spec.stripes;
    for &row in &st.rows {
        view.rect(view.left, row, st.left_end - view.left, st.height, color);
        view.rect(st.right_start, row, view.right - st.right_start + 1.0, st.height, color);
    }
}

fn centered_x(bm: &Bitmap, scale: f32) -> f32 {
    ((VW - bm.width() * scale) / 2.0).round()
}

fn draw_centered(view: &View, bm: &Bitmap, scale: f32, y: f32, color: Color) {
    view.bitmap(bm, centered_x(bm, scale), y, scale, color);
}

fn centered_lit(bm: &Bitmap, scale: f32, y0: f32, x: i32, y: i32) -> bool {
    let x0 = centered_x(bm, scale) as i32;
    let s = scale as i32;
    x >= x0 && y >= y0 as i32 && bm.lit((x - x0) / s, (y - y0 as i32) / s)
}

/// "CREDIT n" (o "FREE PLAY") centrato: bitmap e posizione x di ogni pezzo.
fn credit_line(art: &AttractArt, hud: Hud) -> Vec<(&'static str, f32)> {
    let parts: Vec<&'static str> = match hud.credits {
        None => vec!["free_play"],
        Some(n) => vec!["credit", DIGITS[n.min(9) as usize]],
    };
    let total: f32 = parts.iter().map(|p| art.bm(p).width()).sum();
    let mut x = ((VW - total) / 2.0).round();
    parts
        .into_iter()
        .map(|p| {
            let x0 = x;
            x += art.bm(p).width();
            (p, x0)
        })
        .collect()
}

const DIGITS: [&str; 10] = [
    "digit_0", "digit_1", "digit_2", "digit_3", "digit_4", "digit_5", "digit_6", "digit_7", "digit_8", "digit_9",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> Spec {
        serde_json::from_str(asset_str!("attract/attract.json")).expect("attract.json")
    }

    /// Le tabelle di NEXT hanno la forma che i calcoli interi si aspettano: un valore per ogni mezzo
    /// passo di assestamento, soglie e spostamenti che chiudono a "intero", la riga che arriva alla
    /// larghezza del logo senza mai tornare indietro, le lettere una dopo l'altra prima della riga.
    #[test]
    fn next_tables_are_consistent() {
        let n = spec().next;
        let steps = (n.letter_frames / 2) as usize;
        assert_eq!((n.amp.len(), n.present.len(), n.noise.len()), (steps, steps, 256));
        assert!(n.amp.windows(2).all(|w| w[0] >= w[1]) && n.amp[steps - 1] <= 1);
        assert!(n.present.windows(2).all(|w| w[0] <= w[1]) && n.present[steps - 1] >= 240);
        assert!(n.noise.iter().all(|&v| (0..256).contains(&v)));
        assert_eq!(n.line.half.len(), n.line.frames as usize);
        assert!(n.line.half.windows(2).all(|w| w[0] <= w[1]));
        // in PADD 77 fino alle lettere del logo a colori, che comincia con le punte delle strisce
        // (LOGO_INK_X di tools/padd77/gen_attract_77.py)
        let ink = if crate::theme::PADD77 { 32 } else { 0 };
        assert_eq!(n.line.x - n.line.half[n.line.half.len() - 1], spec().logo.x as i32 + ink, "larga come il logo");
        let last_letter_starts = n.start + 3 * n.step;
        assert!(n.line.start > last_letter_starts && n.line.start < last_letter_starts + n.letter_frames);
        // il blocco delle lettere è centrato sul logo
        assert_eq!(n.x + (3 * n.pitch + NEXT_LETTER_W) / 2, n.line.x);
    }

    #[test]
    fn opponent_wins_layout_fits_all_eight_names_and_timings_match() {
        // dimensioni reali di assets/titles/titles.json: tutti i 7 avversari + OMEGA
        let sizes = [
            (58, 15),
            (44, 26),
            (80, 16),
            (46, 20),
            (86, 14),
            (50, 14),
            (77, 14),
            (80, 33),
        ];
        for (nw, nh) in sizes {
            let (bx, by, bw, bh, nx, ny, wx, wy) = opponent_wins_layout(nw, nh);
            assert!(bx >= 0 && bx + bw <= 320 && by >= 80 && by + bh <= 160);
            assert_eq!(nx, (320 - nw) / 2);
            assert_eq!(wx, 144);
            assert_eq!(wy, ny + nh + OPP_GAP);
            // il cursore dopo WINS (wx + 31 + 2 .. +4 = 177..181) resta sempre dentro il riquadro
            assert!(wx + WINS_W + 2 + 4 <= bx + bw);
        }
        // animazione d'entrata: lampi bianchi 12..15 e 20..23, poi WINS una lettera ogni 5 frame
        assert!(opponent_flash_white(12) && opponent_flash_white(15));
        assert!(!opponent_flash_white(16) && !opponent_flash_white(19));
        assert!(opponent_flash_white(20) && opponent_flash_white(23));
        assert!(!opponent_flash_white(24));
        assert_eq!(opponent_wins_shown(24), 1);
        assert_eq!(opponent_wins_shown(29), 2);
        assert_eq!(opponent_wins_shown(34), 3);
        assert_eq!(opponent_wins_shown(39), 4);
        assert_eq!(opponent_wins_shown(100), 4);
    }
}
