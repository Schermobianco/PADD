//! Tema del gioco, scelto alla compilazione: PADD o, con la feature `padd77`, PADD 77 ("Neon Noir").
//! Stessa meccanica, stesso codice; cambiano il nome, i file dei dati, le grafiche, i testi della
//! storia, alcuni colori, gli sfondi e la musica.
//!
//! Grafiche: `asset_bytes!("titles/vs.png")` e `asset_str!("story/story.json")` includono un file
//! di `assets/`. Con la feature `padd77` un file con lo stesso percorso in `assets/padd77/` prende il
//! posto di quello di `assets/` (lo prepara build.rs in una cartella di OUT_DIR); se in
//! `assets/padd77/` non c'è, resta quello di PADD. Per aggiungere una grafica di PADD 77 basta
//! metterla in `assets/padd77/` con il percorso di quella che sostituisce. I file che esistono solo
//! in PADD 77 (per esempio `story/intro_city.png`) hanno un ripiego in build.rs finché non ci sono.

use std::sync::OnceLock;

use macroquad::prelude::Color;

/// Include i byte del file `assets/<percorso>` del tema (vedi l'inizio del modulo).
macro_rules! asset_bytes {
    ($($path:tt)*) => {
        include_bytes!(concat!(env!("PADD_ASSETS"), "/", $($path)*))
    };
}

/// Include il testo del file `assets/<percorso>` del tema (vedi l'inizio del modulo).
macro_rules! asset_str {
    ($($path:tt)*) => {
        include_str!(concat!(env!("PADD_ASSETS"), "/", $($path)*))
    };
}

/// Vero in PADD 77.
pub const PADD77: bool = cfg!(feature = "padd77");

/// Il nome del gioco, come si legge (titolo della finestra, crediti, console).
pub const NAME: &str = if PADD77 { "PADD 77" } else { "PADD" };

/// File della configurazione, accanto all'eseguibile (nel browser la chiave del localStorage).
pub const CONFIG_FILE: &str = if PADD77 { "padd77_config.json" } else { "padd_config.json" };

/// File della classifica della CHALLENGE, accanto alla configurazione.
pub const SCORES_FILE: &str = if PADD77 { "padd77_scores.json" } else { "padd_scores.json" };

/// Prefisso delle chiavi del localStorage nel browser (`paddws/padd_config.json`): PADD 77 ha le
/// sue, anche se sta sullo stesso sito.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // solo nel browser
pub const STORAGE_PREFIX: &str = if PADD77 { "padd77" } else { "paddws" };

/// Nomi dei file di prima del cambio di nome (pong_*.json), da rinominare se ci sono solo loro.
/// PADD 77 non ne ha: non deve prendersi i file di PADD.
pub const OLD_CONFIG_FILE: Option<&str> = if PADD77 { None } else { Some("pong_config.json") };
pub const OLD_SCORES_FILE: Option<&str> = if PADD77 { None } else { Some("pong_scores.json") };

/// Colore del corpo delle racchette nel bonus armato, nel bullet time e nella guida dello STEER:
/// in PADD il grigio della configurazione (`colors.lgray`), che sugli scafi scuri di PADD 77 non si
/// vedrebbe; lì il magenta neon.
pub fn paddle_state(gray: Color) -> Color {
    if PADD77 { rgb(PADD77_STATE) } else { gray }
}

/// Il magenta neon dei colori di stato di PADD 77.
pub const PADD77_STATE: [u8; 3] = [255, 42, 133];

/// Colore di accento di PADD 77 (`colors.accent` di default): il rosa del "77" del logo, lo stesso
/// magenta neon. Prende il posto del giallo di PADD in tutte le scritte di accento.
pub const ACCENT: [u8; 3] = PADD77_STATE;

/// Colori fissi dei ruoli delle racchette (`ships`): grigi, nero, segnale e ombra portata. In PADD
/// i grigi neutri; in PADD 77 il cromo scuro della tavolozza 77 (`cast_77.json`, compito 31).
pub struct ShipColors {
    pub gray: [u8; 3],
    pub gray_light: [u8; 3],
    pub dark: [u8; 3],
    pub dark_deep: [u8; 3],
    pub black: [u8; 3],
    pub signal: [u8; 3],
    pub shadow: [u8; 3],
}

pub const SHIP: ShipColors = if PADD77 {
    ShipColors {
        gray: [90, 109, 148],
        gray_light: [144, 164, 200],
        dark: [52, 65, 102],
        dark_deep: [29, 37, 66],
        black: [4, 5, 14],
        signal: [255, 210, 30],
        shadow: [4, 5, 14],
    }
} else {
    ShipColors {
        gray: [180, 180, 180],
        gray_light: [226, 226, 230],
        dark: [92, 92, 98],
        dark_deep: [52, 52, 60],
        black: [0, 0, 0],
        signal: [255, 210, 37],
        shadow: [48, 48, 58],
    }
};

/// Toni dei segni di ogni personaggio dati dalla grafica (`mark_tones` di `portraits.json`): colore
/// del personaggio, tono scuro e tono chiaro. Vuoto in PADD, dove i toni si calcolano dal colore.
static MARK_TONES: OnceLock<Vec<([u8; 3], Color, Color)>> = OnceLock::new();

/// Registra i toni dei segni (lo fa `Portraits::load`).
pub fn set_mark_tones(tones: Vec<([u8; 3], Color, Color)>) {
    let _ = MARK_TONES.set(tones);
}

/// Tono scuro e tono chiaro dei segni nel colore `mark`, se la grafica li dà (PADD 77: la rampa
/// fissa del cast, MARK_DARK e MARK_LIGHT); None se `mark` non è il colore di un personaggio o i
/// toni si calcolano.
pub fn mark_tones(mark: Color) -> Option<(Color, Color)> {
    let key = [mark.r, mark.g, mark.b].map(|v| (v * 255.0).round() as u8);
    MARK_TONES
        .get()?
        .iter()
        .find(|(accent, _, _)| *accent == key)
        .map(|&(_, dark, light)| (Color { a: mark.a, ..dark }, Color { a: mark.a, ..light }))
}

pub fn rgb(c: [u8; 3]) -> Color {
    Color::from_rgba(c[0], c[1], c[2], 255)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_of_the_two_games_are_different() {
        assert_eq!(CONFIG_FILE.ends_with("_config.json"), SCORES_FILE.ends_with("_scores.json"));
        if PADD77 {
            assert_eq!(NAME, "PADD 77");
            assert!(CONFIG_FILE.starts_with("padd77") && SCORES_FILE.starts_with("padd77"));
            assert!(OLD_CONFIG_FILE.is_none() && OLD_SCORES_FILE.is_none());
        } else {
            assert_eq!((NAME, CONFIG_FILE, SCORES_FILE, STORAGE_PREFIX), ("PADD", "padd_config.json", "padd_scores.json", "paddws"));
            assert_eq!(paddle_state(Color::from_rgba(180, 180, 180, 255)), Color::from_rgba(180, 180, 180, 255));
        }
    }
}
