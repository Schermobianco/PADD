//! Banco dello sfondo animato (build con BACKDROPS, bgeng.s): con il motore acceso il frame gira
//! con gli interrupt veri (`Cpu::irq`): l'interrupt della riga 250 (irq_handler), quelli del
//! cambio a metà racchetta e quelli delle fasce (timer B del CIA1), il ciclo di play_main con
//! `bg_run` al posto di `frame`, il pianificatore e il tema dalla ROM del banco come sono
//! (trampolino BG_CALL, cancelli sulle righe, attesa dell'interrupt delle racchette). Qui: come
//! accenderlo e spegnerlo, i conti per frame (fasce disegnate, perse, sospese, piano non
//! partito), i controlli (sprite del gioco mai toccati dalle fasce, nessun frame in ritardo per il
//! pianificatore, stato rimesso all'uscita) e `bgrun`, la partita libera da confrontare con VICE.

use paddws_c64::cpu6502::{CAT_BAND, CAT_GAME, CAT_GIRQ, CAT_NONE, CAT_PLAN, CAT_RCOPY, CAT_RUN, CAT_TICK};
use paddws_c64::{Machine, frame_budget, frame_cycles, line_cycles, ntsc, raster_lines};

/// Cicli dal ritorno dell'interrupt del frame alla chiamata di bg_run (resto del giro di attesa,
/// lda #0 / sta frame_flag; il JSR lo conta `call`).
pub const LOOP_TAIL: u64 = 15;
/// il codice del motore a BG_X (bg.inc): fino a r15 spegnimento, registri del frame e bg_rst; nel
/// contratto a 3 celle bg_spec, bg_cregs e i gestori che non stanno nel blocco ($EB20-$EBFF)
const BG_X: u16 = 0xEB20;
const BG_XEND: u16 = 0xEBFF;

// sonde
const P_COM: u8 = 0;
const P_KILL: u8 = 1;
const P_MSKIP: u8 = 2;
const P_SKIP: u8 = 3;
const P_RET: u8 = 4;
const P_FRAME: u8 = 5;
const P_END: u8 = 6;
const P_RTI: u8 = 7;
/// ingresso a contatto bg_ctK (in MAIN, TITAN): la sonda è P_CT + K, la fascia K (X lì è quello
/// dell'interrotto); spenta, bg_ctK salta a bg_kill (P_KILL), disegnata arriva al rti di bg_epx
const P_CT: u8 = 8;
/// fascia con celle cedute al gioco (bg_spec): A è il suo `T_W` (bit 5-7 gli sprite 5-7 ceduti),
/// X la fascia + 1
const P_SPEC: u8 = 16;
/// la catena trovata fuori passo alla riga 250 e rimessa (bg_ffix, formato 2)
const P_FFIX: u8 = 17;
/// un gestore che ha trovato il raster oltre la finestra della sua fascia e non ha scritto
/// (bg_lxx, o bg_lx se manca: formato 2)
const P_LATEX: u8 = 18;

/// La sonda è un ingresso a contatto (P_CT + K).
fn is_ct(p: u8) -> bool {
    (P_CT..P_CT + 8).contains(&p)
}

/// Indirizzi del motore nella build (il blocco in RAM ha gli stessi corpi per tutti i temi; bg_run e
/// bg_skip cambiano con il tema: si prendono da quello acceso).
#[derive(Clone, Default)]
pub struct Addr {
    pub p_frame: u16,
    pub frame: u16,
    pub com: u16,
    /// bg_kill (`jmp bg_epx` delle fasce spente): 0 se la build non l'ha (tolto dopo m7)
    pub kill: u16,
    /// rti alla fine dei gestori di fascia (bg_epx + 3)
    pub rti: u16,
    pub mskip: Option<u16>,
    /// la fascia con celle cedute al gioco (bg_spec, dal motore delle celle sugli sprite 5-7)
    pub spec: Option<u16>,
    /// bg_hold e bg_ok (variabili dei motori fino a G2; nel contratto a 3 celle non ci sono)
    pub hold: Option<u16>,
    pub ok: Option<u16>,
    /// c'è bg_rst (motori fino a r15): il codice a BG_X rimette i registri del gioco e le sue
    /// scritture non sono celle; senza (G1 e dopo) a BG_X c'è codice delle fasce
    pub rst: bool,
    /// i rti dei gestori di fascia generati (bg_hr<k>, contratto a 3 celle), di tutti i temi
    hrs: Vec<u16>,
    /// le tabelle delle parti a comparsa (T_PM: per fascia bit 5-7 le celle a comparsa, bit 0 la
    /// fascia tutta a comparsa) e il byte delle parti a comparsa in uso (BG_POPU: bit K la fascia
    /// K), se la build le ha
    pop: Option<(u16, u16)>,
    /// le stesse parti a comparsa per fascia dalle costanti del tema (BG_POPk del `.inc`): T_PM non
    /// serve più nel blocco; con il `.inc` vale questa, se no T_PM dalla memoria
    pop_tab: Option<[u8; 8]>,
    /// ingressi del tema caricato per il profilo per categorie (`cat_install`)
    cat: Vec<(u16, u8)>,
    pub on: u16,
    pub irq_frame: u16,
    pub irq_stage: u16,
    pub irq_handler: u16,
    pub irq_kernal: u16,
    pub voice: Option<u16>,
    pub ef_copy: u16,
    skips: Vec<u16>,
    /// (bg_run, bg_skip) dello stesso tipo, in ordine nel file delle etichette (ogni tema li ha
    /// vicini, e lo stesso bg_run può essere di più tipi); bg_skipc, dove salta bg_skip
    pairs: Vec<(u16, u16)>,
    skipc: Option<u16>,
    /// ingressi a contatto (fascia K, bg_ctK), nei temi che li hanno
    cts: Vec<(u8, u16)>,
    /// il loro codice: da bg_ctK all'etichetta dopo (per `bg_log`)
    ct_code: Vec<(u16, u16)>,
    /// le etichette del motore per tema (vedi `select`)
    groups: Vec<ThemeLabels>,
    /// la riparazione della catena del tema caricato (bg_ffix, bg_lxx o bg_lx), se c'è
    ffix: Option<u16>,
    lates: Vec<u16>,
    /// le etichette del motore a BG_X (bg_ffix, bg_lxx, bg_spec, bg_fr, ...): lo stesso indirizzo
    /// in tutti i temi in formato 2, fuori dai gruppi per tema (nel file delle etichette stanno
    /// vicine al bg_slots di un altro tema)
    bgx: Vec<(String, u16)>,
}

impl Addr {
    /// None se la build non ha il motore.
    pub fn new(m: &Machine) -> Option<Self> {
        let p_frame = m.try_addr("bg_p_frame")?;
        let all = m.sorted_labels();
        let first = |n: &str| all.iter().find(|(_, s)| s == n).map(|&(a, _)| a);
        // (nel contratto a 3 celle bg_com è la parte comune a tabelle: un tema può non averla)
        let com = first("bg_com").unwrap_or(0);
        // la variabile bg_hold (non l'etichetta del motore)
        let hold = all.iter().filter(|(_, s)| s == "bg_hold").map(|&(a, _)| a).min();
        // mux_line::voice: bit $FFFB (o l'operando del motore)
        let voice = all.iter().filter(|(_, s)| s == "voice").map(|&(a, _)| a).find(|&a| m.cpu.mem[a as usize] == 0x2C);
        Some(Self {
            p_frame,
            frame: m.addr("frame"),
            com,
            kill: first("bg_kill").unwrap_or(0),
            rti: first("bg_epx")? + 3,
            mskip: first("bg_mskip"),
            spec: first("bg_spec"),
            hold,
            ok: m.try_addr("bg_ok"),
            rst: first("bg_rst").is_some(),
            hrs: all
                .iter()
                .filter(|(_, s)| s.strip_prefix("bg_hr").is_some_and(|k| k.parse::<u8>().is_ok()))
                .map(|&(a, _)| a)
                .collect(),
            // (quelle del tema caricato: `select`)
            pop: None,
            pop_tab: None,
            cat: Vec::new(),
            on: m.addr("bg_on"),
            irq_frame: m.addr("irq_frame"),
            irq_stage: m.addr("irq_stage"),
            irq_handler: m.addr("irq_handler"),
            irq_kernal: m.addr("irq_kernal"),
            voice,
            ef_copy: m.addr("ef_copy"),
            skips: all.iter().filter(|(_, s)| s == "bg_skip").map(|&(a, _)| a).collect(),
            pairs: run_skip_pairs(m),
            skipc: m.try_addr("bg_skipc"),
            ct_code: all
                .iter()
                .enumerate()
                .filter(|(_, (_, s))| s.strip_prefix("bg_ct").is_some_and(|k| k.parse::<u8>().is_ok()))
                .map(|(i, &(a, _))| {
                    let end = all[i + 1..].iter().map(|&(b, _)| b).find(|&b| b > a).unwrap_or(a + 0x100);
                    (a, (end - 1).min(a + 0xFF))
                })
                .collect(),
            cts: all
                .iter()
                .filter_map(|(a, s)| s.strip_prefix("bg_ct")?.parse::<u8>().ok().filter(|&k| k < 8).map(|k| (k, *a)))
                .collect(),
            groups: theme_labels(m),
            ffix: None,
            lates: Vec::new(),
            bgx: all.iter().filter(|(a, _)| (BG_X..=BG_XEND).contains(a)).map(|(a, s)| (s.clone(), *a)).collect(),
        })
    }

    /// All'accensione: le sonde del tema caricato (le sue etichette, non quelle del primo tema del
    /// file). Il suo bg_slots, se lo trova; se no restano le etichette di prima (le prime del file).
    pub fn select(&mut self, m: &Machine) -> Option<u16> {
        let g = loaded_theme(m, &self.groups)?;
        let t = self.groups[g].clone();
        if std::env::var_os("PADDWS_C64_BG_SELDBG").is_some() {
            eprintln!("sonde del tema caricato (gruppo {g} di {}): {t:?}", self.groups.len());
        }
        if let Some(k) = t.kill {
            self.kill = k;
        }
        if let Some(e) = t.epx {
            self.rti = e + 3;
        }
        self.com = t.com.unwrap_or(0);
        self.mskip = t.mskip;
        self.cts = t.cts;
        self.hrs = t.hrs;
        // (le etichette a BG_X: del tema caricato se è in formato 2, cioè con ingressi da 9 byte;
        // bg_ffix e bg_lxx solo se in memoria c'è il loro codice, `lda #0 / sta $dc0f`)
        let f2 = slot_len(m, t.slots) == 9;
        let bgx = |n: &str| -> Vec<u16> { self.bgx.iter().filter(|(s, _)| f2 && s == n).map(|&(_, a)| a).collect() };
        let stops = |a: &u16| m.cpu.mem[*a as usize..*a as usize + 5] == [0xA9, 0x00, 0x8D, 0x0F, 0xDC];
        // (bg_spec: quella del tema caricato comincia con `lda T_W - 1,x` ($BD); i temi a comparsa
        // l'hanno due byte più avanti, e alla prima etichetta c'è l'operando di un `jmp`)
        let spec = bgx("bg_spec")
            .into_iter()
            .find(|a| m.cpu.mem[*a as usize] == 0xBD)
            .or_else(|| bgx("bg_spec").first().copied());
        let ffix = bgx("bg_ffix").into_iter().find(stops);
        // (bg_lx dei gestori generati salta a bg_lxx, dove arriva anche bg_com: si conta lì)
        let lxx: Vec<u16> = bgx("bg_lxx").into_iter().filter(stops).collect();
        self.spec = t.spec.or(spec);
        self.ffix = t.ffix.or(ffix);
        self.lates = if lxx.is_empty() { t.lates } else { lxx };
        // (BG_POPU: l'etichetta, se c'è, se no $C7E9 del contratto; le parti a comparsa per fascia
        // dal `.inc` del tema, se no da T_PM)
        self.pop_tab = pop_table(m, cur_theme(m));
        let popu = m.try_addr("BG_POPU").unwrap_or(0xC7E9);
        self.pop = if self.pop_tab.is_some() { Some((0, popu)) } else { t.tpm.map(|p| (p, popu)) };
        self.cat = t.cat;
        Some(t.slots)
    }

    /// Le parti a comparsa ora: (BG_POPU, per fascia celle a comparsa | 1 se tutta a comparsa).
    fn pop_now(&self, m: &Machine) -> Option<(u8, [u8; 8])> {
        let (t, u) = self.pop?;
        let tp = self.pop_tab.unwrap_or_else(|| {
            let mut tp = [0u8; 8];
            tp.copy_from_slice(&m.cpu.mem[t as usize..t as usize + 8]);
            tp
        });
        Some((m.cpu.mem[u as usize], tp))
    }

    /// Il motore è acceso: bg_p_frame chiama bg_run (l'indirizzo).
    pub fn engine(&self, m: &Machine) -> Option<u16> {
        let to = m.cpu.read16(self.p_frame + 1);
        (to != self.frame).then_some(to)
    }

    /// Il ritorno da frame in bg_run (dopo il suo jsr frame, fra le prime istruzioni).
    pub fn ret_of(&self, m: &Machine, run: u16) -> u16 {
        let [lo, hi] = self.frame.to_le_bytes();
        (run..run + 16).find(|&a| m.cpu.mem[a as usize..a as usize + 3] == [0x20, lo, hi]).map_or(run + 3, |a| a + 3)
    }

    /// Il bg_skip del tipo acceso: fra le coppie con questo bg_run, quella che in memoria (il
    /// blocco del tipo caricato) a bg_skip ha il salto a bg_skipc (o, con BG_COUNT, l'inc che lo
    /// precede); senza coppie il bg_skip più basso sopra bg_run.
    fn skip_of(&self, m: &Machine, run: u16) -> u16 {
        let jmp_skipc = |a: u16| {
            let mem = &m.cpu.mem;
            let at = a as usize;
            self.skipc.is_some_and(|s| mem[at] == 0x4C && u16::from_le_bytes([mem[at + 1], mem[at + 2]]) == s) || mem[at] == 0xEE
        };
        let mine: Vec<u16> = self.pairs.iter().filter(|p| p.0 == run).map(|p| p.1).collect();
        mine.iter()
            .copied()
            .find(|&s| jmp_skipc(s))
            .or_else(|| mine.first().copied())
            .unwrap_or_else(|| self.skips.iter().copied().filter(|&a| a > run).min().unwrap_or(0))
    }
}

/// Le etichette del motore di un tema (ogni tema ha le sue, con gli stessi nomi: i temi in formato 2
/// hanno gestori generati e il blocco in RAM diverso). Dal file delle etichette: ogni occorrenza va
/// al bg_slots più vicino nel file (i simboli di un tema stanno insieme, come per `run_skip_pairs`).
#[derive(Clone, Default, Debug)]
struct ThemeLabels {
    slots: u16,
    r: Option<u16>,
    kill: Option<u16>,
    epx: Option<u16>,
    com: Option<u16>,
    mskip: Option<u16>,
    spec: Option<u16>,
    tpm: Option<u16>,
    cts: Vec<(u8, u16)>,
    hrs: Vec<u16>,
    ffix: Option<u16>,
    lates: Vec<u16>,
    cat: Vec<(u16, u8)>,
}

fn theme_labels(m: &Machine) -> Vec<ThemeLabels> {
    let text = std::fs::read_to_string(m.build.join("paddws.lbl")).unwrap_or_default();
    let rows: Vec<(usize, String, u16)> = text
        .lines()
        .enumerate()
        .filter_map(|(i, l)| {
            let mut p = l.split_whitespace();
            let (_, a, n) = (p.next()?, p.next()?, p.next()?);
            Some((i, n.trim_start_matches('.').to_string(), u16::from_str_radix(a, 16).ok()?))
        })
        .collect();
    let anchors: Vec<(usize, u16)> = rows.iter().filter(|r| r.1 == "bg_slots").map(|r| (r.0, r.2)).collect();
    let mut out: Vec<ThemeLabels> = anchors.iter().map(|&(_, a)| ThemeLabels { slots: a, ..Default::default() }).collect();
    if anchors.is_empty() {
        return out;
    }
    for (i, n, a) in &rows {
        // (quelle a BG_X sono di tutti i temi in formato 2: `Addr::bgx`)
        if (BG_X..=BG_XEND).contains(a) {
            continue;
        }
        let g = anchors.iter().enumerate().min_by_key(|(_, (l, _))| l.abs_diff(*i)).map_or(0, |(g, _)| g);
        let t = &mut out[g];
        let num = |p: &str| n.strip_prefix(p).and_then(|k| k.parse::<u8>().ok()).filter(|&k| k < 8);
        match n.as_str() {
            "bg_r" => t.r = Some(*a),
            "bg_kill" => t.kill = Some(*a),
            "bg_epx" => t.epx = Some(*a),
            "bg_com" => t.com = Some(*a),
            "bg_mskip" => t.mskip = Some(*a),
            "bg_spec" => t.spec = Some(*a),
            "T_PM" => t.tpm = Some(*a),
            "bg_ffix" => t.ffix = Some(*a),
            "bg_lx" => t.lates.push(*a),
            "th_tick" => t.cat.push((*a, CAT_TICK)),
            "bg_rcopy" => t.cat.push((*a, CAT_RCOPY)),
            "bg_plan" | "bg_th0" | "bg_load" | "bg_more" => t.cat.push((*a, CAT_PLAN)),
            "bg_run" => t.cat.push((*a, CAT_RUN)),
            _ => {
                if let Some(k) = num("bg_ct") {
                    t.cts.push((k, *a));
                } else if num("bg_hr").is_some() {
                    t.hrs.push(*a);
                } else if num("bg_late").is_some() {
                    t.lates.push(*a);
                }
            }
        }
    }
    out
}

