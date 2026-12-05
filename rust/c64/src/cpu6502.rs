//! Emulatore del 6502 NMOS (opcode documentati, modo decimale compreso) per il banco di prova
//! della versione C64: esegue il codice assemblato su 64 KB di RAM piatta, senza ROM né I/O, e
//! conta i cicli come il processore vero (penalità di pagina e dei salti comprese). Dell'I/O ci
//! sono solo i joystick, la riga del raster e il timer A del CIA2 con il suo NMI (`Cia2`); in più
//! la cartuccia EasyFlash (`EasyFlash`), da cui il programma gira.
//!
//! Verificato con il test funzionale di Klaus Dormann (`cargo test -p paddws-c64 -- --ignored`).

const C: u8 = 0x01;
const Z: u8 = 0x02;
const I: u8 = 0x04;
const D: u8 = 0x08;
const B: u8 = 0x10;
const U: u8 = 0x20;
const V: u8 = 0x40;
const N: u8 = 0x80;

/// Timer A del CIA2 con il suo NMI, quanto basta per la voce di CHALLENGE (c64/src/voice.s):
/// latch in $DD04-$DD05, controllo in $DD0E (avvio, una volta sola, ricarica), abilitazione e
/// richieste in $DD0D. La lettura di $DD0D spegne la richiesta e la linea dell'NMI.
#[derive(Clone, Default)]
pub struct Cia2 {
    latch: u16,
    /// cicli fino al prossimo passaggio per zero (periodo: latch + 1)
    left: u64,
    pub running: bool,
    one_shot: bool,
    /// NMI del timer A abilitato
    mask: bool,
    flag: std::cell::Cell<bool>,
    line: std::cell::Cell<bool>,
}

/// Interrupt veri (modo IRQ del banco, per lo sfondo animato): timer A e B del CIA1 e interrupt
/// del raster del VIC-II. Le scritture nei registri si seguono sempre (il timer A parte prima che
/// il banco accenda il modo); letture, conteggi e interrupt solo con `on`. Il timer A conta i
/// cicli (periodo latch + 1), il timer B gli underflow del timer A ($DC0F con i bit 5-6 a 10),
/// come li usa il motore dello sfondo (bgeng.s); l'interrupt del raster parte all'inizio della riga
/// uguale al registro di confronto ($D012 e il bit 7 di $D011 scritti dal programma, in `mem`).
/// Regola dello sfondo provata dal banco senza ricostruire (bgbench.rs, PADDWS_C64_BG_RULE): ai
/// marcatori delle fasi (PC del `lda #maschera` di BG_PHASE, o dove andrebbe) bg_ok prende il valore
/// della regola; i marcatori veri sono resi muti (`sta bg_ok` diventa `bit bg_ok`, stessi cicli), i
/// nuovi costano i loro 6 cicli. Con `skip` la semantica BG_SKIPMASK (solo la fascia fuori fase
/// resta vuota) al posto di bg_kill; con `lever` le condizioni di bg_hold dell'NTSC tolte.
#[derive(Clone, Default)]
pub struct Rule {
    pub ok: u16,
    /// per PC: bg_ok, 6 cicli in più (marcatore che nella build non c'è)
    pub marks: std::collections::HashMap<u16, (u8, bool)>,
    pub skip: Option<SkipEmu>,
    pub lever: Option<LeverEmu>,
}

#[derive(Clone, Default)]
pub struct SkipEmu {
    /// bg_kill, bg_com (gli operandi delle tabelle T_SL e T_N), bg_epx, la variabile bg_hold, la
    /// sonda da registrare al posto di bg_kill
    pub kill: u16,
    pub com: u16,
    pub epx: u16,
    pub hold: u16,
    pub probe: u8,
}

#[derive(Clone, Default)]
pub struct LeverEmu {
    /// il primo lda delle condizioni dell'NTSC, bg_hold_x (stx bg_hold), nx_btimer, cg_active,
    /// sd_on, nx_super, nx_armed; le condizioni tolte (bullet time, colpi nella sfida, SUPER,
    /// TELEPORT)
    pub at: u16,
    pub hold_x: u16,
    pub vars: [u16; 5],
    pub off: [bool; 4],
}

/// Copertura: per indirizzo un byte di flag (bit 0 eseguito, 1 letto, 2 scritto, 3 scritto dal
/// codice dello sfondo registrato in `bg_log`, 4 scritto da codice che gira dalla cartuccia) e i
/// passaggi per byte eseguito; l'ultimo PC che ha scritto. La RAM per contesto (`ctx`: 0 fuori
/// dalle partite con lo sfondo, 1 + tipo del tema con il motore acceso, per i blocchi in RAM che
/// cambiano col tema), la ROM della cartuccia per banco (ROML, poi ROMH: 64 banchi da 8 KB).
#[derive(Clone)]
pub struct Cov {
    pub ctx: u8,
    pub ram: std::cell::RefCell<Vec<u8>>,
    pub ram_x: Vec<u32>,
    pub ram_w: Vec<u16>,
    pub rom: std::cell::RefCell<Vec<u8>>,
    pub rom_x: Vec<u32>,
}

/// Contesti della RAM nella copertura (fuori, otto tipi di tema).
pub const COV_CTX: usize = 9;
const COV_ROM: usize = 2 * 64 * 0x2000;

impl Default for Cov {
    fn default() -> Self {
        Self {
            ctx: 0,
            ram: std::cell::RefCell::new(vec![0; COV_CTX << 16]),
            ram_x: vec![0; COV_CTX << 16],
            ram_w: vec![0; COV_CTX << 16],
            rom: std::cell::RefCell::new(vec![0; COV_ROM]),
            rom_x: vec![0; COV_ROM],
        }
    }
}

impl Cov {
    /// Dove sta l'indirizzo: (ROM, indice).
    fn at(&self, ef: Option<&EasyFlash>, port: u8, addr: u16) -> (bool, usize) {
        match ef {
            Some(ef) if ef.maps(addr, port) => (true, usize::from(addr >= 0xA000) * 64 * 0x2000 + ef.at(addr)),
            _ => (false, (usize::from(self.ctx) << 16) | addr as usize),
        }
    }
}

#[derive(Clone, Default)]
pub struct Irq {
    pub on: bool,
    ta_latch: u16,
    ta_run: bool,
    /// timer A fermo: il valore; in corsa: ciclo del prossimo underflow
    ta_val: u16,
    ta_next: u64,
    tb_latch: u16,
    tb_run: bool,
    /// il timer B conta gli underflow del timer A (se no è fermo per il banco)
    tb_ta: bool,
    tb_one: bool,
    tb_val: u16,
    /// flag degli interrupt del CIA1 (azzerati dalla lettura di $DC0D) e maschera
    icr: std::cell::Cell<u8>,
    icr_mask: u8,
    /// flag degli interrupt del VIC-II ($D019, bit 0-3)
    d019: u8,
    /// `frame_start` a cui è agganciato il conto delle righe, e la prossima riga da guardare
    /// (k: la riga 250 + k, che comincia al ciclo frame_start + 1 + k * cicli per riga)
    anchor: Option<u64>,
    next_k: u64,
    /// ultimo ciclo a cui le righe sono state guardate (con un aggancio nuovo si riparte da lì)
    seen: u64,
    /// interrupt serviti, e quanti passati dal KERNAL ($01 con il KERNAL acceso)
    pub served: u64,
    pub kernal: u64,
    /// cicli degli underflow del timer B (al più 64: li svuota il banco dello sfondo)
    pub tb_log: Vec<u64>,
}

/// Cartuccia EasyFlash (c64/src/ef.inc): banco ($DE00), modo ($DE02) e le due flash da 64 banchi
/// di 8 KB, ROML a $8000 (modi a 8K e 16K con $01 = %x11, Ultimax) e ROMH a $A000 (16K) o $E000
/// (Ultimax). Nel modo Ultimax del C64 restano solo $0000-$0FFF e l'I/O; le scritture a $8000-$9FFF
/// vanno alla flash della ROML, che capisce i comandi dell'Am29F040 come in VICE (sblocco a $555 e
/// $2AA con gli 11 bit bassi dell'indirizzo, $A0 e il byte, $80 + sblocco + $30 per un settore di
/// 64 KB, $F0 per uscire) e li esegue subito: la lettura dà già il dato.
#[derive(Clone)]
pub struct EasyFlash {
    pub bank: u8,
    pub mode: u8,
    pub roml: Vec<u8>,
    pub romh: Vec<u8>,
    /// passo della sequenza di comando in corso
    step: u8,
    /// byte scritti e settori cancellati
    pub programs: u32,
    pub erases: u32,
    /// byte scritti dove non era cancellato (il dato resta l'AND)
    pub dirty_programs: u32,
    /// accessi sbagliati: RAM che nel modo Ultimax non c'è, scritture nella ROMH, comandi strani
    pub faults: std::cell::Cell<u32>,
    /// la flash non si lascia scrivere: i comandi non cambiano niente
    pub locked: bool,
}

/// Modi della EasyFlash ($DE02, bit 0-2)
pub const EF_OFF: u8 = 4;
const EF_ULTIMAX: u8 = 5;
const EF_8K: u8 = 6;
const EF_16K: u8 = 7;
pub const EF_HALF: usize = 0x2000;

impl EasyFlash {
    pub fn new() -> Self {
        Self {
            bank: 0,
            mode: EF_OFF,
            roml: vec![0xFF; 64 * EF_HALF],
            romh: vec![0xFF; 64 * EF_HALF],
            step: 0,
            programs: 0,
            erases: 0,
            dirty_programs: 0,
            faults: std::cell::Cell::new(0),
            locked: false,
        }
    }

    fn fault(&self) {
        self.faults.set(self.faults.get() + 1);
    }

    fn at(&self, addr: u16) -> usize {
        self.bank as usize * EF_HALF + (addr as usize & (EF_HALF - 1))
    }

    /// Lettura dalla cartuccia, se a quell'indirizzo c'è (`port`: la porta $01).
    fn read(&self, addr: u16, port: u8) -> Option<u8> {
        let roml = (0x8000..0xA000).contains(&addr);
        match self.mode & 7 {
            EF_ULTIMAX => match addr {
                0x8000..=0x9FFF => Some(self.roml[self.at(addr)]),
                0xE000..=0xFFFF => Some(self.romh[self.at(addr)]),
                0x1000..=0x7FFF | 0xA000..=0xCFFF => {
                    self.fault();
                    Some(0xFF)
                }
                _ => None,
            },
            EF_8K if roml && port & 3 == 3 => Some(self.roml[self.at(addr)]),
            EF_16K if roml && port & 3 == 3 => Some(self.roml[self.at(addr)]),
            EF_16K if (0xA000..0xC000).contains(&addr) && port & 2 != 0 => Some(self.romh[self.at(addr)]),
            _ => None,
        }
    }

    /// La cartuccia risponde a quell'indirizzo (come `read`, senza contare gli accessi sbagliati).
    fn maps(&self, addr: u16, port: u8) -> bool {
        let roml = (0x8000..0xA000).contains(&addr);
        match self.mode & 7 {
            EF_ULTIMAX => roml || addr >= 0xE000,
            EF_8K => roml && port & 3 == 3,
            EF_16K => (roml && port & 3 == 3) || ((0xA000..0xC000).contains(&addr) && port & 2 != 0),
            _ => false,
        }
    }

    /// Scrittura nel modo Ultimax: true se l'ha presa la cartuccia (o non va da nessuna parte).
    fn write(&mut self, addr: u16, v: u8) -> bool {
        if self.mode & 7 != EF_ULTIMAX {
            return false;
        }
        match addr {
            0x8000..=0x9FFF => {
                self.command(addr, v);
                true
            }
            0x1000..=0x7FFF | 0xA000..=0xCFFF | 0xE000..=0xFFFF => {
                self.fault();
                true
            }
            _ => false,
        }
    }

    fn command(&mut self, addr: u16, v: u8) {
        let cmd = addr & 0x7FF;
        self.step = match (self.step, cmd, v) {
            (3, _, _) => {
                let at = self.at(addr);
                if self.roml[at] != 0xFF {
                    self.dirty_programs += 1;
                }
                if !self.locked {
                    self.roml[at] &= v;
                }
                self.programs += 1;
                0
            }
            (_, _, 0xF0) => 0,
            (0 | 4, 0x555, 0xAA) => self.step + 1,
            (1 | 5, 0x2AA, 0x55) => self.step + 1,
            (2, 0x555, 0xA0) => 3,
            (2, 0x555, 0x80) => 4,
            (6, _, 0x30) => {
                let sector = self.at(addr) & !0xFFFF;
                if !self.locked {
                    self.roml[sector..sector + 0x10000].fill(0xFF);
                }
                self.erases += 1;
                0
            }
            _ => {
                self.fault();
                0
            }
        };
    }
}

