//! Schermata di scelta del gioco all'accensione del Deck (`--launcher FILE`): PADD o PADD 77, con i
//! titoli dei due attract uno sopra l'altro. La manopola (o su e giù) sceglie, il click (o Invio)
//! conferma; se nessuno tocca niente, dopo `WAIT` secondi parte l'ultimo gioco scelto, scritto in
//! FILE. Se si sceglie il gioco di questo eseguibile si continua qui, senza ripartire; per l'altro
//! si esce con il suo codice (`exit_code`) e lo script del Deck (`session`) lancia l'altro eseguibile.

use std::path::Path;

use macroquad::prelude::*;
use serde_json::Value;

use crate::encoder::Action;
use crate::scenes::App;
use crate::theme;

/// Secondi prima che parta da solo l'ultimo gioco scelto.
const WAIT: f64 = 5.0;
/// Righe dello schermo virtuale, come l'attract.
const VH: f32 = 240.0;
/// Larghezza dello schermo virtuale dei titoli.
const VW: f32 = 320.0;
/// Altezza di una fascia con il titolo e righe di partenza delle due fasce.
const BAND_H: f32 = 84.0;
const BAND_Y: [f32; 2] = [30.0, 126.0];
/// Luminosità della fascia non scelta.
const DIM: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Game {
    Padd,
    Padd77,
}

impl Game {
    const ALL: [Game; 2] = [Game::Padd, Game::Padd77];

    fn name(self) -> &'static str {
        match self {
            Game::Padd => "PADD",
            Game::Padd77 => "PADD 77",
        }
    }

    /// Nome nel file della scelta.
    fn key(self) -> &'static str {
        match self {
            Game::Padd => "padd",
            Game::Padd77 => "padd77",
        }
    }

    /// Il gioco di questo eseguibile.
    pub fn this() -> Self {
        if theme::PADD77 { Game::Padd77 } else { Game::Padd }
    }

    /// Codice d'uscita con cui si chiede allo script di lanciare questo gioco.
    pub fn exit_code(self) -> i32 {
        match self {
            Game::Padd => 70,
            Game::Padd77 => 77,
        }
    }
}

/// Il titolo di un gioco: fondo, strisce e logo del suo attract.
struct Title {
    background: Color,
    stripe: Color,
    /// colore del logo: nero in PADD, bianco (i suoi colori) in PADD 77
    tint: Color,
    logo: Texture2D,
    logo_x: f32,
    logo_y: f32,
    rows: Vec<f32>,
    stripe_h: f32,
    left_end: f32,
    right_start: f32,
}

fn rgb(v: &Value) -> Color {
    let c = |i: usize| v[i].as_u64().unwrap_or(0) as u8;
    Color::from_rgba(c(0), c(1), c(2), 255)
}

impl Title {
    fn load(spec: &str, png: &[u8], padd77: bool) -> Self {
        let s: Value = serde_json::from_str(spec).expect("attract.json incluso");
        let image = Image::from_file_with_format(png, Some(ImageFormat::Png)).expect("logo PNG incluso");
        let logo = Texture2D::from_image(&image);
        logo.set_filter(FilterMode::Nearest);
        let f = |v: &Value| v.as_f64().unwrap_or(0.0) as f32;
        let st = &s["stripes"];
        Self {
            background: rgb(&s["colors"]["yellow"]),
            stripe: if padd77 { rgb(&s["title77"]["stripe"]) } else { BLACK },
            tint: if padd77 { WHITE } else { BLACK },
            logo,
            logo_x: f(&s["logo"]["x"]),
            logo_y: f(&s["logo"]["y"]),
            rows: st["rows"].as_array().map(|r| r.iter().map(f).collect()).unwrap_or_default(),
            stripe_h: f(&st["height"]),
            left_end: f(&st["left_end"]),
            right_start: f(&st["right_start"]),
        }
    }
}

/// Lo schermo virtuale 320x240 ingrandito sul campo, intorno al suo centro (come nell'attract).
struct View {
    k: f32,
    cx: f32,
    left: f32,
    right: f32,
}

impl View {
    fn of(app: &App) -> Self {
        let r = &app.renderer;
        let k = r.world_h / VH;
        let half = r.world_w / 2.0 / k;
        Self {
            k,
            cx: r.world_w / 2.0,
            left: VW / 2.0 - half,
            right: VW / 2.0 + half,
        }
    }

    fn x(&self, x: f32) -> f32 {
        self.cx + (x - VW / 2.0) * self.k
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        draw_rectangle(self.x(x), y * self.k, w * self.k, h * self.k, color);
    }
}