/// Il tema caricato: il primo gruppo di etichette che corrisponde alla memoria (ingressi a
/// bg_slots, `jmp` a bg_r, a bg_kill, se c'è, `jmp bg_epx` dello stesso tema, rti a bg_epx + 3).
fn loaded_theme(m: &Machine, groups: &[ThemeLabels]) -> Option<usize> {
    let mem = &m.cpu.mem;
    groups.iter().position(|t| {
        let (Some(r), Some(epx)) = (t.r, t.epx) else { return false };
        let [lo, hi] = epx.to_le_bytes();
        let s = t.slots as usize;
        s < 0xFFF0
            && mem[s..s + 5] == [0x48, 0xAD, 0x19, 0xD0, 0x30]
            && mem[r as usize] == 0x4C
            && t.kill.is_none_or(|kill| mem[kill as usize..kill as usize + 3] == [0x4C, lo, hi])
            && mem[epx as usize + 3] == 0x40
    })
}

/// Le coppie (bg_run, bg_skip) dal file delle etichette, nel suo ordine: per ogni bg_run il
/// bg_skip più vicino nel file (i simboli di un tema stanno insieme).
fn run_skip_pairs(m: &Machine) -> Vec<(u16, u16)> {
    let text = std::fs::read_to_string(m.build.join("paddws.lbl")).unwrap_or_default();
    let rows: Vec<(usize, &str, u16)> = text
        .lines()
        .enumerate()
        .filter_map(|(i, l)| {
            let mut p = l.split_whitespace();
            let (_, a, n) = (p.next()?, p.next()?, p.next()?);
            let n = n.trim_start_matches('.');
            (n == "bg_run" || n == "bg_skip").then(|| (i, n, u16::from_str_radix(a, 16).unwrap_or(0)))
        })
        .collect();
    rows.iter()
        .filter(|r| r.1 == "bg_run")
        .filter_map(|&(i, _, run)| {
            rows.iter().filter(|r| r.1 == "bg_skip").min_by_key(|r| r.0.abs_diff(i)).map(|r| (run, r.2))
        })
        .collect()
}

/// Marcatori delle fasi (BG_PHASE): nome, etichetta dove sta (RUN: prima di jsr run_scene, in
/// fondo a frame, subito prima di scene_done).
const MARKERS: [(&str, &str); 9] = [
    ("RUN", ""),
    ("MATCH", "match_step"),
    ("BALL", "ball_tick"),
    ("BOUNCE", "bounce"),
    ("DASH", "dash_after"),
    ("SCENE", "scene_done"),
    ("HUD", "next_hud"),
    ("OM", "om_tick"),
    ("TRAIL", "trail_end"),
];

/// Profilo dei gestori (`cpu6502::HProf`), all'accensione: le parti per PC. 0 interrupt e
/// ingresso, 1 parte comune (bg_com), 2 corpi degli sprite (bg_e0-bg_e3), 3 seguito (bg_den,
/// bg_rd, bg_rdx), 4 registri comuni (bg_c, bg_f0-bg_f4), 5 ripristino (bg_rst), 6 fascia spenta
/// (bg_kill, bg_xkill), 7 uscita (bg_dd, bg_epx, rti), 8 interrupt annidati, 9 altro.
/// Profilo per categorie (`cpu6502::CatProf`, PADDWS_C64_FRAMELOG): gli ingressi del programma
/// (frame, irq_stage, bg_plancall) e quelli del tema caricato (`theme`), ognuno con le categorie
/// in cui vale (la ROM del tema copre MAIN agli stessi indirizzi).
pub fn cat_install(m: &mut Machine, theme: &[(u16, u8)]) {
    let bit = |c: u8| 1u8 << c;
    let mut e = vec![(0u8, 0u8); 0x10000];
    let mut put = |a: Option<u16>, c: u8, ok: u8| {
        if let Some(a) = a {
            e[a as usize] = (c, ok);
        }
    };
    put(m.try_addr("frame"), CAT_GAME, bit(CAT_NONE) | bit(CAT_RUN));
    put(m.try_addr("irq_stage"), CAT_GIRQ, bit(CAT_BAND));
    put(m.try_addr("bg_plancall"), CAT_PLAN, bit(CAT_NONE) | bit(CAT_RUN));
    for &(a, c) in theme {
        let ok = match c {
            CAT_RCOPY => bit(CAT_GAME),
            CAT_TICK => bit(CAT_PLAN),
            CAT_RUN => bit(CAT_NONE),
            _ => bit(CAT_NONE) | bit(CAT_RUN),
        };
        put(Some(a), c, ok);
    }
    if let Some(c) = m.cpu.catp.as_mut() {
        c.entry = e;
    }
}

fn hprof_install(m: &mut Machine, a: &Addr, slots: u16, nb: u8) {
    let all = m.sorted_labels();
    let first = |n: &str| all.iter().find(|(_, s)| s == n).map(|&(x, _)| x);
    let (Some(c), Some(e0), Some(den), Some(f0), Some(rd), Some(dd), Some(epx), Some(xkill), Some(rst)) = (
        first("bg_c"),
        first("bg_e0"),
        first("bg_den"),
        first("bg_f0"),
        first("bg_rd"),
        first("bg_dd"),
        first("bg_epx"),
        first("bg_xkill"),
        first("bg_rst"),
    ) else {
        eprintln!("profilo dei gestori: etichette del motore mancanti");
        return;
    };
    if a.kill == 0 {
        eprintln!("profilo dei gestori: manca bg_kill");
        return;
    }
    let raster = slots + 14 * u16::from(nb);
    let mut map = vec![0u8; 0x10000];
    let mut set = |r: std::ops::Range<u16>, part: u8| {
        for p in r {
            map[p as usize] = part + 1;
        }
    };
    set(slots..raster, 0);
    set(a.com..a.kill, 1);
    set(e0..den, 2);
    set(den..f0, 3);
    set(rd..dd, 3);
    set(c..e0, 4);
    set(f0..rd, 4);
    set(rst..BG_XEND, 5);
    set(a.kill..slots, 6);
    set(xkill..rst, 6);
    set(dd..epx + 4, 7);
    m.cpu.hprof = Some(Box::new(paddws_c64::cpu6502::HProf {
        map,
        slots: (slots, raster),
        raster,
        com: a.com,
        lv_at: 0xC7E0,
        ..Default::default()
    }));
}

/// La regola da provare senza ricostruire (`cpu6502::Rule`), dall'ambiente:
/// - PADDWS_C64_BG_RULE="MATCH=FD,BALL=-,..." le maschere dei marcatori nominati (`-`: nessun
///   marcatore, resta la fase prima); gli altri come nella build;
/// - PADDWS_C64_BG_SKIP=1 la semantica BG_SKIPMASK;
/// - PADDWS_C64_BG_LEVERS="0101" (NTSC) le condizioni di bg_hold tolte (1): bullet time, colpi del
///   BLASTER nella sfida, SUPER in volo, TELEPORT armato.
fn install_rule(m: &mut Machine, a: &Addr) {
    let spec = std::env::var("PADDWS_C64_BG_RULE").unwrap_or_default();
    let skip = std::env::var("PADDWS_C64_BG_SKIP").is_ok_and(|v| v == "1");
    let levers = std::env::var("PADDWS_C64_BG_LEVERS").unwrap_or_default();
    if spec.is_empty() && !skip && !levers.contains('1') {
        return;
    }
    // (le regole sono dei motori con bg_ok e bg_hold)
    let (Some(ok), Some(hold)) = (a.ok, a.hold) else {
        eprintln!("regola: la build non ha bg_ok e bg_hold");
        return;
    };
    let mut r = paddws_c64::cpu6502::Rule { ok, ..Default::default() };
    let [olo, ohi] = ok.to_le_bytes();
    let real = |m: &Machine, s: u16| m.cpu.mem[s as usize] == 0xA9 && m.cpu.mem[s as usize + 2..s as usize + 5] == [0x8D, olo, ohi];
    let scene_done = m.addr("scene_done");
    for item in spec.split(',').filter(|s| !s.is_empty()) {
        let Some((name, val)) = item.split_once('=') else { continue };
        let Some(&(_, lab)) = MARKERS.iter().find(|(n, _)| *n == name) else {
            eprintln!("regola: marcatore {name} sconosciuto");
            continue;
        };
        let site = if lab.is_empty() {
            if real(m, scene_done - 8) { scene_done - 8 } else { scene_done - 3 }
        } else {
            m.addr(lab)
        };
        let is_real = real(m, site);
        if is_real {
            m.cpu.mem[site as usize + 2] = 0x2C; // sta bg_ok -> bit bg_ok (muto, stessi cicli)
        }
        if val != "-" {
            let v = u8::from_str_radix(val.trim_start_matches('$'), 16).unwrap_or(0xFF);
            r.marks.insert(site, (v, !is_real));
        }
    }
    if skip {
        r.skip = Some(paddws_c64::cpu6502::SkipEmu { kill: a.kill, com: a.com, epx: a.rti - 3, hold, probe: P_MSKIP });
    }
    if levers.contains('1') && ntsc() {
        let v = |n: &str| m.addr(n);
        let hx = m.addr("bg_hold_x");
        let btimer = v("nx_btimer");
        // il primo lda nx_btimer prima di bg_hold_x (le condizioni dell'NTSC)
        let at = (hx.saturating_sub(48)..hx).find(|&p| m.cpu.mem[p as usize..p as usize + 3] == [0xAD, btimer as u8, (btimer >> 8) as u8]);
        if let Some(at) = at {
            let mut off = [false; 4];
            for (k, c) in levers.chars().take(4).enumerate() {
                off[k] = c == '1';
            }
            r.lever = Some(paddws_c64::cpu6502::LeverEmu { at, hold_x: hx, vars: [btimer, v("cg_active"), v("sd_on"), v("nx_super"), v("nx_armed")], off });
        } else {
            eprintln!("regola: condizioni di bg_hold dell'NTSC non trovate");
        }
    }
    m.cpu.rule = Some(Box::new(r));
}

/// Fine del segmento CODE della build (paddws.map, "Segment list"): nella finestra dei banchi
/// ($A000-$BFFF) sotto c'è il programma, sopra la ROM del tema. Senza mappa $A000 (tutta ROM).
fn code_end(m: &Machine) -> u16 {
    let map = std::fs::read_to_string(m.build.join("paddws.map")).unwrap_or_default();
    let list = map.split_once("Segment list").map_or("", |(_, l)| l);
    list.lines()
        .find_map(|l| {
            let mut p = l.split_whitespace();
            (p.next() == Some("CODE")).then(|| p.nth(1).and_then(|e| u16::from_str_radix(e, 16).ok())).flatten()
        })
        .unwrap_or(0x9FFF)
}

/// Lunghezza di un ingresso di fascia: 9 byte nel contratto a 3 celle (`pha / lda $d019 / bmi
/// bg_r / jmp bg_h<k>`), 14 prima (con `stx bg_epx + 1 / ldx #k + 1` o i nop del contatto).
fn slot_len(m: &Machine, slots: u16) -> u16 {
    if m.cpu.mem[slots as usize + 6] == 0x4C { 9 } else { 14 }
}

/// Gli ingressi delle fasce del tema acceso: l'etichetta bg_slots del tema caricato (quella con
/// `pha / lda $d019 / bmi` in memoria: le etichette sono di tutti i temi), se no $FFFE
/// all'accensione (fino a G2 la prima fascia; con le fasce a comparsa può non esserlo).
fn slots_of(m: &Machine) -> u16 {
    let is_slot = |a: u16| a < 0xFFF0 && m.cpu.mem[a as usize..a as usize + 5] == [0x48, 0xAD, 0x19, 0xD0, 0x30];
    let all = m.sorted_labels();
    all.iter().filter(|(_, s)| s == "bg_slots").map(|&(a, _)| a).find(|&a| is_slot(a)).unwrap_or_else(|| m.cpu.read16(0xFFFE))
}

/// Fasce del tema acceso (dagli ingressi in RAM: `bmi bg_r` del primo ingresso).
fn bands_of(m: &Machine, slots: u16) -> u8 {
    let rel = m.cpu.mem[slots as usize + 5] as i8;
    let bg_r = (slots as i32 + 6 + rel as i32) as u16;
    (bg_r.wrapping_sub(slots) / slot_len(m, slots)) as u8
}

/// Conti di un frame (dall'interrupt della riga 250 al successivo).
#[derive(Clone, Copy, Default)]
struct Win {
    entered: u32,
    killed: u32,
    mskip: u32,
    kill_mask: u32,
    kill_zone0: u32,
    kill_hold: u32,
    skip: bool,
    /// fasce entrate durante il programma e i loro cicli
    n_prog: u32,
    c_prog: u64,
    /// di quelle: con i registri comuni, fuori dalla prima fascia; con 1, 2, 3 sprite (livelli 2-4
    /// senza registri comuni: 2 sprite, 1 sprite, nessuno; il livello 1: 3 sprite)
    n_prog_c: u32,
    n_prog_lv: [u32; 5],
}

static STAB_DBG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
// cause di una cella non disegnata (`StabFrame`)
const C_VIS: u8 = 0;
const C_MASK: u8 = 1;
const C_HOLD: u8 = 2;
const C_ZONE0: u8 = 3;
const C_NOPLAN: u8 = 4;
const C_SPR: u8 = 5;
const C_GAME3: u8 = 6;
const C_LEVEL: u8 = 7;
const C_LATE: u8 = 8;
const C_CTLATE: u8 = 9;
const C_NOENTRY: u8 = 10;
const C_OFF: u8 = 11;
const C_LOAD: u8 = 12;
const C_MSKIP: u8 = 13;
const C_FLASH: u8 = 14;
const C_CEDED: u8 = 15;
/// (non è una cella nera: si conta a parte, fuori dalle attese)
const C_POP: u8 = 16;
const C_N: usize = 17;
const CAUSES: [&str; C_N] = [
    "visibile",
    "regola: zone (bg_ok)",
    "regola: bg_hold (sospensione o previsione)",
    "zona 0 col piano partito (bg_late: fasce non riscritte in tempo)",
    "frame senza piano (bg_skip, bg_xhold)",
    "1 o 2 sprite del gioco (fra 1, 2, 5, 6, 7) nelle righe della fascia",
    "3 o più sprite del gioco (fra 1, 2, 5, 6, 7) nelle righe della fascia",
    "cella mancante senza sprite del gioco nelle righe (ingresso a livelli, racchetta in avanti)",
    "interrupt di fascia in ritardo (Y scritta dopo la riga)",
    "contatto in ritardo (Y scritta da bg_ctK dopo la riga)",
    "fascia non entrata senza una spenta prima (timer non riavviato dal piano)",
    "motore spento in partita",
    "carico a inizio partita",
    "saltata (BG_SKIPMASK)",
    "lampo del punto (sh_bg acceso: bg_halt)",
    "ceduta al gioco (T_W: una capsula sugli sprite 5-7)",
    "a comparsa, spenta dal tema",
];

/// Celle di un frame di partita, contate per numero in ogni fascia (non dallo sprite: con la
/// sostituzione una cella può cambiare sprite). Per fascia: celle disegnate in tempo, celle
/// scritte in ritardo (dall'interrupt della fascia o dal contatto), causa della fascia intera se
/// non è entrata o è stata spenta (0 se no) e causa delle altre celle mancanti (sprite del gioco
/// nelle righe della fascia o no); righe delle Y scritte nel frame.
#[derive(Clone, Copy)]
struct StabFrame {
    nb: u8,
    vis: [u8; 8],
    late: [u8; 8],
    ct: [bool; 8],
    /// celle cedute al gioco (T_W): la fascia non le scrive
    ceded: [u8; 8],
    /// celle a comparsa spente (T_PM, BG_POPU): la fascia non le ha
    popoff: [u8; 8],
    band: [u8; 8],
    rest: [u8; 8],
    rows: [(u8, u8); 8],
    /// (diagnosi) frame del banco e maschere per fascia: scritte prima, in tempo, tardi
    no: u32,
    dbg: [(u8, u8, u8); 8],
}

