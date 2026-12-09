"""PADD 77: ritratti medi della sfilata del finale (parte C).

Scrive in assets/padd77/characters/portraits/ i 64x72 di assets/characters/portraits:
<nome>_mid.png, <nome>_mid_defeated.png per gli otto personaggi e omega_mid_locked.png (OMEGA in
sagoma finché non è battuto).

Gli indici sono quelli dei ritratti 77 approvati (gen_portraits8_77.py, ritratti8/<nome>_77.png):
0 fondo nero, 1 inchiostro, 2 cromo scuro, 3 acciaio o pelle in ombra, 4 cromo chiaro o pelle in
luce, 5 accento scuro, 6 accento, 7 nucleo; la tavolozza scritta nel PNG è quella del ritratto
grande del personaggio (otto voci). Così i medi seguono qualunque traduzione dei ruoli la parte A
scelga per i grandi.

I medi si convertono dalla sorgente (C:/DEV/PongWS/local/padd77-work/ritratti8/sorgenti) con la stessa
conversione e lo stesso ritaglio dei ritratti grandi. Lo sconfitto non ha una sorgente sua: è il
medio con le luci spente (l'accento scende di un gradino), il segnale che salta in due bande, una
crepa e qualche scintilla, e la figura abbassata di tre righe. Niente stelline: PADD 77 non scherza.

Uso:  C:\\DEV\\PongWS\\.venv\\Scripts\\python tools\\padd77\\gen_portraits_mid_77.py
"""

from __future__ import annotations

import numpy as np
from PIL import Image

from art_77 import AC, AD, BG, DK, HI, INK, LT, MD, OUT, REVIEW, edge, gp, pilot, save_indexed, zoom

DIR = OUT / "characters" / "portraits"
MID_W, MID_H = 64, 72
NAMES = ["arcade", "titan", "hammer", "twist", "blaster", "rush", "guardian", "omega"]
FADE = 10


def mid(name: str) -> np.ndarray:
    idx = pilot(name, MID_W, MID_H, fade=FADE if name != "omega" else None, bottom=MID_H - 1)
    idx = gp.apply_cut_edge_fade(idx, edge_cols=4)
    idx[MID_H - 1:] = BG
    return idx


def eye_of(idx: np.ndarray) -> tuple[int, int]:
    """Centro dell'occhio di OMEGA: i nuclei accesi nella parte centrale del volto."""
    h, w = idx.shape
    ys, xs = np.nonzero(idx == HI)
    sel = (xs > w * 0.3) & (xs < w * 0.7) & (ys > h * 0.15) & (ys < h * 0.6)
    if not sel.any():
        return w // 2, int(h * 0.4)
    return int(round(xs[sel].mean())), int(round(ys[sel].mean()))


def defeated(name: str, idx: np.ndarray) -> np.ndarray:
    rng = np.random.default_rng(sum(map(ord, name)))
    h, w = idx.shape
    out = np.zeros_like(idx)
    out[3:] = idx[:-3]                                          # la figura si abbassa
    dim = {HI: AC, AC: AD, AD: DK, LT: MD if name not in ("hammer", "blaster") else LT}
    lit = out.copy()
    for a, b in dim.items():
        out[lit == a] = b
    # il segnale salta: due bande spostate di lato
    for y0, d in ((int(h * 0.30) + int(rng.integers(0, 4)), 2), (int(h * 0.58) + int(rng.integers(0, 4)), -3)):
        out[y0:y0 + 2] = np.roll(out[y0:y0 + 2], d, axis=1)
    # una crepa che scende in diagonale sul volto, con il bordo chiaro
    fg = out != BG
    x = int(w * 0.5) + int(rng.integers(-6, 7))
    y = int(h * 0.12)
    for _ in range(26):
        if 0 <= y < h and 0 <= x < w and fg[y, x]:
            out[y, x] = INK
            if x + 1 < w and fg[y, x + 1]:
                out[y, x + 1] = LT if name not in ("hammer", "blaster") else MD
        y += 1
        x += int(rng.integers(-1, 2))
    # scintille sul bordo della sagoma
    ring = edge(fg)
    ys, xs = np.nonzero(ring & (np.arange(h)[:, None] < h * 0.7))
    for k in rng.choice(len(ys), size=min(6, len(ys)), replace=False):
        out[ys[k], xs[k]] = HI
    out[h - 1:] = BG
    return out


def locked(idx: np.ndarray) -> np.ndarray:
    """OMEGA in sagoma: tutto inchiostro, il bordo in cromo scuro, accesa solo la zona dell'occhio."""
    out = np.where(idx != BG, INK, BG).astype(np.uint8)
    out[edge(idx != BG)] = DK
    ex, ey = eye_of(idx)
    ys, xs = np.mgrid[0:idx.shape[0], 0:idx.shape[1]]
    near = (xs - ex) ** 2 + (ys - ey) ** 2 <= 5 ** 2
    keep = near & np.isin(idx, [AD, AC, HI])
    out[keep] = idx[keep]
    return out


def main() -> None:
    sheet = Image.new("RGB", (8 * 70, 3 * 78), (24, 24, 40))
    for i, name in enumerate(NAMES):
        pal = list(gp.portrait_palette_png(name))
        m = mid(name)
        d = defeated(name, m)
        outs = [(m, f"{name}_mid"), (d, f"{name}_mid_defeated")]
        if name == "omega":
            outs.append((locked(m), "omega_mid_locked"))
        for j, (buf, fname) in enumerate(outs):
            im = save_indexed(buf, pal, DIR / f"{fname}.png", 8)
            sheet.paste(im.convert("RGB"), (i * 70 + 3, j * 78 + 3))
    REVIEW.mkdir(parents=True, exist_ok=True)
    zoom(sheet, 3).save(REVIEW / "ritratti_mid_77_3x.png")
    print(f"ritratti medi in {DIR}")


if __name__ == "__main__":
    main()
