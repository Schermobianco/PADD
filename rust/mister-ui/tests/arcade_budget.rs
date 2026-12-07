//! Misura e verifica il budget hardware (`ui_render.v`: 128 oggetti, 3.816 cicli/riga a 60 MHz,
//! 1.024 celle caratteri, 512 voci `lt_ram`) su tutte le schermate MiSTer con titolo a 1x e
//! strisce corte (modo 2: 7 oggetti = 6 strisce + 1 testo).

use paddws_mister_ui::{Port, Ui, map};

struct MeasurePort {
    uis: [u32; 64],
    seq: u32,
    obj_count: u32,
    objs: [(i32, i32, i32, i32); 128],
    cur_w: [u32; 8],
    max_lt: u32,
    max_tile: u32,
}

impl MeasurePort {
    fn new(uis: [u32; 64]) -> Self {
        Self {
            uis,
            seq: 1,
            obj_count: 0,
            objs: [(0, 0, 0, 0); 128],
            cur_w: [0; 8],
            max_lt: 0,
            max_tile: 0,
        }
    }

    fn band_stats(&self, y_start: i32, y_end: i32) -> (u32, i32, i32) {
        let mut active_objs = 0u32;
        for i in 0..self.obj_count as usize {
            let (ya, yb, _, _) = self.objs[i];
            if ya >= y_start && yb <= y_end {
                active_objs += 1;
            }
        }
        let mut worst_band_only = 0i32;
        let mut worst_total = 0i32;
        for y in y_start..y_end {
            let mut band_cyc = 0i32;
            let mut total_cyc = 320 + self.obj_count as i32;
            for i in 0..self.obj_count as usize {
                let (ya, yb, x0, x1) = self.objs[i];
                if y >= ya && y < yb {
                    let w = (x1 - x0).max(0);
                    total_cyc += 18 + w;
                    if ya >= y_start && yb <= y_end {
                        // formula usata nella stima del compito 23 (19 + W_vis per oggetto del titolo)
                        band_cyc += 19 + w;
                    }
                }
            }
            worst_band_only = worst_band_only.max(band_cyc);
            worst_total = worst_total.max(total_cyc);
        }
        (active_objs, worst_band_only, worst_total)
    }

    fn max_line_cycles(&self) -> (i32, i32) {
        let mut worst = 0i32;
        let mut worst_y = 0i32;
        for y in 0..240i32 {
            let mut cyc = 320 + self.obj_count as i32;
            for i in 0..self.obj_count as usize {
                let (ya, yb, x0, x1) = self.objs[i];
                if y >= ya && y < yb {
                    cyc += 18 + (x1 - x0).max(0);
                }
            }
            if cyc > worst {
                worst = cyc;
                worst_y = y;
            }
        }
        (worst, worst_y)
    }
}

impl Port for MeasurePort {
    fn read(&mut self, word: u32) -> u32 {
        if word == map::STATUS {
            map::GFX_OK
        } else if word == map::SEQ {
            self.seq
        } else if (map::UIS..map::UIS + 64).contains(&word) {
            self.uis[(word - map::UIS) as usize]
        } else {
            0
        }
    }

    fn write(&mut self, word: u32, value: u32) {
        if word == map::CTRL {
            self.obj_count = value & 0xFF;
        } else if (map::LT..map::LT + map::MAX_LT).contains(&word) {
            self.max_lt = self.max_lt.max(word - map::LT + 1);
        } else if (map::TILE..map::TILE + map::MAX_TILE).contains(&word) {
            self.max_tile = self.max_tile.max(word - map::TILE + 1);
        } else if word < map::TILE {
            let idx = (word / 8) as usize;
            let lane = (word % 8) as usize;
            self.cur_w[lane] = value;
            if lane == 7 && idx < 128 {
                let ya = (self.cur_w[0] & 0x1FF) as i32;
                let yb = ((self.cur_w[0] >> 9) & 0x1FF) as i32;
                let cx0 = (self.cur_w[3] & 0x1FF) as i32;
                let cx1 = ((self.cur_w[3] >> 9) & 0x1FF) as i32;
                let raw_x = (self.cur_w[1] & 0x7FF) as i32;
                let x = if raw_x >= 1024 { raw_x - 2048 } else { raw_x };
                let w = ((self.cur_w[1] >> 22) & 0x3FF) as i32;
                let x0 = x.max(cx0);
                let x1 = (x + w).min(cx1);
                self.objs[idx] = (ya, yb, x0, x1);
            }
        }
    }
}

