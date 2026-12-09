"""PADD 77: grafiche e tempi dell'attract (parte C).

Scrive in assets/padd77/attract/ le stesse 34 bitmap di assets/attract (a 1 bit, bianco su
trasparente, colorate al disegno) e attract.json, con tools/gen_attract_assets.py per tutto quello
che non cambia (scritte in Press Start 2P, NEXT, tempi). Cambiano:

  - logo.png: il logo A approvato, A COLORI (PADD giallo, 77 magenta, le strisce corte ai lati;
    C:/DEV/PongWS/local/padd77-work/logo/padd77_logo_A.png, 260x64, 14 colori), ritagliato a 256x51:
    via le righe vuote e le due colonne esterne di ogni lato, che sono solo strisce (le continua
    attract.json). È l'unica bitmap a colori: il gioco la disegna con i suoi colori, il MiSTer a 4
    bit con la sua tavolozza (tools/gen_mister_ui.py); per i rimbalzi della pallina conta l'alfa;
  - le strisce (stripes): le tre del logo A, alte 8, continuate fino ai bordi dello schermo
    nell'acciaio scuro della loro punta; logo.x, left_end, right_start e texts.logo di conseguenza;
  - boot_0.png: "PADD 77  V4.10" nella schermata di test (texts.boot_0 più larga);
  - i colori: lo schermo del titolo ("yellow") è il blu notte del cielo (cielo_zenit), il testo
    della schermata di test ("phosphor") il ciano chiaro; nero e bianco restano. In più
    "title77": strisce, scritte in rosa (NEXT e la sua riga, INSERT COIN) e in bianco (crediti,
    copyright) e la pallina bianca, al posto del nero di PADD.

Scrive anche assets/padd77/images/splash.png (800x480, come assets/images/splash.png: il titolo
dell'attract ingrandito) e un'anteprima in review/C.

Il file Verilog del MiSTer (pong_attract.vh) e il logo a 4 bit del firmware non si scrivono qui:
li fanno tools/gen_attract_assets.py e tools/gen_mister_ui.py con --theme padd77.

Uso:  C:\\DEV\\PongWS\\.venv\\Scripts\\python tools\\padd77\\gen_attract_77.py
"""

from __future__ import annotations

import json
import os
from pathlib import Path

import numpy as np
from PIL import Image

from art_77 import C, OUT, REVIEW  # mette anche tools/ nel percorso

import gen_attract_assets as ga  # noqa: E402

DIR = OUT / "attract"
VERSION = "V4.10"
BOOT_LINES = [f"PADD 77  {VERSION}", "", "RAM ........ OK", "ROM ........ OK", "VIDEO 240P .. OK", "AUDIO ...... OK"]
COLORS = {"yellow": list(C["cielo_zenit"]), "black": [0, 0, 0], "white": [255, 255, 255],
          "phosphor": list(C["ciano_core"]), "gray": [180, 180, 180]}
# il titolo di PADD 77 (al posto del nero su giallo di PADD): strisce, scritte rosa (l'accento) e
# bianche, pallina bianca (non "solida": sul MiSTer è il bianco della tavolozza fissa)
TITLE77 = {"stripe": list(C["acciaio_scuro"]), "accent": list(C["magenta_neon"]), "text": list(C["bianco_neon"]),
           "ball": [255, 255, 255]}

# il logo A approvato, a colori (fuori da git, come le altre sorgenti di art_77)
LOGO_A = Path(os.environ.get("PADD77_LOGO_A", r"C:\DEV\PongWS\local\padd77-work\logo\padd77_logo_A.png"))
# ritaglio (x0, y0, x1, y1): 256 colonne (32 parole a 4 bit sul MiSTer) e 51 righe come il logo di PADD
LOGO_CROP = (2, 7, 258, 58)
# prima colonna delle lettere nel ritaglio (la riga sotto NEXT arriva fin lì)
LOGO_INK_X = 32


def logo_color() -> Image.Image:
    """Il logo A a colori, ritagliato (LOGO_CROP). Controlla che le colonne tolte siano solo strisce
    nel colore della loro punta e le righe tolte vuote, così strisce e logo si ricompongono uguali."""
    src = Image.open(LOGO_A).convert("RGBA")
    a = np.asarray(src)
    x0, y0, x1, y1 = LOGO_CROP
    stripe = tuple(C["acciaio_scuro"])
    for x in [*range(x0), *range(x1, src.size[0])]:
        col = a[:, x]
        assert all(tuple(p[:3]) == stripe for p in col if p[3]), x
    assert not a[:y0, :, 3].any() and not a[y1:, :, 3].any()
    # trasparenza netta (il PNG ha l'alfa a 0 o 255) e tavolozza di al più 15 colori (4 bit sul MiSTer)
    im = src.crop(LOGO_CROP)
    px = np.asarray(im).copy()
    px[px[..., 3] == 0] = 0
    px[..., 3] = np.where(px[..., 3] > 0, 255, 0)
    colors = {tuple(p[:3]) for p in px.reshape(-1, 4) if p[3]}
    assert len(colors) <= 15, len(colors)
    return Image.fromarray(px)


def stripe_rows(logo: Image.Image) -> tuple[list[int], int]:
    """Le strisce del logo: righe d'inizio (nel ritaglio) e altezza, dalla prima colonna."""
    col = np.asarray(logo)[:, 0, 3] > 0
    rows = [y for y in range(len(col)) if col[y] and (y == 0 or not col[y - 1])]
    heights = {next(h for h in range(1, len(col) - y + 1) if y + h == len(col) or not col[y + h]) for y in rows}
    assert len(rows) == 3 and len(heights) == 1, (rows, heights)
    return rows, heights.pop()


