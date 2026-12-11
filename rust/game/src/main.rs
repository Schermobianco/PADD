// PADD - versione nativa Rust (Windows, Linux, Raspberry Pi).
//
// Non è la radice del crate: la includono main_padd.rs (PADD) e main_padd77.rs (PADD 77), che
// hanno gli attributi della radice. Le macro delle grafiche (`asset_bytes!`, `asset_str!`) sono in
// `theme`, dichiarato per primo perché le vedano tutti i moduli.

#[macro_use]
mod theme;

mod arcade_ui;
mod attract;
mod backdrop;
mod challenge_ui;
mod config;
mod encoder;
mod ending_ui;
mod flags;
mod gamepad;
mod gesture;
mod space;
mod stands;
#[cfg(feature = "padd77")]
mod stands77;
mod story;
mod input;
mod jukebox;
mod launcher;
mod laser;
mod mouse;
mod moves_ui;
mod multimouse;
mod music;
mod next_ui;
mod online;
mod online_ui;
mod paddle_ui;
mod platform;
mod portraits;
mod prof;
mod render;
mod scenes;
mod scope;
mod ships;
mod titles;
mod touch;

/// Pixel RGBA dell'icona della finestra `name`: in PADD quelle di rust/game/icon, in PADD 77 quelle
/// del tema (`icons/` delle grafiche, con il ripiego su queste in build.rs).
#[cfg(not(feature = "padd77"))]
macro_rules! window_icon {
    ($name:literal) => {
        include_bytes!(concat!("../icon/", $name))
    };
}
#[cfg(feature = "padd77")]
macro_rules! window_icon {
    ($name:literal) => {
        asset_bytes!(concat!("icons/", $name))
    };
}

use std::path::PathBuf;
use std::time::Duration;

use macroquad::prelude::*;
use paddws_core::Params;

use crate::attract::{Attract, AttractArt};
use crate::config::Config;
use crate::moves_ui::{Device, HowTo};
use crate::next_ui::Pick;
use crate::paddle_ui::PaddlePick;
use crate::platform::Instant;
use crate::render::{GameFont, Renderer};
use crate::scenes::{App, Assets, Demo, DemoMode, Menu, Page, Play, Scene};

/// Sui portatili con due GPU chiede ai driver NVIDIA di usare quella dedicata
/// (il simbolo viene esportato dall'eseguibile, vedi build.rs).
#[cfg(windows)]
#[unsafe(no_mangle)]
#[used]
pub static NvOptimusEnablement: u32 = 1;

/// Stessa richiesta per i driver AMD.
#[cfg(windows)]
#[unsafe(no_mangle)]
#[used]
pub static AmdPowerXpressRequestHighPerformance: u32 = 1;

const USAGE: &str = "\
Uso: padd [opzioni]
  --config FILE           file di configurazione (default: padd_config.json, in PADD 77 padd77_config.json)
  --fullscreen | --windowed
  --crt | --no-crt        filtro CRT
  --width N               larghezza del campo (0 = proporzioni del monitor)
  --height N              altezza del campo (es. --width 320 --height 240: risoluzione del core MiSTer)
  --launcher FILE         all'avvio la scelta tra PADD e PADD 77 (Deck); FILE tiene l'ultima scelta.
                          Per l'altro gioco esce con il suo codice: 70 PADD, 77 PADD 77 (nel
                          browser la scelta c'è sempre, se l'indirizzo non ha ?go)
  --version
Verifica:
  --screenshot-tour DIR   salva una schermata di ogni scena ed esce
  --bench SECONDI         gioca da solo per N secondi e stampa le statistiche dei frame, con i
                          tempi per fase; con --level N (o --omega) CPU contro l'avversario del
                          livello N, con il suo sfondo (e le tribune, se sono accese)
  --paddle-gallery DIR    salva un'immagine di ogni tipo di racchetta (per il README) ed esce
Scorciatoie di prova (la configurazione non cambia):
  --level N               la scalata NEXT dal livello N (1-7), come se fosse fatta tutta da lì
                          (battuto il GUARDIAN a HARD o EXPERT arriva OMEGA)
  --omega                 dritto all'allarme di OMEGA, come dopo il GUARDIAN
  --ending NOME           dritto al finale della scalata con il personaggio NOME (arcade, titan,
                          hammer, twist, blaster, rush, guardian); con --omega quello dopo OMEGA battuto
  --jukebox               dritto al JUKEBOX";

#[derive(Default)]
struct Args {
    config: Option<PathBuf>,
    fullscreen: Option<bool>,
    crt: Option<bool>,
    width: Option<u32>,
    height: Option<u32>,
    screenshot_tour: Option<PathBuf>,
    bench: Option<f64>,
    paddle_gallery: Option<PathBuf>,
    /// scelta del gioco all'avvio (Deck), con il file dell'ultima scelta
    launcher: Option<PathBuf>,
    /// scorciatoie di prova: scalata da un livello (da 1), OMEGA, JUKEBOX
    level: Option<usize>,
    omega: bool,
    jukebox: bool,
    /// dritto al finale con questo personaggio (con `omega`: dopo OMEGA battuto)
    ending: Option<paddws_core::PaddleKind>,
}