fn measure(label: &str, uis: [u32; 64], title_y0: i32, title_y1: i32) {
    let mut port = MeasurePort::new(uis);
    let mut ui = Ui::new();
    ui.init(&mut port);
    assert!(ui.poll(&mut port));
    let (title_objs, title_only_cyc, title_tot_cyc) = port.band_stats(title_y0, title_y1);
    let (max_cyc, max_y) = port.max_line_cycles();
    println!(
        "{label:28} | obj={:3}/128 | titolo_obj={:2} | titolo_cyc={:3} (riga tot {:3}) | max_cyc={:4}/3816 (y={:3}) | lt={:3}/512 | tile={:3}/1024",
        port.obj_count, title_objs, title_only_cyc, title_tot_cyc, max_cyc, max_y, port.max_lt, port.max_tile
    );
    assert!(port.obj_count < map::MAX_OBJ, "{label}: troppi oggetti {}", port.obj_count);
    assert_eq!(title_objs, 7, "{label}: il titolo 1x deve usare 7 oggetti (6 strisce + 1 testo)");
    assert!(max_cyc < 3816, "{label}: troppi cicli/riga {max_cyc}");
    assert!(port.max_lt <= map::MAX_LT, "{label}: troppe voci lt {}", port.max_lt);
    assert!(port.max_tile <= map::MAX_TILE, "{label}: troppi caratteri {}", port.max_tile);
}