impl Default for EasyFlash {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Imp,
    Acc,
    Imm,
    Zp,
    Zpx,
    Zpy,
    Abs,
    Abx,
    Aby,
    Ind,
    Izx,
    Izy,
    Rel,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Op {
    Adc,
    And,
    Asl,
    Bcc,
    Bcs,
    Beq,
    Bit,
    Bmi,
    Bne,
    Bpl,
    Brk,
    Bvc,
    Bvs,
    Clc,
    Cld,
    Cli,
    Clv,
    Cmp,
    Cpx,
    Cpy,
    Dec,
    Dex,
    Dey,
    Eor,
    Inc,
    Inx,
    Iny,
    Jmp,
    Jsr,
    Lda,
    Ldx,
    Ldy,
    Lsr,
    Nop,
    Ora,
    Pha,
    Php,
    Pla,
    Plp,
    Rol,
    Ror,
    Rti,
    Rts,
    Sbc,
    Sec,
    Sed,
    Sei,
    Sta,
    Stx,
    Sty,
    Tax,
    Tay,
    Tsx,
    Txa,
    Txs,
    Tya,
}

/// Opcode: operazione, indirizzamento, cicli, un ciclo in più se l'indirizzo cambia pagina.
type Entry = (Op, Mode, u8, bool);

const fn e(op: Op, mode: Mode, cycles: u8, page: bool) -> Option<Entry> {
    Some((op, mode, cycles, page))
}

const TABLE: [Option<Entry>; 256] = {
    use Mode::*;
    use Op::*;
    let mut t: [Option<Entry>; 256] = [None; 256];
    // gruppo dell'accumulatore: aaabbb01
    let alu = [Ora, And, Eor, Adc, Sta, Lda, Cmp, Sbc];
    let mut i = 0;
    while i < 8 {
        let op = alu[i];
        let base = (i << 5) | 1;
        let st = matches!(op, Sta);
        t[base] = e(op, Izx, 6, false);
        t[base | 0x04] = e(op, Zp, 3, false);
        if !st {
            t[base | 0x08] = e(op, Imm, 2, false);
        }
        t[base | 0x0C] = e(op, Abs, 4, false);
        t[base | 0x10] = e(op, Izy, if st { 6 } else { 5 }, !st);
        t[base | 0x14] = e(op, Zpx, 4, false);
        t[base | 0x18] = e(op, Aby, if st { 5 } else { 4 }, !st);
        t[base | 0x1C] = e(op, Abx, if st { 5 } else { 4 }, !st);
        i += 1;
    }
    // scorrimenti e incrementi in memoria
    let rmw = [
        (Asl, 0x00),
        (Rol, 0x20),
        (Lsr, 0x40),
        (Ror, 0x60),
        (Dec, 0xC0),
        (Inc, 0xE0),
    ];
    let mut i = 0;
    while i < 6 {
        let (op, base) = rmw[i];
        if !matches!(op, Dec | Inc) {
            t[base | 0x0A] = e(op, Acc, 2, false);
        }
        t[base | 0x06] = e(op, Zp, 5, false);
        t[base | 0x16] = e(op, Zpx, 6, false);
        t[base | 0x0E] = e(op, Abs, 6, false);
        t[base | 0x1E] = e(op, Abx, 7, false);
        i += 1;
    }
    let branches = [
        (Bpl, 0x10),
        (Bmi, 0x30),
        (Bvc, 0x50),
        (Bvs, 0x70),
        (Bcc, 0x90),
        (Bcs, 0xB0),
        (Bne, 0xD0),
        (Beq, 0xF0),
    ];
    let mut i = 0;
    while i < 8 {
        t[branches[i].1] = e(branches[i].0, Rel, 2, false);
        i += 1;
    }
    let implied = [
        (Brk, 0x00, 7),
        (Php, 0x08, 3),
        (Clc, 0x18, 2),
        (Plp, 0x28, 4),
        (Sec, 0x38, 2),
        (Rti, 0x40, 6),
        (Pha, 0x48, 3),
        (Cli, 0x58, 2),
        (Rts, 0x60, 6),
        (Pla, 0x68, 4),
        (Sei, 0x78, 2),
        (Dey, 0x88, 2),
        (Txa, 0x8A, 2),
        (Tya, 0x98, 2),
        (Txs, 0x9A, 2),
        (Tay, 0xA8, 2),
        (Tax, 0xAA, 2),
        (Clv, 0xB8, 2),
        (Tsx, 0xBA, 2),
        (Iny, 0xC8, 2),
        (Dex, 0xCA, 2),
        (Cld, 0xD8, 2),
        (Inx, 0xE8, 2),
        (Nop, 0xEA, 2),
        (Sed, 0xF8, 2),
    ];
    let mut i = 0;
    while i < implied.len() {
        t[implied[i].1] = e(implied[i].0, Imp, implied[i].2, false);
        i += 1;
    }
    t[0x20] = e(Jsr, Abs, 6, false);
    t[0x4C] = e(Jmp, Abs, 3, false);
    t[0x6C] = e(Jmp, Ind, 5, false);
    t[0x24] = e(Bit, Zp, 3, false);
    t[0x2C] = e(Bit, Abs, 4, false);
    t[0x86] = e(Stx, Zp, 3, false);
    t[0x96] = e(Stx, Zpy, 4, false);
    t[0x8E] = e(Stx, Abs, 4, false);
    t[0x84] = e(Sty, Zp, 3, false);
    t[0x94] = e(Sty, Zpx, 4, false);
    t[0x8C] = e(Sty, Abs, 4, false);
    t[0xA2] = e(Ldx, Imm, 2, false);
    t[0xA6] = e(Ldx, Zp, 3, false);
    t[0xB6] = e(Ldx, Zpy, 4, false);
    t[0xAE] = e(Ldx, Abs, 4, false);
    t[0xBE] = e(Ldx, Aby, 4, true);
    t[0xA0] = e(Ldy, Imm, 2, false);
    t[0xA4] = e(Ldy, Zp, 3, false);
    t[0xB4] = e(Ldy, Zpx, 4, false);
    t[0xAC] = e(Ldy, Abs, 4, false);
    t[0xBC] = e(Ldy, Abx, 4, true);
    t[0xE0] = e(Cpx, Imm, 2, false);
    t[0xE4] = e(Cpx, Zp, 3, false);
    t[0xEC] = e(Cpx, Abs, 4, false);
    t[0xC0] = e(Cpy, Imm, 2, false);
    t[0xC4] = e(Cpy, Zp, 3, false);
    t[0xCC] = e(Cpy, Abs, 4, false);
    t
};

/// ROM dei caratteri finta: per ogni byte un valore pseudocasuale deterministico (la ROM vera del
/// C64 non sta nel repository). Ogni glifo è diverso dagli altri e non è vuoto, così un glifo
/// copiato dal posto sbagliato, o non copiato, si vede.
pub fn fake_char_rom() -> Box<[u8; 0x1000]> {
    let mut rom = Box::new([0u8; 0x1000]);
    for (i, b) in rom.iter_mut().enumerate() {
        let x = (i as u32).wrapping_add(0x1234).wrapping_mul(0x9E37_79B1);
        *b = (x >> 24) as u8 ^ (x >> 11) as u8;
    }
    rom
}

/// Cicli che il VIC-II ruba al 6502 in un frame (`Cpu::frame_start`): le badline (riga dei
/// caratteri: BA basso dai cicli 12 a 54) e il DMA degli sprite (due cicli per sprite acceso su
/// quella riga, con BA basso dai tre cicli prima). Con BA basso il processore si ferma al primo
/// ciclo di lettura; nei primi tre cicli quelli di scrittura passano ancora. Lo stato segue i
/// registri che il programma scrive in `mem` ($D011, $D015, $D017, Y degli sprite). Tarato contro
/// VICE (x64sc) con `tools/c64_vice_frames.py` e il comando `vice` del banco.
#[derive(Clone, Default)]
pub struct Vic {
    /// `frame_start` a cui lo stato è agganciato
    anchor: Option<u64>,
    /// ciclo in cui comincia la riga corrente, e la riga
    line_start: u64,
    line: u32,
    /// cicli della riga con BA basso (bit n = ciclo n, da 1); `carry` quelli già decisi per la
    /// riga dopo (sprite 3-7, che si leggono all'inizio della riga)
    mask: u128,
    carry: u128,
    /// righe di DMA rimaste per sprite
    dma: [u8; 8],
    /// DEN visto alla riga $30: le badline del frame
    den: bool,
    /// cicli di fila con BA basso
    low: u8,
    /// cicli rubati dall'accensione
    pub stolen: u64,
}

/// Un tratto a interrupt spenti: ciclo d'inizio e di fine, PC d'ingresso e d'uscita, il byte di
/// `Cpu::i_watch` all'inizio.
pub type ISpan = (u64, u64, u16, u16, u8);

/// (Clone: il banco di prova rigioca un tratto da una copia, es. con e senza l'easter egg)
#[derive(Clone)]
pub struct Cpu {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    /// il valore più basso toccato dal puntatore dello stack: sotto lo stack c'è del codice
    pub sp_min: u8,
    pub pc: u16,
    pub p: u8,
    pub mem: Box<[u8; 0x10000]>,
    /// RAM sotto l'I/O ($D000-$DFFF): la vede il 6502 quando la porta $01 spegne l'I/O (bit 0 e
    /// 1 a zero, es. $34), altrimenti a quegli indirizzi ci sono i registri (in `mem`)
    pub under_io: Box<[u8; 0x1000]>,
    /// ROM dei caratteri ($D000-$DFFF con CHAREN = 0, bit 2 della porta $01, e l'I/O non spento
    /// del tutto): una finta (`fake_char_rom`), non quella del C64
    pub char_rom: Box<[u8; 0x1000]>,
    /// cicli eseguiti dall'accensione
    pub cycles: u64,
    /// indirizzi (primo, ultimo) delle scritture da registrare in `writes`, es. i registri del SID
    pub watch: Option<(u16, u16)>,
    pub writes: Vec<(u16, u8)>,
    /// con `stamp`, il ciclo di ogni scrittura registrata in `writes` (chi svuota l'una svuota
    /// l'altra)
    pub stamp: bool,
    pub write_cycles: Vec<u64>,
    /// indirizzi di RAM letti o eseguiti (un byte per indirizzo; vuoto: non si tiene il conto).
    /// PADDWS_C64_TOUCH del banco: per cercare codice e tabelle che una build non usa
    pub touched: std::cell::RefCell<Vec<u8>>,
    /// per `touched`: indirizzo della scena (state) e valore della partita; i byte letti con la
    /// scena della partita valgono 2, gli altri 1
    pub touch_play: Option<(u16, u8)>,
    /// cicli spesi per indirizzo di istruzione, durante `call` (vedi `paddws-c64 profile`)
    pub profile: Option<Vec<u64>>,
    /// copertura (PADDWS_C64_COVER del banco): che cosa il 6502 esegue, legge e scrive
    pub cov: Option<Box<Cov>>,
    /// profilo inclusivo, durante `call`: cicli per indirizzo di subroutine chiamata con JSR, con
    /// quelle che chiama (le subroutine aperte e il puntatore dello stack dopo il JSR: una è finita
    /// quando lo stack torna sopra, anche se esce con un salto o togliendo il ritorno)
    pub inclusive: Option<Box<Inclusive>>,
    /// osservazione (PADDWS_C64_TAIL del banco): dal ciclo `split_at` (l'ingresso nell'area
    /// visibile) i cicli vanno anche in `profile_post` e in `Inclusive::post`
    pub split_at: Option<u64>,
    pub profile_post: Option<Vec<u64>>,
    /// primo arrivo del PC a indirizzi segnati: per indirizzo l'indice + 1 (0 nessuno), e i cicli
    /// (u64::MAX: non arrivato)
    pub marks_idx: Option<Vec<u8>>,
    pub marks_t: Vec<u64>,
    /// osservazione: fasce dello sfondo simulate (PADDWS_C64_BANDS del banco), vedi `Bands`
    pub bands: Option<Box<Bands>>,
    /// il primo ciclo in cui il PC arriva a `mark_at`, durante `call` (in `mark`)
    pub mark_at: Option<u16>,
    pub mark: Option<u64>,
    /// lo stesso per un secondo indirizzo (l'avvio di un effetto sonoro, sid_fx_start)
    pub mark_fx_at: Option<u16>,
    pub mark_fx: Option<u64>,
    /// linee dei joystick, bit a 0 = premuto come sul C64: porta 2 in $DC00, porta 1 in $DC01
    /// (si sommano, in AND, a quello che il programma scrive nel registro)
    pub joy_port2: u8,
    pub joy_port1: u8,
    /// campo girato: indirizzi di `state` e `ctl_paddle`. Nel conto alla rovescia e in partita, con
    /// i joystick, il programma rimappa i bit (rot_joy di input.s): qui la mappa inversa, così le
    /// prove del banco premono su, giù e verso l'avversario come nel campo di oggi
    pub rot_joy: Option<(u16, u16)>,
    /// ciclo dell'interrupt di raster alla riga 250, se il banco di prova esegue un frame: allora
    /// $D012 (e il bit 7 di $D011) danno la riga a cui sarebbe il VIC, con circa 58 cicli della
    /// CPU per riga (i 18.000 cicli utili del frame PAL sulle sue 312 righe; NTSC 59 su 263:
    /// `crate::raster_lines`)
    pub frame_start: Option<u64>,
    /// indirizzo di frame_flag: con `frame_start`, letto dopo un frame intero dall'interrupt vale
    /// almeno 1, come se l'interrupt del frame dopo l'avesse alzato (un frame oltre il suo tempo
    /// non accetta altro lavoro: frame_after, sid_time)
    pub frame_flag_at: Option<u16>,
    /// cicli rubati dal VIC-II, con `frame_start`
    pub vic: Vic,
    pub cia2: Cia2,
    /// fronte della linea dell'NMI da servire prima della prossima istruzione
    nmi_pending: bool,
    /// NMI serviti dall'accensione
    pub nmis: u64,
    /// la cartuccia, e se è accesa (mode diverso da EF_OFF: solo allora le letture la guardano)
    pub ef: Option<Box<EasyFlash>>,
    ef_on: bool,
    /// cicli spesi nella RAM della cartuccia ($DF00-$DFFF), durante `call`
    pub ef_cycles: u64,
    /// interrupt veri (CIA1 e raster), vedi `Irq`
    pub irq: Irq,
    /// indirizzo dell'istruzione in corso (per `bg_log`)
    pub cur_pc: u16,
    /// sonde: per indirizzo l'indice + 1 (0 nessuna); a ogni arrivo del PC, ovunque (programma,
    /// interrupt, attesa), in `probe_log` indice, ciclo, A e X
    pub probe_idx: Option<Vec<u8>>,
    pub probe_log: Vec<(u8, u64, u8, u8)>,
    /// scritture fatte dal codice in (primo, ultimo) fuori da quell'area e dallo stack, in
    /// `bg_log` (indirizzo, valore, ciclo, PC): i gestori delle fasce dello sfondo
    pub bg_code: Option<(u16, u16)>,
    /// (e un secondo intervallo di codice dello sfondo: bg_rst e bg_stop a BG_X)
    pub bg_code2: Option<(u16, u16)>,
    /// (e gli ingressi a contatto in MAIN, bg_ctK: scrivono le Y e i puntatori della fascia)
    pub bg_code3: Vec<(u16, u16)>,
    pub bg_log: Vec<(u16, u8, u64, u16)>,
    /// diagnosi: scritture in (primo, ultimo) da qualsiasi codice, in `dbg_log`
    pub dbg_w: Option<(u16, u16)>,
    pub dbg_log: Vec<(u16, u8, u64, u16)>,
    /// con Some: le scritture di qualsiasi codice nei registri degli sprite ($D000-$D02E, con l'I/O
    /// visibile) e nei puntatori degli sprite degli schermi a $C000-$CFFF (indirizzo, valore,
    /// ciclo), per il controllo degli oggetti del gioco a schermo
    pub vic_log: Option<Vec<(u16, u8, u64)>>,
    /// tratti a interrupt spenti (flag I a 1, anche dentro un gestore): (inizio, fine, PC
    /// d'ingresso, PC dell'istruzione che lo rimette a 0); con Some si registrano quelli di almeno
    /// `i_min` cicli
    pub i_spans: Option<Vec<ISpan>>,
    pub i_min: u64,
    /// il byte che si registra all'inizio di ogni tratto (l'ultimo elemento: bg_on, lo sfondo
    /// acceso), se c'è
    pub i_watch: Option<u16>,
    /// il tratto aperto (ciclo e PC in cui il flag I è passato a 1, il byte di `i_watch`)
    i_open: Option<(u64, u16, u8)>,
    /// interrupt del raster serviti: ciclo e PC interrotto (al più 64, li svuota il banco)
    pub svc_log: Vec<(u64, u16)>,
    /// gli ultimi 16 interrupt serviti (tutti): ciclo, ingresso (gestore), riga raster, PC
    /// interrotto (per la diagnosi di `irq_dump`)
    pub irq_ring: std::collections::VecDeque<(u64, u16, u16, u16)>,
    /// diagnosi: interrupt passati dal KERNAL ($01 con il KERNAL acceso), per PC interrotto e $01
    pub kernal_from: Option<std::collections::HashMap<(u16, u8), u64>>,
    /// regola provata dal banco (vedi `Rule`)
    pub rule: Option<Box<Rule>>,
    /// attesa del programma su un interrupt del raster (vedi `IrqWait`)
    pub irq_wait: Option<IrqWait>,
    /// profilo dei gestori delle fasce (vedi `HProf`)
    pub hprof: Option<Box<HProf>>,
    /// profilo per categorie del codice (vedi `CatProf`)
    pub catp: Option<Box<CatProf>>,
    /// mappa della memoria rispettata (vedi `rom_under`): il processore non legge né esegue dove
    /// `$01` mette il BASIC o il KERNAL, che il banco non ha (lì vedrebbe la RAM)
    pub rom_guard: bool,
    /// dentro un'istruzione (o l'ingresso di un NMI): solo allora le letture si controllano
    in_cpu: bool,
    /// lettura in corso dal PC (codice eseguito, non dato)
    fetching: bool,
    /// la prima lettura sotto una ROM nell'istruzione: indirizzo e se era codice
    rom_fault: std::cell::Cell<Option<(u16, bool)>>,
    /// frame del banco di prova (per i messaggi; 0 se non lo dice)
    pub frame_no: u32,
    /// l'ultimo ingresso nel codice della cartuccia: PC di prima, PC nella cartuccia, `$01`
    cart_entry: Option<(u16, u16, u8)>,
    in_cart: bool,
    last_pc: u16,
    /// PADDWS_C64_ROMMAP_LOG: le violazioni della mappa non fermano il banco; ogni PC la prima
    /// volta su stderr (per elencarle tutte)
    rom_log: Option<Vec<u16>>,
}

/// Parti di un gestore di fascia nel profilo (`HProf`), indici di `HProf::cpu` e `HProf::vic`.
pub const HP_PARTS: usize = 10;
pub const HP_IN: u8 = 0; // interrupt e ingresso (bg_slots)
pub const HP_NEST: u8 = 8; // interrupt annidati (cambi a metà racchetta), con il loro ingresso
pub const HP_OTHER: u8 = 9; // altro codice al primo livello

/// Un ingresso chiuso del profilo: inizio, fascia, ingresso (BG_LV), cicli del processore e rubati
/// per parte.
pub type HRow = (u64, u8, u8, [u32; HP_PARTS], [u32; HP_PARTS]);

/// Profilo dei gestori delle fasce (banco, `PADDWS_C64_BG_HPROF`): dall'interrupt che entra da
/// `bg_slots` al suo rti, i cicli del processore e quelli rubati dal VIC-II (badline e DMA degli
/// sprite) per parte del gestore (`map`: parte + 1 per PC, 0 fuori). Gli interrupt annidati si
/// contano a parte (HP_NEST); un interrupt del raster che passa dagli ingressi (`bg_r`) non è una
/// fascia e si scarta.
#[derive(Clone, Default)]
pub struct HProf {
    pub map: Vec<u8>,
    pub slots: (u16, u16),
    pub raster: u16,
    pub com: u16,
    /// BG_LV: per fascia l'ingresso scritto (livello, + 5 con i registri comuni)
    pub lv_at: u16,
    pub depth: u32,
    pub open: bool,
    pub t0: u64,
    pub band: u8,
    pub cpu: [u32; HP_PARTS],
    pub vic: [u32; HP_PARTS],
    /// ingressi chiusi
    pub rows: Vec<HRow>,
}

/// Categorie del codice per `CatProf`: fuori da ogni ingresso, programma del frame, interrupt del
/// raster del gioco (da irq_stage), interrupt (ingressi e gestori delle fasce), copia dei registri
/// (bg_rcopy), pianificatore, tick del tema (th_tick), coda di bg_run.
pub const CAT_NONE: u8 = 0;
pub const CAT_GAME: u8 = 1;
pub const CAT_GIRQ: u8 = 2;
pub const CAT_BAND: u8 = 3;
pub const CAT_RCOPY: u8 = 4;
pub const CAT_PLAN: u8 = 5;
pub const CAT_TICK: u8 = 6;
pub const CAT_RUN: u8 = 7;
pub const CAT_N: usize = 8;

/// Profilo per categorie (banco, `PADDWS_C64_CATS`): cicli del processore e cicli rubati dal
/// VIC-II per categoria, dalle istruzioni che cominciano a `from` in poi. La categoria è quella
/// dell'ultimo ingresso aperto: `entry` dà per PC la categoria (0: nessuna) e le categorie in cui
/// l'ingresso vale (bit per categoria: la ROM del tema copre MAIN agli stessi indirizzi); un
/// ingresso si chiude quando lo stack risale oltre quello dell'arrivo. Ogni interrupt apre
/// CAT_BAND.
#[derive(Clone)]
pub struct CatProf {
    pub entry: Vec<(u8, u8)>,
    pub open: Vec<(u8, u8)>,
    pub from: u64,
    pub cpu: [u64; CAT_N],
    pub vic: [u64; CAT_N],
    /// (con `per_pc`) cicli del processore e rubati per categoria e PC (indice categoria * 65536 +
    /// PC; l'interrupt stesso al PC $FFFE), e gli indici toccati dall'azzeramento
    pub per_pc: Vec<(u32, u32)>,
    pub touched: Vec<u32>,
    /// un PC da osservare (0: nessuno) e il ciclo della sua prima esecuzione nel frame
    pub watch: u16,
    pub watch_at: Option<u64>,
    /// (con `per_pc`) le istruzioni prima di `watch` nel frame: PC, cicli del processore e rubati
    pub pre: Vec<(u16, u32, u32)>,
}

impl Default for CatProf {
    fn default() -> Self {
        Self { entry: vec![(0, 0); 0x10000], open: Vec::new(), from: 0, cpu: [0; CAT_N], vic: [0; CAT_N], per_pc: Vec::new(), touched: Vec::new(), watch: 0, watch_at: None, pre: Vec::new() }
    }
}

impl CatProf {
    /// Abilita il conto per PC.
    pub fn enable_per_pc(&mut self) {
        self.per_pc = vec![(0, 0); CAT_N * 0x10000];
    }