/// Mostra la scelta finché non si conferma (o finisce l'attesa) e restituisce il gioco scelto,
/// salvato in `file` per la volta dopo.
pub async fn run(app: &mut App, file: &Path) -> Game {
    let titles = titles();
    let last = std::fs::read_to_string(file).unwrap_or_default();
    let mut selected = Game::ALL.iter().position(|g| g.key() == last.trim()).unwrap_or(0);
    let start = get_time();
    // il conto alla rovescia si ferma al primo comando: da lì si aspetta la conferma
    let mut waiting = true;
    let mut knobs_ready = false;
    loop {
        let mouse = app.mouse.frame(app.mouse_mice());
        let events = app.encoders.as_mut().map(|e| e.poll(get_time(), mouse)).unwrap_or_default();
        if let Some(enc) = &mut app.encoders
            && !std::mem::replace(&mut knobs_ready, true)
        {
            enc.configure(0, 1, 1, selected as i32);
        }
        let mut confirm = false;
        let mut moved = None;
        for e in &events {
            match e.action {
                Action::Rotate(v) => moved = Some(v.clamp(0, 1) as usize),
                Action::Click => confirm = true,
                _ => {}
            }
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            moved = Some(0);
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            moved = Some(1);
        }
        confirm |= [KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space].iter().any(|&k| is_key_pressed(k));
        if let Some(i) = moved {
            waiting = false;
            if i != selected {
                selected = i;
                // tutte e due le manopole ripartono dalla voce nuova
                knobs_ready = false;
                app.play(paddws_core::Event::Hit);
            }
        }
        let left = WAIT - (get_time() - start);
        if confirm || (waiting && left <= 0.0) {
            let game = Game::ALL[selected];
            if last.trim() != game.key() {
                let _ = std::fs::write(file, game.key());
            }
            return game;
        }

        app.renderer.update_layout(&app.cfg.crt_effects);
        app.renderer.begin();
        draw(app, &titles, selected, waiting.then_some(left));
        app.renderer.end(app.cfg.game.white_level);
        next_frame().await;
    }
}

/// Per il giro delle schermate: la scelta con `selected` evidenziato e il conto alla rovescia.
pub fn draw_shot(app: &App, selected: usize) {
    draw(app, &titles(), selected, Some(4.2));
}

/// I titoli dei due giochi, nell'ordine di `Game::ALL`.
fn titles() -> [Title; 2] {
    [
        Title::load(
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/attract/attract.json")),
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/attract/logo.png")),
            false,
        ),
        Title::load(
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/padd77/attract/attract.json")),
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/padd77/attract/logo.png")),
            true,
        ),
    ]
}

fn draw(app: &App, titles: &[Title; 2], selected: usize, left: Option<f64>) {
    let r = &app.renderer;
    let v = View::of(app);
    let white = App::color(app.cfg.colors.white);
    r.fill(BLACK);
    let text = |s: &str, y: f32| r.text_centered(s, &app.assets.font_text, r.text_1x(), v.cx, y * v.k, 0.0, white);
    text("SELECT GAME", 15.0);
    for (i, (t, &y0)) in titles.iter().zip(&BAND_Y).enumerate() {
        // la fascia con il titolo dell'attract, il logo al centro; quella non scelta più scura
        let k = if i == selected { 1.0 } else { DIM };
        let dim = |c: Color| Color::new(c.r * k, c.g * k, c.b * k, c.a);
        let dy = y0 + (BAND_H - t.logo.height()) / 2.0 - t.logo_y;
        v.rect(v.left, y0, v.right - v.left, BAND_H, dim(t.background));
        for &row in &t.rows {
            v.rect(v.left, row + dy, t.left_end - v.left, t.stripe_h, dim(t.stripe));
            v.rect(t.right_start, row + dy, v.right - t.right_start, t.stripe_h, dim(t.stripe));
        }
        draw_texture_ex(
            &t.logo,
            v.x(t.logo_x),
            (t.logo_y + dy) * v.k,
            dim(t.tint),
            DrawTextureParams {
                dest_size: Some(vec2(t.logo.width() * v.k, t.logo.height() * v.k)),
                ..Default::default()
            },
        );
        if i == selected {
            // bordi bianchi sopra e sotto la fascia scelta
            v.rect(v.left, y0 - 3.0, v.right - v.left, 2.0, white);
            v.rect(v.left, y0 + BAND_H + 1.0, v.right - v.left, 2.0, white);
        }
    }
    let footer = match left {
        Some(s) => format!("{} STARTS IN {}", Game::ALL[selected].name(), s.ceil().max(1.0) as u32),
        None => "PRESS TO PLAY".into(),
    };
    text(&footer, 226.0);
}
