"""PADD 77: icone del gioco (parte C).

Le stesse icone di tools/gen_icons.py (fondo con gli angoli arrotondati e due racchette nere
sfalsate, ogni misura disegnata a parte), con il fondo nel magenta neon dello schermo del titolo
di PADD 77 (gen_attract_77.py) invece del giallo di PADD.

Uscite in assets/padd77/icons/:
  paddws_<N>.png        N = 16 ... 1024, 180 e 192 (stessi nomi di assets/icons)
  paddws.ico            16-256, per l'eseguibile Windows
  icon_<N>.rgba         16, 32, 64: i pixel grezzi per l'icona della finestra macroquad (oggi in
                        rust/game/icon/, che è della parte A: li legge da qui con la feature padd77)

Uso:  C:\\DEV\\PongWS\\.venv\\Scripts\\python tools\\padd77\\gen_icons_77.py
"""

from __future__ import annotations

from art_77 import C, OUT, REVIEW  # mette anche tools/ nel percorso

import gen_icons as gi  # noqa: E402
from PIL import Image  # noqa: E402

DIR = OUT / "icons"


def main() -> None:
    DIR.mkdir(parents=True, exist_ok=True)
    gi.YELLOW = (*C["magenta_neon"], 255)
    # anche 180 e 192 (icone del web), che in assets/icons ci sono già
    images = {n: gi.icon(n) for n in sorted(set(gi.SIZES) | {180, 192})}
    for n, im in images.items():
        im.save(DIR / f"paddws_{n}.png")
    largest = images[gi.ICO_SIZES[-1]]
    largest.save(DIR / "paddws.ico", sizes=[(n, n) for n in gi.ICO_SIZES],
                 append_images=[images[n] for n in gi.ICO_SIZES[:-1]])
    for n in (16, 32, 64):
        (DIR / f"icon_{n}.rgba").write_bytes(images[n].tobytes())
    REVIEW.mkdir(parents=True, exist_ok=True)
    row = Image.new("RGBA", (16 + 32 + 64 + 128 + 50, 140), (40, 40, 56, 255))
    x = 10
    for n in (16, 32, 64, 128):
        row.alpha_composite(images[n], (x, 6))
        x += n + 10
    row.resize((row.width * 2, row.height * 2), Image.NEAREST).save(REVIEW / "icone_77_2x.png")
    print(f"icone in {DIR}")


if __name__ == "__main__":
    main()