#[test]
fn arcade_screens_budget_matches_estimates() {
    // 1a. HIGH SCORES (attract, nessuna riga evidenziata, tutte le righe accese, INSERT COIN visibile)
    let mut hs_att = [0u32; 64];
    hs_att[0] = 12 | (250 << 4) | (10 << 15) | (1 << 26) | (1 << 28);
    hs_att[4] = 15 << 24; // nessun highlight
    for i in 0..8 {
        hs_att[8 + 2 * i] = (7u32.saturating_sub(i as u32 / 2)) << 18;
        hs_att[9 + 2 * i] = 0x0020_0000 - (i as u32) * 0x0002_0000;
    }
    measure("HIGH SCORES (attract)", hs_att, 20, 28);

    // 1b. HIGH SCORES (riga 3 evidenziata con scacchiera, scintille e riflesso)
    let mut hs_hl = hs_att;
    hs_hl[4] = 2 << 24;
    measure("HIGH SCORES (highlight)", hs_hl, 20, 28);

    // 2a. PICK 3 BONUSES (stato intermedio: P1 2/3, P2 1/3)
    let mut pb_mid = [0u32; 64];
    pb_mid[0] = 7 | (20 << 4) | (10 << 15) | (1 << 26) | (1 << 28);
    pb_mid[7] = 2 | (4 << 3) | (0b000011 << 6) | (0b001000 << 12);
    measure("PICK 3 BONUSES (mid)", pb_mid, 16, 24);

    // 2b. PICK 3 BONUSES (READY! con 4 scintille e nastro dorato)
    let mut pb_rdy = [0u32; 64];
    pb_rdy[0] = 7 | (20 << 4) | (10 << 15) | (1 << 26) | (1 << 28);
    pb_rdy[7] = 2 | (5 << 3) | (0b000111 << 6) | (0b111000 << 12) | (1 << 22);
    measure("PICK 3 BONUSES (READY!)", pb_rdy, 16, 24);

    // 3a. LEVEL 4 CLEAR (TITAN con PERFECT e P2 PRESS START)
    let mut lc_titan = [0u32; 64];
    lc_titan[0] = 9 | (60 << 4) | (10 << 15) | (1 << 26) | (1 << 28);
    lc_titan[2] = 3 | (1 << 16) | (1 << 19); // level=3 (LEVEL 4), active, perfect
    lc_titan[3] = 12_000;
    measure("LEVEL 4 CLEAR (TITAN+PERF)", lc_titan, 38, 46);

    // 3b. CHAMPION! (livello 7, titolo corto 9 caratteri, con PERFECT)
    let mut lc_champ = lc_titan;
    lc_champ[2] = 6 | (1 << 16) | (1 << 19);
    measure("LEVEL CLEAR (CHAMPION!)", lc_champ, 38, 46);

    // 3c. OMEGA CLEAR! (livello 8, 12 caratteri, con PERFECT)
    let mut lc_omega = lc_titan;
    lc_omega[2] = 7 | (1 << 16) | (1 << 19);
    lc_omega[3] = 552_210;
    measure("LEVEL CLEAR (OMEGA CLEAR!)", lc_omega, 38, 46);

    // 4. FINAL SCORE (stage 2: SCORE, CHAMPION BONUS e riquadro TOTAL visibili)
    let mut fs = [0u32; 64];
    fs[0] = 15 | (120 << 4) | (10 << 15) | (1 << 26) | (1 << 28);
    fs[41] = 120 | (2 << 11) | (2 << 19); // pf=120, part=2 (P_SCORE), stage=2
    fs[42] = 1_234_560;
    fs[43] = 7_000;
    fs[44] = 1_241_560;
    measure("FINAL SCORE (stage 2)", fs, 30, 38);

    // 5. PICK YOUR PILOT (scelta personaggio, stella cadente, celle 40x40)
    let mut pp = [0u32; 64];
    pp[0] = 7 | (50 << 4) | (10 << 15) | (1 << 26) | (1 << 28);
    pp[7] = 1 << 26;
    pp[28] = 6; // GUARDIAN vs ARCADE
    measure("PICK YOUR PILOT", pp, 20, 28);

    // 6. YOUR OPPONENTS (sfilata del finale, tutti e 8 gli avversari con timbro)
    let mut op = [0u32; 64];
    op[0] = 15 | (200 << 4) | (10 << 15) | (1 << 26) | (1 << 28);
    op[41] = 200 | (1 << 11) | (16 << 14); // part=1 (P_PARADE), 16 battute
    op[45] = 1 << 9; // OMEGA battuto
    measure("YOUR OPPONENTS (parade)", op, 28, 36);

    // 7. HOW TO PLAY (mosse speciali, joystick)
    let mut ht = [0u32; 64];
    ht[0] = 13 | (20 << 4) | (10 << 15) | (1 << 26) | (1 << 28);
    measure("HOW TO PLAY", ht, 8, 16);

    // 8. JUKEBOX (brano OMEGA con 3 oscilloscopi)
    let mut jb = [0u32; 64];
    jb[0] = 3 | (40 << 4) | (10 << 15) | (1 << 26) | (1 << 28);
    jb[45] = (1 << 8) | (8 << 23) | (1 << 30); // jukebox=1, track=8 (OMEGA), playing=1
    measure("JUKEBOX (OMEGA)", jb, 12, 20);

    // 9. NEW RECORD! (inserimento iniziali)
    let mut nr = [0u32; 64];
    nr[0] = 11 | (20 << 4) | (10 << 15) | (1 << 26) | (1 << 28);
    nr[4] = 125_000;
    measure("NEW RECORD!", nr, 28, 36);

    // 10. CONTINUE? (conto alla rovescia)
    let mut ct = [0u32; 64];
    ct[0] = 10 | (20 << 4) | (10 << 15) | (1 << 26) | (1 << 28);
    ct[2] = 5 << 21; // cifra 5
    measure("CONTINUE?", ct, 40, 48);
}