    /// Azzera i conti del frame.
    pub fn reset(&mut self, from: u64) {
        self.from = from;
        self.cpu = [0; CAT_N];
        self.vic = [0; CAT_N];
        self.watch_at = None;
        self.pre.clear();
        for &i in &self.touched {
            self.per_pc[i as usize] = (0, 0);
        }
        self.touched.clear();
    }

    fn add_pc(&mut self, cat: usize, pc: u16, d: u64, s: u64) {
        if self.per_pc.is_empty() {
            return;
        }
        let i = cat * 0x10000 + usize::from(pc);
        if self.watch != 0 && self.watch_at.is_none() {
            self.pre.push((pc, d as u32, s as u32));
        }
        let e = &mut self.per_pc[i];
        if *e == (0, 0) {
            self.touched.push(i as u32);
        }
        e.0 += d as u32;
        e.1 += s as u32;
    }
}

/// Le attese del programma sulla tappa degli interrupt del raster: le etichette `irqw_*` (bg_load
/// in bg.s, bg_pcall e le altre del motore, in MAIN o nella ROM del tema) su un `cpx irq_stage+1`
/// con in X la tappa da aspettare, seguito dall'uscita quando cambia (`beq` su sé stesso, poi il
/// controllo di nuovo). Senza gli interrupt veri (`irq.on` falso: prima dell'accensione dello
/// sfondo) la tappa non cambia mai: a uno dei PC `at`, se lì c'è davvero quel `cpx` (letto come lo
/// vede il processore: la ROM del tema copre MAIN agli stessi indirizzi), il banco aspetta che il
/// raster passi la riga del cambio (`ft_line` se X è `ft_stage`, se no `ar_line`, come il
/// programma) e mette nella tappa (`stage`) quella del frame (`frame`: come dopo l'ultimo cambio);
/// il `cpx` allora esce da sé. A fine `call` la tappa torna com'era (il banco non esegue
/// l'interrupt del frame che la rimetterebbe).
#[derive(Clone)]
pub struct IrqWait {
    pub at: Vec<u16>,
    pub stage: u16,
    pub frame: u8,
    pub ft_stage: u16,
    pub ft_line: u16,
    pub ar_line: u16,
    pub saved: Option<u8>,
}

/// Fasce dello sfondo simulate (PADDWS_C64_BANDS o PADDWS_C64_THEME del banco): ai cicli `at` del
/// frame (assoluti, li mette il banco prima di ogni frame), finché il programma lavora (dentro
/// `call`), la fascia k ruba `cost[k]` cicli. La prima (`irq[k]` falso) non ha interrupt: i suoi
/// registri li scrive `apply_shadows` e costa solo il DMA; con il byte `hold_addr` (`bg_hold`)
/// diverso da zero lo sfondo è spento per tutto il frame. Le altre hanno l'interrupt, che guarda il
/// bit `zone[k]` del byte `ok_addr` (`bg_ok`), o per gli esperimenti la fase (l'indice + 1 del
/// marcatore più avanti già raggiunto, `Cpu::marks_t`) e la maschera `ok[fase]` (bit k): se la
/// fascia non è ammessa spegne lo sfondo per il resto del frame (timer fermo, sprite dello sfondo
/// tolti da $D015), senza costo.
#[derive(Clone, Default)]
pub struct Bands {
    pub at: Vec<u64>,
    pub cost: Vec<u64>,
    pub irq: Vec<bool>,
    /// per fase la maschera delle fasce ammesse (vuota: `ok_addr`, o tutte)
    pub ok: Vec<u8>,
    /// zona (bit di `bg_ok`) di ogni fascia, e gli indirizzi di `bg_ok` e `bg_hold`
    pub zone: Vec<u8>,
    pub ok_addr: Option<u16>,
    pub hold_addr: Option<u16>,
    pub next: usize,
    /// sfondo spento per il resto del frame
    pub stopped: bool,
    /// nel frame: fasce pagate mentre il programma lavora, fascia dello spegnimento (255 nessuna),
    /// cicli rubati
    pub taken: u32,
    pub stop_at: u8,
    pub stolen: u64,
}

/// Profilo inclusivo (vedi `Cpu::inclusive`).
#[derive(Clone)]
pub struct Inclusive {
    /// subroutine aperte: stack dopo il JSR, indirizzo, ciclo della chiamata
    pub open: Vec<(u8, u16, u64)>,
    pub cycles: Vec<u64>,
    /// chiamate per indirizzo di subroutine
    pub calls: Vec<u32>,
    /// la chiamata più lunga per indirizzo di subroutine (non si azzera tra i frame)
    pub longest: Vec<u64>,
    /// i cicli dopo `Cpu::split_at` (con `cycles` il totale)
    pub post: Vec<u64>,
}

impl Default for Inclusive {
    fn default() -> Self {
        Self { open: Vec::new(), cycles: vec![0; 0x10000], calls: vec![0; 0x10000], longest: vec![0; 0x10000], post: vec![0; 0x10000] }
    }
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

impl Cpu {
    /// Linee del joystick lette dal programma: nel campo girato, in partita, i comandi del banco
    /// (su, giù, destra, sinistra come oggi) diventano quelli del joystick girato: su <- destra,
    /// giù <- sinistra, destra <- su, sinistra <- giù (l'inversa di rot_joy).
    fn rotated_joy(&self, v: u8) -> u8 {
        let Some((state, paddle)) = self.rot_joy else { return v };
        if !matches!(self.mem[state as usize], 6 | 7) || self.mem[paddle as usize] != 0 {
            return v;
        }
        let p = !v & 0x0F;
        let phys = (p & 1) << 3 | (p & 2) << 1 | (p & 8) >> 3 | (p & 4) >> 1;
        (v | 0x0F) & !phys
    }

