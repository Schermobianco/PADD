"""PADD 77: illustrazioni della storia e della fine di OMEGA (parte C).

Scrive in assets/padd77/ le stesse illustrazioni di assets/story e assets/ending, con gli stessi
formati: PNG a tavolozza 320x240, al massimo 16 colori, indice 0 nero (sul MiSTer è "niente
sfondo"), disegno fino alla riga 203 e nero sotto, dove vanno le righe del testo.

  story/intro_city.png      Neo Arcadia 2077: la colonia a cilindro in orbita, vista dallo spazio
                            (nome nuovo, al posto di intro_glass); dall'immagine dipinta arcadia.jpeg
  story/intro_arena.png     il campo di vetro della Grid League sotto la cupola sullo scafo, con lo
                            spazio sopra (nome nuovo); dall'immagine dipinta arena.jpeg
  story/intro_omega.png     OMEGA, la macchina che governa la colonia (in cielo il lato opposto del
                            cilindro); dall'immagine dipinta omega.jpeg
  story/ending_<pilota>.png i sette finali: il pilota esce libero (testi di story_77.json)
  ending/omega_plug.png     la spina strappata: colori 11-15 scintilla e spia (PLUG_SPARK di ending_ui.rs)
  ending/omega_rack.png     il rack di OMEGA che si spegne: 10-12 circuiti e luci della città che si
                            spengono con loro (RACK_CIRCUITS), 13-15 l'occhio (RACK_EYE)

intro_group è della parte A (dall'immagine di gruppo approvata). I gruppi di colori da scrivere in
`images` di story.json sono in tools/padd77/story_groups_77.json (scritto qui, tutti "none": oggi
story.rs vuole solo "none").

Sorgenti: la tavolozza e la conversione dei piloti di local/padd77-work/strumenti (vedi art_77.py); le
scene sono disegnate a codice, tranne intro_city, intro_arena e intro_omega, convertite dalle immagini dipinte
(4:3, nero sotto l'85% dell'altezza) in C:/DEV/PongWS/local/padd77 (fuori da git; la cartella si può
cambiare con la variabile PADD77_PAINTED): `painted` sceglie i 15 colori della tavolozza 77 che le
rendono meglio, più il nero, e le porta a 320x240 con un retino Bayer leggero. Anteprime in review/C (fuori dal repository) con i testi di
story_77.json (C:/DEV/PongWS/local/padd77-work/testi/story_77.json).

Uso:  C:\\DEV\\PongWS\\.venv\\Scripts\\python tools\\padd77\\gen_story_77.py
"""

from __future__ import annotations

import json
import math
import os
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

from art_77 import (AC, AD, ART_BOTTOM, C, DK, HI, INK, LT, MD, OUT, REVIEW, ROOT, Pic, edge, gp, pilot,
                    story_pack_size, zoom)

STORY_TEXT = Path(r"C:\DEV\PongWS\local\padd77-work\testi\story_77.json")
FONT = ROOT / "assets" / "fonts" / "PressStart2P-Regular.ttf"

GROUPS: dict[str, dict[str, dict]] = {}
PAINTED = Path(os.environ.get("PADD77_PAINTED", "C:/DEV/PongWS/local/padd77"))


def group(name: str, **ranges: tuple[int, int]) -> None:
    GROUPS[name] = {k: {"range": [a, b], "anim": "none"} for k, (a, b) in ranges.items()}


# ==================================================================== pezzi di città


def sky(p: Pic, stops: list[int], y0: int = 0, y1: int = 170) -> None:
    p.vgrad(y0, y1, stops)


