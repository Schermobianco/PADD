"""PADD 77: attrezzi comuni dei generatori delle illustrazioni (parte C).

Le grafiche di PADD 77 si disegnano a codice su una tela a indici (320x240 per la storia) con la
tavolozza 77 e retini Bayer 4x4, come le prove approvate in local/padd77-work. I piloti non si
ridisegnano: si convertono dalle illustrazioni sorgenti con la stessa conversione dei ritratti a 8
colori approvati (`gen_portraits8_77.py`), alla misura che serve alla scena.

Sorgenti (fuori da git, solo sul PC di sviluppo):
  C:/DEV/PongWS/local/padd77-work/strumenti/   palette_77.py (36 colori), gen_portraits8_77.py
                                          (scontorno, inquadrature e quantizzazione dei piloti)
  C:/DEV/PongWS/local/padd77-work/ritratti8/sorgenti/*.jpg   le illustrazioni dei piloti (1024x1024)
  (copia in C:/DEV/PongWS/local/padd77/: palette/, portraits/sorgenti/, tools/)

Tutto è deterministico: nessun numero casuale senza seme fisso, così ogni esecuzione scrive gli
stessi file.
"""

from __future__ import annotations

import os
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
# gli strumenti approvati di PADD 77 (tavolozza e conversione dei ritratti); la cartella si può
# cambiare con la variabile PADD77_TOOLS
TOOLS77 = Path(os.environ.get("PADD77_TOOLS", r"C:\DEV\PongWS\local\padd77-work\strumenti"))
sys.path.insert(0, str(TOOLS77))
sys.path.insert(0, str(ROOT / "tools"))

import gen_portraits8_77 as gp  # noqa: E402
from palette_77 import COLORS  # noqa: E402

OUT = ROOT / "assets" / "padd77"
REVIEW = Path(os.environ.get("PADD77_REVIEW", str(ROOT.parent / "review" / "C")))

C = COLORS
BLACK = (0, 0, 0)
W, H = 320, 240
# le illustrazioni della storia finiscono alla riga 203 (sotto vanno le righe di testo), con una
# sfumatura a retino verso il nero come quelle di oggi
ART_BOTTOM = 204
FADE_ROWS = 22

BAYER4 = (np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]], dtype=float) + 0.5) / 16.0
BAYER8 = (np.array([
    [0, 32, 8, 40, 2, 34, 10, 42], [48, 16, 56, 24, 50, 18, 58, 26],
    [12, 44, 4, 36, 14, 46, 6, 38], [60, 28, 52, 20, 62, 30, 54, 22],
    [3, 35, 11, 43, 1, 33, 9, 41], [51, 19, 59, 27, 49, 17, 57, 25],
    [15, 47, 7, 39, 13, 45, 5, 37], [63, 31, 55, 23, 61, 29, 53, 21]], dtype=float) + 0.5) / 64.0

# ruoli dei piloti convertiti (indici di gen_portraits8_77)
BG, INK, DK, MD, LT, AD, AC, HI = gp.BG, gp.INK, gp.DK, gp.MD, gp.LT, gp.AD, gp.AC, gp.HI


def bayer(h: int, w: int, x0: int = 0, y0: int = 0, big: bool = False) -> np.ndarray:
    """Soglie del retino per una zona h x w con l'angolo in (x0, y0) della tela."""
    m = BAYER8 if big else BAYER4
    n = m.shape[0]
    ys = (np.arange(h) + y0) % n
    xs = (np.arange(w) + x0) % n
    return m[ys][:, xs]