    pub fn new() -> Self {
        let mut cpu = Self {
            a: 0,
            x: 0,
            y: 0,
            sp: 0xFF,
            sp_min: 0xFF,
            pc: 0,
            p: U | I,
            mem: Box::new([0; 0x10000]),
            under_io: Box::new([0; 0x1000]),
            char_rom: fake_char_rom(),
            cycles: 0,
            watch: None,
            writes: Vec::new(),
            stamp: false,
            write_cycles: Vec::new(),
            touched: std::cell::RefCell::new(Vec::new()),
            touch_play: None,
            profile: None,
            cov: None,
            inclusive: None,
            split_at: None,
            profile_post: None,
            marks_idx: None,
            marks_t: Vec::new(),
            bands: None,
            mark_at: None,
            mark: None,
            mark_fx_at: None,
            mark_fx: None,
            joy_port2: 0xFF,
            joy_port1: 0xFF,
            rot_joy: None,
            frame_start: None,
            frame_flag_at: None,
            vic: Vic::default(),
            cia2: Cia2::default(),
            nmi_pending: false,
            nmis: 0,
            ef: None,
            ef_on: false,
            ef_cycles: 0,
            irq: Irq::default(),
            cur_pc: 0,
            probe_idx: None,
            probe_log: Vec::new(),
            bg_code: None,
            bg_code2: None,
            bg_code3: Vec::new(),
            bg_log: Vec::new(),
            dbg_w: None,
            dbg_log: Vec::new(),
            vic_log: None,
            i_spans: None,
            i_min: 60,
            i_watch: None,
            i_open: None,
            svc_log: Vec::new(),
            irq_ring: std::collections::VecDeque::new(),
            kernal_from: None,
            rule: None,
            irq_wait: None,
            hprof: None,
            catp: None,
            rom_guard: true,
            in_cpu: false,
            fetching: false,
            rom_fault: std::cell::Cell::new(None),
            frame_no: 0,
            cart_entry: None,
            in_cart: false,
            last_pc: 0,
            rom_log: std::env::var_os("PADDWS_C64_ROMMAP_LOG").map(|_| Vec::new()),
        };
        cpu.cia_reset();
        cpu
    }

    /// I timer dei due CIA come dopo il reset del C64: contatori e latch a $FFFF, fermi (VICE fa
    /// lo stesso). (I registri nella memoria, che il banco legge quando il timer non è seguito,
    /// restano a 0: `seed_from_time` li legge e con $FF le partite di `frames` cambierebbero.)
    fn cia_reset(&mut self) {
        let q = &mut self.irq;
        (q.ta_latch, q.ta_val, q.tb_latch, q.tb_val) = (0xFFFF, 0xFFFF, 0xFFFF, 0xFFFF);
        self.cia2.latch = 0xFFFF;
        self.cia2.left = 0x10000;
        // (prova: PADDWS_C64_TB=0|ffff|rand, il timer B del CIA1 fermo a quel valore, anche nella
        // memoria che il banco legge a modello spento, finché il programma non lo scrive)
        if let Ok(v) = std::env::var("PADDWS_C64_TB") {
            let tb = match v.as_str() {
                "rand" => (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos()) >> 8) as u16,
                h => u16::from_str_radix(h, 16).unwrap_or(0xFFFF),
            };
            (self.irq.tb_latch, self.irq.tb_val) = (tb, tb);
            self.mem[0xDC06..=0xDC07].copy_from_slice(&tb.to_le_bytes());
        }
    }

    /// La ROM del C64 che `$01` mette a quell'indirizzo e il banco non ha: il BASIC a $A000-$BFFF
    /// (LORAM e HIRAM, se la cartuccia non ci mette la sua ROMH) e il KERNAL a $E000-$FFFF (HIRAM,
    /// se la cartuccia non è in Ultimax). Le scritture lì vanno nella RAM sotto, come sul C64.
    fn rom_under(&self, addr: u16) -> Option<&'static str> {
        if self.ef_on && self.ef.as_ref().is_some_and(|ef| ef.maps(addr, self.mem[1])) {
            return None;
        }
        let port = self.mem[1];
        if (0xA000..0xC000).contains(&addr) && port & 3 == 3 {
            Some("BASIC")
        } else if addr >= 0xE000 && port & 2 != 0 {
            Some("KERNAL")
        } else {
            None
        }
    }

    /// Messaggio per una lettura o un'esecuzione sotto una ROM che il banco non ha.
    fn rom_fault_text(&self, addr: u16, code: bool) -> String {
        let what = if code { "esegue" } else { "legge" };
        let rom = self.rom_under(addr).unwrap_or("?");
        let (mode, bank) = self.ef.as_ref().map_or((0, 0), |ef| (ef.mode & 7, ef.bank));
        let entry = self.cart_entry.map_or("nessun ingresso nella cartuccia".to_string(), |(from, to, port)| {
            format!("ultimo ingresso nella cartuccia da ${from:04X} a ${to:04X} con $01 = ${port:02X}")
        });
        let stack: Vec<String> = (1..=8u16)
            .map(|k| 0x100 + (self.sp as u16 + k) % 0x100)
            .map(|a| format!("{:02X}", self.mem[a as usize]))
            .collect();
        format!(
            "mappa della memoria: frame {}, PC ${:04X} {what} ${addr:04X} dove c'è il {rom} ($01 = ${:02X}, cartuccia modo {mode} banco {bank}); {entry}; pila da $01{:02X}: {}",
            self.frame_no,
            self.cur_pc,
            self.mem[1],
            self.sp.wrapping_add(1),
            stack.join(" ")
        )
    }

    /// L'indirizzo è nella RAM sotto l'I/O, con l'I/O spento.
    fn ram_under_io(&self, addr: u16) -> bool {
        (0xD000..0xE000).contains(&addr) && self.mem[1] & 3 == 0
    }

    /// Al posto dell'I/O c'è la ROM dei caratteri (CHAREN = 0): le letture la vedono, le
    /// scritture vanno nella RAM sotto.
    fn char_rom_on(&self, addr: u16) -> bool {
        (0xD000..0xE000).contains(&addr) && self.mem[1] & 3 != 0 && self.mem[1] & 4 == 0
    }

    /// Riga del raster al ciclo corrente (con `frame_start`: lì comincia la riga 250).
    pub fn raster_line(&self) -> u64 {
        // (durante un'istruzione `cycles` è già alla sua fine: la lettura è nell'ultimo ciclo)
        let pos = self.cycles.saturating_sub(self.frame_start.unwrap_or(0) + 1);
        (250 + pos / crate::line_cycles()) % crate::raster_lines()
    }

    /// Stato del VIC-II per la riga che comincia: badline e sprite accesi su quella riga.
    fn vic_line(&mut self) {
        let cpl = crate::line_cycles() as u32;
        let (line, d011) = (self.vic.line, self.mem[0xD011]);
        if line == 0x30 {
            self.vic.den = d011 & 0x10 != 0;
        }
        let mut mask = std::mem::take(&mut self.vic.carry);
        if self.vic.den && (0x30..=0xF7).contains(&line) && line & 7 == (d011 & 7) as u32 {
            mask |= ((1u128 << 43) - 1) << 12; // cicli 12-54
        }
        let (on, tall) = (self.mem[0xD015], self.mem[0xD017]);
        for n in 0..8 {
            let bit = 1u8 << n;
            if self.vic.dma[n] == 0 && on & bit != 0 && self.mem[0xD001 + 2 * n] as u32 == line & 0xFF {
                self.vic.dma[n] = if tall & bit != 0 { 42 } else { 21 };
            }
            if self.vic.dma[n] > 0 {
                self.vic.dma[n] -= 1;
                // puntatore dello sprite n al ciclo 58 + 2n sul PAL (dal 3 nella riga dopo), 59 + 2n
                // sull'NTSC (6567R8, righe di 65 cicli); BA basso dai tre cicli prima a quello dopo
                let p = if crate::ntsc() { 59 } else { 58 } + 2 * n as u32;
                mask |= 0b11111u128 << (p - 3);
            }
        }
        self.vic.carry = mask >> cpl;
        self.vic.mask = mask & ((1u128 << (cpl + 1)) - 1);
    }

    /// Porta lo stato del VIC-II alla riga del ciclo corrente.
    fn vic_sync(&mut self) {
        let cpl = crate::line_cycles();
        if self.vic.anchor != self.frame_start {
            let start = self.frame_start.unwrap_or(0);
            // frame di seguito: lo stato continua; se no riparte dalla riga 250
            let next = self.vic.line_start + cpl;
            if self.vic.anchor.is_none() || start < self.vic.line_start || start > next {
                self.vic.line_start = start;
                self.vic.line = 250;
                self.vic.carry = 0;
                self.vic.low = 0;
                // sprite ancora in lettura alla riga 250 (i registri sono quelli del frame prima)
                let (on, tall) = (self.mem[0xD015], self.mem[0xD017]);
                for n in 0..8 {
                    let rows = if tall >> n & 1 != 0 { 42 } else { 21 };
                    let done = 250u8.wrapping_sub(self.mem[0xD001 + 2 * n]);
                    self.vic.dma[n] = if on >> n & 1 != 0 && done < rows { rows - done } else { 0 };
                }
                self.vic_line();
            }
            self.vic.anchor = self.frame_start;
        }
        while self.cycles >= self.vic.line_start + cpl {
            self.vic.line_start += cpl;
            self.vic.line = (self.vic.line + 1) % crate::raster_lines() as u32;
            self.vic_line();
        }
    }

    /// Un ciclo del processore (di scrittura o no): con il VIC-II del frame, prima i cicli in cui
    /// BA lo tiene fermo.
    fn bus(&mut self, write: bool) {
        if self.frame_start.is_some_and(|s| self.cycles >= s) {
            loop {
                self.vic_sync();
                let c = (self.cycles - self.vic.line_start) as u32 + 1;
                if self.vic.mask >> c & 1 == 0 {
                    self.vic.low = 0;
                    break;
                }
                self.vic.low = self.vic.low.saturating_add(1);
                if write && self.vic.low <= 3 {
                    break;
                }
                self.cycles += 1;
                self.vic.stolen += 1;
            }
        }
        self.cycles += 1;
    }

