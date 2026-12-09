#!/usr/bin/env python3
"""Sfondi animati a sprite del C64: disegni, dati per il motore in assembly, anteprime e verifica.

Uso (dalla radice del repository, con il Python di .venv):

    python tools/gen_c64_backdrops.py [tema ...] [--redraw] [--preview] [--check] [--seconds N]
                                      [--scene3 | --out CARTELLA]

Senza temi li fa tutti e otto (arcade, titan, hammer, twist, blaster, rush, guardian, omega; nel
gioco il tipo è l'indice in questo ordine, OMEGA = 7). Le scene sono a 3 celle per fascia (formato
2, vedi la sezione SCENA e "scene a 3 celle" più giù): fogli in assets/backdrops/c64, file per il
motore in c64/gen/backdrops, anteprime e pagine in local/c64-backdrops/scene3 (index.html con le scene,
ntsc.html con le disposizioni NTSC). Su NTSC un tema usa alcune fasce della scena PAL ("tv" e
"ntsc_layouts" nel json).

- Senza opzioni: (ri)disegna i fogli PNG non ritoccati, poi scrive i file generati.
- `--redraw`: ridisegna anche i fogli ritoccati a mano (si perdono i ritocchi).
- `--preview`: anteprime (gif animata con un campo finto sopra, un fotogramma, il foglio ingrandito,
  le fasce, le note; gif delle disposizioni NTSC; per GUARDIAN i fotogrammi dell'onda) e le pagine.
- `--check`: simula 60 secondi (o `--seconds N`) con capsule, bonus armati, colpi e cambi di forma
  a caso e fallisce se un tema viola un limite (regola dei punteggi compresa), anche in ogni
  disposizione NTSC.
- `--scene3`: tutto (fogli, file generati, anteprime, pagine) in local/c64-backdrops/scene3, per le
  prove: i file veri non si toccano. `--out CARTELLA` lo stesso in un'altra cartella.

`--check` dice anche, per tema, le celle che cadono per gli sprite del gioco e gli sprite per
fascia (massimo e tipico).

L'arte delle scene a 5 celle di prima (formato 1) resta come file in
local/c64-backdrops/_lavoro/arte_formato1: lo strumento non la rifà più.

FILE
====

assets/backdrops/c64/<tema>.png -- il foglio delle immagini, ritoccabile a mano
    PNG a palette: indici 0-15 i colori del C64 (palette Pepto), 16 il colore delle righe di
    separazione. 32 celle da 24x21 pixel dello schermo in 8 colonne e 4 righe, la cella b (blocco b)
    alla colonna b % 8 e alla riga b // 8, con il suo angolo in alto a sinistra in
    (1 + 25 * (b % 8), 1 + 22 * (b // 8)). Ogni coppia di colonne (0-1, 2-3, ...) ha un colore solo
    (pixel 2x1 del multicolore). Colori: 0 nero = trasparente, 15 grigio chiaro = %01 ($D025),
    1 bianco = %11 ($D026), qualsiasi altro colore = %10, il colore proprio dello sprite (uno solo
    per cella). Un foglio ha nel blocco di testo "paddws-bg" l'impronta dei pixel com'erano quando
    lo strumento l'ha disegnato: se i pixel non corrispondono più è stato ritoccato e lo strumento
    non lo ridisegna (se non con --redraw).

c64/gen/backdrops/<tema>.img.bin -- 32 blocchi da 64 byte (2048 byte), i blocchi di sprite 96-127
    nell'ordine delle celle: 63 byte nel formato del VIC-II (3 byte per riga, 4 pixel larghi per byte,
    il pixel a sinistra nei bit alti; %00 trasparente, %10 colore proprio, %01 grigio, %11 bianco),
    il 64° a 0. Le celle che il tema non usa sono a zero.

c64/gen/backdrops/<tema>.json -- la scena (sotto), e <tema>.inc le stesse cose per ca65. Il motore
    (tools/gen_c64_bgtheme.py) legge il json.

SCENA (json, formato 2: scena a 3 celle)
========================================

Unità: x in pixel del campo (0 = prima colonna del campo, 319 l'ultima; registro X del VIC =
x + 24); y in righe del campo (0-199; registro Y = y + 50 sul PAL). Velocità in 1/256 di pixel per
frame (8.8 con segno), tempi in frame a 50 Hz. Colori 0-15 del C64; il colore 16 vuol dire "il
colore corrente del tema" (`color`; per OMEGA quello della forma, che cambia).

    {"format": 2, "theme": "arcade", "kind": 0, "color": 7, "seed": 12345,
     "images": 32,                      blocchi usati (0..images-1)
     "bands": [{"y": 33, "h": 21}, ...], fasce dall'alto, h sempre 21
     "gap": 5,                          righe vuote fra le fasce (GAP)
     "contact_bands": [k - 1, k],       la coppia a contatto (al più una), [] se non c'è
     "tv": {"ntsc": [{"band": k, "y": y}, ...]},   la disposizione NTSC (sotto)
     "ntsc_layouts": {"5": [...], ...}, le disposizioni NTSC da 5, 4, 3, 2 fasce
     "hwcol": {...}, "ripple": {...}, "glitch": {...},   facoltativi
     "objects": [ {...}, ... ]}

Fasce: al più 8. Gli sprite di una fascia hanno Y = y della fascia + dy dell'oggetto.
    "span"  righe che la fascia può usare (default h): un oggetto resta con dy >= 0 e
            dy + 21 <= span. Fra la fine di una fascia (y + span) e l'inizio della successiva
            almeno "gap" righe vuote.
    "contact": 1  fascia "a contatto" con quella sopra (il pianeta di TITAN): tutte e due da 21
            righe senza span, questa comincia a y di sopra + 21, senza gap, e riusa gli stessi
            sprite con la stessa X e lo stesso colore. Il motore riscrive la Y dello sprite (+21)
            mentre disegna ancora la fascia sopra e ne cambia il puntatore durante le ultime righe:
            le righe 16-20 (CONTACT_ROWS) dei blocchi di sotto sono uguali a quelle dei blocchi di
            sopra. Per capsule e icone la coppia è una fascia sola.
    "pop": 1  fascia "a comparsa": a riposo nessun oggetto della fascia è visibile e la fascia
            resta spenta (nessuna cella, nessun lavoro). Si accende solo per un guasto ("glitch":
            i guasti scelgono le fasce solo fra quelle a comparsa) o per l'onda di un colpo
            ("ripple"). Ogni oggetto di una fascia a comparsa ha "snow" o un "lattice" (--check).

Oggetto (cella), campi fissi:
    id      indice nella lista (ordine di aggiornamento)
    band    fascia (indice)
    hw      sprite hardware della cella (5, 6 o 7): sempre lo stesso, al più uno per fascia
    imp     importanza: in una fascia sul 7 la più alta, sul 5 la più bassa (con 3 o più sprite del
            gioco nelle righe di una fascia cade prima la cella sul 5, poi quella sul 6)
    xexp, yexp  sempre 0 (pixel fini: niente espansioni)
    x, vx   posizione iniziale (pixel) e velocità (1/256 px/frame); la x si tiene a 8.8
    img     blocco iniziale (0-31), col colore (quello di "hwcol" dello sprite), on 1/0 acceso
    wait    frame di attesa iniziali (spento, fermo)

Campi di comportamento, facoltativi, applicati in quest'ordine a ogni frame:
    "wait"  se > 0: diminuisce di 1, l'oggetto è spento e non fa altro in questo frame.
    "segs": [[n, vx, img], ...]  percorso a segmenti in ciclo: per n frame velocità vx e immagine
            img (img -1 = invariata), poi il segmento dopo; all'inizio il segmento "seg" con "segt"
            frame già passati. "segs_vdy": [...] parallelo: nel segmento i dy += segs_vdy[i]
            (l'orbita della luna di TITAN).
    "radial": {"cx", "dir", "step", "speed": [...], "imgs": [...], "imgs_r", "dmax",
            "respawn": [d0, d1], "delay": [a, b], "flip", "vy": [...], "dy0"}
            scia dell'iperspazio (RUSH): d = distanza del centro dello sprite (x + 12) da cx; la
            velocità è dir * speed[d // step] (ultima voce oltre la tabella), l'immagine
            imgs[d // step] (imgs_r per dir +1; -1 = spento), dy += vy[d // step]. Quando d > dmax,
            o dy esce da 0 .. span - 21, riparte a d = d0 + rnd(d1 - d0 + 1) con dy = dy0 e
            un'attesa di a + rnd(b - a + 1) frame, e con "flip" dir a caso.
    "lattice": {"src": "ripple", "k", "kk", "pitch", "off": [per fascia], "step", "levels": [...],
            "rows": [[dy, shift], ...], "shape", "back", "trail"}
            esagono dell'onda (GUARDIAN): per ogni fila della fascia ("rows": dy della fila e
            sfalsamento) il fronte dell'onda numero k (vedi "ripple") al centro della fila; la fila
            la cui cella è più vicina al fronte dà dy e la cella i = (fx - off + pitch/2) // pitch
            + kk; x = centro - 12; immagine levels[età dell'onda // step] (-1 o oltre: spento; senza
            onda spento). "shape": "circle" usa il cerchio vero (dx = isqrt(r*r - dy*dy)) invece
            dell'ottagono; "back": il fronte dalla parte opposta al verso dell'onda (l'altro punto
            dove il cerchio taglia la fascia); "trail": la cella n passi dietro al fronte.
    "snow": {"lo", "hi", "imgs": [...], "every", "gimgs": [...], "dy": [a, b], "strong": 1}
            disturbo (OMEGA): ogni "every" frame x = lo + rnd(hi - lo + 1), img = imgs[rnd] (gimgs
            se la fascia è in un guasto) e dy = a + rnd(b - a + 1). In una fascia a comparsa si
            vede solo nel guasto (fuori non estrae numeri: al primo frame del guasto sceglie
            subito); con "strong" solo nel guasto del cambio di forma.
    "follow": {"obj", "dx", "ddy"}  x = x dell'oggetto obj (con id più basso, già aggiornato) + dx,
            dy = dy di obj + ddy; spento mentre obj aspetta. Così i pezzi di una nave seguono la
            prua, che sola ha il wrap (lo = -24 - 24 * pezzi dopo).
    vx      se nessuno dei precedenti muove l'oggetto: x += vx.
    "vdy"   se nessuno dei precedenti decide dy: dy += vdy (1/256 di riga per frame, con segno).
    "dylim": [lo, hi]  dopo il moto, dy si ferma fra lo e hi.
    "wrap": {"lo", "hi", "delay": [a, b], "imgs": [...], "dy": [a, b]}
            con vx < 0, quando x < lo: x = hi (la frazione resta), attesa a + rnd(b - a + 1);
            con vx > 0, quando x >= hi: x = lo. Poi, se ci sono, img = imgs[rnd] e
            dy = a + rnd(b - a + 1).
    "anim": {"imgs": [...], "period", "t"}   img = imgs[((frame + t) // period) % len]
    "blink": {"period", "on", "t"}           acceso solo se (frame + t) % period < on
    "pair": id  (oggetto di una fascia "contact") l'oggetto della fascia sopra di cui prende lo
            sprite: stessa x, col, on e wait, tutti e due fermi. Nel .inc: <tema>_band_contact e
            <tema>_obj_pair ($FF: nessuno), solo nei temi che hanno una coppia.

Stato globale:
    "hwcol": {"5": c, "6": c, "7": c}  colore di ogni sprite dello sfondo, uguale in tutte le
            fasce: un numero (16 = colore del tema) o {"seq", "period", "t"} se cambia nel tempo. Le
            immagini con pixel nel colore proprio vanno solo sugli sprite del loro colore.
    "ripple": {"v", "life", "max", "delay"}  onde dai colpi (GUARDIAN): a ogni colpo in (hx, hy)
            nasce un'onda (la più vecchia muore se sono già "max") che compare "delay" frame dopo
            il colpo, con raggio r = età * v / 256 e verso dir = +1 se il colpo è nella metà
            sinistra, -1 nella destra. In una riga yc, con dy = |yc - hy|: se dy > r l'onda non c'è
            ancora; altrimenti dx = min(r - dy/2, 2 * (r - dy)) (ottagono) e il fronte è
            fx = hx + dir * dx. Oltre "life" frame l'onda muore.
    "glitch": {"every": [a, b], "len": [a, b], "bands", "morph_len", "morph_bands", "colors"}
            guasti di OMEGA: ogni every[0] + rnd(every[1] - every[0]) frame un guasto di
            len[0] + rnd(len[1] - len[0] + 1) frame in "bands" fasce a comparsa a caso; al cambio di
            forma ("morph", con il colore nuovo) un guasto di morph_len frame in morph_bands fasce,
            e per tutto il guasto gli oggetti "snow" lampeggiano (accesi solo con (t // 2) % 2 == 0,
            t = frame dall'inizio del guasto) e sono tutti spenti nei 4 frame centrali. "colors"
            sono i colori delle forme (solo per le anteprime e --check).

Eventi dal gioco: hit(x, y) colpo di racchetta (GUARDIAN), morph(colore) cambio di forma (OMEGA).

Disposizioni NTSC: "tv" e "ntsc_layouts" elencano fasce della scena PAL, dall'alto, ognuna con la
sua y nuova (la fascia "contact" senza y: è quella di sopra + 21); vedi la sezione "disposizioni
NTSC" più giù.

Numeri a caso: rnd(n) = (s * n) >> 16 con s il generatore xorshift a 16 bit (s ^= s << 7,
s ^= s >> 9, s ^= s << 8), seme "seed". L'ordine delle estrazioni non è vincolante: conta che i
valori siano uniformi.

VISIBILITÀ E SPRITE (a ogni frame, dopo l'aggiornamento)
=======================================================

Un oggetto è visibile se acceso, non in attesa e -24 < x < 320; uno sprite si può mettere solo con
x >= -24 (registro X >= 0). Ogni cella sta sul suo sprite "hw". Il gioco dà alle capsule il primo
sprite libero fra 1, 2, 5, 6, 7 nelle loro righe (le icone dei bonus usano 1 e 2): una cella cade
in questo frame se una capsula o un'icona usa il suo sprite a meno di "gap" righe dalla fascia.
Per ogni sprite, fra la fine di un uso e l'inizio del successivo più in basso restano almeno "gap"
righe (anche fra una capsula o un'icona e uno sprite di sfondo), tranne fra i due pezzi di una
coppia a contatto; --check lo verifica a ogni frame, con la regola dei punteggi (niente del colore
delle cifre sopra punteggi e caselle) e le fasce a comparsa spente a riposo.
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import math
import os
import sys
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, PngImagePlugin

ROOT = Path(__file__).resolve().parent.parent
SHEETS = ROOT / "assets" / "backdrops" / "c64"
GEN = ROOT / "c64" / "gen" / "backdrops"
PAGES = ROOT / "local" / "c64-backdrops" / "scene3"      # pagine (index.html, ntsc.html, ntsc/)
PREVIEW = PAGES / "anteprime"
SHIPS = ROOT / "assets" / "ships" / "sprites" / "c64"

THEMES = ("arcade", "titan", "hammer", "twist", "blaster", "rush", "guardian", "omega")

# palette Pepto (VICE)
PEPTO = [
    0x000000, 0xFFFFFF, 0x68372B, 0x70A4B2, 0x6F3D86, 0x588D43, 0x352879, 0xB8C76F,
    0x6F4F25, 0x433900, 0x9A6759, 0x444444, 0x6C6C6C, 0x9AD284, 0x6C5EB5, 0x959595,
]
GAP = 16                     # indice del colore delle righe di separazione nel foglio
GAP_RGB = 0x2A1F3A
BLACK, WHITE, RED, CYAN, PURPLE, GREEN, BLUE, YELLOW = 0, 1, 2, 3, 4, 5, 6, 7
ORANGE, BROWN, LRED, DGREY, GREY, LGREEN, LBLUE, LGREY = 8, 9, 10, 11, 12, 13, 14, 15
KIND_COL = (YELLOW, ORANGE, RED, PURPLE, GREEN, CYAN, LBLUE, PURPLE)
THEME_COL = 16               # "il colore corrente del tema"

CW, CH = 12, 21              # cella in pixel di dato (pixel larghi) e righe
NBLK = 32
FIELD_W, FIELD_H = 320, 200
GAP_ROWS = 5                 # righe vuote fra due fasce
HW3 = (5, 6, 7)              # sprite delle celle nelle scene a 3 celle, dal primo che cade
FPS = 50

# valori di pixel di dato: bit del VIC-II
T, G_, OWN, W_ = 0, 1, 2, 3  # trasparente, grigio chiaro (%01), proprio (%10), bianco (%11)


# --------------------------------------------------------------------------------- numeri a caso

class Rnd:
    """Generatore xorshift a 16 bit (7, 9, 8): lo stesso che può usare il 6502."""

    def __init__(self, seed: int) -> None:
        self.s = (seed & 0xFFFF) or 1

    def step(self) -> int:
        s = self.s
        s ^= (s << 7) & 0xFFFF
        s ^= s >> 9
        s ^= (s << 8) & 0xFFFF
        self.s = s
        return s

    def __call__(self, n: int) -> int:
        """Intero in [0, n)."""
        return (self.step() * n) >> 16 if n > 0 else 0

    def pick(self, seq):
        return seq[self(len(seq))]


class PyRng:
    """Generatore per disegnare (non va nel C64): float in [0, 1)."""

    def __init__(self, seed: int) -> None:
        self.r = np.random.default_rng(seed)

    def f(self) -> float:
        return float(self.r.random())

    def i(self, a: int, b: int) -> int:
        """Intero in [a, b]."""
        return int(self.r.integers(a, b + 1))


# --------------------------------------------------------------------------------- celle e fogli

def cell() -> np.ndarray:
    return np.zeros((CH, CW), dtype=np.uint8)


def bayer(x: int, y: int) -> float:
    m = (0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5)
    return (m[(y & 3) * 4 + (x & 3)] + 0.5) / 16.0


@dataclass
class Sheet:
    """Le immagini di un tema: pixel di dato e colore proprio di default per blocco."""
    cells: list[np.ndarray] = field(default_factory=list)
    cols: list[int] = field(default_factory=list)
    names: list[str] = field(default_factory=list)

    def add(self, px: np.ndarray, col: int, name: str = "") -> int:
        assert len(self.cells) < NBLK, "più di 32 immagini"
        assert px.shape == (CH, CW)
        assert col not in (BLACK, WHITE, LGREY), f"colore proprio {col} non distinguibile nel foglio"
        self.cells.append(px.astype(np.uint8))
        self.cols.append(col)
        self.names.append(name)
        return len(self.cells) - 1


def sheet_image(sh: Sheet) -> Image.Image:
    w, h = 1 + 25 * 8, 1 + 22 * 4
    a = np.full((h, w), GAP, dtype=np.uint8)
    for b in range(NBLK):
        x0, y0 = 1 + 25 * (b % 8), 1 + 22 * (b // 8)
        a[y0:y0 + CH, x0:x0 + 2 * CW] = 0
        if b < len(sh.cells):
            px = sh.cells[b]
            lut = np.array([BLACK, LGREY, sh.cols[b], WHITE], dtype=np.uint8)
            a[y0:y0 + CH, x0:x0 + 2 * CW] = np.repeat(lut[px], 2, axis=1)
    im = Image.frombytes("P", (a.shape[1], a.shape[0]), np.ascontiguousarray(a, dtype=np.uint8).tobytes())
    pal = []
    for c in PEPTO + [GAP_RGB]:
        pal += [(c >> 16) & 255, (c >> 8) & 255, c & 255]
    im.putpalette(pal + [0] * (768 - len(pal)))
    return im


def pixel_hash(im: Image.Image) -> str:
    return hashlib.sha1(np.asarray(im.convert("P")).tobytes()).hexdigest()[:16]


def write_atomic(path: Path, data: bytes | str) -> None:
    """Scrive un file intero o niente: prima un file temporaneo nella stessa cartella, poi lo
    rinomina (il motore li legge a ogni build e non deve mai trovarli a metà)."""
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(path.name + ".tmp")
    if isinstance(data, str):
        data = data.encode("utf-8")
    tmp.write_bytes(data)
    os.replace(tmp, path)


def save_sheet(sh: Sheet, path: Path) -> None:
    im = sheet_image(sh)
    info = PngImagePlugin.PngInfo()
    info.add_text("paddws-bg", pixel_hash(im))
    buf = io.BytesIO()
    im.save(buf, format="PNG", pnginfo=info)
    write_atomic(path, buf.getvalue())


def load_sheet(path: Path, used: int) -> Sheet:
    """Il foglio PNG come immagini: controlla coppie di colonne e colore proprio per cella."""
    im = Image.open(path)
    assert im.mode == "P", f"{path.name}: serve un PNG a palette"
    a = np.asarray(im)
    pal = im.getpalette()[:3 * 17]
    rgb = [(pal[3 * i] << 16) | (pal[3 * i + 1] << 8) | pal[3 * i + 2] for i in range(len(pal) // 3)]
    # l'indice conta come colore del C64 se la palette è quella dello strumento, altrimenti per RGB
    to_c64 = {}
    for i, c in enumerate(rgb):
        if i < 16 and c == PEPTO[i]:
            to_c64[i] = i
        elif c in PEPTO:
            to_c64[i] = PEPTO.index(c)
    sh = Sheet()
    for b in range(used):
        x0, y0 = 1 + 25 * (b % 8), 1 + 22 * (b // 8)
        blk = a[y0:y0 + CH, x0:x0 + 2 * CW]
        px = cell()
        own = set()
        for y in range(CH):
            for x in range(CW):
                p, q = int(blk[y, 2 * x]), int(blk[y, 2 * x + 1])
                cp, cq = to_c64.get(p), to_c64.get(q)
                assert cp is not None and cq is not None, f"{path.name}: blocco {b}, colore fuori palette"
                assert cp == cq, f"{path.name}: blocco {b}, riga {y}, colonne {2 * x}-{2 * x + 1} di colore diverso"
                if cp == BLACK:
                    v = T
                elif cp == LGREY:
                    v = G_
                elif cp == WHITE:
                    v = W_
                else:
                    v = OWN
                    own.add(cp)
                px[y, x] = v
        assert len(own) <= 1, f"{path.name}: blocco {b} con più colori propri {sorted(own)}"
        sh.cells.append(px)
        sh.cols.append(own.pop() if own else GREY)
        sh.names.append("")
    return sh


def sheet_edited(path: Path) -> bool:
    im = Image.open(path)
    return im.info.get("paddws-bg") != pixel_hash(im)


def img_bin(sh: Sheet) -> bytes:
    out = bytearray()
    for b in range(NBLK):
        px = sh.cells[b] if b < len(sh.cells) else cell()
        for y in range(CH):
            for k in range(3):
                r = px[y, 4 * k:4 * k + 4]
                out.append((int(r[0]) << 6) | (int(r[1]) << 4) | (int(r[2]) << 2) | int(r[3]))
        out.append(0)
    assert len(out) == 64 * NBLK
    return bytes(out)


# --------------------------------------------------------------------------------- scena

@dataclass
class Theme:
    name: str
    kind: int
    color: int
    sheet: Sheet
    bands: list[dict]
    objects: list[dict]
    seed: int = 0x5A17
    extra: dict = field(default_factory=dict)       # sweep, ripple, glitch
    notes: tuple[str, str] = ("", "")               # per index.html: cosa si vede, compromessi
    events: dict = field(default_factory=dict)      # per le anteprime: morph a tempi fissi
    moves: tuple[str, str] = ("", "")               # per index.html: cosa è fermo, cosa si muove
    drop: str = ""                                  # per index.html: fasce da togliere per prime
    ntsc: dict = field(default_factory=dict)        # disposizioni NTSC {"5": [{"band": k, "y": y}, ...]}
    ntsc_min: str = ""                              # la disposizione NTSC minima consigliata e perché

    def scene(self) -> dict:
        d = {"format": 2, "theme": self.name, "kind": self.kind, "color": self.color, "seed": self.seed,
             "images": len(self.sheet.cells), "bands": self.bands, "gap": GAP_ROWS}
        # la coppia di fasce a contatto del tema (al più una), [] se non c'è
        d["contact_bands"] = next(([i - 1, i] for i, b in enumerate(self.bands) if b.get("contact")), [])
        if self.ntsc:
            # la disposizione NTSC consigliata (la minima, prima cifra di ntsc_min) in "tv", come
            # vuole il motore; tutte in "ntsc_layouts"
            d["tv"] = {"ntsc": self.ntsc[self.ntsc_min.split(":")[0]]}
            d["ntsc_layouts"] = self.ntsc
        d.update(self.extra)
        d["objects"] = self.objects
        return d


def obj3(band: int, hw: int, imp: int, x: int, img: int, col: int, vx: int = 0, on: int = 1, wait: int = 0,
         **beh) -> dict:
    """Cella di una scena a 3 celle: sempre sullo sprite hw (5, 6 o 7), a pixel fini (xexp e yexp 0)."""
    o = {"band": band, "hw": hw, "imp": imp, "xexp": 0, "yexp": 0, "x": x, "vx": vx,
         "img": img, "col": col, "on": on, "wait": wait}
    o.update(beh)
    return o


def number(objs: list[dict]) -> list[dict]:
    out = []
    for i, o in enumerate(objs):
        out.append({"id": i, **o})
    return out


def span(b: dict) -> int:
    return b.get("span", b["h"])


def stack(spans: list[int], top: int = 0, h: list[int] | None = None, extra: dict | None = None) -> list[dict]:
    """Fasce una sotto l'altra a distanza GAP: spans le righe usate, h l'altezza nominale."""
    out = []
    y = top
    for i, s in enumerate(spans):
        hh = h[i] if h else 21
        b = {"y": y, "h": hh}
        if s != hh:
            b["span"] = s
        if extra and i in extra:
            b.update(extra[i])
        out.append(b)
        y += s + GAP_ROWS
    return out


# --------------------------------------------------------------------------------- simulatore

class Sim:
    """Esegue la scena del json come il motore del C64: stato degli oggetti, poi visibilità."""

    def __init__(self, scene: dict) -> None:
        self.sc = scene
        self.rnd = Rnd(scene["seed"])
        self.frame = 0
        self.color = scene["color"]
        self.bands = scene["bands"]
        self.objs = []
        for o in scene["objects"]:
            s = dict(o)
            s["xf"] = o["x"] * 256
            s["dyf"] = o.get("dy", 0) * 256
            s["vis"] = False
            if "segs" in o:
                s["seg"] = o.get("seg", 0)
                s["segt"] = o["segs"][s["seg"]][0] - o.get("segt", 0)
            if "radial" in o:
                s["dir"] = o["radial"]["dir"]
            if "snow" in o:
                s["snow_t"] = 0
            s["gl"] = False
            self.objs.append(s)
        self.ripples: list[dict] = []      # dalla più giovane
        gl = scene.get("glitch")
        self.gl_next = (gl["every"][0] + self.rnd(gl["every"][1] - gl["every"][0])) if gl else 0
        self.gl_left = 0
        self.gl_bands: set[int] = set()
        self.gl_t = 0
        self.morphing = False

    # eventi dal gioco
    def hit(self, x: int, y: int) -> None:
        rp = self.sc.get("ripple")
        if not rp:
            return
        # con "delay" l'onda compare delay frame dopo quello del colpo (age 1 in quel frame)
        self.ripples.insert(0, {"hx": x, "hy": y, "age": -rp.get("delay", 0),
                                "dir": 1 if x < FIELD_W // 2 else -1})
        del self.ripples[rp["max"]:]

    def morph(self, col: int) -> None:
        gl = self.sc.get("glitch")
        self.color = col
        if not gl:
            return
        self.gl_left = gl["morph_len"]
        self.gl_t = 0
        self.morphing = True
        self.gl_bands = self.gl_pick(gl["morph_bands"])

    def gl_pick(self, n: int) -> set[int]:
        """n fasce a caso per un guasto: fra quelle "a comparsa" se la scena ne ha, se no fra tutte."""
        cand = [i for i, b in enumerate(self.bands) if b.get("pop")] or list(range(len(self.bands)))
        out: set[int] = set()
        while len(out) < min(n, len(cand)):
            out.add(cand[self.rnd(len(cand))])
        return out

    def ripple_front(self, k: int, band: int, yc: int | None = None, side: int | None = None,
                     circle: bool = False):
        if k >= len(self.ripples):
            return None
        r = self.ripples[k]
        if r["age"] <= 0:
            return None                  # onda non ancora partita (delay)
        rad = r["age"] * self.sc["ripple"]["v"] // 256
        b = self.bands[band]
        if yc is None:
            yc = b["y"] + b["h"] // 2
        dy = abs(yc - r["hy"])
        if dy > rad:
            return None
        if circle:
            dx = math.isqrt(rad * rad - dy * dy)
        else:
            dx = min(rad - dy // 2, 2 * (rad - dy))
        return r["hx"] + (side if side else r["dir"]) * dx, r["age"]

    def step(self) -> None:
        sc = self.sc
        n = self.frame
        # stato globale
        rp = sc.get("ripple")
        if rp:
            for r in self.ripples:
                r["age"] += 1
            self.ripples = [r for r in self.ripples if r["age"] < rp["life"]]
        gl = sc.get("glitch")
        if gl:
            if self.gl_left > 0:
                self.gl_left -= 1
                self.gl_t += 1
                if self.gl_left == 0:
                    self.gl_bands = set()
                    self.morphing = False
            else:
                self.gl_next -= 1
                if self.gl_next <= 0:
                    self.gl_next = gl["every"][0] + self.rnd(gl["every"][1] - gl["every"][0])
                    self.gl_left = gl["len"][0] + self.rnd(gl["len"][1] - gl["len"][0] + 1)
                    self.gl_t = 0
                    self.gl_bands = self.gl_pick(gl["bands"])
        by_id = self.objs
        for o in self.objs:
            o["vis"] = False
            if o["wait"] > 0:
                o["wait"] -= 1
                continue
            on = bool(o["on"])
            moved = False
            dy_set = False
            w = 24
            bspan = span(self.bands[o["band"]])
            if "segs" in o:
                segs = o["segs"]
                _, vx, img = segs[o["seg"]]
                if "segs_vdy" in o:
                    o["dyf"] += o["segs_vdy"][o["seg"]]
                    dy_set = True
                o["segt"] -= 1
                if o["segt"] <= 0:
                    o["seg"] = (o["seg"] + 1) % len(segs)
                    o["segt"] = segs[o["seg"]][0]
                o["vx"] = vx
                if img >= 0:
                    o["img"] = img
                o["xf"] += vx
                moved = True
            if "radial" in o:
                ra = o["radial"]
                d = abs(o["xf"] // 256 + w // 2 - ra["cx"])
                i = min(d // ra["step"], len(ra["speed"]) - 1)
                o["xf"] += o["dir"] * ra["speed"][i]
                if "vy" in ra:
                    o["dyf"] += ra["vy"][min(i, len(ra["vy"]) - 1)]
                    dy_set = True
                d = abs(o["xf"] // 256 + w // 2 - ra["cx"])
                dyo = o["dyf"] >> 8
                if d > ra["dmax"] or ("vy" in ra and not 0 <= dyo <= bspan - CH):
                    if ra.get("flip"):
                        o["dir"] = 1 if self.rnd(2) else -1
                    d0, d1 = ra["respawn"]
                    nd = d0 + self.rnd(d1 - d0 + 1)
                    o["xf"] = (ra["cx"] + o["dir"] * nd - w // 2) * 256
                    if "dy0" in ra:
                        o["dyf"] = ra["dy0"] * 256
                    a, b = ra["delay"]
                    o["wait"] = a + self.rnd(b - a + 1)
                    continue
                i = min(d // ra["step"], len(ra["imgs"]) - 1)
                imgs = ra["imgs_r"] if (o["dir"] > 0 and "imgs_r" in ra) else ra["imgs"]
                o["img"] = imgs[i]
                if o["img"] < 0:
                    on = False
                moved = True
            if "lattice" in o:
                # esagoni dell'onda dei colpi ("src": "ripple"): per fascia la fila la cui cella è
                # più vicina al fronte del cerchio
                la = o["lattice"]
                off = la["off"][o["band"]]
                pitch = la["pitch"]
                # verso del fronte (+1 verso destra): quello dell'onda; con "back" il contrario
                # (l'altro punto dove il cerchio taglia la fascia)
                wave = self.ripples[la["k"]] if la["k"] < len(self.ripples) else None
                side = -wave["dir"] if la.get("back") and wave else None
                s_dir = side or (wave["dir"] if wave else 0)
                best = None
                by = self.bands[o["band"]]["y"]
                for (rdy, rsh) in la["rows"]:
                    f = self.ripple_front(la["k"], o["band"], by + rdy + 10, side, la.get("shape") == "circle")
                    if not f:
                        continue
                    fxr = f[0]
                    roff = off + rsh
                    ci = roff + pitch * ((fxr - roff + pitch // 2) // pitch)
                    e = abs(ci - fxr)
                    if best is None or e < best[0]:
                        best = (e, fxr, f[1], rdy, rsh)
                if best is None:
                    on = False
                else:
                    _, fx, age, rdy, rsh = best
                    off += rsh
                    o["dyf"] = rdy * 256
                    dy_set = True
                    # "trail": l'esagono trail passi dietro al fronte (verso il centro del cerchio)
                    i = (fx - off + pitch // 2) // pitch + la.get("kk", 0) - la.get("trail", 0) * s_dir
                    c = off + pitch * i
                    o["xf"] = (c - w // 2) * 256
                    lv = age // la["step"]
                    if lv >= len(la["levels"]) or la["levels"][lv] < 0:
                        on = False
                    else:
                        o["img"] = la["levels"][lv]
                moved = True
            if "snow" in o:
                sn = o["snow"]
                glitch = o["band"] in self.gl_bands
                o["gl"] = glitch
                popup = self.bands[o["band"]].get("pop")
                if popup and not glitch:
                    # fascia a comparsa fuori dal guasto: spento, nessun lavoro; al primo frame del
                    # guasto sceglie subito x e immagine
                    o["snow_t"] = 0
                    on = False
                elif o["snow_t"] <= 0:
                    o["snow_t"] = sn["every"]
                    lo, hi = sn["lo"], sn["hi"]
                    o["xf"] = (lo + self.rnd(hi - lo + 1)) * 256
                    imgs = sn["gimgs"] if glitch else sn["imgs"]
                    o["img"] = imgs[self.rnd(len(imgs))]
                    if "dy" in sn:
                        a, b = sn["dy"]
                        o["dyf"] = (a + self.rnd(b - a + 1)) * 256
                if not (popup and not glitch):
                    o["snow_t"] -= 1
                if sn.get("strong") and not self.morphing:
                    on = False                   # solo nel guasto più forte del cambio di forma
                if self.morphing:
                    t = self.gl_t
                    mid = sc["glitch"]["morph_len"] // 2
                    if (t // 2) % 2 == 1 or mid - 2 <= t < mid + 2:
                        on = False
                moved = True
            if "follow" in o:
                f = o["follow"]
                tgt = by_id[f["obj"]]
                o["xf"] = tgt["xf"] + f["dx"] * 256
                if "ddy" in f:
                    o["dyf"] = tgt["dyf"] + f["ddy"] * 256
                    dy_set = True
                if tgt["wait"] > 0 or not tgt["on"]:
                    on = False
                moved = True
            if not moved:
                o["xf"] += o["vx"]
            if not dy_set and "vdy" in o:
                o["dyf"] += o["vdy"]
            if "dylim" in o:
                o["dyf"] = min(max(o["dyf"], o["dylim"][0] * 256), o["dylim"][1] * 256)
            if "wrap" in o:
                wr = o["wrap"]
                x = o["xf"] // 256
                hit_wrap = (o["vx"] < 0 and x < wr["lo"]) or (o["vx"] > 0 and x >= wr["hi"])
                if hit_wrap:
                    frac = o["xf"] & 255
                    o["xf"] = (wr["hi"] if o["vx"] < 0 else wr["lo"]) * 256 + frac
                    a, b = wr.get("delay", (0, 0))
                    o["wait"] = a + self.rnd(b - a + 1)
                    if "imgs" in wr:
                        o["img"] = self.rnd.pick(wr["imgs"])
                    if "dy" in wr:
                        a, b = wr["dy"]
                        o["dyf"] = (a + self.rnd(b - a + 1)) * 256
                    if o["wait"] > 0:
                        continue
            if "anim" in o:
                an = o["anim"]
                seq = an["imgs"]
                o["img"] = seq[((n + an.get("t", 0)) // an["period"]) % len(seq)]
            if "blink" in o:
                bl = o["blink"]
                if (n + bl.get("t", 0)) % bl["period"] >= bl["on"]:
                    on = False
            x = o["xf"] // 256
            o["vis"] = on and -w < x < FIELD_W
        self.frame += 1

    def visible(self) -> list[dict]:
        return [o for o in self.objs if o["vis"]]


def band_rows(b: dict) -> tuple[int, int]:
    return b["y"], b["y"] + span(b)


ICON_H = 9


def allocate(scene: dict, vis: list[dict], capsules: list[tuple[int, int, int]], icons: dict):
    """Sprite hardware per le celle visibili: ogni cella sta sempre sul suo sprite ("hw"). Cade solo
    se uno sprite del gioco (capsula o icona) usa lo stesso sprite a meno di GAP righe dalla fascia
    (una coppia a contatto conta come una fascia): il gioco dà alle capsule prima gli sprite 1 e 2,
    poi 5, 6, 7 (FakeGame.cap_hw), quindi con 3 o più sprite del gioco nelle righe cade prima la
    cella sul 5, poi quella sul 6. capsules: (x, y, sprite) nel campo; icons: {sprite: riga in
    alto}. Ritorna (assegnati: lista di (oggetto, sprite), persi: lista di oggetti)."""
    game = [(s, y, 21) for (_, y, s) in capsules] + [(s, iy, ICON_H) for s, iy in icons.items() if iy is not None]
    bands = scene["bands"]
    drop: dict[int, set[int]] = {}
    for bi, b in enumerate(bands):
        if b.get("contact"):
            drop[bi] = drop[bi - 1]
            continue
        y0, y1 = band_rows(b)
        if bi + 1 < len(bands) and bands[bi + 1].get("contact"):
            y1 = band_rows(bands[bi + 1])[1]
        drop[bi] = {s for (s, gy, gh) in game if s in HW3 and gy < y1 + GAP_ROWS and gy + gh + GAP_ROWS > y0}
    out, lost = [], []
    for o in sorted(vis, key=lambda o: (o["band"], -o["imp"], o["id"])):
        if o["xf"] // 256 < -24 or o["hw"] in drop[o["band"]]:
            lost.append(o)
        else:
            out.append((o, o["hw"]))
    return out, lost


# --------------------------------------------------------------------------------- campo finto

DIGITS = {
    "0": ["111", "101", "101", "101", "111"], "1": ["010", "110", "010", "010", "111"],
    "2": ["111", "001", "111", "100", "111"], "3": ["111", "001", "111", "001", "111"],
    "4": ["101", "101", "111", "001", "001"], "5": ["111", "100", "111", "001", "111"],
}


def char_layer(col: int) -> np.ndarray:
    """Caratteri del campo (davanti allo sfondo): HUD, punteggi, mezzeria. -1 = vuoto."""
    a = np.full((FIELD_H, FIELD_W), -1, dtype=np.int16)
    # mezzeria tratteggiata (colonne di caratteri 19-20, il tratto al centro)
    for y in range(FIELD_H):
        if y % 8 < 4:
            a[y, 159:161] = col
    # punteggi grandi (righe 8-31)

    def digit(ch: str, x0: int, y0: int) -> None:
        for r, row in enumerate(DIGITS[ch]):
            for c, v in enumerate(row):
                if v == "1":
                    a[y0 + r * 4: y0 + r * 4 + 4, x0 + c * 4: x0 + c * 4 + 4] = col
    digit("0", 89, 9)
    digit("3", 113, 9)
    digit("0", 185, 9)
    digit("5", 209, 9)
    # HUD: tre caselle punteggiate e la barra per parte
    for side in (0, 1):
        for k in range(3):
            x0 = 2 + 16 * k if side == 0 else FIELD_W - 14 - 16 * k
            for t in range(0, 12, 2):
                for (xx, yy) in ((x0 + t, 2), (x0 + t, 13), (x0, 2 + t), (x0 + 11, 2 + t)):
                    a[yy, xx] = LGREY
        x0 = 48 if side == 0 else FIELD_W - 80
        a[8, x0:x0 + 32] = LGREY
        a[12, x0:x0 + 32] = LGREY
    return a


def ship_sprite(name: str, col: int, mirror: bool) -> np.ndarray:
    """Astronave della racchetta (foglio dell'editor) come colori del C64, -1 trasparente."""
    im = Image.open(SHIPS / f"{name}.png")
    a = np.asarray(im).astype(np.int16)
    a = np.where(a == 16, 0, a)
    lut = np.array([-1, LGREY, col, WHITE], dtype=np.int16)
    out = lut[np.clip(a, 0, 3)]
    return out[:, ::-1] if mirror else out


CAPSULE = [
    "....XXXX....",
    "..XXXXXXXX..",
    ".XXX....XXX.",
    ".XX......XX.",
    "XX..XXXX..XX",
    "XX..XX.X..XX",
    "XX..XXXX..XX",
    "XX..XX....XX",
    ".XX.XX...XX.",
    ".XXX....XXX.",
    "..XXXXXXXX..",
    "....XXXX....",
]
ICON = ["XXXXXXXXX", "X.......X", "X.XXXXX.X", "X.X...X.X", "X.X.X.X.X", "X.X...X.X", "X.XXXXX.X",
        "X.......X", "XXXXXXXXX"]


@dataclass
class FakeGame:
    """Partita finta per le anteprime e la verifica: palla, racchette, capsule, icone."""
    rnd: PyRng
    left: str
    right: str
    lcol: int
    rcol: int
    script: bool = True          # tempi fissi (anteprime) o a caso (verifica)
    seconds: float = 10.0

    def __post_init__(self) -> None:
        self.bx, self.by = 150.0, 120.0
        self.vx, self.vy = 2.3, 1.25
        self.ly = self.ry = 100.0
        self.lsh = ship_sprite(self.left, self.lcol, False)
        self.rsh = ship_sprite(self.right, self.rcol, True)
        self.caps: list[dict] = []
        self.icons: set[int] = set()
        self.t = 0
        self.next_cap = 40
        self.icon_left = 0
        self.icon_next = 150
        if self.script:
            # capsula a 0,8 s verso sinistra, due icone da 4 a 7 s, seconda capsula a 6 s verso
            # destra, un'icona da 8,4 a 9,4 s
            self.plan_caps = [(40, -1, 128), (300, 1, 60)]
            self.plan_icons = [(200, 350, {1, 2}), (420, 470, {1})]

    def step(self) -> list[tuple[int, int]]:
        """Avanza di un frame; ritorna i colpi di racchetta (x, y) di questo frame."""
        hits = []
        self.bx += self.vx
        self.by += self.vy
        if self.by < 34 or self.by > 194:
            self.vy = -self.vy
            self.by = min(max(self.by, 34), 194)
        for side in (0, 1):
            py = self.ly if side == 0 else self.ry
            target = self.by + 2 + (8 if side else -6) * math.sin(self.t / 37.0)
            py += max(-1.8, min(1.8, (target - py) * 0.12))
            if side == 0:
                self.ly = py
            else:
                self.ry = py
        if self.bx < 26 and self.vx < 0:
            self.vx = -self.vx
            hits.append((26, int(self.by)))
        if self.bx > 290 and self.vx > 0:
            self.vx = -self.vx
            hits.append((290, int(self.by)))
        # capsule
        for c in self.caps:
            c["x"] += c["vx"]
            c["life"] -= 1
        self.caps = [c for c in self.caps if c["life"] > 0 and -24 < c["x"] < 320]
        if self.script:
            for (t0, d, y) in self.plan_caps:
                if self.t == t0:
                    self.caps.append({"x": 148.0, "y": y, "vx": 1.15 * d, "life": 135})
            self.icons = set()
            for (a, b, s) in self.plan_icons:
                if a <= self.t < b:
                    self.icons = set(s)
        else:
            self.next_cap -= 1
            if self.next_cap <= 0:
                self.next_cap = self.rnd.i(150, 260)
                for _ in range(1 if self.rnd.f() < 0.8 else 2):
                    self.caps.append({"x": 148.0, "y": self.rnd.i(30, 175),
                                      "vx": (1 if self.rnd.f() < 0.5 else -1) * (0.9 + 0.5 * self.rnd.f()),
                                      "life": 135})
            if self.icon_left > 0:
                self.icon_left -= 1
                if self.icon_left == 0:
                    self.icons = set()
            else:
                self.icon_next -= 1
                if self.icon_next <= 0:
                    self.icon_next = self.rnd.i(100, 600)
                    self.icon_left = self.rnd.i(100, 300)
                    r = self.rnd.f()
                    self.icons = {1} if r < 0.4 else ({2} if r < 0.8 else {1, 2})
        self.t += 1
        return hits

    def cap_hw(self) -> list[int]:
        """Sprite delle capsule, come nel motore SFONDO FERMO: ogni capsula prende il primo fra 1, 2,
        5, 6, 7 che nelle sue righe (più GAP) non usano già icone o capsule; al più cinque."""
        used = [(s, iy, ICON_H) for s, iy in self.icon_rows().items()]
        out = []
        for c in self.caps[:5]:
            s = next((s for s in (1, 2, 5, 6, 7)
                      if not any(s == us and c["y"] < uy + uh + GAP_ROWS and c["y"] + 21 + GAP_ROWS > uy
                                 for us, uy, uh in used)), None)
            if s is None:
                break
            used.append((s, c["y"], 21))
            out.append(s)
        return out

    def capsules(self) -> list[tuple[int, int, int]]:
        return [(int(c["x"]), c["y"], s) for c, s in zip(self.caps, self.cap_hw())]

    def icon_rows(self) -> dict[int, int]:
        """Icone accese: {sprite: riga in alto} (sopra la racchetta del suo lato)."""
        return {s: int(self.ly if s == 1 else self.ry) - 34 for s in self.icons}

    def sprites(self) -> list[tuple[int, int, int, np.ndarray, bool]]:
        """Sprite del gioco: (numero, x, y, colori -1/0-15, davanti ai caratteri)."""
        out = []
        ball = np.full((4, 4), WHITE, dtype=np.int16)
        out.append((0, int(self.bx) - 2, int(self.by) - 2, ball, True))
        h = self.lsh.shape[0]
        out.append((3, 4, int(self.ly) - h // 2, self.lsh, True))
        h = self.rsh.shape[0]
        out.append((4, FIELD_W - 28, int(self.ry) - h // 2, self.rsh, True))
        for c, s in zip(self.caps, self.cap_hw()):
            a = np.full((21, 24), -1, dtype=np.int16)
            for r, row in enumerate(CAPSULE):
                for k, ch in enumerate(row):
                    if ch == "X":
                        a[4 + r, 6 + k] = LGREEN
            out.append((s, int(c["x"]), c["y"], a, True))
        for s, iy in self.icon_rows().items():
            a = np.full((9, 9), -1, dtype=np.int16)
            for r, row in enumerate(ICON):
                for k, ch in enumerate(row):
                    if ch == "X":
                        a[r, k] = YELLOW
            out.append((s, 12 if s == 1 else FIELD_W - 21, iy, a, True))
        return out


def sprite_pixels(cellpx: np.ndarray, col: int) -> np.ndarray:
    """Una cella in colori del C64 (-1 trasparente), a pixel fini: ogni pixel di dato largo 2."""
    lut = np.array([-1, LGREY, col, WHITE], dtype=np.int16)
    return np.repeat(lut[cellpx], 2, axis=1)


def compose(sheet: Sheet, scene: dict, placed, game_sprites, chars: np.ndarray, color: int,
            frame: int = 0) -> np.ndarray:
    """Fotogramma 320x200 in colori del C64, con le priorità del VIC-II: fra sprite vince il numero
    più basso, poi i caratteri stanno davanti agli sprite di sfondo ($D01B) e dietro a quelli del
    gioco."""
    win = np.full((FIELD_H, FIELD_W), -1, dtype=np.int16)
    winbg = np.zeros((FIELD_H, FIELD_W), dtype=bool)
    num = np.full((FIELD_H, FIELD_W), 99, dtype=np.int16)
    layers = []
    for o, s in placed:
        b = scene["bands"][o["band"]]
        col = obj_color(scene, o, s, frame, color)
        px = sprite_pixels(sheet.cells[o["img"]], col)
        layers.append((s, o["xf"] // 256, b["y"] + (o["dyf"] >> 8), px, False))
    for (s, x, y, px, front) in game_sprites:
        layers.append((s, x, y, px, front))
    for (s, x, y, px, front) in layers:
        h, w = px.shape
        x0, y0 = max(x, 0), max(y, 0)
        x1, y1 = min(x + w, FIELD_W), min(y + h, FIELD_H)
        if x0 >= x1 or y0 >= y1:
            continue
        sub = px[y0 - y:y1 - y, x0 - x:x1 - x]
        m = (sub >= 0) & (num[y0:y1, x0:x1] > s)
        win[y0:y1, x0:x1][m] = sub[m]
        winbg[y0:y1, x0:x1][m] = not front
        num[y0:y1, x0:x1][m] = s
    out = np.where(chars >= 0, chars, 0)
    show = (win >= 0) & ~((winbg) & (chars >= 0))
    out = np.where(show, win, out)
    return out.astype(np.uint8)


# --------------------------------------------------------------------------------- disegni: ARCADE

def spread_points(rng: PyRng, n: int, mind: float, w: int = CW, h: int = CH, margin: int = 0):
    """n punti nella cella lontani almeno mind (in pixel dello schermo, x doppia)."""
    pts = []
    tries = 0
    while len(pts) < n and tries < 500:
        tries += 1
        x, y = rng.i(margin, w - 1 - margin), rng.i(0, h - 1)
        if all(math.hypot(2 * (x - a), y - b) >= mind for a, b in pts):
            pts.append((x, y))
    return pts


def arcade_cells(rng: PyRng, sh: Sheet, counts: tuple[int, int, int]):
    """I tre strati di stelle di ARCADE: lento, medio, veloce."""
    slow, mid, fast = [], [], []
    for i in range(counts[0]):
        c = cell()
        for x, y in spread_points(rng, rng.i(2, 4), 9.0):
            c[y, x] = OWN
        slow.append(sh.add(c, DGREY, f"lento {i}"))
    for i in range(counts[1]):
        c = cell()
        for j, (x, y) in enumerate(spread_points(rng, rng.i(2, 3), 10.0)):
            c[y, x] = G_ if (j % 2 == 0 and rng.f() < 0.5) else OWN
        mid.append(sh.add(c, GREY, f"medio {i}"))
    for i in range(counts[2]):
        c = cell()
        for j, (x, y) in enumerate(spread_points(rng, rng.i(1, 3), 12.0)):
            r = rng.f()
            if j == 0 and r < 0.45 and y < CH - 1:
                c[y, x] = c[y + 1, x] = G_ if rng.f() < 0.5 else W_
            else:
                c[y, x] = OWN if r < 0.7 else W_
        fast.append(sh.add(c, YELLOW, f"veloce {i}"))
    return slow, mid, fast


# --------------------------------------------------------------------------------- aiuti per i disegni

def star_tiles(rng: PyRng, sh: Sheet, n: int, col: int, counts=(1, 3), grey=0.25, white=0.1,
               big=0.0, name: str = "stelle") -> list[int]:
    """n pezzi di cielo con stelle sparse: colore proprio, qualcuna grigia o bianca."""
    out = []
    for i in range(n):
        c = cell()
        for x, y in spread_points(rng, rng.i(*counts), 9.0):
            r = rng.f()
            v = W_ if r < white else (G_ if r < white + grey else OWN)
            c[y, x] = v
            if rng.f() < big and y < CH - 1:
                c[y + 1, x] = v
        out.append(sh.add(c, col, f"{name} {i}"))
    return out


def lift_bottom(sh: Sheet, ids: list[int], last: int = CH - 3) -> None:
    """I pixel delle righe sotto `last` salgono di CH - 1 - last righe (se lì è vuoto, se no si
    perdono): le immagini finiscono alla riga `last`. Il motore conta le righe fra una fascia e la
    dopo dall'ultima riga piena delle immagini (anche di quelle della fascia dopo sullo stesso
    sprite): due righe vuote in fondo sono due righe in più per i gestori."""
    d = CH - 1 - last
    for i in set(ids):
        c = sh.cells[i]
        for v in range(last + 1, CH):
            for u in range(CW):
                if c[v, u] != T:
                    if c[v - d, u] == T:
                        c[v - d, u] = c[v, u]
                    c[v, u] = T


def dither(v: float, x: int, y: int) -> bool:
    return v > bayer(x, y)


def segs_path_xy(points: list[tuple[float, float, int]], frames: int) -> tuple[list[list[int]], list[int]]:
    """Percorso chiuso (x, dy, immagine) a punti equidistanti nel tempo: segmenti [n, vx, img] e la
    lista "segs_vdy" parallela. Il giro torna esattamente al punto di partenza (in x e in dy): se
    serve, un segmento finale di un frame con il resto."""
    n = len(points)
    base = frames // n
    segs, vdys = [], []
    ax = ay = 0
    x0, y0 = points[0][0], points[0][1]
    for i in range(n):
        nf = base + (1 if i < frames - base * n else 0)
        nx, ny = points[(i + 1) % n][0], points[(i + 1) % n][1]
        tx = round((nx - x0) * 256) if i < n - 1 else 0
        ty = round((ny - y0) * 256) if i < n - 1 else 0
        vx = (tx - ax) // nf if i == n - 1 else round((tx - ax) / nf)
        vy = (ty - ay) // nf if i == n - 1 else round((ty - ay) / nf)
        ax += vx * nf
        ay += vy * nf
        segs.append([nf, vx, points[i][2]])
        vdys.append(vy)
    if ax or ay:
        segs.append([1, -ax, -1])
        vdys.append(-ay)
    return segs, vdys


# --------------------------------------------------------------------------------- TITAN

# Il campo della versione PC (largo 426, alto 240): l'orbita della luna di TITAN ne prende i numeri
# (rust/game/src/backdrop.rs), con x per 0,75 e y per 200/240.
PC_WA, PC_H = 426.0, 240.0
TPC_Y0 = 158                 # prima riga della fascia alta; la bassa, a contatto, a TPC_Y0 + 21
TPC_MOON_ARC = (0.75, 2.25)  # tratto visibile dell'orbita della luna (radianti, 0 = a destra)


# --------------------------------------------------------------------------------- HAMMER

def rock_bumps(rng: PyRng, n: int) -> list[tuple[np.ndarray, float, float]]:
    """Gobbe e crateri di un asteroide: (direzione, ampiezza, larghezza), a coppie simmetriche
    per mezzo giro attorno all'asse verticale (così le pose coprono 180 gradi)."""
    out = []
    for _ in range(n):
        d = np.array([rng.f() - 0.5, (rng.f() - 0.5) * 0.8, rng.f() - 0.5])
        d /= np.linalg.norm(d)
        amp = (0.10 + 0.14 * rng.f()) * (1 if rng.f() < 0.6 else -0.8)
        wid = 0.35 + 0.4 * rng.f()
        out.append((d, amp, wid))
        out.append((np.array([-d[0], d[1], -d[2]]), amp, wid))
    return out


def rock_render(bumps, rx: float, ry: float, rz: float, yaw: float, wcells: int, seed: int) -> np.ndarray:
    """Asteroide a patata in 3D (ellissoide con gobbe e crateri), ruotato di yaw attorno a un asse
    un po' inclinato, visto di fronte e illuminato dalla stella a destra: il lato acceso pieno con i
    punti più accesi in grigio, la penombra a retino, il lato in ombra appena accennato. Tela larga
    wcells celle, il centro a metà."""
    W = CW * wcells
    can = np.zeros((CH, W), dtype=np.uint8)
    cx, cy = W, CH / 2.0                    # pixel dello schermo
    tilt = 0.35
    ct, st = math.cos(tilt), math.sin(tilt)
    cyw, syw = math.cos(yaw), math.sin(yaw)
    lv = np.array([0.78, -0.3, 0.55])
    lv /= np.linalg.norm(lv)
    zs = np.linspace(max(rx, rz) * 1.4, -max(rx, rz) * 1.4, 64)
    noise_rng = np.random.default_rng(seed)
    grain = noise_rng.random((CH, W))

    def field(p: np.ndarray) -> np.ndarray:
        """< 0 dentro. p: (..., 3) nel sistema della roccia."""
        q = p / np.array([rx, ry, rz])
        rad = np.linalg.norm(q, axis=-1)
        dirs = q / np.maximum(rad[..., None], 1e-6)
        r = np.ones(rad.shape)
        for d, amp, wid in bumps:
            dot = dirs @ d
            r += amp * np.exp(-((1 - dot) / (wid * 0.25)))
        return rad - r

    def to_rock(p: np.ndarray) -> np.ndarray:
        # dal mondo alla roccia: prima l'inclinazione (attorno a x), poi il giro (attorno a y)
        x, y, z = p[..., 0], p[..., 1], p[..., 2]
        y1, z1 = ct * y + st * z, -st * y + ct * z
        x2, z2 = cyw * x - syw * z1, syw * x + cyw * z1
        return np.stack([x2, y1, z2], axis=-1)
    for v in range(CH):
        for u in range(W):
            best = None
            for sxo in (0.5, 1.5):
                px, py = 2 * u + sxo - cx, v + 0.5 - cy
                pts = np.stack([np.full_like(zs, px), np.full_like(zs, py), zs], axis=-1)
                f = field(to_rock(pts))
                inside = np.nonzero(f < 0)[0]
                if not len(inside):
                    continue
                z = zs[inside[0]]
                p = np.array([px, py, z])
                e = 0.4
                g = np.array([field(to_rock(p + np.array(dd)))
                              for dd in ((e, 0, 0), (-e, 0, 0), (0, e, 0), (0, -e, 0), (0, 0, e), (0, 0, -e))])
                n = np.array([g[0] - g[1], g[2] - g[3], g[4] - g[5]])
                n /= max(1e-6, np.linalg.norm(n))
                if n[2] < 0:
                    n = -n
                li = float(n @ lv)
                if best is None or li > best[0]:
                    best = (li, n[2])
            if best is None:
                continue
            li, nz = best
            gr = grain[v, u]
            if li > 0.78 and nz < 0.55:
                can[v, u] = G_
            elif li > 0.42:
                can[v, u] = T if gr < 0.07 else OWN
            elif li > 0.18:
                can[v, u] = OWN if dither(0.55 + 0.3 * (gr - 0.5), u, v) else T
            elif li > 0.0:
                can[v, u] = OWN if gr < 0.16 else T
            elif li > -0.45:
                can[v, u] = OWN if gr < 0.07 else T
    return can



# --------------------------------------------------------------------------------- BLASTER

def in_poly(px: float, py: float, poly) -> bool:
    inside = False
    n = len(poly)
    for i in range(n):
        x1, y1 = poly[i]
        x2, y2 = poly[(i + 1) % n]
        if (y1 > py) != (y2 > py):
            xi = x1 + (py - y1) * (x2 - x1) / (y2 - y1)
            if px < xi:
                inside = not inside
    return inside


def line_px(a, b) -> list[tuple[int, int]]:
    (x0, y0), (x1, y1) = a, b
    n = int(max(abs(x1 - x0), abs(y1 - y0)) * 2) + 1
    return sorted({(int(math.floor(x0 + (x1 - x0) * t / n)), int(math.floor(y0 + (y1 - y0) * t / n)))
                   for t in range(n + 1)})


SHIP_TIP_ROWS = (10, 11)  # righe della luce rossa sulla punta della nave lontana (u = 0)


def blaster_stern_engine(can: np.ndarray, u_stern: int, y_top_stern: int, y_sep_stern: int,
                         dx_u: int, pulse: int, deck_val: int, bezel_val: int, wake_val: int,
                         far: bool) -> None:
    """Triangolino 3/4 del ponte poppiero, motore bianco a poppa (sempre acceso) e scia pulsante su
    4 livelli (0 = nessun pixel di coda, 1-3 = scia crescente): disegno V2."""
    w = can.shape[1]
    if not far:
        for k in range(dx_u):
            u = u_stern + k
            y_diag_bot = (y_sep_stern - 1) - k
            for y in range(y_top_stern, y_diag_bot + 1):
                can[y, u] = deck_val
        span_map = {
            6:  (u_stern + 2, u_stern + 2),
            7:  (u_stern + 1, u_stern + 2),
            8:  (u_stern + 0, u_stern + 2),
            9:  (u_stern + 0, u_stern + 2),
            10: (u_stern + 0, u_stern + 2),
            11: (u_stern + 0, u_stern + 2),
            12: (u_stern + 0, u_stern + 2),
            13: (u_stern + 0, u_stern + 1),
            14: (u_stern + 0, u_stern + 1),
            15: (u_stern + 0, u_stern + 0),
        }
        nozzle_spans = []
        for y, (ul, ur) in span_map.items():
            nozzle_spans.append((y, ul, ur))
            for u in range(ul, ur + 1):
                can[y, u] = bezel_val
        core_levels = (
            ((10, 1), (11, 1), (12, 0), (11, 0)),
            ((9, 1), (10, 1), (11, 1), (12, 1), (10, 0), (11, 0), (12, 0)),
            ((8, 1), (9, 1), (10, 1), (11, 1), (12, 1),
             (9, 0), (10, 0), (11, 0), (12, 0), (13, 0),
             (9, 2), (10, 2), (11, 2)),
            ((8, 1), (9, 1), (10, 1), (11, 1), (12, 1), (13, 1),
             (8, 0), (9, 0), (10, 0), (11, 0), (12, 0), (13, 0), (14, 0),
             (8, 2), (9, 2), (10, 2), (11, 2), (12, 2)),
        )
        for y, du in core_levels[pulse]:
            can[y, u_stern + du] = W_
        wake_len = (0, 2, 5, 8)[pulse]
        if wake_len > 0:
            for y, _ul, ur in nozzle_spans:
                is_edge = y in (6, 7, 14, 15)
                row_len = max(1, wake_len - (2 if is_edge else 0)) if not (is_edge and pulse == 1) else 0
                for d in range(1, row_len + 1):
                    u = ur + d
                    if u >= w:
                        break
                    frac = d / float(wake_len)
                    if frac <= 0.35:
                        can[y, u] = wake_val
                    elif frac <= 0.68:
                        if (y + u) % 2 == 0:
                            can[y, u] = wake_val
                    elif (y % 2 == 0) and ((u + y // 2) % 2 == 0):
                        can[y, u] = wake_val
    else:
        can[y_top_stern, u_stern] = deck_val
        can[y_top_stern + 1, u_stern] = deck_val
        can[y_top_stern, u_stern + 1] = deck_val
        span_map = {
            7:  (u_stern + 1, u_stern + 1),
            8:  (u_stern + 0, u_stern + 1),
            9:  (u_stern + 0, u_stern + 1),
            10: (u_stern + 0, u_stern + 1),
            11: (u_stern + 0, u_stern + 1),
            12: (u_stern + 0, u_stern + 0),
            13: (u_stern + 0, u_stern + 0),
        }
        nozzle_spans = []
        for y, (ul, ur) in span_map.items():
            nozzle_spans.append((y, ul, ur))
            for u in range(ul, ur + 1):
                can[y, u] = bezel_val
        core_levels = (
            ((9, 0), (10, 0)),
            ((9, 0), (10, 0), (11, 0), (9, 1)),
            ((8, 0), (9, 0), (10, 0), (11, 0), (9, 1), (10, 1)),
            ((8, 0), (9, 0), (10, 0), (11, 0), (8, 1), (9, 1), (10, 1), (11, 1)),
        )
        for y, du in core_levels[pulse]:
            can[y, u_stern + du] = W_
        wake_len = (0, 2, 3, 5)[pulse]
        if wake_len > 0:
            for y, _ul, ur in nozzle_spans:
                is_edge = y in (7, 13)
                if is_edge and pulse < 2:
                    continue
                row_len = max(1, wake_len - (2 if is_edge else 0))
                for d in range(1, row_len + 1):
                    u = ur + d
                    if u >= w:
                        break
                    frac = d / float(wake_len)
                    if frac <= 0.40:
                        can[y, u] = (bezel_val if (pulse >= 2 and d == 1 and not is_edge and bezel_val != wake_val)
                                     else wake_val)
                    elif frac <= 0.75:
                        if (y + u) % 2 == 0:
                            can[y, u] = wake_val
                    elif y % 2 == 0:
                        can[y, u] = wake_val


def blaster_near_ship() -> tuple[list[np.ndarray], list[np.ndarray]]:
    """Nave vicina V2 (3 sprite = 72x21, righe 4-15): prua e corpo grigio scuro 11 senza retino,
    ponte grigio chiaro 15 con riga d'ombra nera continua di 1 pixel, poppa/motore verde 5 su 4
    livelli della scia (0 = nessuna coda)."""
    l_u, dx_u = 24, 3

    def y_sep(du: int) -> int:
        return 11 - min(3, du // 5)

    def y_top(du: int) -> int:
        if du == 0:
            return 10
        if du == 1:
            return 9
        if du == 2:
            return 8
        if du < 8:
            return 7
        if du < 13:
            return 6
        if du < 18:
            return 5
        return 4

    def y_bot(du: int) -> int:
        return 12 + min(3, du // 5)

    base = np.zeros((CH, 3 * CW), dtype=np.uint8)
    for du in range(l_u):
        ys, yt, yb = y_sep(du), y_top(du), y_bot(du)
        for y in range(yt, ys):
            base[y, du] = G_
        if ys - yt >= 3 and du >= 4:
            base[yt, du] = OWN
        base[ys, du] = T
        for y in range(ys + 1, yb + 1):
            base[y, du] = OWN
    for du, wy in ((12, 7), (18, 6), (21, 5)):
        base[wy, du] = OWN
    for du, wy in ((7, 12), (11, 12), (14, 13), (17, 11), (19, 13), (21, 11)):
        base[wy, du] = G_

    front = [base[:, 0:CW].copy(), base[:, CW:2 * CW].copy()]
    stern = []
    for pulse in range(4):
        can = base.copy()
        blaster_stern_engine(
            can, u_stern=l_u, y_top_stern=y_top(l_u - 1), y_sep_stern=y_sep(l_u - 1),
            dx_u=dx_u, pulse=pulse, deck_val=G_, bezel_val=OWN, wake_val=OWN, far=False,
        )
        stern.append(can[:, 2 * CW:3 * CW].copy())
    return front, stern


def blaster_far_ship() -> tuple[list[np.ndarray], list[np.ndarray]]:
    """Nave lontana V2 (2 sprite = 48x21, righe 6-13): scafo grigio scuro 11 senza retino, ponte
    grigio chiaro 15 con riga nera di 1 pixel, poppa/motore su 4 livelli (0 = nessuna coda); la
    colonna u = 0 resta libera per lo sprite della luce rossa sulla punta."""
    u0, l_u, dx_u = 1, 16, 2

    def y_sep(du: int) -> int:
        return 11 if du < 4 else (10 if du < 8 else 9)

    def y_top(du: int) -> int:
        if du == 0:
            return 10
        if du == 1:
            return 9
        if du < 6:
            return 8
        if du < 10:
            return 7
        return 6

    def y_bot(du: int) -> int:
        return 12 if du < 8 else 13

    base = np.zeros((CH, 2 * CW), dtype=np.uint8)
    for du in range(l_u):
        u = u0 + du
        ys, yt, yb = y_sep(du), y_top(du), y_bot(du)
        for y in range(yt, ys):
            base[y, u] = G_
        if ys - yt >= 3 and du >= 6:
            base[yt, u] = OWN
        base[ys, u] = T
        for y in range(ys + 1, yb + 1):
            base[y, u] = OWN
    for du, wy in ((6, 11), (10, 11), (14, 11)):
        base[wy, u0 + du] = G_

    front = [base[:, 0:CW].copy()]
    stern = []
    for pulse in range(4):
        can = base.copy()
        blaster_stern_engine(
            can, u_stern=u0 + l_u, y_top_stern=y_top(l_u - 1), y_sep_stern=y_sep(l_u - 1),
            dx_u=dx_u, pulse=pulse, deck_val=G_, bezel_val=G_, wake_val=OWN, far=True,
        )
        stern.append(can[:, CW:2 * CW].copy())
    return front, stern


# --------------------------------------------------------------------------------- RUSH

def streak_cell(length: int, ang_deg: float, back: bool, row: float) -> np.ndarray:
    """Scia dritta lunga `length` pixel dello schermo, inclinata di ang_deg ("/" se back è falso,
    "\\" se vero), centrata nella cella alla riga row: estremi nel colore proprio, centro grigio
    (e bianco nelle lunghe)."""
    c = cell()
    a = math.radians(ang_deg)
    dx, dy = math.cos(a), -math.sin(a) if not back else math.sin(a)
    n = max(2, length * 3)
    for i in range(n + 1):
        t = i / n - 0.5
        x = 12 + t * length * dx
        y = row + t * length * dy
        u, v = int(x // 2), int(round(y))
        if not (0 <= u < CW and 0 <= v < CH):
            continue
        m = 1 - abs(t) * 2           # 1 al centro, 0 agli estremi
        if length >= 18 and m > 0.86:
            val = W_
        elif length >= 10 and m > 0.4:
            val = G_
        else:
            val = OWN
        if val > c[v, u] or c[v, u] == T:
            c[v, u] = max(c[v, u], val) if c[v, u] != OWN or val != G_ else val
    return c


# --------------------------------------------------------------------------------- GUARDIAN

HEX_PITCH = 16           # passo degli esagoni in una fila (pixel)
HEX_H = 17               # altezza di un esagono (righe)
HEX_ROW = 13             # passo fra due file che si incastrano (3/4 dell'altezza)


def hex_cell(level: int) -> np.ndarray:
    """Esagono a punta in su alto 17 righe e largo 14 pixel, in alto al centro della cella, con il
    contorno a linee e i livelli di energia: 0 contorno a puntini (il bordo che sfuma), 1 contorno
    pieno, 2 contorno e qualche punto dentro, 3 contorno e retino grigio rado, 4 contorno bianco e
    retino."""
    c = cell()
    x0, x1, xm = 5.0, 18.9, 12.0
    t = HEX_H / 4.0
    poly = [(xm, 0.0), (x1, t), (x1, HEX_H - 1 - t), (xm, HEX_H - 1.0), (x0, HEX_H - 1 - t), (x0, t)]
    # dentro
    for v in range(HEX_H):
        for u in range(CW):
            if not in_poly(2 * u + 1.0, v + 0.5, poly):
                continue
            if level == 2 and v % 4 == 2 and u % 3 == 1:
                c[v, u] = OWN
            elif level == 3 and (u + v) % 2 == 0 and v % 2 == 0:
                c[v, u] = G_
            elif level == 4 and (u + v) % 2 == 0:
                c[v, u] = OWN
    # contorno
    edge = set()
    for i in range(6):
        for (x, y) in line_px(poly[i], poly[(i + 1) % 6]):
            edge.add((min(CW - 1, max(0, x // 2)), min(HEX_H - 1, y)))
    for k, (u, v) in enumerate(sorted(edge, key=lambda p: (p[1], p[0]))):
        if level == 0 and (u + v) % 2:
            continue
        c[v, u] = W_ if level == 4 else OWN
    return c


# --------------------------------------------------------------------------------- scene a 3 celle (formato 2)
#
# Motore "sfondo fermo": in partita nessun pezzo dello sfondo si spegne. Le celle stanno solo sugli
# sprite 5, 6, 7 (dietro a palla, icone, racchette e capsule), al più 3 per fascia, ognuna sempre
# sullo stesso sprite ("hw"); con 3 o più sprite del gioco nelle righe di una fascia cade prima la
# cella sul 5, poi quella sul 6: sul 5 va la cella che si nota meno. X libera in tutto il campo.
# Scelte dell'utente: pixel fini dappertutto (niente espansione in X né in Y: meglio piccolo e
# dettagliato che grande e sgranato) e una sola scena per tema: su NTSC il tema usa un sottoinsieme
# fisso delle sue fasce (lo decide la misura del tempo), quindi il soggetto del tema sta nelle fasce
# che si tolgono per ultime, in basso dove si può (le fasce basse costano meno). Ogni tema dice
# cosa è fermo e cosa si muove (moves) e in che ordine togliere le fasce (drop). Una fascia che finisce oltre la riga 199 del campo (ARCADE e OMEGA: la 7, righe 182-202)
# non si può tenere su NTSC.

def pick_of(rng: PyRng):
    return lambda a: a[rng.i(0, len(a) - 1)]


def spread_x(rng: PyRng, n: int, lo: int = 0, hi: int = 296, mind: int = 60) -> list[int]:
    """n posizioni x a caso fra lo e hi, lontane fra loro quanto si può (almeno mind se ci stanno)."""
    xs: list[int] = []
    for _ in range(n):
        best, bx = -1, lo
        for _ in range(40):
            x = rng.i(lo, hi)
            d = min([abs(x - q) for q in xs] + [999])
            if d > best:
                best, bx = d, x
            if d >= mind and rng.f() < 0.3:
                break
        xs.append(bx)
    return xs


def theme3_arcade() -> Theme:
    rng = PyRng(7031)
    sh = Sheet()
    slow, mid, fast = arcade_cells(rng, sh, (12, 10, 10))
    # cinque fasce da 21 righe distribuite dalla riga 33 (sotto punteggi e caselle) alla 199, a 15-16
    # righe l'una dall'altra: niente nella fascia dei punteggi, e su PAL il tema costa due fasce meno
    # di quando ne aveva sette
    n = 5
    bands = [{"y": SCENE3_TOP + round(k * (FIELD_H - CH - SCENE3_TOP) / (n - 1)), "h": CH} for k in range(n)]
    pick = pick_of(rng)
    objs = []
    for b in range(len(bands)):
        # un pezzo di cielo per strato e per fascia: il veloce (giallo e bianco) sul 7, il medio sul
        # 6, il lento grigio scuro sul 5 (il primo che cade)
        objs += [obj3(b, 7, 30, rng.i(-24, 319), pick(fast), YELLOW, -92 + rng.i(-8, 8),
                      wrap={"lo": -24, "hi": 320, "delay": [0, 90], "imgs": fast}),
                 obj3(b, 6, 20, rng.i(-24, 319), pick(mid), GREY, -42 + rng.i(-4, 4),
                      wrap={"lo": -24, "hi": 320, "delay": [0, 120], "imgs": mid}),
                 obj3(b, 5, 10, rng.i(-24, 319), pick(slow), DGREY, -15,
                      wrap={"lo": -24, "hi": 320, "delay": [0, 160], "imgs": slow})]
    th = Theme("arcade", 0, YELLOW, sh, bands, number(objs),
               extra={"hwcol": {"5": DGREY, "6": GREY, "7": YELLOW}})
    th.notes = (
        "Stelle in tre strati che scorrono a sinistra: veloce bianco e giallo (sprite 7), medio grigio "
        "(6), lento grigio scuro (5), un pezzo di cielo per strato in ogni fascia.",
        "Rispetto a prima manca lo strato fermo (i due pezzi di cielo sugli sprite 1-2): 3 pezzi da 24 "
        "pixel per fascia invece di 5. Attese più corte al rientro, così ogni strato è quasi sempre in "
        "campo.")
    th.moves = ("niente", "i tre strati di stelle")
    th.drop = "dall'alto 0, 1, 2: le fasce sono uguali e ognuna sta in piedi da sola"
    th.ntsc = {str(k): ntsc_stack(bands, list(range(k))) for k in (5, 4, 3, 2)}
    th.ntsc_min = ("3: tre fasce dal basso (righe 127-199) danno ancora il cielo che scorre nella metà "
                   "bassa; con 2 il campo sopra la riga 150 resta vuoto")
    return th


SCENE3_TOP = 33              # prima riga sotto punteggi e caselle (righe 0-32): le fasce 1.. partono da qui


def grey_stars(rng: PyRng, sh: Sheet, n: int, col: int) -> list[int]:
    """Pezzi di cielo con stelle solo grigio chiaro e bianche (niente colore proprio): nella fascia
    dei punteggi non si confondono con le cifre, e vanno su qualsiasi sprite."""
    return star_tiles(rng, sh, n, col, counts=(1, 2), grey=0.85, white=0.15, name="stelle grigie")


def off_digits_x(rng: PyRng) -> list[int]:
    """Tre x per pezzi di cielo nella fascia dei punteggi tutti fuori dalle colonne delle cifre."""
    return [rng.i(0, SCORE_DIGITS[0][0] - 24), rng.i(SCORE_DIGITS[0][2] + 1, SCORE_DIGITS[1][0] - 24),
            rng.i(SCORE_DIGITS[1][2] + 1, 296)]


def omega3_glitch_cells(rng: PyRng, sh: Sheet) -> tuple[list[int], list[int]]:
    """Celle dei disturbi di OMEGA, come sul PC: fette di riga spostate (una riga chiara, grigia e
    bianca, con sotto una banda a retino rado nel colore della forma) e pixel sporchi (trattini nel
    colore della forma o bianchi). Quattro fette con tre fotogrammi ciascuna (la fetta salta di una
    riga e si rompe in punti diversi) e quattro celle di soli pixel sporchi."""
    slices = []
    for v_ in range(4):
        top, hgt = rng.i(2, 11), rng.i(2, 6)
        for f in range(3):
            c = cell()
            t = top + (0, 1, -1)[f]
            for u in range(CW):
                if rng.f() < 0.85:
                    c[t, u] = W_ if rng.f() < 0.3 else G_
                for v in range(t + 1, min(CH, t + 1 + hgt)):
                    if (u + v + f) % 2 == 0 and rng.f() < 0.55:
                        c[v, u] = OWN
            for _ in range(rng.i(1, 2)):
                v = rng.i(0, CH - 1)
                u0 = rng.i(0, CW - 3)
                col = W_ if rng.f() < 0.4 else OWN
                for u in range(u0, min(CW, u0 + rng.i(2, 5))):
                    c[v, u] = col
            slices.append(sh.add(c, PURPLE, f"disturbo fetta {v_} fotogramma {f}"))
    dirt = []
    for k in range(4):
        c = cell()
        for _ in range(rng.i(2, 4)):
            v = rng.i(0, CH - 2)
            u0 = rng.i(0, CW - 3)
            col = W_ if rng.f() < 0.5 else OWN
            for vv in range(v, v + rng.i(1, 2)):
                for u in range(u0, min(CW, u0 + rng.i(2, 6))):
                    c[vv, u] = col
        dirt.append(sh.add(c, PURPLE, f"disturbo pixel sporchi {k}"))
    return slices, dirt


def theme3_omega() -> Theme:
    rng = PyRng(7841)
    sh = Sheet()
    slices, dirt = omega3_glitch_cells(rng, sh)
    # fette e pixel sporchi fino alla riga 18: 7 righe sopra le stelle della fascia 2
    lift_bottom(sh, slices + dirt)
    stars = grey_stars(rng, sh, 6, PURPLE)
    # due fasce di stelle ferme (le sole accese a riposo) e due fasce "a comparsa" per i disturbi,
    # spente a riposo, nella metà bassa; le fasce hanno span perché stelle e fette stiano ad altezze
    # diverse. Righe 0-32 vuote: niente sopra i punteggi.
    spans = [40, 34, 34, 44]
    bands = stack(spans, top=SCENE3_TOP)
    assert bands[-1]["y"] + spans[-1] == FIELD_H
    bands[1]["pop"] = 1
    bands[3]["pop"] = 1
    objs = []
    for b in range(len(bands)):
        if b in (0, 2):
            xs = spread_x(rng, 3, 0, 296)
            dys = sorted(rng.i(0, spans[b] - CH) for _ in range(3))
            for k, (hw, imp) in enumerate(((7, 30), (6, 20), (5, 10))):
                objs.append(obj3(b, hw, imp, xs[k], stars[3 * (b // 2) + k], THEME_COL, dy=dys[k]))
            continue
        # fetta di due celle affiancate (sul 7 e sul 6, che la segue a 24 pixel) in un punto a caso
        # della fascia; nel cambio di forma anche i pixel sporchi sul 5, altrove
        fall = spans[b] - CH
        if b == 1:
            fall -= 2                    # la fetta resta 7 righe sopra le stelle della fascia 2
        sn = {"lo": 0, "hi": 272, "imgs": slices, "gimgs": slices, "every": 2, "dy": [0, fall]}
        lead = len(objs)
        objs.append(obj3(b, 7, 30, 100, slices[0], THEME_COL, snow=dict(sn)))
        objs.append(obj3(b, 6, 20, 124, slices[1], THEME_COL, snow=dict(sn),
                         follow={"obj": lead, "dx": 24, "ddy": 0}))
        objs.append(obj3(b, 5, 10, 200, dirt[0], THEME_COL,
                         snow={"lo": 0, "hi": 296, "imgs": dirt, "gimgs": dirt, "every": 3, "dy": [0, fall],
                               "strong": 1}))
    th = Theme("omega", 7, PURPLE, sh, bands, number(objs),
               extra={"hwcol": {k: THEME_COL for k in ("5", "6", "7")},
                      "glitch": {"every": [75, 275], "len": [4, 16], "bands": 1, "morph_len": 22,
                                 "morph_bands": 2, "colors": [GREEN, RED, CYAN, ORANGE, LBLUE, YELLOW, PURPLE]}})
    th.events = {"still": 203, "morph": [(200, GREEN), (400, RED)]}
    th.seed = 0x5A18                     # con questo seme l'anteprima di 10 s ha tre disturbi oltre ai due cambi
    th.notes = (
        "A riposo solo stelle ferme, grigie e bianche (due fasce, sei pezzi di cielo ad altezze "
        "diverse). Ogni 1,5-5,5 s un disturbo breve (4-16 frame) come sul PC: in una delle due fasce "
        "a comparsa (righe 78-111 e 156-199) una fetta di riga spostata larga 48 pixel, nel colore "
        "della forma di OMEGA, che salta e si rompe ogni 2 frame. Al cambio di forma (qui a 4 s in "
        "verde e a 8 s in rosso) un disturbo più forte in tutte e due le fasce, con i pixel sporchi, "
        "che sfarfalla e a metà si spegne; poi tutto prende il colore nuovo.",
        "Niente più neve continua (scelta dell'utente): a riposo si accendono solo le due fasce delle "
        "stelle, le fasce dei disturbi restano spente (nessuna cella). Un disturbo accende 2 celle in "
        "una fascia; il cambio di forma 3 celle in due fasce per 22 frame. Le fette sono di 48 pixel, "
        "non righe intere.")
    th.moves = ("le stelle", "i disturbi (a comparsa) e il cambio di colore")
    th.drop = ("le fasce a comparsa (1 e 3) a riposo non costano; delle stelle si toglie prima la 0, poi la 2. "
               "Righe 0-32 vuote")
    th.ntsc = {"4": ntsc_stack(bands, [0, 1, 2, 3]), "3": ntsc_stack(bands, [1, 2, 3]),
               "2": ntsc_stack(bands, [2, 3])}
    th.ntsc_min = ("3: a riposo una fascia di stelle (righe 117-150), i disturbi nelle due fasce a "
                   "comparsa; con 4 anche le stelle in alto. Il tema più leggero a riposo dopo GUARDIAN")
    return th


# Coppia di fasce a contatto (una per tema, mai fra le prime due fasce; "contact_bands" nel json):
# le righe 16-20 del pezzo di sotto ripetono quelle del pezzo di sopra, quindi sullo schermo le
# ultime 5 righe della coppia sono uguali alle righe 16-20. Rende solo con un oggetto tagliato dal
# fondo del campo e con la stessa sezione in quelle due strisce: il pianeta di TITAN, con
# l'equatore a metà fra le due. Un asteroide, il nucleo di una galassia o una nave a metà campo
# avrebbero il fondo uguale a una fetta del mezzo (e i pezzi della coppia devono stare fermi):
# gli altri temi non la usano.

def thr_fine(u: int, v: int) -> float:
    """Soglie del retino per i pixel fini (2x1): 2x2 di Bayer sfalsato di una colonna ogni due
    righe (niente colonne di punti allineate come con il 4x4), 50% a scacchi."""
    b2 = ((0, 2), (3, 1))
    return (b2[v % 2][(u + v // 2) % 2] + 0.5) / 4


def stars3(rng: PyRng, band: int, stars: list[int], col: int, n: int = 3, vx=(0, 0, 0),
           dyr: int = 0, hws=(7, 6, 5), imps=(30, 20, 10), xs: list[int] | None = None,
           dymax: int | None = None) -> list[dict]:
    """Pezzi di cielo di una fascia a 3 celle sugli sprite hws: fermi (vx 0) o alla deriva verso
    sinistra con il rientro da destra; con dyr a un'altezza a caso 0..dyr, al più dymax (la stessa
    estrazione: le altre stelle non cambiano)."""
    dymax = dyr if dymax is None else dymax
    xs = xs or spread_x(rng, n, 0, 296)
    out = []
    for k in range(n):
        o = obj3(band, hws[k], imps[k], xs[k], stars[rng.i(0, len(stars) - 1)], col, vx[k])
        if vx[k]:
            o["wrap"] = {"lo": -24, "hi": 320, "delay": [0, 200], "imgs": stars}
        if dyr > 0:
            o["dy"] = min(rng.i(0, dyr), dymax)
            if vx[k]:
                o["wrap"]["dy"] = [0, dymax]
        out.append(o)
    return out


# TITAN: la versione 2c del confronto (local/c64-backdrops/scene3/titan_confronto.html), scelta
# dall'utente: sfera vera a pixel fini abbassata, che affonda sotto il bordo del campo, luce di lato
# (falce larga a sinistra). Tre pezzi da 24 pixel da x 98, fermi, sulla coppia a contatto 158-178 e
# 179-199: l'equatore alla riga 186,5 cade a metà fra le righe ripetute (174-178 e 195-199), dove il
# cerchio ha la stessa larghezza sopra e sotto.
T3_R, T3_EQ, T3_CX, T3_X0 = 28.5, 186.5, 134.0, 98   # raggio (righe), equatore, centro, primo pixel
PAL_ASPECT = 0.936                                   # larghezza di un pixel PAL / altezza
T3_LIGHT, T3_GAIN = (-0.95, -0.25, 0.18), 1.5         # luce di lato (2c)


def titan3_belt(ay: float) -> float:
    """Bande per latitudine (|ny|), uguali nei due emisferi: le cinture più scure. Quella fra 0,26 e
    0,44 copre le righe ripetute della coppia (174-178 e 195-199)."""
    if 0.26 <= ay <= 0.44:
        return 0.42
    if 0.62 <= ay <= 0.74:
        return 0.55
    if ay < 0.07:
        return 0.75
    return 1.0


def titan3_sphere() -> np.ndarray:
    """La sfera nei 42 x 36 pixel di dato dei tre pezzi (righe 158-199, colonne da T3_X0): cerchio
    esatto con le proporzioni PAL, luce di Lambert per le bande, retino fine a 5 livelli, nessun
    contorno (scelta dell'utente: la sfera sfuma nel nero). Le righe 16-20 dei due blocchi hanno la semilarghezza media dei due
    cerchi (lo scarto si divide fra sopra e sotto) e sono uguali."""
    lv = np.array(T3_LIGHT, dtype=float)
    lv /= np.linalg.norm(lv)
    rows, cols = 42, 36
    y0 = TPC_Y0

    def inside(sx: float, sy: float) -> bool:
        nx, ny = (sx - T3_CX) * PAL_ASPECT / T3_R, (sy - T3_EQ) / T3_R
        return nx * nx + ny * ny <= 1.0
    ins = np.zeros((rows, cols), dtype=bool)
    lum = np.zeros((rows, cols))
    for v in range(rows):
        for u in range(cols):
            ins[v, u] = sum(inside(T3_X0 + 2 * u + a, y0 + v + b) for a in (0.5, 1.5) for b in (0.25, 0.75)) >= 2
            nx = (T3_X0 + 2 * u + 1.0 - T3_CX) * PAL_ASPECT / T3_R
            ny = (y0 + v + 0.5 - T3_EQ) / T3_R
            q = 1 - nx * nx - ny * ny
            if q <= 0:
                d = math.sqrt(nx * nx + ny * ny + 1e-9)
                nx, ny, q = nx / d, ny / d, 0.0
            nz = math.sqrt(q)
            lam = max(0.0, nx * lv[0] + ny * lv[1] + nz * lv[2])
            lum[v, u] = (0.06 + 0.94 * lam) * titan3_belt(abs(ny)) * (0.35 + 0.65 * nz ** 0.5) * T3_GAIN
    c0 = CONTACT_ROWS[0]
    for k in range(len(CONTACT_ROWS)):
        hw = []
        for v in (c0 + k, 21 + c0 + k):
            dy = (y0 + v + 0.5 - T3_EQ) / T3_R
            hw.append(T3_R / PAL_ASPECT * math.sqrt(max(0.0, 1 - dy * dy)))
        h = sum(hw) / 2
        m = np.array([abs(T3_X0 + 2 * u + 1.0 - T3_CX) <= h for u in range(cols)])
        ins[c0 + k] = m
        ins[21 + c0 + k] = m
    can = np.zeros((rows, cols), dtype=np.uint8)
    for v in range(rows):
        for u in range(cols):
            if not ins[v, u]:
                continue
            t = round(min(1.0, lum[v, u]) * 4) / 4
            if t > thr_fine(u, v):
                can[v, u] = OWN
    can[21 + c0:42] = can[c0:21]
    return can


def theme3_titan() -> Theme:
    rng = PyRng(7132)
    sh = Sheet()
    col = BROWN
    # fasce: quattro di cielo, quella della luna fino alla riga 152, la coppia del pianeta
    # Righe fra le fasce come le conta il motore (dall'ultima riga piena delle immagini, comprese
    # quelle della fascia dopo sullo stesso sprite): stelle fino alla riga 18 (lift_bottom), 7 righe
    # fra le fasce di cielo e 9 sopra la fascia 2; la fascia della luna finisce alla riga 150, 7
    # righe sopra il pianeta, che arriva all'ultima riga delle sue immagini
    sky = [{"y": y, "h": 21} for y in (0, 26, 54, 80)]
    ymoon = 106
    mspan = TPC_Y0 - 7 - ymoon
    bands = sky + [{"y": ymoon, "h": 21, "span": mspan}, {"y": TPC_Y0, "h": 21},
                   {"y": TPC_Y0 + 21, "h": 21, "contact": 1}]
    bm, bu, bl = 4, 5, 6
    can = titan3_sphere()
    up, lo = [], []
    for p in range(3):
        c = cell()
        c[:, :] = can[0:21, 12 * p:12 * p + 12]
        up.append(sh.add(c, col, f"pianeta alto {p}"))
    for p in range(3):
        c = cell()
        c[:, :] = can[21:42, 12 * p:12 * p + 12]
        lo.append(sh.add(c, col, f"pianeta basso {p}"))
    # luna: disco di 3 x 5 pixel di dato, grigio chiaro dalla parte della luce, marrone dall'altra
    c = cell()
    for v, line in enumerate([".G.", "GgO", "gOO", "OOO", ".O."]):
        for u, ch in enumerate(line):
            if ch == "G" or (ch == "g" and (u + v) % 2 == 0):
                c[14 + v, 4 + u] = G_
            elif ch in "Og":
                c[14 + v, 4 + u] = OWN
    moon = sh.add(c, col, "luna")
    stars = star_tiles(rng, sh, NBLK - len(sh.cells), col, counts=(1, 3), grey=0.55, white=0.08)
    lift_bottom(sh, stars)
    objs = []
    # cielo: sul 7 e sul 6 stelle che vanno alla deriva piano verso sinistra (due velocità: due
    # distanze), sul 5 stelle ferme
    for b in range(4):
        objs += stars3(rng, b, stars, col, vx=(-10, -5, 0))
    # fascia della luna: la luna sul 7 (l'orbita del PC, visibile solo per il tratto davanti), stelle
    # sul 6 (alla deriva) e sul 5 (ferma) ad altezze a caso
    period = round(2 * math.pi / 0.18 * FPS)
    cxm = PC_WA * 0.42 * 0.75
    pts = []
    for i in range(50):
        a = 2 * math.pi * i / 50
        x = cxm + math.cos(a) * 300 * 0.75 - 11
        y = (150 + 22 * math.sin(a)) * FIELD_H / PC_H - ymoon - 16
        pts.append((max(-20.0, min(300.0, x)), max(0.0, min(mspan - 21.0, y)), moon))
    segs, svdy = segs_path_xy(pts, period)
    f_on, f_off = (round(a / (2 * math.pi) * period) for a in TPC_MOON_ARC)
    objs.append(obj3(bm, 7, 30, round(pts[0][0]), moon, col, dy=round(pts[0][1]), segs=segs,
                     segs_vdy=svdy, seg=0, segt=0,
                     blink={"period": period, "on": f_off - f_on, "t": (period - f_on) % period}))
    objs += stars3(rng, bm, stars, col, n=2, vx=(-5, 0), dyr=mspan - 21, hws=(6, 5), imps=(20, 10))
    # pianeta: il pezzo al centro sul 7, quello acceso a sinistra sul 6, quello in ombra a destra
    # sul 5 (il primo che cade: lì la sfera è già quasi nera)
    hws, imps = (6, 7, 5), (20, 30, 10)
    first = len(objs)
    for p in range(3):
        objs.append(obj3(bu, hws[p], imps[p], T3_X0 + 24 * p, up[p], col))
    for p in range(3):
        objs.append(obj3(bl, hws[p], imps[p], T3_X0 + 24 * p, lo[p], col, pair=first + p))
    th = Theme("titan", 1, ORANGE, sh, bands, number(objs),
               extra={"hwcol": {k: col for k in ("5", "6", "7")}})
    th.events = {"still": 160}
    th.notes = (
        "Pianeta marrone a pixel fini (versione 2c del confronto): sfera vera di 61 pixel con le "
        "proporzioni PAL che affonda sotto il bordo del campo, equatore alla riga 186,5, luce di lato "
        "(falce larga a sinistra), bande per latitudine a 5 livelli di retino; tre pezzi fermi da x 98 "
        "sulla coppia a contatto 158-178 e 179-199. Niente contorno: la sfera sfuma nel nero. Luna piccola sull'orbita del PC, stelle marroni e grigie.",
        "Pianeta da 72 pixel invece della cupola di 240 a pixel 4x1, e fermo (niente bande che "
        "scorrono): il foglio ha posto per 25 pezzi di cielo. Le righe 195-199 ripetono la 174-178 "
        "(scarto di larghezza del cerchio al più 2,5 pixel).")
    th.moves = ("il pianeta", "la luna, le stelle del 6 e del 7 (alla deriva verso sinistra, piano)")
    th.drop = ("0, 2, 1, 3 (il cielo), poi 4 (la luna); la coppia 5-6 del pianeta resta per ultima e va "
               "tenuta o tolta intera")
    fixed = {bu: TPC_Y0, bl: TPC_Y0 + 21}
    # su NTSC le fasce stanno dove stavano con il cielo ogni 26 righe e la fascia della luna da 49
    # (da 104 a 152): le y si calcolano con quell'altezza
    nb = [dict(b, span=TPC_Y0 - GAP_ROWS - 104) if k == bm else b for k, b in enumerate(bands)]
    th.ntsc = {"5": ntsc_stack(nb, [2, 3, bm, bu, bl], fixed), "4": ntsc_stack(nb, [3, bm, bu, bl], fixed),
               "3": ntsc_stack(nb, [bm, bu, bl], fixed), "2": ntsc_stack(nb, [bu, bl], fixed)}
    th.ntsc_min = ("3: pianeta e luna (la fascia della luna è alta 49 righe, sopra la coppia); con 2 resta "
                   "il pianeta da solo, fermo, e nella scena non si muove più niente")
    return th


def theme3_hammer() -> Theme:
    rng = PyRng(7232)
    sh = Sheet()
    # fasce: tre da 21 righe in alto, poi più alte perché gli asteroidi scendano piano; l'ultima
    # finisce alla riga 199 (tutte possibili anche su NTSC). Niente alone della stella nell'angolo
    # in alto a destra (tolto su richiesta dell'utente): la luce rossa da destra resta sugli asteroidi.
    # Fascia 0 (righe 0-20, punteggi e caselle): solo stelle grigie ferme fuori dalle cifre; nessun
    # asteroide passa nelle righe 0-32 (scelta dell'utente): le altre fasce partono dalla riga 33.
    # Gli asteroidi grandi riempiono le 21 righe delle immagini e il motore conta le righe fra le
    # fasce anche da quelle della fascia dopo sullo stesso sprite: fasce 4 e 5 da 24 righe e 6 da
    # 25 (gli asteroidi scendono di 3 e 4 righe), 7 righe come le conta il motore sopra le fasce 4,
    # 5 e 6; l'ultima finisce alla riga 199. (Il tema del motore vuole dylim = [0, span - 21].)
    spans = [21, 21, 21, 21, 24, 24, 25]
    bands = [{"y": y, "h": 21} for y in (0, 33, 59, 85, 113, 144, 175)]
    for b, sp in zip(bands, spans):
        if sp != CH:
            b["span"] = sp
    assert bands[-1]["y"] + spans[-1] <= FIELD_H
    # asteroidi in 3D che ruotano, a pixel fini: grandi di due sprite (48 x 19), medi, piccoli; le
    # celle dell'alone sono andate in pose di rotazione in più (medi 9, piccoli 6)
    big_bumps = rock_bumps(rng, 5)
    big = []
    for k in range(5):
        can = rock_render(big_bumps, 19.0, 9.4, 13.0, math.pi * k / 5, 2, 11)
        ids = []
        for p in range(2):
            c = cell()
            c[:, :] = can[:, 12 * p:12 * p + 12]
            ids.append(sh.add(c, RED, f"asteroide grande {k} pezzo {p}"))
        big.append(ids)
    med = [sh.add(rock_render(rock_bumps(PyRng(41), 4), 9.5, 7.0, 8.0, math.pi * k / 9, 1, 12), RED,
                  f"asteroide medio {k}") for k in range(9)]
    small = [sh.add(rock_render(rock_bumps(PyRng(43), 3), 5.6, 4.4, 5.0, math.pi * k / 6, 1, 13), RED,
                     f"asteroide piccolo {k}") for k in range(6)]
    grey = grey_stars(rng, sh, 3, RED)
    stars = star_tiles(rng, sh, NBLK - len(sh.cells), RED, counts=(2, 3), grey=0.3, white=0.05)
    objs: list[dict] = []

    def rock(b: int, kind: str, x0: int, hw: int, imp: int, hw2: int = 0, imp2: int = 0) -> None:
        fall = spans[b] - CH
        vx = {"grande": -rng.i(13, 18), "medio": -rng.i(24, 34), "piccolo": -rng.i(38, 55)}[kind]
        frames = (FIELD_W + 24 + (48 if kind == "grande" else 24)) * 256 // -vx
        dy0 = rng.i(0, min(3, fall))
        mv = {"dy": dy0}
        if fall > 0:
            mv.update(vdy=max(1, (fall - dy0) * 256 // frames), dylim=[0, fall])
        per = {"grande": 170, "medio": 80, "piccolo": 55}[kind] + rng.i(-10, 10)
        wrap = {"lo": -48 if kind == "grande" else -24, "hi": 320, "delay": [60, 500], "dy": [0, min(3, fall)]}
        rev = rng.f() < 0.5
        t0 = rng.i(0, 999)
        if kind == "grande":
            seqs = [[big[k][p] for k in range(5)] for p in range(2)]
            if rev:
                seqs = [s[::-1] for s in seqs]
            lead = len(objs)
            objs.append(obj3(b, hw, imp, x0, seqs[0][0], RED, vx, wrap=wrap,
                             anim={"imgs": seqs[0], "period": per, "t": t0}, **mv))
            objs.append(obj3(b, hw2, imp2, x0 + 24, seqs[1][0], RED, dy=dy0, follow={"obj": lead, "dx": 24, "ddy": 0},
                             anim={"imgs": seqs[1], "period": per, "t": t0}))
        else:
            seq = list(med if kind == "medio" else small)
            if rev:
                seq = seq[::-1]
            objs.append(obj3(b, hw, imp, x0, seq[0], RED, vx, wrap=wrap,
                             anim={"imgs": seq, "period": per, "t": t0}, **mv))

    def star(b: int, hw: int, imp: int, lo: int = 0, hi: int = 296) -> None:
        o = obj3(b, hw, imp, rng.i(lo, hi), stars[rng.i(0, len(stars) - 1)], RED)
        if spans[b] > CH:
            o["dy"] = rng.i(0, spans[b] - CH)
        objs.append(o)
    # in alto stelle grigie ferme fuori dalle cifre, poi asteroidi piccoli e medi con qualche stella
    # ferma; più in basso gli asteroidi grandi (fasce 4 e 6, che si tolgono per ultime) e i medi, due
    # nella fascia 5
    for (hw, imp), x, img in zip(((7, 30), (6, 20), (5, 10)), off_digits_x(rng), grey):
        objs.append(obj3(0, hw, imp, x, img, RED))
    rock(1, "piccolo", 60, 7, 30)
    rock(1, "medio", 240, 6, 20)
    star(1, 5, 10)
    rock(2, "medio", 150, 7, 30)
    rock(2, "piccolo", 290, 6, 20)
    star(2, 5, 10)
    rock(3, "medio", 60, 7, 30)
    rock(3, "piccolo", 230, 6, 20)
    star(3, 5, 10)
    rock(4, "grande", 120, 7, 30, 6, 25)
    rock(4, "piccolo", 280, 5, 10)
    rock(5, "medio", 210, 7, 30)
    rock(5, "medio", 40, 6, 20)
    rock(5, "piccolo", 130, 5, 10)
    rock(6, "grande", 250, 7, 30, 6, 25)
    rock(6, "medio", 20, 5, 10)
    th = Theme("hammer", 2, RED, sh, bands, number(objs),
               extra={"hwcol": {k: RED for k in ("5", "6", "7")}})
    th.events = {"still": 200}
    th.notes = (
        "Asteroidi in 3D a pixel fini che ruotano su se stessi e vanno alla deriva verso sinistra, "
        "scendendo piano nelle fasce più alte di 21 righe: due grandi da 48 x 19 pixel (due sprite, "
        "fasce 4 e 6), nove medi (due nella fascia 5) e piccoli, illuminati di rosso da fuori schermo "
        "a destra; qualche stella ferma. Nella fascia dei punteggi (righe 0-32) nessun asteroide, "
        "neanche di passaggio: solo tre stelle grigie ferme fuori dalle cifre; gli asteroidi stanno "
        "dalla riga 33 in giù.",
        "Niente più alone della stella nell'angolo in alto a destra (tolto su richiesta dell'utente): "
        "le sue celle sono andate in pose di rotazione (medi 9 per mezzo giro, piccoli 6). Gli "
        "asteroidi grandi non sono sulla coppia a contatto: le ultime 5 righe della coppia ripetono la "
        "fetta di mezzo e i pezzi devono stare fermi (vedi il commento nello strumento).")
    th.moves = ("le stelle", "tutti gli asteroidi (deriva, discesa lenta, rotazione)")
    th.drop = "0 (solo stelle grigie), 1, 2, 3, 5, poi 4 e 6 (gli asteroidi grandi)"
    # su NTSC le fasce stanno dove stavano con le fasce 4-6 da 26 righe: le y si calcolano con
    # quell'altezza, e le righe tolte su PAL diventano tolleranza anche lì
    nb = [dict(b, span=26) if k in (4, 5, 6) else b for k, b in enumerate(bands)]
    th.ntsc = {"5": ntsc_stack(nb, [2, 3, 4, 5, 6]), "4": ntsc_stack(nb, [3, 4, 5, 6]),
               "3": ntsc_stack(nb, [4, 5, 6]), "2": ntsc_stack(nb, [4, 6])}
    th.ntsc_min = ("3: i due asteroidi grandi e i tre medi della fascia 5 nella metà bassa; con 2 restano "
                   "solo i due grandi")
    return th


TWIST3_GAL_BAND = 1          # fascia della galassia: la prima sotto punteggi e caselle
TWIST3_GAL_Y = 37            # sua riga: le cifre finiscono alla 32, righe 33-36 nere di distacco
TWIST3_GAL_X = 204           # primo pixel dei tre pezzi (204-275: lontano dalla racchetta)


TWIST3_GAL = dict(R=34.0, flat=0.35, tilt=-4.0, wind=3.2, n=1600)


def twist3_galaxy(rng: PyRng, poses: int, R: float, flat: float, tilt: float, wind: float, n: int) -> list[np.ndarray]:
    """Galassia a spirale a pixel fini nei 21 x 36 pixel di dato di tre pezzi, vista di sbieco:
    raggio R (pixel dello schermo), schiacciata di flat, inclinata di tilt gradi, due bracci che fanno
    wind radianti dal centro al bordo; una tela per posa (mezzo giro in poses pose). Nucleo bianco
    e grigio, bracci grigi dove sono più fitti, viola a retino fine dove si diradano."""
    W, H = 36, CH
    t = math.radians(tilt)
    ct, st = math.cos(t), math.sin(t)
    parts = []
    for i in range(n):
        r = 1.5 + rng.f() ** 0.8 * R
        arm = 0.0 if i % 2 == 0 else math.pi
        th0 = arm + r / R * wind + (rng.f() - 0.5) * (0.3 + r / R * 0.5)
        parts.append((r, th0, 0.45 + rng.f() * 0.55))
    gx, gy = W, H / 2.0                    # centro in pixel dello schermo dalla sinistra della tela
    out = []
    for k in range(poses):
        acc = np.zeros((H, W))
        rot = k * math.pi / poses
        for r, th0, br in parts:
            a = th0 + rot
            xa, ya = math.cos(a) * r, math.sin(a) * r * flat
            sx, sy = gx + xa * ct - ya * st, gy + xa * st + ya * ct
            u, v = int(sx // 2), int(sy)
            if 0 <= u < W and 0 <= v < H:
                acc[v, u] += br * (1.25 - 0.6 * r / R)
        can = np.zeros((H, W), dtype=np.uint8)
        for v in range(H):
            for u in range(W):
                px, py = 2 * u + 1 - gx, v + 0.5 - gy
                qx, qy = px * ct + py * st, -px * st + py * ct
                core = math.exp(-((qx / 5.0) ** 2 + (qy / 2.2) ** 2))
                disc = math.exp(-((qx / (0.6 * R)) ** 2 + (qy / (0.6 * R * flat)) ** 2))
                val = acc[v, u] * 0.55 + disc * 0.35
                if core > 0.7:
                    can[v, u] = W_
                elif core > 0.3 or val > 2.4:
                    can[v, u] = G_ if (core > 0.42 or val > 3.2 or (u + v) % 2 == 0) else OWN
                elif val > 0.9:
                    can[v, u] = OWN
                elif val > 0.2 and val > thr_fine(u, v):
                    can[v, u] = OWN
        out.append(can)
    return out


def theme3_twist() -> Theme:
    rng = PyRng(7332)
    sh = Sheet()
    # galassia a spirale a pixel fini, 72 x 21, di sbieco, due bracci, sei pose per mezzo giro
    gal = [[] for _ in range(3)]
    for k, can in enumerate(twist3_galaxy(rng, 6, **TWIST3_GAL)):
        for p in range(3):
            c = cell()
            c[:, :] = can[:, 12 * p:12 * p + 12]
            gal[p].append(sh.add(c, PURPLE, f"galassia posa {k} pezzo {p}"))
    grey = grey_stars(rng, sh, 3, PURPLE)
    stars = star_tiles(rng, sh, NBLK - len(sh.cells), PURPLE, counts=(2, 3), grey=0.3, white=0.1)
    # fascia 0 dietro ai punteggi, la galassia nella prima fascia sotto le cifre (come sul PC, in
    # alto a destra), poi le stelle da 67 ogni 28 righe fino alla riga 199: con le stelle fino alla
    # riga 18 delle immagini, 9 righe come le conta il motore sotto la galassia e fra le fasce
    bands = ([{"y": 0, "h": 21}, {"y": TWIST3_GAL_Y, "h": 21}]
             + [{"y": 67 + 28 * k, "h": 21} for k in range(5)])
    lift_bottom(sh, stars)
    assert bands[-1]["y"] + 21 <= FIELD_H
    objs = []
    for b in range(len(bands)):
        if b == TWIST3_GAL_BAND:
            # il nucleo (pezzo di mezzo) sul 7, il braccio di sinistra sul 6, quello di destra sul 5
            for p, hw, imp in ((0, 6, 20), (1, 7, 30), (2, 5, 10)):
                objs.append(obj3(b, hw, imp, TWIST3_GAL_X + 24 * p, gal[p][0], PURPLE,
                                 anim={"imgs": gal[p], "period": 60, "t": 0}))
        elif b == 0:
            # nella fascia dei punteggi solo stelle grigie e bianche, fuori dalle colonne delle cifre:
            # niente viola sopra cifre e caselle
            for (hw, imp), x, img in zip(((7, 30), (6, 20), (5, 10)), off_digits_x(rng), grey):
                objs.append(obj3(0, hw, imp, x, img, PURPLE))
        else:
            objs += stars3(rng, b, stars, PURPLE)
    th = Theme("twist", 3, PURPLE, sh, bands, number(objs),
               extra={"hwcol": {k: PURPLE for k in ("5", "6", "7")}})
    th.events = {"still": 200}
    th.notes = (
        f"Galassia a spirale viola a pixel fini in alto a destra, come sul PC, appena sotto il "
        f"punteggio (fascia {TWIST3_GAL_BAND}, righe {bands[TWIST3_GAL_BAND]['y']}-{bands[TWIST3_GAL_BAND]['y'] + 20}, "
        f"x {TWIST3_GAL_X}-{TWIST3_GAL_X + 71}), 72 x 21, vista di sbieco: due bracci grigi e viola, nucleo "
        "bianco, mezzo giro in 7,2 s a sei pose (una ogni 1,2 s). Stelle ferme viola, grigie e bianche; dietro ai "
        "punteggi solo stelle grigie fuori dalle cifre.",
        "Più piccola di prima (112 x 50 a pixel 2x2) ma con i pixel fini: si vedono i bracci. Sotto le "
        f"cifre (finiscono alla riga 32) restano {TWIST3_GAL_Y - 33} righe nere prima della galassia: "
        "non tocca il punteggio. Niente coppia a contatto (le righe ripetute taglierebbero un braccio).")
    th.moves = ("le stelle", "la galassia (gira)")
    th.drop = (f"0 (dietro ai punteggi), 6, 3, 5, 2, 4; la fascia della galassia ({TWIST3_GAL_BAND}) resta "
               "per ultima")
    # su NTSC la galassia resta al suo posto, in alto a destra sotto il punteggio (in basso era
    # "troppo in basso"); le fasce di stelle dal fondo del campo
    fixed = {TWIST3_GAL_BAND: bands[TWIST3_GAL_BAND]["y"]}
    th.ntsc = {str(k): ntsc_stack(bands, list(range(1, k + 1)), fixed) for k in (5, 4, 3, 2)}
    th.ntsc_min = ("2: la galassia al suo posto (righe 37-57, la fascia più alta della disposizione) e "
                   "una fascia di stelle in fondo")
    return th


def theme3_blaster() -> Theme:
    rng = PyRng(7501)
    sh = Sheet()
    # Disegno V2: scafo grigio scuro 11 senza retino, ponte grigio chiaro 15 con riga nera netta di
    # 1 pixel, poppa/motore verde 5 sulla vicina e grigio scuro 11 sulle lontane (4 livelli 0-3,
    # zero coda al livello 0), luce rossa chiaro 10 sulla punta delle lontane.
    near_f, near_s = blaster_near_ship()
    near_front = [sh.add(c, DGREY, f"nave vicina pezzo {k}") for k, c in enumerate(near_f)]
    near_stern = [sh.add(c, GREEN, f"nave vicina poppa {p}") for p, c in enumerate(near_s)]
    far_f, far_s = blaster_far_ship()
    far_front = [sh.add(far_f[0], DGREY, "nave lontana prua")]
    far_stern = [sh.add(c, DGREY, f"nave lontana poppa {p}") for p, c in enumerate(far_s)]
    light = cell()
    for row in SHIP_TIP_ROWS:
        light[row, 0] = OWN
    light_img = sh.add(light, LRED, "luce rossa")
    ships = {
        "vicina A": (near_front, near_stern),
        "vicina B": (near_front, near_stern),
        "lontana A": (far_front, far_stern),
        "lontana B": (far_front, far_stern),
        "lontana C": (far_front, far_stern),
    }
    stars = star_tiles(rng, sh, NBLK - len(sh.cells), GREY, counts=(1, 2), grey=0.88, white=0.12)
    sp = 29
    bands = stack([sp] * 6)
    assert bands[-1]["y"] + sp <= FIELD_H
    # la flotta ridotta a tre navi (scelta dell'utente sulla scena a 3 celle): la vicina in alto a
    # sinistra (fascia 1) e le due lontane delle fasce 2 e 3. Le navi tolte (fascia 0 e fascia 4)
    # lasciano il posto alle stelle; i loro numeri a caso si estraggono lo stesso.
    fleet = ["lontana C", "vicina A", "lontana A", "lontana B", "vicina B", None]
    removed = {0, 4}
    speeds = {"vicina A": -30, "vicina B": -36, "lontana A": -15, "lontana B": -12, "lontana C": -18}
    starts = [250, 90, 205, 300, 170, -10]
    objs = []
    dyr = sp - CH
    rng_st = PyRng(7591)                 # stelle delle fasce senza nave
    for band, dname in enumerate(fleet):
        if dname is None:
            objs += stars3(rng, band, stars, GREY, dyr=dyr)
            continue
        front, stern = ships[dname]
        n = len(front) + 1
        x, dy = starts[band], rng.i(0, dyr)
        wrap = {"lo": -24 - 24 * (n - 1), "hi": 320, "delay": [100, 900], "dy": [0, dyr]}
        # sequenza morbida di V2_motori.gif: sosta doppia a livello 0 (zero coda) e al picco 3,
        # 15 frame per passo (ciclo 120 frame = 2,4 s su PAL e 144 frame = 2,4 s su NTSC)
        anim = {
            "imgs": [stern[0], stern[0], stern[1], stern[2], stern[3], stern[3], stern[2], stern[1]],
            "period": 15,
            "t": rng.i(0, 119),
        }
        if band in removed:
            if n == 2:
                rng.i(0, 79)             # la luce rossa della nave tolta
            objs += stars3(rng_st, band, stars, GREY, dyr=dyr)
            continue
        lead = len(objs)
        if n == 2:
            # lontana: prua sul 6 (grigio scuro 11), poppa con scia sul 7 (grigio scuro 11),
            # luce rossa chiaro 10 sulla punta sul 5
            objs.append(obj3(band, 6, 20, x, front[0], DGREY, speeds[dname], dy=dy, wrap=wrap))
            objs.append(obj3(band, 7, 30, x + 24, stern[0], DGREY, dy=dy, anim=anim,
                             follow={"obj": lead, "dx": 24, "ddy": 0}))
            objs.append(obj3(band, 5, 10, x, light_img, LRED, dy=dy, follow={"obj": lead, "dx": 0, "ddy": 0},
                             blink={"period": 80, "on": 7, "t": rng.i(0, 79)}))
        else:
            # vicina: prua sul 5 e corpo sul 6 (grigio scuro 11), poppa/motore sul 7 (verde 5)
            objs.append(obj3(band, 5, 10, x, front[0], DGREY, speeds[dname], dy=dy, wrap=wrap))
            objs.append(obj3(band, 6, 20, x + 24, front[1], DGREY, dy=dy, follow={"obj": lead, "dx": 24, "ddy": 0}))
            objs.append(obj3(band, 7, 30, x + 48, stern[0], GREEN, dy=dy, anim=anim,
                             follow={"obj": lead, "dx": 48, "ddy": 0}))
    th = Theme("blaster", 4, GREEN, sh, bands, number(objs))
    th.events = {"still": 200}
    th.notes = (
        "Tre navi con il disegno V2 a pixel fini, profilo basso di tre quarti dall'alto, punta a "
        "sinistra: scafo grigio scuro (11) pieno senza retino, ponte grigio chiaro (15) separato da "
        "una riga nera continua di 1 pixel, scia del motore pulsante su 4 livelli (0 = nessuna coda, "
        "sequenza 0,0,1,2,3,3,2,1 in 2,4 s): la vicina da 72 pixel in fascia 1 con poppa/motore "
        "verde (5) e due lontane da 48 pixel (fasce 2 e 3) con luce rosso chiaro (10) lampeggiante "
        "sulla punta; a ogni rientro una nave cambia altezza nella fascia. Nelle fasce 0, 4 e 5 "
        "stelle grigie e bianche.",
        "Tre navi (vicina in fascia 1, lontane in 2 e 3) con 12 celle per le navi e la luce (6 vicina, "
        "5 lontana, 1 luce) e 20 celle di stelle (32/32). Colori per oggetto: grigio scuro (11) per "
        "gli scafi, verde (5) per la poppa della vicina, rosso chiaro (10) per la luce sul 5 delle "
        "lontane, grigio (12) per le stelle. La nave vicina non è sulla coppia a contatto: si muove.")
    th.moves = ("le stelle delle fasce 0, 4 e 5", "le navi, le scie dei motori, le luci rosse")
    th.drop = ("5, 0, 4 (solo stelle), poi 3, 2; la fascia 1 (la nave vicina) resta per ultima. Con 3 "
               "fasce restano le tre navi")
    th.ntsc = {"5": ntsc_stack(bands, [0, 1, 2, 3, 5]), "4": ntsc_stack(bands, [1, 2, 3, 4]),
               "3": ntsc_stack(bands, [1, 2, 3]), "2": ntsc_stack(bands, [1, 2])}
    th.ntsc_min = ("3: le tre navi nella metà bassa (righe 103-199); con 2 resta la vicina con una "
                   "lontana")
    return th


def theme3_rush() -> Theme:
    rng = PyRng(7631)
    sh = Sheet()
    lengths = (6, 12, 22)
    flat = [sh.add(streak_cell(ln, 0, False, 10), CYAN, f"scia piatta {ln}") for ln in lengths]
    angles = (12, 26, 42, 60)
    sloped = {}
    for ai, ang in enumerate(angles):
        for back in (False, True):
            for li, ln in enumerate(lengths):
                # le lunghe più ripide di 18 pixel: finiscono alla riga 18 della cella (righe fra le
                # fasce per il motore)
                lnd = 18 if ln == 22 and ang == 60 else ln
                sloped[(ai, back, li)] = sh.add(streak_cell(lnd, ang, back, 10), CYAN,
                                                f"scia {ang} {'giu' if back else 'su'} {ln}")
    sp = 29
    bands = stack([sp] * 6)
    assert bands[-1]["y"] + sp <= FIELD_H
    cx, cy = 160, 100
    step = 12
    objs = []
    # per fascia: sul 7 e sul 6 scie ciano che partono più in fuori, sul 5 una scia blu vicino al
    # centro (corta, si nota meno)
    kinds = ((7, 30, CYAN, 44, 176), (6, 20, CYAN, 30, 176), (5, 10, BLUE, 6, 100))
    for b, band in enumerate(bands):
        ylo, yhi = band["y"] + 10, band["y"] + sp - 11
        for k, (hw, imp, col, dmin, dmax) in enumerate(kinds):
            for _ in range(50):
                xd = rng.i(max(24, dmin + 4), dmax - 8)
                yt = rng.i(ylo, yhi)
                kk = (yt - cy) / xd
                if abs(kk) < 1e-6:
                    da, db = dmin, dmax
                else:
                    t1, t2 = (ylo - cy) / kk, (yhi - cy) / kk
                    da, db = max(dmin, min(t1, t2)), min(dmax, max(t1, t2))
                if db - da >= (14 if dmin > 6 else 10):
                    break
            da, db = int(math.ceil(da)), int(db)
            nst = dmax // step + 1
            imgs_l, imgs_r, speed, vy = [], [], [], []
            ang = math.degrees(math.atan(abs(kk) / 0.62))
            for i in range(nst + 1):
                d = i * step + step / 2
                Rr = math.hypot(d, kk * d / 0.62)
                li = 0 if Rr < 55 else (1 if Rr < 110 else 2)
                sx = max(16, round((0.18 + 0.0115 * Rr) * 256 * d / max(Rr, 1)))
                speed.append(sx)
                vy.append(round(sx * kk))
                if ang < 7:
                    imgs_l.append(flat[li])
                    imgs_r.append(flat[li])
                else:
                    ai = min(range(len(angles)), key=lambda a: abs(angles[a] - ang))
                    imgs_l.append(sloped[(ai, kk < 0, li)])
                    imgs_r.append(sloped[(ai, kk >= 0, li)])
            dir_ = -1 if (k + b) % 2 else 1
            dy0 = min(max(round(cy + kk * da) - 10 - band["y"], 0), sp - CH)
            d_init = rng.i(da, max(da, db - 4))
            dy_init = min(max(round(cy + kk * d_init) - 10 - band["y"], 0), sp - CH)
            # nella fascia dei punteggi tutte blu: il ciano è il colore delle cifre
            objs.append(obj3(b, hw, imp, cx + dir_ * d_init - 12, imgs_l[0], BLUE if b == 0 else col, 0, dy=dy_init,
                             radial={"cx": cx, "dir": dir_, "step": step, "speed": speed, "vy": vy,
                                     "imgs": imgs_l, "imgs_r": imgs_r, "dmax": min(dmax, db + 2),
                                     "respawn": [da, da + 3], "dy0": dy0, "delay": [0, 12], "flip": 1}))
    # nel foglio le scie che vanno solo sulle scie blu hanno il colore con cui si vedono
    users: dict[int, set[int]] = {}
    for o in objs:
        for b in imgs_of(o):
            users.setdefault(b, set()).add(o["col"])
    for b, cs in users.items():
        if cs == {BLUE}:
            sh.cols[b] = BLUE
    th = Theme("rush", 5, CYAN, sh, bands, number(objs))
    th.events = {"still": 200}
    th.notes = (
        "Scie dell'iperspazio che partono dal centro e accelerano verso i bordi lungo il loro raggio, "
        "anche in verticale: per fascia due ciano più in fuori (sprite 7 e 6, centro grigio, le lunghe "
        "bianco) e una blu scura vicino al centro (sprite 5).",
        f"Sei fasce da {sp} righe invece di cinque da 36 (18 scie invece di 25): ogni scia resta nella "
        "sua fascia, in alto e in basso vive su un tratto corto del raggio. Colori per oggetto (il 5 "
        "è blu; nella fascia 0, dietro ai punteggi ciano, sono blu tutte e tre).")
    th.moves = ("niente", "tutte le scie")
    th.drop = "0, 5, 1, 4; le fasce 2 e 3 (intorno al centro, da dove partono le scie) restano per ultime"
    th.ntsc = {str(k): ntsc_stack(bands, lay) for k, lay in
               ((5, [1, 2, 3, 4, 5]), (4, [1, 2, 3, 4]), (3, [2, 3, 4]), (2, [2, 3]))}
    th.ntsc_min = ("3: le fasce intorno al centro, spostate in basso tutte insieme (stessa distanza fra "
                   "loro): il punto da cui partono le scie scende con loro")
    return th


GUARD3_TOP = 34              # prima riga delle fasce di GUARDIAN (le cifre finiscono alla 32)
# onda del colpo: v in 1/256 di pixel a frame, vita in frame, passo dei livelli di luce, ritardo dal
# frame del colpo
GUARD3_WAVE = {"v": 768, "life": 64, "step": 8, "delay": 2}


def theme3_guardian() -> Theme:
    sh = Sheet()
    hexes = [sh.add(hex_cell(lv), LBLUE, f"esagono livello {lv}") for lv in range(5)]
    sp = HEX_ROW + CH
    # quattro fasce dalla riga 34 (niente esagoni sopra i punteggi), tutte "a comparsa": a riposo il
    # campo è vuoto (scelta dell'utente: via l'onda lenta), si accendono solo con l'onda di un colpo
    bands = stack([sp] * 4, top=GUARD3_TOP, extra={i: {"pop": 1} for i in range(4)})
    assert bands[-1]["y"] + sp <= FIELD_H
    # file degli esagoni sullo stesso alveare (passo HEX_ROW dalla riga 0), come si può con il gap
    off = [4 + (HEX_PITCH // 2 if round(b["y"] / HEX_ROW) % 2 else 0) for b in bands]
    rows = [[0, 0], [HEX_ROW, HEX_PITCH // 2]]
    st = GUARD3_WAVE["step"]
    front = [hexes[4], hexes[4], hexes[3], hexes[3], hexes[2], hexes[2], hexes[1], hexes[0], -1]
    trail = [hexes[3], hexes[3], hexes[2], hexes[2], hexes[1], hexes[1], hexes[0], -1]
    objs = []
    for b in range(len(bands)):
        # sul 7 l'esagono sul fronte dell'onda verso il campo, sul 6 quello dietro (più tenue: l'anello
        # ha uno spessore), sul 5 l'altro punto dove il cerchio taglia la fascia (dalla parte della
        # racchetta: si vede poco, cade per primo)
        lat = {"src": "ripple", "k": 0, "kk": 0, "pitch": HEX_PITCH, "off": off, "rows": rows,
               "shape": "circle", "step": st}
        objs.append(obj3(b, 7, 30, 0, hexes[4], LBLUE, lattice={**lat, "levels": front}))
        objs.append(obj3(b, 6, 20, 0, hexes[3], LBLUE, lattice={**lat, "trail": 1, "levels": trail}))
        objs.append(obj3(b, 5, 10, 0, hexes[4], LBLUE, lattice={**lat, "back": 1, "levels": front}))
    th = Theme("guardian", 6, LBLUE, sh, bands, number(objs),
               extra={"hwcol": {k: LBLUE for k in ("5", "6", "7")},
                      "ripple": {"v": GUARD3_WAVE["v"], "life": GUARD3_WAVE["life"], "max": 1,
                                 "delay": GUARD3_WAVE["delay"]}})
    th.events = {"still": 240}
    v = GUARD3_WAVE["v"] / 256
    th.notes = (
        f"A riposo il campo è vuoto. Da ogni colpo di racchetta parte, {GUARD3_WAVE['delay']} frame dopo "
        f"(il frame del colpo è fra i più pesanti), un cerchio di esagoni che si allarga di {v:g} pixel a "
        f"frame e si spegne in {GUARD3_WAVE['life']} frame: in ogni fascia che taglia si accendono "
        "l'esagono sul fronte (sprite 7), quello appena dietro, più tenue (6), e l'altro punto del "
        "cerchio, dalla parte della racchetta (5); bianchi e poi sempre più tenui. Quattro fasce da "
        f"{sp} righe dalla riga {GUARD3_TOP}, tutte a comparsa; un colpo nuovo ricomincia l'onda.",
        "Via l'onda lenta che passava ogni 9 s (scelta dell'utente): restano solo gli esagoni dei colpi. "
        "L'onda è più veloce e più corta di prima (1,3 s invece di 2,6): poche celle per pochi frame. "
        "Niente esagoni sopra i punteggi (righe 0-33).")
    th.moves = ("niente (a riposo non c'è niente)", "l'onda di esagoni da ogni colpo")
    th.drop = ("tutte le fasce sono a comparsa: a riposo non costano. Se l'onda costa troppo: 0, 3, poi "
               "1; la 2 (in mezzo) resta per ultima")
    th.ntsc = {"4": ntsc_stack(bands, [0, 1, 2, 3]), "3": ntsc_stack(bands, [1, 2, 3]),
               "2": ntsc_stack(bands, [1, 2])}
    th.ntsc_min = ("3: l'onda in tre fasce nella metà bassa; a riposo nessuna fascia accesa, quindi "
                   "anche 4 se il frame del colpo + 2 ci sta")
    return th


# --------------------------------------------------------------------------------- registro dei temi


BUILDERS3 = {"arcade": theme3_arcade, "titan": theme3_titan, "hammer": theme3_hammer, "twist": theme3_twist,
             "blaster": theme3_blaster, "rush": theme3_rush, "guardian": theme3_guardian, "omega": theme3_omega}
SCENE3_DIR = ROOT / "local" / "c64-backdrops" / "scene3"     # uscite di --scene3 (cambia con --out)


def build(name: str) -> Theme:
    return BUILDERS3[name]()


# --------------------------------------------------------------------------------- uscite

def write_inc(th: Theme, scene: dict, path: Path) -> None:
    p = f"bg_{th.name}"
    L = [f"; Sfondo {th.name.upper()} del C64: generato da tools/gen_c64_backdrops.py, non modificare.",
         f"; Formato e regole nel docstring dello strumento; gli stessi dati in {th.name}.json.",
         f"{p.upper()}_KIND = {th.kind}", f"{p.upper()}_COLOR = {th.color}",
         f"{p.upper()}_IMAGES = {scene['images']}", f"{p.upper()}_BANDS = {len(scene['bands'])}",
         f"{p.upper()}_OBJS = {len(scene['objects'])}", ""]

    def row(label: str, vals) -> None:
        vals = list(vals)
        L.append(f"{label}:")
        for i in range(0, len(vals), 16):
            L.append("    .byte " + ", ".join(str(v) for v in vals[i:i + 16]))

    row(f"{p}_band_y", [b["y"] for b in scene["bands"]])
    row(f"{p}_band_h", [b["h"] for b in scene["bands"]])
    objs = scene["objects"]
    row(f"{p}_obj_band", [o["band"] for o in objs])
    # (il testo del commento resta quello di sempre: il bit 0 ora è sempre 0)
    L.append("; bit 0 facoltativo, bit 1 xexp, bit 2 yexp, bit 7 acceso")
    row(f"{p}_obj_flags", [(o["xexp"] << 1) | (o["yexp"] << 2) | (o["on"] << 7) for o in objs])
    L.append("; sprite hardware della cella (5, 6, 7)")
    row(f"{p}_obj_hw", [o["hw"] for o in objs])
    row(f"{p}_obj_imp", [o["imp"] for o in objs])
    L.append("; x iniziale come registro del VIC (x + 24), 9 bit")
    row(f"{p}_obj_xreg_lo", [(o["x"] + 24) & 255 for o in objs])
    row(f"{p}_obj_xreg_hi", [((o["x"] + 24) >> 8) & 1 for o in objs])
    row(f"{p}_obj_vx_lo", [o["vx"] & 255 for o in objs])
    row(f"{p}_obj_vx_hi", [(o["vx"] >> 8) & 255 for o in objs])
    row(f"{p}_obj_img", [o["img"] for o in objs])
    row(f"{p}_obj_col", [o["col"] for o in objs])
    row(f"{p}_obj_wait", [min(o["wait"], 255) for o in objs])
    L.append(f"{p.upper()}_GAP = {scene['gap']}")
    L.append("; righe usabili per fascia (span, default h)")
    row(f"{p}_band_span", [span(b) for b in scene["bands"]])
    L.append("; dy iniziale (righe) e vdy (1/256 di riga per frame, 8.8 con segno)")
    row(f"{p}_obj_dy", [o.get("dy", 0) for o in objs])
    row(f"{p}_obj_vdy_lo", [o.get("vdy", 0) & 255 for o in objs])
    row(f"{p}_obj_vdy_hi", [(o.get("vdy", 0) >> 8) & 255 for o in objs])
    if any(b.get("contact") for b in scene["bands"]):
        L.append("; 1 se la fascia è a contatto con quella sopra; per oggetto il pair ($FF: nessuno)")
        row(f"{p}_band_contact", [b.get("contact", 0) for b in scene["bands"]])
        row(f"{p}_obj_pair", [o.get("pair", 255) for o in objs])
    L.append("; comportamenti per oggetto (liste del json): vedi il json")
    write_atomic(path, "\n".join(L) + "\n")


def write_outputs(th: Theme, redraw: bool) -> tuple[Sheet, dict]:
    fn = th.name
    png = SHEETS / f"{fn}.png"
    used = len(th.sheet.cells)
    if png.exists() and not redraw and sheet_edited(png):
        print(f"{fn}: foglio ritoccato a mano, lo tengo ({png.relative_to(ROOT)})")
        sheet = load_sheet(png, used)
    else:
        save_sheet(th.sheet, png)
        sheet = load_sheet(png, used)
    write_atomic(GEN / f"{fn}.img.bin", img_bin(sheet))
    scene = th.scene()
    write_atomic(GEN / f"{fn}.json", json.dumps(scene, indent=1, ensure_ascii=False) + "\n")
    write_inc(th, scene, GEN / f"{fn}.inc")
    return sheet, scene


# --------------------------------------------------------------------------------- verifica

def imgs_of(o: dict):
    """Tutte le immagini che un oggetto può mostrare."""
    yield o["img"]
    for key in ("anim",):
        if key in o:
            yield from o[key]["imgs"]
    if "wrap" in o:
        yield from o["wrap"].get("imgs", [])
    for s in o.get("segs", []):
        yield s[2]
    for k in ("radial", "lattice", "snow"):
        if k in o:
            for kk in ("imgs", "imgs_r", "levels", "gimgs"):
                yield from o[k].get(kk, [])


def check_cells3(scene: dict) -> list[str]:
    """Regole delle scene a 3 celle (formato 2)."""
    err = []
    bands, objs = scene["bands"], scene["objects"]
    if len(bands) > 8:
        err.append(f"{len(bands)} fasce, al più 8")
    if scene.get("gap", GAP_ROWS) < 5:
        err.append(f"gap {scene['gap']}, almeno 5")
    for i, b in enumerate(bands):
        cell = [o for o in objs if o["band"] == i]
        if len(cell) > 3:
            err.append(f"fascia {i}: {len(cell)} oggetti, al più 3")
        hws = [o.get("hw") for o in cell]
        if any(h not in HW3 for h in hws):
            err.append(f"fascia {i}: hw fuori da 5-7 ({hws})")
        elif len(set(hws)) != len(hws):
            err.append(f"fascia {i}: hw doppi ({hws})")
        else:
            imp = {o["hw"]: o["imp"] for o in cell}
            seq = [imp[h] for h in HW3 if h in imp]
            if seq != sorted(seq):
                err.append(f"fascia {i}: imp fuori ordine (sul 5, 6, 7: {seq}; il 7 il più importante)")
    for o in objs:
        if o["xexp"] or o["yexp"]:
            err.append(f"oggetto {o['id']}: espanso (le scene a 3 celle sono a pixel fini)")
        if "pair" in o and 0 <= o["pair"] < len(objs) and objs[o["pair"]].get("hw") != o.get("hw"):
            err.append(f"oggetto {o['id']}: hw {o.get('hw')} diverso da quello del pair {o['pair']}")
    if "hwcol" in scene and set(scene["hwcol"]) - {"5", "6", "7"}:
        err.append(f"hwcol con sprite fuori da 5-7: {sorted(scene['hwcol'])}")
    # fasce a comparsa: ogni oggetto si accende solo con un guasto o con l'onda di un colpo
    for o in objs:
        if not bands[o["band"]].get("pop"):
            if o.get("snow", {}).get("strong"):
                err.append(f"oggetto {o['id']}: \"strong\" fuori da una fascia a comparsa")
            continue
        if "snow" not in o and o.get("lattice", {}).get("src") != "ripple":
            err.append(f"oggetto {o['id']}: nella fascia a comparsa {o['band']} senza snow né onda dei colpi")
        if "snow" in o and "glitch" not in scene:
            err.append(f"oggetto {o['id']}: snow in una fascia a comparsa senza \"glitch\"")
    # coppie a contatto: al più una per tema, mai fra le prime due fasce, segnata in "contact_bands"
    pairs = [i for i, b in enumerate(bands) if b.get("contact")]
    if len(pairs) > 1:
        err.append(f"{len(pairs)} coppie a contatto (fasce {pairs}), al più una per tema")
    if scene.get("tv") != "ntsc" and any(i - 1 < 2 for i in pairs):
        # (nelle disposizioni NTSC la coppia resta dov'è, in fondo al campo, anche se le fasce
        # sopra sono meno di due)
        err.append(f"coppia a contatto fra le prime due fasce (fascia {pairs[0]})")
    want = [pairs[0] - 1, pairs[0]] if pairs else []
    if scene.get("contact_bands") != want:
        err.append(f"contact_bands {scene.get('contact_bands')}, dalle fasce {want}")
    return err


def check_static(scene: dict) -> list[str]:
    err = check_cells3(scene) if scene.get("format") == 2 else ["serve una scena in formato 2"]
    bands = scene["bands"]
    if scene["images"] > NBLK:
        err.append(f"{scene['images']} immagini, al massimo {NBLK}")
    if "gap" in scene and scene["gap"] != GAP_ROWS:
        err.append(f"gap {scene['gap']} nel json, lo strumento usa {GAP_ROWS}")
    for i, b in enumerate(bands):
        if b["h"] != 21:
            err.append(f"fascia {i}: altezza {b['h']} (le fasce sono da 21 righe, più alte con span)")
        if not 0 <= b["y"] < FIELD_H:
            err.append(f"fascia {i}: y {b['y']} fuori dal campo")
        if span(b) < b["h"]:
            err.append(f"fascia {i}: span {span(b)} minore di h {b['h']}")
        if b.get("contact"):
            a = bands[i - 1] if i else None
            if not a or a.get("contact") or a["h"] != 21 or span(a) != 21 or b["h"] != 21 or span(b) != 21:
                err.append(f"fascia {i}: a contatto solo fra due fasce da 21 righe senza span")
            elif b["y"] != a["y"] + 21:
                err.append(f"fascia {i}: a contatto deve cominciare alla riga {a['y'] + 21}")
        elif i and b["y"] < bands[i - 1]["y"] + span(bands[i - 1]) + GAP_ROWS:
            err.append(f"fascia {i} (y {b['y']}) troppo vicina alla {i - 1} (y {bands[i - 1]['y']}, "
                       f"righe {span(bands[i - 1])})")
    if scene.get("tv") == "ntsc":
        # frame NTSC: niente fasce sotto la riga raster 249 (199 del campo); l'interrupt di una
        # fascia (la riga dopo la fascia sopra, una prima se è una badline) almeno 5 righe prima
        # della sua Y, come vuole tools/gen_c64_bgtheme.py
        for i, b in enumerate(bands):
            if b["y"] + span(b) - 1 > FIELD_H - 1:
                err.append(f"fascia {i}: finisce alla riga {b['y'] + span(b) - 1}, sull'NTSC al massimo {FIELD_H - 1}")
            if i and not b.get("contact"):
                t = 50 + bands[i - 1]["y"] + span(bands[i - 1])
                t -= (t & 7) == 3
                if 50 + b["y"] - t < 5:
                    err.append(f"fascia {i}: interrupt alla riga raster {t}, solo {50 + b['y'] - t} righe prima della Y")
    for o in scene["objects"]:
        b = bands[o["band"]]
        lo, hi = o.get("dylim", [o.get("dy", 0), o.get("dy", 0)])
        if "snow" in o and "dy" in o["snow"]:
            lo, hi = min(lo, o["snow"]["dy"][0]), max(hi, o["snow"]["dy"][1])
        if min(lo, o.get("dy", 0)) < 0 or max(hi, o.get("dy", 0)) + CH > span(b):
            err.append(f"oggetto {o['id']}: dy fuori dalle righe della fascia")
    for o in scene["objects"]:
        for b in imgs_of(o):
            if b >= scene["images"]:
                err.append(f"oggetto {o['id']}: immagine {b} oltre le {scene['images']}")
    # coppie a contatto: stesso sprite con la stessa x e lo stesso colore, oggetti fermi
    objs = scene["objects"]
    moving = ("segs", "radial", "lattice", "snow", "follow", "wrap", "vdy", "segs_vdy", "dylim", "blink")
    paired = set()
    for i, b in enumerate(bands):
        if not b.get("contact"):
            continue
        for o in (o for o in objs if o["band"] == i):
            q = objs[o["pair"]] if 0 <= o.get("pair", -1) < len(objs) else None
            if q is None or q["band"] != i - 1:
                err.append(f"oggetto {o['id']}: nella fascia a contatto {i} senza \"pair\" nella fascia sopra")
                continue
            if q["id"] in paired:
                err.append(f"oggetto {o['id']}: pair {q['id']} già preso da un altro oggetto")
            paired.add(q["id"])
            for k in ("x", "col", "on", "wait"):
                if o.get(k) != q.get(k):
                    err.append(f"oggetto {o['id']} e il suo pair {q['id']}: {k} diverso ({o.get(k)}, {q.get(k)})")
            for r in (o, q):
                if r["vx"] or r.get("dy", 0) or any(k in r for k in moving):
                    err.append(f"oggetto {r['id']}: in una coppia a contatto deve restare fermo")
    return err


CONTACT_ROWS = (16, 17, 18, 19, 20)  # righe dei blocchi uguali sopra e sotto in una coppia a contatto


def check_contact_images(scene: dict, sheet: Sheet) -> list[str]:
    """Coppie a contatto: le righe 16-20 di ogni immagine che il pezzo di sotto può mostrare sono
    quelle di ogni immagine del pezzo di sopra."""
    err = []
    objs = scene["objects"]
    rows = list(CONTACT_ROWS)
    for o in objs:
        if not scene["bands"][o["band"]].get("contact") or not 0 <= o.get("pair", -1) < len(objs):
            continue
        q = objs[o["pair"]]

        def norm(r):
            return {r["img"], *r.get("anim", {}).get("imgs", [])}
        for a in norm(o):
            for b in norm(q):
                if a < len(sheet.cells) and b < len(sheet.cells) and \
                        not np.array_equal(sheet.cells[a][rows], sheet.cells[b][rows]):
                    err.append(f"oggetto {o['id']}: righe {rows[0]}-{rows[-1]} dell'immagine {a} diverse da quelle "
                               f"dell'immagine {b} del pair {q['id']}")
    return err


# Punteggi e caselle in alto, nel campo (x 0-319, riga 0 = riga raster 50; il carattere (c, r) sta
# in x 8c..8c+7, y 8r+1..8r+8): due cifre di 3x3 caratteri dalle colonne 11 e 23, righe 1-3
# (video.s, draw_side e draw_score2); riserve e barre delle mosse nelle righe 0-3, colonne 0-9 e
# 30-39 (pick.s, next_hud; supers.s, BAR_COL_L/R). Rettangoli inclusivi (x0, y0, x1, y1).
SCORE_DIGITS = ((88, 9, 135, 32), (184, 9, 231, 32))
SCORE_HUD = ((0, 1, 79, 32), (240, 1, 319, 32))
SCORE_STRIP = (0, 0, 319, 32)           # tutta la fascia dei punteggi
STRIP_THEMES = ("hammer",)              # temi senza niente del colore del tema in tutta la fascia


def score_cols(name: str, tcol: int) -> set[int]:
    """Colori che nei rettangoli dei punteggi si confonderebbero con le cifre: quello del tema (le
    cifre sono di quel colore) e, in ARCADE, il bianco delle cifre."""
    return {tcol, WHITE} if name == "arcade" else {tcol}


def score_hits(name: str, scene: dict, sheet: Sheet, vis: list[dict], frame: int, tcol: int) -> list[str]:
    """Scene a 3 celle: gli oggetti visibili che mettono pixel del colore delle cifre (score_cols)
    nei rettangoli delle cifre e delle caselle in alto; nei temi di STRIP_THEMES in tutta la fascia
    dei punteggi, e lì nei rettangoli delle cifre niente di nessun colore."""
    bad = score_cols(name, tcol)
    if name in STRIP_THEMES:
        rects = [(SCORE_STRIP, "fascia dei punteggi", bad)] + [(r, "cifre", None) for r in SCORE_DIGITS]
    else:
        rects = [(r, "cifre", bad) for r in SCORE_DIGITS] + [(r, "caselle", bad) for r in SCORE_HUD]
    out = []
    for o in vis:
        s = o["hw"]
        y = scene["bands"][o["band"]]["y"] + (o["dyf"] >> 8)
        if y > SCORE_STRIP[3]:
            continue
        x = o["xf"] // 256
        px = sprite_pixels(sheet.cells[o["img"]], obj_color(scene, o, s, frame, tcol))
        for (x0, y0, x1, y1), what, cols in rects:
            a0, a1 = max(x0, x), min(x1 + 1, x + px.shape[1])
            b0, b1 = max(y0, y), min(y1 + 1, y + px.shape[0])
            if a0 >= a1 or b0 >= b1:
                continue
            sub = px[b0 - y:b1 - y, a0 - x:a1 - x]
            hit = (sub >= 0) if cols is None else np.isin(sub, list(cols))
            if hit.any():
                out.append(f"oggetto {o['id']} (fascia {o['band']}) nel rettangolo delle {what} "
                           f"x {x0}-{x1}, y {y0}-{y1}" if what != "fascia dei punteggi" else
                           f"oggetto {o['id']} (fascia {o['band']}) nella fascia dei punteggi (righe 0-{y1})")
    return out


# --------------------------------------------------------------------------------- disposizioni NTSC
#
# Su NTSC un tema a 3 celle usa una disposizione: l'elenco delle fasce della scena PAL da tenere,
# dall'alto, ognuna con la sua y nuova, nel formato del contratto del motore:
#     "tv": {"ntsc": [{"band": k, "y": y}, ...]}
# (la fascia "contact" senza y: è quella di sopra + 21). "tv" ha la disposizione consigliata;
# "ntsc_layouts" le alternative per numero di fasce ("5", "4", "3", "2"; i temi con meno fasce non
# hanno le chiavi più alte), nello stesso formato, per scegliere col banco. Le fasce sono quelle
# della scena PAL con le loro celle e il loro span, solo spostate (di solito in basso, dove costano
# meno); la coppia a contatto di TITAN resta dov'è. Regole (--check, come le scene NTSC di prima):
# fasce non sovrapposte, fra la fine di una e la successiva le righe dell'interrupt (gap 5,
# controllo della badline), l'ultima finisce entro la riga 199 del campo (prima della riga raster
# 250).

def ntsc_stack(bands: list[dict], order: list[int], fixed: dict[int, int] | None = None) -> list[dict]:
    """Le fasce order (dall'alto in basso) messe dal fondo del campo in su a distanza GAP_ROWS;
    fixed {fascia: y} restano dove sono (la coppia a contatto)."""
    gap = GAP_ROWS
    fixed = fixed or {}
    ys: dict[int, int] = {}
    below = None
    for n in reversed(order):
        sp = span(bands[n])
        if n in fixed:
            y = fixed[n]
        elif below is None:
            y = FIELD_H - sp
        else:
            y = below - gap - sp
        ys[n] = y
        below = y
    out = []
    for n, y in sorted(ys.items(), key=lambda p: p[1]):
        out.append({"band": n} if bands[n].get("contact") else {"band": n, "y": y})
    return out


def lay_ys(scene: dict, lay: list[dict]) -> list[tuple[int, int]]:
    """(fascia PAL, y) di una disposizione: y della voce, se manca quella del json; la fascia
    "contact" sta a y di sopra + 21."""
    out: list[tuple[int, int]] = []
    for e in lay:
        n = e["band"]
        b = scene["bands"][n]
        if b.get("contact") and out:
            y = out[-1][1] + 21
        else:
            y = e.get("y", b["y"])
        out.append((n, y))
    return out


def layout_scene(scene: dict, lay: list[dict]) -> dict:
    """La scena NTSC di una disposizione: solo le fasce elencate, con le loro y, e i loro oggetti
    (rinumerati, con follow, pair e gli "off" per fascia dei lattice rimessi a posto)."""
    ys = lay_ys(scene, lay)
    pos = {n: k for k, (n, _) in enumerate(ys)}
    bands = []
    for n, y in ys:
        b = dict(scene["bands"][n])
        b["y"] = y
        bands.append(b)
    keep = [o for o in scene["objects"] if o["band"] in pos]
    newid = {o["id"]: i for i, o in enumerate(keep)}
    objs = []
    for o in keep:
        q = json.loads(json.dumps(o))
        q["id"], q["band"] = newid[o["id"]], pos[o["band"]]
        if "follow" in q:
            q["follow"]["obj"] = newid[q["follow"]["obj"]]
        if "pair" in q:
            q["pair"] = newid[q["pair"]]
        if "lattice" in q:
            q["lattice"]["off"] = [q["lattice"]["off"][n] for n, _ in ys]
        objs.append(q)
    d = {k: v for k, v in scene.items() if k not in ("bands", "objects", "ntsc_layouts", "contact_bands", "tv")}
    d["tv"] = "ntsc"
    d["contact_bands"] = next(([i - 1, i] for i, b in enumerate(bands) if b.get("contact")), [])
    d["bands"], d["objects"] = bands, objs
    return d


def check_layout(scene: dict, key: str, lay) -> list[str]:
    """Le regole di una disposizione NTSC che non si vedono nella sua scena."""
    err = []
    if not isinstance(lay, list) or any(not isinstance(e, dict) or set(e) - {"band", "y"} or "band" not in e
                                        for e in lay):
        return [f"NTSC {key}: ogni voce è {{\"band\": k, \"y\": y}}"]
    ns = [e["band"] for e in lay]
    if len(set(ns)) != len(ns) or any(not 0 <= n < len(scene["bands"]) for n in ns):
        return [f"NTSC {key}: fasce PAL doppie o fuori dalla scena ({ns})"]
    ys = lay_ys(scene, lay)
    for i, (n, y) in enumerate(ys):
        b = scene["bands"][n]
        if b.get("contact") and (i == 0 or ys[i - 1][0] != n - 1 or y != b["y"]):
            err.append(f"NTSC {key}: la coppia a contatto {n - 1}-{n} va tenuta intera e dov'è")
        if b.get("contact") and "y" in lay[i]:
            err.append(f"NTSC {key}: la fascia a contatto {n} va senza y")
    if [y for _, y in ys] != sorted(y for _, y in ys):
        err.append(f"NTSC {key}: y non crescenti")
    if not any(o["band"] in ns for o in scene["objects"]):
        err.append(f"NTSC {key}: nessuna fascia con oggetti")
    return err


def hw_color(scene: dict, s: int, frame: int, tcol: int) -> int:
    """Colore dello sprite hardware s da "hwcol" in questo frame (16 = colore del tema)."""
    spec = scene["hwcol"][str(s)]
    if isinstance(spec, dict):
        c = spec["seq"][((frame + spec.get("t", 0)) // spec["period"]) % len(spec["seq"])]
    else:
        c = spec
    return tcol if c == THEME_COL else c


def obj_color(scene: dict, o: dict, s: int, frame: int, tcol: int) -> int:
    """Colore con cui si vede l'oggetto o sullo sprite s."""
    if "hwcol" in scene:
        return hw_color(scene, s, frame, tcol)
    return tcol if o["col"] == THEME_COL else o["col"]


def run_check(name: str, sheet: Sheet, scene: dict, seconds: float) -> tuple[list[str], dict]:
    err = check_static(scene)
    if "hwcol" in scene:
        # un'immagine con pixel nel colore proprio va solo sugli sprite che hanno il colore
        # dell'oggetto; le immagini solo grigio chiaro e bianco vanno bene ovunque
        for o in scene["objects"]:
            own = any((sheet.cells[b] == OWN).any() for b in imgs_of(o) if 0 <= b < len(sheet.cells))
            if not own:
                continue
            if scene["hwcol"].get(str(o["hw"])) != o["col"]:
                err.append(f"oggetto {o['id']}: colore {o['col']} sullo sprite {o['hw']} che ha "
                           f"{scene['hwcol'][str(o['hw'])]}")
    err += check_contact_images(scene, sheet)
    sim = Sim(scene)
    game = FakeGame(PyRng(99), "arcade", game_ship(name), YELLOW, KIND_COL[THEMES.index(name)],
                    script=False)
    nb = len(scene["bands"])
    stats = {"frames": 0, "lost_frames": 0, "lost_cap": 0, "lost_icon": 0, "max_vis": [0] * nb,
             "bad": 0, "lost_sum": 0, "lost_max": 0, "cap_frames": 0, "popup_frames": 0,
             "per_band": [[] for _ in range(nb)]}
    first = {}
    morph_cols = scene.get("glitch", {}).get("colors", [])
    for f in range(int(seconds * FPS)):
        hits = game.step()
        for (hx, hy) in hits:
            sim.hit(hx, hy)
        if morph_cols and f % 600 == 300:
            sim.morph(morph_cols[(f // 600) % len(morph_cols)])
        sim.step()
        vis = sim.visible()
        # niente del colore delle cifre sopra punteggi e caselle, in tutta l'animazione
        for m in score_hits(name, scene, sheet, vis, f, sim.color):
            key = "punteggio " + m.split(" (")[0] + m.split(")")[-1]
            if key not in first:
                first[key] = f"frame {f}: {m}"
                stats["bad"] += 1
        # fasce a comparsa: accese solo nel guasto o mentre c'è un'onda partita
        wave = any(r["age"] > 0 for r in sim.ripples)
        for o in vis:
            bi = o["band"]
            if scene["bands"][bi].get("pop") and bi not in sim.gl_bands and not wave:
                key = f"comparsa {bi}"
                if key not in first:
                    first[key] = f"frame {f}: fascia a comparsa {bi} accesa a riposo (oggetto {o['id']})"
                    stats["bad"] += 1
        stats["popup_frames"] += any(scene["bands"][o["band"]].get("pop") for o in vis)
        for bi in range(nb):
            vb = [o for o in vis if o["band"] == bi]
            stats["max_vis"][bi] = max(stats["max_vis"][bi], len(vb))
            msgs = []
            sp = span(scene["bands"][bi])
            for o in vb:
                if o["xf"] // 256 < -24:
                    msgs.append(f"oggetto {o['id']} acceso a x {o['xf'] // 256} (< -24: non si può mettere)")
                dyo = o["dyf"] >> 8
                if dyo < 0 or dyo + CH > sp:
                    msgs.append(f"oggetto {o['id']} acceso a dy {dyo} fuori dalle {sp} righe della fascia")
            for m in msgs:
                key = m.split(":")[0] + m.split(" ")[-1]
                if key not in first:
                    first[key] = f"frame {f}: {m}"
                    stats["bad"] += 1
        caps = game.capsules()
        icons = game.icon_rows()
        placed, lost = allocate(scene, vis, caps, icons)
        # coppie a contatto: tutte e due con lo stesso sprite o tutte e due spente, righe 16-20
        # uguali nelle immagini mostrate davvero
        shown = {o["id"]: (o, s) for o, s in placed}
        for o in vis:
            if not scene["bands"][o["band"]].get("contact"):
                continue
            a, b = shown.get(o["id"]), shown.get(o.get("pair"))
            m = None
            if (a is None) != (b is None) and b is not None:
                m = f"oggetto {o['id']} spento con il pair {o['pair']} acceso"
            elif a and b and a[1] != b[1]:
                m = f"oggetto {o['id']} sullo sprite {a[1]}, il pair {o['pair']} sul {b[1]}"
            elif a and b and not np.array_equal(sheet.cells[a[0]["img"]][list(CONTACT_ROWS)],
                                                sheet.cells[b[0]["img"]][list(CONTACT_ROWS)]):
                m = f"oggetto {o['id']}: righe 18-20 diverse dal pair {o['pair']}"
            if m and ("contatto" + m.split(" ")[1]) not in first:
                first["contatto" + m.split(" ")[1]] = f"frame {f}: {m}"
                stats["bad"] += 1
        # righe di ogni sprite hardware: fra due usi almeno GAP righe (non fra i due pezzi di una
        # coppia a contatto, che si seguono riga dopo riga)
        uses: dict[int, list[tuple[int, int, str]]] = {}
        pair_of = {o["id"]: o.get("pair") for o, _ in placed if scene["bands"][o["band"]].get("contact")}
        for o, s in placed:
            y = scene["bands"][o["band"]]["y"] + (o["dyf"] >> 8)
            uses.setdefault(s, []).append((y, y + CH, f"oggetto {o['id']}"))
        for (cx_, cy_, s) in caps:
            uses.setdefault(s, []).append((cy_, cy_ + 21, "capsula"))
        for s, iy in icons.items():
            uses.setdefault(s, []).append((iy, iy + ICON_H, "icona"))
        for s, us in uses.items():
            us.sort()
            for a, b in zip(us, us[1:]):
                ida = int(a[2].split()[1]) if a[2].startswith("oggetto") else None
                idb = int(b[2].split()[1]) if b[2].startswith("oggetto") else None
                if idb is not None and ida is not None and pair_of.get(idb) == ida and b[0] == a[1]:
                    continue
                if b[0] < a[1] + GAP_ROWS:
                    m = f"frame {f}: sprite {s} usato da {a[2]} (righe {a[0]}-{a[1] - 1}) e da {b[2]} (da {b[0]})"
                    if not ("capsula" in (a[2], b[2]) and "icona" in (a[2], b[2])) and \
                            not (a[2] in ("capsula", "icona") and b[2] in ("capsula", "icona")):
                        first.setdefault(f"righe {s} {a[2]} {b[2]}", m)
                        stats["bad"] += 1
        for bi in range(nb):
            stats["per_band"][bi].append(sum(1 for o, _ in placed if o["band"] == bi))
        stats["frames"] += 1
        stats["lost_sum"] += len(lost)
        stats["cap_frames"] += bool(caps)
        stats["lost_max"] = max(stats["lost_max"], len(lost))
        if lost:
            stats["lost_frames"] += 1
            if caps:
                stats["lost_cap"] += 1
            if game.icons:
                stats["lost_icon"] += 1
            if not caps and not game.icons:
                m = f"frame {f}: oggetti persi senza capsule né icone: {[o['id'] for o in lost]}"
                first.setdefault("persi" + str(f // 500), m)
                stats["bad"] += 1
    err += list(first.values())[:20]
    return err, stats


# --------------------------------------------------------------------------------- anteprime

def game_ship(name: str) -> str:
    """La nave del giocatore di destra nelle partite finte (contro OMEGA quella di TWIST)."""
    return {"omega": "twist"}.get(name, name)


def palette_flat() -> list[int]:
    pal = []
    for c in PEPTO:
        pal += [(c >> 16) & 255, (c >> 8) & 255, c & 255]
    return pal + [0] * (768 - len(pal))


def to_image(a: np.ndarray, scale: int) -> Image.Image:
    im = Image.frombytes("P", (a.shape[1], a.shape[0]), np.ascontiguousarray(a, dtype=np.uint8).tobytes())
    im.putpalette(palette_flat())
    if scale > 1:
        im = im.resize((a.shape[1] * scale, a.shape[0] * scale), Image.NEAREST)
    return im


def preview(name: str, th: Theme, sheet: Sheet, scene: dict, seconds: float = 10.0, fps: int = 50) -> dict:
    out = PREVIEW
    out.mkdir(parents=True, exist_ok=True)
    sim = Sim(scene)
    kcol = KIND_COL[THEMES.index(name)]
    game = FakeGame(PyRng(5), "arcade", game_ship(name), YELLOW, sim.color if name == "omega" else kcol)
    frames = []
    still = None
    debug = None
    lost_total = 0
    morph_at = th.events.get("morph", [])
    for f in range(int(seconds * FPS)):
        hits = game.step()
        for (hx, hy) in hits:
            sim.hit(hx, hy)
        for (t0, col) in morph_at:
            if f == t0:
                sim.morph(col)
        sim.step()
        vis = sim.visible()
        caps = game.capsules()
        placed, lost = allocate(scene, vis, caps, game.icon_rows())
        lost_total += len(lost)
        field_col = WHITE if name == "arcade" else sim.color
        chars = char_layer(field_col)
        a = compose(sheet, scene, placed, game.sprites(), chars, sim.color, f)
        if f % (FPS // fps) == 0:
            frames.append(to_image(a, 2))
        if f == int(th.events.get("still", 120)):
            still = a
            # copie: gli oggetti del simulatore cambiano nei frame dopo
            debug = (a.copy(), [(dict(o), sp) for o, sp in placed], [dict(o) for o in lost], caps)
    frames[0].save(out / f"{name}.gif", save_all=True, append_images=frames[1:],
                   duration=1000 // fps, loop=0, optimize=False, disposal=1)
    to_image(still, 3).save(out / f"{name}.png")
    sprite_sheet_png(sheet, out / f"{name}_sprite.png")
    bands_png(scene, debug, out / f"{name}_fasce.png")
    return {"lost": lost_total}


NTSC_SCALE = (480, 400)      # anteprime NTSC: pixel più stretti (circa 0,75 dell'altezza), 3 x 4 / 2
NTSC_SECONDS = 8.0


def preview_ntsc(name: str, th: Theme, sheet: Sheet, scene: dict, out: Path) -> dict:
    """Gif di ogni disposizione NTSC (out/<tema>_<n>.gif): la scena della disposizione con la
    stessa partita finta delle anteprime, a 60 Hz (un fotogramma ogni due, 33 ms) e con le
    proporzioni dei pixel NTSC. Restituisce per disposizione le celle accese in media a frame."""
    out.mkdir(parents=True, exist_ok=True)
    info = {}
    for key, lay in scene.get("ntsc_layouts", {}).items():
        sc = layout_scene(scene, lay)
        sim = Sim(sc)
        kcol = KIND_COL[THEMES.index(name)]
        game = FakeGame(PyRng(5), "arcade", game_ship(name), YELLOW, sim.color if name == "omega" else kcol)
        frames, cells = [], 0
        n = int(NTSC_SECONDS * 60)
        for f in range(n):
            for (hx, hy) in game.step():
                sim.hit(hx, hy)
            for (t0, col) in th.events.get("morph", []):
                if f == t0:
                    sim.morph(col)
            sim.step()
            placed, _ = allocate(sc, sim.visible(), game.capsules(), game.icon_rows())
            cells += len(placed)
            if f % 2 == 0:
                field_col = WHITE if name == "arcade" else sim.color
                a = compose(sheet, sc, placed, game.sprites(), char_layer(field_col), sim.color, f)
                frames.append(to_image(a, 1).resize(NTSC_SCALE, Image.NEAREST))
        frames[0].save(out / f"{name}_{key}.gif", save_all=True, append_images=frames[1:],
                       duration=33, loop=0, optimize=False, disposal=1)
        info[key] = cells / n
    return info


def write_ntsc_page(base: Path) -> None:
    """ntsc.html: per tema le disposizioni NTSC una accanto all'altra, con le righe delle fasce e la
    minima consigliata."""
    rows = []
    for name in THEMES:
        sc = GEN / f"{name}.json"
        nt = base / "anteprime" / f"{name}_note.json"
        if not (sc.exists() and nt.exists()):
            continue
        scene = json.loads(sc.read_text(encoding="utf-8"))
        note = json.loads(nt.read_text(encoding="utf-8"))
        lays = scene.get("ntsc_layouts", {})
        figs = []
        for key in sorted(lays, key=int, reverse=True):
            lay = lays[key]
            desc = "; ".join(
                f"PAL {n}{' (a comparsa)' if scene['bands'][n].get('pop') else ''} → "
                f"{y}-{y + span(scene['bands'][n]) - 1}" for n, y in lay_ys(scene, lay))
            cells = note.get("ntsc_cells", {}).get(key)
            extra = f" · celle accese in media {cells:.1f} a frame" if cells is not None else ""
            rec = " (consigliata, in \"tv\")" if lay == scene.get("tv", {}).get("ntsc") else ""
            figs.append(f'<figure><img class="ntsc" src="ntsc/{name}_{key}.gif" alt="{name} NTSC {key}">'
                        f'<figcaption><b>{key} fasce</b>{rec}{extra}<br>{desc}</figcaption></figure>')
        rows.append(f"""<section id="{name}"><h2>{name.upper()}</h2>
<p class="min"><b>Minima consigliata:</b> {note.get('ntsc_min', '')}.</p>
<div class="row">{''.join(figs)}</div></section>""")
    html = f"""<!DOCTYPE html>
<html lang="it"><head><meta charset="utf-8"><title>PADD - sfondi del C64, disposizioni NTSC</title>
<style>
body {{ background:#15121c; color:#ddd; font:15px/1.45 sans-serif; margin:24px; }}
h1 {{ font-size:22px; }} h2 {{ font-size:17px; margin:6px 0; color:#f0e6a0; }}
section {{ margin:0 0 32px 0; }} .row {{ display:flex; gap:12px; flex-wrap:wrap; }}
figure {{ margin:0; width:480px; }} figcaption {{ color:#b9b0c9; font-size:13px; }}
.ntsc {{ width:480px; height:400px; image-rendering:pixelated; border:1px solid #333; }}
.min {{ color:#e6d9a8; }} a {{ color:#9cb8ff; }}
</style></head><body>
<h1>Sfondi del C64 a 3 celle: disposizioni NTSC</h1>
<p>Su NTSC ogni tema usa una disposizione: alcune fasce della scena PAL, con le loro celle, spostate
(di solito in basso, dove costano meno). Per tema le disposizioni da 5, 4, 3 e 2 fasce (meno, nei temi
che ne hanno meno), ognuna pensata per stare in piedi da sola. Le fasce "a comparsa" (OMEGA, GUARDIAN)
a riposo sono spente e non costano. Gif a 60 Hz con le proporzioni dei pixel NTSC (più stretti), stessa
partita finta delle anteprime PAL. <a href="index.html">Scene PAL</a>.</p>
{''.join(rows)}
</body></html>
"""
    write_atomic(base / "ntsc.html", html)


def guardian_wave_png(scene: dict, sheet: Sheet, path: Path) -> list[str]:
    """Fotogrammi dell'onda di GUARDIAN: colpi a sinistra e a destra a tre altezze della racchetta,
    dal primo frame in cui compare; per fotogramma le fasce e le celle accese. Restituisce le righe
    del riassunto."""
    hx = {"sinistra": 20, "destra": 300}
    hys = (50, 110, 175)
    ks = (2, 6, 12, 20, 30, 42, 56)
    tw, th_ = FIELD_W, FIELD_H
    lab = 30
    im = Image.new("RGB", (8 + len(ks) * (tw + 8), 8 + 2 * len(hys) * (th_ + lab + 8)), (21, 18, 28))
    d = ImageDraw.Draw(im)
    chars = char_layer(LBLUE)
    summary = []
    r = 0
    for side, x in hx.items():
        for hy in hys:
            sim = Sim(scene)
            sim.hit(x, hy)
            counts = []
            for f in range(max(ks) + 1):
                sim.step()
                if f not in ks:
                    continue
                vis = sim.visible()
                placed = [(o, o["hw"]) for o in vis]
                a = compose(sheet, scene, placed, [], chars, LBLUE, f)
                pim = to_image(a, 1)
                c = ks.index(f)
                x0, y0 = 8 + c * (tw + 8), 8 + r * (th_ + lab + 8)
                im.paste(pim.convert("RGB"), (x0, y0 + lab))
                nb = len({o["band"] for o in vis})
                d.text((x0, y0 + 2), f"colpo a {side}, riga {hy}: frame +{f}", fill=(240, 230, 160))
                d.text((x0, y0 + 15), f"{nb} fasce, {len(vis)} celle", fill=(185, 176, 201))
                d.ellipse((x0 + x - 2, y0 + lab + hy - 2, x0 + x + 2, y0 + lab + hy + 2), outline=(230, 80, 80))
                counts.append(f"+{f}: {nb}/{len(vis)}")
            summary.append(f"colpo a {side}, riga {hy} (frame: fasce/celle) " + ", ".join(counts))
            r += 1
    im.save(path)
    return summary


def sprite_sheet_png(sheet: Sheet, path: Path) -> None:
    z = 4
    cw, ch = 2 * CW * z, CH * z
    cols = 8
    rows = (len(sheet.cells) + cols - 1) // cols
    im = Image.new("RGB", (cols * (cw + 8) + 8, rows * (ch + 22) + 8), (40, 32, 56))
    d = ImageDraw.Draw(im)
    for b, px in enumerate(sheet.cells):
        x0 = 8 + (b % cols) * (cw + 8)
        y0 = 8 + (b // cols) * (ch + 22)
        a = sprite_pixels(px, sheet.cols[b])
        rgb = np.zeros(a.shape + (3,), dtype=np.uint8)
        for c in range(16):
            v = PEPTO[c]
            rgb[a == c] = ((v >> 16) & 255, (v >> 8) & 255, v & 255)
        cimg = Image.fromarray(rgb).resize((cw, ch), Image.NEAREST)
        im.paste(cimg, (x0, y0))
        d.text((x0, y0 + ch + 4), f"{b}  (blocco {96 + b})", fill=(220, 220, 220))
    im.save(path)


def bands_png(scene: dict, debug, path: Path) -> None:
    a, placed, lost, caps = debug
    z = 3
    im = to_image(a, z).convert("RGB")
    d = ImageDraw.Draw(im)
    for i, b in enumerate(scene["bands"]):
        d.rectangle((0, b["y"] * z, FIELD_W * z - 1, (b["y"] + span(b)) * z - 1), outline=(70, 70, 160))
        d.text((2, b["y"] * z + 1), f"{i}", fill=(120, 120, 220))

    def box(o, col):
        b = scene["bands"][o["band"]]
        x = o["xf"] // 256
        w = 24
        y = b["y"] + (o["dyf"] >> 8)
        d.rectangle((x * z, y * z, (x + w) * z - 1, (y + CH) * z - 1), outline=col)
        return x, y
    for o, s in placed:
        col = (90, 200, 90) if s in (5, 6, 7) else (230, 200, 60)
        x, y = box(o, col)
        d.text((x * z + 2, (y + CH) * z - 11), str(s), fill=col)
    for o in lost:
        box(o, (220, 60, 60))
    im.save(path)


def write_index3(base: Path) -> None:
    """index.html delle scene a 3 celle: per tema l'anteprima con le note, cosa è fermo e cosa si
    muove e l'ordine in cui togliere le fasce su NTSC."""
    rows = []
    for name in THEMES:
        gif = base / "anteprime" / f"{name}.gif"
        sc = GEN / f"{name}.json"
        nt = base / "anteprime" / f"{name}_note.json"
        if not (gif.exists() and sc.exists() and nt.exists()):
            continue
        scene = json.loads(sc.read_text(encoding="utf-8"))
        note = json.loads(nt.read_text(encoding="utf-8"))
        bands = scene["bands"]
        ys = ", ".join(f"{i}: {b['y']}-{b['y'] + span(b) - 1}" for i, b in enumerate(bands))
        cells = [sum(1 for o in scene["objects"] if o["band"] == i) for i in range(len(bands))]
        pair = scene.get("contact_bands") or []
        extra = (' · <a href="titan_confronto.html">confronto dei pianeti</a>'
                 if name == "titan" and (base / "titan_confronto.html").exists() else "")
        if (base / "anteprime" / f"{name}_onda.png").exists():
            extra += f' · <a href="anteprime/{name}_onda.png">fotogrammi dell\'onda</a>'
        pops = [i for i, b in enumerate(bands) if b.get("pop")]
        pop_txt = f" Fasce a comparsa (spente a riposo): {pops}." if pops else ""
        wave = "".join(f"<br>{w}" for w in note.get("wave", []))
        wave_txt = f'<p class="cmp"><b>Onda, fasce e celle accese:</b>{wave}</p>' if wave else ""
        rows.append(f"""<section><h2>{name.upper()}</h2>
<div class="pair">
<figure><img class="gif" src="anteprime/{name}.gif" alt="{name}"><figcaption>3 celle per fascia, pixel fini ·
<a href="anteprime/{name}_fasce.png">fasce e sprite</a> · <a href="anteprime/{name}_sprite.png">immagini</a> ·
<a href="anteprime/{name}.png">fotogramma</a>{extra}</figcaption></figure></div>
<p>{note['notes'][0]}</p><p class="cmp">{note['notes'][1]}</p>
<p><b>Fermo:</b> {note['moves'][0]}. <b>Si muove:</b> {note['moves'][1]}.</p>
<p><b>Fasce</b> ({len(bands)}, righe del campo) {ys}; celle per fascia {cells};
coppia a contatto: {f"fasce {pair[0]} e {pair[1]}" if pair else "nessuna"}.{pop_txt}</p>{wave_txt}
<p class="drop"><b>Fasce da togliere nell'ordine:</b> {note['drop']}.</p>
<p class="drop"><b>NTSC</b> (<a href="ntsc.html#{name}">disposizioni</a>), minima consigliata: {note.get('ntsc_min', '')}.</p></section>""")
    html = f"""<!DOCTYPE html>
<html lang="it"><head><meta charset="utf-8"><title>PADD - sfondi del C64 a 3 celle</title>
<style>
body {{ background:#15121c; color:#ddd; font:15px/1.45 sans-serif; margin:24px; }}
h1 {{ font-size:22px; }} h2 {{ font-size:17px; margin:6px 0; color:#f0e6a0; }}
section {{ margin:0 0 36px 0; max-width:1320px; }} .pair {{ display:flex; gap:16px; flex-wrap:wrap; }}
figure {{ margin:0; }} a {{ color:#9cb8ff; }}
.gif {{ width:640px; height:400px; image-rendering:pixelated; border:1px solid #333; }}
figcaption {{ color:#b9b0c9; }} .cmp {{ color:#b9b0c9; }} .drop {{ color:#e6d9a8; }}
</style></head><body>
<h1>Sfondi del C64: scene a 3 celle per fascia</h1>
<p>Le scene del motore "sfondo fermo": al più 3 celle per fascia, ognuna sempre sul suo sprite (5, 6
o 7), dietro a palla, icone, racchette e capsule. Con 3 o più sprite del gioco nelle righe di una fascia cade prima
la cella sul 5, poi quella sul 6. Pixel fini (2x1) dappertutto, niente espansione in X né in Y. Una
sola scena per tema: su NTSC il tema tiene un sottoinsieme delle fasce, nell'ordine scritto sotto
(una fascia che finisce oltre la riga 199 non c'è). Partita finta con le capsule che prendono prima
gli sprite 1 e 2; le gif vanno a 50 Hz.</p>
{''.join(rows)}
</body></html>
"""
    write_atomic(base / "index.html", html)


# --------------------------------------------------------------------------------- main

def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser(description="Sfondi animati a sprite del C64")
    ap.add_argument("themes", nargs="*", metavar="tema", help="uno o più di: " + ", ".join(THEMES))
    ap.add_argument("--redraw", action="store_true")
    ap.add_argument("--preview", action="store_true")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--seconds", type=float, default=60.0)
    ap.add_argument("--scene3", action="store_true",
                    help="scene a 3 celle di prova: tutte le uscite in local/c64-backdrops/scene3, i file veri non si toccano")
    ap.add_argument("--out", type=Path, default=None, metavar="CARTELLA",
                    help="come --scene3 ma in CARTELLA (fogli, gen, anteprime, pagine)")
    args = ap.parse_args()
    global SHEETS, GEN, PREVIEW, PAGES
    names = args.themes or list(THEMES)
    for n in names:
        if n not in BUILDERS3:
            ap.error(f"tema sconosciuto: {n} (temi: {', '.join(THEMES)})")
    if args.out is not None or args.scene3:
        base = (args.out if args.out is not None else SCENE3_DIR).resolve()
        SHEETS, GEN = base / "fogli", base / "gen"
    else:
        base = PAGES
    PAGES, PREVIEW = base, base / "anteprime"
    print(f"scene a 3 celle: fogli in {SHEETS}, file per il motore in {GEN}, anteprime in {PREVIEW}")
    bad = False
    for name in names:
        th = build(name)
        sheet, scene = write_outputs(th, args.redraw)
        print(f"{name}: {len(sheet.cells)} immagini, {len(scene['bands'])} fasce, "
              f"{len(scene['objects'])} oggetti, coppia a contatto {scene['contact_bands'] or 'nessuna'}")
        if args.check:
            err, st = run_check(name, sheet, scene, args.seconds)
            nf = st["frames"]
            per = [(max(v), sorted(v)[len(v) // 2]) for v in st["per_band"]]
            print(f"  verifica {args.seconds:.0f} s: celle cadute nel {100.0 * st['lost_frames'] / nf:.1f}% dei "
                  f"frame, in media {st['lost_sum'] / nf:.2f} per frame, al massimo {st['lost_max']}; sprite per "
                  f"fascia (massimo, tipico) {per}")
            for e in err:
                print("  ERRORE:", e)
            bad |= bool(err)
            # disposizioni NTSC: ognuna è una scena NTSC con le sue y, verificata come le altre
            lays = dict(scene.get("ntsc_layouts", {}))
            if "tv" in scene:
                lays["tv"] = scene["tv"]["ntsc"]
                if scene["tv"]["ntsc"] not in scene.get("ntsc_layouts", {}).values():
                    print("  ERRORE: \"tv\" non è una delle ntsc_layouts")
                    bad = True
            for key, lay in lays.items():
                err = check_layout(scene, key, lay)
                if not err:
                    sc = layout_scene(scene, lay)
                    err, _ = run_check(name, sheet, sc, min(args.seconds, 30.0))
                    ys = ", ".join(f"{n}@{y}" for n, y in lay_ys(scene, lay))
                    print(f"  NTSC {key}: fasce PAL@y {ys}" + (" ok" if not err else ""))
                for e in err:
                    print(f"  ERRORE NTSC {key}:", e)
                bad |= bool(err)
        if args.preview:
            preview(name, th, sheet, scene)
            note = {"notes": th.notes, "moves": th.moves, "drop": th.drop, "ntsc_min": th.ntsc_min}
            if name == "guardian":
                note["wave"] = guardian_wave_png(scene, sheet, PREVIEW / f"{name}_onda.png")
            note["ntsc_cells"] = preview_ntsc(name, th, sheet, scene, base / "ntsc")
            write_atomic(PREVIEW / f"{name}_note.json", json.dumps(note, indent=1, ensure_ascii=False) + "\n")
    if args.preview:
        write_index3(base)
        write_ntsc_page(base)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
