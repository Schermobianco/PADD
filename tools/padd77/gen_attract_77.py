"""PADD 77: grafiche e tempi dell'attract (parte C).

Scrive in assets/padd77/attract/ le stesse 34 bitmap di assets/attract (a 1 bit, bianco su
trasparente, colorate al disegno) e attract.json, con tools/gen_attract_assets.py per tutto quello
che non cambia (scritte in Press Start 2P, NEXT, tempi). Cambiano:

  - logo.png: la scritta PADD 77 a blocchi con gli spigoli smussati e il taglio orizzontale del
    logo A approvato (C:/DEV/PongWS/assets77/logo/padd77_logo_A.png), i 77 inclinati; più larga di
    quella di oggi, quindi in attract.json cambiano anche logo.x, le strisce (left_end e
    right_start, sette pixel dal logo come oggi) e texts.logo;
  - boot_0.png: "PADD 77  V4.9" nella schermata di test (texts.boot_0 più larga);
  - i colori: lo schermo del titolo ("yellow") è il magenta neon della tavolozza 77, il testo
    della schermata di test ("phosphor") il ciano chiaro; nero e bianco restano.

Scrive anche assets/padd77/images/splash.png (800x480, come assets/images/splash.png: il titolo
dell'attract ingrandito) e un'anteprima in review/C.

Il file Verilog del MiSTer (pong_attract.vh) non si scrive qui: è della parte E, che può usare
`logo_mask()` e `spec()` di questo modulo.

Uso:  C:\\DEV\\PongWS\\.venv\\Scripts\\python tools\\padd77\\gen_attract_77.py
"""

from __future__ import annotations

import json

import numpy as np
from PIL import Image

from art_77 import C, OUT, REVIEW  # mette anche tools/ nel percorso

import gen_attract_assets as ga  # noqa: E402

DIR = OUT / "attract"
VERSION = "V4.9"
BOOT_LINES = [f"PADD 77  {VERSION}", "", "RAM ........ OK", "ROM ........ OK", "VIDEO 240P .. OK", "AUDIO ...... OK"]
COLORS = {"yellow": list(C["magenta_neon"]), "black": [0, 0, 0], "white": [255, 255, 255],
          "phosphor": list(C["ciano_core"]), "gray": [180, 180, 180]}

LOGO_H = 51
STEM = 9            # spessore delle aste
LW = 28             # larghezza di P, A e D
GAP = 5             # spazio fra le lettere
SPACE = 10          # fra PADD e 77
SW = 24             # larghezza dei 7 (prima dell'inclinazione)
SHEAR = 0.22        # inclinazione dei 7: pixel a destra per riga verso l'alto
BEVEL = 7           # smusso degli spigoli
SLIT = (21, 23)     # righe del taglio orizzontale (come la linea ciano del logo A)


def _bevel(g: np.ndarray, x0: int, x1: int, y0: int, y1: int, corner: str, b: int = BEVEL) -> None:
    """Toglie un triangolo di lato b dall'angolo `corner` (tl, tr, bl, br) del riquadro."""
    for k in range(b):
        n = b - k
        if corner == "tr":
            g[y0 + k, x1 - n:x1] = False
        elif corner == "tl":
            g[y0 + k, x0:x0 + n] = False
        elif corner == "br":
            g[y1 - 1 - k, x1 - n:x1] = False
        elif corner == "bl":
            g[y1 - 1 - k, x0:x0 + n] = False


def _letter(ch: str) -> np.ndarray:
    h, w, s = LOGO_H, (SW if ch == "7" else LW), STEM
    g = np.zeros((h, w), dtype=bool)
    if ch == "P":
        g[:, :s] = True
        g[:s, :] = True
        g[:30, w - s:] = True
        g[30 - s + 1:31, :] = True
        _bevel(g, 0, w, 0, 31, "tr")
        _bevel(g, 0, w, 0, 31, "br", BEVEL - 2)
        g[s:30 - s + 1, s:w - s] = False
    elif ch == "A":
        g[:, :s] = True
        g[:, w - s:] = True
        g[:s, :] = True
        g[27:27 + s - 1, :] = True
        _bevel(g, 0, w, 0, h, "tr")
        _bevel(g, 0, w, 0, h, "tl")
    elif ch == "D":
        g[:, :s] = True
        g[:s, :] = True
        g[h - s:, :] = True
        g[:, w - s:] = True
        _bevel(g, 0, w, 0, h, "tr", BEVEL + 3)
        _bevel(g, 0, w, 0, h, "br", BEVEL + 3)
        # spigolo interno smussato come quello esterno
        for k in range(4):
            g[s + k, w - s - 4 + k:w - s] = True
            g[h - s - 1 - k, w - s - 4 + k:w - s] = True
    elif ch == "7":
        g[:s, :] = True
        # asta obliqua: dal margine destro in alto fino a metà in basso
        for y in range(s, h):
            t = (y - s) / (h - 1 - s)
            xr = round(w - (w - s - 4) * t * 0.55)
            g[y, max(0, xr - s):xr] = True
        _bevel(g, 0, w, 0, h, "tl", BEVEL - 2)
    return g


def logo_mask() -> Image.Image:
    """La scritta PADD 77 a 1 bit, alta LOGO_H."""
    parts: list[tuple[int, np.ndarray]] = []
    x = 0
    for i, ch in enumerate("PADD"):
        parts.append((x, _letter(ch)))
        x += LW + (GAP if i < 3 else 0)
    x += SPACE
    sevens_x = x
    for i in range(2):
        parts.append((x, _letter("7")))
        x += SW + (GAP if i == 0 else 0)
    shear_px = round((LOGO_H - 1) * SHEAR)
    w = x + shear_px
    g = np.zeros((LOGO_H, w), dtype=bool)
    for x0, m in parts:
        mh, mw = m.shape
        if x0 >= sevens_x:
            for y in range(mh):
                d = round((LOGO_H - 1 - y) * SHEAR)
                g[y, x0 + d:x0 + d + mw] |= m[y]
        else:
            g[:, x0:x0 + mw] |= m
    g[SLIT[0]:SLIT[1], :] = False
    im = Image.new("1", (w, LOGO_H), 0)
    im.putdata([1 if v else 0 for v in g.ravel()])
    return im