class Pic:
    """Tela a indici con la sua tavolozza (al massimo 16 colori, l'indice 0 è il nero)."""

    def __init__(self, pal: list[tuple[int, int, int]], w: int = W, h: int = H):
        assert len(pal) <= 16 and tuple(pal[0]) == BLACK, "indice 0 nero, al massimo 16 colori"
        self.pal = [tuple(int(v) for v in c) for c in pal]
        self.w, self.h = w, h
        self.buf = np.zeros((h, w), dtype=np.uint8)
        self.th = bayer(h, w)
        self.th8 = bayer(h, w, big=True)
        ys, xs = np.mgrid[0:h, 0:w]
        self.ys, self.xs = ys, xs

    # ---------------------------------------------------------------- forme piene

    def rect(self, x0: float, y0: float, x1: float, y1: float, idx: int) -> None:
        a, b = max(0, int(round(x0))), min(self.w, int(round(x1)))
        c, d = max(0, int(round(y0))), min(self.h, int(round(y1)))
        if a < b and c < d:
            self.buf[c:d, a:b] = idx

    def mask_poly(self, pts: list[tuple[float, float]]) -> np.ndarray:
        m = Image.new("L", (self.w, self.h), 0)
        ImageDraw.Draw(m).polygon([(float(x), float(y)) for x, y in pts], fill=255)
        return np.asarray(m) > 127

    def poly(self, pts: list[tuple[float, float]], idx: int, where: np.ndarray | None = None) -> np.ndarray:
        m = self.mask_poly(pts)
        if where is not None:
            m &= where
        self.buf[m] = idx
        return m

    def line(self, pts: list[tuple[float, float]], idx: int, width: int = 1) -> None:
        m = Image.new("L", (self.w, self.h), 0)
        ImageDraw.Draw(m).line([(float(x), float(y)) for x, y in pts], fill=255, width=width)
        self.buf[np.asarray(m) > 127] = idx

    def ellipse(self, cx: float, cy: float, rx: float, ry: float, idx: int, outline: int | None = None) -> None:
        m = Image.new("L", (self.w, self.h), 0)
        ImageDraw.Draw(m).ellipse((cx - rx, cy - ry, cx + rx, cy + ry), fill=255)
        mm = np.asarray(m) > 127
        self.buf[mm] = idx
        if outline is not None:
            self.buf[edge(mm)] = outline

    # ---------------------------------------------------------------- retini

    def dither(self, mask: np.ndarray, amount: np.ndarray | float, idx: int, big: bool = False) -> None:
        """Mette `idx` nei pixel di `mask` dove il retino è sotto `amount` (0 niente, 1 pieno)."""
        th = self.th8 if big else self.th
        sel = mask & (th < amount)
        self.buf[sel] = idx

    def vgrad(self, y0: int, y1: int, stops: list[int], where: np.ndarray | None = None, big: bool = True) -> None:
        """Sfumatura verticale a retino tra gli indici `stops`, dall'alto in basso, nelle righe y0..y1."""
        y0, y1 = max(0, y0), min(self.h, y1)
        n = len(stops) - 1
        th = self.th8 if big else self.th
        for y in range(y0, y1):
            t = (y - y0 + 0.5) / max(1, y1 - y0) * n
            k = min(n - 1, int(t))
            f = t - k
            row = np.where(th[y] < f, stops[k + 1], stops[k]).astype(np.uint8)
            if where is None:
                self.buf[y] = row
            else:
                self.buf[y][where[y]] = row[where[y]]

    def glow(self, cx: float, cy: float, rx: float, ry: float, levels: list[tuple[float, float, int]],
             only: set[int] | None = None, power: float = 2.0) -> None:
        """Alone a retino: per ogni livello (soglia, densità, indice) i pixel con vicinanza al centro
        oltre la soglia prendono l'indice con densità crescente verso il centro."""
        d = (np.abs(self.xs - cx) / rx) ** power + (np.abs(self.ys - cy) / ry) ** power
        v = 1.0 - d ** (1.0 / power)
        ok = v > 0
        if only is not None:
            ok &= np.isin(self.buf, list(only))
        for thr, dens, idx in levels:
            amt = np.clip((v - thr) / max(1e-6, 1.0 - thr), 0, 1) * dens * 1.6
            sel = ok & (v > thr) & (self.th < np.minimum(dens, amt))
            self.buf[sel] = idx

    def rain(self, n: int, seed: int, idx: list[int], over: set[int] | None = None, slope: int = 3,
             length: tuple[int, int] = (4, 8), y_range: tuple[int, int] = (0, ART_BOTTOM),
             x_range: tuple[int, int] | None = None) -> None:
        """Pioggia obliqua: tratti di `length` pixel che vanno di un pixel a sinistra ogni `slope`
        righe; solo sopra gli indici `over` (le insegne e i volti restano puliti)."""
        rng = np.random.default_rng(seed)
        xa, xb = x_range or (0, self.w + 40)
        for _ in range(n):
            x = int(rng.integers(xa, xb))
            y = int(rng.integers(y_range[0] - 10, y_range[1]))
            ln = int(rng.integers(length[0], length[1]))
            c = idx[int(rng.integers(0, len(idx)))]
            for k in range(ln):
                yy, xx = y + k, x - (y + k) // slope
                if y_range[0] <= yy < y_range[1] and 0 <= xx < self.w:
                    if over is None or self.buf[yy, xx] in over:
                        self.buf[yy, xx] = c

    def bottom_fade(self, y1: int = ART_BOTTOM, rows: int = FADE_ROWS, steps: dict[int, int] | None = None) -> None:
        """Sfuma in basso verso il nero: nelle ultime `rows` righe sopra `y1` i pixel scendono di un
        gradino (`steps`, se c'è) o diventano neri, con un retino sempre più fitto; da y1 in giù nero."""
        y0 = y1 - rows
        for y in range(max(0, y0), y1):
            t = (y - y0 + 0.5) / rows
            row = self.buf[y]
            th = self.th[y]
            if steps:
                dim = (th < t * 1.2) & (row != 0)
                row[dim] = np.array([steps.get(int(v), 0) for v in row[dim]], dtype=np.uint8)
            row[th < (t - 0.25) * 1.4] = 0
        self.buf[y1:] = 0

    # ---------------------------------------------------------------- sprite e piloti

    def paste(self, idx: np.ndarray, x0: int, y0: int, lut: dict[int, int], outline_idx: int | None = None,
              no_outline_from: int | None = None) -> np.ndarray:
        """Posa una figura a indici (0 vuoto) traducendo i suoi indici con `lut`; con `outline_idx` un
        contorno di un pixel attorno alla sagoma (non dove la figura sfuma, da `no_outline_from`)."""
        h, w = idx.shape
        full = np.zeros((self.h, self.w), dtype=bool)
        vals = np.zeros((self.h, self.w), dtype=np.int16)
        ya, yb = max(0, y0), min(self.h, y0 + h)
        xa, xb = max(0, x0), min(self.w, x0 + w)
        if ya >= yb or xa >= xb:
            return full
        sub = idx[ya - y0:yb - y0, xa - x0:xb - x0]
        mapped = np.zeros(sub.shape, dtype=np.int16) - 1
        for k, v in lut.items():
            mapped[sub == k] = v
        m = mapped >= 0
        full[ya:yb, xa:xb] = m
        vals[ya:yb, xa:xb] = mapped
        if outline_idx is not None:
            ring = edge(full, outside=True)
            if no_outline_from is not None:
                ring[y0 + no_outline_from:] = False
            self.buf[ring] = outline_idx
        self.buf[full] = vals[full].astype(np.uint8)
        return full

    # ---------------------------------------------------------------- uscita

    def image(self) -> Image.Image:
        return indexed(self.buf, self.pal)

    def save(self, path: Path) -> Image.Image:
        assert int(self.buf.max()) < len(self.pal), (path, int(self.buf.max()), len(self.pal))
        return save_indexed(self.buf, self.pal, path, 16)


