"""PADD 77: la colonna sonora del tema "Neon Noir" sul SID (Neo Arcadia 2077, notte e pioggia, la
Grid League). La legge tools/gen_sid_music.py con `--theme padd77` e ne fa
mister/rtl/gen/sid_music_77.hex e sid_music_77.vh, con lo stesso formato e gli stessi posti della
ROM di PADD: stesse canzoni con gli stessi nomi e nello stesso ordine (il gioco e il MiSTer le
cercano per nome o per numero), stessi effetti. Tutte le musiche sono originali.

Stile: darksynth e synthwave. Bassi a ottave pulsanti che entrano sul controtempo dopo la cassa,
accordi in arpeggio, melodie con il vibrato e il filtro che si apre e si chiude, batteria a rumore.
Il player non ha comandi per il vibrato né per la modulazione dell'impulso: il vibrato è la nota
spezzata in pezzi da pochi frame con la scivolata alternata in su e in giù, su uno strumento con il
rilascio a 0 (il gate resta aperto e l'inviluppo non riparte, `vib`); al posto della modulazione
dell'impulso ogni strumento ha la sua larghezza.

Gli stessi limiti di PADD: in partita (temi e OMEGA) solo le voci 1 e 2, la terza è degli effetti;
il filtro solo sulle voci 1 e 2 e ogni strumento nel filtro su una sola voce; INTRO senza filtro;
la ROM entro 8192 byte (13 bit di indirizzo di pong_sid.v). I limiti del C64 non contano: il tema
non va sul C64.
"""

from __future__ import annotations

import gen_sid_music as g
from gen_sid_music import LP, filt, freq_reg, parse_note

# ----------------------------------------------------------------------------- strumenti
_P = g.INSTRUMENTS
# Gli effetti (WALL, HIT, BOOST, SCORE, COIN, MOVE, SPECIAL, LASER, BOUNCE) sono quelli di PADD e
# usano gli strumenti 1, 3, 4, 5 e 6, che restano uguali; anche la batteria (8, 10, 11, 12).
INSTRUMENTS = [
    # 0 basso: impulso strettissimo, pizzicato scuro
    (0x40, 0x0A, 0x00, 0x180, 1),
    # 1 accordo in arpeggio (anche l'effetto MOVE)
    _P[1],
    # 2 melodia: impulso a 5/16, attacco breve, sostenuto
    (0x40, 0x18, 0xA8, 0x500, 2),
    _P[3], _P[4], _P[5], _P[6],
    # 7 melodia legata: dente di sega con il rilascio a 0, così le note di fila non ripartono
    # (legato) e il vibrato di `vib` non si sente a scatti
    (0x20, 0x3A, 0xB9, 0x000, 0),
    # 8 cassa
    _P[8],
    # 9 basso nel filtro: impulso a 5/16 nel passa-basso con molta risonanza, il ringhio darksynth
    # (con il dente di sega il passa-basso lo lascerebbe 4 dB sotto gli altri brani)
    (0x40, 0x04, 0xD8, 0x500, 1, *filt(13, LP)),
    # 10 charleston, 11 rullante, 12 coda della cassa
    _P[10], _P[11], _P[12],
    # 13 melodia nel filtro: impulso largo nel passa-basso, poca risonanza
    (0x40, 0x26, 0xA9, 0x600, 2, *filt(6, LP)),
    # 14 basso senza filtro: dente di sega sostenuto
    (0x20, 0x05, 0xC8, 0x000, 1),
    # 15 pizzicato nel filtro (il motivo del finale): impulso breve nel passa-basso
    (0x40, 0x05, 0x50, 0x500, 1, *filt(11, LP)),
]
assert all(INSTRUMENTS[i] == _P[i] for i in (1, 3, 4, 5, 6, 8, 10, 11, 12))

EFFECTS = g.EFFECTS
MOVE_EFFECTS = g.MOVE_EFFECTS
LATE_EFFECTS = g.LATE_EFFECTS