def spec(images: dict[str, Image.Image]) -> dict:
    """attract.json di PADD 77: quello di oggi con il logo più largo, le strisce e i colori."""
    base = json.loads((ga.OUT / "attract.json").read_text(encoding="utf-8"))
    lw = images["logo"].size[0]
    lx = (ga.W - lw) // 2 - 1          # il centro dell'inchiostro sul 158-160 di NEXT
    base["colors"] = COLORS
    base["boot"]["lines"] = [f"boot_{i}" if line else None for i, line in enumerate(BOOT_LINES)]
    base["logo"]["x"] = lx
    base["stripes"]["left_end"] = lx - 7
    base["stripes"]["right_start"] = lx + lw + 7
    # la riga sotto NEXT arriva alla larghezza del logo 77, con la stessa curva di oggi
    line = base["next"]["line"]
    reach = line["x"] - lx
    line["half"] = [round(reach * (1 - (1 - (q + 1) / line["frames"]) ** 3)) for q in range(line["frames"])]
    base["texts"] = {name: list(m.size) for name, m in images.items()}
    return base


def splash(images: dict[str, Image.Image], sp: dict) -> Image.Image:
    """Il titolo dell'attract a 800x480 (come assets/images/splash.png): sfondo, strisce e logo
    ingranditi di 2,5 dallo schermo 320x240, disegnati a 10x e ridotti."""
    k = 10
    big = Image.new("RGB", (320 * k, 240 * k), tuple(sp["colors"]["yellow"]))
    px = np.asarray(big).copy()
    st = sp["stripes"]
    for row in st["rows"]:
        px[row * k:(row + st["height"]) * k, :st["left_end"] * k] = 0
        px[row * k:(row + st["height"]) * k, st["right_start"] * k:] = 0
    logo = np.asarray(images["logo"].convert("L")) > 0
    lx, ly = sp["logo"]["x"], sp["logo"]["y"]
    up = np.kron(logo, np.ones((k, k), dtype=bool))
    px[ly * k:ly * k + up.shape[0], lx * k:lx * k + up.shape[1]][up] = 0
    return Image.fromarray(px).resize((800, 480), Image.LANCZOS)


def main() -> None:
    DIR.mkdir(parents=True, exist_ok=True)
    ga_strings = dict(ga.STRINGS)
    for i, line in enumerate(BOOT_LINES):
        ga_strings.pop(f"boot_{i}", None)
        if line:
            ga_strings[f"boot_{i}"] = line
    texts = {name: ga.text_mask(t) for name, t in {**ga_strings, **{f"digit_{d}": str(d) for d in range(10)}}.items()}
    # stesso ordine di oggi in attract.json: logo, next, poi le scritte
    images = {"logo": logo_mask(), "next": ga.next_mask(), **texts}
    order = list(json.loads((ga.OUT / "attract.json").read_text(encoding="utf-8"))["texts"])
    assert set(order) == set(images), set(order) ^ set(images)
    images = {name: images[name] for name in order}
    for name, mask in images.items():
        ga.save_mask(mask, DIR / f"{name}.png")
    sp = spec(images)
    (DIR / "attract.json").write_text(json.dumps(sp, indent=2) + "\n", encoding="utf-8")
    sp_img = splash(images, sp)
    (OUT / "images").mkdir(parents=True, exist_ok=True)
    sp_img.save(OUT / "images" / "splash.png")
    # anteprima: il titolo e la schermata di test a 3x
    REVIEW.mkdir(parents=True, exist_ok=True)
    title = Image.new("RGB", (320, 240), tuple(sp["colors"]["yellow"]))
    tp = np.asarray(title).copy()
    for row in sp["stripes"]["rows"]:
        tp[row:row + 12, :sp["stripes"]["left_end"]] = 0
        tp[row:row + 12, sp["stripes"]["right_start"]:] = 0
    title = Image.fromarray(tp)

    def put(im: Image.Image, name: str, x: int, y: int, col: tuple[int, int, int]) -> None:
        m = images[name].split()[-1] if images[name].mode == "RGBA" else images[name].convert("L")
        im.paste(Image.new("RGB", m.size, col), (x, y), m)

    put(title, "logo", sp["logo"]["x"], sp["logo"]["y"], (0, 0, 0))
    lab = images["insert_coin"]
    put(title, "insert_coin", (320 - lab.size[0]) // 2, sp["title"]["label_y"], (0, 0, 0))
    cp = images["copyright"]
    put(title, "copyright", (320 - cp.size[0]) // 2, sp["title"]["copyright_y"], (0, 0, 0))
    boot = Image.new("RGB", (320, 240), (0, 0, 0))
    ph = tuple(sp["colors"]["phosphor"])
    for i, name in enumerate(sp["boot"]["lines"]):
        if name:
            put(boot, name, sp["boot"]["x"], sp["boot"]["y"] + i * sp["boot"]["line_step"], ph)
    both = Image.new("RGB", (640, 240))
    both.paste(boot, (0, 0))
    both.paste(title, (320, 0))
    both.resize((1920, 720), Image.NEAREST).save(REVIEW / "attract_77_3x.png")
    print(f"{len(images)} bitmap in {DIR}; logo {images['logo'].size} a x {sp['logo']['x']}")


if __name__ == "__main__":
    main()
