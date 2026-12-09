"""PADD 77: nomi dei piloti, VS, PERFECT, HERE COMES A NEW CHALLENGER!, WARNING! e il logo del menu di NEXT
in assets/padd77/titles, con titles.json e menu_logo.json.

Partenza: local/padd77/names (name_*_77.png), local/padd77/titles (vs, perfect, challenger, warning) e
local/padd77/logo/menu_logo_77_A.png (variante A, la scelta). Gli indici dei PNG restano i ruoli di
titles.json (fino a 8 più il trasparente); i colori di PADD 77 sono quelli delle tavolozze dei PNG e
vanno in `colors` (un RGB per ruolo, null dove il ruolo non c'è): il gioco li usa al posto dei colori
dei ruoli (rust/game/src/titles.rs).

Il logo del menu ha 14 colori: si riduce a 8 (il massimo dei ruoli), tenendo le lettere come sono e
semplificando le sfumature delle strisce (`LOGO_MAP`).

Uso (dalla radice del repository): python tools/padd77/port_titles.py
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from padd77_common import OUT, ROOT, SRC, palette, rel, save_indexed, used, write_json  # noqa: E402

ROLES = 9  # trasparente + 8 colori (ART_ROLES di render.rs)
NAMES = ["arcade", "titan", "hammer", "twist", "blaster", "rush", "guardian", "omega"]
TITLES = ["challenger", "perfect", "vs", "warning"]

# logo del menu: indice di menu_logo_77_A.png -> indice nuovo (1-8); colori nuovi presi dal vecchio
# indice indicato in LOGO_COLORS
LOGO_MAP = {
    0: 0,
    1: 1,   # nero notte: contorni
    3: 2,   # blu notte: ombre e strisce scure
    20: 2,  # ciano scurissimo delle strisce -> blu notte
    16: 2,  # magenta scurissimo delle strisce -> blu notte
    8: 3,   # bianco dei riflessi -> giallo chiaro
    9: 3,   # giallo chiaro
    10: 4,  # giallo neon
    11: 5,  # ambra
    13: 6,  # rosa (luce del 77 e strisce) -> magenta
    14: 6,  # magenta neon
    15: 7,  # magenta scuro
    17: 8,  # ciano chiaro -> ciano
    18: 8,  # ciano
    19: 8,  # ciano medio -> ciano
}
LOGO_COLORS = {1: 1, 2: 3, 3: 9, 4: 10, 5: 11, 6: 14, 7: 15, 8: 18}


def colors_of(im: Image.Image) -> list[list[int] | None]:
    """`colors` per titles.json: il colore della tavolozza del PNG per ogni ruolo usato."""
    pal = palette(im, ROLES)
    idx = used(im)
    return [pal[i] if i in idx and i else None for i in range(ROLES)]


def _bbox_p(im: Image.Image) -> tuple[int, int, int, int]:
    """Rettangolo dei pixel non trasparenti: le grafiche sono ritagliate ai pixel usati."""
    return im.point(lambda v: 255 if v else 0).getbbox()


def main() -> None:
    out = OUT / "titles"
    base = json.loads((ROOT / "assets/titles/titles.json").read_text(encoding="utf-8"))
    spec = {"palette": base["palette"], "titles": {}}
    sources = [(f"name_{n}", SRC / "names" / f"name_{n}_77.png") for n in NAMES]
    sources += [(t, SRC / "titles" / f"{t}_77.png") for t in TITLES]
    for name, src in sources:
        im = Image.open(src)
        assert im.mode == "P" and max(im.getdata()) < ROLES, f"{src.name}: indici oltre i ruoli"
        assert _bbox_p(im) == (0, 0, *im.size), f"{src.name}: bordi vuoti"
        save_indexed(out / f"{name}.png", im)
        spec["titles"][name] = {"file": f"{name}.png", "size": list(im.size), "colors": colors_of(im)}
    # stesso ordine di titles.json di PADD
    spec["titles"] = {k: spec["titles"][k] for k in base["titles"]}
    write_json(out / "titles.json", spec)

    logo = Image.open(SRC / "logo" / "menu_logo_77_A.png")
    src_pal = palette(logo, 21)
    missing = set(used(logo)) - set(LOGO_MAP)
    assert not missing, f"menu_logo_77_A.png: indici senza posto {missing}"
    new = Image.new("P", logo.size)
    new.putdata([LOGO_MAP[v] for v in logo.getdata()])
    flat = [0, 0, 0]
    for i in range(1, ROLES):
        flat += src_pal[LOGO_COLORS[i]]
    new.putpalette(flat + [0, 0, 0] * (256 - ROLES))
    save_indexed(out / "menu_logo.png", new)
    logo_spec = json.loads((ROOT / "assets/titles/menu_logo.json").read_text(encoding="utf-8"))
    logo_spec["colors"] = [None] + [src_pal[LOGO_COLORS[i]] for i in range(1, ROLES)]
    write_json(out / "menu_logo.json", logo_spec)
    print(f"{rel(out)}: {len(sources)} titoli, titles.json, menu_logo.png ({len(used(new)) - 1} colori)")


if __name__ == "__main__":
    main()