# ----------------------------------------------------------------------------- aiuti
def frames(track: str) -> int:
    return g.assemble(track, INSTRUMENTS)[1]


def bar(n: int, *parts: str) -> str:
    """Una battuta da `n` frame: controlla che le durate tornino."""
    s = " ".join(p for p in parts if p)
    assert frames(s) == n, (s, frames(s), n)
    return s


def vib(note: str, dur: int, half: int = 4) -> str:
    """Nota lunga con il vibrato, per lo strumento legato (7): un terzo ferma, poi pezzi da `half`
    frame con la scivolata alternata in su e in giù (circa 13 centesimi di semitono), poi la
    scivolata spenta."""
    straight = dur // 3
    d = max(1, min(127, round(freq_reg(parse_note(note)) * 0.0025)))
    out = [f"{note}/{straight}"]
    rest, k = dur - straight, 0
    while rest > 0:
        n = min(half, rest)
        out.append(f"s{'+' if k % 2 == 0 else '-'}{d} {note}/{n}")
        rest -= n
        k += 1
    out.append("s0")
    return " ".join(out)


def kick(note: str, dur: int, ins: int = 0) -> str:
    """Cassa che scivola nella nota del basso (lo strumento `ins`, che la chiude): due frame di
    cassa e il resto di nota."""
    return f"i8 G3/1 D3/1 i{ins} {note}/{dur - 2}"


def pump(lo: str, hi: str, e: int) -> str:
    """Battuta synthwave da 8 ottavi di `e` frame: cassa sull'1 e sul 3 (scivola nella nota bassa),
    rullante sul 2 e sul 4, il basso a ottave sul controtempo."""
    return bar(8 * e, kick(lo, e), f"{hi}/{e}", f"i11 D6/{e} i0", f"{hi}/{e}",
               kick(lo, e), f"{hi}/{e}", f"i11 D6/{e} i0", f"{lo}/{e}")


# ----------------------------------------------------------------------------- canzoni
# TITLE, "Neo Arcadia": il menu. Do minore a 107 BPM (battuta da 112 frame, tempi da 28): la città
# di notte vista dall'alto. Basso a ottave sul controtempo con cassa e rullante, accordi in
# arpeggio a ottavi ribattuti, melodia nel filtro che si apre nelle prime tre battute e si richiude
# nelle ultime due.
TITLE_CHORDS = [("C", 1, "C4"), ("G#", 2, "G#3"), ("D#", 2, "D#4"), ("A#", 2, "A#3"),
                ("C", 1, "C4"), ("G#", 2, "G#3"), ("F", 1, "F4"), ("G", 2, "G3")]
TITLE_ROOTS = [("C2", "C3"), ("G#1", "G#2"), ("D#2", "D#3"), ("A#1", "A#2"),
               ("C2", "C3"), ("G#1", "G#2"), ("F1", "F2"), ("G1", "G2")]
TITLE_LEAD = [
    bar(112, "G5/42 F5/14 D#5/28 D5/28"),
    bar(112, "C5/56 D#5/28 G#5/28"),
    bar(112, "G5/28 A#5/42 G#5/14 G5/28"),
    bar(112, "F5/84 D5/28"),
    bar(112, "G5/14 C6/14 D#6/28 D6/28 C6/28"),
    bar(112, "D#6/42 D6/14 C6/28 G#5/28"),
    bar(112, "F5/28 G#5/28 C6/28 D#6/28"),
    bar(112, "D6/56 B5/56"),
]
TITLE = {
    "bass": " ".join(pump(lo, hi, 14) for lo, hi in TITLE_ROOTS) + " loop",
    "lead": "i13 f90 w+96 " + " ".join(TITLE_LEAD[:3]) + " w0 " + " ".join(TITLE_LEAD[3:6])
    + " w-80 " + " ".join(TITLE_LEAD[6:]) + " loop",
    "arp": "i1 " + " ".join(f"a{m} " + " ".join([f"{n}/14"] * 8) for _, m, n in TITLE_CHORDS) + " loop",
}