    /// Rifà i cicli dell'istruzione appena eseguita (da `before`) uno per uno sul bus, con quelli
    /// di scrittura in `writes` (bit k = ciclo k, da 0): aggiunge i cicli rubati dal VIC-II.
    fn bus_replay(&mut self, before: u64, writes: u8) {
        if self.frame_start.is_none() {
            return;
        }
        let n = self.cycles - before;
        self.cycles = before;
        for k in 0..n {
            self.bus(writes >> k & 1 != 0);
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        if self.in_cpu
            && !self.fetching
            && let Some(c) = self.cov.as_ref()
        {
            let (rom, i) = c.at(if self.ef_on { self.ef.as_deref() } else { None }, self.mem[1], addr);
            if rom {
                c.rom.borrow_mut()[i] |= 2;
            } else {
                c.ram.borrow_mut()[i] |= 2;
            }
        }
        if self.ef_on
            && let Some(v) = self.ef.as_ref().and_then(|ef| ef.read(addr, self.mem[1]))
        {
            return v;
        }
        if self.in_cpu
            && self.rom_guard
            && (addr >= 0xE000 || (0xA000..0xC000).contains(&addr))
            && self.rom_fault.get().is_none()
            && self.rom_under(addr).is_some()
        {
            self.rom_fault.set(Some((addr, self.fetching)));
        }
        if self.ram_under_io(addr) {
            return self.under_io[addr as usize - 0xD000];
        }
        if self.char_rom_on(addr) {
            return self.char_rom[addr as usize - 0xD000];
        }
        match addr {
            0xD019 | 0xDC04..=0xDC07 | 0xDC0D if self.irq.on => self.irq_read(addr),
            // registri di controllo dei CIA: il bit 4 (carica il latch) è un impulso, letto vale 0
            // (i gestori degli interrupt leggono $DD0E e lo riscrivono)
            0xDC0E | 0xDC0F | 0xDD0E | 0xDD0F => self.mem[addr as usize] & !0x10,
            0xDC00 => self.mem[addr as usize] & self.rotated_joy(self.joy_port2),
            0xDC01 => self.mem[addr as usize] & self.rotated_joy(self.joy_port1),
            0xDD0D => {
                let v = self.cia2.flag.get() as u8 | if self.cia2.line.get() { 0x80 } else { 0 };
                self.cia2.flag.set(false);
                self.cia2.line.set(false);
                v
            }
            0xD011 | 0xD012 if self.frame_start.is_some() => {
                let line = self.raster_line();
                if addr == 0xD012 {
                    line as u8
                } else {
                    (self.mem[addr as usize] & 0x7F) | ((line >> 1) as u8 & 0x80)
                }
            }
            a if self.frame_flag_at == Some(a) && self.frame_start.is_some() && !self.irq.on => {
                // l'interrupt del frame dopo alza frame_flag appena comincia la riga 250: il programma
                // non può leggere quella riga in $D012 e poi frame_flag ancora a zero
                let irq = self.cycles.saturating_sub(self.frame_start.unwrap_or(0)) >= crate::frame_cycles();
                self.mem[addr as usize] | irq as u8
            }
            _ => {
                if let Ok(mut t) = self.touched.try_borrow_mut()
                    && !t.is_empty()
                {
                    // bit 1 se toccato in partita (touch_play: indirizzo di state e ST_PLAY)
                    let play = self.touch_play.is_some_and(|(s, v)| self.mem[s as usize] == v);
                    t[addr as usize] |= if play { 2 } else { 1 };
                }
                self.mem[addr as usize]
            }
        }
    }

    pub fn write(&mut self, addr: u16, v: u8) {
        if let Some((lo, hi)) = self.bg_code
            && ((lo..=hi).contains(&self.cur_pc)
                || self.bg_code2.is_some_and(|(a, b)| (a..=b).contains(&self.cur_pc))
                || self.bg_code3.iter().any(|&(a, b)| (a..=b).contains(&self.cur_pc)))
            && !(lo..=hi).contains(&addr)
            && !(0x100..0x200).contains(&addr)
        {
            self.bg_log.push((addr, v, self.cycles, self.cur_pc));
            if let Some(c) = self.cov.as_mut() {
                let i = (usize::from(c.ctx) << 16) | addr as usize;
                c.ram.get_mut()[i] |= 8;
            }
        }
        if self.in_cpu
            && let Some(c) = self.cov.as_mut()
        {
            let ef = if self.ef_on { self.ef.as_deref() } else { None };
            let from_cart = ef.is_some_and(|e| e.maps(self.cur_pc, self.mem[1]));
            let i = (usize::from(c.ctx) << 16) | addr as usize;
            c.ram.get_mut()[i] |= 4 | if from_cart { 16 } else { 0 };
            c.ram_w[i] = self.cur_pc;
        }
        if let Some((lo, hi)) = self.dbg_w
            && (lo..=hi).contains(&addr)
        {
            self.dbg_log.push((addr, v, self.cycles, self.cur_pc));
        }
        if self.ef_on
            && let Some(ef) = self.ef.as_mut()
            && ef.write(addr, v)
        {
            return;
        }
        if self.ram_under_io(addr) || self.char_rom_on(addr) {
            self.under_io[addr as usize - 0xD000] = v;
            return;
        }
        self.mem[addr as usize] = v;
        if let Some(l) = self.vic_log.as_mut()
            && ((0xD000..=0xD02E).contains(&addr) || ((0xC000..0xD000).contains(&addr) && addr & 0x3FF >= 0x3F8))
        {
            l.push((addr, v, self.cycles));
        }
        if let Some(ef) = self.ef.as_mut() {
            match addr {
                0xDE00 => ef.bank = v & 0x3F,
                0xDE02 => {
                    ef.mode = v & 7;
                    self.ef_on = ef.mode != EF_OFF;
                }
                _ => {}
            }
        }
        if matches!(addr, 0xD011 | 0xD012 | 0xD019 | 0xDC04..=0xDC07 | 0xDC0D..=0xDC0F) {
            self.irq_write(addr, v);
        }
        let t = &mut self.cia2;
        match addr {
            0xDD04 => t.latch = (t.latch & 0xFF00) | v as u16,
            0xDD05 => {
                t.latch = (t.latch & 0x00FF) | (v as u16) << 8;
                if !t.running {
                    t.left = t.latch as u64 + 1;
                }
            }
            0xDD0D if v & 1 != 0 => {
                t.mask = v & 0x80 != 0;
                self.nmi_edge();
            }
            0xDD0E => {
                t.running = v & 1 != 0;
                t.one_shot = v & 8 != 0;
                if v & 0x10 != 0 {
                    t.left = t.latch as u64 + 1;
                }
            }
            _ => {}
        }
        if let Some((lo, hi)) = self.watch
            && (lo..=hi).contains(&addr)
        {
            self.writes.push((addr, v));
            if self.stamp {
                self.write_cycles.push(self.cycles);
            }
        }
    }

    pub fn read16(&self, addr: u16) -> u16 {
        u16::from_le_bytes([self.read(addr), self.read(addr.wrapping_add(1))])
    }

    /// Copia `data` in memoria a partire da `addr`.
    pub fn load(&mut self, addr: u16, data: &[u8]) {
        let a = addr as usize;
        self.mem[a..a + data.len()].copy_from_slice(data);
    }

    fn fetch(&mut self) -> u8 {
        if let Some(c) = self.cov.as_mut() {
            let ef = if self.ef_on { self.ef.as_deref() } else { None };
            let (rom, i) = c.at(ef, self.mem[1], self.pc);
            if rom {
                c.rom.get_mut()[i] |= 1;
                c.rom_x[i] = c.rom_x[i].saturating_add(1);
            } else {
                c.ram.get_mut()[i] |= 1;
                c.ram_x[i] = c.ram_x[i].saturating_add(1);
            }
        }
        self.fetching = true;
        let v = self.read(self.pc);
        self.fetching = false;
        self.pc = self.pc.wrapping_add(1);
        v
    }

    fn fetch16(&mut self) -> u16 {
        let lo = self.fetch();
        let hi = self.fetch();
        u16::from_le_bytes([lo, hi])
    }

    fn push(&mut self, v: u8) {
        self.write(0x100 | self.sp as u16, v);
        self.sp = self.sp.wrapping_sub(1);
        self.sp_min = self.sp_min.min(self.sp);
    }

    fn pull(&mut self) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        self.read(0x100 | self.sp as u16)
    }

    fn set_nz(&mut self, v: u8) {
        self.p = (self.p & !(N | Z)) | (v & N) | if v == 0 { Z } else { 0 };
    }

    fn flag(&mut self, f: u8, on: bool) {
        if on {
            self.p |= f;
        } else {
            self.p &= !f;
        }
    }

    /// Chiama la subroutine a `addr` (come un JSR) ed esegue finché non ritorna; restituisce i
    /// cicli spesi, JSR e RTS compresi. Si ferma con un errore oltre `max_cycles` o su un
    /// opcode non documentato.
    pub fn call(&mut self, addr: u16, max_cycles: u64) -> Result<u64, String> {
        // indirizzo di ritorno fittizio: quando il PC ci arriva la subroutine è finita
        const SENTINEL: u16 = 0xFFF0;
        let start = self.cycles;
        let ret = SENTINEL.wrapping_sub(1);
        self.push((ret >> 8) as u8);
        self.push(ret as u8);
        self.pc = addr;
        self.cycles += 6;
        while self.pc != SENTINEL {
            if self.irq.on {
                self.irq_service();
            }
            let (pc, before) = (self.pc, self.cycles);
            if self.rule.is_some() {
                self.rule_hook(pc);
            }
            if !self.irq.on && self.irq_wait.as_ref().is_some_and(|w| w.at.contains(&pc)) {
                self.irq_wait_hook(pc);
            }
            if self.probe_idx.is_some() && self.pc == pc {
                self.probe(pc);
            }
            let jsr = self.inclusive.is_some() && self.mem[pc as usize] == 0x20;
            if self.mark_at == Some(pc) && self.mark.is_none() {
                self.mark = Some(self.cycles);
            }
            if self.mark_fx_at == Some(pc) && self.mark_fx.is_none() {
                self.mark_fx = Some(self.cycles);
            }
            if let Some(idx) = &self.marks_idx {
                let k = idx[pc as usize] as usize;
                if k > 0 && self.marks_t[k - 1] == u64::MAX {
                    self.marks_t[k - 1] = before;
                }
            }
            let post = self.split_at.is_some_and(|s| before >= s);
            if let Some(b) = &mut self.bands {
                while b.next < b.at.len() && self.cycles >= b.at[b.next] {
                    let k = b.next;
                    b.next += 1;
                    if b.stopped {
                        continue;
                    }
                    if !b.irq[k] && b.hold_addr.is_some_and(|a| self.mem[a as usize] != 0) {
                        b.stopped = true;
                        b.stop_at = 254;
                        continue;
                    }
                    if b.irq[k] && !b.ok.is_empty() {
                        let phase = self.marks_t.iter().rposition(|&t| t != u64::MAX).map_or(0, |i| i + 1);
                        if b.ok.get(phase).is_none_or(|m| m >> k & 1 == 0) {
                            b.stopped = true;
                            b.stop_at = k as u8;
                            continue;
                        }
                    } else if b.irq[k] && b.ok_addr.is_some_and(|a| self.mem[a as usize] >> b.zone[k] & 1 == 0) {
                        b.stopped = true;
                        b.stop_at = k as u8;
                        continue;
                    }
                    b.taken += 1;
                    b.stolen += b.cost[k];
                    self.cycles += b.cost[k];
                }
            }
            let (op, stolen0, sp0) = (self.mem[pc as usize], self.vic.stolen, self.sp);
            self.step()?;
            if self.hprof.is_some() {
                self.hprof_step(pc, op, before, stolen0);
            }
            if self.catp.is_some() {
                self.cat_step(pc, sp0, before, stolen0);
            }
            if let Some(p) = &mut self.profile {
                p[pc as usize] += self.cycles - before;
            }
            if post && let Some(p) = &mut self.profile_post {
                p[pc as usize] += self.cycles - before;
            }
            if let Some(inc) = &mut self.inclusive {
                while let Some(&(sp, target, at)) = inc.open.last()
                    && self.sp > sp
                    && !jsr
                {
                    inc.open.pop();
                    let long = &mut inc.longest[target as usize];
                    *long = (*long).max(self.cycles - at);
                }
                for &(_, target, _) in &inc.open {
                    inc.cycles[target as usize] += self.cycles - before;
                    if post {
                        inc.post[target as usize] += self.cycles - before;
                    }
                }
                if jsr {
                    inc.calls[self.pc as usize] += 1;
                    inc.open.push((self.sp, self.pc, before));
                }
            }
            if (0xDF00..0xE000).contains(&pc) {
                self.ef_cycles += self.cycles - before;
            }
            if self.cycles - start > max_cycles {
                return Err(format!("oltre {max_cycles} cicli a ${:04X}", self.pc));
            }
        }
        if let Some(w) = self.irq_wait.as_mut()
            && let Some(v) = w.saved.take()
        {
            self.mem[w.stage as usize] = v;
        }
        Ok(self.cycles - start)
    }

    /// Richiesta del timer abilitata: la linea dell'NMI scende (il 6502 sente solo il fronte).
    fn nmi_edge(&mut self) {
        let t = &self.cia2;
        if t.flag.get() && t.mask && !t.line.get() {
            t.line.set(true);
            self.nmi_pending = true;
        }
    }

    /// Il timer A del CIA2 avanza di `n` cicli.
    fn cia2_tick(&mut self, mut n: u64) {
        while self.cia2.running && n >= self.cia2.left {
            n -= self.cia2.left;
            self.cia2.left = self.cia2.latch as u64 + 1;
            self.cia2.flag.set(true);
            if self.cia2.one_shot {
                self.cia2.running = false;
            }
            self.nmi_edge();
        }
        if self.cia2.running {
            self.cia2.left -= n;
        }
    }

    /// Timer A del CIA1 al ciclo `t`: il valore (in corsa, dal prossimo underflow) e gli underflow
    /// da `ta_next` fino a `t` compreso.
    fn ta_at(&self, t: u64) -> (u16, u64) {
        let q = &self.irq;
        if !q.ta_run {
            return (q.ta_val, 0);
        }
        let p = u64::from(q.ta_latch) + 1;
        if t < q.ta_next {
            return ((q.ta_next - t - 1) as u16, 0);
        }
        let k = (t - q.ta_next) / p + 1;
        ((q.ta_next + k * p - t - 1) as u16, k)
    }

    /// Timer B del CIA1 al ciclo `t` (`irq_update` l'ha già portato all'inizio dell'istruzione).
    fn tb_at(&self, t: u64) -> u16 {
        let q = &self.irq;
        if !q.tb_run || !q.tb_ta {
            return q.tb_val;
        }
        let k = self.ta_at(t).1;
        let v = u64::from(q.tb_val);
        if k <= v {
            (v - k) as u16
        } else {
            let l = u64::from(q.tb_latch) + 1;
            (u64::from(q.tb_latch) - (k - v - 1) % l) as u16
        }
    }

    fn irq_read(&self, addr: u16) -> u8 {
        let q = &self.irq;
        match addr {
            0xD019 => {
                let on = q.d019 & self.mem[0xD01A] & 0x0F != 0;
                (q.d019 & 0x0F) | 0x70 | if on { 0x80 } else { 0 }
            }
            0xDC04 => self.ta_at(self.cycles).0 as u8,
            0xDC05 => (self.ta_at(self.cycles).0 >> 8) as u8,
            0xDC06 => self.tb_at(self.cycles) as u8,
            0xDC07 => (self.tb_at(self.cycles) >> 8) as u8,
            _ => {
                // $DC0D: i flag (bit 7 se uno è abilitato), azzerati dalla lettura
                let f = q.icr.get();
                q.icr.set(0);
                f | if f & q.icr_mask & 0x1F != 0 { 0x80 } else { 0 }
            }
        }
    }