def indexed(buf: np.ndarray, pal: list[tuple[int, int, int]]) -> Image.Image:
    im = Image.frombytes("P", (buf.shape[1], buf.shape[0]), buf.astype(np.uint8).tobytes())
    im.putpalette([v for c in pal for v in c])
    return im


def save_indexed(buf: np.ndarray, pal: list[tuple[int, int, int]], path: Path, entries: int) -> Image.Image:
    """PNG a tavolozza a 4 bit come quelli di oggi, con `entries` voci di tavolozza (16 per le
    illustrazioni, 7 o 8 per i ritratti)."""
    pal = list(pal) + [(0, 0, 0)] * (entries - len(pal))
    path.parent.mkdir(parents=True, exist_ok=True)
    im = indexed(buf, pal[:entries])
    im.save(path, bits=4, optimize=False)
    return Image.open(path)


def edge(mask: np.ndarray, outside: bool = False) -> np.ndarray:
    """Bordo di una maschera: i pixel della maschera con un vicino fuori (o, con `outside`, i
    pixel fuori con un vicino dentro), vicinato a 4."""
    p = np.pad(mask, 1)
    if outside:
        d = p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]
        return d & ~mask
    e = p[:-2, 1:-1] & p[2:, 1:-1] & p[1:-1, :-2] & p[1:-1, 2:]
    return mask & ~e


_CLEAN: dict[str, tuple[np.ndarray, np.ndarray]] = {}


def pilot(name: str, w: int, h: int, crop: tuple[float, float, float, float] | None = None,
          flip: bool = False, fade: int | None = None, bottom: int | None = None) -> np.ndarray:
    """Il pilota `name` convertito a w x h con la conversione dei ritratti 77 approvati (indici
    0..7, 0 vuoto). `crop` è il ritaglio della sorgente in frazioni (di serie quello del ritratto
    grande); `fade` le righe della sfumatura a retino in basso, fino alla riga `bottom`."""
    if name not in _CLEAN:
        _CLEAN[name] = gp.extract_clean_source(name)
    clean, ext = _CLEAN[name]
    box = crop or gp.CAST_META[name]["big_crop"]
    bottom = h if bottom is None else bottom
    rgb, e = gp.crop_and_resize(clean, ext, box, w, h, fit_bottom=bottom, top_pad=1, side_pad=0)
    idx = gp.quantize_portrait8(rgb, e, name, small=False)
    if fade:
        idx = gp.apply_bayer_bottom_fade(idx, bottom=bottom, fade_rows=fade)
    return np.fliplr(idx).copy() if flip else idx


def story_pack_size(im: Image.Image) -> int:
    """Byte dell'illustrazione compressa come nella ROM del firmware MiSTer (gen_mister_ui.story_pack)."""
    import gen_mister_ui as mu
    return len(mu.story_pack(list(im.getdata())))


def zoom(im: Image.Image, k: int) -> Image.Image:
    return im.convert("RGB").resize((im.width * k, im.height * k), Image.NEAREST)
