//! Il boato del pubblico Rust (`roar`) contro quello del core (`mister/rtl/roar.v`): stesse scritture
//! al secondo SID, passo per passo, nel riferimento `tests/roar_writes.txt` di
//! `mister/sim/sid/roar.ps1` (punti, voci di partita che prendono il chip e lo lasciano).

use paddws_sid::roar::Roar;

#[test]
fn il_boato_scrive_come_il_core() {
    let text = std::fs::read_to_string("tests/roar_writes.txt").expect("tests/roar_writes.txt");
    let mut roar = Roar::new();
    let mut free = true;
    let mut want: Vec<(u8, u8)> = Vec::new();
    let mut got: Vec<(u8, u8)> = Vec::new();
    let mut step = -1i64;
    let mut writes = 0usize;
    let check = |step: i64, roar: &mut Roar, free: bool, want: &mut Vec<(u8, u8)>, got: &mut Vec<(u8, u8)>| {
        if step < 0 {
            return;
        }
        got.clear();
        roar.step(free, &mut |r: u8, v: u8| got.push((r, v)));
        assert_eq!(got, want, "passo {step}");
        want.clear();
    };
    for line in text.lines() {
        let mut p = line.split_whitespace();
        match (p.next(), p.next()) {
            (Some("P"), Some(n)) => {
                // il passo prima è finito: le sue scritture
                check(step, &mut roar, free, &mut want, &mut got);
                step = n.parse().unwrap();
            }
            (Some("T"), _) => roar.trigger(),
            (Some("V"), Some("1")) => {
                free = false;
                roar.lost_chip();
            }
            (Some("V"), Some("0")) => free = true,
            (Some("W"), Some(r)) => {
                let v = p.next().unwrap();
                want.push((u8::from_str_radix(r, 16).unwrap(), u8::from_str_radix(v, 16).unwrap()));
                writes += 1;
            }
            _ => {}
        }
    }
    check(step, &mut roar, free, &mut want, &mut got);
    assert!(step >= 14_999 && writes > 20_000, "riferimento corto: {step} passi, {writes} scritture");
}