def spec(images: dict[str, Image.Image]) -> dict:
    """attract.json di PADD 77: quello di oggi con il logo a colori, le sue strisce e i colori."""
    base = json.loads((ga.OUT / "attract.json").read_text(encoding="utf-8"))
    lw = images["logo"].size[0]
    lx = (ga.W - lw) // 2
    ly = base["logo"]["y"]
    rows, height = stripe_rows(images["logo"])
    base["colors"] = COLORS
    base["title77"] = TITLE77
    base["boot"]["lines"] = [f"boot_{i}" if line else None for i, line in enumerate(BOOT_LINES)]
    base["logo"]["x"] = lx
    # le strisce del logo continuano fino ai bordi: si attaccano al ritaglio
    base["stripes"]["rows"] = [ly + r for r in rows]
    base["stripes"]["height"] = height
    base["stripes"]["left_end"] = lx
    base["stripes"]["right_start"] = lx + lw
    # la riga sotto NEXT arriva alle lettere del logo, con la stessa curva di oggi
    line = base["next"]["line"]
    reach = line["x"] - (lx + LOGO_INK_X)
    line["half"] = [round(reach * (1 - (1 - (q + 1) / line["frames"]) ** 3)) for q in range(line["frames"])]
    base["texts"] = {name: list(m.size) for name, m in images.items()}
    return base


def title_image(images: dict[str, Image.Image], sp: dict, label: str | None = "insert_coin") -> Image.Image:
    """Il titolo dell'attract a 320x240, come lo disegna il gioco (senza NEXT né pallina)."""
    t7 = sp["title77"]
    im = Image.new("RGB", (320, 240), tuple(sp["colors"]["yellow"]))
    st = sp["stripes"]
    for row in st["rows"]:
        for x0, x1 in ((0, st["left_end"]), (st["right_start"], 320)):
            im.paste(tuple(t7["stripe"]), (x0, row, x1, row + st["height"]))
    logo = images["logo"]
    im.paste(logo, (sp["logo"]["x"], sp["logo"]["y"]), logo)

    def put(name: str, x: int, y: int, col: list[int]) -> None:
        m = images[name].split()[-1] if images[name].mode == "RGBA" else images[name].convert("L")
        im.paste(Image.new("RGB", m.size, tuple(col)), (x, y), m)

    t = sp["title"]
    if label:
        put(label, (320 - images[label].size[0]) // 2, t["label_y"], t7["accent"])
    cr = images["credit"]
    put("credit", (320 - cr.size[0] - 8) // 2, t["credit_y"], t7["text"])
    put("digit_0", (320 - cr.size[0] - 8) // 2 + cr.size[0], t["credit_y"], t7["text"])
    put("copyright", (320 - images["copyright"].size[0]) // 2, t["copyright_y"], t7["text"])
    return im


def splash(images: dict[str, Image.Image], sp: dict) -> Image.Image:
    """Il titolo dell'attract a 800x480 (come assets/images/splash.png): sfondo, strisce e logo a
    colori ingranditi di 2,5 dallo schermo 320x240, disegnati a 10x e ridotti."""
    title = title_image(images, sp, label=None)
    # solo fondo, strisce e logo, come lo splash di PADD: niente scritte sotto
    clean = Image.new("RGB", (320, 240), tuple(sp["colors"]["yellow"]))
    clean.paste(title.crop((0, 0, 320, sp["title"]["label_y"])), (0, 0))
    return clean.resize((3200, 2400), Image.NEAREST).resize((800, 480), Image.LANCZOS)


def main() -> None:
    DIR.mkdir(parents=True, exist_ok=True)
    ga_strings = dict(ga.STRINGS)
    for i, line in enumerate(BOOT_LINES):
        ga_strings.pop(f"boot_{i}", None)
        if line:
            ga_strings[f"boot_{i}"] = line
    texts = {name: ga.text_mask(t) for name, t in {**ga_strings, **{f"digit_{d}": str(d) for d in range(10)}}.items()}
    # stesso ordine di oggi in attract.json: logo, next, poi le scritte
    images = {"logo": logo_color(), "next": ga.next_mask(), **texts}
    order = list(json.loads((ga.OUT / "attract.json").read_text(encoding="utf-8"))["texts"])
    assert set(order) == set(images), set(order) ^ set(images)
    images = {name: images[name] for name in order}
    for name, mask in images.items():
        if name == "logo":
            mask.save(DIR / "logo.png", optimize=True)     # a colori
        else:
            ga.save_mask(mask, DIR / f"{name}.png")
    sp = spec(images)
    (DIR / "attract.json").write_text(json.dumps(sp, indent=2) + "\n", encoding="utf-8")
    sp_img = splash(images, sp)
    (OUT / "images").mkdir(parents=True, exist_ok=True)
    sp_img.save(OUT / "images" / "splash.png")
    # anteprima: il titolo e la schermata di test a 3x
    REVIEW.mkdir(parents=True, exist_ok=True)
    title = title_image(images, sp)

    def put(im: Image.Image, name: str, x: int, y: int, col: tuple[int, int, int]) -> None:
        m = images[name].split()[-1] if images[name].mode == "RGBA" else images[name].convert("L")
        im.paste(Image.new("RGB", m.size, col), (x, y), m)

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