# presentazione dell'avversario: un allarme in fa diesis minore, semitono e salto (senza filtro)
INTRO = {
    "bass": bar(72, "i14 F#1/8 F#2/8 F#1/56"),
    "lead": bar(72, "i2 F#5/8 G5/8 F#5/8 C#6/48"),
    "arp": bar(72, "i1 a1 F#4/72"),
}

# livello superato: salita in mi bemolle maggiore che si ferma sulla settima
CLEAR = {
    "bass": bar(96, "i0 D#2/24 A#1/24 D#2/48"),
    "lead": bar(96, "i2 A#4/8 D#5/8 G5/8 A#5/16 C6/8 D6/48"),
    "arp": bar(96, "i1 a2 D#4/48 G#4/24 A#4/24"),
}

# continue: un orologio che batte in do diesis, la melodia legata che sale di un semitono e torna
CONTINUE = {
    "bass": "i0 " + " ".join(["C#2/12", "C#3/12"] * 8) + " loop",
    "lead": "i7 " + bar(192, "G#4/48 A4/48 G#4/48", vib("G4", 48)) + " loop",
    "arp": "r/192 loop",
}

# game over: discesa in do minore che si spegne su una nota legata con il vibrato
GAME_OVER = {
    "bass": bar(180, "i14 C2/96 G#1/48 C1/36"),
    "lead": "i7 " + bar(180, "G5/18 D#5/18 D5/18 C5/18 A#4/18 G#4/18 G4/12", vib("C4", 60)),
    "arp": "r/180",
}

# campione: fa diesis minore che guarda verso il maggiore, 125 BPM, l'alba sulla città
CHAMPION_CHORDS = [("D", 2, "D4"), ("A", 2, "A3"), ("E", 2, "E4"), ("F#", 1, "F#4")]
CHAMPION = {
    "bass": "i0 " + g.bass_line([("D", 2), ("A", 1), ("E", 2), ("F#", 1)], 12) + " loop",
    "lead": "i2 " + " ".join([
        bar(96, "F#5/24 A5/24 D6/36 C#6/12"),
        bar(96, "E6/48 C#6/24 A5/24"),
        bar(96, "B5/24 G#5/12 B5/12 E6/24 D6/24"),
        bar(96, "C#6/48 F#5/24 A5/24"),
    ]) + " loop",
    "arp": "i1 " + " ".join(f"a{m} {n}/96" for _, m, n in CHAMPION_CHORDS) + " loop",
}

SONGS = [
    ("TITLE", TITLE),
    ("INTRO", INTRO),
    ("CLEAR", CLEAR),
    ("CONTINUE", CONTINUE),
    ("GAME_OVER", GAME_OVER),
    ("CHAMPION", CHAMPION),
]

# ----------------------------------------------------------------------------- temi di CHALLENGE
# Uno per pilota, nell'ordine di PaddleKind; solo basso (con la batteria) e melodia.

# ARCADE, il drone delle sale giochi: synthpop in mi minore a 125 BPM, il più luminoso
THEME_ARCADE = {
    "bass": " ".join(pump(lo, hi, 12) for lo, hi in [("E2", "E3"), ("C2", "C3"), ("G1", "G2"), ("D2", "D3")])
    + " loop",
    "lead": "i2 " + " ".join([
        bar(96, "B4/12 E5/12 G5/12 B5/12 A5/24 G5/24"),
        bar(96, "E5/12 G5/12 C6/24 B5/12 C6/12 E6/24"),
        bar(96, "D6/24 B5/12 G5/12 A5/24 B5/24"),
        bar(96, "A5/48 F#5/24 D5/24"),
        bar(96, "E6/24 D6/12 B5/12 G5/24 B5/24"),
        bar(96, "C6/24 B5/12 G5/12 E5/48"),
        bar(96, "D6/12 B5/12 G5/12 B5/12 D6/24 G6/24"),
        bar(96, "F#6/72 r/24"),
    ]) + " loop",
}


