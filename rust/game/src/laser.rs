//! Campo al laser (menu LASER FIELD): nelle partite della scalata di NEXT contro la CPU mezzeria e
//! punteggi prendono il colore dell'avversario e si compongono durante il conto alla rovescia. Una
//! penna di luce disegna la mezzeria dall'alto in basso lasciando scintille, poi passa sui due
//! punteggi, che compaiono al suo passaggio; alla fine tutto fa un lampo bianco e resta nel colore.
//! Riquadri dei bonus e barre delle mosse restano bianchi e ci sono già.
//!
//! Solo grafica: tempi dal conto alla rovescia, scintille con un generatore casuale loro; la partita
//! non cambia.

use macroquad::prelude::*;

/// Secondi dall'inizio del conto alla rovescia: la mezzeria dall'alto in basso, poi i punteggi di
/// sinistra e di destra, poi il lampo (centro e mezza durata). Tutto finisce prima del via (3 s).
const NET: (f32, f32) = (0.25, 1.35);
const SCORES: [(f32, f32); 2] = [(1.45, 1.75), (1.8, 2.1)];
const FLASH: (f32, f32) = (2.25, 0.15);
/// Vita delle scintille (s) e loro caduta (unità a 240 righe al secondo al quadrato).
const SPARK_LIFE: (f32, f32) = (0.25, 0.3);
const SPARK_FALL: f32 = 120.0;

/// Frazione in [0, 1] di un intervallo di tempo all'istante `e`.
fn progress(e: f32, (from, to): (f32, f32)) -> f32 {
    ((e - from) / (to - from)).clamp(0.0, 1.0)
}

/// Riga del campo (unità dall'alto, campo alto `h`) fin dove la mezzeria è già disegnata all'istante
/// `e`: sotto non c'è ancora; prima della partenza della penna niente.
pub fn net_end(e: f32, h: f32) -> f32 {
    if e < NET.0 { -1.0 } else { progress(e, NET) * h }
}

/// Quanto si vede del punteggio del lato `side` all'istante `e` (0 niente, 1 tutto).
pub fn score_shown(e: f32, side: usize) -> f32 {
    progress(e, SCORES[side])
}

/// Lampo finale all'istante `e`: quanto mezzeria e punteggi vanno verso il bianco (0-1).
pub fn flash(e: f32) -> f32 {
    (1.0 - (e - FLASH.0).abs() / FLASH.1).max(0.0)
}

/// Dove sta un punteggio: centro, rotazione (radianti, orario) e mezza larghezza del testo.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub cx: f32,
    pub cy: f32,
    pub rotation: f32,
    pub half: f32,
}

/// La punta della penna all'istante `e` sul campo largo `w` (unità, dall'alto): sulla mezzeria,
/// poi lungo un punteggio nel suo verso di lettura; None quando la penna non scrive.
pub fn pen(e: f32, w: f32, h: f32, spots: &[Spot; 2]) -> Option<Vec2> {
    if (NET.0..NET.1).contains(&e) {
        return Some(vec2(w / 2.0, progress(e, NET) * h));
    }
    let side = SCORES.iter().position(|&(from, to)| (from..to).contains(&e))?;
    let (p, s) = (progress(e, SCORES[side]), spots[side]);
    // lungo il testo, nel verso in cui si legge, ruotato come lui
    let along = (2.0 * p - 1.0) * s.half;
    let (sin, cos) = s.rotation.sin_cos();
    Some(vec2(s.cx + along * cos, s.cy + along * sin))
}

struct Spark {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    age: f32,
    white: bool,
}

/// Scintille lasciate dalla penna, con il loro generatore casuale (xorshift).
pub struct Sparks {
    list: Vec<Spark>,
    rng: u32,
}

impl Sparks {
    pub fn new(seed: u32) -> Self {
        Self { list: Vec::new(), rng: seed | 1 }
    }

    fn next(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Avanza di `dt`; con la penna in `at` ne nasce qualcuna. `u` è l'unità di un pixel arcade.
    pub fn update(&mut self, dt: f32, at: Option<Vec2>, u: f32) {
        for s in &mut self.list {
            s.age += dt;
            s.pos += s.vel * dt;
            s.vel.y += SPARK_FALL * u * dt;
        }
        self.list.retain(|s| s.age < s.life);
        if let Some(p) = at {
            for _ in 0..2 {
                if self.next() < 0.7 {
                    let (a, v) = (self.next() * std::f32::consts::TAU, (20.0 + self.next() * 70.0) * u);
                    let life = SPARK_LIFE.0 + self.next() * SPARK_LIFE.1;
                    let white = self.next() < 0.5;
                    self.list.push(Spark { pos: p, vel: vec2(a.cos() * v, a.sin() * v - 15.0 * u), life, age: 0.0, white });
                }
            }
        }
    }

    /// Le scintille, metà nel colore del campo e metà bianche, che si spengono con l'età.
    pub fn draw(&self, u: f32, color: Color) {
        for s in &self.list {
            let mut c = if s.white { WHITE } else { color };
            c.a = 1.0 - s.age / s.life;
            draw_rectangle(s.pos.x.round(), s.pos.y.round(), u, u, c);
        }
    }
}

/// La punta della penna in `p`: un alone nel colore del campo e un cuore bianco.
pub fn draw_head(p: Vec2, u: f32, color: Color) {
    for (r, a) in [(9.0, 0.15), (6.0, 0.25), (3.5, 0.45)] {
        draw_circle(p.x, p.y, r * u, Color::new(color.r, color.g, color.b, a));
    }
    draw_rectangle(p.x - u, p.y - u, 2.0 * u, 2.0 * u, WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La composizione finisce prima del via: mezzeria, poi i punteggi uno dopo l'altro, poi il lampo.
    #[test]
    fn the_field_is_composed_before_go() {
        assert!(net_end(0.0, 480.0) < 0.0);
        assert_eq!(net_end(NET.1, 480.0), 480.0);
        assert!(NET.1 <= SCORES[0].0 && SCORES[0].1 <= SCORES[1].0 && SCORES[1].1 <= FLASH.0 - FLASH.1);
        assert!(FLASH.0 + FLASH.1 < 3.0, "il conto alla rovescia dura 3 secondi");
        assert_eq!(score_shown(SCORES[0].0, 0), 0.0);
        assert_eq!(score_shown(3.0, 1), 1.0);
        assert_eq!(flash(FLASH.0), 1.0);
        assert_eq!(flash(0.0), 0.0);
    }

    /// La penna scende lungo la mezzeria e poi percorre i punteggi nel loro verso di lettura.
    #[test]
    fn the_pen_follows_the_net_and_the_scores() {
        let spots = [
            Spot { cx: 100.0, cy: 40.0, rotation: 0.0, half: 20.0 },
            Spot { cx: 300.0, cy: 40.0, rotation: std::f32::consts::FRAC_PI_2, half: 20.0 },
        ];
        let a = pen(0.5, 400.0, 480.0, &spots).unwrap();
        let b = pen(1.0, 400.0, 480.0, &spots).unwrap();
        assert_eq!(a.x, 200.0);
        assert!(b.y > a.y);
        let l = pen(SCORES[0].0 + 0.01, 400.0, 480.0, &spots).unwrap();
        assert!((l.x - 80.0).abs() < 2.0 && (l.y - 40.0).abs() < 0.01);
        let r = pen(SCORES[1].1 - 0.01, 400.0, 480.0, &spots).unwrap();
        assert!((r.x - 300.0).abs() < 0.01 && r.y > 55.0);
        assert!(pen(2.9, 400.0, 480.0, &spots).is_none());
    }
}