    /// Il CIA1 fino al ciclo `now`: underflow del timer A e, contati da lì, quelli del timer B
    /// (flag degli interrupt).
    fn cia1_advance(&mut self, now: u64) {
        let q = &mut self.irq;
        while q.ta_run && now >= q.ta_next {
            let t = q.ta_next;
            q.ta_next += u64::from(q.ta_latch) + 1;
            q.icr.set(q.icr.get() | 1);
            if q.tb_run && q.tb_ta {
                if q.tb_val == 0 {
                    q.tb_val = q.tb_latch;
                    q.icr.set(q.icr.get() | 2);
                    if q.tb_log.len() < 64 {
                        q.tb_log.push(t);
                    }
                    if q.tb_one {
                        q.tb_run = false;
                    }
                } else {
                    q.tb_val -= 1;
                }
            }
        }
    }

    /// Scritture nei registri che `Irq` segue (il valore è già in `mem`).
    fn irq_write(&mut self, addr: u16, v: u8) {
        let now = self.cycles;
        self.cia1_advance(now);
        let line = self.irq.on.then(|| self.raster_line());
        let q = &mut self.irq;
        match addr {
            0xD011 | 0xD012 => {
                // il confronto scritto uguale alla riga corrente: l'interrupt subito
                let cmp = u64::from(self.mem[0xD012]) | u64::from(self.mem[0xD011] & 0x80) << 1;
                if line == Some(cmp) && self.frame_start.is_some() {
                    q.d019 |= 1;
                }
            }
            0xD019 => q.d019 &= !v,
            0xDC04 => q.ta_latch = q.ta_latch & 0xFF00 | u16::from(v),
            0xDC05 => {
                q.ta_latch = q.ta_latch & 0x00FF | u16::from(v) << 8;
                if !q.ta_run {
                    q.ta_val = q.ta_latch;
                }
            }
            0xDC06 => q.tb_latch = q.tb_latch & 0xFF00 | u16::from(v),
            0xDC07 => {
                q.tb_latch = q.tb_latch & 0x00FF | u16::from(v) << 8;
                if !q.tb_run {
                    q.tb_val = q.tb_latch;
                }
            }
            0xDC0D => {
                if v & 0x80 != 0 {
                    q.icr_mask |= v & 0x1F;
                } else {
                    q.icr_mask &= !v & 0x1F;
                }
            }
            0xDC0E => {
                // valore corrente se in corsa, poi carica (bit 4) e parte (bit 0): il primo
                // conteggio due cicli dopo
                let cur = if q.ta_run {
                    let p = u64::from(q.ta_latch) + 1;
                    let t = if now >= q.ta_next { q.ta_next + ((now - q.ta_next) / p + 1) * p } else { q.ta_next };
                    (t - now - 1) as u16
                } else {
                    q.ta_val
                };
                let val = if v & 0x10 != 0 { q.ta_latch } else { cur };
                q.ta_run = v & 1 != 0;
                q.ta_val = val;
                if q.ta_run {
                    q.ta_next = now + u64::from(val) + 2;
                }
            }
            0xDC0F => {
                if v & 0x10 != 0 {
                    q.tb_val = q.tb_latch;
                }
                q.tb_run = v & 1 != 0;
                q.tb_ta = v & 0x60 == 0x40;
                q.tb_one = v & 8 != 0;
            }
            _ => {}
        }
    }

    /// Porta CIA1 e raster al ciclo corrente (righe passate: l'interrupt del raster se una è
    /// quella del confronto).
    pub fn irq_update(&mut self) {
        let now = self.cycles;
        self.cia1_advance(now);
        if let Some(fs) = self.frame_start {
            let cpl = crate::line_cycles();
            if self.irq.anchor != Some(fs) {
                // aggancio nuovo: dalla prima riga non ancora guardata (la riga 250 se è
                // cominciata dopo l'ultima occhiata)
                self.irq.anchor = Some(fs);
                let seen = self.irq.seen;
                self.irq.next_k = if seen > fs { (seen - fs - 1) / cpl + 1 } else { 0 };
            }
            let cmp = u64::from(self.mem[0xD012]) | u64::from(self.mem[0xD011] & 0x80) << 1;
            while now > fs + self.irq.next_k * cpl {
                if (250 + self.irq.next_k) % crate::raster_lines() == cmp {
                    self.irq.d019 |= 1;
                }
                self.irq.next_k += 1;
            }
            self.irq.seen = now;
        }
    }

    /// Stato del timer delle voci (CIA2), per le diagnosi.
    pub fn cia2_debug(&self) -> String {
        let t = &self.cia2;
        format!("latch {} left {} running {} one_shot {} mask {} flag {} line {} pending {}", t.latch, t.left, t.running, t.one_shot, t.mask, t.flag.get(), t.line.get(), self.nmi_pending)
    }

    /// Il flag I (interrupt spenti), come dopo sei/cli.
    pub fn set_i(&mut self, on: bool) {
        self.flag(I, on);
    }

    /// Flag degli interrupt del VIC-II a 0 (il banco rimette lo stato di una riga 250).
    /// Stato degli interrupt per la diagnosi, senza effetti (lo stato interno di $DC0D, non la
    /// lettura): PC, $01, $D01A, $D019, riga e confronto, flag e maschera del CIA1, $DC0E, $DC0F,
    /// timer A e B, il vettore $FFFE della RAM, il flag I; poi gli ultimi 16 interrupt.
    pub fn irq_dump(&self) -> String {
        let q = &self.irq;
        let mut out = format!(
            "PC ${:04X}, flag I {}, $01 ${:02X}, $D01A ${:02X}, $D019 interno ${:02X} (letto ${:02X}), riga {} (confronto {} con il bit 8 di $D011 {}), $DC0D interno: flag ${:02X} maschera ${:02X}; $DC0E ${:02X} (timer A {} {}, latch {}), $DC0F ${:02X} (timer B {} {}, latch {}, conta il timer A {}), $FFFE (RAM) ${:04X}, $0314 ${:04X}, interrupt abilitati e alzati {}, interrupt serviti {}",
            self.pc,
            u8::from(self.p & I != 0),
            self.mem[1],
            self.mem[0xD01A],
            q.d019,
            self.irq_read(0xD019),
            self.raster_line(),
            self.mem[0xD012],
            self.mem[0xD011] >> 7,
            q.icr.get(),
            q.icr_mask,
            self.mem[0xDC0E],
            if q.ta_run { "in corsa" } else { "fermo" },
            self.ta_at(self.cycles).0,
            q.ta_latch,
            self.mem[0xDC0F],
            if q.tb_run { "in corsa" } else { "fermo" },
            self.tb_at(self.cycles),
            q.tb_latch,
            q.tb_ta,
            u16::from_le_bytes([self.mem[0xFFFE], self.mem[0xFFFF]]),
            u16::from_le_bytes([self.mem[0x0314], self.mem[0x0315]]),
            self.irq_line(),
            q.served
        );
        out.push_str("; ultimi interrupt (ciclo da ora, ingresso, riga, PC interrotto):");
        for &(c, at, line, pc) in &self.irq_ring {
            out.push_str(&format!(" [-{} ${at:04X} r{line} ${pc:04X}]", self.cycles.saturating_sub(c)));
        }
        out
    }

    pub fn irq_clear_vic(&mut self) {
        self.irq.d019 = 0;
    }

    /// Stato del timer B del CIA1 per i controlli: in corsa, maschera dell'interrupt, latch del
    /// timer A e se il timer A è in corsa.
    pub fn cia1_state(&self) -> (bool, u8, u16, bool) {
        (self.irq.tb_run, self.irq.icr_mask, self.irq.ta_latch, self.irq.ta_run)
    }

    /// La linea dell'IRQ è bassa (raster abilitato o timer del CIA1 abilitato).
    pub fn irq_line(&self) -> bool {
        self.irq.d019 & self.mem[0xD01A] & 0x0F != 0 || self.irq.icr.get() & self.irq.icr_mask & 0x1F != 0
    }

    /// Prossimo ciclo in cui può cambiare qualcosa per gli interrupt (inizio di riga, underflow).
    fn irq_next_event(&self) -> u64 {
        let mut t = u64::MAX;
        if let Some(fs) = self.frame_start
            && self.irq.anchor == Some(fs)
        {
            t = fs + 1 + self.irq.next_k * crate::line_cycles();
        }
        if self.irq.ta_run {
            t = t.min(self.irq.ta_next);
        }
        t
    }

    /// Con `irq.on`: se la linea dell'IRQ è bassa e il flag I è a 0, l'interrupt (7 cicli, tre
    /// scritture nello stack); con il KERNAL acceso ($01 bit 1) il suo ingresso (A, X, Y sullo
    /// stack, 29 cicli) e il salto da $0314, se no il vettore $FFFE della RAM. Vero se servito.
    pub fn irq_service(&mut self) -> bool {
        if !self.irq.on {
            return false;
        }
        self.irq_update();
        if self.p & I != 0 || !self.irq_line() {
            return false;
        }
        let before = self.cycles;
        let stolen0 = self.vic.stolen;
        let (pc_int, line_int) = (self.pc, self.raster_line() as u16);
        // (il banco: dov'era il programma quando arriva l'interrupt del raster)
        if self.irq.d019 & 1 != 0 && self.svc_log.len() < 64 {
            self.svc_log.push((before, self.pc));
        }
        self.push((self.pc >> 8) as u8);
        self.push(self.pc as u8);
        self.push((self.p | U) & !B);
        let i_was_clear = self.p & I == 0 && self.i_open.is_none();
        self.p |= I;
        self.cycles += 7;
        self.bus_replay(before, 0b001_1100);
        self.irq.served += 1;
        if self.mem[1] & 2 != 0 {
            let at = self.cycles;
            self.push(self.a);
            self.push(self.x);
            self.push(self.y);
            self.cycles += 29;
            if self.frame_start.is_some() {
                self.cycles = at;
                for _ in 0..29 {
                    self.bus(false);
                }
            }
            self.irq.kernal += 1;
            if let Some(h) = self.kernal_from.as_mut() {
                *h.entry((pc_int, self.mem[1])).or_insert(0) += 1;
            }
            self.pc = self.read16(0x0314);
        } else {
            self.pc = self.read16(0xFFFE);
        }
        self.cia2_tick(self.cycles - before);
        if self.irq_ring.len() == 16 {
            self.irq_ring.pop_front();
        }
        self.irq_ring.push_back((before, self.pc, line_int, pc_int));
        // (tratto a interrupt spenti: dall'interrupt, con il PC del gestore)
        if i_was_clear {
            self.i_open = Some((before, self.pc, self.i_watch.map_or(0, |a| self.mem[a as usize])));
        }
        if self.hprof.is_some() {
            self.hprof_irq(before, stolen0);
        }
        if let Some(c) = self.catp.as_mut() {
            c.open.push((self.sp, CAT_BAND));
            if before >= c.from {
                let s = self.vic.stolen - stolen0;
                c.cpu[CAT_BAND as usize] += self.cycles - before - s;
                c.vic[CAT_BAND as usize] += s;
                c.add_pc(CAT_BAND as usize, 0xFFFE, self.cycles - before - s, s);
            }
        }
        true
    }

    /// Profilo per categorie: l'istruzione a `pc` appena eseguita (stack `sp0` prima, da `before`,
    /// `stolen0`).
    fn cat_step(&mut self, pc: u16, sp0: u8, before: u64, stolen0: u64) {
        let (d, s, sp) = (self.cycles - before, self.vic.stolen - stolen0, self.sp);
        let Some(c) = self.catp.as_mut() else { return };
        let (k, ok) = c.entry[pc as usize];
        if pc == c.watch && c.watch != 0 && c.watch_at.is_none() {
            c.watch_at = Some(before);
        }
        let top = c.open.last().map_or(CAT_NONE, |t| t.1);
        if k != 0 && top != k && ok >> top & 1 != 0 {
            c.open.push((sp0, k));
        }
        if before >= c.from {
            let cat = c.open.last().map_or(CAT_NONE, |t| t.1) as usize;
            c.cpu[cat] += d - s;
            c.vic[cat] += s;
            c.add_pc(cat, pc, d - s, s);
        }
        while c.open.last().is_some_and(|t| sp > t.0) {
            c.open.pop();
        }
    }

    /// Profilo dei gestori: un interrupt servito (da `before`, con `stolen0` cicli rubati prima).
    fn hprof_irq(&mut self, before: u64, stolen0: u64) {
        let (pc, d, s) = (self.pc, self.cycles - before, self.vic.stolen - stolen0);
        let Some(h) = self.hprof.as_mut() else { return };
        if h.open {
            h.depth += 1;
            h.cpu[HP_NEST as usize] += (d - s) as u32;
            h.vic[HP_NEST as usize] += s as u32;
        } else if (h.slots.0..h.slots.1).contains(&pc) {
            h.open = true;
            h.depth = 1;
            h.t0 = before;
            h.band = 0xFF;
            h.cpu = [0; HP_PARTS];
            h.vic = [0; HP_PARTS];
            h.cpu[HP_IN as usize] = (d - s) as u32;
            h.vic[HP_IN as usize] = s as u32;
        }
    }