# TITAN, il mecha del porto: lento e pesante in re minore a 94 BPM (battuta da 128), il basso a
# dente di sega senza batteria, la melodia nel filtro che respira su otto battute
def titan_bar(lo: str, hi: str, mid: str) -> str:
    return bar(128, f"{lo}/24 {lo}/8 {hi}/16 {lo}/40 {lo}/8 {mid}/32")


TITAN_LEAD = [
    bar(128, "D5/32 F5/32 A5/64"),
    bar(128, "A#5/48 A5/16 F5/64"),
    bar(128, "G5/32 E5/32 C5/32 E5/32"),
    bar(128, "C#5/96 E5/32"),
    bar(128, "D6/64 C6/32 A5/32"),
    bar(128, "A#5/32 D6/32 F6/64"),
    bar(128, "E6/48 D6/16 C6/32 G5/32"),
    bar(128, "A5/128"),
]
THEME_TITAN = {
    "bass": "i14 " + " ".join(titan_bar(*c) for c in [("D2", "D3", "A1"), ("A#1", "A#2", "F1"),
                                                     ("C2", "C3", "G1"), ("A1", "A2", "E1")]) + " loop",
    "lead": "i13 f100 w+40 " + " ".join(TITAN_LEAD[:4]) + " w-40 " + " ".join(TITAN_LEAD[4:]) + " loop",
}

# HAMMER, il picchiatore: EBM in sol minore a 125 BPM (OMEGA è in fa). Prima voce la batteria (cassa sull'1 e sul 3,
# rullante sul 2 e sul 4, charleston in mezzo), seconda il basso nel filtro a sedicesimi; il taglio
# sale in quattro battute, torna giù in due e nelle ultime due fa "wub" a ogni sedicesimo (W)
HAMMER_DRUMS = " ".join(g.omega_drums(12, p) for p in ["K H S H K H S h", "K H S H K K S S"]) + " loop"


def hammer_seq(lo: str, hi: str) -> str:
    return bar(96, " ".join(f"{n}/6" for n in [lo, lo, hi, lo] * 4))


HAMMER_ROOTS = {"G": ("G1", "G2"), "D#": ("D#2", "D#3"), "F": ("F1", "F2"), "D": ("D2", "D3")}


def hammer_bars(chords: list[str]) -> str:
    return " ".join(hammer_seq(*HAMMER_ROOTS[c]) for c in chords)


THEME_HAMMER = {
    "bass": HAMMER_DRUMS,
    "lead": "i9 f120 w+28 " + hammer_bars(["G", "D#", "F", "D"]) + " w-56 " + hammer_bars(["G", "D#"])
    + " w-3840 W840/6 " + hammer_bars(["F", "D"]) + " W- w0 loop",
}


# TWIST, il cyborg dei tetti: in 6/8 (battuta da 72 frame, sei ottavi da 12) in si minore, la
# melodia che scivola e si storce come un segnale disturbato
def twist_bar(lo: str, hi: str, fifth: str) -> str:
    return bar(72, kick(lo, 12), f"{hi}/12 {fifth}/12", kick(lo, 12), f"{fifth}/12 {hi}/12")


THEME_TWIST = {
    "bass": " ".join(twist_bar(*c) for c in [("B1", "B2", "F#2"), ("G1", "G2", "D2"),
                                              ("E2", "E3", "B2"), ("F#1", "F#2", "C#2")]) + " loop",
    "lead": "i2 " + " ".join([
        bar(72, "F#5/24 B5/12 D6/24 C#6/12"),
        bar(72, "B5/36 s-12 A5/24 s0 G5/12"),
        bar(72, "G5/12 E5/12 B4/12 E5/24 G5/12"),
        bar(72, "A#5/48 C#6/24"),
        bar(72, "D6/24 F#6/12 E6/24 D6/12"),
        bar(72, "s+12 B5/12 s0 D6/24 B5/12 G5/24"),
        bar(72, "E6/12 D6/12 B5/12 G5/12 E5/12 G5/12"),
        bar(72, "F#5/36 s+16 F#5/36 s0"),
    ]) + " loop",
}