impl StabFrame {
    fn off(nb: u8, cause: u8) -> Self {
        Self {
            nb,
            vis: [0; 8],
            late: [0; 8],
            ct: [false; 8],
            ceded: [0; 8],
            popoff: [0; 8],
            band: [cause; 8],
            rest: [cause; 8],
            rows: [(255, 0); 8],
            no: 0,
            dbg: [(0, 0, 0); 8],
        }
    }
    /// La cella i (0 la prima) della fascia k, con n celle nella scena: visibile o la causa.
    /// Mancano le ultime: prima quelle a comparsa spente, poi quelle cedute al gioco, poi quelle
    /// scritte in ritardo, poi le altre.
    fn cell(&self, k: usize, i: u8) -> u8 {
        if i < self.vis[k] {
            return C_VIS;
        }
        if self.band[k] != 0 {
            return self.band[k];
        }
        let mut r = i - self.vis[k];
        for (n, c) in [(self.popoff[k], C_POP), (self.ceded[k], C_CEDED), (self.late[k], if self.ct[k] { C_CTLATE } else { C_LATE })] {
            if r < n {
                return c;
            }
            r -= n;
        }
        self.rest[k]
    }
}

/// Fase della catena delle fasce in una partita: riga dell'underflow del timer B che porta
/// ogni fascia rispetto alla sua riga nominale (BG_BTk), ciclo nella riga dell'underflow del
/// timer A (lo stesso per tutta la partita finché il timer A non si ricarica), celle tarde.
#[derive(Clone)]
struct Phase {
    th: usize,
    sec: usize,
    no: u32,
    frames: u32,
    delta: std::collections::BTreeMap<i32, u32>,
    cyc: [u32; 72],
    late: Option<u32>,
}

impl Phase {
    fn line(&self) -> String {
        let moda = |h: &std::collections::BTreeMap<i32, u32>| h.iter().max_by_key(|(_, n)| **n).map(|(d, _)| *d);
        let dist: Vec<String> = self.delta.iter().map(|(d, n)| format!("{d:+}: {n}")).collect();
        let cm = self.cyc.iter().enumerate().max_by_key(|(_, n)| **n).filter(|(_, n)| **n > 0).map(|(c, _)| c);
        let used: Vec<usize> = self.cyc.iter().enumerate().filter(|(_, n)| **n > 0).map(|(c, _)| c).collect();
        format!(
            "{} {} (partita {}): {} frame; riga - BG_BT: moda {} ({}); ciclo nella riga: moda {} (da {} a {}){}",
            if self.sec == 1 { "partita per tema" } else { "giro normale" },
            THEMES[self.th],
            self.no,
            self.frames,
            moda(&self.delta).map_or("?".into(), |d| format!("{d:+}")),
            dist.join(", "),
            cm.map_or("?".into(), |c| c.to_string()),
            used.first().copied().unwrap_or(0),
            used.last().copied().unwrap_or(0),
            self.late.map_or(String::new(), |l| format!("; celle tarde {l}"))
        )
    }
}

/// Il tema della partita (rung_kind del livello; 7 OMEGA).
fn cur_theme(m: &Machine) -> usize {
    let lev = m.read_u8("ch_level", 0);
    if lev >= 7 { 7 } else { usize::from(m.read_u8("rung_kind", u16::from(lev)) & 7) }
}

/// Costanti di un tema da `bggen/<tema>.inc` della build (blocco `.ifdef NTSC` o `.else`, le
/// righe `NOME = valore` con valore decimale o `$` esadecimale): vuoto se il file non c'è.
fn inc_consts(m: &Machine, th: usize) -> std::collections::HashMap<String, i64> {
    let mut out = std::collections::HashMap::new();
    let f = m.build.join("bggen").join(format!("{}.inc", THEMES[th].to_lowercase()));
    let Ok(text) = std::fs::read_to_string(f) else { return out };
    let mut blk = 0u8; // 0 fuori, 1 NTSC, 2 PAL
    for l in text.lines() {
        let l = l.split(';').next().unwrap_or("").trim();
        if l.starts_with(".ifdef NTSC") {
            blk = 1;
        } else if l.starts_with(".else") && blk == 1 {
            blk = 2;
        } else if l.starts_with(".endif") {
            blk = 0;
        } else if blk != 0
            && (blk == 1) == ntsc()
            && let Some((n, v)) = l.split_once('=')
        {
            let v = v.trim();
            let v = if let Some(h) = v.strip_prefix('$') { i64::from_str_radix(h, 16).ok() } else { v.parse::<i64>().ok() };
            if let Some(v) = v {
                out.insert(n.trim().to_string(), v);
            }
        }
    }
    out
}

/// Righe nominali delle fasce di un tema (BG_BTk del `.inc`): vuoto se il file non c'è.
fn bt_nominal(m: &Machine, th: usize) -> Vec<u8> {
    let c = inc_consts(m, th);
    (0..8).map_while(|k| c.get(&format!("BG_BT{k}")).and_then(|&v| u8::try_from(v).ok())).collect()
}

/// Parti a comparsa per fascia del tema (BG_POPk del `.inc`, fino a BG_NB; quello che il motore
/// metteva in T_PM): None se il file non c'è.
fn pop_table(m: &Machine, th: usize) -> Option<[u8; 8]> {
    let c = inc_consts(m, th);
    let nb = usize::try_from(*c.get("BG_NB")?).ok()?.min(8);
    let mut t = [0u8; 8];
    for (k, v) in t.iter_mut().enumerate().take(nb) {
        *v = c.get(&format!("BG_POP{k}")).map_or(0, |&p| (p & 0xFF) as u8);
    }
    Some(t)
}

/// Conto della stabilità di un tema (partite per tema).
#[derive(Default, Clone)]
pub struct StabRes {
    pub matches: u32,
    /// frame dalla comparsa alla fine, celle della scena, celle x frame attese
    pub frames: u32,
    pub cells: u32,
    pub expected: u64,
    /// celle x frame a comparsa spente dal tema (fuori dalle attese)
    pub pop: u64,
    /// celle x frame non disegnate per causa, e durate degli eventi per causa
    pub missed: [u64; C_N],
    pub durs: [Vec<u32>; C_N],
    /// celle scritte in ritardo (per frame): righe di ritardo (riga della scrittura meno la Y; 16
    /// = 16 e oltre), e che cosa aveva gli interrupt spenti nelle 6 righe prima dell'ingresso del
    /// gestore (il tratto più lungo finito lì: il nome del PC d'ingresso; "nessuno")
    pub late_rows: [u32; 17],
    pub late_by: std::collections::BTreeMap<String, u32>,
}

/// Nomi dei temi (rung_kind; 7 OMEGA).
pub const THEMES: [&str; 8] = ["ARCADE", "TITAN", "HAMMER", "TWIST", "BLASTER", "RUSH", "GUARDIAN", "OMEGA"];

/// Frame di partita di un tema: tempo (frame intero) e fasce disegnate, anche una per una.
#[derive(Default, Clone, Copy)]
pub struct ThemeStats {
    pub frames: u32,
    /// frame intero oltre il 90% e oltre il frame
    pub over90: u32,
    pub over100: u32,
    pub all: u32,
    pub ge3: u32,
    pub none: u32,
    /// frame con la fascia k disegnata (dalla più alta)
    pub band: [u32; 8],
    pub nb: u8,
}

/// Statistiche e controlli.
#[derive(Default)]
pub struct Stats {
    pub frames: u32,
    pub over90: u32,
    pub over100: u32,
    pub full_over: u32,
    /// il frame intero (programma e pianificatore) oltre il 90%, e il più lungo (solo informazione:
    /// la riga "con il pianificatore" di `report`)
    pub full_over90: u32,
    pub full_max: u64,
    pub prog_sum: u64,
    pub all: u32,
    pub lost: u32,
    pub first_only: u32,
    pub none: u32,
    pub held: u32,
    pub plan_skip: u32,
    pub mask_cut: u32,
    pub zone0: u32,
    pub hold_cut: u32,
    pub mskips: u32,
    pub drawn_hist: [u32; 9],
    pub spills: u32,
    pub planner_late: u32,
    /// frame in ritardo per il pianificatore: dove era il programma all'interrupt, righe oltre
    pub late_ex: Vec<String>,
    /// frame partiti in ritardo per la coda di bg_run (programma finito appena prima dell'interrupt)
    pub tail_late: u32,
    pub tail_max: u64,
    pub sprite_bad: u32,
    pub sprite_ex: Vec<String>,
    /// frame con la catena delle fasce fuori passo (`check_chain`) ed esempi
    pub chain_bad: u32,
    pub chain_ex: Vec<String>,
    /// passaggi da bg_ffix e da bg_lxx (o bg_lx) nei frame di partita (la riparazione della
    /// catena del formato 2), e se la build ha quelle etichette
    pub ffix: u32,
    pub latex: u32,
    pub fix_labels: bool,
    pub exits: u32,
    pub exit_bad: Vec<String>,
    pub kernal_irqs: u64,
    /// cicli dei gestori di fascia per codice (BG_LV: livello, + 5 con i registri comuni; 10: spenta):
    /// somma e numero
    pub cost: [(u64, u32); 11],
    pub served: u64,
}

pub struct Bench {
    pub a: Addr,
    pub nb: u8,
    /// gli ingressi delle fasce del tema acceso (bg_slots)
    slots: u16,
    /// gli ingressi a contatto del tema acceso (da bg_ctK all'etichetta dopo): con gli ingressi da 9
    /// byte quelli a cui salta un ingresso, se no tutti i bg_ctK
    ct_live: Vec<(u16, u16)>,
    /// (avviso già dato: tema caricato non riconosciuto)
    warned: bool,
    /// frame di partita dall'accensione del motore (la catena si controlla dal terzo)
    on_frames: u32,
    /// tratti a interrupt spenti del frame prima (`Cpu::i_spans`, li mette main.rs)
    pub i_prev: Vec<(u64, u64, u16, u16, u8)>,
    pub run: u16,
    /// frame precedente: fine del programma e fine del frame (ciclo), interrupt dopo
    prev_end: Option<(u64, u64, u64)>,
    /// fine del programma e del frame intero del frame prima, se il suo interrupt dopo è quello di
    /// questo frame (per i messaggi degli sprite toccati)
    pend_prev: Option<(u64, u64)>,
    /// $D010 com'era alla fine del frame prima (numero del frame del banco, valore)
    d010_hw: Option<(u32, u8)>,
    /// il piano del frame prima non è partito (bg_skip, bg_hold): uno sforamento è la coda di bg_run
    prev_noplan: bool,
    /// fine del segmento CODE (dalla mappa): sopra, nella finestra dei banchi, c'è la ROM del tema
    code_end: u16,
    /// uscita dal motore da controllare al frame dopo
    exit_check: bool,
    pub st: Stats,
    /// sprite del gioco del frame (registri ombra prima del frame): accesi, Y, altezze, X, bit alti,
    /// colori, puntatori, espansioni e multicolore; [37] sh_bg (non 0: lampo del punto, niente sfondo)
    game: [u8; 8 * 4 + 8],
    /// all'inizio del frame: 19 byte da BG_V1 (BG_LV, ingresso scritto per fascia, poi le variabili
    /// del motore di quella build: fino a m7 BG_NP, BG_UP, BG_STEP, BG_PM; dopo BG_TV2 del tema);
    /// solo per le diagnosi
    lv: [u8; 19],
    pub list: bool,
    /// partite con il motore (accensioni) e il file delle righe per frame (PADDWS_C64_BG_LOG)
    pub match_no: u32,
    log: Option<std::fs::File>,
    /// profilo dei gestori (PADDWS_C64_BG_HPROF: il file delle righe per ingresso, vedi `hprof_map`)
    hlog: Option<std::fs::File>,
    /// frame_count fermo come nel resto del banco (vedi `after_irq`)
    pub fc: u16,
    /// numero del frame del banco (`frames`), scritto in fondo alle righe del log
    pub frame_no: u32,
    /// 0 gli scenari di sempre, 1 le partite per tema (`frames`): i loro frame contano solo nella
    /// sezione per tema, i controlli di correttezza valgono per tutti
    pub section: usize,
    /// sprite accesi dal gioco nel frame prima (per i messaggi: uno sprite appena acceso)
    prev_enable: u8,
    /// il piano del frame prima non è partito (bg_skip)
    prev_skip: bool,
    /// partita per tema in corso: celle per frame (vedi `StabFrame`), e i conti per tema
    stab: Vec<StabFrame>,
    pub stab_res: [StabRes; 8],
    /// righe delle celle per fascia nella partita per tema (la Y più alta e la più bassa scritte)
    band_rows: [(u8, u8); 8],
    pub themes: [[ThemeStats; 8]; 2],
    /// celle in ritardo della partita per tema in corso (righe di ritardo, che cosa c'era prima)
    late_cur: Vec<(u8, String)>,
    /// byte per ingresso di fascia del tema acceso (9 nel formato 2, 14 prima)
    slen: u16,
    /// irq_ack (la fine dell'interrupt del gioco)
    irq_ack: u16,
    /// le etichette (per i nomi dei PC)
    labels: Vec<(u16, String)>,
    /// fase della catena: righe nominali per tema, la partita in corso, le righe delle finite
    bt_nom: Vec<Vec<u8>>,
    ph_cur: Option<Phase>,
    ph_lines: Vec<String>,
}

impl Bench {
    pub fn new(m: &Machine) -> Option<Self> {
        let a = Addr::new(m)?;
        Some(Self {
            a,
            nb: 0,
            slots: 0,
            ct_live: Vec::new(),
            warned: false,
            on_frames: 0,
            i_prev: Vec::new(),
            run: 0,
            prev_end: None,
            pend_prev: None,
            d010_hw: None,
            prev_noplan: false,
            code_end: code_end(m),
            exit_check: false,
            st: Stats::default(),
            game: [0; 40],
            lv: [0; 19],
            list: std::env::var_os("PADDWS_C64_BG_LIST").is_some(),
            match_no: 0,
            fc: 0,
            frame_no: 0,
            section: 0,
            prev_enable: 0,
            prev_skip: false,
            stab: Vec::new(),
            stab_res: Default::default(),
            band_rows: [(255, 0); 8],
            themes: [[ThemeStats::default(); 8]; 2],
            late_cur: Vec::new(),
            slen: 14,
            irq_ack: m.try_addr("irq_ack").unwrap_or(0), // (il campo girato non ce l'ha)
            labels: m.sorted_labels().to_vec(),
            bt_nom: (0..8).map(|th| bt_nominal(m, th)).collect(),
            ph_cur: None,
            ph_lines: Vec::new(),
            log: std::env::var_os("PADDWS_C64_BG_LOG").and_then(|p| std::fs::OpenOptions::new().create(true).append(true).open(p).ok()),
            hlog: std::env::var_os("PADDWS_C64_BG_HPROF").and_then(|p| std::fs::OpenOptions::new().create(true).append(true).open(p).ok()),
        })
    }

    fn probes(&mut self, m: &mut Machine, extra: &[(u8, u16)]) {
        let spec = self.a.spec.map(|s| if m.cpu.mem[s as usize] == 0xBD { s + 3 } else { s });
        let mut idx = vec![0u8; 0x10000];
        let mut set = |p: u8, a: u16| idx[a as usize] = p + 1;
        if self.a.kill != 0 {
            set(P_KILL, self.a.kill);
        }
        set(P_RTI, self.a.rti);
        if let Some(s) = self.a.mskip {
            set(P_MSKIP, s);
        }
        // (A = T_W della fascia: all'ingresso di bg_spec fino a G3; nel motore delle finestre
        // spente bg_spec comincia con `lda T_W - 1,x` e A è altro: la sonda va dopo)
        if let Some(s) = spec {
            set(P_SPEC, s);
        }
        if let Some(s) = self.a.ffix {
            set(P_FFIX, s);
        }
        for &s in &self.a.lates {
            set(P_LATEX, s);
        }
        set(P_SKIP, self.a.skip_of(m, self.run));
        set(P_RET, self.a.ret_of(m, self.run));
        if self.slots != 0 && slot_len(m, self.slots) == 9 {
            // contratto a 3 celle: la fascia K entra dove salta il suo ingresso (bg_h<k>, bg_ct<k>;
            // le fasce a tabelle passano poi da bg_com, che qui non si conta), esce al suo rti
            // (bg_hr<k>, nel tema caricato: in memoria c'è un rti) o a bg_epx + 3
            let mut live = Vec::new();
            for k in 0..self.nb.min(8) {
                let to = m.cpu.read16(self.slots + 9 * u16::from(k) + 7);
                set(P_CT + k, to);
                live.extend(self.a.ct_code.iter().filter(|c| c.0 == to).copied());
            }
            for &h in &self.a.hrs {
                if m.cpu.mem[h as usize] == 0x40 {
                    set(P_RTI, h);
                }
            }
            self.ct_live = live;
        } else {
            // (bg_com: solo nei temi con fasce a tabelle)
            if self.a.com != 0 {
                set(P_COM, self.a.com);
            }
            // (solo nel tema con il contatto: un ingresso della pagina dei vettori salta a bg_ctK;
            // negli altri temi a quell'indirizzo di MAIN c'è altro)
            for &(k, a) in &self.a.cts {
                let [lo, hi] = a.to_le_bytes();
                if m.cpu.mem[0xFC00..0xFF00].windows(3).any(|w| w == [0x4C, lo, hi]) {
                    set(P_CT + k, a);
                }
            }
            self.ct_live = self.a.ct_code.clone();
        }
        for &(p, a) in extra {
            set(p, a);
        }
        m.cpu.probe_idx = Some(idx);
    }