    /// Profilo dei gestori: l'istruzione a `pc` appena eseguita (da `before`, `stolen0`).
    fn hprof_step(&mut self, pc: u16, op: u8, before: u64, stolen0: u64) {
        let (d, s, x) = (self.cycles - before, self.vic.stolen - stolen0, self.x);
        let lv = self.hprof.as_ref().map_or(0, |h| self.mem[(h.lv_at as usize + usize::from(h.band & 7)) & 0xFFFF]);
        let Some(h) = self.hprof.as_mut() else { return };
        if !h.open {
            return;
        }
        if h.depth == 1 && pc == h.raster {
            h.open = false;
            return;
        }
        if h.depth == 1 && pc == h.com {
            h.band = x.wrapping_sub(1);
        }
        let part = if h.depth > 1 {
            HP_NEST
        } else {
            match h.map[pc as usize] {
                0 => HP_OTHER,
                k => k - 1,
            }
        } as usize;
        h.cpu[part] += (d - s) as u32;
        h.vic[part] += s as u32;
        if op == 0x40 {
            h.depth -= 1;
            if h.depth == 0 {
                h.open = false;
                if h.rows.len() < 1 << 20 {
                    h.rows.push((h.t0, h.band, lv, h.cpu, h.vic));
                }
            }
        }
    }

    /// Cicli spesi fuori dalle istruzioni (con il VIC che ruba i suoi, come `bus`).
    fn spend(&mut self, n: u64) {
        if self.frame_start.is_some() {
            for _ in 0..n {
                self.bus(false);
            }
        } else {
            self.cycles += n;
        }
    }

    /// L'attesa di un interrupt del raster senza gli interrupt veri (`IrqWait`).
    fn irq_wait_hook(&mut self, pc: u16) {
        let Some(w) = self.irq_wait.clone() else { return };
        let [lo, hi] = w.stage.to_le_bytes();
        if [self.read(pc), self.read(pc.wrapping_add(1)), self.read(pc.wrapping_add(2))] != [0xEC, lo, hi] {
            return;
        }
        if self.frame_start.is_some() {
            let line = u64::from(if self.x == self.mem[w.ft_stage as usize] { self.mem[w.ft_line as usize] } else { self.mem[w.ar_line as usize] });
            // ordine delle righe nel frame del banco, che comincia alla 250
            let lines = crate::raster_lines();
            let order = |r: u64| (r + lines - 250) % lines;
            if order(line) >= order(self.raster_line()) {
                let cpl = crate::line_cycles();
                let mut n = 0;
                // fino all'inizio della riga dopo quella del cambio
                while order(self.raster_line()) <= order(line) && n < lines {
                    let pos = self.cycles.saturating_sub(self.frame_start.unwrap_or(0) + 1);
                    self.spend(cpl - pos % cpl);
                    n += 1;
                }
            }
        }
        let st = w.stage as usize;
        if let Some(w) = self.irq_wait.as_mut() {
            w.saved.get_or_insert(self.mem[st]);
        }
        self.mem[st] = w.frame;
    }

    /// La regola provata (`rule`) al PC `pc`, prima dell'istruzione.
    fn rule_hook(&mut self, pc: u16) {
        let Some(r) = self.rule.as_ref() else { return };
        let ok = r.ok;
        if let Some(&(v, extra)) = r.marks.get(&pc) {
            self.mem[ok as usize] = v;
            if extra {
                self.spend(6);
            }
        }
        let Some(r) = self.rule.as_ref() else { return };
        if let Some(s) = r.skip.clone()
            && pc == s.kill
        {
            // bg_kill dalla maschera (A = la zona, non 0; niente bg_hold): come bg_mskip
            let a = self.a;
            if a != 0 && self.mem[s.hold as usize] & 0x80 == 0 && a & self.mem[ok as usize] == 0 {
                let x = u16::from(self.x);
                let sl = self.read16(s.com + 18).wrapping_add(x);
                let tn = self.read16(s.com + 24).wrapping_add(x);
                let v = self.mem[sl as usize];
                self.write(0xDC06, v);
                let v = self.mem[tn as usize];
                self.write(0xFFFE, v);
                self.pc = s.epx;
                self.spend(19);
                if self.probe_idx.is_some() {
                    self.probe_log.push((s.probe, self.cycles, self.a, self.x));
                }
                return;
            }
        }
        let Some(r) = self.rule.as_ref() else { return };
        if let Some(l) = r.lever.clone()
            && pc == l.at
        {
            let v = |a: u16| self.mem[a as usize];
            let on = [
                v(l.vars[0]) != 0,
                v(l.vars[1]) != 0 && v(l.vars[2]) != 0,
                v(l.vars[3]) != 0,
                v(l.vars[4]) == 0 || v(l.vars[4] + 4) == 0,
            ];
            let hold = (0..4).any(|k| on[k] && !l.off[k]);
            // X = $FF qui; senza sospensione il inx prima di bg_hold_x
            self.pc = if hold { l.hold_x } else { l.hold_x - 1 };
            self.spend(24);
        }
    }

    /// Le sonde (`probe_idx`) all'indirizzo `pc`.
    fn probe(&mut self, pc: u16) {
        if let Some(idx) = &self.probe_idx {
            let k = idx[pc as usize];
            if k > 0 {
                self.probe_log.push((k - 1, self.cycles, self.a, self.x));
            }
        }
    }

    /// Con `irq.on`, fuori dal programma fino al ciclo `until` (il ciclo principale che aspetta),
    /// servendo NMI e IRQ; con `flag`, si ferma appena quel byte non è più 0 (l'interrupt del
    /// frame). Vero se fermato da `flag`.
    pub fn idle_irq(&mut self, until: u64, flag: Option<u16>) -> Result<bool, String> {
        const IDLE: u16 = 0xFFF0;
        loop {
            if flag.is_some_and(|f| self.mem[f as usize] != 0) {
                return Ok(true);
            }
            if self.cycles >= until {
                return Ok(false);
            }
            self.irq_update();
            if self.nmi_pending || (self.p & I == 0 && self.irq_line()) {
                let pc = self.pc;
                self.pc = IDLE;
                let start = self.cycles;
                loop {
                    self.irq_service();
                    if self.pc == IDLE {
                        // (un NMI: lo serve step)
                        if !self.nmi_pending {
                            break;
                        }
                    }
                    let pc = self.pc;
                    if self.rule.is_some() {
                        self.rule_hook(pc);
                    }
                    if self.pc == pc {
                        self.probe(pc);
                    }
                    let (pc, before, op, stolen0, sp0) = (self.pc, self.cycles, self.mem[self.pc as usize], self.vic.stolen, self.sp);
                    self.step()?;
                    if self.hprof.is_some() {
                        self.hprof_step(pc, op, before, stolen0);
                    }
                    if self.catp.is_some() {
                        self.cat_step(pc, sp0, before, stolen0);
                    }
                    if self.pc == IDLE {
                        break;
                    }
                    if self.cycles - start > 30_000 {
                        return Err(format!("interrupt oltre 30000 cicli a ${:04X}", self.pc));
                    }
                }
                self.pc = pc;
                continue;
            }
            let mut wait = until - self.cycles;
            if self.cia2.running {
                wait = wait.min(self.cia2.left);
            }
            let ev = self.irq_next_event();
            if ev > self.cycles {
                wait = wait.min(ev - self.cycles);
            }
            let wait = wait.max(1);
            self.cycles += wait;
            self.cia2_tick(wait);
        }
    }

    /// Fuori dal programma fino al ciclo `until` (il ciclo principale che aspetta il frame): solo
    /// gli NMI che arrivano intanto (con `irq.on` anche gli IRQ, `idle_irq`).
    pub fn idle(&mut self, until: u64) -> Result<(), String> {
        if self.irq.on {
            return self.idle_irq(until, None).map(|_| ());
        }
        const IDLE: u16 = 0xFFF0;
        while self.cycles < until {
            if self.nmi_pending {
                let pc = self.pc;
                self.pc = IDLE;
                let start = self.cycles;
                loop {
                    self.step()?;
                    if self.pc == IDLE {
                        break;
                    }
                    if self.cycles - start > 10_000 {
                        return Err(format!("NMI oltre 10000 cicli a ${:04X}", self.pc));
                    }
                }
                self.pc = pc;
                continue;
            }
            let wait = until - self.cycles;
            let wait = if self.cia2.running { wait.min(self.cia2.left) } else { wait };
            self.cycles += wait;
            self.cia2_tick(wait);
        }
        Ok(())
    }

    /// Esegue un'istruzione, prima l'NMI se la linea è scesa (con l'I/O acceso: il gestore
    /// scrive nel SID; né la RAM né la ROM dei caratteri al suo posto).
    pub fn step(&mut self) -> Result<(), String> {
        if self.ef_on {
            let pc = self.pc;
            let cart = self.ef.as_ref().is_some_and(|ef| ef.maps(pc, self.mem[1]));
            if cart && !self.in_cart {
                self.cart_entry = Some((self.last_pc, pc, self.mem[1]));
            }
            self.in_cart = cart;
        } else {
            self.in_cart = false;
        }
        self.last_pc = self.pc;
        self.in_cpu = true;
        let r = self.step_inner();
        self.in_cpu = false;
        if let Some((addr, code)) = self.rom_fault.take() {
            let text = self.rom_fault_text(addr, code);
            let pc = self.cur_pc;
            match self.rom_log.as_mut() {
                Some(seen) => {
                    if !seen.contains(&pc) {
                        seen.push(pc);
                        eprintln!("{text}");
                    }
                }
                None => return Err(text),
            }
        }
        r
    }

    fn step_inner(&mut self) -> Result<(), String> {
        let before = self.cycles;
        let r = self.step_inner2();
        // tratti a interrupt spenti: apertura (sei, plp, NMI, gestore entrato) e chiusura (cli,
        // plp, rti), al ciclo dell'istruzione
        match (self.p & I != 0, self.i_open) {
            (true, None) => self.i_open = Some((before, self.cur_pc, self.i_watch.map_or(0, |a| self.mem[a as usize]))),
            (false, Some((s, pc0, w))) => {
                self.i_open = None;
                if let Some(v) = self.i_spans.as_mut()
                    && self.cycles - s >= self.i_min
                {
                    v.push((s, self.cycles, pc0, self.cur_pc, w));
                }
            }
            _ => {}
        }
        r
    }

    fn step_inner2(&mut self) -> Result<(), String> {
        let before = self.cycles;
        if self.nmi_pending {
            self.nmi_pending = false;
            if self.mem[1] & 3 == 0 || self.mem[1] & 4 == 0 {
                return Err(format!("NMI con l'I/O spento ($01 = ${:02X}) a ${:04X}", self.mem[1], self.pc));
            }
            self.push((self.pc >> 8) as u8);
            self.push(self.pc as u8);
            self.push((self.p | U) & !B);
            self.p |= I;
            self.pc = self.read16(0xFFFA);
            self.cycles += 7;
            self.nmis += 1;
            self.bus_replay(before, 0b001_1100); // tre scritture nello stack
        }
        let at = self.cycles;
        self.cur_pc = self.pc;
        // lettura della riga del raster ($D011, $D012 assoluti): i cicli rubati prima, così la
        // lettura cade nel suo ciclo vero (una soglia può stare a cavallo di due righe)
        let pc = self.pc as usize;
        if self.frame_start.is_some()
            && pc < 0xFFFE
            && self.mem[pc + 2] == 0xD0
            && matches!(self.mem[pc + 1], 0x11 | 0x12)
            && let Some((_, Mode::Abs, n, _)) = TABLE[self.mem[pc] as usize]
        {
            for _ in 0..n {
                self.bus(false);
            }
            let end = self.cycles;
            self.cycles = end - n as u64;
            self.exec()?;
            self.cycles = end;
        } else {
            let writes = self.exec()?;
            self.bus_replay(at, writes);
        }
        self.cia2_tick(self.cycles - before);
        Ok(())
    }