# BLASTER, il pistolero: sol minore a 150 BPM (battuta da 80, ottavi da 10), accordi in arpeggio
# e cariche che salgono come un'arma che si ricarica
def blaster_bar(lo: str, hi: str) -> str:
    return bar(80, kick(lo, 10), f"{lo}/10 {hi}/10 {lo}/10", "i11 D6/10 i0", f"{lo}/10 {hi}/10 {hi}/10")


THEME_BLASTER = {
    "bass": " ".join(blaster_bar(*c) for c in [("G1", "G2"), ("D#2", "D#3"), ("C2", "C3"), ("D2", "D3")])
    + " loop",
    "lead": "i1 " + " ".join([
        bar(80, "a1 G4/20 a0 D5/10 G5/10 A#5/20 A5/10 G5/10"),
        bar(80, "a2 D#4/20 a0 G5/10 A#5/10 D#6/20 D6/10 A#5/10"),
        bar(80, "a1 C5/20 a0 D#5/10 G5/10 C6/20 D6/10 D#6/10"),
        bar(80, "a2 D5/20 a0 s+90 D4/20 s0 F#5/10 A5/10 C6/20"),
        bar(80, "G5/10 A#5/10 D6/20 F6/10 D6/10 C6/20"),
        bar(80, "G5/10 A#5/10 D#6/20 D6/10 C6/10 A#5/20"),
        bar(80, "C6/10 D#6/10 G6/20 F6/10 D#6/10 D6/20"),
        bar(80, "a2 D5/40 a0 s+120 D4/40 s0"),
    ]) + " loop",
}


# RUSH, il cyborg delle tangenziali: do diesis minore a 167 BPM (battuta da 72, ottavi da 9),
# basso a ottave dritte con cassa e rullante, scale veloci verso l'alto
def rush_bar(lo: str, hi: str) -> str:
    k = f"i8 C4/1 G3/1 i0 {lo}/7"
    return bar(72, k, f"{hi}/9", f"i11 D6/9 i0 {hi}/9", k, f"{hi}/9", f"i11 D6/9 i0 {lo}/9")


THEME_RUSH = {
    "bass": " ".join(rush_bar(*c) for c in [("C#2", "C#3"), ("A1", "A2"), ("B1", "B2"), ("G#1", "G#2")])
    + " loop",
    "lead": "i2 " + " ".join([
        bar(72, "G#5/9 C#6/9 E6/9 G#6/9 F#6/18 E6/18"),
        bar(72, "A5/9 C#6/9 E6/9 C#6/9 A6/18 E6/18"),
        bar(72, "F#6/18 D#6/9 B5/9 D#6/18 F#6/18"),
        bar(72, "G#6/36 F#6/9 E6/9 D#6/18"),
        bar(72, "C#6/4 D#6/5 E6/4 G#6/5 C#7/36 B6/18"),
        bar(72, "A6/18 G#6/9 E6/9 C#6/18 E6/18"),
        bar(72, "D#6/4 E6/5 F#6/4 A6/5 B6/36 A6/18"),
        bar(72, "G#6/36 D#6/18 C6/18"),
    ]) + " loop",
}


# GUARDIAN, il mecha dell'ultima porta: marcia solenne in mi frigio a 100 BPM (battuta da 120,
# ottavi da 15), cassa sull'1 e rullante sul 3, la melodia legata con il vibrato sulle note lunghe
def guardian_bar(lo: str, hi: str) -> str:
    return bar(120, kick(lo, 15), f"{lo}/15 {hi}/15 {lo}/15", "i11 D6/15 i0", f"{lo}/15 {hi}/15 {hi}/15")