    /// All'inizio di un frame del banco (`frames`): accende o spegne il modo con gli interrupt
    /// veri. Vero se il frame gira con gli interrupt veri; allora `target` è bg_run.
    pub fn begin(&mut self, m: &mut Machine) -> bool {
        let run = self.a.engine(m);
        match (run, m.cpu.irq.on) {
            (Some(run), false) => {
                self.run = run;
                // le etichette del tema caricato (ogni tema ha le sue)
                self.slots = match self.a.select(m) {
                    Some(s) => s,
                    None => {
                        if !self.warned {
                            self.warned = true;
                            eprintln!("banco dello sfondo: tema caricato non riconosciuto dalle etichette (sonde del primo tema del file)");
                        }
                        slots_of(m)
                    }
                };
                self.nb = bands_of(m, self.slots);
                self.slen = slot_len(m, self.slots);
                if m.cpu.catp.is_some() {
                    cat_install(m, &self.a.cat);
                }
                // lo stato vero all'inizio della riga 250: tappa del frame, confronto alla 250
                let st = self.a.irq_stage as usize + 1;
                m.cpu.mem[st] = self.a.irq_frame as u8;
                m.cpu.mem[0xD012] = 250;
                m.cpu.mem[0xD011] &= 0x7F;
                m.cpu.mem[0xD01A] = 1; // (irq_init, che il banco non chiama)
                m.cpu.irq_clear_vic();
                m.cpu.irq.on = true;
                m.cpu.bg_code = Some((0xFC00, 0xFEFF));
                m.cpu.bg_code2 = Some((BG_X, BG_XEND)); // (bg_rst, bg_stop)
                m.cpu.bg_code3 = self.a.ct_code.clone();
                // (copertura: la RAM dei blocchi del tema per tipo)
                if m.cpu.cov.is_some() {
                    let lev = m.read_u8("ch_level", 0);
                    let th = if lev >= 7 { 7 } else { m.read_u8("rung_kind", u16::from(lev)) & 7 };
                    if let Some(c) = m.cpu.cov.as_mut() {
                        c.ctx = th + 1;
                    }
                }
                if let Ok(r) = std::env::var("PADDWS_C64_BG_DBGW")
                    && let Some((a, b)) = r.split_once('-')
                {
                    m.cpu.dbg_w = Some((u16::from_str_radix(a, 16).unwrap_or(0), u16::from_str_radix(b, 16).unwrap_or(0)));
                }
                m.cpu.bg_log.clear();
                m.cpu.probe_log.clear();
                self.probes(m, &[]);
                install_rule(m, &self.a);
                if self.hlog.is_some() {
                    hprof_install(m, &self.a, self.slots, self.nb);
                }
                self.prev_end = None;
                self.on_frames = 0;
                self.match_no += 1;
                self.fc = u16::from_le_bytes([m.cpu.mem[m.addr("frame_count") as usize], m.cpu.mem[m.addr("frame_count") as usize + 1]]);
                if let Ok(y) = std::env::var("PADDWS_C64_BG_YIELD")
                    && let Ok(y) = y.parse::<u8>()
                {
                    m.cpu.mem[self.a.on as usize] = y;
                }
                true
            }
            (Some(run), true) => {
                if run != self.run {
                    self.run = run;
                    self.probes(m, &[]);
                }
                true
            }
            (None, true) => {
                self.phase_close();
                if let Some(c) = m.cpu.cov.as_mut() {
                    c.ctx = 0;
                }
                m.cpu.irq.on = false;
                m.cpu.bg_code = None;
                m.cpu.bg_code2 = None;
                m.cpu.bg_code3.clear();
                m.cpu.probe_idx = None;
                m.cpu.probe_log.clear();
                m.cpu.bg_log.clear();
                self.exit_check = true;
                self.prev_end = None;
                false
            }
            (None, false) => {
                if std::mem::take(&mut self.exit_check) {
                    self.check_exit(m);
                }
                false
            }
        }
    }

    /// Dopo l'interrupt del frame: nel banco frame_count non avanza (le prove del bordo, dei
    /// lampeggi e delle scritte lo vogliono fermo, come senza interrupt), quindi qui torna com'era;
    /// il tempo del tema (frame_count - BG_FC in bg_th0) avanza lo stesso: BG_FC un frame indietro.
    /// PADDWS_C64_FC_RUN=1: frame_count avanza come nel gioco vero (con lo sfondo acceso: senza,
    /// il banco non passa dall'interrupt del frame e resta fermo lo stesso); le prove del bordo
    /// possono allora vedere i lampeggi del match point.
    pub fn after_irq(&mut self, m: &mut Machine) {
        if std::env::var("PADDWS_C64_FC_RUN").is_ok_and(|v| v == "1") {
            return;
        }
        let at = m.addr("frame_count") as usize;
        m.cpu.mem[at] = self.fc as u8;
        m.cpu.mem[at + 1] = (self.fc >> 8) as u8;
        const BG_FC: usize = 0xC3E8 + 14;
        m.cpu.mem[BG_FC] = m.cpu.mem[BG_FC].wrapping_sub(1);
    }

    /// Sprite del gioco del frame (prima di chiamarlo: apply_shadows li scrive all'inizio).
    pub fn before_call(&mut self, m: &Machine) {
        for i in 0..8u16 {
            self.game[i as usize] = m.read_u8("sh_y", i);
            self.game[8 + i as usize] = m.read_u8("sh_x", i);
            self.game[16 + i as usize] = m.read_u8("sh_col", i);
            self.game[24 + i as usize] = m.read_u8("sh_ptr", i);
        }
        self.game[32] = m.read_u8("sh_enable", 0);
        self.game[33] = m.read_u8("sh_yexp", 0);
        self.game[34] = m.read_u8("sh_msb", 0);
        self.game[35] = m.read_u8("sh_mc", 0);
        self.game[36] = m.read_u8("sh_xexp", 0);
        self.game[37] = m.read_u8("sh_bg", 0);
        for i in 0..16 {
            self.lv[i] = m.cpu.mem[0xC7E0 + i];
        }
        self.lv[16] = m.cpu.mem[0xC3E8 + 3];
        self.lv[17] = m.cpu.mem[0xC3E8 + 5];
        self.lv[18] = m.cpu.mem[0xC3E8 + 6];
    }

    /// Fase della catena in un frame di partita (dal terzo frame col motore): per ogni ingresso di
    /// fascia (bg_com, bg_ctK) l'ultimo underflow del timer B prima, la sua riga meno BG_BTk e il
    /// suo ciclo nella riga (dal ciclo dell'interrupt del frame, inizio della riga 250).
    fn phase_frame(&mut self, m: &mut Machine, irq: u64, next: u64, play: bool, now: &[(u8, u64, u8, u8)]) {
        let tb: Vec<u64> = m.cpu.irq.tb_log.iter().copied().filter(|&t| t > irq && t < next).collect();
        m.cpu.irq.tb_log.retain(|&t| t >= next);
        if !play || self.on_frames < 2 {
            return;
        }
        let lev = m.read_u8("ch_level", 0);
        let th = if lev >= 7 { 7 } else { usize::from(m.read_u8("rung_kind", u16::from(lev)) & 7) };
        let cpl = line_cycles();
        let lines = raster_lines() as i64;
        let bt = self.bt_nom[th].clone();
        let (sec, no) = (self.section, self.match_no);
        let ph = self.ph_cur.get_or_insert_with(|| Phase { th, sec, no, frames: 0, delta: Default::default(), cyc: [0; 72], late: None });
        ph.frames += 1;
        for &(p, c, _, x) in now {
            let k = match p {
                P_COM => usize::from(x.saturating_sub(1)) & 7,
                p if is_ct(p) => usize::from(p - P_CT) & 7,
                _ => continue,
            };
            let Some(t) = tb.iter().copied().filter(|&t| t <= c && c - t < 8 * cpl).max() else { continue };
            let off = t - irq - 1;
            ph.cyc[((off % cpl) as usize).min(71)] += 1;
            if let Some(&b) = bt.get(k) {
                let mut d = (250 + (off / cpl) as i64) % lines - i64::from(b);
                if d > lines / 2 {
                    d -= lines;
                } else if d < -lines / 2 {
                    d += lines;
                }
                *ph.delta.entry(d as i32).or_insert(0) += 1;
            }
        }
    }

    /// Fine della partita per la fase della catena.
    fn phase_close(&mut self) {
        if let Some(p) = self.ph_cur.take()
            && p.frames > 0
        {
            self.ph_lines.push(p.line());
        }
    }

    /// Fine del programma del frame (il ritorno da frame dentro bg_run), se c'è.
    pub fn prog_end(&self, m: &Machine, irq: u64) -> Option<u64> {
        m.cpu.probe_log.iter().find(|p| p.0 == P_RET && p.1 >= irq).map(|p| p.1)
    }