    /// Esegue un'istruzione; restituisce i suoi cicli di scrittura (bit k = ciclo k, da 0).
    fn exec(&mut self) -> Result<u8, String> {
        let at = self.pc;
        let begin = self.cycles;
        let opcode = self.fetch();
        let Some((op, mode, cycles, page_penalty)) = TABLE[opcode as usize] else {
            return Err(format!("opcode non documentato ${opcode:02X} a ${at:04X}"));
        };
        self.cycles += cycles as u64;
        // indirizzo effettivo (None: implicito, accumulatore, immediato)
        let mut crossed = false;
        let addr: Option<u16> = match mode {
            Mode::Imp | Mode::Acc => None,
            Mode::Imm | Mode::Rel => {
                let a = self.pc;
                self.pc = self.pc.wrapping_add(1);
                Some(a)
            }
            Mode::Zp => Some(self.fetch() as u16),
            Mode::Zpx => Some(self.fetch().wrapping_add(self.x) as u16),
            Mode::Zpy => Some(self.fetch().wrapping_add(self.y) as u16),
            Mode::Abs => Some(self.fetch16()),
            Mode::Abx | Mode::Aby => {
                let base = self.fetch16();
                let a = base.wrapping_add(if mode == Mode::Abx { self.x } else { self.y } as u16);
                crossed = (a ^ base) & 0xFF00 != 0;
                Some(a)
            }
            Mode::Ind => {
                // il bug del 6502: il byte alto non attraversa la pagina
                let ptr = self.fetch16();
                let hi = (ptr & 0xFF00) | (ptr.wrapping_add(1) & 0x00FF);
                Some(u16::from_le_bytes([self.read(ptr), self.read(hi)]))
            }
            Mode::Izx => {
                let zp = self.fetch().wrapping_add(self.x);
                Some(u16::from_le_bytes([
                    self.read(zp as u16),
                    self.read(zp.wrapping_add(1) as u16),
                ]))
            }
            Mode::Izy => {
                let zp = self.fetch();
                let base = u16::from_le_bytes([self.read(zp as u16), self.read(zp.wrapping_add(1) as u16)]);
                let a = base.wrapping_add(self.y as u16);
                crossed = (a ^ base) & 0xFF00 != 0;
                Some(a)
            }
        };
        if page_penalty && crossed {
            self.cycles += 1;
        }
        let operand = |cpu: &Self| cpu.read(addr.unwrap());

        match op {
            Op::Lda => {
                self.a = operand(self);
                self.set_nz(self.a);
            }
            Op::Ldx => {
                self.x = operand(self);
                self.set_nz(self.x);
            }
            Op::Ldy => {
                self.y = operand(self);
                self.set_nz(self.y);
            }
            Op::Sta => self.write(addr.unwrap(), self.a),
            Op::Stx => self.write(addr.unwrap(), self.x),
            Op::Sty => self.write(addr.unwrap(), self.y),
            Op::Ora => {
                self.a |= operand(self);
                self.set_nz(self.a);
            }
            Op::And => {
                self.a &= operand(self);
                self.set_nz(self.a);
            }
            Op::Eor => {
                self.a ^= operand(self);
                self.set_nz(self.a);
            }
            Op::Adc => {
                let m = operand(self);
                self.adc(m);
            }
            Op::Sbc => {
                let m = operand(self);
                self.sbc(m);
            }
            Op::Cmp => {
                let m = operand(self);
                self.compare(self.a, m);
            }
            Op::Cpx => {
                let m = operand(self);
                self.compare(self.x, m);
            }
            Op::Cpy => {
                let m = operand(self);
                self.compare(self.y, m);
            }
            Op::Bit => {
                let m = operand(self);
                self.p = (self.p & !(N | V | Z)) | (m & (N | V)) | if self.a & m == 0 { Z } else { 0 };
            }
            Op::Asl | Op::Lsr | Op::Rol | Op::Ror | Op::Inc | Op::Dec => {
                let v = match addr {
                    None => self.a,
                    Some(a) => self.read(a),
                };
                let carry = self.p & C;
                let r = match op {
                    Op::Asl => {
                        self.flag(C, v & 0x80 != 0);
                        v << 1
                    }
                    Op::Lsr => {
                        self.flag(C, v & 1 != 0);
                        v >> 1
                    }
                    Op::Rol => {
                        self.flag(C, v & 0x80 != 0);
                        v << 1 | carry
                    }
                    Op::Ror => {
                        self.flag(C, v & 1 != 0);
                        v >> 1 | carry << 7
                    }
                    Op::Inc => v.wrapping_add(1),
                    _ => v.wrapping_sub(1),
                };
                self.set_nz(r);
                match addr {
                    None => self.a = r,
                    // (il 6502 scrive due volte: prima il valore letto, poi il nuovo. Conta
                    // nell'I/O: `asl $d019` riconosce l'interrupt del raster con la prima
                    // scrittura. Altrove non si vede, e una scrittura in più finirebbe nei registri
                    // delle scritture del banco: solo da $D000 a $DFFF)
                    Some(a) if (0xD000..0xE000).contains(&a) => {
                        self.write(a, v);
                        self.write(a, r);
                    }
                    Some(a) => self.write(a, r),
                }
            }
            Op::Inx => {
                self.x = self.x.wrapping_add(1);
                self.set_nz(self.x);
            }
            Op::Iny => {
                self.y = self.y.wrapping_add(1);
                self.set_nz(self.y);
            }
            Op::Dex => {
                self.x = self.x.wrapping_sub(1);
                self.set_nz(self.x);
            }
            Op::Dey => {
                self.y = self.y.wrapping_sub(1);
                self.set_nz(self.y);
            }
            Op::Tax => {
                self.x = self.a;
                self.set_nz(self.x);
            }
            Op::Tay => {
                self.y = self.a;
                self.set_nz(self.y);
            }
            Op::Txa => {
                self.a = self.x;
                self.set_nz(self.a);
            }
            Op::Tya => {
                self.a = self.y;
                self.set_nz(self.a);
            }
            Op::Tsx => {
                self.x = self.sp;
                self.set_nz(self.x);
            }
            Op::Txs => self.sp = self.x,
            Op::Pha => self.push(self.a),
            Op::Php => self.push(self.p | B | U),
            Op::Pla => {
                self.a = self.pull();
                self.set_nz(self.a);
            }
            Op::Plp => self.p = (self.pull() | U) & !B,
            Op::Clc => self.p &= !C,
            Op::Sec => self.p |= C,
            Op::Cli => self.p &= !I,
            Op::Sei => self.p |= I,
            Op::Cld => self.p &= !D,
            Op::Sed => self.p |= D,
            Op::Clv => self.p &= !V,
            Op::Nop => {}
            Op::Jmp => self.pc = addr.unwrap(),
            Op::Jsr => {
                let ret = self.pc.wrapping_sub(1);
                self.push((ret >> 8) as u8);
                self.push(ret as u8);
                self.pc = addr.unwrap();
            }
            Op::Rts => {
                let lo = self.pull();
                let hi = self.pull();
                self.pc = u16::from_le_bytes([lo, hi]).wrapping_add(1);
            }
            Op::Rti => {
                self.p = (self.pull() | U) & !B;
                let lo = self.pull();
                let hi = self.pull();
                self.pc = u16::from_le_bytes([lo, hi]);
            }
            Op::Brk => {
                let ret = self.pc.wrapping_add(1);
                self.push((ret >> 8) as u8);
                self.push(ret as u8);
                self.push(self.p | B | U);
                self.p |= I;
                self.pc = self.read16(0xFFFE);
            }
            Op::Bpl | Op::Bmi | Op::Bvc | Op::Bvs | Op::Bcc | Op::Bcs | Op::Bne | Op::Beq => {
                let taken = match op {
                    Op::Bpl => self.p & N == 0,
                    Op::Bmi => self.p & N != 0,
                    Op::Bvc => self.p & V == 0,
                    Op::Bvs => self.p & V != 0,
                    Op::Bcc => self.p & C == 0,
                    Op::Bcs => self.p & C != 0,
                    Op::Bne => self.p & Z == 0,
                    _ => self.p & Z != 0,
                };
                if taken {
                    let offset = operand(self) as i8;
                    let target = self.pc.wrapping_add(offset as u16);
                    self.cycles += if (target ^ self.pc) & 0xFF00 != 0 { 2 } else { 1 };
                    self.pc = target;
                }
            }
        }
        // cicli di scrittura: l'ultimo di STA/STX/STY, gli ultimi due delle istruzioni che leggono
        // e riscrivono la memoria, i push
        let n = (self.cycles - begin) as u8;
        Ok(match op {
            Op::Sta | Op::Stx | Op::Sty => 1 << (n - 1),
            Op::Asl | Op::Lsr | Op::Rol | Op::Ror | Op::Inc | Op::Dec if mode != Mode::Acc => 0b11 << (n - 2),
            Op::Pha | Op::Php => 0b100,
            Op::Jsr => 0b1_1000,
            Op::Brk => 0b1_1100,
            _ => 0,
        })
    }

    fn compare(&mut self, r: u8, m: u8) {
        self.flag(C, r >= m);
        self.set_nz(r.wrapping_sub(m));
    }

    fn adc(&mut self, m: u8) {
        let carry = (self.p & C) as u16;
        let bin = self.a as u16 + m as u16 + carry;
        // V e (sul 6502 NMOS) N e Z vengono dal risultato binario anche in decimale
        let v = (!(self.a ^ m) & (self.a ^ bin as u8) & 0x80) != 0;
        if self.p & D == 0 {
            self.flag(C, bin > 0xFF);
            self.flag(V, v);
            self.a = bin as u8;
            self.set_nz(self.a);
            return;
        }
        let mut lo = (self.a & 0x0F) as u16 + (m & 0x0F) as u16 + carry;
        if lo > 9 {
            lo += 6;
        }
        let mut r = (self.a & 0xF0) as u16 + (m & 0xF0) as u16 + if lo > 0x0F { 0x10 } else { 0 } + (lo & 0x0F);
        // N e V dal risultato prima della correzione delle decine
        self.flag(N, r & 0x80 != 0);
        self.flag(V, (!(self.a ^ m) & (self.a ^ r as u8) & 0x80) != 0);
        self.flag(Z, bin as u8 == 0);
        if r > 0x9F {
            r += 0x60;
        }
        self.flag(C, r > 0xFF);
        self.a = r as u8;
    }

    fn sbc(&mut self, m: u8) {
        let borrow = 1 - (self.p & C) as i16;
        let bin = self.a as i16 - m as i16 - borrow;
        let r8 = bin as u8;
        self.flag(V, ((self.a ^ m) & (self.a ^ r8) & 0x80) != 0);
        self.flag(C, bin >= 0);
        self.set_nz(r8);
        if self.p & D == 0 {
            self.a = r8;
            return;
        }
        // sul 6502 NMOS i flag in decimale sono quelli della sottrazione binaria
        let mut lo = (self.a & 0x0F) as i16 - (m & 0x0F) as i16 - borrow;
        let mut hi = (self.a >> 4) as i16 - (m >> 4) as i16;
        if lo < 0 {
            lo -= 6;
            hi -= 1;
        }
        if hi < 0 {
            hi -= 6;
        }
        self.a = ((hi as u8) << 4) | (lo as u8 & 0x0F);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(code: &[u8]) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.load(0x1000, code);
        cpu.call(0x1000, 10_000).unwrap();
        cpu
    }

    #[test]
    fn loads_adds_and_counts_cycles() {
        // LDA #$10; CLC; ADC #$20; STA $02; RTS
        let mut cpu = Cpu::new();
        cpu.load(0x1000, &[0xA9, 0x10, 0x18, 0x69, 0x20, 0x85, 0x02, 0x60]);
        let cycles = cpu.call(0x1000, 1000).unwrap();
        assert_eq!(cpu.read(0x02), 0x30);
        assert_eq!(cycles, 6 + 2 + 2 + 2 + 3 + 6);
    }

    #[test]
    fn page_crossing_costs_a_cycle() {
        // LDX #$01; LDA $10FF,X; RTS
        let mut cpu = Cpu::new();
        cpu.load(0x2000, &[0xA2, 0x01, 0xBD, 0xFF, 0x10, 0x60]);
        let cycles = cpu.call(0x2000, 1000).unwrap();
        assert_eq!(cycles, 6 + 2 + 5 + 6);
    }

    #[test]
    fn decimal_addition() {
        // SED; CLC; LDA #$19; ADC #$28; STA $02; CLD; RTS
        let cpu = run(&[0xF8, 0x18, 0xA9, 0x19, 0x69, 0x28, 0x85, 0x02, 0xD8, 0x60]);
        assert_eq!(cpu.read(0x02), 0x47);
    }

    /// Dopo il reset i timer del CIA1 valgono $FFFF (letti dal modello degli interrupt), finché
    /// il programma non li scrive; il timer A del CIA2 ha il latch a $FFFF.
    #[test]
    fn cia_timers_read_ffff_after_reset() {
        let mut cpu = Cpu::new();
        cpu.mem[1] = 0x35; // (I/O visibile)
        assert_eq!(cpu.cia2.latch, 0xFFFF);
        cpu.irq.on = true;
        for a in [0xDC04, 0xDC05, 0xDC06, 0xDC07] {
            assert_eq!(cpu.read(a), 0xFF, "${a:04X} acceso");
        }
        // scritto il latch del timer B (fermo), il contatore lo prende
        cpu.write(0xDC06, 0x34);
        cpu.write(0xDC07, 0x12);
        assert_eq!((cpu.read(0xDC06), cpu.read(0xDC07)), (0x34, 0x12));
    }

    /// `asl $d019` con l'interrupt del raster in attesa ($81 nel registro): la prima scrittura
    /// (il valore letto) lo riconosce, come sul 6502 vero; la sola seconda ($02) non lo farebbe.
    #[test]
    fn asl_d019_acknowledges_the_raster_interrupt() {
        let mut cpu = Cpu::new();
        cpu.mem[1] = 0x35; // (I/O visibile)
        cpu.irq.on = true;
        cpu.p |= I; // (l'interrupt resta in attesa: qui si guarda solo il registro)
        cpu.mem[0xD01A] = 1;
        cpu.irq.d019 = 1;
        assert_eq!(cpu.read(0xD019), 0xF1);
        assert!(cpu.irq_line());
        // ASL $D019; RTS
        cpu.load(0x1000, &[0x0E, 0x19, 0xD0, 0x60]);
        cpu.call(0x1000, 1000).unwrap();
        assert_eq!(cpu.irq.d019 & 1, 0);
        assert!(!cpu.irq_line());
    }

    /// Test funzionale di Klaus Dormann (6502_functional_test.bin, caricato a $0000, partenza a
    /// $0400): se riesce si ferma in un ciclo infinito a $3469. Va scaricato a parte in
    /// `target/6502_functional_test.bin` (licenza GPL, non è nel repository).
    #[test]
    #[ignore]
    fn klaus_dormann_functional_test() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../target/6502_functional_test.bin");
        let bin = std::fs::read(path).expect("manca target/6502_functional_test.bin");
        let mut cpu = Cpu::new();
        cpu.load(0, &bin);
        cpu.pc = 0x0400;
        let mut last = 0xFFFF;
        loop {
            cpu.step().unwrap();
            if cpu.pc == last {
                break;
            }
            last = cpu.pc;
        }
        assert_eq!(cpu.pc, 0x3469, "fermo a ${:04X}", cpu.pc);
    }
}