def tower_row(p: Pic, seed: int, x0: int, x1: int, base: int, hmin: int, hmax: int, wmin: int, wmax: int,
              body: int, windows: list[tuple[int, float]] = (), rim: int | None = None, rim_left: bool = False,
              gap: tuple[int, int] = (0, 3), win: tuple[int, int, int, int] = (2, 1, 4, 3),
              spires: float = 0.0, spire_idx: int | None = None, skip: tuple[int, int] | None = None) -> list:
    """Una fila di torri da x0 a x1 con la base alla riga `base`: corpo, finestre rade (indice e
    probabilità), bordo illuminato `rim` su un lato, antenne. Ritorna i riquadri (x, y, w)."""
    rng = np.random.default_rng(seed)
    x = x0
    out = []
    while x < x1:
        w = int(rng.integers(wmin, wmax + 1))
        h = int(rng.integers(hmin, hmax + 1))
        if skip and skip[0] <= x + w // 2 <= skip[1]:
            x += w
            continue
        top = base - h
        p.rect(x, top, x + w, base, body)
        # cima a gradoni su qualche torre
        if rng.random() < 0.35 and w > 8:
            s = int(rng.integers(2, max(3, w // 3)))
            p.rect(x + s, top - 4, x + w - s, top, body)
        if rim is not None:
            ex = x if rim_left else x + w - 1
            p.rect(ex, top, ex + 1, base, rim)
            p.rect(x, top, x + w, top + 1, rim)
        if rng.random() < spires and w > 6:
            ax = x + w // 2
            sh = int(rng.integers(5, 16))
            p.rect(ax, top - sh, ax + 1, top, body)
            if spire_idx is not None:
                p.rect(ax, top - sh, ax + 1, top - sh + 1, spire_idx)
        ww, wh, sx, sy = win
        for wy in range(top + 3, base - 2, sy):
            for wx in range(x + 2, x + w - 2, sx):
                r = rng.random()
                acc = 0.0
                for idx, pr in windows:
                    acc += pr
                    if r < acc:
                        p.rect(wx, wy, wx + ww, wy + wh, idx)
                        break
        out.append((x, top, w))
        x += w + int(rng.integers(gap[0], gap[1] + 1))
    return out


def neon_sign(p: Pic, x: int, y: int, w: int, h: int, core: int, mid: int, halo: int, seed: int,
              vertical: bool = True, frame: int | None = None, glow: bool = True) -> None:
    """Insegna al neon: alone a retino, cornice e segni astratti (niente scritte vere)."""
    if glow:
        p.glow(x + w / 2, y + h / 2, w / 2 + 7, h / 2 + 7, [(0.0, 0.42, halo)], only=None)
    p.rect(x, y, x + w, y + h, 0 if frame is None else frame)
    p.rect(x, y, x + w, y + 1, mid)
    p.rect(x, y + h - 1, x + w, y + h, mid)
    p.rect(x, y, x + 1, y + h, mid)
    p.rect(x + w - 1, y, x + w, y + h, mid)
    rng = np.random.default_rng(seed)
    if vertical:
        yy = y + 3
        while yy + 4 < y + h - 2:
            gh = int(rng.integers(3, 6))
            glyph(p, x + 2, yy, w - 4, gh, core, rng)
            yy += gh + 2
    else:
        xx = x + 3
        while xx + 4 < x + w - 2:
            gw = int(rng.integers(3, 6))
            glyph(p, xx, y + 2, gw, h - 4, core, rng)
            xx += gw + 2


def glyph(p: Pic, x: int, y: int, w: int, h: int, idx: int, rng: np.random.Generator) -> None:
    """Un segno astratto a tratti orizzontali e verticali (sembra una lettera, non lo è)."""
    if w < 2 or h < 2:
        return
    kind = int(rng.integers(0, 6))
    if kind == 0:
        p.rect(x, y, x + w, y + 1, idx)
        p.rect(x + w // 2, y, x + w // 2 + 1, y + h, idx)
    elif kind == 1:
        p.rect(x, y, x + 1, y + h, idx)
        p.rect(x, y + h - 1, x + w, y + h, idx)
        p.rect(x + w - 1, y + h // 2, x + w, y + h, idx)
    elif kind == 2:
        p.rect(x, y, x + w, y + 1, idx)
        p.rect(x, y + h - 1, x + w, y + h, idx)
        p.rect(x, y + h // 2, x + w - 1, y + h // 2 + 1, idx)
    elif kind == 3:
        p.rect(x, y, x + 1, y + h, idx)
        p.rect(x + w - 1, y, x + w, y + h, idx)
        p.rect(x, y + h // 2, x + w, y + h // 2 + 1, idx)
    elif kind == 4:
        p.rect(x, y, x + w, y + 1, idx)
        p.rect(x + w - 1, y, x + w, y + h, idx)
    else:
        p.rect(x + w // 2, y, x + w // 2 + 1, y + h, idx)
        p.rect(x, y + h // 3, x + w, y + h // 3 + 1, idx)


def car(p: Pic, x: int, y: int, d: int, body: int, head: int, tail: int, trail: int | None = None,
        tlen: int = 14) -> None:
    """Auto volante di profilo: `d` +1 va a destra (fari davanti a destra), -1 a sinistra."""
    p.rect(x - 4, y, x + 5, y + 2, body)
    p.rect(x - 2, y - 1, x + 3, y, body)
    front, back = (x + 4, x - 4) if d > 0 else (x - 4, x + 4)
    p.rect(front, y, front + 1, y + 1, head)
    p.rect(back, y + 1, back + 1, y + 2, tail)
    if trail is not None:
        for k in range(1, tlen):
            if k % 2 == 0 or k < 4:
                xx = back - d * k
                if 0 <= xx < p.w:
                    p.buf[y + 1, xx] = trail


def reflections(p: Pic, y0: int, y1: int, src_y: int, over: set[int], seed: int, keep: set[int],
                amount: float = 0.55) -> None:
    """Strada bagnata: le luci della riga `src_y` (indici in `keep`) colano in giù a tratti."""
    rng = np.random.default_rng(seed)
    row = p.buf[src_y].copy()
    for x in range(p.w):
        v = int(row[x])
        if v not in keep:
            continue
        for y in range(y0, y1):
            if rng.random() < amount * (1 - (y - y0) / (y1 - y0) * 0.8) and p.buf[y, x] in over:
                p.buf[y, x] = v


# ==================================================================== intro_city


def stars(p: Pic, n: int, seed: int, idx: list[int], over: set[int], y_range: tuple[int, int] = (0, ART_BOTTOM),
          x_range: tuple[int, int] = (0, 320)) -> None:
    """Stelle: punti singoli (qualcuna a croce) sugli indici `over`, colori presi da `idx`."""
    rng = np.random.default_rng(seed)
    for _ in range(n):
        x = int(rng.integers(x_range[0], x_range[1]))
        y = int(rng.integers(y_range[0], y_range[1]))
        c = idx[int(rng.integers(0, len(idx)))]
        if p.buf[y, x] in over:
            p.buf[y, x] = c
            if rng.random() < 0.06 and 1 <= x < 319 and 1 <= y < 239:
                for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
                    if p.buf[y + dy, x + dx] in over:
                        p.buf[y + dy, x + dx] = idx[-1]


def far_side(p: Pic, cx: float, cy: float, radii: list[float], idx: list[int], over: set[int], seed: int,
             step: int = 3, fill: float = 0.55) -> None:
    """Le luci del lato opposto del cilindro, in cielo: archi di punti attorno al punto di fuga
    dell'asse (cx, cy), a quartieri (tratti accesi e buchi), solo sopra gli indici `over`."""
    rng = np.random.default_rng(seed)
    for k, r in enumerate(radii):
        n = int(math.pi * r / step)
        on = True
        run = 0
        for i in range(n):
            if run <= 0:
                on = rng.random() < fill
                run = int(rng.integers(4, 14))
            run -= 1
            if not on:
                continue
            a = math.pi * (i + 0.5) / n
            x = int(round(cx - math.cos(a) * r))
            y = int(round(cy - math.sin(a) * r))
            if 0 <= x < p.w and 0 <= y < ART_BOTTOM and p.buf[y, x] in over:
                p.buf[y, x] = idx[(k + i // 7) % len(idx)]


def intro_city() -> Pic:
    """Neo Arcadia vista dallo spazio: il cilindro della colonia di traverso, il tappo vicino con il
    porto al centro e le navette che ci arrivano, le finestre lunghe con la città accesa dentro (e la
    pioggia), il pianeta sotto."""
    pal = [(0, 0, 0), C["nero_notte"], C["grafite_notte"], C["acciaio_scuro"], C["cromo_medio"],
           C["acciaio_freddo"], C["cielo_medio"], C["orizzonte_viola"], C["magenta_prof"], C["magenta_scuro"],
           C["magenta_neon"], C["ciano_scuro"], C["ciano_neon"], C["ambra_scuro"], C["cromo_spec"],
           C["bianco_neon"]]
    p = Pic(pal)
    group("intro_city", space=(1, 2), hull=(2, 6), glass=(6, 8), planet=(8, 10), neon=(10, 13),
          lights=(13, 16))
    p.rect(0, 0, 320, 240, 0)
    # il pianeta in basso a sinistra: disco viola a bande, bordo dell'atmosfera magenta
    pcx, pcy, pr = 70, 372, 236
    disk = (p.xs - pcx) ** 2 + (p.ys - pcy) ** 2 <= pr * pr
    p.buf[disk] = 8
    d = np.sqrt((p.xs - pcx) ** 2 + (p.ys - pcy) ** 2)
    band = disk & (((p.ys + (p.xs // 5)) // 7) % 3 == 0)
    p.dither(band, 0.45, 7)
    p.dither(disk & (d > pr - 10), 0.5, 9)
    p.buf[disk & (d > pr - 2)] = 10
    halo = (~disk) & (d < pr + 9)
    p.dither(halo, np.clip((pr + 9 - d) / 9, 0, 1) * 0.55, 9)
    # stelle
    stars(p, 420, 3, [1, 1, 4, 5, 14, 15], over={0})
    # il cilindro: asse dal tappo lontano (sinistra, piccolo) al tappo vicino (destra, grande)
    X0, X1 = 22, 226
    cy0, cy1 = 64, 96
    r0, r1 = 34, 74
    for x in range(X0, X1):
        t = (x - X0) / (X1 - X0)
        cy, r = lerp(cy0, cy1, t), lerp(r0, r1, t)
        for y in range(int(cy - r), int(cy + r) + 1):
            if not 0 <= y < ART_BOTTOM:
                continue
            s = max(-1.0, min(1.0, (y - cy) / r))
            th = math.degrees(math.asin(s)) + 90          # 0 in alto, 180 in basso
            strip = int(th // 60)                          # 0 terra, 1 finestra, 2 terra
            light = 1 - th / 180                          # luce dall'alto
            v = float(p.th8[y, x])
            if strip == 1:
                # vetro della finestra lunga: blu scuro, la città accesa dentro a file lungo l'asse
                p.buf[y, x] = 6 if v < 0.75 else 2
                local = (th - 60) / 60
                row = int(local * 9)
                if (x * 7 + row * 13) % 11 < 3 and (y * 3 + x) % 3 == 0:
                    p.buf[y, x] = [11, 10, 13, 12, 7][(x // 9 + row) % 5]
                if abs(local - 0.18) < 0.03 and v < 0.6:
                    p.buf[y, x] = 5                        # riflesso lungo il vetro
            else:
                # scafo a piastre, illuminato dall'alto
                lv = light * 0.95 if strip == 0 else light * 0.7
                p.buf[y, x] = 4 if v < lv - 0.35 else (3 if v < lv + 0.15 else 2)
                if (x - X0) % 17 == 0:
                    p.buf[y, x] = 2                        # anelli delle sezioni
        # bordo in alto illuminato
        yt = int(cy - r)
        if 0 <= yt < ART_BOTTOM:
            p.buf[yt, x] = 5
    # le cerniere fra terra e finestre: due linee lungo l'asse
    for deg in (60, 120):
        pts = []
        for x in range(X0, X1, 6):
            t = (x - X0) / (X1 - X0)
            cy, r = lerp(cy0, cy1, t), lerp(r0, r1, t)
            pts.append((x, cy + r * math.sin(math.radians(deg - 90))))
        p.line(pts, 2)
    # luci di posizione lungo le cerniere
    for x in range(X0 + 8, X1, 22):
        t = (x - X0) / (X1 - X0)
        cy, r = lerp(cy0, cy1, t), lerp(r0, r1, t)
        y = int(cy + r * math.sin(math.radians(-30)))
        p.rect(x, y - 1, x + 2, y + 1, 10 if (x // 22) % 2 else 12)
    # il tappo lontano: un bordo appena visibile
    p.ellipse(X0, cy0, 9, r0, 2)
    p.line([(X0, cy0 - r0), (X0, cy0 + r0)], 3)
    # il tappo vicino: anelli, raggi e il porto al centro
    ex, ey, erx, ery = X1, cy1, 34, r1
    p.ellipse(ex, ey, erx, ery, 3, outline=5)
    p.dither(p.mask_poly([(ex - erx, ey - ery), (ex, ey - ery), (ex, ey + ery), (ex - erx, ey + ery)])
             & (p.buf == 3), 0.35, 2)
    for k in (0.78, 0.55):
        m = Image.new("L", (p.w, p.h), 0)
        ImageDraw.Draw(m).ellipse((ex - erx * k, ey - ery * k, ex + erx * k, ey + ery * k), outline=255)
        p.buf[np.asarray(m) > 127] = 2
    for a in range(0, 360, 30):
        x2 = ex + math.cos(math.radians(a)) * erx * 0.95
        y2 = ey + math.sin(math.radians(a)) * ery * 0.95
        p.line([(ex + math.cos(math.radians(a)) * erx * 0.2, ey + math.sin(math.radians(a)) * ery * 0.2),
                (x2, y2)], 2)
    for a in range(0, 360, 20):
        x2 = ex + math.cos(math.radians(a)) * erx * 0.9
        y2 = ey + math.sin(math.radians(a)) * ery * 0.9
        p.rect(x2, y2, x2 + 1, y2 + 1, 13 if a % 40 else 12)
    p.glow(ex + 2, ey, 22, 30, [(0.0, 0.35, 11), (0.5, 0.5, 12)], only={2, 3, 5})
    p.ellipse(ex + 1, ey, 6, 12, 2, outline=12)
    p.ellipse(ex + 1, ey, 3, 6, 15)
    # navette che arrivano al porto, con le scie
    rng = np.random.default_rng(21)
    for k in range(9):
        sx = int(rng.integers(262, 330))
        sy = int(rng.integers(20, 190))
        tx, ty = ex + 2, ey
        n = 14
        for i in range(1, n):
            t = i / n * 0.45
            x, y = lerp(sx, tx, t), lerp(sy, ty, t)
            if i % 2 == 0 and 0 <= int(y) < ART_BOTTOM and 0 <= int(x) < 320 and p.buf[int(y), int(x)] in (0, 1, 8, 9):
                p.buf[int(y), int(x)] = 11 if k % 3 else 9
        x, y = lerp(sx, tx, 0.47), lerp(sy, ty, 0.47)
        p.rect(x - 1, y, x + 2, y + 1, 4)
        p.rect(x - 1, y, x, y + 1, 15)
    p.bottom_fade(steps={15: 14, 14: 4, 5: 4, 4: 3, 3: 2, 2: 1, 12: 11, 11: 6, 10: 9, 9: 8, 7: 8, 13: 3, 6: 1})
    return p


# ==================================================================== intro_arena


def crowd(p: Pic, x0: int, x1: int, y: int, idx: int, seed: int, under: set[int] | None = None) -> None:
    """Una fila di spettatori in controluce: teste e spalle nere che stanno sulla riga y."""
    rng = np.random.default_rng(seed)
    x = x0
    while x < x1:
        w = int(rng.integers(4, 7))
        hh = int(rng.integers(0, 3))
        p.rect(x, y - 3 - hh, x + w, y, idx)                       # spalle
        p.rect(x + 1, y - 6 - hh, x + w - 1, y - 3 - hh, idx)      # testa
        if rng.random() < 0.15:                                    # braccio alzato
            p.rect(x + w - 1, y - 10 - hh, x + w, y - 4 - hh, idx)
        x += w + int(rng.integers(0, 2))


def lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


def intro_arena() -> Pic:
    """Il campo di vetro della Grid League sotto la cupola sullo scafo: le costole della cupola, lo
    spazio con il pianeta sopra, le gradinate in controluce, la griglia e il campo con la partita."""
    pal = [(0, 0, 0), C["grafite_notte"], C["acciaio_scuro"], C["cromo_medio"], C["acciaio_freddo"],
           C["ciano_profondo"], C["ciano_scuro"], C["ciano_neon"], C["ciano_core"], C["magenta_prof"],
           C["magenta_scuro"], C["magenta_neon"], C["magenta_core"], C["ambra_scuro"], C["giallo_neon"],
           C["bianco_neon"]]
    p = Pic(pal)
    group("intro_arena", hull=(1, 5), glass=(5, 9), planet=(9, 13), lights=(13, 16))
    FX0, FX1, FY0, FY1 = 64, 256, 70, 100          # gradinata di fondo
    p.rect(0, 0, 320, 240, 0)
    # lo spazio oltre la cupola: il pianeta in alto a destra e le stelle
    pcx, pcy, pr = 262, -128, 190
    d = np.sqrt((p.xs - pcx) ** 2 + (p.ys - pcy) ** 2)
    disk = d <= pr
    p.buf[disk] = 9
    p.dither(disk & ((((p.ys * 2 + p.xs) // 9) % 3) == 0), 0.5, 10)
    p.buf[disk & (d > pr - 2)] = 11
    p.dither((~disk) & (d < pr + 8), np.clip((pr + 8 - d) / 8, 0, 1) * 0.5, 10)
    stars(p, 260, 9, [1, 2, 3, 4, 15], over={0}, y_range=(0, FY0))
    # la cupola: costole a meridiano e a parallelo, viste da dentro
    DCX, DCY = 160, 132
    for rx in (250, 176, 104, 34):
        m = Image.new("L", (p.w, p.h), 0)
        ImageDraw.Draw(m).ellipse((DCX - rx, DCY - 132, DCX + rx, DCY + 132), outline=255, width=2)
        mm = (np.asarray(m) > 127) & (p.ys < FY1)
        p.buf[mm] = 2
        p.buf[mm & (p.xs < DCX) & (p.th < 0.4)] = 3
    for k in (0.66, 0.34):
        m = Image.new("L", (p.w, p.h), 0)
        ImageDraw.Draw(m).ellipse((DCX - 260 * k - 90, DCY - 132 * (1 - k) - 40, DCX + 260 * k + 90,
                                   DCY + 132 * (1 - k) + 40), outline=255, width=1)
        p.buf[(np.asarray(m) > 127) & (p.ys < FY1 - 6)] = 2
    # riflessi sul vetro della cupola: retino leggero lungo due spicchi
    for x0 in (40, 214):
        sl = p.mask_poly([(x0, 0), (x0 + 22, 0), (x0 + 40, FY0), (x0 + 26, FY0)])
        p.dither(sl & np.isin(p.buf, [0]), 0.12, 2)
    # fari sulle costole, con l'alone
    for x, y in ((92, 20), (160, 8), (228, 20), (40, 52), (280, 52)):
        p.glow(x, y + 3, 16, 10, [(0.0, 0.35, 1), (0.5, 0.5, 2)], only={0, 1})
        p.rect(x - 3, y, x + 4, y + 3, 4)
        p.rect(x - 2, y + 1, x + 3, y + 2, 15)
    # gradinate: la parete di fondo e le pareti laterali in prospettiva, con il pubblico
    p.rect(FX0, FY0, FX1, FY1, 1)
    p.poly([(-1, 34), (FX0, FY0), (FX0, FY1), (-1, 170)], 1)
    p.poly([(321, 34), (FX1, FY0), (FX1, FY1), (321, 170)], 1)
    p.rect(FX0, FY0, FX0 + 1, FY1, 2)
    p.rect(FX1 - 1, FY0, FX1, FY1, 2)
    p.line([(-1, 34), (FX0, FY0), (FX1, FY0), (321, 34)], 3)
    for k, ty in enumerate((84, 98)):
        p.glow(160, ty - 5, 110, 7, [(0.0, 0.45, 2), (0.5, 0.5, 3)], only={1})
        crowd(p, FX0 + 2, FX1 - 2, ty, 0, seed=10 + k)
        rail = 11 if k == 0 else 7
        p.rect(FX0, ty, FX1, ty + 1, rail)
        p.rect(FX0, ty + 1, FX1, ty + 2, 10 if k == 0 else 6)
        h = (ty - FY0) / (FY1 - FY0)
        for side in (0, 1):
            xa, xb = (0, FX0) if side == 0 else (FX1, 320)
            for x in range(xa, xb):
                t = (x - xa) / (xb - xa) if side == 0 else (xb - 1 - x) / (xb - xa)
                y_near = lerp(34, 170, h)
                y = int(round(lerp(y_near, ty, t)))
                if 0 <= y < 239:
                    s = 1 + int((1 - t) * 3)
                    if (x // s * 7 + k * 5) % 5 < 3:
                        hh = 3 + int((1 - t) * 6) + (x // s * 13 + k) % 3
                        p.rect(x, y - hh, x + 1, y, 0)
                    p.buf[y, x] = rail
                    p.buf[y + 1, x] = 10 if k == 0 else 6
    # pavimento con la griglia della Grid League in prospettiva
    VX, VY = 160, -60
    floor = p.poly([(FX0, FY1), (FX1, FY1), (360, 210), (-40, 210)], 1)
    p.vgrad(FY1, 205, [1, 1, 2], where=floor)
    for k in range(-9, 10):
        xb = 160 + k * 40
        p.line([(lerp(VX, xb, (FY1 - VY) / (210 - VY)), FY1), (xb, 210)], 9)
    for k in range(8):
        t = (k / 7) ** 1.8
        y = int(round(lerp(FY1 + 3, 205, t)))
        x0 = lerp(FX0, -40, (y - FY1) / (210 - FY1))
        p.line([(x0, y), (320 - x0, y)], 9)
    # il campo di vetro: lastra in prospettiva con lo spessore davanti
    top_y, bot_y = 114, 176
    tl, tr, bl, br = (98, top_y), (222, top_y), (36, bot_y), (284, bot_y)
    glass = p.mask_poly([tl, tr, br, bl])
    p.dither(glass, 0.5, 5)
    p.dither(glass & (p.ys > 150), 0.25, 6)
    p.poly([bl, br, (284, bot_y + 7), (36, bot_y + 7)], 5)
    p.rect(36, bot_y + 6, 285, bot_y + 7, 6)
    p.line([tl, tr], 7)
    p.line([tl, bl], 7)
    p.line([tr, br], 7)
    p.line([bl, br], 8)
    # il pianeta e le stelle riflessi nel vetro del campo
    for xs, w in ((70, 6), (90, 2), (214, 5), (232, 2)):
        m = p.mask_poly([(xs + 40, top_y + 1), (xs + 40 + w, top_y + 1), (xs + w, bot_y - 1), (xs, bot_y - 1)]) & glass
        p.dither(m, 0.6, 6)
    p.dither(glass & ((p.xs - 200) ** 2 / 900 + (p.ys - 122) ** 2 / 25 < 1), 0.5, 10)
    # mezzeria tratteggiata, racchette e palla
    for k in range(12):
        t0, t1 = k / 12, (k + 0.5) / 12
        p.line([(160, lerp(top_y + 2, bot_y - 2, t0)), (160, lerp(top_y + 2, bot_y - 2, t1))], 8)
    p.rect(82, 134, 86, 152, 11)
    p.rect(83, 135, 85, 151, 12)
    p.rect(232, 128, 236, 146, 7)
    p.rect(233, 129, 235, 145, 8)
    p.rect(196, 140, 199, 143, 15)
    for k in range(1, 5):
        p.buf[141, 196 - 3 * k] = 6
    # fasci di luce dei fari sul campo
    beams = np.zeros((240, 320), dtype=bool)
    for x0, x1, x2, x3 in ((90, 96, 96, 150), (226, 232, 172, 226)):
        beams |= p.mask_poly([(x0, 22), (x1, 22), (x3, 200), (x2, 200)])
    p.dither(beams & np.isin(p.buf, [1, 2]) & (p.ys > FY0), 0.18, 2)
    p.bottom_fade(steps={8: 7, 7: 6, 6: 5, 5: 1, 2: 1, 9: 1, 11: 10, 10: 9, 15: 4, 4: 3, 3: 2})
    return p


# ==================================================================== intro_omega


def glitch_rows(idx: np.ndarray, bands: list[tuple[int, int, int]]) -> np.ndarray:
    """Bande orizzontali spostate (riga, spessore, spostamento): il segnale di OMEGA che salta."""
    out = idx.copy()
    for y0, hh, d in bands:
        out[y0:y0 + hh] = np.roll(idx[y0:y0 + hh], d, axis=1)
    return out


def intro_omega() -> Pic:
    pal = [(0, 0, 0), C["nero_notte"], C["acciaio_scuro"], C["acciaio_freddo"], C["cromo_spec"],
           (123, 35, 140), (224, 64, 255), (255, 214, 255), C["cielo_zenit"], C["cielo_medio"],
           C["orizzonte_viola"], C["magenta_prof"], C["grafite_notte"], C["ciano_profondo"], C["ciano_scuro"],
           C["cromo_medio"]]
    p = Pic(pal)
    group("intro_omega", omega=(1, 8), sky=(8, 12), city=(12, 16))
    sky(p, [0, 8, 8, 9, 10, 11], 0, 200)
    # in cielo le luci del lato opposto del cilindro della colonia
    far_side(p, 160, 250, [200, 222, 246], [14, 13, 15], over={0, 8, 9}, seed=8)
    # il monolite: uno schermo enorme sopra la città, con la cornice e i cavi che scendono
    mx0, mx1, my0, my1 = 74, 246, 6, 176
    p.rect(mx0 - 4, my0 - 3, mx1 + 4, my1 + 6, 1)
    p.rect(mx0 - 4, my0 - 3, mx0 - 3, my1 + 6, 15)
    p.rect(mx1 + 3, my0 - 3, mx1 + 4, my1 + 6, 2)
    p.rect(mx0 - 4, my0 - 3, mx1 + 4, my0 - 2, 15)
    p.rect(mx0, my0, mx1, my1, 0)
    # griglia spenta dello schermo
    for y in range(my0 + 2, my1, 4):
        p.rect(mx0, y, mx1, y + 1, 12)
    # il volto di OMEGA a tutto schermo, con le righe dell'ologramma e i salti del segnale
    face = pilot("omega", mx1 - mx0, my1 - my0 - 4, crop=(0.06, 0.04, 0.94, 0.92))
    face = glitch_rows(face, [(28, 3, 5), (61, 2, -4), (104, 4, 6), (139, 2, -5)])
    hol = face.copy()
    dim = {gp_i: d for gp_i, d in ((LT, MD), (MD, DK), (DK, INK), (HI, AC), (AC, AD))}
    for y in range(0, hol.shape[0], 3):
        row = hol[y]
        for a, b in dim.items():
            row[face[y] == a] = b
    p.paste(hol, mx0, my0 + 2, {INK: 1, DK: 2, MD: 3, LT: 4, AD: 5, AC: 6, HI: 7})
    # cavi dal monolite giù nella città
    for x0, x1 in ((90, 40), (110, 96), (212, 228), (232, 290), (160, 150)):
        pts = [(x0 + (x1 - x0) * t + math.sin(t * 3.1) * 6, my1 + 6 + t * 40) for t in np.linspace(0, 1, 12)]
        p.line(pts, 1, width=2)
    # la città ai suoi piedi, nel bagliore magenta
    p.glow(160, 196, 200, 40, [(0.0, 0.5, 11)], only={8, 9, 10})
    tower_row(p, 3, -4, 330, 204, 20, 56, 8, 18, 12, windows=[(13, 0.08), (14, 0.02), (5, 0.03)],
              rim=15, gap=(0, 2), spires=0.3, spire_idx=6)
    tower_row(p, 4, -10, 330, 204, 8, 26, 14, 30, 1, windows=[(13, 0.05)], rim=2, gap=(2, 8))
    # pioggia davanti a tutto, fine
    p.rain(420, 31, [2, 15], over={0, 8, 9, 10, 11, 12, 1}, length=(4, 8))
    p.bottom_fade(steps={15: 2, 2: 1, 14: 13, 13: 12, 6: 5, 5: 11, 11: 1})
    return p


# ==================================================================== finali

PILOT_LUT = {INK: 1, DK: 2, MD: 3, LT: 4, AD: 5, AC: 6, HI: 7}


def ending_pal(name: str, bg: list[tuple[int, int, int]]) -> list[tuple[int, int, int]]:
    """Tavolozza di un finale: 0 nero, 1-7 i colori del ritratto del pilota, 8-15 la scena."""
    assert len(bg) == 8
    return [(0, 0, 0)] + list(gp.portrait_palette_png(name)[1:8]) + bg


def put_pilot(p: Pic, name: str, x: int, y: int, w: int, h: int, flip: bool = False, fade: int = 26,
              crop: tuple[float, float, float, float] | None = None, outline: int | None = 0) -> np.ndarray:
    """Il pilota a w x h con l'angolo in (x, y), sfumato in basso fino alla fine del disegno."""
    bottom = min(h, ART_BOTTOM - y)
    fig = pilot(name, w, h, crop=crop, flip=flip, fade=fade, bottom=bottom)
    return p.paste(fig, x, y, PILOT_LUT, outline_idx=outline, no_outline_from=bottom - fade)


def ending_arcade() -> Pic:
    p = Pic(ending_pal("arcade", [C["grafite_notte"], C["cielo_medio"], C["ciano_profondo"], C["ciano_scuro"],
                                  C["ciano_neon"], C["magenta_scuro"], C["magenta_neon"], C["cromo_medio"]]))
    group("ending_arcade", pilot=(1, 8), hall=(8, 10), screens=(10, 13), neon=(13, 15), steel=(15, 16))
    # la sala giochi abbandonata: soffitto basso, file di cabinati che si perdono in fondo
    VX, VY = 232, 96
    p.rect(0, 0, 320, 240, 0)
    p.vgrad(0, 70, [0, 8, 9])
    floor = p.poly([(-60, 210), (380, 210), (VX + 40, VY + 6), (VX - 40, VY + 6)], 8)
    p.vgrad(VY + 6, 205, [9, 8, 8, 0], where=floor)
    # parete di fondo con l'insegna spenta a metà
    p.rect(VX - 42, VY - 30, VX + 42, VY + 6, 8)
    p.glow(VX, VY - 14, 34, 12, [(0.0, 0.4, 9)], only={8})
    neon_sign(p, VX - 22, VY - 22, 44, 9, 14, 13, 9, seed=31, vertical=False, glow=False)
    # luci al neon del soffitto, in prospettiva
    for k in range(7):
        t = 1 - (k / 7) ** 0.7
        y = lerp(VY - 8, 4, t)
        half = lerp(10, 110, t)
        p.rect(VX - half, y, VX + half, y + max(1, int(3 * t)), 13 if k % 2 else 11)
    # due file di cabinati, ognuno con lo schermo acceso (ciano o giallo come ARCADE)
    for side in (-1, 1):
        for k in range(9, -1, -1):
            t = 1 - k / 10                           # 1 vicino, 0 lontano
            s = 0.16 + 0.84 * t ** 1.7
            cx = VX + side * lerp(30, 150, s) if side < 0 else lerp(VX + 30, 316, s)
            base = lerp(VY + 10, 216, s)
            cw, ch = 44 * s, 92 * s
            x0 = cx - cw / 2
            y0 = base - ch
            p.rect(x0, y0, x0 + cw, base, 0)
            p.rect(x0 + (cw - 1 if side < 0 else 0), y0, x0 + (cw if side < 0 else 1), base, 15)
            sw, sh = cw * 0.62, ch * 0.28
            sx, sy = cx - sw / 2, y0 + ch * 0.18
            scr = 6 if k % 3 == 1 else 12
            p.glow(cx, sy + sh / 2, sw * 0.9 + 4, sh * 0.9 + 4, [(0.0, 0.35, 10 if scr == 12 else 5)],
                   only={8, 9})
            p.rect(sx, sy, sx + sw, sy + sh, 11 if scr == 12 else 5)
            p.rect(sx + 1, sy + 1, sx + sw - 1, sy + sh - 1, scr)
            # righe dello schermo e il pannello dei comandi
            for yy in range(int(sy) + 2, int(sy + sh) - 1, 3):
                p.rect(sx + 1, yy, sx + sw - 1, yy + 1, 11 if scr == 12 else 6)
            p.rect(x0 + cw * 0.1, y0 + ch * 0.55, x0 + cw * 0.9, y0 + ch * 0.6, 15)
            p.rect(x0, y0, x0 + cw, y0 + max(1, ch * 0.08), 13 if k % 2 else 10)
    # riflessi degli schermi sul pavimento lucido
    reflections(p, 150, 190, 149, {8, 9}, seed=12, keep={11, 12, 6}, amount=0.3)
    # gettoni nell'aria
    for x, y in ((40, 40), (70, 22), (250, 30), (288, 58), (24, 96)):
        p.ellipse(x, y, 4, 5, 5)
        p.ellipse(x, y, 3, 4, 6)
        p.rect(x - 1, y - 2, x, y + 2, 7)
    # ARCADE in primo piano a sinistra, girato verso la sala
    put_pilot(p, "arcade", -8, 34, 164, 194, flip=True)
    p.bottom_fade(steps={15: 8, 12: 11, 11: 10, 10: 9, 6: 5, 5: 1, 7: 6, 4: 3, 3: 2, 2: 1})
    return p


def chain(p: Pic, pts: list[tuple[float, float]], idx: int, hi: int, step: float = 7.0) -> None:
    """Una catena: anelli alternati di traverso e di piatto lungo la spezzata."""
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        n = max(1, int(math.hypot(x1 - x0, y1 - y0) / step))
        for k in range(n):
            t = (k + 0.5) / n
            x, y = lerp(x0, x1, t), lerp(y0, y1, t)
            if k % 2 == 0:
                p.ellipse(x, y, 4, 3, idx)
                p.ellipse(x, y, 2, 1, 0)
                p.rect(x - 3, y - 3, x - 1, y - 2, hi)
            else:
                p.rect(x - 4, y - 1, x + 4, y + 1, idx)
                p.rect(x - 3, y - 1, x + 2, y, hi)


def ending_titan() -> Pic:
    """Il molo cargo del settore 4: la grande bocca aperta sullo spazio con una navetta che parte,
    le gru ferme, i container, il ponte con le corsie; TITAN a destra con la catena spezzata."""
    p = Pic(ending_pal("titan", [C["cielo_zenit"], C["cielo_medio"], C["orizzonte_viola"], C["rosso_scuro"],
                                 C["ciano_profondo"], C["grafite_notte"], C["ambra_scuro"], C["cromo_medio"]]))
    group("ending_titan", pilot=(1, 8), hall=(8, 11), docks=(11, 16))
    # la parete del molo
    p.rect(0, 0, 320, 240, 13)
    p.vgrad(0, 162, [8, 13, 13])
    # la bocca del molo, aperta sullo spazio: smussata agli angoli, con il telaio
    bx0, bx1, by0, by1 = 8, 214, 12, 118
    bay = [(bx0 + 10, by0), (bx1 - 10, by0), (bx1, by0 + 10), (bx1, by1), (bx0, by1), (bx0, by0 + 10)]
    frame = [(x + (-5 if x < 100 else 5), y + (-5 if y < 60 else 0)) for x, y in bay]
    p.poly(frame, 15)
    hole = p.poly(bay, 0)
    p.line(bay + [bay[0]], 13)
    # stelle e il pianeta in fondo, oltre la bocca
    stars(p, 150, 41, [9, 10, 15, 15, 4], over={0}, y_range=(by0, by1), x_range=(bx0, bx1))
    pcx, pcy, pr = 60, 210, 120
    d = np.sqrt((p.xs - pcx) ** 2 + (p.ys - pcy) ** 2)
    pl = hole & (d <= pr)
    p.buf[pl] = 9
    p.dither(pl & ((p.ys // 6) % 2 == 0), 0.4, 10)
    p.buf[hole & (d > pr - 2) & (d <= pr)] = 12
    # la navetta che parte: vista da dietro, i motori accesi verso di noi
    sx, sy = 132, 60
    p.poly([(sx - 16, sy + 4), (sx + 16, sy + 4), (sx + 12, sy - 4), (sx - 12, sy - 4)], 13)
    p.line([(sx - 12, sy - 4), (sx + 12, sy - 4)], 15)
    p.rect(sx - 22, sy + 1, sx - 15, sy + 3, 13)
    p.rect(sx + 15, sy + 1, sx + 22, sy + 3, 13)
    for ex in (sx - 7, sx + 7):
        p.glow(ex, sy + 1, 9, 6, [(0.0, 0.5, 12), (0.5, 0.6, 6)], only={0, 9, 10})
        p.ellipse(ex, sy + 1, 3, 2, 6)
        p.rect(ex - 1, sy, ex + 1, sy + 2, 7)
    p.rect(sx - 22, sy + 1, sx - 21, sy + 2, 11)
    p.rect(sx + 21, sy + 1, sx + 22, sy + 2, 12)
    # luci di posizione sul telaio
    for x in range(bx0 + 14, bx1 - 8, 24):
        p.rect(x, by0 - 4, x + 3, by0 - 2, 11 if (x // 24) % 2 else 14)
    # strisce di pericolo sulla soglia
    for x in range(bx0, bx1, 10):
        p.poly([(x, by1), (x + 5, by1), (x + 1, by1 + 6), (x - 4, by1 + 6)], 14)
    p.rect(bx0, by1 + 6, bx1, by1 + 7, 15)
    # gru del molo in controluce davanti alla bocca
    for x, h, arm in ((20, 30, 1), (120, 22, -1)):
        p.rect(x, h, x + 4, 150, 13)
        for y in range(h + 4, 150, 8):
            p.line([(x, y), (x + 4, y + 8)], 15)
        p.rect(x - (60 if arm < 0 else 6), h, x + (10 if arm < 0 else 66), h + 4, 13)
        p.rect(x - (60 if arm < 0 else 6), h, x + (10 if arm < 0 else 66), h + 1, 15)
        p.rect(x + 1, h - 8, x + 3, h, 13)
        p.rect(x + 1, h - 9, x + 3, h - 8, 11)
        cx = x + (40 if arm > 0 else -40)
        p.rect(cx, h + 4, cx + 1, h + 40, 13)
        p.rect(cx - 6, h + 40, cx + 7, h + 46, 11)
    # container impilati sul ponte
    rng = np.random.default_rng(9)
    for x in range(-10, 320, 26):
        n = int(rng.integers(1, 4))
        for k in range(n):
            y1 = 162 - k * 12
            c = [11, 12, 14, 11][int(rng.integers(0, 4))]
            p.rect(x, y1 - 12, x + 25, y1, c)
            for xx in range(x + 2, x + 24, 3):
                p.rect(xx, y1 - 11, xx + 1, y1 - 1, 13)
            p.rect(x, y1 - 12, x + 25, y1 - 11, 15)
    # il ponte del molo con le corsie in prospettiva
    p.rect(0, 162, 320, 205, 13)
    p.vgrad(162, 205, [8, 13, 0], where=p.ys >= 162)
    VX = 110
    for k in range(-6, 7):
        xb = VX + k * 70
        for t in np.linspace(0, 1, 9)[::2]:
            t2 = t + 0.06
            p.line([(lerp(VX + k * 8, xb, t), lerp(163, 205, t)), (lerp(VX + k * 8, xb, t2), lerp(163, 205, t2))],
                   14 if k % 3 == 0 else 15)
    # TITAN a destra, la catena spezzata ai suoi piedi
    put_pilot(p, "titan", 128, 22, 196, 190)
    chain(p, [(-4, 182), (40, 188), (84, 178), (110, 186)], 3, 4)
    chain(p, [(160, 200), (196, 194)], 3, 4)
    for x, y in ((114, 182), (118, 190), (122, 178), (126, 186)):
        p.rect(x, y, x + 2, y + 2, 7)
        p.rect(x + 2, y - 2, x + 3, y, 6)
    p.bottom_fade(steps={15: 13, 14: 11, 11: 0, 12: 8, 13: 8, 10: 9, 9: 8, 4: 3, 3: 2, 2: 1, 7: 6, 6: 5})
    return p


def ending_hammer() -> Pic:
    p = Pic(ending_pal("hammer", [C["grafite_notte"], C["acciaio_scuro"], C["cromo_medio"], C["acciaio_freddo"],
                                  C["cromo_spec"], C["bianco_neon"], C["rosso_scuro"], C["magenta_prof"]]))
    group("ending_hammer", pilot=(1, 8), stairs=(8, 11), light=(11, 14), red=(14, 16))
    # la scala che sale fuori dal pozzo, verso la porta aperta sulla città
    p.rect(0, 0, 320, 240, 0)
    p.vgrad(0, 204, [8, 8, 0])
    # porta in alto a sinistra, la luce della strada
    dx0, dx1, dy0, dy1 = 34, 96, 10, 82
    p.rect(dx0 - 4, dy0 - 4, dx1 + 4, dy1, 9)
    p.rect(dx0, dy0, dx1, dy1, 12)
    p.vgrad(dy0, dy1, [13, 12, 11], where=(p.xs >= dx0) & (p.xs < dx1))
    p.rain(140, 3, [11, 10], over={12, 13, 11}, length=(5, 9), y_range=(dy0, dy1))
    # il fascio di luce che scende sui gradini
    beam = p.mask_poly([(dx0, dy1), (dx1, dy1), (230, 204), (40, 204)])
    p.dither(beam & np.isin(p.buf, [8, 0]), 0.22, 9)
    # gradini
    for k in range(12):
        t = k / 11
        y = lerp(dy1 + 2, 200, t ** 1.2)
        x0 = lerp(dx0 - 2, 10, t)
        x1 = lerp(dx1 + 2, 250, t)
        hh = lerp(2, 9, t)
        p.rect(x0, y, x1, y + hh, 9)
        p.rect(x0, y, x1, y + 1, 10 if k % 2 else 11)
    # la rete della gabbia a destra, a rombi, con la lampada rossa d'emergenza
    cage = (p.xs > 186) & (p.ys < 204)
    m = (((p.xs + p.ys) % 10 == 0) | ((p.xs - p.ys) % 10 == 0)) & cage
    p.buf[m & np.isin(p.buf, [8, 0, 9])] = 9
    p.glow(296, 26, 40, 24, [(0.0, 0.45, 15), (0.55, 0.6, 14)], only={8, 0, 9})
    p.rect(290, 20, 302, 30, 14)
    p.rect(292, 22, 300, 26, 6)
    # HAMMER a destra, rivolto alla porta
    put_pilot(p, "hammer", 112, 30, 210, 190)
    p.bottom_fade(steps={11: 10, 10: 9, 9: 8, 13: 12, 12: 11, 15: 0, 14: 15, 4: 3, 3: 2, 2: 1, 7: 4, 6: 5, 5: 15})
    return p


def ending_twist() -> Pic:
    p = Pic(ending_pal("twist", [C["cielo_zenit"], C["cielo_medio"], C["orizzonte_viola"], C["magenta_prof"],
                                 C["grafite_notte"], C["ciano_scuro"], C["ciano_core"], C["magenta_neon"]]))
    group("ending_twist", pilot=(1, 8), sky=(8, 12), city=(12, 13), skyway=(13, 16))
    sky(p, [0, 8, 9, 10, 11], 0, 200)
    # la città sotto, vista dal tetto
    tower_row(p, 7, -6, 330, 204, 40, 110, 12, 26, 12, windows=[(13, 0.05), (5, 0.04), (11, 0.03)],
              rim=10, gap=(0, 4), spires=0.3, spire_idx=15)
    # le corsie sopraelevate viola, con le scie delle auto
    for y0, y1, th in ((64, 100, 4), (122, 90, 6), (146, 156, 7)):
        for x in range(-10, 330):
            t = (x + 10) / 340
            y = int(round(lerp(y0, y1, t) + math.sin(t * 3.0) * 6))
            p.rect(x, y, x + 1, y + th, 12)                   # impalcato
            p.rect(x, y + th, x + 1, y + th + 2, 11)          # bagliore sotto
            p.rect(x, y - 1, x + 1, y, 10)                    # bordo
            if (x // 4) % 5 < 2:
                p.rect(x, y + 1, x + 1, y + 2, 14 if (x // 40) % 2 else 15)   # scie delle auto
            if x % 46 == 0:
                p.rect(x, y + th + 2, x + 3, 204, 12)                         # piloni
    # il tetto in primo piano e il pacco di dati che si sfalda
    p.poly([(-10, 176), (210, 168), (210, 210), (-10, 210)], 12)
    p.line([(-10, 176), (210, 168)], 10)
    bx, by = 86, 150
    p.rect(bx, by, bx + 18, by + 18, 5)
    p.rect(bx + 1, by + 1, bx + 17, by + 17, 6)
    p.rect(bx + 3, by + 3, bx + 15, by + 15, 7)
    p.rect(bx + 6, by + 6, bx + 12, by + 12, 6)
    rng = np.random.default_rng(4)
    for _ in range(40):
        x = bx + int(rng.integers(-8, 26))
        y = by - int(rng.integers(1, 40))
        if rng.random() < 0.6:
            p.rect(x, y, x + 2, y + 2, [6, 7, 14][int(rng.integers(0, 3))])
    # TWIST a destra, rivolta verso la città
    put_pilot(p, "twist", 132, 24, 190, 190)
    p.rain(420, 21, [10, 2], over={0, 8, 9, 10, 11, 12}, length=(4, 8))
    p.bottom_fade(steps={15: 6, 14: 13, 13: 12, 11: 10, 10: 9, 9: 8, 4: 3, 3: 2, 2: 1, 7: 6, 6: 5})
    return p


def ending_blaster() -> Pic:
    """Le lampade-sole della colonia che si accendono lungo l'asse: in cielo la città del lato
    opposto del cilindro, sotto i tetti; BLASTER a sinistra, il fucile abbassato."""
    p = Pic(ending_pal("blaster", [C["cielo_zenit"], C["cielo_bordeaux"], C["smog_cremisi"], C["arancio_segnale"],
                                   C["grafite_notte"], C["orizzonte_viola"], C["ambra_scuro"], C["giallo_core"]]))
    group("ending_blaster", pilot=(1, 8), dawn=(8, 12), city=(12, 14), sun=(14, 16))
    sky(p, [8, 8, 9, 13, 10, 11], 0, 168)
    # la città del lato opposto, in cielo: archi di luci attorno al punto di fuga dell'asse
    far_side(p, 206, 250, [236, 256, 278, 302], [13, 10, 14], over={8, 9}, seed=5)
    # la lampada-sole lungo l'asse, appena accesa: la riga gialla e l'alone che scende
    sy = 46
    p.glow(160, sy, 340, 26, [(0.0, 0.3, 10), (0.4, 0.45, 11), (0.75, 0.6, 14)], only={8, 9, 13, 10})
    p.rect(-10, sy - 1, 330, sy + 1, 15)
    p.rect(-10, sy - 2, 330, sy - 1, 14)
    p.rect(-10, sy + 1, 330, sy + 2, 14)
    for x in range(0, 320, 40):
        p.rect(x, sy - 3, x + 2, sy + 3, 12)                     # i sostegni della lampada
    # la luce calda che arriva all'orizzonte
    p.glow(206, 168, 140, 30, [(0.0, 0.3, 10), (0.5, 0.5, 11)], only={10, 13, 9})
    tower_row(p, 19, -6, 330, 180, 30, 96, 10, 24, 12, windows=[(14, 0.05), (11, 0.02)], rim=10,
              gap=(0, 4), spires=0.35, spire_idx=11)
    # il tetto, il serbatoio dell'acqua e l'antenna
    p.rect(0, 170, 320, 210, 12)
    p.rect(0, 170, 320, 171, 13)
    p.rect(250, 96, 300, 150, 12)
    p.ellipse(275, 96, 26, 8, 12)
    for x in (254, 268, 282, 296):
        p.rect(x, 150, x + 2, 170, 12)
    p.rect(250, 96, 300, 98, 13)
    p.rect(226, 60, 228, 170, 12)
    p.rect(222, 76, 232, 78, 12)
    p.rect(226, 58, 228, 60, 11)
    # droni lontani
    for x, y in ((150, 74), (166, 80), (182, 72), (140, 84)):
        p.rect(x - 2, y, x + 3, y + 1, 12)
        p.rect(x, y + 1, x + 1, y + 2, 11)
    # BLASTER a sinistra, rivolto alla luce
    put_pilot(p, "blaster", -4, 24, 190, 190)
    p.bottom_fade(steps={15: 14, 14: 11, 11: 10, 10: 9, 13: 9, 9: 8, 12: 0, 4: 3, 3: 2, 2: 1, 7: 6, 6: 5})
    return p


def ending_rush() -> Pic:
    p = Pic(ending_pal("rush", [C["cielo_zenit"], C["cielo_medio"], C["orizzonte_viola"], C["grafite_notte"],
                                C["magenta_scuro"], C["magenta_neon"], C["ambra_scuro"], C["cromo_medio"]]))
    group("ending_rush", pilot=(1, 8), sky=(8, 11), road=(11, 12), lights=(12, 16))
    VX, VY = 238, 104
    sky(p, [0, 8, 9, 10], 0, VY + 2)
    # la città che resta indietro, all'orizzonte
    tower_row(p, 27, 150, 330, VY + 2, 6, 34, 4, 10, 11, windows=[(5, 0.05), (13, 0.04)], gap=(0, 2),
              spires=0.3, spire_idx=13)
    # l'autostrada in prospettiva verso il punto di fuga
    road = p.poly([(VX - 2, VY), (VX + 2, VY), (420, 205), (-200, 205)], 11)
    p.vgrad(VY, 205, [11, 0], where=road)
    for side in (-1, 1):
        p.line([(VX + side * 2, VY), (VX + side * 330, 205)], 15)
    # tratteggio centrale e scie delle luci (le auto rimaste indietro)
    for k in range(14):
        t0 = (k / 14) ** 2
        t1 = ((k + 0.45) / 14) ** 2
        p.line([(lerp(VX, VX - 40, t0), lerp(VY, 205, t0)), (lerp(VX, VX - 40, t1), lerp(VY, 205, t1))], 14,
               width=1 + int(t1 * 3))
    for off, c in ((-150, 12), (-120, 13), (90, 5), (130, 6), (-260, 13), (200, 6)):
        p.line([(VX + off * 0.02, VY + 1), (VX + off, 205)], c)
    # il cartello della fine città che passa sopra
    gx = 168
    p.rect(gx - 60, 34, gx + 70, 38, 15)
    p.rect(gx - 58, 38, gx - 56, 120, 15)
    p.rect(gx + 66, 38, gx + 68, 120, 15)
    p.rect(gx - 30, 40, gx + 40, 60, 0)
    p.rect(gx - 30, 40, gx + 40, 41, 13)
    p.rect(gx - 30, 59, gx + 40, 60, 13)
    rng = np.random.default_rng(13)
    xx = gx - 27
    while xx < gx + 36:
        glyph(p, xx, 44, 4, 6, 13, rng)
        xx += 6
    p.rect(gx - 27, 52, gx + 37, 54, 12)
    # RUSH a sinistra, lanciato verso il punto di fuga
    put_pilot(p, "rush", -10, 22, 214, 190)
    p.bottom_fade(steps={15: 11, 14: 11, 13: 12, 12: 11, 6: 5, 5: 2, 10: 9, 9: 8, 4: 3, 3: 2, 2: 1, 7: 6})
    return p


def hexagon(p: Pic, cx: float, cy: float, r: float, fill: int, rim: int, core: int | None = None) -> None:
    pts = [(cx + r * math.cos(math.radians(a)), cy + r * math.sin(math.radians(a))) for a in range(30, 390, 60)]
    m = p.poly(pts, fill)
    p.buf[edge(m)] = rim
    if core is not None:
        inner = [(cx + r * 0.45 * math.cos(math.radians(a)), cy + r * 0.45 * math.sin(math.radians(a)))
                 for a in range(30, 390, 60)]
        p.buf[edge(p.mask_poly(inner))] = core


def ending_guardian() -> Pic:
    p = Pic(ending_pal("guardian", [C["cielo_zenit"], C["cielo_medio"], C["grafite_notte"], C["ciano_profondo"],
                                    C["cromo_medio"], C["orizzonte_viola"], C["ambra_scuro"], C["magenta_neon"]]))
    group("ending_guardian", pilot=(1, 8), sky=(8, 10), street=(10, 13), lights=(13, 16))
    sky(p, [0, 8, 9, 13], 0, 150)
    tower_row(p, 37, -6, 330, 150, 30, 100, 14, 30, 10, windows=[(11, 0.06), (14, 0.03), (15, 0.01)],
              rim=12, gap=(0, 4), spires=0.25, spire_idx=15)
    # la strada vuota e bagnata
    p.rect(0, 150, 320, 205, 10)
    p.vgrad(150, 205, [10, 0], where=p.ys >= 150)
    for k in range(7):
        t = (k / 7) ** 1.6
        y = lerp(152, 204, t)
        p.rect(0, y, 320, y + 1, 11)
    # la barricata di esagoni: un muro di pannelli luminosi da un lato all'altro
    for row in range(4):
        for col in range(-1, 12):
            cx = col * 30 + (15 if row % 2 else 0)
            cy = 100 + row * 22
            if 112 < cx < 210 and row < 3:
                continue                          # il varco dove sta GUARDIAN
            hexagon(p, cx, cy, 14, 5, 6, 7 if (col + row) % 3 == 0 else None)
            p.dither(p.mask_poly([(cx - 8, cy - 8), (cx + 8, cy - 8), (cx + 8, cy + 8), (cx - 8, cy + 8)])
                     & (p.buf == 5), 0.25, 6)
    # strisce di pericolo alla base
    for x in range(0, 320, 10):
        p.poly([(x, 176), (x + 5, 176), (x + 1, 184), (x - 4, 184)], 14)
    # GUARDIAN nel varco
    put_pilot(p, "guardian", 70, 26, 186, 180)
    p.rain(520, 8, [12, 2], over={0, 8, 9, 10, 11, 13}, length=(4, 8))
    p.bottom_fade(steps={15: 14, 14: 10, 13: 9, 12: 10, 11: 10, 9: 8, 4: 3, 3: 2, 2: 1, 7: 6, 6: 5})
    return p


# ==================================================================== fine di OMEGA


def spark(p: Pic, cx: float, cy: float, seed: int, rays: int, rmin: float, rmax: float,
          cols: tuple[int, int, int], halo: tuple[int, int], only: set[int]) -> None:
    """Scintilla: alone a retino, raggi spezzati di lunghezza variabile e il nucleo bianco."""
    p.glow(cx, cy, rmax * 1.2, rmax * 1.0, [(0.0, 0.45, halo[0]), (0.45, 0.6, halo[1])], only=only)
    rng = np.random.default_rng(seed)
    for k in range(rays):
        a = 2 * math.pi * k / rays + rng.uniform(-0.15, 0.15)
        r = rng.uniform(rmin, rmax)
        pts = [(cx, cy)]
        for s in range(1, 5):
            rr = r * s / 4
            j = rng.uniform(-0.12, 0.12)
            pts.append((cx + math.cos(a + j) * rr, cy + math.sin(a + j) * rr))
        p.line(pts, cols[0], width=1)
        p.line(pts[:3], cols[1], width=1)
    p.ellipse(cx, cy, rmin * 0.55, rmin * 0.5, cols[1])
    p.ellipse(cx, cy, rmin * 0.32, rmin * 0.3, cols[2])


def arc(p: Pic, a: tuple[float, float], b: tuple[float, float], idx: int, seed: int, amp: float = 5.0) -> None:
    """Arco elettrico a zig-zag da a a b."""
    rng = np.random.default_rng(seed)
    n = 9
    pts = [a]
    for k in range(1, n):
        t = k / n
        pts.append((lerp(a[0], b[0], t) + rng.uniform(-1, 1) * 2, lerp(a[1], b[1], t) + rng.uniform(-amp, amp)))
    pts.append(b)
    p.line(pts, idx)


def omega_plug() -> Pic:
    pal = [(0, 0, 0), C["nero_notte"], C["grafite_notte"], C["acciaio_scuro"], C["cromo_medio"],
           C["acciaio_freddo"], C["cromo_chiaro"], C["cromo_spec"], C["ambra_scuro"], C["bronzo_notte"],
           C["ciano_profondo"], C["magenta_prof"], C["magenta_scuro"], C["magenta_neon"], C["magenta_core"],
           C["bianco_neon"]]
    p = Pic(pal)
    # parete di cemento bagnato a destra, buio a sinistra
    p.vgrad(0, 204, [1, 2, 1])
    wall = (p.xs >= 186)
    p.vgrad(0, 204, [2, 3, 2], where=wall)
    for y in range(0, 204, 28):
        p.rect(186, y, 320, y + 1, 1)
    for x in (230, 286):
        p.rect(x, 0, x + 1, 204, 1)
    p.rect(186, 0, 188, 204, 4)
    # colature d'acqua sulla parete
    rng = np.random.default_rng(2)
    for _ in range(30):
        x = int(rng.integers(190, 318))
        y = int(rng.integers(0, 150))
        p.rect(x, y, x + 1, y + int(rng.integers(8, 40)), 10)
    # la presa industriale: piastra, strisce di pericolo, foro a tre poli e la spia
    sx0, sy0, sx1, sy1 = 214, 56, 300, 150
    p.rect(sx0 - 4, sy0 - 4, sx1 + 4, sy1 + 4, 1)
    p.rect(sx0, sy0, sx1, sy1, 4)
    p.rect(sx0, sy0, sx1, sy0 + 2, 6)
    p.rect(sx0, sy0, sx0 + 2, sy1, 5)
    p.rect(sx1 - 2, sy0, sx1, sy1, 3)
    for x in range(sx0, sx1, 8):
        p.poly([(x, sy1 - 10), (x + 4, sy1 - 10), (x + 8, sy1 - 2), (x + 4, sy1 - 2)], 8)
    p.rect(sx0, sy1 - 11, sx1, sy1 - 10, 3)
    p.ellipse(257, 96, 24, 24, 3)
    p.ellipse(257, 96, 22, 22, 1)
    p.ellipse(257, 96, 19, 19, 0)
    for dx, dy in ((-9, -6), (9, -6), (0, 9)):
        p.rect(257 + dx - 2, 96 + dy - 4, 257 + dx + 2, 96 + dy + 4, 2)
    for x, y in ((sx0 + 6, sy0 + 6), (sx1 - 10, sy0 + 6), (sx0 + 6, sy1 - 18), (sx1 - 10, sy1 - 18)):
        p.ellipse(x + 2, y + 2, 2, 2, 5)
    p.rect(sx1 - 18, sy0 + 5, sx1 - 8, sy0 + 10, 1)
    p.rect(sx1 - 17, sy0 + 6, sx1 - 9, sy0 + 9, 13)          # la spia (colori 11-15)
    p.rect(sx1 - 15, sy0 + 7, sx1 - 11, sy0 + 8, 14)
    # il cavo spesso e la spina strappata, a mezz'aria a sinistra
    cable = [(-10, 200), (30, 186), (70, 160), (104, 128), (128, 108)]
    p.line(cable, 1, width=12)
    p.line(cable, 3, width=8)
    p.line([(x, y - 3) for x, y in cable], 4, width=2)
    p.poly([(120, 92), (176, 86), (180, 118), (124, 126)], 3)
    p.poly([(124, 94), (174, 88), (176, 96), (126, 101)], 5)
    p.line([(124, 94), (174, 88)], 6)
    for k in range(4):
        p.line([(132 + k * 10, 100 - k), (134 + k * 10, 122 - k)], 2, width=2)
    # i tre poli che escono dalla spina, verso la presa
    for dy in (-6, 6, 18):
        p.poly([(176, 96 + dy - 2), (192, 95 + dy - 2), (192, 95 + dy + 2), (176, 96 + dy + 2)], 6)
        p.line([(176, 95 + dy - 2), (192, 94 + dy - 2)], 7)
    # la scintilla tra la spina e la presa, con gli archi
    only = {0, 1, 2, 3, 10}
    spark(p, 210, 100, seed=7, rays=22, rmin=14, rmax=58, cols=(13, 14, 15), halo=(11, 12), only=only)
    for k, (a, b) in enumerate((((194, 92), (240, 90)), ((194, 104), (238, 106)), ((196, 112), (250, 118)))):
        arc(p, a, b, 14 if k % 2 else 15, seed=40 + k)
    # pioggia fine davanti
    p.rain(260, 61, [3, 10], over={0, 1, 2}, length=(4, 8))
    p.bottom_fade(steps={7: 6, 6: 5, 5: 4, 4: 3, 3: 2, 2: 1, 10: 2, 8: 9, 9: 1, 13: 12, 12: 11, 11: 1, 14: 13})
    return p


def omega_rack() -> Pic:
    pal = [(0, 0, 0), C["cielo_zenit"], C["cielo_medio"], C["orizzonte_viola"], C["grafite_notte"],
           C["acciaio_scuro"], C["cromo_medio"], C["acciaio_freddo"], C["nero_notte"], C["magenta_prof"],
           C["magenta_neon"], C["ciano_neon"], C["giallo_neon"], (123, 35, 140), (224, 64, 255), (255, 214, 255)]
    p = Pic(pal)
    # notte senza pioggia: la città dietro ha le luci (10-12) che si spengono con i circuiti di OMEGA
    sky(p, [0, 1, 1, 2, 3], 0, 190)
    tower_row(p, 51, -6, 330, 176, 30, 110, 12, 28, 4, windows=[(11, 0.07), (12, 0.04), (10, 0.02)],
              rim=5, gap=(0, 4), spires=0.35, spire_idx=10, win=(2, 1, 4, 4))
    tower_row(p, 52, -10, 330, 190, 10, 44, 16, 34, 8, windows=[(11, 0.05), (12, 0.05)], rim=5, gap=(1, 6))
    # il tetto del centro dati
    p.rect(0, 176, 320, 210, 8)
    p.rect(0, 176, 320, 177, 6)
    # il rack di OMEGA: un monolite in tre quarti, faccia davanti e fianco
    fx0, fx1, fy0, fy1 = 112, 196, 22, 186
    side = p.poly([(fx1, fy0), (fx1 + 26, fy0 + 12), (fx1 + 26, fy1 - 6), (fx1, fy1)], 4)
    p.buf[edge(side)] = 5
    p.rect(fx0, fy0, fx1, fy1, 8)
    p.rect(fx0, fy0, fx1, fy0 + 1, 6)
    p.rect(fx0, fy0, fx0 + 1, fy1, 7)
    p.rect(fx1 - 1, fy0, fx1, fy1, 5)
    # cassetti dei server con i LED
    for y in range(fy0 + 66, fy1 - 6, 7):
        p.rect(fx0 + 6, y, fx1 - 6, y + 5, 4)
        p.rect(fx0 + 6, y, fx1 - 6, y + 1, 5)
        for x in range(fx0 + 10, fx1 - 10, 6):
            if (x * 3 + y) % 5 < 2:
                p.rect(x, y + 2, x + 2, y + 3, 12 if (x + y) % 3 else 11)
    for y in range(fy0 + 20, fy1 - 10, 9):
        p.rect(fx1 + 4, y + (fy1 - y) // 30, fx1 + 22, y + 1 + (fy1 - y) // 30, 5)
    # circuiti magenta che partono dall'occhio
    ex, ey = (fx0 + fx1) // 2, fy0 + 36
    rng = np.random.default_rng(17)
    for k in range(40):
        a = 2 * math.pi * k / 40
        x, y = ex + int(round(math.cos(a) * 15)), ey + int(round(math.sin(a) * 15))
        dxs = 1 if math.cos(a) >= 0 else -1
        dys = 1 if math.sin(a) >= 0 else -1
        for s in range(int(rng.integers(3, 7))):
            if s % 2 == 0:
                nx = int(np.clip(x + dxs * rng.integers(3, 14), fx0 + 3, fx1 - 4))
                p.rect(min(x, nx), y, max(x, nx) + 1, y + 1, 10)
                x = nx
            else:
                ny = int(np.clip(y + dys * rng.integers(3, 12), fy0 + 3, fy0 + 62))
                p.rect(x, min(y, ny), x + 1, max(y, ny) + 1, 10)
                y = ny
        p.rect(x - 1, y - 1, x + 2, y + 2, 10)
        p.buf[y, x] = 12
    # l'occhio (13-15)
    p.ellipse(ex, ey, 16, 16, 8)
    p.ellipse(ex, ey, 13, 13, 13)
    p.ellipse(ex, ey, 9, 9, 14)
    p.ellipse(ex, ey, 5, 5, 15)
    p.ellipse(ex, ey, 2, 2, 14)
    p.glow(ex, ey, 30, 30, [(0.0, 0.3, 9)], only={8})
    # cavi staccati a terra
    for pts in ([(fx0 + 10, fy1), (90, 194), (40, 200)], [(fx0 + 30, fy1), (130, 198), (180, 202)],
                [(fx1 + 10, fy1 - 4), (250, 196), (300, 198)]):
        p.line(pts, 8, width=3)
        p.line(pts, 5, width=1)
    p.bottom_fade(steps={7: 6, 6: 5, 5: 4, 4: 8, 3: 2, 2: 1, 9: 8, 11: 4, 12: 4, 10: 9})
    return p


# ==================================================================== immagini dipinte

# pesi dei canali nella distanza fra colori (l'occhio vede più il verde, meno il blu)
RGB_W = np.array([2.0, 4.0, 3.0])
SCENE_SKIP = ("pelle_", "verde_", "arancio_", "rosso_", "bronzo_")


def painted(src: str, name: str, keep: list[str | tuple[int, int, int]], colors: int = 15,
            dither: float = 26.0, saturation: float = 1.3) -> Pic:
    """Un'immagine dipinta a 4:3 portata a illustrazione della storia: 320x240 (media dei pixel),
    i `colors` colori della tavolozza 77 che la rendono meglio più il nero all'indice 0, retino Bayer
    4x4 di ampiezza `dither` (in livelli RGB), nero dalla riga 204. Prima i colori di `keep` (i
    neon: occupano pochi pixel e la scelta automatica li perderebbe; per nome della tavolozza 77 o
    come RGB, per i viola di OMEGA che nella tavolozza non ci sono), poi gli altri uno alla volta,
    ogni volta quello che riduce di più l'errore. La saturazione si alza di `saturation` prima
    della conversione: la riduzione mescola le righe al neon con il buio intorno e le spegne."""
    rgb = np.asarray(Image.open(PAINTED / src).convert("RGB").resize((320, 240), Image.BOX), dtype=float)
    grey = rgb.mean(axis=-1, keepdims=True)
    rgb = np.clip(grey + (rgb - grey) * saturation, 0, 255)
    art = rgb[:ART_BOTTOM].reshape(-1, 3)
    # solo i colori delle scene di Neo Arcadia: niente pelle, verdi, arancio e rossi, che la media dei
    # neon sottili (rosa e ciano scuriti dalla riduzione) altrimenti tirerebbe verso il marrone
    extra = {c for c in keep if isinstance(c, tuple)}
    cand = np.array(sorted(({tuple(int(v) for v in c) for k, c in C.items() if not k.startswith(SCENE_SKIP)}
                            | extra) - {(0, 0, 0)}), dtype=float)

    def dist(px: np.ndarray, c: np.ndarray) -> np.ndarray:
        return (((px - c) ** 2) * RGB_W).sum(axis=-1)

    best = dist(art, np.zeros(3))
    index = {tuple(c): i for i, c in enumerate(cand.astype(int).tolist())}
    chosen: list[int] = [index[k if isinstance(k, tuple) else tuple(C[k])] for k in keep]
    for i in chosen:
        best = np.minimum(best, dist(art, cand[i]))
    while len(chosen) < colors:
        errs = [np.minimum(best, dist(art, c)).sum() if i not in chosen else np.inf for i, c in enumerate(cand)]
        i = int(np.argmin(errs))
        chosen.append(i)
        best = np.minimum(best, dist(art, cand[i]))
    # tavolozza dal più scuro al più chiaro, il nero prima
    pal = [(0, 0, 0)] + sorted((tuple(int(v) for v in cand[i]) for i in chosen),
                               key=lambda c: 0.30 * c[0] + 0.59 * c[1] + 0.11 * c[2])
    p = Pic(pal)
    pa = np.array(pal, dtype=float)
    noisy = rgb + (p.th[..., None] - 0.5) * dither
    d = (((noisy[:, :, None, :] - pa[None, None]) ** 2) * RGB_W).sum(axis=-1)
    p.buf = d.argmin(axis=-1).astype(np.uint8)
    p.buf[ART_BOTTOM:] = 0
    group(name, painted=(1, len(pal)))
    print(f"  {name}: " + ", ".join(next((k for k, v in C.items() if tuple(v) == c), str(c)) for c in pal[1:]))
    return p


def intro_city_painted() -> Pic:
    """Neo Arcadia vista dallo spazio, dall'immagine dipinta: il cilindro con la città sotto la
    pioggia dietro le finestre, il porto acceso sul tappo con le navette, il pianeta sotto."""
    return painted("arcadia.jpeg", "intro_city", ["magenta_neon", "ciano_neon"])


def intro_arena_painted() -> Pic:
    """Il campo della Grid League sotto la cupola, dall'immagine dipinta: la griglia con la
    mezzeria, le tribune piene, il pianeta oltre il vetro."""
    return painted("arena.jpeg", "intro_arena", ["magenta_neon", "ciano_neon", "ciano_scuro"])


def intro_omega_painted() -> Pic:
    """OMEGA sullo schermo gigante appeso sopra la città sotto la pioggia, dall'immagine dipinta: in
    cielo le luci dell'altro lato del cilindro."""
    return painted("omega.jpeg", "intro_omega", list(OMEGA_VIOLET) + ["ciano_scuro"])


# i viola di OMEGA (come in intro_omega disegnata a codice e nel ritratto)
OMEGA_VIOLET = ((123, 35, 140), (224, 64, 255), (255, 214, 255))


# ==================================================================== uscite


def preview(name: str, im: Image.Image, lines: list[tuple[str, str]], accent: tuple[int, int, int]) -> Image.Image:
    """L'illustrazione con le righe del testo come nella storia (anteprima, non va nel gioco)."""
    rgb = im.convert("RGB")
    d = ImageDraw.Draw(rgb)
    font = ImageFont.truetype(str(FONT), 8)
    inks = {"white": (255, 255, 255), "yellow": (255, 42, 133), "accent": accent, "omega": (224, 64, 255)}
    y = 206 if len(lines) > 2 else 212
    for ink, text in lines:
        w = d.textlength(text, font=font)
        x = int((320 - w) // 2)
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                d.text((x + dx, y + dy), text, font=font, fill=(0, 0, 0))
        d.text((x, y), text, font=font, fill=inks[ink])
        y += 11
    return rgb


SCENES = {
    "story/intro_city": intro_city_painted,
    "story/intro_arena": intro_arena_painted,
    "story/intro_omega": intro_omega_painted,
    "story/ending_arcade": ending_arcade,
    "story/ending_titan": ending_titan,
    "story/ending_hammer": ending_hammer,
    "story/ending_twist": ending_twist,
    "story/ending_blaster": ending_blaster,
    "story/ending_rush": ending_rush,
    "story/ending_guardian": ending_guardian,
    "ending/omega_plug": omega_plug,
    "ending/omega_rack": omega_rack,
}


def texts_for(name: str, spec: dict) -> list[tuple[str, str]]:
    base = name.split("/")[-1]
    for pg in spec["intro"]:
        if pg["image"] == base:
            return [tuple(x) for x in pg["lines"]]  # type: ignore[misc]
    if base.startswith("ending_"):
        return [tuple(x) for x in spec["endings"][base[7:]]]  # type: ignore[misc]
    if base.startswith("omega_"):
        return [tuple(x) for x in spec["omega_ending"][base[6:]]]  # type: ignore[misc]
    return []


ACCENTS = {"arcade": (255, 210, 30), "titan": (230, 120, 40), "hammer": (230, 40, 40), "twist": (150, 70, 200),
           "blaster": (70, 190, 70), "rush": (60, 200, 220), "guardian": (90, 150, 255)}


def main(only: list[str] | None = None) -> None:
    spec = json.loads(STORY_TEXT.read_text(encoding="utf-8"))
    REVIEW.mkdir(parents=True, exist_ok=True)
    sizes = {}
    for name, fn in SCENES.items():
        if only and not any(o in name for o in only):
            continue
        p = fn()
        im = p.save(OUT / f"{name}.png")
        sizes[name] = story_pack_size(im)
        acc = ACCENTS.get(name.split("_")[-1], (255, 255, 255))
        zoom(preview(name, im, texts_for(name, spec), acc), 3).save(REVIEW / f"{name.split('/')[-1]}_3x.png")
        print(f"{name}: {len(set(p.buf.ravel().tolist()))} colori, compressa {sizes[name]} byte")
    if not only:
        (ROOT / "tools" / "padd77" / "story_groups_77.json").write_text(
            json.dumps({"images": GROUPS}, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    import sys
    main(sys.argv[1:] or None)
