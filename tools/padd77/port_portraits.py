"""PADD 77: ritratti grandi (88x104) e piccoli (32x32) degli otto piloti in assets/padd77/characters/portraits,
con il loro portraits.json.

Partenza: local/padd77/portraits ({nome}_77.png, {nome}_small_77.png, cast_77.json), ritratti a 8 colori
già a palette. Indici e tavolozza restano quelli: in PADD 77 ogni personaggio ha la sua tavolozza di
8 colori (`palettes` di portraits.json, la `palette8_ritratto` del cast) al posto dei ruoli comuni di
PADD (nero, bianco, tre grigi, il colore del personaggio e lo stesso scurito). Lo stesso file dà
`mark_tones`, i toni scuro e chiaro dei segni delle racchette (palette8[5] e palette8[7] del cast:
MARK_DARK e MARK_LIGHT).

I ritratti medi della sfilata (*_mid*.png) non sono qui: vanno fatti con le stesse tavolozze
(`palettes`), indici 0-7.

Uso (dalla radice del repository): python tools/padd77/port_portraits.py
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parent))
from padd77_common import OUT, ROOT, SRC, palette, rel, save_indexed, write_json  # noqa: E402

NAMES = ["arcade", "titan", "hammer", "twist", "blaster", "rush", "guardian", "omega"]
# nomi dei ruoli della tavolozza di 8 colori di ogni personaggio (cast_77.json)
ROLES = ["black", "night", "base_dark", "base", "base_light", "accent_dark", "accent", "accent_light"]
BIG = (88, 104)
SMALL = 32


def art_bottom(im: Image.Image) -> int:
    """La riga dopo l'ultima con il disegno (un indice diverso da 0, il nero dello sfondo)."""
    w, h = im.size
    data = list(im.getdata())
    rows = [y for y in range(h) if any(data[y * w + x] != 0 for x in range(w))]
    return rows[-1] + 1


def main() -> None:
    cast = json.loads((SRC / "portraits" / "cast_77.json").read_text(encoding="utf-8"))
    base = json.loads((ROOT / "assets/characters/portraits/portraits.json").read_text(encoding="utf-8"))
    out = OUT / "characters" / "portraits"
    bottoms: dict[str, int] = {}
    for name in NAMES:
        pal = cast[name]["palette8_ritratto"]
        for src, dst, size in (
            (f"{name}_77.png", f"{name}.png", BIG),
            (f"{name}_small_77.png", f"{name}_small.png", (SMALL, SMALL)),
        ):
            im = Image.open(SRC / "portraits" / src)
            assert im.mode == "P" and im.size == size, f"{src}: {im.mode} {im.size}"
            assert max(im.getdata()) < len(ROLES), f"{src}: più di 8 colori"
            assert palette(im, 8) == pal, f"{src}: tavolozza diversa da cast_77.json"
            save_indexed(out / dst, im)
        bottoms[name] = art_bottom(Image.open(SRC / "portraits" / f"{name}_77.png"))
    spec = {
        "comment": "PADD 77 (tools/padd77/port_portraits.py): ogni personaggio ha la sua tavolozza di 8 colori "
        "(palettes, indici dei PNG); mark_tones: toni scuro e chiaro dei segni della racchetta.",
        "roles": ROLES,
        "grays": base["grays"],
        "accent": {n: cast[n]["accent"] for n in NAMES},
        "dark": base["dark"],
        "big": list(BIG),
        "small": SMALL,
        "mid": base["mid"],
        "art_bottom": bottoms,
        "art_base": max(bottoms.values()),
        "c64_accent": base["c64_accent"],
        "palettes": {n: cast[n]["palette8_ritratto"] for n in NAMES},
        "mark_tones": {n: [cast[n]["palette8"][5], cast[n]["palette8"][7]] for n in NAMES},
    }
    write_json(out / "portraits.json", spec)
    print(f"{rel(out)}: {len(NAMES)} ritratti grandi e piccoli, portraits.json")


if __name__ == "__main__":
    main()