fn parse_args() -> Args {
    let mut args = Args::default();
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = || {
            it.next()
                .unwrap_or_else(|| exit_with(&format!("{arg} richiede un valore")))
        };
        match arg.as_str() {
            "--config" => args.config = Some(value().into()),
            "--fullscreen" => args.fullscreen = Some(true),
            "--windowed" => args.fullscreen = Some(false),
            "--crt" => args.crt = Some(true),
            "--no-crt" => args.crt = Some(false),
            "--width" => args.width = value().parse().ok(),
            "--height" => args.height = value().parse().ok(),
            "--screenshot-tour" => args.screenshot_tour = Some(value().into()),
            "--bench" => args.bench = value().parse().ok(),
            "--paddle-gallery" => args.paddle_gallery = Some(value().into()),
            "--launcher" => args.launcher = Some(value().into()),
            "--level" => {
                let n: usize = value().parse().unwrap_or(0);
                if !(1..=paddws_core::challenge::LEVELS).contains(&n) {
                    exit_with("--level: da 1 a 7");
                }
                args.level = Some(n);
            }
            "--omega" => args.omega = true,
            "--ending" => {
                let name = value().to_uppercase();
                let kind = paddws_core::PaddleKind::ALL.into_iter().find(|k| k.name() == name);
                args.ending = Some(kind.unwrap_or_else(|| {
                    exit_with("--ending: arcade, titan, hammer, twist, blaster, rush o guardian")
                }));
            }
            "--jukebox" => args.jukebox = true,
            "--version" => {
                println!("{} {}", if theme::PADD77 { "padd77" } else { "padd" }, env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            other => exit_with(&format!("Opzione sconosciuta: {other}\n{USAGE}")),
        }
    }
    args
}

fn exit_with(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(2);
}

fn main() {
    platform::startup_mark("main");
    let args = parse_args();
    let config_path = args.config.clone().unwrap_or_else(config::default_path);
    let mut cfg = config::load(&config_path);
    platform::startup_mark("configurazione");
    if let Some(f) = args.fullscreen {
        cfg.game.fullscreen = f;
    }
    if let Some(c) = args.crt {
        cfg.crt_effects.enabled = c;
    }
    if let Some(w) = args.width {
        cfg.resolution.width = w;
    }
    if let Some(h) = args.height {
        cfg.resolution.height = h;
    }
    if cfg.resolution.width == 0 {
        let (sw, sh) = platform::monitor_size().unwrap_or((16, 9));
        cfg.resolution.width = config::auto_width(cfg.resolution.height, sw, sh);
    }
    println!(
        "{} {} - campo {}x{}",
        theme::NAME,
        env!("CARGO_PKG_VERSION"),
        cfg.resolution.width,
        cfg.resolution.height
    );

    let conf = Conf {
        window_title: cfg.game.game_name.clone(),
        window_width: cfg.resolution.width as i32,
        window_height: cfg.resolution.height as i32,
        high_dpi: true,
        fullscreen: cfg.game.fullscreen,
        window_resizable: cfg.game.title_bar,
        sample_count: 1,
        // icona della finestra (barra del titolo, barra delle applicazioni, Alt+Tab)
        // (PADD 77: assets/padd77/icons/icon_*.rgba, finché non ci sono quelle di PADD)
        icon: Some(macroquad::miniquad::conf::Icon {
            small: *window_icon!("icon_16.rgba"),
            medium: *window_icon!("icon_32.rgba"),
            big: *window_icon!("icon_64.rgba"),
        }),
        platform: macroquad::miniquad::conf::Platform {
            swap_interval: Some(if cfg.game.vsync { 1 } else { 0 }),
            // con PADDWS_WAYLAND (il Deck, sotto cage) direttamente Wayland, senza Xwayland:
            // un avvio di Mesa in meno; altrove resta X11, il backend più collaudato di miniquad
            linux_backend: if std::env::var_os("PADDWS_WAYLAND").is_some() {
                macroquad::miniquad::conf::LinuxBackend::WaylandWithX11Fallback
            } else {
                macroquad::miniquad::conf::LinuxBackend::X11Only
            },
            ..Default::default()
        },
    };
    macroquad::Window::from_config(conf, run(args, cfg, config_path));
}

fn load_assets() -> Assets {
    Assets {
        // Press Start 2P, disegnato su una griglia di 8x8 pixel: vedi `render::PixelFont`
        font_text: GameFont::pixel_from_bytes(asset_bytes!("fonts/PressStart2P-Regular.ttf"), 8),
        font_score: GameFont::from_bytes(asset_bytes!("fonts/pong-score.ttf")),
        // titoli disegnati a pixel: vedi `titles`
        titles: titles::Titles::load(),
        // ritratti della scelta della racchetta: vedi `portraits`
        portraits: portraits::Portraits::load(),
        // testi e illustrazioni della storia: vedi `story`
        story: story::Story::load(),
        // bandiere dei giocatori della partita online: vedi `flags`
        flags: flags::Flags::load(),
    }
}

/// Nome della GPU in uso, per il log (sui portatili ibridi dice se si usa quella dedicata).
fn gl_renderer() -> String {
    const GL_RENDERER: u32 = 0x1F01;
    let ptr = unsafe { macroquad::miniquad::gl::glGetString(GL_RENDERER) };
    if ptr.is_null() {
        return "?".into();
    }
    unsafe { std::ffi::CStr::from_ptr(ptr as *const std::ffi::c_char) }
        .to_string_lossy()
        .into_owned()
}

async fn run(args: Args, mut cfg: Config, config_path: PathBuf) {
    platform::startup_mark("finestra e GL");
    println!("GPU: {}", gl_renderer());
    if platform::WEB {
        // nel browser il campo prende le proporzioni della tela (vedi anche il ciclo qui sotto)
        cfg.resolution.width = config::web_field_width(cfg.resolution.height, screen_width(), screen_height());
    }
    touch::init();
    platform::boost_priority();
    show_mouse(false);
    let assets = load_assets();
    platform::startup_mark("font");
    // nell'ordine dei campi di App, per misurare i tempi dell'avvio
    let renderer = Renderer::new(cfg.resolution.width, cfg.resolution.height, cfg.game.keep_aspect);
    platform::startup_mark("renderer");
    let scores = challenge_ui::load_scores(&config_path);
    let attract = AttractArt::load();
    platform::startup_mark("attract");
    let encoders = App::open_encoders(&cfg);
    platform::startup_mark("encoder");
    let pads = gamepad::Pads::open();
    platform::startup_mark("gamepad");
    let sid_music = music::SidMusic::start(
        config::volume_gain(cfg.game.music_volume),
        config::volume_gain(cfg.game.effects_volume),
    );
    platform::startup_mark("musica SID");
    let mut app = App {
        params: Params::new(&cfg.tuning()),
        renderer,
        on_raspberry: platform::is_raspberry_pi(),
        quit: false,
        players: 2,
        cpu: false,
        evo: false,
        next: false,
        loadout: [[
            paddws_core::Bonus::Smash,
            paddws_core::Bonus::Teleport,
            paddws_core::Bonus::Slow,
        ]; 2],
        paddles: [None; 2],
        opponent: None,
        run: None,
        scores,
        seed: platform::clock_seed(),
        assets,
        attract,
        credits: 0,
        duel_start: false,
        touch: false,
        encoders,
        knob_events: Vec::new(),
        mouse: mouse::Spinner::default(),
        pads,
        pad_used: false,
        music: None,
        sid_music,
        egg: false,
        story_turn: false,
        suspended: None,
        online: None,
        net_country: String::new(),
        config_path,
        cfg,
    };
    // GAME TYPE e PLAYERS dell'ultima volta (anche per la demo dell'attract)
    app.load_mode();

    // verifiche automatiche: la finestra non si vede e non prende il fuoco
    if args.paddle_gallery.is_some() || args.screenshot_tour.is_some() {
        platform::hide_test_window();
    }

    if let Some(dir) = &args.paddle_gallery {
        let _ = std::fs::create_dir_all(dir);
        for kind in paddws_core::PaddleKind::ALL {
            for _ in 0..3 {
                app.renderer.update_layout(&app.cfg.crt_effects);
                app.renderer.begin();
                paddle_ui::draw_gallery(&app, kind, 3.0);
                app.renderer.end(app.cfg.game.white_level);
                next_frame().await;
            }
            app.renderer.begin();
            paddle_ui::draw_gallery(&app, kind, 3.0);
            app.renderer.end(app.cfg.game.white_level);
            let path = dir.join(format!("paddle_{}.png", kind.name().to_lowercase()));
            get_screen_data().export_png(&path.to_string_lossy());
            println!("{}", path.display());
            next_frame().await;
        }
        return;
    }

    if let Some(dir) = &args.screenshot_tour {
        screenshot_tour(&mut app, dir).await;
        return;
    }

    let mut scene = Scene::Attract(Attract::new(&app.attract, app.cfg.game.self_test));
    let mut pacer = Pacer::new(app.cfg.game.vsync, app.cfg.game.fps);
    let mut bench: Option<(Instant, f64, Vec<f64>)> = None;
    // la partita del banco: l'avversario del livello (da 0) o, senza, EVO a due giocatori
    let bench_level = args.omega.then_some(paddws_core::challenge::OMEGA_LEVEL).or(args.level.map(|n| n - 1));
    let mut bench_frames = 0usize;
    let mut first_frame = true;
    // scorciatoie di prova
    if let Some(kind) = args.ending {
        // il finale come battuto il GUARDIAN 5 a 2 con la racchetta `kind` (con --omega: OMEGA battuto)
        app.next = true;
        app.paddles = [Some(kind), None];
        let mut run = challenge_ui::Run::new();
        run.level = paddws_core::challenge::LEVELS - 1;
        run.score = 100_000;
        run.omega_won = args.omega;
        app.run = Some(run);
        scene = Scene::Ending(ending_ui::Ending::new(&mut app, 2));
    } else if let Some(n) = args.level {
        // la scalata da quel livello, come fatta tutta da lì: si sceglie la racchetta
        app.next = true;
        let mut run = challenge_ui::Run::new();
        run.level = n - 1;
        app.run = Some(run);
        scene = Scene::Paddles(PaddlePick::new(&app));
    } else if args.omega {
        // l'allarme come dopo il GUARDIAN battuto 5 a 2, con la racchetta ARCADE
        app.next = true;
        app.paddles = [Some(paddws_core::PaddleKind::Arcade), None];
        let mut run = challenge_ui::Run::new();
        run.level = paddws_core::challenge::LEVELS - 1;
        run.score = 100_000;
        app.run = Some(run);
        scene = Scene::Warning(challenge_ui::Warning::new(&mut app, 2));
    } else if args.jukebox {
        scene = Scene::Jukebox(jukebox::Jukebox::new());
    }
    // aperto da un link con il codice di una stanza (`?room=`): si entra subito
    if online::available() && online::linked_code().is_some() {
        scene = Scene::Online(online_ui::Lobby::new(&mut app));
    }
    if let Some(secs) = args.bench {
        scene = Scene::Game(Box::new(Play::bench(&mut app, bench_level)));
        bench = Some((Instant::now(), secs, Vec::new()));
        prof::enable();
        if std::env::var_os("PADDWS_PROF_GPU").is_some() {
            prof::enable_gpu();
        }
    }

    // Deck e browser: prima la scelta del gioco; per l'altro gioco sul Deck si esce e lo lancia lo
    // script del Deck, nel browser si apre la sua pagina
    if let Some(memory) = launcher::Memory::at_start(args.launcher.as_deref()) {
        let game = launcher::run(&mut app, &memory).await;
        launcher::start(game).await;
    }
    let mut fps = FpsMeter::default();
    loop {
        let frame_start = Instant::now();
        let time = pacer.begin_frame();
        let dt = time.sim;
        fps.add(time.raw);
        if let Some((start, secs, frames)) = &mut bench {
            frames.push(time.raw);
            let elapsed = start.elapsed().as_secs_f64();
            // come in `print_frame_stats`, i primi 2 secondi non contano
            if elapsed < 2.0 {
                prof::reset();
                bench_frames = 0;
            } else {
                bench_frames += 1;
            }
            if elapsed >= *secs {
                print_frame_stats(frames, pacer.refresh);
                println!("{} gpu_sync={}", prof::report(bench_frames), pacer.gpu_sync);
                break;
            }
            // la partita del banco non finisce: se la scena cambia se ne comincia un'altra
            if !matches!(scene, Scene::Game(_)) {
                scene = Scene::Game(Box::new(Play::bench(&mut app, bench_level)));
            }
        }

        if is_key_pressed(KeyCode::F11) {
            app.toggle_fullscreen();
            pacer.remeasure();
        }
        if is_key_pressed(KeyCode::C) && !scene.uses_bonus_keys() {
            app.toggle_crt();
        }
        prof::time("input", || {
            // encoder del cabinato o mouse come spinner: eventi del frame per la scena
            let mouse = app.mouse.frame(app.mouse_mice());
            // giocatori di fronte (il Deck): la manopola del giocatore 2 al contrario nelle scelte
            if let Some(enc) = &mut app.encoders {
                enc.set_facing(!app.cfg.game.scores_upright);
            }
            app.knob_events = app.encoders.as_mut().map(|e| e.poll(get_time(), mouse)).unwrap_or_default();
            // si gioca con il touch (non con il mouse): niente scritte dei tasti, comandi da toccare
            app.touch |= !touches().is_empty();
            touch::poll(&app.renderer);
        });
        // gamepad: i loro comandi come tasti per la scena, e quale controllo si è usato per ultimo
        app.pads.poll(get_time());
        input::set_pads(&app.pads, &scene.pad_keys(&app));
        if app.pads.any_pressed() {
            app.pad_used = true;
        } else if !get_keys_pressed().is_empty() || !touches().is_empty() || !app.knob_events.is_empty() {
            app.pad_used = false;
        }
        // telefono in verticale: il gioco si ferma finché non lo si ruota
        let portrait = touch::portrait();
        // nel browser, finché si è nell'attract, il campo segue la tela: quando si ruota il
        // telefono (la pagina aperta in verticale) o Safari mostra o nasconde le sue barre, prende
        // le nuove proporzioni e l'attract riparte; in partita e nei menu resta com'è
        if platform::WEB && !portrait && matches!(scene, Scene::Attract(_)) {
            let width = config::web_field_width(app.cfg.resolution.height, screen_width(), screen_height());
            if width != app.cfg.resolution.width {
                app.set_field_width(width);
                scene = Scene::Attract(Attract::new(&app.attract, false));
            }
        }
        // partita online: stato del collegamento e messaggi dell'altro; se la stanza finisce
        // (l'altro se ne va, il collegamento cade) si dice perché, da qualsiasi scena
        if app.online.is_some() {
            online::pump(&mut app);
            if let Some(fault) = app.online.as_ref().and_then(|room| room.fault()) {
                online::leave(&mut app);
                // chi cercava una partita e ha trovato la stanza già piena ne cerca un'altra
                scene = Scene::Online(match scene {
                    Scene::Online(lobby) => lobby.failed(&mut app, fault),
                    _ => online_ui::Lobby::fault(fault),
                });
            }
        }
        if !portrait && let Some(next) = prof::time("update", || scene.update(&mut app, dt)) {
            // una partita lasciata per il menu resta da riprendere (RESUME)
            if let Scene::Game(play) = std::mem::replace(&mut scene, next)
                && play.suspend
            {
                app.suspended = Some(play);
            }
        }
        // fuori dalle scene della partita online la stanza si lascia
        if app.online.is_some() && !scene.online() {
            online::leave(&mut app);
        }
        let music = scene.music(&app);
        app.set_music(music);
        app.set_tempo(scene.tempo(&app));
        app.sid_music.set_scope(scene.uses_scope());
        if app.quit {
            break;
        }

        prof::time("draw", || {
            app.renderer.update_layout(&app.cfg.crt_effects);
            if !portrait {
                scene.prepare(&app);
            }
            app.renderer.begin();
            if portrait {
                draw_rotate(&app);
            } else {
                scene.draw(&app);
            }
            if app.cfg.game.show_fps {
                fps.draw(&app);
            }
            prof::time("end", || app.renderer.end(app.cfg.game.white_level));
        });

        pacer.wait();
        let present = Instant::now();
        next_frame().await;
        prof::add("present", present.elapsed().as_secs_f64());
        if first_frame {
            platform::startup_mark("primo fotogramma");
            first_frame = false;
        }
        prof::time("gpu_finish", || pacer.after_present());
        // tutto il giro (con `--bench`): quello che manca alle voci sopra è fuori dalle misure
        prof::add("loop", frame_start.elapsed().as_secs_f64());
    }
}

/// Contatore dei frame (menu VIDEO, FPS): frame al secondo e frame più lungo, misurati sul tempo
/// reale tra un frame e l'altro e aggiornati due volte al secondo.
#[derive(Default)]
struct FpsMeter {
    frames: u32,
    time: f64,
    worst: f64,
    /// ultimo valore mostrato: frame al secondo e frame più lungo in millisecondi
    shown: Option<(u32, u32)>,
}

impl FpsMeter {
    fn add(&mut self, dt: f64) {
        if dt <= 0.0 {
            return;
        }
        self.frames += 1;
        self.time += dt;
        self.worst = self.worst.max(dt);
        if self.time >= 0.5 {
            let shown = ((self.frames as f64 / self.time).round() as u32, (self.worst * 1000.0).round() as u32);
            *self = Self {
                shown: Some(shown),
                ..Default::default()
            };
        }
    }

    /// In basso al centro, su una targa nera, sopra tutto quello che c'è nel campo.
    fn draw(&self, app: &App) {
        let Some((fps, worst)) = self.shown else { return };
        let r = &app.renderer;
        let (w, h, s) = (r.world_w, r.world_h, app.scale());
        let text = format!("{fps} FPS  MAX {worst} MS");
        let half = r.text_width(&text, &app.assets.font_text, r.text_1x()) / 2.0 + 2.0 * s;
        let cy = h - 8.0 * s;
        draw_rectangle(w / 2.0 - half, cy - 6.0 * s, 2.0 * half, 12.0 * s, BLACK);
        let white = App::color(app.cfg.colors.white);
        r.text_centered(&text, &app.assets.font_text, r.text_1x(), w / 2.0, cy, 0.0, white);
    }
}

/// Schermo in verticale: si chiede di ruotare il dispositivo (il campo è sempre orizzontale).
fn draw_rotate(app: &App) {
    let r = &app.renderer;
    let (w, h, s) = (r.world_w, r.world_h, app.scale());
    let white = App::color(app.cfg.colors.white);
    r.fill(BLACK);
    r.text_centered(
        "ROTATE",
        &app.assets.font_text,
        r.text_1x(),
        w / 2.0,
        h / 2.0 - 14.0 * s,
        0.0,
        white,
    );
    r.text_centered(
        "THE DEVICE",
        &app.assets.font_text,
        r.text_1x(),
        w / 2.0,
        h / 2.0 + 14.0 * s,
        0.0,
        white,
    );
}

/// Schermate di verifica di ogni scena, salvate in `dir`.
async fn screenshot_tour(app: &mut App, dir: &std::path::Path) {
    let _ = std::fs::create_dir_all(dir);
    let suffix = if app.cfg.crt_effects.enabled { "_crt" } else { "" };
    // la scelta del gioco del Deck (--launcher), con l'uno e con l'altro evidenziato
    for selected in 0..2 {
        for _ in 0..3 {
            app.renderer.update_layout(&app.cfg.crt_effects);
            app.renderer.begin();
            launcher::draw_shot(app, selected);
            app.renderer.end(app.cfg.game.white_level);
            next_frame().await;
        }
        app.renderer.begin();
        launcher::draw_shot(app, selected);
        app.renderer.end(app.cfg.game.white_level);
        let path = dir.join(format!("0_launcher_{selected}{suffix}.png"));
        get_screen_data().export_png(&path.to_string_lossy());
        println!("{}", path.display());
        next_frame().await;
    }
    type MakeScene = fn(&mut App) -> Scene;
    // l'attract viene portato al frame voluto; il ciclo qui sotto aggiunge altri 30 frame
    fn attract_at(app: &mut App, self_test: bool, frames: u32) -> Scene {
        let mut a = Attract::new(&app.attract, self_test);
        let mut sounds = Vec::new();
        for _ in 0..frames {
            a.step(&app.attract, &app.renderer, app.hud(), &mut sounds);
        }
        Scene::Attract(a)
    }
    // demo dell'attract di una modalità, portata a un frame con il nome della modalità (il ciclo
    // qui sotto aggiunge altri 30 frame)
    fn demo_at(app: &mut App, mode: DemoMode) -> Scene {
        let mut scene = Scene::Demo(Box::new(Demo::of(app, mode)));
        for _ in 0..615 {
            if let Some(next) = scene.update(app, 1.0 / 60.0) {
                scene = next;
            }
        }
        scene
    }
    // partita NEXT con questi tipi di racchetta
    fn kinds(app: &mut App, kinds: [paddws_core::PaddleKind; 2]) -> Scene {
        app.players = 2;
        app.next = true;
        app.paddles = kinds.map(Some);
        let mut play = Play::new(app);
        play.skip_countdown();
        play.fill_kinds_demo();
        app.next = false;
        app.paddles = [None; 2];
        Scene::Game(Box::new(play))
    }
    // come `kinds`, con gli effetti delle racchette (sparo, colpo potente, corso del muro che si
    // rompe) a `at` secondi dopo i 30 frame del ciclo qui sotto
    fn kinds_fx(app: &mut App, pair: [paddws_core::PaddleKind; 2], at: f32) -> Scene {
        let mut scene = kinds(app, pair);
        if let Scene::Game(play) = &mut scene {
            play.show_paddle_fx(at - 0.5);
        }
        scene
    }
    // partita NEXT con questi tipi di racchetta nel conto alla rovescia, dopo i 30 frame del ciclo
    // qui sotto (il GUARDIAN costruisce il muro)
    fn kinds_countdown(app: &mut App, pair: [paddws_core::PaddleKind; 2]) -> Scene {
        app.players = 2;
        app.next = true;
        app.paddles = pair.map(Some);
        let mut play = Play::new(app);
        play.fill_kinds_demo();
        app.next = false;
        app.paddles = [None; 2];
        Scene::Game(Box::new(play))
    }
    // scalata di NEXT al livello `level` (da 0), con una partita a metà
    fn challenge(app: &mut App, level: usize) {
        app.players = 2;
        app.cpu = true;
        app.next = true;
        app.opponent = None;
        app.paddles = [Some(paddws_core::PaddleKind::Arcade), None];
        let mut run = challenge_ui::Run::new();
        run.level = level;
        run.score = 8_750;
        app.run = Some(run);
    }
    // HOW TO PLAY delle mosse speciali con il controllo `device` (None: quello in uso), all'istante
    // `at` dell'animazione dopo i 30 frame del ciclo qui sotto
    fn howto(app: &mut App, device: Option<Device>, at: f64) -> Scene {
        app.run = None;
        app.players = 2;
        app.cpu = false;
        app.next = true;
        let mut howto = HowTo::new(app);
        howto.skip_to(at - 0.5);
        if let Some(device) = device {
            howto.show_device(device);
        }
        Scene::HowTo(howto)
    }
    // finale della CHALLENGE, alla parte `part` più `at` secondi dopo i 30 frame del ciclo qui sotto
    fn ending(app: &mut App, part: ending_ui::Part, at: f64) -> Scene {
        challenge(app, paddws_core::challenge::LEVELS - 1);
        if let Some(run) = &mut app.run {
            run.score = 1_234_560;
        }
        let mut e = ending_ui::Ending::new(app, 2);
        e.skip_to(part, at - 0.5);
        Scene::Ending(e)
    }
    // presentazione del livello `level` (da 0) a `at` secondi dall'inizio, dopo i 30 frame del ciclo
    fn intro_at(app: &mut App, level: usize, at: f64) -> Scene {
        challenge(app, level);
        let mut intro = challenge_ui::Intro::new(app);
        intro.skip_to(at - 0.5);
        Scene::Intro(intro)
    }
    // storia: la scheda dell'avversario del livello `level` (da 0; il giocatore ha `mine`) a `frames`
    // frame, contati i 30 del ciclo qui sotto
    fn card_at(app: &mut App, level: usize, mine: paddws_core::PaddleKind, frames: i32) -> Scene {
        challenge(app, level);
        app.paddles = [Some(mine), None];
        let mut intro = challenge_ui::Intro::new(app);
        intro.card_at(frames - 30);
        Scene::Intro(intro)
    }
    // storia: il finale del personaggio `kind`, `at` secondi dopo il suo inizio
    fn story_ending(app: &mut App, kind: paddws_core::PaddleKind, at: f64) -> Scene {
        challenge(app, paddws_core::challenge::LEVELS - 1);
        app.paddles = [Some(kind), None];
        let mut e = ending_ui::Ending::new(app, 2);
        e.skip_to(ending_ui::Part::Story, at - 0.5);
        Scene::Ending(e)
    }
    // storia: la pagina `page` dell'introduzione dell'attract, a `frames` frame dal suo inizio
    fn story_intro(app: &mut App, page: usize, frames: i32) -> Scene {
        app.run = None;
        Scene::Story(story::Intro::at(page, frames - 30, &app.assets.story.spec))
    }
    // livello perso della scalata contro l'avversario `level` (0..6 o OMEGA_LEVEL = 7): nome + WINS
    fn challenge_lost_at(app: &mut App, level: usize) -> Scene {
        if level == paddws_core::challenge::OMEGA_LEVEL {
            omega_run(app);
        } else {
            challenge(app, level);
        }
        let mut play = Play::challenge(app);
        play.skip_countdown();
        play.set_scores([2, 7], 0);
        play.show_game_over();
        Scene::Game(Box::new(play))
    }
    // fine partita con questi punti a `at` secondi dall'inizio, dopo i 30 frame del ciclo (`cpu`:
    // contro la CPU)
    fn over_at(app: &mut App, score: [u16; 2], cpu: bool, at: f64) -> Scene {
        app.run = None;
        (app.players, app.cpu, app.evo, app.next) = (2, cpu, false, false);
        let mut play = Play::new(app);
        play.skip_countdown();
        play.set_scores(score, 0);
        play.show_game_over_at(app, at - 0.5);
        app.cpu = false;
        Scene::Game(Box::new(play))
    }
    // partita della CHALLENGE al livello `level` (da 0) nel conto alla rovescia, con il campo al
    // laser a `at` secondi dall'inizio dopo i 30 frame del ciclo qui sotto
    fn laser_at(app: &mut App, level: usize, at: f64) -> Scene {
        challenge(app, level);
        let mut play = Play::challenge(app);
        play.set_countdown_elapsed(at - 0.5);
        Scene::Game(Box::new(play))
    }
    // partita della CHALLENGE al livello `level` (da 0), per la rete dell'avversario
    fn net_at(app: &mut App, level: usize) -> Scene {
        challenge(app, level);
        let mut play = Play::challenge(app);
        play.skip_countdown();
        play.fill_challenge_demo();
        Scene::Game(Box::new(play))
    }
    // classifica a `t` secondi dall'inizio, con il terzo posto appena inserito
    fn scores_at(app: &mut App, t: f64) -> Scene {
        app.run = None;
        app.cpu = false;
        app.next = false;
        Scene::Scores(challenge_ui::Scores::at(Some(2), t))
    }
    // menu NEXT aperto sulla pagina `page`
    fn menu_page(app: &mut App, page: Page) -> Menu {
        app.run = None;
        (app.evo, app.next, app.players, app.cpu) = (false, true, 2, true);
        let mut menu = Menu::new(app);
        menu.open_page(app, page);
        menu
    }
    // menu con GAME TYPE `(evo, next)`, l'allenamento sbloccato o no e la ruota sulla voce `at`
    fn menu_at(app: &mut App, (evo, next, training): (bool, bool, bool), opponent: Option<usize>, at: usize) -> Scene {
        app.run = None;
        (app.evo, app.next, app.players, app.cpu) = (evo, next, 2, true);
        app.cfg.game.training = training;
        app.opponent = opponent;
        let mut menu = Menu::new(app);
        menu.show(at);
        Scene::Menu(menu)
    }
    // fine di un duello della scalata al livello 3 con questi punti, a `at` secondi dall'inizio (dopo
    // i 30 frame del ciclo); il campione, a sinistra, ne aveva già vinti due di fila
    fn duel_over_at(app: &mut App, score: [u16; 2], at: f64) -> Scene {
        challenge(app, 2);
        app.paddles = [Some(paddws_core::PaddleKind::Arcade), Some(paddws_core::PaddleKind::Rush)];
        if let Some(run) = &mut app.run {
            run.wins = 2;
        }
        let mut play = Play::duel(app);
        play.skip_countdown();
        play.set_scores(score, 0);
        play.show_game_over_at(app, at - 0.5);
        Scene::Game(Box::new(play))
    }
    // OMEGA: la scalata arrivata a lui (`level`: OMEGA_LEVEL), a destra la CPU
    fn omega_run(app: &mut App) {
        challenge(app, paddws_core::challenge::OMEGA_LEVEL);
        if let Some(run) = &mut app.run {
            run.score = 486_210;
            run.guardian = 2;
        }
    }
    // partita contro OMEGA nella forma `form`, con il lampo della trasformazione a `flash` secondi;
    // la musica suona (la rete segue il basso), quindi il ciclo qui sotto la fa partire
    fn omega_game(app: &mut App, form: usize, flash: Option<f64>) -> Scene {
        omega_run(app);
        let mut play = Play::challenge(app);
        play.skip_countdown();
        // la verifica scatta 30 frame dopo: lì il lampo è a `flash`
        play.fill_omega_demo(form, flash.map(|t| t - 0.5));
        Scene::Game(Box::new(play))
    }
    // finale dopo OMEGA battuto, alla parte `part` più `at` secondi dopo i 30 frame del ciclo
    fn omega_ending(app: &mut App, part: ending_ui::Part, at: f64) -> Scene {
        omega_run(app);
        if let Some(run) = &mut app.run {
            run.omega_won = true;
        }
        let mut e = ending_ui::Ending::new(app, 2);
        e.skip_to(part, at - 0.5);
        Scene::Ending(e)
    }
    // menu NEXT con gli sblocchi di OMEGA, la ruota sulla voce `item`
    fn unlocked_menu(app: &mut App, opponent: Option<usize>, item: &str) -> Scene {
        app.cfg.game.jukebox = true;
        app.cfg.game.training_omega = true;
        let mut scene = menu_at(app, (false, true, true), opponent, 0);
        if let Scene::Menu(menu) = &mut scene {
            menu.show_item(app, item);
        }
        scene
    }
    use ending_ui::Part as E;
    use paddws_core::PaddleKind as K;
    // easter egg acceso (iniziali "RED"): giallo e rosso scambiati
    fn egg(app: &mut App, scene: Scene) -> Scene {
        app.set_egg(true);
        scene
    }
    fn vs_ladder(app: &mut App, mine: K, level: usize) -> Scene {
        challenge(app, level);
        app.paddles = [Some(mine), None];
        let mut intro = challenge_ui::Intro::new(app);
        intro.skip_to(3.0);
        Scene::Intro(intro)
    }
    fn pick_kinds(app: &mut App, kinds: [K; 2]) -> Scene {
        app.players = 2;
        app.next = true;
        let mut pick = PaddlePick::new(app);
        pick.demo_kinds(kinds);
        Scene::Paddles(pick)
    }
    fn pick_state(app: &mut App, kinds: [K; 2], chosen: [bool; 2], cpu: bool) -> Scene {
        app.players = 2;
        app.cpu = cpu;
        app.next = true;
        let mut pick = PaddlePick::new(app);
        pick.set_demo_state(kinds, chosen, cpu);
        Scene::Paddles(pick)
    }
    fn bonus_state(app: &mut App, cursors: [usize; 2], chosen: [&[paddws_core::Bonus]; 2], ready: bool, cpu: bool) -> Scene {
        app.players = 2;
        app.cpu = cpu;
        app.next = true;
        app.paddles = [Some(K::Blaster), Some(K::Hammer)];
        let mut pick = Pick::new(app);
        pick.demo_state(cursors, chosen, ready, cpu);
        Scene::Pick(pick)
    }
    let shots: [(&str, MakeScene); 204] = [
        ("1_demo_classic", |app| demo_at(app, DemoMode::Classic)),
        ("1_demo_evo", |app| demo_at(app, DemoMode::Evo)),
        ("1_demo_next", |app| demo_at(app, DemoMode::Next)),
        ("1_demo_challenge", |app| demo_at(app, DemoMode::Challenge)),
        ("8_challenge_intro", |app| {
            challenge(app, 5);
            Scene::Intro(challenge_ui::Intro::new(app))
        }),
        ("8_challenge_game", |app| {
            challenge(app, 2);
            let mut play = Play::challenge(app);
            play.skip_countdown();
            play.fill_challenge_demo();
            Scene::Game(Box::new(play))
        }),
        // GLASS spento e STANDS acceso: le tribune senza il vetro; la schermata dopo rimette l'opzione
        ("8_challenge_game_no_glass", |app| {
            challenge(app, 2);
            app.cfg.game.glass = Some(false);
            let mut play = Play::challenge(app);
            play.skip_countdown();
            play.fill_challenge_demo();
            Scene::Game(Box::new(play))
        }),
        // touch: P2 HOLD HERE nella metà della CPU, con la scritta del conto alla rovescia
        ("8_challenge_countdown_touch", |app| {
            app.cfg.game.glass = config::load(&app.config_path).game.glass;
            challenge(app, 2);
            app.touch = true;
            Scene::Game(Box::new(Play::challenge(app)))
        }),
        ("8_challenge_challenger", |app| {
            challenge(app, 2);
            Scene::Challenger(challenge_ui::Challenger::new(app))
        }),
        ("8_challenge_challenger_pick", |app| {
            challenge(app, 2);
            Scene::Pick(Pick::challenger(app, paddws_core::Side::Right))
        }),
        ("8_challenge_game_right", |app| {
            // il campione ha vinto la sfida da destra: la CPU gioca a sinistra
            challenge(app, 2);
            app.paddles = [None, Some(paddws_core::PaddleKind::Arcade)];
            if let Some(run) = &mut app.run {
                run.side = paddws_core::Side::Right;
            }
            let mut play = Play::challenge(app);
            play.skip_countdown();
            play.fill_challenge_demo();
            Scene::Game(Box::new(play))
        }),
        // duello vinto dal campione (il terzo di fila), poi la presentazione del livello che riprende
        ("8_duel_wins", |app| duel_over_at(app, [5, 3], 2.0)),
        ("8_duel_wins_perfect", |app| duel_over_at(app, [5, 0], 1.0)),
        ("8_duel_wins_facing", |app| {
            // punteggi rivolti ai giocatori: l'opzione resta accesa per il disegno, la schermata
            // dopo la rimette com'è nel file di configurazione (per il giro con il tavolo)
            app.cfg.game.scores_upright = false;
            duel_over_at(app, [2, 5], 2.0)
        }),
        ("8_intro_wins", |app| {
            app.cfg.game.scores_upright = config::load(&app.config_path).game.scores_upright;
            challenge(app, 3);
            if let Some(run) = &mut app.run {
                run.wins = 3;
            }
            let mut intro = challenge_ui::Intro::new(app);
            intro.skip_to(3.0);
            Scene::Intro(intro)
        }),
        ("8_intro_wins_right", |app| {
            challenge(app, 3);
            app.paddles = [None, Some(paddws_core::PaddleKind::Arcade)];
            if let Some(run) = &mut app.run {
                (run.wins, run.side) = (1, paddws_core::Side::Right);
            }
            let mut intro = challenge_ui::Intro::new(app);
            intro.skip_to(3.0);
            Scene::Intro(intro)
        }),
        // lo schermo VS prima di una sfida tra due giocatori (il campione a sinistra con 2 sfide vinte)
        ("8_intro_duel", |app| {
            use paddws_core::Bonus as B;
            challenge(app, 2);
            app.paddles = [Some(paddws_core::PaddleKind::Blaster), Some(paddws_core::PaddleKind::Twist)];
            app.loadout = [[B::Teleport, B::Ghost, B::Curve], [B::Smash, B::Steer, B::Slow]];
            if let Some(run) = &mut app.run {
                run.wins = 2;
            }
            let mut intro = challenge_ui::Intro::duel(app);
            intro.skip_to(3.0);
            Scene::Intro(intro)
        }),
        // schermate VS per verificare l'orientamento dei ritratti su entrambi i lati
        ("8_vs_hammer_left", |app| vs_ladder(app, K::Hammer, 5)),
        ("8_vs_hammer_right", |app| vs_ladder(app, K::Blaster, 2)),
        ("8_vs_blaster_right", |app| vs_ladder(app, K::Twist, 4)),
        ("8_vs_arcade_twist", |app| vs_ladder(app, K::Arcade, 1)),
        // allenamento contro il TITAN: presentazione e partita
        ("8_training_intro", |app| {
            challenge(app, 0);
            app.run = Some(challenge_ui::Run::training(3));
            let mut intro = challenge_ui::Intro::new(app);
            intro.skip_to(3.0);
            Scene::Intro(intro)
        }),
        ("8_training_game", |app| {
            challenge(app, 0);
            app.run = Some(challenge_ui::Run::training(3));
            let mut play = Play::challenge(app);
            play.skip_countdown();
            play.fill_challenge_demo();
            Scene::Game(Box::new(play))
        }),
        ("8_challenge_clear", |app| {
            challenge(app, 3);
            Scene::Clear(challenge_ui::Clear::new(app, 0))
        }),
        ("8_clear_arcade", |app| {
            challenge(app, 0);
            Scene::Clear(challenge_ui::Clear::new(app, 0))
        }),
        ("8_clear_twist", |app| {
            challenge(app, 1);
            Scene::Clear(challenge_ui::Clear::new(app, 0))
        }),
        ("8_clear_titan_noperf", |app| {
            challenge(app, 3);
            Scene::Clear(challenge_ui::Clear::new(app, 2))
        }),
        ("8_clear_omega_noperf", |app| {
            omega_run(app);
            Scene::Clear(challenge_ui::Clear::new(app, 2))
        }),
        ("8_challenge_continue", |app| {
            challenge(app, 4);
            app.cfg.game.free_play = false;
            app.credits = 0;
            Scene::Continue(challenge_ui::Continue::new(app))
        }),
        ("8_challenge_lost", |app| {
            // livello perso: nome dell'avversario + WINS, si può ancora continuare
            challenge(app, 2);
            let mut play = Play::challenge(app);
            play.skip_countdown();
            play.set_scores([2, 5], 0);
            play.show_game_over();
            Scene::Game(Box::new(play))
        }),
        // tutti gli otto avversari della scalata (OMEGA compreso) quando vincono un livello
        ("8_lost_1_arcade", |app| challenge_lost_at(app, 0)),
        ("8_lost_2_twist", |app| challenge_lost_at(app, 1)),
        ("8_lost_3_hammer", |app| challenge_lost_at(app, 2)),
        ("8_lost_4_titan", |app| challenge_lost_at(app, 3)),
        ("8_lost_5_blaster", |app| challenge_lost_at(app, 4)),
        ("8_lost_6_rush", |app| challenge_lost_at(app, 5)),
        ("8_lost_7_guardian", |app| challenge_lost_at(app, 6)),
        ("8_lost_8_omega", |app| challenge_lost_at(app, paddws_core::challenge::OMEGA_LEVEL)),
        ("8_challenge_continue_over", |app| {
            // CONTINUE scaduto: GAME OVER, poi iniziali o classifica
            challenge(app, 4);
            let mut cont = challenge_ui::Continue::new(app);
            cont.expire(app);
            Scene::Continue(cont)
        }),
        ("8_challenge_initials", |_| {
            Scene::Initials(challenge_ui::Initials::new((25_000, 6)))
        }),
        // touch: la tastiera a schermo
        ("8_challenge_initials_touch", |_| {
            Scene::Initials(challenge_ui::Initials::new((25_000, 6)).with_keys())
        }),
        ("9_ending_1_congrats", |app| ending(app, E::Congrats, 1.5)),
        ("9_ending_2_parade", |app| ending(app, E::Parade, 7.0)),
        ("9_ending_3_score", |app| ending(app, E::Score, 6.0)),
        ("9_ending_4_fireworks", |app| ending(app, E::Champion, 3.5)),
        ("9_ending_5_credits", |app| ending(app, E::Credits, 14.0)),
        ("9_ending_6_the_end", |app| ending(app, E::TheEnd, 0.2)),
        ("8_challenge_scores", |app| {
            app.run = None;
            app.cpu = false;
            app.next = false;
            Scene::Scores(challenge_ui::Scores::at(Some(2), 6.0))
        }),
        ("0_boot", |app| attract_at(app, true, 100)),
        ("0_boot_grid", |app| attract_at(app, true, 210)),
        ("0_title_free", |app| attract_at(app, false, 150)),
        ("0_title_coin", |app| {
            app.cfg.game.free_play = false;
            app.credits = 0;
            attract_at(app, false, 150)
        }),
        ("8_scores_attract", |app| {
            app.run = None;
            app.cpu = false;
            app.next = false;
            app.cfg.game.free_play = false;
            app.credits = 0;
            Scene::Scores(challenge_ui::Scores::at(None, 6.0))
        }),
        // NEXT: le prime lettere a righe sfalsate, la riga che si allarga, il titolo finito
        ("0_next_in", |app| {
            app.next = true;
            attract_at(app, false, 5)
        }),
        ("0_next_line", |app| {
            app.next = true;
            attract_at(app, false, 40)
        }),
        ("0_next_title", |app| {
            app.next = true;
            attract_at(app, false, 150)
        }),
        ("2_menu", |app| Scene::Menu(Menu::new(app))),
        ("2_menu_top", |app| {
            // la ruota alla prima voce: sopra il rullo resta vuoto
            let mut menu = Menu::new(app);
            menu.show(0);
            Scene::Menu(menu)
        }),
        ("2_menu_crt", |app| {
            // la pagina CRT EFFECTS, sulla prima regolazione
            let mut menu = Menu::new(app);
            menu.open_page(app, Page::Crt);
            menu.show(1);
            Scene::Menu(menu)
        }),
        ("2_menu_graphics", |app| {
            // la pagina VIDEO in NEXT (con sfondi e campo al laser), sulla voce BACKGROUND
            let mut menu = menu_page(app, Page::Graphics);
            menu.show_item(app, "BACKGROUND");
            Scene::Menu(menu)
        }),
        // la stessa pagina sulle voci GLASS (spenta) e STANDS (la schermata dopo rimette l'opzione)
        ("2_menu_graphics_glass", |app| {
            app.cfg.game.glass = Some(false);
            let mut menu = menu_page(app, Page::Graphics);
            menu.show_item(app, "GLASS");
            Scene::Menu(menu)
        }),
        ("2_menu_audio", |app| {
            app.cfg.game.glass = config::load(&app.config_path).game.glass;
            Scene::Menu(menu_page(app, Page::Audio))
        }),
        ("3_game_evo", |app| {
            app.players = 2;
            app.evo = true;
            let mut play = Play::new(app);
            play.skip_countdown();
            play.set_scores([3, 11], 0);
            Scene::Game(Box::new(play))
        }),
        ("4_game_1p", |app| {
            app.players = 1;
            app.evo = false;
            let mut play = Play::new(app);
            play.skip_countdown();
            play.set_scores([7, 0], 12);
            Scene::Game(Box::new(play))
        }),
        ("5_countdown", |app| {
            app.players = 2;
            app.evo = false;
            Scene::Game(Box::new(Play::new(app)))
        }),
        // touch: il simbolo della pausa in cima alla linea, con la scritta nel conto alla rovescia
        ("5_countdown_touch", |app| {
            app.players = 2;
            app.evo = false;
            app.touch = true;
            Scene::Game(Box::new(Play::new(app)))
        }),
        ("4_game_touch", |app| {
            app.players = 2;
            app.evo = false;
            app.touch = true;
            let mut play = Play::new(app);
            play.skip_countdown();
            play.set_scores([3, 5], 0);
            Scene::Game(Box::new(play))
        }),
        ("2_menu_classic", |app| menu_at(app, (false, false, true), None, 1)),
        // NEXT: la scalata, senza PLAYERS
        ("2_menu_next", |app| menu_at(app, (false, true, false), None, 0)),
        // NEXT con l'allenamento sbloccato: OPPONENT al posto di PLAYERS
        ("2_menu_opponent", |app| menu_at(app, (false, true, true), Some(3), 1)),
        ("2_menu_opponent_ladder", |app| menu_at(app, (false, true, true), None, 1)),
        // presentazione delle mosse speciali, una per controllo, in punti diversi dell'animazione
        // (il ciclo qui sotto aggiunge mezzo secondo)
        ("6_next_howto", |app| howto(app, None, 0.55)),
        ("6_next_howto_keyboard_1p", |app| {
            let scene = howto(app, None, 0.8);
            app.cpu = true; // contro la CPU: solo i tasti del giocatore 1
            scene
        }),
        ("6_next_howto_touch", |app| {
            app.touch = true;
            howto(app, None, 0.6)
        }),
        ("6_next_howto_spinner", |app| howto(app, Some(Device::Spinner), 0.3)),
        ("6_next_howto_mouse", |app| howto(app, Some(Device::Mouse), 0.9)),
        ("6_next_howto_joystick", |app| {
            // si gioca con il gamepad: la presentazione mostra da sola i comandi del joystick
            app.pad_used = true;
            howto(app, None, 0.7)
        }),
        ("6_next_howto_joystick_press", |app| {
            // lo stesso, con il pulsante A premuto
            app.pad_used = true;
            howto(app, None, 0.3)
        }),
        ("6_next_pick", |app| {
            app.players = 2;
            app.next = true;
            Scene::Pick(Pick::new(app))
        }),
        // PICK 3 BONUSES arcade (variante A con capsule bianche): metà scelta (come bonus_A), READY!, CPU e touch
        ("6_bonus_mid", |app| {
            use paddws_core::Bonus as B;
            bonus_state(app, [2, 4], [&[B::Teleport, B::Smash], &[B::Curve]], false, false)
        }),
        ("6_bonus_ready", |app| {
            use paddws_core::Bonus as B;
            bonus_state(
                app,
                [2, 5],
                [&[B::Teleport, B::Smash, B::Slow], &[B::Curve, B::Ghost, B::Steer]],
                true,
                false,
            )
        }),
        ("6_bonus_cpu", |app| {
            use paddws_core::Bonus as B;
            bonus_state(app, [1, 0], [&[B::Teleport], &[B::Smash, B::Slow, B::Curve]], false, true)
        }),
        ("6_bonus_touch", |app| {
            use paddws_core::Bonus as B;
            app.touch = true;
            app.players = 2;
            app.cpu = false;
            app.next = true;
            let mut pick = Pick::new(app);
            pick.demo_state([2, 4], [&[B::Teleport, B::Smash, B::Slow], &[B::Curve]], false, false);
            pick.set_confirmed(0, false);
            Scene::Pick(pick)
        }),
        ("6_next_paddles", |app| {
            app.players = 2;
            app.next = true;
            let mut pick = PaddlePick::new(app);
            pick.demo();
            Scene::Paddles(pick)
        }),
        // scelta del personaggio con HAMMER su ciascun lato (verifica orientamento ritratti)
        ("6_pick_hammer_left", |app| pick_kinds(app, [K::Hammer, K::Blaster])),
        ("6_pick_hammer_right", |app| pick_kinds(app, [K::Twist, K::Hammer])),
        // cella ingrandita 40x40 con contorno nel colore del giocatore: centro, angoli, stessa cella, confermato, adiacenti
        ("6_pick_zoom_center", |app| pick_state(app, [K::Hammer, K::Rush], [false, false], false)),
        ("6_pick_zoom_corners", |app| pick_state(app, [K::Arcade, K::Twist], [false, false], false)),
        ("6_pick_zoom_bottom", |app| pick_state(app, [K::Blaster, K::Guardian], [false, false], false)),
        ("6_pick_zoom_same", |app| pick_state(app, [K::Hammer, K::Hammer], [false, false], false)),
        ("6_pick_zoom_confirmed", |app| pick_state(app, [K::Titan, K::Blaster], [true, false], false)),
        ("6_pick_zoom_adjacent", |app| pick_state(app, [K::Titan, K::Rush], [false, false], false)),
        ("7_next_kinds_blaster_guardian", |app| {
            kinds(app, [K::Blaster, K::Guardian])
        }),
        // la stessa coppia nella scalata (per il README): lo scudo di esagoni e il campo blu del GUARDIAN
        ("7_next_kinds_ladder", |app| {
            challenge(app, 6);
            app.paddles = [Some(K::Blaster), None];
            let mut play = Play::challenge(app);
            play.skip_countdown();
            play.fill_challenge_demo();
            Scene::Game(Box::new(play))
        }),
        ("7_next_kinds_titan_twist", |app| kinds(app, [K::Titan, K::Twist])),
        ("7_next_kinds_hammer_rush", |app| kinds(app, [K::Hammer, K::Rush])),
        ("7_next_kinds_fire_spark", |app| kinds_fx(app, [K::Blaster, K::Hammer], 1.0 / 60.0)),
        ("7_next_kinds_casing_spark", |app| kinds_fx(app, [K::Blaster, K::Hammer], 0.2)),
        ("7_next_kinds_wall_crack", |app| kinds_fx(app, [K::Guardian, K::Twist], 0.05)),
        ("7_next_kinds_wall_break", |app| kinds_fx(app, [K::Guardian, K::Twist], 0.25)),
        ("7_next_kinds_wall_build", |app| kinds_countdown(app, [K::Guardian, K::Guardian])),
        // (con le astronavi dei personaggi, come nelle schermate della guida)
        ("7_next_game", |app| {
            app.players = 2;
            app.next = true;
            app.paddles = [Some(K::Twist), Some(K::Titan)];
            let mut play = Play::new(app);
            play.skip_countdown();
            play.fill_next_demo();
            app.next = false;
            app.paddles = [None; 2];
            Scene::Game(Box::new(play))
        }),
        ("7_next_super", |app| {
            app.players = 2;
            app.next = true;
            app.paddles = [Some(K::Rush), Some(K::Arcade)];
            let mut play = Play::new(app);
            play.skip_countdown();
            play.fill_super_demo();
            app.next = false;
            app.paddles = [None; 2];
            Scene::Game(Box::new(play))
        }),
        ("7_next_bullet", |app| {
            app.players = 2;
            app.next = true;
            let mut play = Play::new(app);
            play.skip_countdown();
            play.fill_bullet_demo(false);
            app.next = false;
            Scene::Game(Box::new(play))
        }),
        ("7_next_bullet_armed", |app| {
            app.players = 2;
            app.next = true;
            let mut play = Play::new(app);
            play.skip_countdown();
            play.fill_bullet_demo(true);
            app.next = false;
            Scene::Game(Box::new(play))
        }),
        // punteggi rivolti ai giocatori (vista dal tavolo): la scritta del bonus e i titoli delle mosse
        // non vanno sopra i punteggi; l'opzione la rimette com'è nel file 7_next_steer
        ("7_next_bullet_facing", |app| {
            app.cfg.game.scores_upright = false;
            app.players = 2;
            app.next = true;
            let mut play = Play::new(app);
            play.skip_countdown();
            play.set_scores([10, 11], 0);
            play.fill_bullet_demo(false);
            app.next = false;
            Scene::Game(Box::new(play))
        }),
        ("7_next_super_facing", |app| {
            app.cfg.game.scores_upright = false;
            app.players = 2;
            app.next = true;
            app.paddles = [Some(K::Rush), Some(K::Arcade)];
            let mut play = Play::new(app);
            play.skip_countdown();
            play.set_scores([10, 11], 0);
            play.fill_super_demo();
            app.next = false;
            app.paddles = [None; 2];
            Scene::Game(Box::new(play))
        }),
        ("7_next_steer", |app| {
            app.cfg.game.scores_upright = config::load(&app.config_path).game.scores_upright;
            app.players = 2;
            app.next = true;
            let mut play = Play::new(app);
            play.skip_countdown();
            play.fill_steer_demo();
            app.next = false;
            Scene::Game(Box::new(play))
        }),
        ("5_game_over", |app| {
            app.players = 2;
            app.evo = false;
            let mut play = Play::new(app);
            play.skip_countdown();
            play.set_scores([11, 6], 0);
            play.show_game_over();
            Scene::Game(Box::new(play))
        }),
        ("5_game_over_win", |app| {
            // contro la CPU vince chi gioca: solo YOU WIN
            app.players = 2;
            app.cpu = true;
            app.evo = false;
            let mut play = Play::new(app);
            play.skip_countdown();
            play.set_scores([11, 6], 0);
            play.show_game_over();
            app.cpu = false;
            Scene::Game(Box::new(play))
        }),
        ("5_game_over_perfect", |app| {
            // in due, vinta senza punti dell'avversario: PERFECT sopra P1 WINS
            app.players = 2;
            app.evo = false;
            let mut play = Play::new(app);
            play.skip_countdown();
            play.set_scores([11, 0], 0);
            play.show_game_over();
            Scene::Game(Box::new(play))
        }),
        ("5_game_over_perfect_cpu", |app| {
            // contro la CPU: solo PERFECT, al posto di YOU WIN
            app.players = 2;
            app.cpu = true;
            app.evo = false;
            let mut play = Play::new(app);
            play.skip_countdown();
            play.set_scores([11, 0], 0);
            play.show_game_over();
            app.cpu = false;
            Scene::Game(Box::new(play))
        }),
        ("a_egg_scores", |app| {
            app.run = None;
            app.cpu = false;
            app.next = false;
            egg(app, Scene::Scores(challenge_ui::Scores::new(Some(0))))
        }),
        ("a_egg_title", |app| {
            let scene = attract_at(app, false, 150);
            egg(app, scene)
        }),
        ("a_egg_menu", |app| egg(app, Scene::Menu(Menu::new(app)))),
        ("a_egg_next_super", |app| {
            app.players = 2;
            app.next = true;
            let mut play = Play::new(app);
            play.skip_countdown();
            play.fill_super_demo();
            app.next = false;
            egg(app, Scene::Game(Box::new(play)))
        }),
        ("a_egg_howto", |app| {
            let scene = howto(app, None, 0.3);
            egg(app, scene)
        }),
        ("a_egg_fireworks", |app| {
            let scene = ending(app, E::Champion, 3.5);
            egg(app, scene)
        }),
        // RED: campo al laser e sfondi tutti rossi, qualunque sia l'avversario
        ("a_egg_laser_titan", |app| {
            let scene = net_at(app, 3);
            egg(app, scene)
        }),
        ("a_egg_laser_blaster", |app| {
            let scene = laser_at(app, 4, 1.0);
            egg(app, scene)
        }),
        // reti degli avversari, una per livello
        ("8_net_1_arcade", |app| net_at(app, 0)),
        ("8_net_2_twist", |app| net_at(app, 1)),
        ("8_net_3_hammer", |app| net_at(app, 2)),
        ("8_net_4_titan", |app| net_at(app, 3)),
        ("8_net_5_blaster", |app| net_at(app, 4)),
        ("8_net_6_rush", |app| net_at(app, 5)),
        ("8_net_7_guardian", |app| net_at(app, 6)),
        ("8_laser_1_net", |app| laser_at(app, 4, 0.9)),
        ("8_laser_2_score", |app| laser_at(app, 1, 1.6)),
        // classifica animata: la palla a metà, poi il riflesso sul posto nuovo
        ("8_scores_1_ball", |app| scores_at(app, 1.3)),
        ("8_scores_2_mark", |app| scores_at(app, 4.0)),
        // presentazioni dei sette avversari, a metà dell'entrata e a entrata finita
        ("8_intro_1_arcade", |app| intro_at(app, 0, 0.6)),
        ("8_intro_1_arcade_end", |app| intro_at(app, 0, 2.9)),
        ("8_intro_2_twist", |app| intro_at(app, 1, 0.5)),
        ("8_intro_2_twist_name", |app| intro_at(app, 1, 1.2)),
        ("8_intro_3_hammer", |app| intro_at(app, 2, 0.85)),
        ("8_intro_3_hammer_name", |app| intro_at(app, 2, 1.25)),
        ("8_intro_4_titan", |app| intro_at(app, 3, 0.8)),
        // storia: introduzione dell'attract, schede degli avversari (anche la copia di OMEGA contro il
        // proprio personaggio e OMEGA), finali dei personaggi
        ("s_intro_1_glass", |app| story_intro(app, 0, 200)),
        ("s_intro_2_crowds", |app| story_intro(app, 1, 200)),
        ("s_intro_3_omega", |app| story_intro(app, 2, 240)),
        ("s_intro_4_group", |app| story_intro(app, 3, 200)),
        ("s_card_1_arcade", |app| card_at(app, 0, K::Titan, 200)),
        ("s_card_1_arcade_mirror", |app| card_at(app, 0, K::Arcade, 200)),
        ("s_card_2_twist", |app| card_at(app, 1, K::Arcade, 200)),
        ("s_card_3_hammer", |app| card_at(app, 2, K::Arcade, 200)),
        ("s_card_4_titan", |app| card_at(app, 3, K::Arcade, 200)),
        ("s_card_5_blaster", |app| card_at(app, 4, K::Arcade, 200)),
        ("s_card_6_rush", |app| card_at(app, 5, K::Arcade, 200)),
        ("s_card_7_guardian", |app| card_at(app, 6, K::Arcade, 200)),
        ("s_card_8_omega", |app| {
            omega_run(app);
            let mut intro = challenge_ui::Intro::new(app);
            intro.card_at(200 - 30);
            Scene::Intro(intro)
        }),
        ("s_ending_1_arcade", |app| story_ending(app, K::Arcade, 5.0)),
        ("s_ending_2_twist", |app| story_ending(app, K::Twist, 5.0)),
        ("s_ending_3_hammer", |app| story_ending(app, K::Hammer, 5.0)),
        ("s_ending_4_titan", |app| story_ending(app, K::Titan, 5.0)),
        ("s_ending_5_blaster", |app| story_ending(app, K::Blaster, 5.0)),
        ("s_ending_6_rush", |app| story_ending(app, K::Rush, 5.0)),
        ("s_ending_7_guardian", |app| story_ending(app, K::Guardian, 5.0)),
        ("c_omega_1_warning_lines", |app| {
            challenge(app, paddws_core::challenge::LEVELS - 1);
            let mut w = challenge_ui::Warning::new(app, 2);
            w.skip_to(4.5 - 0.5);
            Scene::Warning(w)
        }),
        ("8_intro_4_titan_name", |app| intro_at(app, 3, 1.65)),
        ("8_intro_5_blaster", |app| intro_at(app, 4, 0.45)),
        ("8_intro_5_blaster_caps", |app| intro_at(app, 4, 1.75)),
        ("8_intro_6_rush", |app| intro_at(app, 5, 0.32)),
        ("8_intro_6_rush_end", |app| intro_at(app, 5, 1.2)),
        ("8_intro_7_guardian", |app| intro_at(app, 6, 1.4)),
        ("8_intro_7_guardian_end", |app| intro_at(app, 6, 3.4)),
        // nomi disegnati: TWIST raddrizzato, TITAN salito del tutto, GUARDIAN a metà delle lettere
        ("8_intro_2_twist_end", |app| intro_at(app, 1, 2.9)),
        ("8_intro_4_titan_end", |app| intro_at(app, 3, 3.9)),
        ("8_intro_7_guardian_letters", |app| intro_at(app, 6, 1.75)),
        // fine partita animata: campo che si spegne, scritta, chiusura; PERFECT; YOU WIN
        ("5_over_field_off", |app| over_at(app, [11, 6], false, 0.6)),
        ("5_over_typing", |app| over_at(app, [11, 6], false, 1.3)),
        ("5_over_close", |app| over_at(app, [11, 6], false, 2.7)),
        ("5_over_perfect_stamp", |app| over_at(app, [11, 0], false, 0.03)),
        ("5_over_perfect_stamp_2x", |app| over_at(app, [11, 0], false, 0.15)),
        ("5_over_perfect_glint", |app| over_at(app, [11, 0], false, 0.88)),
        ("5_over_you_win_hop", |app| over_at(app, [11, 6], true, 0.5)),
        // scritte di NEXT: mossa armata (trattini) e scritta del bonus che si accende
        ("7_next_super_armed", |app| {
            app.players = 2;
            app.next = true;
            let mut play = Play::new(app);
            play.skip_countdown();
            play.fill_super_armed();
            app.next = false;
            Scene::Game(Box::new(play))
        }),
        // OMEGA: allarme (targa accesa e spenta), presentazione, partita in due forme con la rete che
        // segue il basso, lampo della trasformazione, racchetta viola con l'easter egg
        ("c_omega_1_warning", |app| {
            challenge(app, paddws_core::challenge::LEVELS - 1);
            let mut w = challenge_ui::Warning::new(app, 2);
            w.skip_to(0.1 - 0.5);
            Scene::Warning(w)
        }),
        ("c_omega_1_warning_off", |app| {
            challenge(app, paddws_core::challenge::LEVELS - 1);
            let mut w = challenge_ui::Warning::new(app, 2);
            w.skip_to(1.3 - 0.5);
            Scene::Warning(w)
        }),
        ("c_omega_2_intro_forms", |app| {
            omega_run(app);
            let mut intro = challenge_ui::Intro::new(app);
            intro.skip_to(0.62 - 0.5);
            Scene::Intro(intro)
        }),
        ("c_omega_2_intro", |app| {
            omega_run(app);
            let mut intro = challenge_ui::Intro::new(app);
            intro.skip_to(3.4 - 0.5);
            Scene::Intro(intro)
        }),
        ("c_omega_3_game_arcade", |app| omega_game(app, 0, None)),
        ("c_omega_3_game_titan", |app| omega_game(app, 3, None)),
        ("c_omega_3_game_guardian", |app| omega_game(app, 6, None)),
        ("c_omega_4_morph_flash", |app| omega_game(app, 4, Some(0.05))),
        // il nome della forma nuova, poco dopo il lampo; con i punteggi rivolti ai giocatori girato
        ("c_omega_4_morph_name", |app| omega_game(app, 6, Some(0.4))),
        ("c_omega_4_morph_name_facing", |app| {
            app.cfg.game.scores_upright = false;
            // la schermata dopo rimette l'opzione com'è nel file
            omega_game(app, 2, Some(0.4))
        }),
        ("c_omega_5_game_egg", |app| {
            app.cfg.game.scores_upright = config::load(&app.config_path).game.scores_upright;
            let scene = omega_game(app, 5, None);
            egg(app, scene)
        }),
        ("c_omega_6_clear", |app| {
            omega_run(app);
            Scene::Clear(challenge_ui::Clear::new(app, 0))
        }),
        ("c_omega_7_unplug", |app| omega_ending(app, E::Unplug, 2.4)),
        ("c_omega_7_rack", |app| omega_ending(app, E::Unplug, 5.5)),
        ("c_omega_7_rack_off", |app| omega_ending(app, E::Unplug, 8.6)),
        ("c_omega_7_parade", |app| omega_ending(app, E::Parade, 8.0)),
        ("c_omega_8_the_end", |app| omega_ending(app, E::TheEnd, 0.2)),
        ("c_omega_9_training", |app| {
            challenge(app, 0);
            app.run = Some(challenge_ui::Run::training(paddws_core::challenge::OMEGA_LEVEL));
            let mut intro = challenge_ui::Intro::new(app);
            intro.skip_to(3.5 - 0.5);
            Scene::Intro(intro)
        }),
        // menu NEXT con il logo e gli sblocchi: OPPONENT su OMEGA, la voce JUKEBOX
        ("d_menu_next_logo", |app| unlocked_menu(app, None, "PLAY")),
        ("d_menu_opponent_omega", |app| unlocked_menu(app, Some(paddws_core::challenge::OMEGA_LEVEL), "OPPONENT")),
        ("d_menu_jukebox", |app| unlocked_menu(app, None, "JUKEBOX")),
        // JUKEBOX: il tema di HAMMER (basso nel filtro) e OMEGA, con i tre oscilloscopi
        ("d_jukebox_hammer", |_| {
            let mut j = jukebox::Jukebox::new();
            j.show(2, 0.0);
            Scene::Jukebox(j)
        }),
        ("d_jukebox_omega", |_| {
            let mut j = jukebox::Jukebox::new();
            j.show(paddws_core::challenge::LEVELS + 1, 30.0);
            Scene::Jukebox(j)
        }),
        // passaggio di luce sul vetro a inizio partita NEXT (metà corsa, frame 159)
        ("8_glass_sheen", |app| laser_at(app, 6, 2.65)),
        // partita NEXT a due fuori dalla scalata: sfondo a caso, campo al laser, vetro e niente tribune
        ("8_next_free_2p", |app| {
            app.run = None;
            (app.players, app.cpu, app.evo, app.next) = (2, false, false, true);
            app.paddles = [Some(K::Blaster), Some(K::Guardian)];
            let mut play = Play::new(app);
            play.skip_countdown();
            play.fill_kinds_demo();
            app.next = false;
            app.paddles = [None; 2];
            Scene::Game(Box::new(play))
        }),
        // classifica con OMEGA battuto (ALL+): per ultima, perché cambia la classifica in memoria
        ("e_scores_omega", |app| {
            app.run = None;
            app.cfg.game.jukebox = false;
            let rank = app.scores.insert(paddws_core::challenge::Entry {
                name: *b"BAS",
                score: 612_340,
                level: paddws_core::challenge::SCORE_LEVEL_OMEGA,
            });
            app.scores.insert(paddws_core::challenge::Entry {
                name: *b"ALL",
                score: 300_000,
                level: paddws_core::challenge::LEVELS as u8 + 1,
            });
            Scene::Scores(challenge_ui::Scores::at(rank, 6.0))
        }),
        // classifica di prova con una riga per avversario (ALL+ e LV7..LV1) per controllare tutti i badge
        ("e_scores_palette", |app| {
            app.run = None;
            app.cfg.game.jukebox = false;
            let rows = [
                (*b"OMG", 900_000, paddws_core::challenge::SCORE_LEVEL_OMEGA),
                (*b"GRD", 800_000, 7),
                (*b"RSH", 700_000, 6),
                (*b"BLS", 600_000, 5),
                (*b"TTN", 500_000, 4),
                (*b"HMR", 400_000, 3),
                (*b"TWS", 300_000, 2),
                (*b"ARC", 200_000, 1),
            ];
            for (slot, (name, score, level)) in app.scores.entries.iter_mut().zip(rows) {
                *slot = paddws_core::challenge::Entry { name, score, level };
            }
            Scene::Scores(challenge_ui::Scores::at(None, 6.0))
        }),
    ];
    // filtro opzionale sui nomi delle schermate (es. PADDWS_TOUR_FILTER=8_glass_sheen,8_next_free_2p)
    let filter: Vec<String> = std::env::var("PADDWS_TOUR_FILTER")
        .ok()
        .map(|s| s.split(',').filter(|p| !p.is_empty()).map(str::to_string).collect())
        .unwrap_or_default();
    // le schermate che accendono il touch o il gamepad non cambiano le altre
    let touch = app.touch;
    for (name, make) in shots {
        if !filter.is_empty() && !filter.iter().any(|p| name.starts_with(p)) {
            continue;
        }
        (app.touch, app.pad_used, app.next) = (touch, false, false);
        app.set_egg(false);
        let mut scene = make(app);
        // la musica suona solo dove si vedono le voci del SID (la rete di OMEGA, il JUKEBOX)
        let scope = scene.uses_scope();
        app.sid_music.set_scope(scope);
        app.set_music(if scope { scene.music(app) } else { None });
        for _ in 0..30 {
            scene.update(app, 1.0 / 60.0);
            app.renderer.update_layout(&app.cfg.crt_effects);
            app.renderer.begin();
            scene.draw(app);
            app.renderer.end(app.cfg.game.white_level);
            next_frame().await;
        }
        // le voci del SID arrivano con l'audio, in tempo reale: senza vsync i 30 frame passano
        // prima che suoni qualcosa, quindi si aspetta (la scena resta ferma)
        let t0 = get_time();
        while scope && get_time() - t0 < 0.8 {
            app.renderer.begin();
            scene.draw(app);
            app.renderer.end(app.cfg.game.white_level);
            next_frame().await;
        }
        app.renderer.begin();
        scene.draw(app);
        if app.cfg.game.show_fps {
            // valori fissi: nel giro i frame non hanno il ritmo vero
            FpsMeter {
                shown: Some((60, 17)),
                ..Default::default()
            }
            .draw(app);
        }
        app.renderer.end(app.cfg.game.white_level);
        let path = dir.join(format!("{name}{suffix}.png"));
        get_screen_data().export_png(&path.to_string_lossy());
        println!("{}", path.display());
        next_frame().await;
    }
    // sequenza di fotogrammi del passaggio di luce sul vetro (per montare una GIF di verifica)
    if std::env::var_os("PADDWS_SHEEN_FRAMES").is_some() {
        (app.touch, app.pad_used, app.next) = (touch, false, false);
        app.set_egg(false);
        challenge(app, 6);
        let mut play = Play::challenge(app);
        play.set_countdown_elapsed(134.0 / 60.0);
        let mut scene = Scene::Game(Box::new(play));
        app.sid_music.set_scope(false);
        app.set_music(None);
        for step in 0..27 {
            app.renderer.update_layout(&app.cfg.crt_effects);
            app.renderer.begin();
            scene.draw(app);
            app.renderer.end(app.cfg.game.white_level);
            let path = dir.join(format!("sheen_{step:02}{suffix}.png"));
            get_screen_data().export_png(&path.to_string_lossy());
            println!("{}", path.display());
            next_frame().await;
            for _ in 0..2 {
                scene.update(app, 1.0 / 60.0);
            }
        }
    }
    // sequenza di fotogrammi delle mosse tipiche nella scelta e nel VS (4.9.0-beta.4, solo PC)
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var_os("PADDWS_MOVES_FRAMES").is_some() {
        use paddws_core::PaddleKind as K;
        let _ = std::fs::create_dir_all(dir);
        app.set_egg(false);
        app.sid_music.set_scope(false);
        app.set_music(None);
        // 8 presentazioni VS (i 7 livelli della scala + OMEGA)
        let vs_cases: [(&str, usize, K, f64, usize); 8] = [
            ("vs_arcade", 0, K::Rush, 42.0 / 60.0, 62),
            ("vs_twist", 1, K::Arcade, 42.0 / 60.0, 62),
            ("vs_hammer", 2, K::Blaster, 42.0 / 60.0, 62),
            ("vs_titan", 3, K::Twist, 42.0 / 60.0, 62),
            ("vs_blaster", 4, K::Hammer, 42.0 / 60.0, 62),
            ("vs_rush", 5, K::Guardian, 42.0 / 60.0, 62),
            ("vs_guardian", 6, K::Titan, 42.0 / 60.0, 64),
            ("vs_omega", 7, K::Blaster, 192.0 / 60.0, 52),
        ];
        for (name, level, mine, start_s, steps) in vs_cases {
            challenge(app, level);
            app.paddles[0] = Some(mine);
            let mut intro = challenge_ui::Intro::new(app);
            intro.skip_to(start_s);
            let mut scene = Scene::Intro(intro);
            for step in 0..steps {
                app.renderer.update_layout(&app.cfg.crt_effects);
                app.renderer.begin();
                scene.draw(app);
                app.renderer.end(app.cfg.game.white_level);
                let path = dir.join(format!("{name}_{step:03}{suffix}.png"));
                get_screen_data().export_png(&path.to_string_lossy());
                next_frame().await;
                for _ in 0..2 {
                    let _ = scene.update(app, 1.0 / 60.0);
                }
            }
            println!("ok {name} ({steps} frame)");
        }
        // Scelta della racchetta con 4 personaggi (P1: BLASTER -> RUSH; P2: HAMMER -> GUARDIAN)
        app.run = None;
        app.players = 2;
        app.cpu = false;
        app.next = true;
        let mut pick = paddle_ui::PaddlePick::new(app);
        pick.set_demo_cursor(0, K::Blaster);
        pick.set_demo_cursor(1, K::Hammer);
        let mut scene = Scene::Paddles(pick);
        for step in 0..130 {
            if step == 62
                && let Scene::Paddles(p) = &mut scene
            {
                p.set_demo_cursor(0, K::Rush);
            }
            if step == 66
                && let Scene::Paddles(p) = &mut scene
            {
                p.set_demo_cursor(1, K::Guardian);
            }
            app.renderer.update_layout(&app.cfg.crt_effects);
            app.renderer.begin();
            scene.draw(app);
            app.renderer.end(app.cfg.game.white_level);
            let path = dir.join(format!("pick_moves_{step:03}{suffix}.png"));
            get_screen_data().export_png(&path.to_string_lossy());
            next_frame().await;
            for _ in 0..2 {
                let _ = scene.update(app, 1.0 / 60.0);
            }
        }
        println!("ok pick_moves (130 frame)");
        app.set_music(None);
        return;
    }

    // sequenza di crescita/rientro e schermate di verifica della cella ingrandita 40x40 (PC/web/MiSTer)
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var_os("PADDWS_PICK_ZOOM_FRAMES").is_some() {
        use paddws_core::PaddleKind as K;
        let _ = std::fs::create_dir_all(dir);
        app.set_egg(false);
        app.sid_music.set_scope(false);
        app.set_music(None);
        app.run = None;
        app.players = 2;
        app.cpu = false;
        app.next = true;
        // 1) Sequenza crescita/rientro (32 -> 34 -> 36 -> 38 -> 40)
        let mut pick = paddle_ui::PaddlePick::new(app);
        pick.set_demo_state([K::Arcade, K::Guardian], [false, true], false);
        let mut scene = Scene::Paddles(pick);
        for step in 0..7 {
            if step == 1
                && let Scene::Paddles(p) = &mut scene
            {
                p.set_demo_cursor(0, K::Hammer);
            }
            app.renderer.update_layout(&app.cfg.crt_effects);
            app.renderer.begin();
            scene.draw(app);
            app.renderer.end(app.cfg.game.white_level);
            let path = dir.join(format!("pick_zoom_grow_{step:02}{suffix}.png"));
            get_screen_data().export_png(&path.to_string_lossy());
            println!("{}", path.display());
            next_frame().await;
            let _ = scene.update(app, 1.0 / 60.0);
        }
        // 2) Casi di confronto con il MiSTer: celle diverse, stessa cella (2P e CPU), riga bassa con TWIST/TITAN/RUSH
        let cases = [
            ("pc_diff", [K::Hammer, K::Rush], [false, false], false, 0usize),
            ("pc_same", [K::Hammer, K::Hammer], [false, false], false, 0),
            ("pc_same_cpu", [K::Hammer, K::Hammer], [false, true], true, 0),
            // TWIST al picco verso l'alto della mossa (frame 50 = 30 delay + 20 salita) + RUSH in riga bassa
            ("pc_bottom_twist_rush", [K::Twist, K::Rush], [false, false], false, 50),
            // BLASTER in riga bassa + TITAN (48 px) a destra, e TITAN/RUSH sovrapposti in colonna
            ("pc_bottom_blaster_titan", [K::Blaster, K::Titan], [false, false], false, 0),
            ("pc_adjacent", [K::Titan, K::Rush], [false, false], false, 0),
        ];
        for (name, kinds, chosen, cpu, advance) in cases {
            app.cpu = cpu;
            let mut p = paddle_ui::PaddlePick::new(app);
            p.set_demo_state(kinds, chosen, cpu);
            let mut s = Scene::Paddles(p);
            for _ in 0..advance {
                let _ = s.update(app, 1.0 / 60.0);
            }
            app.renderer.update_layout(&app.cfg.crt_effects);
            app.renderer.begin();
            s.draw(app);
            app.renderer.end(app.cfg.game.white_level);
            let path = dir.join(format!("{name}{suffix}.png"));
            get_screen_data().export_png(&path.to_string_lossy());
            println!("{}", path.display());
            next_frame().await;
        }
        app.cpu = false;
        return;
    }

    // sequenza di fotogrammi degli effetti grafici 4.9.0-beta.2 (per montare le GIF di verifica)
    if std::env::var_os("PADDWS_FX_FRAMES").is_some() {
        // 1) Colpo MAX: screen shake + crepa grigia sul vetro + esplosione di 16 scintille
        (app.touch, app.pad_used, app.next) = (touch, false, false);
        app.set_egg(false);
        challenge(app, 6);
        let mut play = Play::challenge(app);
        play.skip_countdown();
        play.fill_challenge_demo();
        play.show_impact_demo(app, 0, crate::laser::HitStrength::Max, true, 8.0 / 60.0);
        let mut scene = Scene::Game(Box::new(play));
        app.sid_music.set_scope(false);
        app.set_music(None);
        for step in 0..32 {
            app.renderer.update_layout(&app.cfg.crt_effects);
            app.renderer.begin();
            scene.draw(app);
            app.renderer.end(app.cfg.game.white_level);
            let path = dir.join(format!("fx_max_{step:02}{suffix}.png"));
            get_screen_data().export_png(&path.to_string_lossy());
            println!("{}", path.display());
            next_frame().await;
            scene.update(app, 1.0 / 60.0);
        }
        // 2) Scintille proporzionali alla forza: prima colpo normale (4), poi forte (9), poi MAX (16)
        challenge(app, 2);
        let mut play = Play::challenge(app);
        play.skip_countdown();
        play.fill_challenge_demo();
        play.show_impact_demo(app, 0, crate::laser::HitStrength::Normal, false, 0.0);
        let mut scene = Scene::Game(Box::new(play));
        for step in 0..36 {
            if step == 12
                && let Scene::Game(p) = &mut scene
            {
                p.show_impact_demo(app, 0, crate::laser::HitStrength::Strong, false, 0.0);
            }
            if step == 24
                && let Scene::Game(p) = &mut scene
            {
                p.show_impact_demo(app, 0, crate::laser::HitStrength::Max, false, 0.0);
            }
            app.renderer.update_layout(&app.cfg.crt_effects);
            app.renderer.begin();
            scene.draw(app);
            app.renderer.end(app.cfg.game.white_level);
            let path = dir.join(format!("fx_sparks_{step:02}{suffix}.png"));
            get_screen_data().export_png(&path.to_string_lossy());
            println!("{}", path.display());
            next_frame().await;
            scene.update(app, 1.0 / 60.0);
        }
        // 3) Materializzazione della palla alla battuta
        challenge(app, 5);
        let mut play = Play::challenge(app);
        play.skip_countdown();
        play.set_serve_timer(118);
        let mut scene = Scene::Game(Box::new(play));
        for step in 0..26 {
            app.renderer.update_layout(&app.cfg.crt_effects);
            app.renderer.begin();
            scene.draw(app);
            app.renderer.end(app.cfg.game.white_level);
            let path = dir.join(format!("fx_serve_{step:02}{suffix}.png"));
            get_screen_data().export_png(&path.to_string_lossy());
            println!("{}", path.display());
            next_frame().await;
            scene.update(app, 1.0 / 60.0);
        }
        // 4) Entrata sfalsata delle due tribune uguali + frenata con fiamme lunghe
        challenge(app, 6);
        let mut play = Play::challenge(app);
        play.set_countdown_elapsed(14.0 / 60.0);
        let mut scene = Scene::Game(Box::new(play));
        for step in 0..46 {
            app.renderer.update_layout(&app.cfg.crt_effects);
            app.renderer.begin();
            scene.draw(app);
            app.renderer.end(app.cfg.game.white_level);
            let path = dir.join(format!("fx_stands_in_{step:02}{suffix}.png"));
            get_screen_data().export_png(&path.to_string_lossy());
            println!("{}", path.display());
            next_frame().await;
            for _ in 0..2 {
                scene.update(app, 1.0 / 60.0);
            }
        }
        // 5) Stazionamento tribune: 3D, ondulazione sfasata, propulsori correttivi su tutti gli assi
        challenge(app, 6);
        let mut play = Play::challenge(app);
        play.skip_countdown();
        play.set_scores([3, 2], 0);
        let mut scene = Scene::Game(Box::new(play));
        for step in 0..50 {
            app.renderer.update_layout(&app.cfg.crt_effects);
            app.renderer.begin();
            scene.draw(app);
            app.renderer.end(app.cfg.game.white_level);
            let path = dir.join(format!("fx_stands_3d_{step:02}{suffix}.png"));
            get_screen_data().export_png(&path.to_string_lossy());
            println!("{}", path.display());
            next_frame().await;
            for _ in 0..3 {
                scene.update(app, 1.0 / 60.0);
            }
        }
        // 6) Flash fotografici al match point (4-3 su 5) e raffica sul punto decisivo
        challenge(app, 6);
        let mut play = Play::challenge(app);
        play.skip_countdown();
        play.set_scores([4, 3], 0);
        let mut scene = Scene::Game(Box::new(play));
        for step in 0..48 {
            if step == 20
                && let Scene::Game(p) = &mut scene
            {
                p.trigger_stands_point(true, true);
            }
            app.renderer.update_layout(&app.cfg.crt_effects);
            app.renderer.begin();
            scene.draw(app);
            app.renderer.end(app.cfg.game.white_level);
            let path = dir.join(format!("fx_flashes_{step:02}{suffix}.png"));
            get_screen_data().export_png(&path.to_string_lossy());
            println!("{}", path.display());
            next_frame().await;
            for _ in 0..2 {
                scene.update(app, 1.0 / 60.0);
            }
        }
    }
    app.set_music(None);
}

fn print_frame_stats(frames: &[f64], refresh: Option<f64>) {
    // i primi 2 secondi (riscaldamento e misura del vsync) sono esclusi
    let mut elapsed = 0.0;
    let ms: Vec<f64> = frames
        .iter()
        .filter_map(|d| {
            elapsed += d;
            (elapsed > 2.0).then_some(d * 1000.0)
        })
        .collect();
    let mean = ms.iter().sum::<f64>() / ms.len() as f64;
    let stdev = (ms.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / ms.len() as f64).sqrt();
    let max = ms.iter().cloned().fold(0.0, f64::max);
    let late = ms.iter().filter(|v| **v > mean * 1.5).count();
    // frame persi davvero: quelli attesi alla frequenza del monitor meno quelli prodotti
    let dropped = refresh.map_or(0.0, |r| {
        (ms.iter().sum::<f64>() / 1000.0 * r - ms.len() as f64).max(0.0)
    });
    println!(
        "frames={} mean={mean:.2}ms stdev={stdev:.2} max={max:.2} late={late} dropped={dropped:.0}",
        ms.len()
    );
}

/// Ritmo dei frame.
///
/// - Con il vsync è lo scambio dei buffer a cadenzare i frame. Alcuni driver però
///   ignorano la richiesta: se succede, il frame rate viene limitato alla frequenza
///   del monitor (o a `game.fps` se la frequenza non è nota).
/// - Con il vsync funzionante il dt della simulazione viene agganciato ai multipli
///   del periodo di refresh: i frame arrivano a schermo a intervalli regolari anche
///   quando la CPU si sveglia con qualche millisecondo di ritardo, e senza
///   l'aggancio quel rumore diventerebbe un micro-scatto del movimento.
/// - L'attesa della GPU dopo lo scambio (glFinish) impedisce al driver di accodare
///   frame in anticipo: ~1 frame di latenza. Se fa perdere frame viene disattivata,
///   perché la fluidità ha la precedenza.
struct Pacer {
    vsync: bool,
    fps: u32,
    last: Option<Instant>,
    samples: Vec<f64>,
    checked: bool,
    cap: Option<Duration>,
    deadline: Option<Instant>,
    gpu_sync: bool,
    /// frequenza del monitor: letta dal sistema o stimata dalle misure
    refresh: Option<f64>,
    /// vsync verificato: il dt viene agganciato al periodo
    snap: bool,
    /// differenza accumulata tra tempo reale e tempo agganciato
    debt: f64,
    /// con `gpu_sync`, dopo la verifica iniziale: frame e loro somma da `GPU_SYNC_WINDOW` frame
    /// in qua (la verifica iniziale si fa nei menu, leggeri: le partite possono pesare di più)
    late: (u32, f64),
}

/// Frame su cui si rifà il conto per spegnere `gpu_sync` durante il gioco.
const GPU_SYNC_WINDOW: u32 = 180;

struct FrameTime {
    /// tempo reale misurato
    raw: f64,
    /// tempo con cui avanzare la simulazione
    sim: f64,
}

impl Pacer {
    fn new(vsync: bool, fps: u32) -> Self {
        let refresh = platform::refresh_rate().map(|r| r.clamp(30.0, 360.0));
        // nel browser i frame li scandisce il browser stesso: niente limite né attesa della GPU
        let cap = (!vsync && !platform::WEB).then(|| Duration::from_secs_f64(1.0 / fps.max(1) as f64));
        let gpu_sync = !platform::WEB && std::env::var_os("PADDWS_NO_GPU_SYNC").is_none();
        Self {
            vsync,
            fps,
            last: None,
            samples: Vec::new(),
            checked: false,
            cap,
            deadline: None,
            gpu_sync,
            refresh,
            snap: false,
            debt: 0.0,
            late: (0, 0.0),
        }
    }

    fn remeasure(&mut self) {
        self.late = (0, 0.0);
        self.samples.clear();
        self.checked = false;
        self.snap = false;
        self.debt = 0.0;
    }

    fn begin_frame(&mut self) -> FrameTime {
        let now = Instant::now();
        let raw = self.last.map_or(0.0, |t| (now - t).as_secs_f64());
        self.last = Some(now);
        self.check(raw);
        self.check_gpu_sync(raw);
        FrameTime {
            raw,
            sim: self.snapped(raw),
        }
    }

    fn snapped(&mut self, dt: f64) -> f64 {
        let (true, Some(refresh)) = (self.snap, self.refresh) else {
            return dt;
        };
        let period = 1.0 / refresh;
        let frames = (dt / period).round().max(1.0);
        if (dt - frames * period).abs() > period * 0.3 {
            self.debt = 0.0; // intervallo anomalo (blocco, cambio modalità): tempo reale
            return dt;
        }
        let mut sim = frames * period;
        self.debt += dt - sim;
        // il ritardo accumulato si recupera a periodi interi: nessuna deriva nel tempo
        if self.debt > period {
            self.debt -= period;
            sim += period;
        } else if self.debt < -period {
            self.debt += period;
            sim -= period;
        }
        sim
    }

    fn check(&mut self, dt: f64) {
        if self.checked || dt <= 0.0 || platform::WEB {
            return;
        }
        self.samples.push(dt);
        if self.samples.len() < 120 {
            return;
        }
        self.checked = true;
        let mut s: Vec<f64> = self.samples[20..].to_vec(); // i primi frame sono di riscaldamento
        let mean = s.iter().sum::<f64>() / s.len() as f64;
        s.sort_by(f64::total_cmp);
        let median = s[s.len() / 2];
        if !self.vsync || self.cap.is_some() {
            return;
        }
        let refresh = match self.refresh {
            Some(r) => r,
            // frequenza non nota (es. Linux): oltre 300 fps il vsync non sta agendo
            None if median < 1.0 / 300.0 => {
                println!(
                    "vsync not honored by the driver ({:.0} fps): capping at {} fps",
                    1.0 / median,
                    self.fps
                );
                self.cap = Some(Duration::from_secs_f64(1.0 / self.fps.max(1) as f64));
                return;
            }
            None => *self.refresh.insert(1.0 / median),
        };
        if median < 0.75 / refresh {
            println!(
                "vsync not honored by the driver ({:.0} fps): capping at {refresh:.0} Hz",
                1.0 / median
            );
            self.cap = Some(Duration::from_secs_f64(1.0 / refresh));
        } else if self.gpu_sync && mean > 1.02 / refresh {
            // la media (non la mediana) vede anche i frame persi sporadici
            println!(
                "frames late with GPU sync ({:.1} fps on {refresh:.0} Hz): disabling it",
                1.0 / mean
            );
            self.gpu_sync = false;
            self.remeasure();
        } else {
            self.snap = true;
        }
    }

    /// Attendere la scheda video a fine frame (`after_present`) fa lavorare processore e scheda
    /// video uno dopo l'altro: dà la risposta più pronta finché il frame ci sta, ma quando non ci
    /// sta più (sul Pi 2 del Deck le partite con vetro e tribune) fa perdere un vsync su due. Se
    /// su `GPU_SYNC_WINDOW` frame la media supera il periodo del 5% l'attesa si spegne per sempre.
    fn check_gpu_sync(&mut self, dt: f64) {
        let (true, true, Some(refresh)) = (self.gpu_sync, self.snap, self.refresh) else { return };
        if dt <= 0.0 {
            return;
        }
        self.late.0 += 1;
        self.late.1 += dt;
        if self.late.0 < GPU_SYNC_WINDOW {
            return;
        }
        let mean = self.late.1 / f64::from(self.late.0);
        self.late = (0, 0.0);
        if mean > 1.05 / refresh {
            println!("frames late with GPU sync ({:.1} fps on {refresh:.0} Hz): disabling it", 1.0 / mean);
            self.gpu_sync = false;
        }
    }

    /// Con il limite attivo attende la scadenza del frame: sleep e poi attesa attiva
    /// per l'ultimo millisecondo, così l'intervallo è regolare.
    fn wait(&mut self) {
        let Some(cap) = self.cap else { return };
        let now = Instant::now();
        let deadline = match self.deadline {
            Some(d) if d > now && d - now <= cap => d,
            _ => now + cap,
        };
        if let Some(rest) = deadline.checked_duration_since(Instant::now())
            && rest > Duration::from_millis(2)
        {
            std::thread::sleep(rest - Duration::from_millis(1));
        }
        while Instant::now() < deadline {
            std::hint::spin_loop();
        }
        self.deadline = Some(deadline + cap);
    }

    fn after_present(&self) {
        if self.gpu_sync {
            unsafe { macroquad::miniquad::gl::glFinish() };
        }
    }
}