    /// Dopo l'attesa fino all'interrupt dopo (`next`): conti del frame e controlli. `play`: il frame
    /// era in partita; `prog`, `full`: cicli dall'interrupt fino alla fine del programma e del frame.
    pub fn end_frame(&mut self, m: &mut Machine, irq: u64, next: u64, play: bool, prog: u64, full: u64) {
        let log = std::mem::take(&mut m.cpu.probe_log);
        let (now, rest): (Vec<_>, Vec<_>) = log.into_iter().partition(|p| p.1 < next);
        m.cpu.probe_log = rest;
        let wlog = std::mem::take(&mut m.cpu.bg_log);
        let (wnow, wrest): (Vec<_>, Vec<_>) = wlog.into_iter().partition(|w| w.2 < next);
        m.cpu.bg_log = wrest;
        // frame in ritardo per il pianificatore: il frame prima ha finito il programma prima di
        // questo interrupt ma il frame intero dopo
        if let Some((p_end, f_end, irq_was)) = self.prev_end
            && irq_was == irq
            && f_end > irq
        {
            self.st.spills += 1;
            let cpl = line_cycles();
            let at = m.cpu.svc_log.iter().find(|s| s.0 >= irq.saturating_sub(cpl)).map(|s| s.1);
            // il pianificatore: la ROM del tema, la chiamata (BG_CALL, BG_KIRQ) e l'attesa in bg.s;
            // il resto (bg_skip, bg_hold, bg_stop) è la coda di bg_run dopo un programma lungo
            let (pc0, pc1) = (m.try_addr("bg_plancall").unwrap_or(0), m.try_addr("bg_spin_end").unwrap_or(0));
            let rom = |pc: u16| pc > self.code_end && (0xA000..0xC000).contains(&pc);
            let planner = !self.prev_noplan && at.is_none_or(|pc| rom(pc) || (0x0300..0x0400).contains(&pc) || (pc0..=pc1).contains(&pc));
            if p_end <= irq && !planner {
                self.st.tail_late += 1;
                self.st.tail_max = self.st.tail_max.max(f_end - irq);
            }
            if p_end <= irq && planner {
                self.st.planner_late += 1;
                if self.st.late_ex.len() < 8 {
                    let lab = at.map_or(String::from("?"), |pc| {
                        if rom(pc) {
                            // (le etichette della ROM sono di tutti i banchi dei temi)
                            return format!("${pc:04X} (ROM del tema)");
                        }
                        let all = m.sorted_labels();
                        all.iter().filter(|(a, _)| *a <= pc).max_by_key(|(a, _)| *a).map_or(format!("${pc:04X}"), |(a, n)| format!("${pc:04X} ({n}+{})", pc - a))
                    });
                    self.st.late_ex.push(format!(
                        "frame {}: programma finito {} righe prima dell'interrupt, frame finito {} cicli dopo, interrupt servito a {lab}",
                        self.where_(m),
                        (irq - p_end) / cpl,
                        f_end - irq
                    ));
                }
            }
        }
        m.cpu.svc_log.retain(|s| s.0 >= next.saturating_sub(line_cycles()));
        self.pend_prev = self.prev_end.filter(|p| p.2 == irq).map(|p| (p.0, p.1));
        self.prev_end = Some((irq + prog, irq + full, next));
        if !play {
            self.prev_noplan = false;
            return;
        }
        if let Some(f) = self.hlog.as_mut()
            && let Some(h) = m.cpu.hprof.as_mut()
        {
            use std::io::Write;
            let (now, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut h.rows).into_iter().partition(|r| r.0 < next);
            h.rows = rest;
            // (quelli dei frame fuori dalla partita, che qui non arrivano, si buttano)
            for (t0, band, lv, cpu, vic) in now.into_iter().filter(|r| r.0 >= irq) {
                let nums: Vec<String> = cpu.iter().chain(vic.iter()).map(|v| v.to_string()).collect();
                // partita, frame, nel programma, fascia, ingresso (BG_LV), riga d'inizio, poi i cicli
                // del processore e quelli rubati per parte (cpu6502::HP_*, hprof_install)
                let _ = writeln!(
                    f,
                    "{} {} {} {} {} {} {}",
                    self.match_no,
                    self.st.frames,
                    u8::from(t0 < irq + prog),
                    band,
                    lv,
                    (t0.saturating_sub(irq + 1) / line_cycles() + 250) % u64::from(raster_lines() as u32),
                    nums.join(" ")
                );
            }
        }
        let mut w = Win::default();
        let hold = self.a.hold.map_or(0, |h| m.cpu.mem[h as usize]);
        // (costo di un gestore: dall'ingresso in bg_com al rti, più l'interrupt e l'ingresso della
        // fascia prima di bg_com, 25 cicli, e il rti, 6)
        let mut open: Option<(u64, usize, bool)> = None;
        for &(p, c, _, x) in &now {
            match p {
                P_COM => open = Some((c, usize::from(x.saturating_sub(1)) & 7, false)),
                P_KILL | P_MSKIP => {
                    if let Some(o) = open.as_mut() {
                        o.2 = true;
                    }
                }
                P_RTI => {
                    if let Some((c0, k, killed)) = open.take() {
                        let cost = c - c0 + 31;
                        let code = if killed { 10 } else { usize::from(self.lv[k]).min(9) };
                        self.st.cost[code].0 += cost;
                        self.st.cost[code].1 += 1;
                        if c0 < irq + prog {
                            w.n_prog += 1;
                            w.c_prog += cost;
                            if !killed {
                                if (5..10).contains(&code) && k > 0 {
                                    w.n_prog_c += 1;
                                }
                                w.n_prog_lv[code % 5] += 1;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        for &(p, _, a, _) in &now {
            match p {
                P_COM => w.entered += 1,
                p if is_ct(p) => w.entered += 1,
                P_KILL => {
                    w.killed += 1;
                    if a == 0 {
                        w.kill_zone0 += 1;
                    } else if hold & 0x80 != 0 {
                        w.kill_hold += 1;
                    } else {
                        w.kill_mask += 1;
                    }
                }
                P_MSKIP => w.mskip += 1,
                P_SKIP => w.skip = true,
                _ => {}
            }
        }
        self.prev_noplan = w.skip || hold != 0;
        // (nel conto delle celle solo le immagini della partita: non quella del frame in cui la
        // partita finisce, che il motore spegne, con lo stato non più ST_PLAY alla fine del frame)
        if self.section == 1 && m.read_u8("state", 0) == 7 {
            // (le parti a comparsa in uso alla fine del frame: quelle che bg_rcopy ha messo al suo
            // inizio, per le fasce di questo frame)
            let pop = self.a.pop_now(m);
            let (f, lates) = self.stab_frame(irq, &now, &wnow, w.skip, hold, pop);
            // (celle in ritardo: il tratto a interrupt spenti del gestore che le ha scritte, e il più
            // lungo finito nelle 6 righe prima del suo inizio)
            if !lates.is_empty() {
                let spans: Vec<(u64, u64, u16, u16, u8)> = m.cpu.i_spans.iter().flatten().chain(self.i_prev.iter()).copied().collect();
                let six = 6 * line_cycles();
                for (dl, cyc) in lates {
                    let start = spans.iter().find(|s| s.0 <= cyc && cyc <= s.1).map_or(cyc, |s| s.0);
                    let by = spans
                        .iter()
                        .filter(|s| s.1 <= start && s.1 + six >= start)
                        .max_by_key(|s| s.1 - s.0)
                        .map_or_else(|| "nessuno".to_string(), |s| self.span_name(s.2, s.3));
                    self.late_cur.push((dl, by));
                }
            }
            for (r, fr) in self.band_rows.iter_mut().zip(f.rows.iter()) {
                *r = (r.0.min(fr.0), r.1.max(fr.1));
            }
            if let Some(ph) = self.ph_cur.as_mut() {
                *ph.late.get_or_insert(0) += f.late.iter().map(|&x| u32::from(x)).sum::<u32>();
            }
            // (diagnosi: PADDWS_C64_BG_CEDEDBG=1, i frame con celle cedute: oggetti del gioco)
            if std::env::var_os("PADDWS_C64_BG_CEDEDBG").is_some() && f.ceded.iter().any(|&c| c > 0) {
                let g = self.game;
                let objs: Vec<String> = [1usize, 2, 5, 6, 7]
                    .iter()
                    .filter(|&&n| g[32] >> n & 1 != 0)
                    .map(|&n| format!("{n}:y{}{}", g[n], if g[33] >> n & 1 != 0 { "e" } else { "" }))
                    .collect();
                let lev = m.read_u8("ch_level", 0);
                let th = if lev >= 7 { 7 } else { usize::from(m.read_u8("rung_kind", u16::from(lev)) & 7) };
                eprintln!(
                    "CEDUTE frame {} {} espansi x {:02X} y {:02X} cedute {:?} oggetti [{}]",
                    self.frame_no,
                    THEMES[th],
                    g[36],
                    g[33],
                    &f.ceded[..usize::from(self.nb).min(8)],
                    objs.join(" ")
                );
            }
            self.stab.push(f);
        }
        self.prev_skip = w.skip;
        // fasce disegnate una per una: entrate in bg_com (o nell'ingresso a contatto bg_ctK) e
        // arrivate al rti senza bg_kill né salto
        let mut mask = 0u8;
        let mut cur: Option<(usize, bool)> = None;
        for &(p, _, _, x) in &now {
            match p {
                P_COM => cur = Some((usize::from(x.saturating_sub(1)) & 7, false)),
                p if is_ct(p) => cur = Some((usize::from(p - P_CT) & 7, false)),
                P_KILL | P_MSKIP => {
                    if let Some(c) = cur.as_mut() {
                        c.1 = true;
                    }
                }
                P_RTI => {
                    if let Some((k, false)) = cur.take() {
                        mask |= 1 << k;
                    }
                }
                _ => {}
            }
        }
        let lev = m.read_u8("ch_level", 0);
        let th = if lev >= 7 { 7 } else { usize::from(m.read_u8("rung_kind", u16::from(lev)) & 7) };
        let drawn_k = w.entered.saturating_sub(w.killed + w.mskip).min(8);
        let t = &mut self.themes[self.section][th];
        t.frames += 1;
        t.over90 += (full > frame_budget()) as u32;
        t.over100 += (full > frame_cycles()) as u32;
        t.all += (drawn_k >= u32::from(self.nb)) as u32;
        t.ge3 += (drawn_k >= 3) as u32;
        t.none += (drawn_k == 0) as u32;
        for k in 0..8 {
            t.band[k] += u32::from(mask >> k & 1);
        }
        t.nb = t.nb.max(self.nb);
        let s = &mut self.st;
        if self.section == 0 {
            s.frames += 1;
            let budget = frame_cycles();
            s.over90 += (prog * 10 > budget * 9) as u32;
            s.over100 += (prog > budget) as u32;
            s.full_over += (full > budget) as u32;
            s.full_over90 += (full > frame_budget()) as u32;
            s.full_max = s.full_max.max(full);
            s.prog_sum += prog;
            let drawn = w.entered.saturating_sub(w.killed + w.mskip).min(8);
            s.drawn_hist[drawn as usize] += 1;
            let nb = u32::from(self.nb);
            if drawn >= nb {
                s.all += 1;
            } else {
                s.lost += 1;
            }
            s.first_only += (drawn == 1) as u32;
            s.none += (drawn == 0) as u32;
            s.held += (hold != 0) as u32;
            s.plan_skip += w.skip as u32;
            s.mask_cut += (w.kill_mask > 0) as u32;
            s.zone0 += (w.kill_zone0 > 0) as u32;
            s.hold_cut += (w.kill_hold > 0) as u32;
            s.mskips += (w.mskip > 0) as u32;
            s.served = m.cpu.irq.served;
            s.kernal_irqs = m.cpu.irq.kernal;
        }
        if let Some(f) = self.log.as_mut() {
            use std::io::Write;
            // partita, livello, tipo, programma, frame intero, fasce disegnate, entrate, spente,
            // saltate, bg_hold, piano non partito, spente dalla maschera, fasce nel programma e i
            // loro cicli, e in fondo le fasce del tema e il numero del frame del banco
            let _ = writeln!(
                f,
                "{} {} {} {prog} {full} {drawn_k} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
                self.match_no,
                m.read_u8("ch_level", 0),
                m.read_u8("rung_kind", u16::from(m.read_u8("ch_level", 0)).min(6)),
                w.entered,
                w.killed,
                w.mskip,
                (hold != 0) as u8,
                w.skip as u8,
                w.kill_mask,
                w.n_prog,
                w.c_prog,
                w.n_prog_c,
                w.n_prog_lv[0],
                w.n_prog_lv[1],
                w.n_prog_lv[2],
                w.n_prog_lv[3],
                w.n_prog_lv[4],
                self.nb,
                self.frame_no
            );
        }
        if self.list {
            eprintln!(
                "bg frame {} prog {prog} full {full} fasce {} uccise {} saltate {} hold {hold} skip {}",
                s.frames, w.entered, w.killed, w.mskip, w.skip as u8
            );
        }
        self.phase_frame(m, irq, next, play, &now);
        let before = self.st.sprite_bad;
        self.check_sprites(m, irq, &wnow);
        self.d010_hw = Some((self.frame_no, m.cpu.mem[0xD010]));
        self.check_chain(m, irq, &now, &wnow);
        self.st.fix_labels |= self.a.ffix.is_some() || !self.a.lates.is_empty();
        for &(p, c, _, _) in &now {
            if p == P_FFIX || p == P_LATEX {
                if p == P_FFIX {
                    self.st.ffix += 1;
                } else {
                    self.st.latex += 1;
                }
                if self.st.chain_ex.len() < 8 {
                    let lines = u64::from(raster_lines() as u32);
                    let lev = m.read_u8("ch_level", 0);
                    let th = if lev >= 7 { 7 } else { usize::from(m.read_u8("rung_kind", u16::from(lev)) & 7) };
                    self.st.chain_ex.push(format!(
                        "frame del banco {} ({}): {} alla riga {}",
                        self.frame_no,
                        if self.section == 1 { format!("partita per tema {}", THEMES[th]) } else { "giro normale".into() },
                        if p == P_FFIX { "catena rimessa (bg_ffix)" } else { "gestore oltre la finestra, non ha scritto (bg_lxx)" },
                        (250 + c.saturating_sub(irq + 1) / line_cycles()) % lines
                    ));
                }
            }
        }
        let dl = std::mem::take(&mut m.cpu.dbg_log);
        // (diagnosi: PADDWS_C64_BG_DBGP=N stampa le scritture osservate dei primi N frame, poi esce)
        if let Some(lim) = std::env::var("PADDWS_C64_BG_DBGP").ok().and_then(|v| v.parse::<u32>().ok()) {
            let cpl = line_cycles();
            for &(a, v, c, pc) in &dl {
                let l = (250 + c.saturating_sub(irq + 1) / cpl) % raster_lines();
                eprintln!("dbg frame {} ${a:04X} = ${v:02X} riga {l}{} PC ${pc:04X}", self.st.frames, if c >= next { " (dopo)" } else if c < irq { " (prima)" } else { "" });
            }
            eprintln!("dbg frame {} fine programma riga {} entrate {} uccise {}", self.st.frames, (250 + prog.saturating_sub(1) / cpl) % raster_lines(), w.entered, w.killed);
            if self.st.frames >= lim {
                std::process::exit(3);
            }
        }
        if self.st.sprite_bad > before && self.st.sprite_ex.len() < 8 {
            let cpl = line_cycles();
            for &(a, v, c, pc) in dl.iter().filter(|d| d.2 >= irq && d.2 < next) {
                self.st.sprite_ex.push(format!("      scrittura ${a:04X} = ${v:02X} alla riga {} (PC ${pc:04X})", (250 + (c - irq - 1) / cpl) % raster_lines()));
            }
            self.st.sprite_ex.push(format!(
                "      piano: fine del programma alla riga {}",
                (250 + prog.saturating_sub(1) / cpl) % raster_lines()
            ));
        }
    }

    /// Dove si è nel banco, per i messaggi: il frame dello sfondo, quello del banco e, nelle
    /// partite per tema (sezione 1), il tema.
    fn where_(&self, m: &Machine) -> String {
        if self.section == 0 {
            return format!("{} (frame del banco {})", self.st.frames, self.frame_no);
        }
        let lev = m.read_u8("ch_level", 0);
        let th = if lev >= 7 { 7 } else { usize::from(m.read_u8("rung_kind", u16::from(lev)) & 7) };
        format!("del banco {} (partite per tema, {})", self.frame_no, THEMES[th])
    }

    /// Le fasce non toccano gli sprite del gioco mentre il VIC li disegna: per ogni sprite del gioco
    /// acceso (Y, altezza dai registri ombra del frame) i suoi registri (Y, X, colore, puntatore, il
    /// suo bit nei registri fusi e in $D01B, che in partita è 0) seguiti scrittura per scrittura
    /// dello sfondo (fasce, bg_rst) devono essere quelli del gioco nelle righe in cui il VIC lo
    /// disegna, da Y + 1 (il confronto della Y è a fine riga Y) a Y + altezza; la Y e $D015 già
    /// nella riga Y. Una fascia sopra può usarlo, se lo rimette prima (bg_rst). Gli sprite 0, 3 e 4
    /// (palla e racchette, con i cambi a metà racchetta) mai.
    fn check_sprites(&mut self, m: &Machine, irq: u64, wlog: &[(u16, u8, u64, u16)]) {
        let g = self.game;
        let (enable, yexp) = (g[32], g[33]);
        let screen = 0xC000 + (u16::from(m.cpu.mem[0xD018] >> 4) << 10);
        let ptr = screen + 0x3F8;
        let cpl = line_cycles();
        let lines = raster_lines() as u32;
        // righe in ordine dal frame (la 250 è la prima)
        let ord = |l: u32| (l + lines - 250) % lines;
        // valori del gioco per sprite: Y, X, colore, puntatore, poi i bit (X alto, $D015, $D017,
        // $D01B, $D01C, $D01D)
        let want = |n: usize| -> [u8; 10] {
            [g[n], g[8 + n], g[16 + n] & 15, g[24 + n], g[34] >> n & 1, enable >> n & 1, yexp >> n & 1, 0, g[35] >> n & 1, g[36] >> n & 1]
        };
        #[allow(clippy::needless_range_loop)] // (n è anche il bit dello sprite)
        for n in 0..8usize {
            if enable >> n & 1 == 0 {
                continue;
            }
            let always = matches!(n, 0 | 3 | 4);
            let h = if yexp >> n & 1 != 0 { 42 } else { 21 };
            let (yr, y0, y1) = (ord(u32::from(g[n])), ord(u32::from(g[n]) + 1), ord(u32::from(g[n]) + h + 1));
            let w0 = want(n);
            let mut cur = w0;
            let mut checked = false;
            let mut bad: Option<String> = None;
            // ($D010 com'era prima di ogni scrittura: quello del gioco a inizio frame, poi l'ultimo
            // scritto)
            let mut d010 = g[34];
            // In un frame partito tardi apply_shadows scrive $D010 dopo le prime fasce: fino a quella
            // scrittura del gioco nel registro ci sono ancora i bit del gioco del frame prima, e una
            // fascia che li lascia come sono (la fusione di $D010) non tocca niente. Prima della
            // prima scrittura del gioco il bit atteso è quello del frame prima.
            let hw = self.d010_hw.filter(|h| h.0 + 1 == self.frame_no).map(|h| h.1);
            let game_first = m
                .cpu
                .vic_log
                .iter()
                .flatten()
                .filter(|w| w.0 == 0xD010 && w.2 > irq && !wlog.iter().any(|b| b.0 == 0xD010 && b.2 == w.2))
                .map(|w| w.2)
                .next();
            if let Some(h) = hw {
                d010 = h;
            }
            for &(addr, v, cyc, pc) in wlog {
                let line = ((250 + cyc.saturating_sub(irq + 1) / cpl) % u64::from(lines)) as u32;
                let o = ord(line);
                let slot = match addr {
                    a @ 0xD000..=0xD00F if usize::from(a - 0xD000) / 2 == n => Some((if a & 1 == 1 { 0 } else { 1 }, v)),
                    a @ 0xD027..=0xD02E if usize::from(a - 0xD027) == n => Some((2, v & 15)),
                    a if a == ptr + n as u16 => Some((3, v)),
                    0xD010 => Some((4, v >> n & 1)),
                    0xD015 => Some((5, v >> n & 1)),
                    0xD017 => Some((6, v >> n & 1)),
                    0xD01B => Some((7, v >> n & 1)),
                    0xD01C => Some((8, v >> n & 1)),
                    0xD01D => Some((9, v >> n & 1)),
                    _ => None,
                };
                let Some((k, val)) = slot else { continue };
                if o >= y0 && !checked {
                    checked = true;
                    if cur != w0 && !always && bad.is_none() {
                        bad = Some(format!("non rimesso prima della riga {} (registri {:?}, del gioco {:?})", u32::from(g[n]) + 1, cur, w0));
                    }
                }
                let during = always || (o >= y0 && o < y1) || (o == yr && matches!(k, 0 | 5));
                let kept = addr == 0xD010 && game_first.is_some_and(|f| cyc < f) && hw.is_some_and(|h| h >> n & 1 == val);
                if during && val != cur[k] && bad.is_none() && !kept {
                    bad = Some(if addr == 0xD010 {
                        let hi: Vec<String> = (0..8).filter(|&i| enable >> i & 1 != 0 && g[34] >> i & 1 != 0).map(|i| i.to_string()).collect();
                        let pend = self.pend_prev.map_or("non nota (frame prima non in partita o già finito)".to_string(), |(pe, fe)| {
                            let at = |c: u64| {
                                if c > irq {
                                    format!("riga {}", (250 + (c - irq - 1) / cpl) % u64::from(lines))
                                } else {
                                    format!("{} righe prima dell'interrupt", (irq - c) / cpl)
                                }
                            };
                            format!("programma {}, frame intero {}", at(pe), at(fe))
                        });
                        // (tutte le scritture di $D010 del frame, di qualsiasi codice: `vic_log`, con
                        // "s" quelle dello sfondo)
                        let all: Vec<String> = m
                            .cpu
                            .vic_log
                            .iter()
                            .flatten()
                            .filter(|w| w.0 == 0xD010 && w.2 > irq)
                            .take(12)
                            .map(|w| {
                                let bgw = wlog.iter().any(|b| b.0 == 0xD010 && b.2 == w.2);
                                format!("r{}={:02X}{}", (250 + (w.2 - irq - 1) / cpl) % u64::from(lines), w.1, if bgw { "s" } else { "" })
                            })
                            .collect();
                        let before = m.cpu.vic_log.iter().flatten().filter(|w| w.0 == 0xD010 && w.2 < cyc && w.2 > irq).map(|w| w.1).next_back().or(hw);
                        format!(
                            "$D010 da ${} (nel registro: ultima scrittura del frame o fine del frame prima; atteso ${d010:02X}) a ${v:02X} alla riga {line} (PC {}); sprite del gioco accesi con il bit alto (sh_msb ${:02X}): [{}]; fine del frame prima: {pend}; scritture di $D010 nel frame (s: sfondo): {}",
                            before.map_or("?".to_string(), |b| format!("{b:02X}")),
                            self.pc_name(pc),
                            g[34],
                            hi.join(", "),
                            all.join(" ")
                        )
                    } else {
                        format!("${addr:04X} = ${v:02X} alla riga {line} (PC ${pc:04X})")
                    });
                }
                // (una fusione prima della scrittura del gioco: poi il gioco rimette il suo valore)
                if !kept {
                    cur[k] = val;
                }
                if addr == 0xD010 {
                    d010 = v;
                }
            }
            if !checked && cur != w0 && !always && bad.is_none() {
                bad = Some(format!("non rimesso prima della riga {} (registri {:?}, del gioco {:?})", u32::from(g[n]) + 1, cur, w0));
            }
            if let Some(b) = bad {
                self.st.sprite_bad += 1;
                if self.st.sprite_ex.len() < 8 {
                    self.st.sprite_ex.push(format!(
                        "frame {}: sprite {n} del gioco (Y {}, sprite accesi ${enable:02X}, nel frame prima ${:02X}, stato {}): {b}; BG_LV {:?} NP {:?} UP {:?} STEP {} PM {} SUB {}",
                        self.where_(m),
                        g[n],
                        self.prev_enable,
                        m.read_u8("state", 0),
                        &self.lv[..8],
                        &self.lv[8..12],
                        &self.lv[12..16],
                        self.lv[16],
                        self.lv[17],
                        self.lv[18]
                    ));
                }
            }
        }
        self.prev_enable = enable;
    }

    /// Catena delle fasce fuori passo (FAIL), in ogni frame di partita con il motore dal terzo
    /// dall'accensione:
    /// - fasce entrate fuori ordine (una fascia dopo una più in basso, o due volte);
    /// - una fascia non entrata mentre una dopo entra (non quelle a comparsa spente);
    /// - il gestore di una fascia che scrive le Y delle sue celle nella finestra della fascia dopo
    ///   (alla riga della Y più alta della fascia dopo o più giù; per l'ultima, 21 righe sotto la
    ///   sua Y più bassa).
    ///
    /// Una Y scritta appena dopo la riga del confronto, prima della fascia dopo, è il "ritardo"
    /// del conto delle celle, non questo.
    fn check_chain(&mut self, m: &Machine, irq: u64, now: &[(u8, u64, u8, u8)], wlog: &[(u16, u8, u64, u16)]) {
        self.on_frames += 1;
        if self.on_frames <= 2 || self.a.engine(m).is_none() {
            return;
        }
        let cpl = line_cycles();
        let lines = u64::from(raster_lines() as u32);
        let line = |c: u64| (250 + c.saturating_sub(irq + 1) / cpl) % lines;
        let ord = |l: u64| (l + lines - 250) % lines;
        let nb = usize::from(self.nb).min(8);
        // ingressi (fascia, ciclo) e finestre fino al rti
        let mut entries: Vec<(usize, u64)> = Vec::new();
        let mut win: [Option<(u64, u64)>; 8] = [None; 8];
        let mut open: Option<usize> = None;
        for &(p, c, _, x) in now {
            let k = match p {
                P_COM => usize::from(x.saturating_sub(1)) & 7,
                p if is_ct(p) => usize::from(p - P_CT) & 7,
                P_RTI => {
                    if let Some(k) = open.take()
                        && let Some(w) = win[k].as_mut()
                    {
                        w.1 = c;
                    }
                    continue;
                }
                _ => continue,
            };
            entries.push((k, c));
            win[k] = Some((c, u64::MAX));
            open = Some(k);
        }
        let mut bad: Vec<(u64, String)> = Vec::new();
        for pair in entries.windows(2) {
            if pair[1].0 <= pair[0].0 {
                bad.push((pair[1].1, format!("fascia {} entrata alla riga {} dopo la fascia {} (riga {})", pair[1].0, line(pair[1].1), pair[0].0, line(pair[0].1))));
            }
        }
        let pop = self.a.pop_now(m);
        let pop_band = |k: usize| pop.as_ref().is_some_and(|(u, t)| t[k] & 1 != 0 && u >> k & 1 == 0);
        if let Some(&(last, lc)) = entries.iter().max_by_key(|e| e.0) {
            for j in (0..last.min(nb)).filter(|&j| win[j].is_none() && !pop_band(j)) {
                bad.push((lc, format!("fascia {j} non entrata, la fascia {last} sì (riga {})", line(lc))));
            }
        }
        // Y delle celle per fascia (scritte dal suo gestore) e la riga più bassa delle scritture
        const YS: [u16; 5] = [0xD003, 0xD005, 0xD00B, 0xD00D, 0xD00F];
        let mut top = [None::<u8>; 8];
        let mut last_w = [None::<u64>; 8];
        for (k, w) in win.iter().enumerate().take(nb) {
            let Some((c0, c1)) = *w else { continue };
            for &(_, v, cyc, _) in wlog.iter().filter(|w| w.2 >= c0 && w.2 <= c1 && YS.contains(&w.0)) {
                if v >= 30 {
                    top[k] = Some(top[k].map_or(v, |t| t.min(v)));
                    last_w[k] = Some(last_w[k].map_or(cyc, |l| l.max(cyc)));
                }
            }
        }
        for k in 0..nb {
            let (Some(t), Some(c)) = (top[k], last_w[k]) else { continue };
            let limit = (k + 1..nb).find_map(|j| top[j]).map_or(u64::from(t) + 21, u64::from);
            let l = line(c);
            // (un limite dalla riga 250 in giù è dopo la fine del frame: lì non si arriva qui,
            // un gestore così in ritardo cade nel frame dopo e lo trova il controllo dell'ordine)
            let lim_ord = if limit >= 250 { lines + limit - 250 } else { ord(limit) };
            if ord(l) >= lim_ord {
                bad.push((c, format!("fascia {k} (Y {t}) scrive le Y alla riga {l}, nella finestra della fascia dopo (dalla riga {limit})")));
            }
        }
        if bad.is_empty() {
            return;
        }
        self.st.chain_bad += 1;
        if self.st.chain_ex.len() < 8 {
            let lev = m.read_u8("ch_level", 0);
            let th = if lev >= 7 { 7 } else { usize::from(m.read_u8("rung_kind", u16::from(lev)) & 7) };
            let (at, what) = &bad[0];
            // il tratto a interrupt spenti più lungo che finisce prima, in questo frame o in quello prima
            let span = m
                .cpu
                .i_spans
                .iter()
                .flatten()
                .chain(self.i_prev.iter())
                .filter(|s| s.1 <= *at && s.1 + 2 * frame_cycles() > *at)
                .max_by_key(|s| s.1 - s.0)
                .map_or(String::from("nessun tratto a interrupt spenti prima"), |s| {
                    format!(
                        "prima: interrupt spenti {} cicli ({:.1} righe) da ${:04X} a ${:04X}, finiti alla riga {}",
                        s.1 - s.0,
                        (s.1 - s.0) as f64 / cpl as f64,
                        s.2,
                        s.3,
                        line(s.1)
                    )
                });
            self.st.chain_ex.push(format!(
                "frame {} (frame del banco {}, {}{}, {} fasce): {what}{}; {span}",
                self.st.frames,
                self.frame_no,
                if self.section == 1 { "partita per tema " } else { "giro normale, tema " },
                THEMES[th],
                nb,
                if bad.len() > 1 { format!(" (e altre {})", bad.len() - 1) } else { String::new() }
            ));
        }
    }

    /// Le celle di un frame di partita (partite per tema), contate per numero in ogni fascia. Una
    /// cella è disegnata se la sua fascia, entrata (bg_com o bg_ctK) e non spenta, ne scrive la Y
    /// su uno sprite fra 1, 2, 5, 6, 7 (dal codice del blocco o di bg_ctK, non da bg_rst) in tempo:
    /// entro la riga Y, dove il VIC la confronta. Non conta la Y di uno sprite acceso dal gioco
    /// uguale alla sua (il gestore che rimette i registri del gioco). Le celle mancanti di una
    /// fascia entrata: prima quelle scritte in ritardo (interrupt o contatto), poi le altre, con la
    /// causa dagli sprite del gioco (fra 1, 2, 5, 6, 7) accesi nelle righe della fascia.
    #[allow(clippy::type_complexity)]
    fn stab_frame(&self, irq: u64, now: &[(u8, u64, u8, u8)], wlog: &[(u16, u8, u64, u16)], skip: bool, hold: u8, pop: Option<(u8, [u8; 8])>) -> (StabFrame, Vec<(u8, u64)>) {
        const SLOTS: [u16; 5] = [1, 2, 5, 6, 7];
        let cpl = line_cycles();
        let lines = u64::from(raster_lines() as u32);
        let ord = |l: u64| (l + lines - 250) % lines;
        let noplan = skip || self.prev_skip;
        let enable = self.game[32];
        let flash = self.game[37] != 0;
        let mut fr = StabFrame::off(self.nb, C_NOENTRY);
        fr.no = self.frame_no;
        // celle in ritardo: righe di ritardo e ciclo dell'ultima scrittura tardiva
        let mut lates: Vec<(u8, u64)> = Vec::new();
        // per fascia: (inizio, fine, causa se spenta)
        let mut win: [Option<(u64, u64, u8)>; 8] = [None; 8];
        let mut open: Option<usize> = None;
        let mut first_kill: Option<(usize, u8)> = None;
        // celle cedute al gioco per fascia (T_W, dalla sonda di bg_spec)
        let mut ceded = [0u8; 8];
        // le stesse come maschera degli sprite (bit j per SLOTS[j]: 5-7 sono j 2-4)
        let mut ced_m = [0u8; 8];
        for &(p, c, a, x) in now {
            let band = |p: u8| if is_ct(p) { usize::from(p - P_CT) & 7 } else { usize::from(x.saturating_sub(1)) & 7 };
            match p {
                P_COM => {
                    open = Some(band(p));
                    win[band(p)] = Some((c, u64::MAX, 0));
                }
                p if is_ct(p) => {
                    open = Some(band(p));
                    win[band(p)] = Some((c, u64::MAX, 0));
                }
                P_SPEC => {
                    ceded[band(p)] = (a & 0xE0).count_ones() as u8;
                    ced_m[band(p)] = (a & 0xE0) >> 3;
                }
                P_KILL | P_MSKIP => {
                    let k = band(p);
                    let cause = if p == P_MSKIP {
                        C_MSKIP
                    } else if a == 0 {
                        if flash {
                            C_FLASH
                        } else if noplan {
                            C_NOPLAN
                        } else {
                            C_ZONE0
                        }
                    } else if hold & 0x80 != 0 {
                        C_HOLD
                    } else {
                        C_MASK
                    };
                    match win[k].as_mut() {
                        Some(wk) => wk.2 = cause,
                        None => win[k] = Some((c, c, cause)),
                    }
                    if first_kill.is_none() {
                        first_kill = Some((k, cause));
                    }
                }
                P_RTI => {
                    if let Some(k) = open.take()
                        && let Some(wk) = win[k].as_mut()
                    {
                        wk.1 = c;
                    }
                }
                _ => {}
            }
        }
        // sprite del gioco fra 1, 2, 5, 6, 7 accesi: righe (Y, altezza 21 o 42 con l'espansione)
        let game_rows: Vec<(u64, u64)> = SLOTS
            .iter()
            .filter(|&&n| enable >> n & 1 != 0)
            .map(|&n| {
                let y = u64::from(self.game[usize::from(n)]);
                (y, y + if self.game[33] >> n & 1 != 0 { 42 } else { 21 })
            })
            .collect();
        let in_ct = |pc: u16| self.ct_live.iter().any(|&(a, b)| (a..=b).contains(&pc));
        // parti a comparsa spente (BG_POPU bit K a 0): celle della fascia K in T_PM (bit 5-7), o
        // tutta la fascia (bit 0)
        let pop_off = |k: usize| pop.map_or(0, |(u, t)| if u >> k & 1 == 0 { (t[k] & 0xE0).count_ones() as u8 } else { 0 });
        let pop_band = |k: usize| pop.is_some_and(|(u, t)| t[k] & 1 != 0 && u >> k & 1 == 0);
        // Y scritte dal motore prima della prima fascia (bg_rcopy a inizio frame: le celle fisse
        // con la Y della loro prima fascia, che allora può non riscriverla): valgono per la fascia
        // delle loro righe, l'ultima entrata prima della riga Y; in tempo se scritte entro la riga
        let first_in = win.iter().flatten().map(|w| w.0).min().unwrap_or(u64::MAX);
        let mut pre = [0u8; 8];
        let mut pre_rows = [(255u8, 0u8); 8];
        for &(addr, v, cyc, pc) in wlog {
            if cyc >= first_in || cyc <= irq || v < 30 || (self.a.rst && (BG_X..=BG_XEND).contains(&pc)) {
                continue;
            }
            let Some(j) = SLOTS.iter().position(|&n| addr == 0xD001 + 2 * n) else { continue };
            let n = SLOTS[j];
            if enable >> n & 1 != 0 && v == self.game[usize::from(n)] {
                continue;
            }
            let line = (250 + cyc.saturating_sub(irq + 1) / cpl) % lines;
            let entry = |c: u64| ord((250 + c.saturating_sub(irq + 1) / cpl) % lines);
            let k = win
                .iter()
                .enumerate()
                .take(usize::from(self.nb).min(8))
                .filter_map(|(k, w)| w.filter(|w| w.2 == 0 && entry(w.0) <= ord(u64::from(v))).map(|_| k))
                .max_by_key(|&k| win[k].map_or(0, |w| w.0));
            if let Some(k) = k
                && ord(line) <= ord(u64::from(v))
            {
                pre[k] |= 1 << j;
                pre_rows[k] = (pre_rows[k].0.min(v), pre_rows[k].1.max(v.saturating_add(21)));
            }
        }
        for (k, wk) in win.iter().enumerate().take(usize::from(self.nb).min(8)) {
            match *wk {
                Some((c0, c1, 0)) => {
                    let (mut d, mut late, mut ct) = (pre[k], 0u8, false);
                    let mut late_at = [(0u8, 0u64); 5];
                    let mut rows = pre_rows[k];
                    for &(addr, v, cyc, pc) in wlog {
                        if cyc < c0 || cyc > c1 || (self.a.rst && (BG_X..=BG_XEND).contains(&pc)) {
                            continue;
                        }
                        let Some(j) = SLOTS.iter().position(|&n| addr == 0xD001 + 2 * n) else { continue };
                        let n = SLOTS[j];
                        // (la Y del gioco rimessa dal gestore: non è una cella)
                        if enable >> n & 1 != 0 && v == self.game[usize::from(n)] {
                            continue;
                        }
                        let line = (250 + cyc.saturating_sub(irq + 1) / cpl) % lines;
                        // (Y sotto 30: la cella è nascosta di proposito, sopra lo schermo; conta come
                        // a posto)
                        if v < 30 || ord(line) <= ord(u64::from(v)) {
                            d |= 1 << j;
                            late &= !(1 << j);
                        } else {
                            late |= 1 << j;
                            late_at[j] = ((ord(line) - ord(u64::from(v))).min(16) as u8, cyc);
                            ct |= in_ct(pc);
                            // (diagnosi: PADDWS_C64_BG_LATEDBG=N, le prime N scritture tardive)
                            if let Some(lim) = std::env::var("PADDWS_C64_BG_LATEDBG").ok().and_then(|v| v.parse::<u32>().ok())
                                && STAB_DBG.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < lim
                            {
                                eprintln!(
                                    "tardi: frame {} fascia {k} sprite {n} Y {v} scritta alla riga {line} (PC ${pc:04X}), ingresso alla riga {}, livelli {:?}",
                                    self.frame_no,
                                    (250 + c0.saturating_sub(irq + 1) / cpl) % lines,
                                    &self.lv[..8]
                                );
                            }
                        }
                        if v >= 30 {
                            rows = (rows.0.min(v), rows.1.max(v.saturating_add(21)));
                        }
                    }
                    // (una cella ceduta al gioco dalla fascia è del gioco anche se bg_rcopy, col T_W
                    // di prima del piano, ne ha scritto la Y: conta una volta sola, come ceduta)
                    d &= !ced_m[k];
                    late &= !ced_m[k];
                    fr.vis[k] = d.count_ones() as u8;
                    fr.dbg[k] = (pre[k], d, late);
                    fr.late[k] = (late & !d).count_ones() as u8;
                    lates.extend((0..5).filter(|j| (late & !d) >> j & 1 != 0).map(|j| late_at[j]));
                    fr.ct[k] = ct;
                    fr.ceded[k] = ceded[k];
                    fr.popoff[k] = pop_off(k);
                    fr.band[k] = 0;
                    fr.rows[k] = rows;
                    // righe della fascia: quelle viste nella partita e in questo frame
                    let (r0, r1) = (rows.0.min(self.band_rows[k].0), rows.1.max(self.band_rows[k].1));
                    let g = if r0 < r1 {
                        game_rows.iter().filter(|&&(a, b)| a < u64::from(r1) && b > u64::from(r0)).count()
                    } else {
                        0
                    };
                    fr.rest[k] = match g {
                        0 => C_LEVEL,
                        1 | 2 => C_SPR,
                        _ => C_GAME3,
                    };
                }
                Some((_, _, cause)) => {
                    fr.band[k] = cause;
                    fr.rest[k] = cause;
                }
                None => {
                    let cause = match first_kill {
                        Some((kk, c)) if kk < k => c,
                        _ if flash => C_FLASH,
                        _ if skip => C_NOPLAN,
                        _ => C_NOENTRY,
                    };
                    fr.band[k] = cause;
                    fr.rest[k] = cause;
                }
            }
            // (fascia tutta a comparsa, spenta: non è nella catena, le sue celle non sono nere)
            if pop_band(k) {
                fr.band[k] = C_POP;
                fr.rest[k] = C_POP;
            }
        }
        // (diagnosi: PADDWS_C64_BG_STABDBG=N stampa le sonde dei primi N frame con una fascia non
        // entrata senza una fascia spenta prima)
        if let Some(lim) = std::env::var("PADDWS_C64_BG_STABDBG").ok().and_then(|v| v.parse::<u32>().ok())
            && fr.band.iter().take(usize::from(self.nb)).any(|&c| c == C_NOENTRY)
            && STAB_DBG.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < lim
        {
            let pr: Vec<String> = now
                .iter()
                .map(|&(p, c, a, x)| format!("{p}@{}:a{a:02X}x{x:02X}", (250 + c.saturating_sub(irq + 1) / cpl) % lines))
                .collect();
            eprintln!(
                "stab frame {} nb {} skip {skip} prev {} hold {hold:02X} lv {:?} cause {:?} sonde {}",
                self.frame_no,
                self.nb,
                self.prev_skip,
                &self.lv[..8],
                &fr.band[..usize::from(self.nb).min(8)],
                pr.join(" ")
            );
        }
        (fr, lates)
    }

    /// Il nome di un tratto a interrupt spenti: dall'ingresso di una fascia al rti di irq_ack è
    /// l'interrupt del raster del gioco (cambio di racchetta), passato dall'ingresso (`bmi bg_r`);
    /// se no il nome del PC d'ingresso.
    fn span_name(&self, pc0: u16, pc1: u16) -> String {
        let n = self.pc_name(pc0);
        if n.starts_with("fascia") && (self.irq_ack..self.irq_ack + 8).contains(&pc1) {
            return format!("interrupt del raster del gioco (da {n})");
        }
        n
    }

    /// Il nome di un PC: l'ingresso di una fascia del tema acceso ("fascia K"), se no l'etichetta
    /// più vicina sotto (con lo scarto); e l'indirizzo.
    fn pc_name(&self, pc: u16) -> String {
        let d = pc.wrapping_sub(self.slots);
        if self.slots != 0 && d.is_multiple_of(self.slen) && d / self.slen < u16::from(self.nb) {
            return format!("fascia {} (${pc:04X})", d / self.slen);
        }
        // (BG_KIRQ, bg.inc: l'ingresso degli interrupt passati dal KERNAL, senza etichetta)
        if (0xC7C6..0xC7C6 + 25).contains(&pc) {
            return format!("BG_KIRQ+{} (${pc:04X})", pc - 0xC7C6);
        }
        match self.labels.iter().filter(|(a, _)| *a <= pc).max_by_key(|(a, _)| *a) {
            Some((a, n)) if *a == pc => format!("{n} (${pc:04X})"),
            Some((a, n)) => format!("{n}+{} (${pc:04X})", pc - a),
            None => format!("${pc:04X}"),
        }
    }

    /// Un frame di partita per tema senza il motore (dopo la comparsa dello sfondo: tutto nero).
    pub fn stab_idle(&mut self) {
        if self.section == 1 && !self.stab.is_empty() {
            self.stab.push(StabFrame::off(self.nb, C_OFF));
        }
    }

    /// Fine di una partita per tema (`th`): celle della scena contate per numero (per fascia il
    /// numero più alto di celle scritte, in tempo o no, o cedute al gioco, in un frame della
    /// partita; una cella ceduta resta una cella nera, con la sua causa), dalla comparsa
    /// dello sfondo (il primo frame con una cella visibile) alla fine; una cella non ancora apparsa
    /// nei primi STAB_LOAD frame dalla comparsa conta come carico a inizio partita. In una fascia
    /// con meno celle mancano le ultime (la cella i è visibile se i < celle disegnate). Eventi: una
    /// cella che passa da visibile a non visibile (o non ancora visibile alla comparsa), con la
    /// causa del primo frame e la durata in frame.
    pub fn stab_end(&mut self, th: usize) {
        let fr = std::mem::take(&mut self.stab);
        let lates = std::mem::take(&mut self.late_cur);
        self.band_rows = [(255, 0); 8];
        let Some(app) = fr.iter().position(|f| f.vis.iter().any(|&v| v > 0)) else { return };
        let nb = usize::from(fr.iter().map(|f| f.nb).max().unwrap_or(0)).min(8);
        let mut e = [0u8; 8];
        for f in &fr {
            for (k, ek) in e.iter_mut().enumerate().take(nb) {
                *ek = (*ek).max(f.vis[k] + f.late[k] + f.ceded[k]);
            }
        }
        // (diagnosi: PADDWS_C64_BG_GHOSTDBG=1, per fascia i conteggi e i frame col massimo se rari)
        if std::env::var("PADDWS_C64_BG_GHOSTDBG").is_ok() {
            for (k, &ek) in e.iter().enumerate().take(nb) {
                let mut h = std::collections::BTreeMap::new();
                for f in fr.iter().skip(app) {
                    *h.entry(f.vis[k] + f.late[k] + f.ceded[k]).or_insert(0u32) += 1;
                }
                eprintln!("fantasma {} fascia {k}: e {ek} conteggi {:?}", THEMES[th], h);
                if h.get(&ek).copied().unwrap_or(0) <= 5 {
                    for f in fr.iter().filter(|f| f.vis[k] + f.late[k] + f.ceded[k] == ek) {
                        eprintln!("  frame {} vis {} late {} ceded {} pop {} pre/d/late {:02X}/{:02X}/{:02X} righe {:?}", f.no, f.vis[k], f.late[k], f.ceded[k], f.popoff[k], f.dbg[k].0, f.dbg[k].1, f.dbg[k].2, f.rows[k]);
                    }
                }
            }
        }
        let cells: Vec<(usize, u8)> = (0..nb).flat_map(|k| (0..e[k]).map(move |i| (k, i))).collect();
        const STAB_LOAD: usize = 50;
        let mut shown = vec![false; cells.len()];
        let r = &mut self.stab_res[th];
        for (dl, by) in lates {
            r.late_rows[usize::from(dl).min(16)] += 1;
            *r.late_by.entry(by).or_insert(0) += 1;
        }
        r.matches += 1;
        r.frames += (fr.len() - app) as u32;
        r.cells = r.cells.max(cells.len() as u32);
        let mut open: Vec<Option<(usize, u8)>> = vec![None; cells.len()];
        for (i, f) in fr.iter().enumerate().skip(app) {
            for (ci, &(k, j)) in cells.iter().enumerate() {
                let c = match f.cell(k, j) {
                    C_VIS => {
                        shown[ci] = true;
                        C_VIS
                    }
                    C_POP => C_POP,
                    _ if !shown[ci] && i < app + STAB_LOAD => C_LOAD,
                    c => c,
                };
                // (a comparsa spenta: non attesa, non nera; chiude un evento come una visibile)
                if c == C_POP {
                    r.pop += 1;
                } else {
                    r.expected += 1;
                }
                if c == C_VIS || c == C_POP {
                    if let Some((s, cause)) = open[ci].take() {
                        r.durs[usize::from(cause)].push((i - s) as u32);
                    }
                } else {
                    r.missed[usize::from(c)] += 1;
                    match open[ci].as_mut() {
                        None => open[ci] = Some((i, c)),
                        // (un evento del carico che dura oltre: la causa è quella di dopo)
                        Some(o) if o.1 == C_LOAD && c != C_LOAD => o.1 = c,
                        Some(_) => {}
                    }
                }
            }
        }
        for (s, cause) in open.into_iter().flatten() {
            r.durs[usize::from(cause)].push((fr.len() - s) as u32);
        }
    }

    /// Conto della stabilità per tema (partite per tema). Con PADDWS_C64_BG_STABLE=1 è un
    /// controllo: FAIL se una cella non è disegnata (spento per ora: il motore di oggi spegne).
    pub fn stab_report(&self) -> bool {
        let rows: Vec<(usize, &StabRes)> = self.stab_res.iter().enumerate().filter(|(_, r)| r.frames > 0).collect();
        if rows.is_empty() {
            return true;
        }
        let med_max = |d: &[u32]| {
            let mut v = d.to_vec();
            v.sort_unstable();
            (v.get(v.len() / 2).copied().unwrap_or(0), v.last().copied().unwrap_or(0))
        };
        println!("  stabilità dello sfondo nelle partite per tema (celle contate per numero in ogni fascia; celle x frame dalla comparsa alla fine; eventi: celle che diventano nere, durata mediana e massima in frame):");
        let mut tot = StabRes::default();
        for (th, r) in &rows {
            let miss: u64 = r.missed.iter().sum();
            let ev: usize = r.durs.iter().map(Vec::len).sum();
            let all: Vec<u32> = r.durs.iter().flatten().copied().collect();
            let (md, mx) = med_max(&all);
            println!(
                "    {:9} {} frame, {} celle, attese {}, non disegnate {} ({:.2}%), eventi {ev} (mediana {md}, massimo {mx}){}",
                THEMES[*th],
                r.frames,
                r.cells,
                r.expected,
                miss,
                100.0 * miss as f64 / r.expected.max(1) as f64,
                if r.pop > 0 { format!("; a comparsa spente dal tema {} (fuori dalle attese)", r.pop) } else { String::new() }
            );
            let parts: Vec<String> = (1..C_N)
                .filter(|&c| r.missed[c] > 0 || !r.durs[c].is_empty())
                .map(|c| {
                    let (md, mx) = med_max(&r.durs[c]);
                    format!("{} {} ({} eventi, {md}/{mx})", CAUSES[c], r.missed[c], r.durs[c].len())
                })
                .collect();
            if !parts.is_empty() {
                println!("      {}", parts.join("; "));
            }
            let nl: u32 = r.late_rows.iter().sum();
            if nl > 0 {
                let h: Vec<String> = (1..17)
                    .filter(|&d| r.late_rows[d] > 0)
                    .map(|d| format!("{}{d}: {}", if d == 16 { ">=" } else { "" }, r.late_rows[d]))
                    .collect();
                let mut by: Vec<(&String, &u32)> = r.late_by.iter().collect();
                by.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
                let by: Vec<String> = by.iter().take(6).map(|(s, n)| format!("{s} {n}")).collect();
                println!(
                    "      celle in ritardo (celle x frame, informazione) {nl}: righe di ritardo {}; interrupt spenti nelle 6 righe prima del gestore: {}",
                    h.join(", "),
                    by.join(", ")
                );
            }
            tot.expected += r.expected;
            tot.pop += r.pop;
            for c in 0..C_N {
                tot.missed[c] += r.missed[c];
                tot.durs[c].extend_from_slice(&r.durs[c]);
            }
        }
        let miss: u64 = tot.missed.iter().sum();
        let parts: Vec<String> = (1..C_N)
            .filter(|&c| tot.missed[c] > 0)
            .map(|c| {
                let (md, mx) = med_max(&tot.durs[c]);
                format!("{} {} ({} eventi, {md}/{mx})", CAUSES[c], tot.missed[c], tot.durs[c].len())
            })
            .collect();
        println!("    in tutto: attese {}, non disegnate {miss}, a comparsa spente {}; {}", tot.expected, tot.pop, parts.join("; "));
        if std::env::var("PADDWS_C64_BG_STABLE").is_ok_and(|v| v == "1") && miss > 0 {
            println!("FAIL: sfondo: {miss} celle x frame non disegnate nelle partite per tema (PADDWS_C64_BG_STABLE)");
            return false;
        }
        true
    }

    /// Spento il motore (fuori dalla partita): vettori, istruzioni deviate, timer e registri come
    /// senza sfondo.
    fn check_exit(&mut self, m: &Machine) {
        self.st.exits += 1;
        let mut bad = Vec::new();
        let mem = &m.cpu.mem;
        let w = |a: u16| u16::from_le_bytes([mem[a as usize], mem[a as usize + 1]]);
        if w(0xFFFE) != self.a.irq_handler {
            bad.push(format!("$FFFE = ${:04X}", w(0xFFFE)));
        }
        if w(0x0314) != self.a.irq_kernal {
            bad.push(format!("$0314 = ${:04X}", w(0x0314)));
        }
        if w(self.a.p_frame + 1) != self.a.frame {
            bad.push("bg_p_frame".into());
        }
        if let Some(v) = self.a.voice
            && (mem[v as usize + 1], mem[v as usize + 2]) != (0xFB, 0xFF)
        {
            bad.push("mux_line::voice".into());
        }
        let ef = self.a.ef_copy as usize;
        if mem[ef..ef + 3] != [0x8D, 0x00, 0xDE] {
            bad.push("ef_copy".into());
        }
        let (tb_run, mask, ta_latch, ta_run) = m.cpu.cia1_state();
        let ta_k = if ntsc() { 0x4295 } else { 0x4025 };
        if tb_run || mask & 2 != 0 || ta_latch != ta_k || !ta_run || mem[0xDC0E] != 0x11 {
            bad.push(format!("CIA1: timer B {tb_run}, maschera ${mask:02X}, latch A ${ta_latch:04X}, A {ta_run}"));
        }
        if mem[0xD01B] != 0 {
            bad.push(format!("$D01B = ${:02X}", mem[0xD01B]));
        }
        if mem[self.a.on as usize] != 0 {
            bad.push("bg_on".into());
        }
        if !bad.is_empty() {
            self.st.exit_bad.push(bad.join(", "));
        }
    }

    /// Per tema, una sezione (0 gli scenari di sempre, 1 le partite per tema): frame, frame intero
    /// oltre il 90% e oltre il frame, tutte le fasce, almeno 3, nessuna, ogni fascia dalla più alta
    /// e la più bassa.
    pub fn theme_report(&self, section: usize, title: &str) {
        let rows: Vec<(usize, &ThemeStats)> = self.themes[section].iter().enumerate().filter(|(_, t)| t.frames > 0).collect();
        if rows.is_empty() {
            return;
        }
        println!("  {title} (frame intero; tutte, almeno 3, nessuna; ogni fascia dalla più alta; la più bassa):");
        for (k, t) in rows {
            let n = f64::from(t.frames);
            let p = |v: u32| 100.0 * f64::from(v) / n;
            let bands: Vec<String> = (0..usize::from(t.nb)).map(|b| format!("{:.0}", p(t.band[b]))).collect();
            let low = t.band[usize::from(t.nb.max(1)) - 1];
            println!(
                "    {:9} {:6} frame, oltre il 90% {}, oltre il frame {}; tutte {:.1}%, almeno 3 {:.1}%, nessuna {:.1}%; fasce % [{}]; fascia più bassa {:.1}%",
                THEMES[k],
                t.frames,
                t.over90,
                t.over100,
                p(t.all),
                p(t.ge3),
                p(t.none),
                bands.join(" "),
                p(low)
            );
        }
    }

    /// Riepilogo e controlli; falso se un controllo fallisce.
    pub fn report(&self, what: &str) -> bool {
        let s = &self.st;
        let n = s.frames.max(1);
        let pct = |v: u32| format!("{v} ({:.1}%)", 100.0 * f64::from(v) / f64::from(n));
        println!(
            "  sfondo ({what}): {} frame di partita con il motore, fasce {}, programma medio {} cicli, oltre il 90% {}, oltre il frame {}",
            s.frames,
            self.nb,
            s.prog_sum / u64::from(n),
            pct(s.over90),
            pct(s.over100)
        );
        println!(
            "    tutte le fasce {}, fasce perse {}, solo la prima {}, nessuna {}, sospesi (bg_hold) {}, piano non partito {}",
            pct(s.all),
            pct(s.lost),
            pct(s.first_only),
            pct(s.none),
            pct(s.held),
            pct(s.plan_skip)
        );
        println!(
            "    frame con una fascia spenta: dalla maschera {}, zona 0 {}, bg_hold {}, saltata (BG_SKIPMASK) {}; fasce disegnate {:?}",
            pct(s.mask_cut),
            pct(s.zone0),
            pct(s.hold_cut),
            pct(s.mskips),
            s.drawn_hist
        );
        let costs: Vec<String> = s
            .cost
            .iter()
            .enumerate()
            .filter(|(_, c)| c.1 > 0)
            .map(|(k, c)| format!("{}{} {}", if k == 10 { "spenta".to_string() } else { format!("{}", k % 5) }, if (5..10).contains(&k) { "+c" } else { "" }, c.0 / u64::from(c.1)))
            .collect();
        println!("    cicli medi di un gestore di fascia per ingresso (livello, +c con i registri comuni): {}", costs.join(", "));
        println!(
            "    frame finiti dopo l'interrupt dopo {} (per il pianificatore {}), interrupt {} ({} dal KERNAL), uscite dal motore {}",
            s.spills, s.planner_late, s.served, s.kernal_irqs, s.exits
        );
        // solo informazione (PASS/FAIL restano quelli di sopra e di frames, sul programma): il frame
        // intero, programma e pianificatore
        println!(
            "    con il pianificatore (frame intero): oltre il 90% {}, oltre il frame {}, al più {} cicli",
            pct(s.full_over90),
            pct(s.full_over),
            s.full_max
        );
        self.theme_report(0, "per tema, scenari di sempre");
        self.theme_report(1, "partite per tema (a parte: non entrano nei conti di sopra né in quelli di frames)");
        let mut ok = true;
        println!(
            "    catena delle fasce (gestore nella finestra di un'altra fascia, fasce fuori ordine, fascia saltata con le dopo entrate): fuori passo in {} frame; riparazione del motore: {}",
            s.chain_bad,
            if s.fix_labels { format!("catena rimessa (bg_ffix) {}, gestori oltre la finestra (bg_lxx/bg_lx) {}", s.ffix, s.latex) } else { "etichette bg_ffix e bg_lxx/bg_lx assenti nella build o nel tema".into() }
        );
        if s.chain_bad > 0 || s.ffix > 0 || s.latex > 0 {
            println!("FAIL: sfondo: catena delle fasce fuori passo in {} frame, catena rimessa {} volte, gestori oltre la finestra {}", s.chain_bad, s.ffix, s.latex);
            for e in &s.chain_ex {
                println!("    {e}");
            }
            ok = false;
        }
        if s.sprite_bad > 0 {
            println!("FAIL: sfondo: {} sprite del gioco toccati dalle fasce mentre sono a schermo (o non rimessi prima)", s.sprite_bad);
            for e in &s.sprite_ex {
                println!("    {e}");
            }
            ok = false;
        }
        if s.tail_late > 0 {
            println!(
                "    frame partiti in ritardo per la coda di bg_run (bg_skip, bg_hold, bg_stop) dopo un programma finito appena prima dell'interrupt: {} (al più {} cicli)",
                s.tail_late, s.tail_max
            );
        }
        if s.planner_late > 0 {
            println!("FAIL: sfondo: {} frame partiti in ritardo per il pianificatore", s.planner_late);
            for e in &s.late_ex {
                println!("    {e}");
            }
            ok = false;
        }
        // fase della catena per partita (informazione)
        if !self.ph_lines.is_empty() || self.ph_cur.is_some() {
            println!("  fase della catena per partita (riga dell'underflow del timer B meno BG_BTk della fascia; ciclo nella riga dell'underflow del timer A):");
            for l in self.ph_lines.iter().cloned().chain(self.ph_cur.iter().map(Phase::line)) {
                println!("    {l}");
            }
        }
        if !self.stab_report() {
            ok = false;
        }
        if !s.exit_bad.is_empty() {
            println!("FAIL: sfondo: stato non rimesso all'uscita dal motore ({} su {}): {}", s.exit_bad.len(), s.exits, s.exit_bad[0]);
            ok = false;
        }
        ok
    }
}

/// Un frame della partita libera (`bgrun`), come le misure in VICE (bgfin.py): cicli d'inizio
/// (ingresso in frame), ritorno da frame in bg_run, ritorno nel ciclo di play_main.
#[derive(Default, Clone)]
struct Row {
    fc: u16,
    s: u64,
    line: u64,
    play: bool,
    on: u8,
    score: [u8; 2],
    g: Option<u64>,
    e: Option<u64>,
    hold: u8,
    voice: u8,
    flag: u8,
    skip: bool,
    band: u32,
    kill: Vec<&'static str>,
}

/// Partita libera dall'avvio del programma ($080D), con gli interrupt veri sempre (anche prima
/// dello sfondo) e il seme fisso come bgfin.py ($5A C3 17 8E in cfg_seed al posto di
/// seed_from_time): per una build di prova AUTOSTART, AUTONEXT, AUTOCHALLENGE, SMTEST (CPU contro
/// CPU), la stessa partita che VICE gioca. `n` frame di partita; con `out` le righe in JSON.
pub fn bgrun(m: &mut Machine, n: usize, out: Option<&std::path::Path>) -> bool {
    let a = Addr::new(m);
    let all = m.sorted_labels().to_vec();
    let lab = |s: &str| all.iter().filter(|(_, x)| x == s).map(|&(a, _)| a).collect::<Vec<u16>>();
    let scene_done = m.addr("scene_done");
    let frame = lab("frame").into_iter().filter(|&f| f < scene_done).max().unwrap_or(0);
    let p_frame = m.addr("bg_p_frame");
    let (flag, state) = (m.addr("frame_flag"), m.addr("state"));
    let seed = m.addr("seed_from_time");
    let cfg_seed = m.addr("cfg_seed");
    let score = m.try_addr("score");
    let fc_at = m.addr("frame_count");
    let mut idx = vec![0u8; 0x10000];
    if let Some(a) = &a {
        idx[a.com as usize] = P_COM + 1;
        idx[a.kill as usize] = P_KILL + 1;
        if let Some(s) = a.mskip {
            idx[s as usize] = P_MSKIP + 1;
        }
        for s in lab("bg_skip") {
            idx[s as usize] = P_SKIP + 1;
        }
        // (il ritorno da frame: bg_run comincia con jsr frame, o con jsr bg_rcopy e poi jsr frame;
        // il blocco in RAM qui non c'è ancora: tutti e due, vale l'ultimo)
        for r in lab("bg_run") {
            idx[r as usize + 3] = P_RET + 1;
            idx[r as usize + 6] = P_RET + 1;
        }
    }
    idx[frame as usize] = P_FRAME + 1;
    idx[p_frame as usize + 3] = P_END + 1;
    let (hold_at, ok_at, on_at) = a.as_ref().map_or((None, None, 0), |a| (a.hold, a.ok, a.on));
    let rd = |mem: &[u8; 0x10000], at: Option<u16>| at.map_or(0, |at| mem[at as usize]);
    // dopo l'avvio del KERNAL: timer A del CIA1 in corsa, joystick a riposo
    let ta_k: u16 = if ntsc() { 0x4295 } else { 0x4025 };
    m.cpu.write(0xDC04, ta_k as u8);
    m.cpu.write(0xDC05, (ta_k >> 8) as u8);
    m.cpu.write(0xDC0E, 0x11);
    m.cpu.write(0xDC00, 0xFF);
    m.cpu.write(0xDC01, 0xFF);
    m.cpu.frame_start = Some(m.cpu.cycles);
    m.cpu.frame_flag_at = None;
    m.cpu.irq.on = true;
    m.cpu.pc = 0x080D;
    m.cpu.sp = 0xFF;
    let fs = m.cpu.cycles;
    let cpl = line_cycles();
    let mut rows: Vec<Row> = Vec::new();
    let mut cur: Option<Row> = None;
    let mut last_state = 255u8;
    let limit = m.cpu.cycles + (n as u64 + 20_000) * frame_cycles();
    // (confronto con VICE: PADDWS_C64_BG_YLOG=FILE, per ogni frame di partita le scritture delle Y
    // degli sprite 1, 2, 5, 6, 7 e gli ingressi delle fasce (bg_slots + 9k), con riga e ciclo come
    // in `out`: righe "fc W riga ciclo indirizzo valore PC" e "fc E riga ciclo k")
    let ylog_path = std::env::var_os("PADDWS_C64_BG_YLOG");
    let slots = m.try_addr("bg_slots").unwrap_or(0);
    let mut ylog = String::new();
    let mut ents: Vec<(u16, u64)> = Vec::new();
    if ylog_path.is_some() {
        m.cpu.dbg_w = Some((0xD003, 0xD00F));
        m.cpu.dbg_log.clear();
    }
    let ypos = |c: u64| {
        let q = c - fs - 1;
        ((250 + q / cpl) % raster_lines(), q % cpl)
    };
    while rows.len() < n {
        m.cpu.irq_service();
        if ylog_path.is_some() && slots != 0 && (slots..slots + 72).contains(&m.cpu.pc) && (m.cpu.pc - slots).is_multiple_of(9) {
            ents.push(((m.cpu.pc - slots) / 9, m.cpu.cycles));
        }
        let pc = m.cpu.pc;
        if pc == seed {
            for (i, b) in [0x5A, 0xC3, 0x17, 0x8E].into_iter().enumerate() {
                m.cpu.mem[cfg_seed as usize + i] = b;
            }
            let rts = (0..40).map(|i| seed + i).find(|&x| m.cpu.mem[x as usize] == 0x60).unwrap_or(seed);
            m.cpu.pc = rts;
        }
        let k = idx[m.cpu.pc as usize];
        if k > 0 {
            let now = m.cpu.cycles;
            if k - 1 == P_FRAME && ylog_path.is_some() {
                let w = std::mem::take(&mut m.cpu.dbg_log);
                if let Some(c) = cur.as_ref().filter(|c| c.play) {
                    for (addr, v, cyc, wpc) in w.into_iter().filter(|w| [0xD003, 0xD005, 0xD00B, 0xD00D, 0xD00F].contains(&w.0)) {
                        let (l, x) = ypos(cyc);
                        ylog.push_str(&format!("{} W {l} {x} {addr} {v} {wpc}\n", c.fc));
                    }
                    for &(e, cyc) in &ents {
                        let (l, x) = ypos(cyc);
                        ylog.push_str(&format!("{} E {l} {x} {e}\n", c.fc));
                    }
                }
                ents.clear();
            }
            let mem = &m.cpu.mem;
            match k - 1 {
                P_FRAME => {
                    if std::env::var_os("PADDWS_C64_BG_TRACE").is_some() && cur.as_ref().is_none_or(|c| c.play != (mem[state as usize] == 7) || mem[state as usize] != last_state) {
                        eprintln!("stato {} al frame {} (ciclo {now})", mem[state as usize], u16::from_le_bytes([mem[fc_at as usize], mem[fc_at as usize + 1]]));
                    }
                    last_state = mem[state as usize];
                    // (PADDWS_C64_BG_TRACEV=etichetta,...: fuori dalla partita, a ogni frame quelle
                    // variabili, per il confronto con VICE)
                    if mem[state as usize] != 7
                        && let Ok(list) = std::env::var("PADDWS_C64_BG_TRACEV")
                    {
                        let at = |l: &str| l.strip_prefix('$').and_then(|h| u16::from_str_radix(h, 16).ok()).or_else(|| m.try_addr(l));
                        let mut vals: Vec<String> = list.split(',').filter_map(|l| at(l).map(|a| format!("{l}={}", mem[a as usize]))).collect();
                        vals.push(format!("nmi={}", m.cpu.nmis));
                        eprintln!("v {} {} {}", u16::from_le_bytes([mem[fc_at as usize], mem[fc_at as usize + 1]]), mem[state as usize], vals.join(" "));
                    }
                    if let Some(c) = cur.take()
                        && c.play
                    {
                        rows.push(c);
                    }
                    cur = Some(Row {
                        fc: u16::from_le_bytes([mem[fc_at as usize], mem[fc_at as usize + 1]]),
                        s: now,
                        line: (250 + (now - fs - 1) / cpl) % raster_lines(),
                        play: mem[state as usize] == 7,
                        on: if a.is_some() { mem[on_at as usize] } else { 0 },
                        score: score.map_or([0, 0], |s| [mem[s as usize], mem[s as usize + 1]]),
                        ..Row::default()
                    });
                }
                p => {
                    if let Some(c) = cur.as_mut() {
                        match p {
                            P_RET => {
                                c.g = Some(now);
                                c.hold = rd(mem, hold_at);
                                c.voice = mem[0xFFFB] >> 7;
                            }
                            P_END => {
                                c.e = Some(now);
                                c.flag = mem[flag as usize];
                            }
                            P_SKIP => c.skip = true,
                            P_MSKIP => c.kill.push("saltata"),
                            P_COM => c.band += 1,
                            P_KILL => {
                                let ra = m.cpu.a;
                                let hold = rd(mem, hold_at);
                                let ok = rd(mem, ok_at);
                                c.kill.push(if ra == 0 {
                                    "zona0"
                                } else if hold & 0x80 != 0 {
                                    "hold"
                                } else if ra & ok == 0 {
                                    "maschera"
                                } else {
                                    "?"
                                });
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        if let Err(e) = m.cpu.step() {
            println!("FAIL: bgrun: {e} (frame di partita {})", rows.len());
            return false;
        }
        if m.cpu.cycles > limit {
            println!(
                "FAIL: bgrun: {} frame di partita in {} cicli (PC ${:04X}, stato {}, frame_count {}, interrupt {}, $D012 cmp {}, $D01A {})",
                rows.len(),
                limit,
                m.cpu.pc,
                m.cpu.mem[state as usize],
                u16::from_le_bytes([m.cpu.mem[fc_at as usize], m.cpu.mem[fc_at as usize + 1]]),
                m.cpu.irq.served,
                m.cpu.mem[0xD012],
                m.cpu.mem[0xD01A]
            );
            println!("  NMI {}, timer delle voci in corsa {}, $FFFA ${:04X}, $DD0E ${:02X}", m.cpu.nmis, m.cpu.cia2.running, m.cpu.read16(0xFFFA), m.cpu.mem[0xDD0E]);
            println!("  CIA2: {}", m.cpu.cia2_debug());
            let extra = std::env::var("PADDWS_C64_BG_DUMP").unwrap_or_default();
            for v in ["ch_go", "math_ready", "in_vs", "ch_phase", "ch_elapsed", "in_inval", "timer"].into_iter().chain(extra.split(',').filter(|x| !x.is_empty())) {
                if let Some(at) = m.try_addr(v) {
                    println!("  {v} = {}", m.cpu.read(at));
                }
            }
            return false;
        }
    }
    let budget = frame_cycles();
    let p: Vec<&Row> = rows.iter().filter(|r| r.e.is_some()).collect();
    let np = p.len().max(1);
    let pct = |v: usize| format!("{v} ({:.1}%)", 100.0 * v as f64 / np as f64);
    let prog: Vec<u64> = p.iter().map(|r| r.g.or(r.e).unwrap() - r.s).collect();
    let tot: Vec<u64> = p.iter().map(|r| r.e.unwrap() - r.s).collect();
    let mut lines: std::collections::BTreeMap<u64, usize> = Default::default();
    for r in &p {
        *lines.entry(r.line).or_default() += 1;
    }
    println!("bgrun frame in partita {} tempo {budget}", p.len());
    println!("righe d'inizio {:?}", lines);
    println!(
        "programma oltre il 90%: {} oltre il 100%: {} max {} media {}",
        pct(prog.iter().filter(|&&v| v * 10 > 9 * budget).count()),
        pct(prog.iter().filter(|&&v| v > budget).count()),
        prog.iter().max().unwrap_or(&0),
        prog.iter().sum::<u64>() / np as u64
    );
    println!(
        "frame intero oltre il 90%: {} oltre il 100%: {} max {} | frame_flag già alzato alla fine: {}",
        pct(tot.iter().filter(|&&v| v * 10 > 9 * budget).count()),
        pct(tot.iter().filter(|&&v| v > budget).count()),
        tot.iter().max().unwrap_or(&0),
        pct(p.iter().filter(|r| r.flag != 0).count())
    );
    if a.is_some() {
        let on: Vec<&&Row> = p.iter().filter(|r| r.on != 0).collect();
        println!("con lo sfondo acceso {}", pct(on.len()));
        println!("piano non partito {}", pct(on.iter().filter(|r| r.skip).count()));
        println!(
            "sospeso da bg_hold {} voce {}",
            pct(on.iter().filter(|r| r.hold != 0).count()),
            pct(on.iter().filter(|r| r.voice != 0).count())
        );
        for why in ["maschera", "zona0", "hold", "saltata"] {
            println!("  frame con una fascia spenta da {why}: {}", pct(on.iter().filter(|r| r.kill.contains(&why)).count()));
        }
        let mut hist = [0usize; 9];
        for r in &on {
            let d = (r.band as usize).saturating_sub(r.kill.len()).min(8);
            hist[d] += 1;
        }
        println!("fasce disegnate per frame {hist:?}, fasce entrate {}", on.iter().map(|r| r.band).sum::<u32>());
        println!("interrupt {} ({} dal KERNAL)", m.cpu.irq.served, m.cpu.irq.kernal);
    }
    if let Some(r) = p.last() {
        println!("punteggio a fine misura {:?} frame {}", r.score, r.fc);
    }
    if let Some(path) = out {
        // come bgfin.py: posizioni (riga, ciclo) dall'inizio del frame
        let pos = |c: u64| {
            let q = c - fs - 1;
            format!("[{}, {}]", (250 + q / cpl) % raster_lines(), q % cpl)
        };
        let mut s = String::from("[");
        for (i, r) in rows.iter().enumerate() {
            if i > 0 {
                s.push_str(", ");
            }
            let kill: Vec<String> = r.kill.iter().map(|k| format!("\"{k}\"")).collect();
            s.push_str(&format!(
                "{{\"fc\": {}, \"s\": {}, \"play\": true, \"on\": {}, \"score\": [{}, {}], \"kill\": [{}], \"band\": {}, \"hold\": {}, \"voice\": {}, \"flag\": {}, \"skip\": {}, \"cs\": {}",
                r.fc,
                pos(r.s),
                r.on,
                r.score[0],
                r.score[1],
                kill.join(", "),
                r.band,
                r.hold,
                r.voice,
                r.flag,
                r.skip as u8,
                r.s
            ));
            if let Some(g) = r.g {
                s.push_str(&format!(", \"g\": {}, \"cg\": {g}", pos(g)));
            }
            if let Some(e) = r.e {
                s.push_str(&format!(", \"e\": {}, \"ce\": {e}", pos(e)));
            }
            s.push('}');
        }
        s.push(']');
        if let Err(e) = std::fs::write(path, s) {
            println!("FAIL: {}: {e}", path.display());
            return false;
        }
    }
    if let Some(path) = ylog_path
        && let Err(e) = std::fs::write(&path, ylog)
    {
        println!("FAIL: {}: {e}", path.display());
        return false;
    }
    true
}
