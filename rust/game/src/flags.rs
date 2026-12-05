//! Bandiere delle nazioni dei giocatori della partita online: `assets/flags/flags.png` le tiene
//! tutte in una griglia, `flags.txt` ne dà sigla e nome nello stesso ordine (li genera
//! `tools/gen_flag_assets.py`).

use macroquad::prelude::*;

/// Pixel di una bandiera e bandiere per riga della griglia.
pub const W: f32 = 16.0;
pub const H: f32 = 11.0;
const COLS: usize = 16;

const NAMES: &str = include_str!("../../../assets/flags/flags.txt");

/// Sigla (due lettere maiuscole) e nome di ogni bandiera, nell'ordine della griglia, che è
/// quello alfabetico delle sigle.
fn names() -> Vec<(&'static str, &'static str)> {
    NAMES.lines().filter_map(|line| line.split_once(' ')).collect()
}

pub struct Flags {
    texture: Texture2D,
    list: Vec<(&'static str, &'static str)>,
}

impl Flags {
    pub fn load() -> Self {
        let bytes = include_bytes!("../../../assets/flags/flags.png");
        let image = Image::from_file_with_format(bytes, Some(ImageFormat::Png)).expect("bandiere PNG incluse");
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest);
        Self { texture, list: names() }
    }

    /// Sigla e nome di tutte le bandiere, in ordine di sigla.
    pub fn list(&self) -> &[(&'static str, &'static str)] {
        &self.list
    }

    /// Posto della bandiera `code` in `list`, se c'è.
    pub fn index(&self, code: &str) -> Option<usize> {
        self.list.binary_search_by(|(c, _)| (*c).cmp(code)).ok()
    }

    /// Disegna la bandiera `code` con il centro in (`cx`, `cy`) e i pixel larghi `px`. False se
    /// la bandiera non c'è: non disegna niente.
    pub fn draw(&self, code: &str, cx: f32, cy: f32, px: f32) -> bool {
        let Some(i) = self.index(code) else { return false };
        let source = Rect::new((i % COLS) as f32 * W, (i / COLS) as f32 * H, W, H);
        let params = DrawTextureParams {
            dest_size: Some(vec2(W * px, H * px)),
            source: Some(source),
            ..Default::default()
        };
        draw_texture_ex(&self.texture, (cx - W * px / 2.0).round(), (cy - H * px / 2.0).round(), WHITE, params);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// L'elenco è quello che `index` si aspetta: sigle di due lettere maiuscole, in ordine e
    /// senza doppioni, ognuna con il suo nome.
    #[test]
    fn list_is_sorted_and_complete() {
        let list = names();
        assert_eq!(list.len(), NAMES.lines().count());
        assert!(list.len() > 200);
        for pair in list.windows(2) {
            assert!(pair[0].0 < pair[1].0, "{} prima di {}", pair[0].0, pair[1].0);
        }
        for (code, name) in list {
            assert!(code.len() == 2 && code.bytes().all(|b| b.is_ascii_uppercase()), "sigla {code}");
            assert!(!name.is_empty() && name.len() <= 26, "nome di {code}");
        }
    }
}
