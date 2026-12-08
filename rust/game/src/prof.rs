//! Tempi per fase del frame, solo con `--bench`: aggiornamento, disegno (la parte che macroquad
//! prepara sul processore) e consegna (`next_frame`: i disegni mandati alla scheda video, lo
//! scambio dei buffer e l'attesa del vsync), più le voci del disegno della partita (sfondo,
//! tribune, riflesso nel vetro...). Senza `--bench` `time` chiama solo la funzione.
//!
//! Con `PADDWS_PROF_GPU=1` (`enable_gpu`) ogni voce manda alla scheda video i disegni preparati e
//! ne aspetta la fine, prima e dopo: il tempo di una voce comprende anche il lavoro della scheda
//! video per i suoi disegni. Spezza il frame in più passate (sul Pi più lente, per il caricamento
//! e il salvataggio dei tile), quindi il totale cresce: serve a confrontare le voci, non a misurare
//! il frame.

use std::cell::{Cell, RefCell};

use crate::platform::Instant;

thread_local! {
    /// None: misura spenta; altrimenti per voce (nell'ordine in cui compare) la somma dei tempi
    /// in secondi e il numero di frame
    static TOTALS: RefCell<Option<Vec<(&'static str, f64)>>> = const { RefCell::new(None) };
    /// misura con l'attesa della scheda video (`enable_gpu`)
    static GPU: Cell<bool> = const { Cell::new(false) };
}

/// Accende l'attesa della scheda video a ogni voce (vedi in cima).
pub fn enable_gpu() {
    GPU.with(|g| g.set(true));
}

/// Manda alla scheda video i disegni preparati da macroquad e aspetta che li abbia finiti.
fn gpu_finish() {
    // SAFETY: si chiama dal thread del gioco, fra un disegno e l'altro, come il resto di macroquad
    unsafe {
        macroquad::window::get_internal_gl().flush();
        macroquad::miniquad::gl::glFinish();
    }
}

/// Accende la misura.
pub fn enable() {
    TOTALS.with(|t| *t.borrow_mut() = Some(Vec::new()));
}

/// Somma il tempo di `seconds` secondi alla voce `name`.
pub fn add(name: &'static str, seconds: f64) {
    TOTALS.with(|t| {
        if let Some(v) = t.borrow_mut().as_mut() {
            match v.iter_mut().find(|(n, _)| *n == name) {
                Some((_, s)) => *s += seconds,
                None => v.push((name, seconds)),
            }
        }
    });
}

/// Esegue `f` e ne somma il tempo alla voce `name` (se la misura è accesa).
pub fn time<R>(name: &'static str, f: impl FnOnce() -> R) -> R {
    if !TOTALS.with(|t| t.borrow().is_some()) {
        return f();
    }
    let gpu = GPU.with(Cell::get);
    if gpu {
        gpu_finish();
    }
    let start = Instant::now();
    let r = f();
    if gpu {
        gpu_finish();
    }
    add(name, start.elapsed().as_secs_f64());
    r
}

/// Azzera le somme (dopo il riscaldamento).
pub fn reset() {
    TOTALS.with(|t| {
        if let Some(v) = t.borrow_mut().as_mut() {
            v.clear();
        }
    });
}

/// Le medie per frame in millisecondi su `frames` frame, una riga.
pub fn report(frames: usize) -> String {
    TOTALS.with(|t| {
        let t = t.borrow();
        let Some(v) = t.as_ref() else { return String::new() };
        v.iter()
            .map(|(n, s)| format!("{n}={:.2}ms", s * 1000.0 / frames.max(1) as f64))
            .collect::<Vec<_>>()
            .join(" ")
    })
}