THEME_GUARDIAN = {
    "bass": " ".join(guardian_bar(*c) for c in [("E2", "E3"), ("F1", "F2"), ("G1", "G2"), ("F1", "F2"),
                                                 ("E2", "E3"), ("A1", "A2"), ("C2", "C3"), ("B1", "B2")])
    + " loop",
    "lead": "i7 " + " ".join([
        bar(120, "B4/30 E5/30", vib("G5", 60)),
        bar(120, "A5/45 G5/15 F5/60"),
        bar(120, "D5/30 G5/30 B5/30 D6/30"),
        bar(120, vib("C6", 84), "r/6 A5/30"),
        bar(120, "G5/30 B5/30", vib("E6", 60)),
        bar(120, "C6/45 B5/15 A5/30 E5/30"),
        bar(120, "G5/30 C6/30 E6/30 G6/30"),
        bar(120, vib("F#6", 114), "r/6"),
    ]) + " loop",
}

THEMES = [
    ("ARCADE", THEME_ARCADE),
    ("TITAN", THEME_TITAN),
    ("HAMMER", THEME_HAMMER),
    ("TWIST", THEME_TWIST),
    ("BLASTER", THEME_BLASTER),
    ("RUSH", THEME_RUSH),
    ("GUARDIAN", THEME_GUARDIAN),
]
for _, theme in THEMES:
    theme["arp"] = ""

# ----------------------------------------------------------------------------- finale
# ENDING, "Walk Out Free": il campione esce dall'arena e smette di piovere. Si minore verso re
# maggiore a 107 BPM (battuta da 112, ottavi da 14), 16 battute. Nel finale non ci sono effetti:
# - prima voce: cassa sui tempi dispari, basso a dente di sega sul controtempo e rullante sui pari;
#   gira su 8 battute e porta i comandi del filtro (si apre in quattro, si chiude in quattro);
# - seconda voce: un motivo pizzicato nel filtro a ritmo puntato (3+3+2), 8 battute;
# - terza voce: quattro battute di attesa, poi la melodia legata con il vibrato.
ENDING_CHORDS = [("B1", "B2", ("B4", "F#5", "D5", "B5")), ("G1", "G2", ("G4", "D5", "B4", "G5")),
                 ("D2", "D3", ("A4", "F#5", "D5", "A5")), ("A1", "A2", ("A4", "E5", "C#5", "A5")),
                 ("G1", "G2", ("G4", "D5", "B4", "G5")), ("A1", "A2", ("A4", "E5", "C#5", "A5")),
                 ("F#1", "F#2", ("F#4", "C#5", "A4", "F#5")), ("B1", "B2", ("B4", "F#5", "D5", "B5"))]


def ending_bass(lo: str, hi: str) -> str:
    k = "i8 C4/1 G3/1 D3/1 i12 A1/11"
    return bar(112, k, f"i14 {hi}/14 i11 D6/14 i14 {hi}/14", k, f"i14 {hi}/14 i11 D6/14 i14 {lo}/14")


def ending_motif(n: tuple[str, str, str, str]) -> str:
    a, b, c, d = n
    return bar(112, f"{a}/21 {c}/21 {b}/14 {d}/21 {c}/21 {b}/14")


ENDING_MELODY = [
    "r/112", "r/112", "r/112", "r/112",
    bar(112, "D6/42 B5/14 G5/28 B5/28"),
    bar(112, "C#6/56 E6/28 C#6/28"),
    bar(112, "A5/28 C#6/28 F#6/42 E6/14"),
    bar(112, vib("D6", 84), "r/28"),
    bar(112, "F#5/28 B5/28 D6/42 C#6/14"),
    bar(112, "B5/56 A5/28 G5/28"),
    bar(112, "A5/28 F#5/28 D5/28 F#5/28"),
    bar(112, vib("E5", 84), "r/28"),
    bar(112, "G5/28 B5/28 D6/28 G6/28"),
    bar(112, "F#6/42 E6/14 C#6/28 A5/28"),
    bar(112, "C#6/42 E6/14 F#6/56"),
    bar(112, vib("F#6", 84), "r/28"),
]
ENDING_BASS = [ending_bass(lo, hi) for lo, hi, _ in ENDING_CHORDS]
ENDING = {
    "bass": "f250 w+40 " + " ".join(ENDING_BASS[:4]) + " w-40 " + " ".join(ENDING_BASS[4:]) + " loop",
    "lead": "i15 " + " ".join(ending_motif(n) for _, _, n in ENDING_CHORDS) + " loop",
    "arp": "i7 " + " ".join(ENDING_MELODY) + " loop",
}

# ----------------------------------------------------------------------------- OMEGA
# La macchina che governa la città: industriale in fa frigio, una sezione per ognuna delle sette
# forme (ARCADE, TWIST, HAMMER, TITAN, BLASTER, RUSH, GUARDIAN), sempre più veloce. Prima voce la
# batteria, seconda il basso nel filtro (9) sul giro di OMEGA con il wobble del taglio (la tecnica
# di PADD, `omega_wobble`, su un giro e su batterie nuove). Un ottavo dura OMEGA_EIGHTH[k] frame.
# gli stessi tempi di PADD: il JUKEBOX conta due giri del basso per sezione (jukebox.rs)
OMEGA_EIGHTH = g.OMEGA_EIGHTH
OMEGA_F_HI, OMEGA_F_LO = 1200, 220

# il giro, 4 battute da 8 ottavi: (nota, durata in ottavi, un "wub" ogni quanti ottavi)
OMEGA_RIFF = [
    [("F1", 3, 1), ("F1", 1, 0.5), ("F2", 2, 1), ("F1", 2, 0.5)],
    [("F#1", 4, 1), ("D#2", 2, 0.5), ("C#2", 2, 1)],
    [("F1", 3, 1), ("F1", 1, 0.5), ("G#1", 2, 1), ("C2", 2, 0.5)],
    [("C#2", 2, 1), ("C2", 2, 0.5), ("A#1", 2, 1), ("F#1", 2, 2)],
]

# batterie di una battuta in ottavi (come omega_drums: K cassa, S rullante, H charleston,
# h due charleston, L la scarica che scende)
OMEGA_DRUMS = {
    "tresillo": ["K H H S H H K S", "H K H S H H K H", "K H H S H H K S", "H K K S S H S S"],
    "drive": ["K H K H S H K H", "K h K h S h K h", "K H K H S H K H", "K K S K S S S S"],
    "zap": ["K H H S H L K S", "H K L S H H K L", "K H H S H L K S", "L K K S L H S S"],
    "march": ["K H S K H S K S", "K H S K H S h h", "K H S K H S K S", "K K S K K S S S"],
}


def omega_section(k: int) -> dict[str, str]:
    e = OMEGA_EIGHTH[k]
    w = dict(riff=OMEGA_RIFF, f_hi=OMEGA_F_HI, f_lo=OMEGA_F_LO)
    drums, lead = [
        ("tresillo", g.omega_wobble(e, rate=2, **w)),                    # ARCADE: wub lenti
        ("tresillo", g.omega_wobble(e, drop=True, **w)),                 # TWIST: le note lunghe cadono
        ("drive", g.omega_wobble(e, **w)),                               # HAMMER: batteria piena
        ("march", g.omega_wobble(e, rise=True, **w)),                    # TITAN: wub rovesciati
        ("zap", g.omega_wobble(e, octave=True, **w)),                    # BLASTER: scariche e ottave
        ("drive", g.omega_wobble(e, rate=0.5, **w)),                     # RUSH: wub a sedicesimi
        ("march", g.omega_wobble(e, triplets=True, octave=True, **w)),   # GUARDIAN: terzine
    ][k]
    return {"bass": " ".join(g.omega_drums(e, p) for p in OMEGA_DRUMS[drums]) + " loop",
            "lead": lead + " loop", "arp": ""}


OMEGA_SONGS = [(f"OMEGA{k}", omega_section(k)) for k in range(7)]

LATE_SONGS = [
    ("ENDING", ENDING),
    *OMEGA_SONGS,
]

# stessi posti di PADD, nello stesso ordine: il gioco e il MiSTer cercano le canzoni per nome
assert [n for n, _ in SONGS] == [n for n, _ in g.SONGS]
assert [n for n, _ in THEMES] == [n for n, _ in g.THEMES]
assert [n for n, _ in LATE_SONGS] == [n for n, _ in g.LATE_SONGS]
